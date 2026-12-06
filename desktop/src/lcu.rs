use std::path::PathBuf;
use base64::{engine::general_purpose::STANDARD, Engine as _};
use reqwest::header::{HeaderMap, HeaderValue, AUTHORIZATION};
use serde_json::{json, Value};

use crate::protocol::{
    is_aram_queue, queue_name_from_id, AppMode, AppState, BanEntry, ChampSelectAction,
    ChampSelectBans, ChampSelectPlayer, ChampSelectState, ClientCommand, FriendInfo, GamePhase,
    LobbyMember, LobbyState, MatchmakingState, ReadyCheckState, RecommendedRunePage, RunePage,
    SummonerInfo,
};

#[derive(Debug, Clone)]
pub struct LcuCredentials {
    pub port: u16,
    pub password: String,
    pub protocol: String,
}

#[derive(Clone)]
pub struct LcuClient {
    creds: LcuCredentials,
    http: reqwest::Client,
}

impl LcuClient {
    pub fn discover() -> Option<Self> {
        let creds = find_lockfile()?;
        let mut headers = HeaderMap::new();
        let auth = STANDARD.encode(format!("riot:{}", creds.password));
        headers.insert(
            AUTHORIZATION,
            HeaderValue::from_str(&format!("Basic {auth}")).ok()?,
        );

        let http = reqwest::Client::builder()
            .danger_accept_invalid_certs(true)
            .default_headers(headers)
            .timeout(std::time::Duration::from_secs(3))
            .build()
            .ok()?;

        Some(Self { creds, http })
    }

    fn url(&self, path: &str) -> String {
        format!("{}://127.0.0.1:{}{}", self.creds.protocol, self.creds.port, path)
    }

    async fn get_json(&self, path: &str) -> Option<Value> {
        let resp = self.http.get(self.url(path)).send().await.ok()?;
        if !resp.status().is_success() {
            return None;
        }
        resp.json::<Value>().await.ok()
    }

    async fn send_json(
        &self,
        method: reqwest::Method,
        path: &str,
        body: Option<Value>,
    ) -> Result<(), String> {
        let mut req = self.http.request(method, self.url(path));
        if let Some(b) = body {
            req = req.json(&b);
        }
        let resp = req.send().await.map_err(|e| format!("LCU Anfrage fehlgeschlagen: {e}"))?;
        if resp.status().is_success() {
            Ok(())
        } else {
            let status = resp.status();
            let text = resp.text().await.unwrap_or_default();
            Err(format!("LCU Fehler ({status}): {text}"))
        }
    }

    pub async fn fetch_state(&self, auto_accept: bool) -> Option<AppState> {
        let summoner_val = self.get_json("/lol-summoner/v1/current-summoner").await?;
        let summoner = SummonerInfo {
            display_name: summoner_val["gameName"]
                .as_str()
                .filter(|s| !s.is_empty())
                .or_else(|| summoner_val["displayName"].as_str())
                .unwrap_or("Summoner")
                .to_string(),
            tag_line: summoner_val["tagLine"].as_str().unwrap_or("EUW").to_string(),
            profile_icon_id: summoner_val["profileIconId"].as_i64().unwrap_or(29),
            summoner_level: summoner_val["summonerLevel"].as_i64().unwrap_or(1),
        };
        let local_puuid = summoner_val["puuid"].as_str().unwrap_or("").to_string();

        let phase_str = self
            .get_json("/lol-gameflow/v1/gameflow-phase")
            .await
            .and_then(|v| v.as_str().map(|s| s.to_string()))
            .unwrap_or_else(|| "None".to_string());

        let phase = match phase_str.as_str() {
            "Lobby" => GamePhase::Lobby,
            "Matchmaking" => GamePhase::Matchmaking,
            "ReadyCheck" => GamePhase::ReadyCheck,
            "ChampSelect" => GamePhase::ChampSelect,
            "InProgress" | "GameStart" | "Reconnect" => GamePhase::InProgress,
            "EndOfGame" | "PreEndOfGame" | "WaitingForStats" => GamePhase::EndOfGame,
            _ => GamePhase::None,
        };

        let friends = self.fetch_friends().await;
        let rune_pages = self.fetch_rune_pages().await;

        let lobby = if matches!(phase, GamePhase::Lobby | GamePhase::Matchmaking | GamePhase::ReadyCheck) {
            self.fetch_lobby(&local_puuid).await
        } else {
            None
        };

        let matchmaking = if matches!(phase, GamePhase::Matchmaking) {
            self.fetch_matchmaking().await
        } else {
            None
        };

        let ready_check = if matches!(phase, GamePhase::ReadyCheck) {
            let rc = self.fetch_ready_check().await;
            if auto_accept {
                if let Some(ref r) = rc {
                    if r.state == "InProgress" && r.player_response == "None" {
                        let _ = self
                            .send_json(reqwest::Method::POST, "/lol-matchmaking/v1/ready-check/accept", None)
                            .await;
                    }
                }
            }
            rc
        } else {
            None
        };

        let champ_select = if matches!(phase, GamePhase::ChampSelect) {
            self.fetch_champ_select().await
        } else {
            None
        };

        Some(AppState {
            mode: AppMode::Live,
            lcu_connected: true,
            auto_accept,
            phase,
            summoner: Some(summoner),
            friends,
            lobby,
            matchmaking,
            ready_check,
            champ_select,
            rune_pages,
        })
    }

    async fn fetch_friends(&self) -> Vec<FriendInfo> {
        let Some(val) = self.get_json("/lol-chat/v1/friends").await else {
            return Vec::new();
        };
        let Some(arr) = val.as_array() else {
            return Vec::new();
        };

        let mut friends: Vec<FriendInfo> = arr
            .iter()
            .filter_map(|f| {
                let availability = f["availability"].as_str().unwrap_or("offline").to_string();
                if availability == "offline" {
                    return None;
                }
                let game_name = f["gameName"]
                    .as_str()
                    .filter(|s| !s.is_empty())
                    .or_else(|| f["name"].as_str())?
                    .to_string();
                Some(FriendInfo {
                    puuid: f["puuid"].as_str().unwrap_or("").to_string(),
                    game_name,
                    tag_line: f["gameTag"].as_str().unwrap_or("").to_string(),
                    availability,
                    status_message: f["statusMessage"].as_str().unwrap_or("").to_string(),
                    icon: f["icon"].as_i64().unwrap_or(29),
                })
            })
            .collect();

        friends.sort_by(|a, b| a.game_name.to_lowercase().cmp(&b.game_name.to_lowercase()));
        friends
    }

    async fn fetch_lobby(&self, local_puuid: &str) -> Option<LobbyState> {
        let val = self.get_json("/lol-lobby/v2/lobby").await?;
        let queue_id = val["gameConfig"]["queueId"].as_i64().unwrap_or(400);
        let is_custom = val["gameConfig"]["isCustom"].as_bool().unwrap_or(false);
        let show_position_selector = val["gameConfig"]["showPositionSelector"]
            .as_bool()
            .unwrap_or(!is_aram_queue(queue_id));
        let can_start = val["canStartActivity"].as_bool().unwrap_or(true);

        let members = val["members"]
            .as_array()
            .map(|arr| {
                arr.iter()
                    .map(|m| {
                        let puuid = m["puuid"].as_str().unwrap_or("").to_string();
                        LobbyMember {
                            is_local: puuid == local_puuid,
                            puuid,
                            summoner_name: m["summonerName"]
                                .as_str()
                                .filter(|s| !s.is_empty())
                                .unwrap_or("Spieler")
                                .to_string(),
                            is_leader: m["isLeader"].as_bool().unwrap_or(false),
                            first_position_preference: m["firstPositionPreference"]
                                .as_str()
                                .unwrap_or("FILL")
                                .to_string(),
                            second_position_preference: m["secondPositionPreference"]
                                .as_str()
                                .unwrap_or("FILL")
                                .to_string(),
                            ready: m["ready"].as_bool().unwrap_or(true),
                        }
                    })
                    .collect()
            })
            .unwrap_or_default();

        let invited_names = val["invitations"]
            .as_array()
            .map(|arr| {
                arr.iter()
                    .filter(|i| i["state"].as_str() == Some("Pending"))
                    .filter_map(|i| i["toSummonerName"].as_str().map(|s| s.to_string()))
                    .collect()
            })
            .unwrap_or_default();

        Some(LobbyState {
            queue_id,
            queue_name: queue_name_from_id(queue_id),
            show_position_selector,
            can_start_activity: can_start,
            is_custom,
            members,
            invited_names,
        })
    }

    async fn fetch_matchmaking(&self) -> Option<MatchmakingState> {
        let val = self.get_json("/lol-lobby/v2/lobby/matchmaking/search-state").await?;
        Some(MatchmakingState {
            time_in_queue: val["timeInQueue"].as_f64().unwrap_or(0.0),
            estimated_queue_time: val["estimatedQueueTime"].as_f64().unwrap_or(90.0),
            search_state: val["searchState"].as_str().unwrap_or("Searching").to_string(),
        })
    }

    async fn fetch_ready_check(&self) -> Option<ReadyCheckState> {
        let val = self.get_json("/lol-matchmaking/v1/ready-check").await?;
        Some(ReadyCheckState {
            state: val["state"].as_str().unwrap_or("InProgress").to_string(),
            timer: val["timer"].as_f64().unwrap_or(0.0),
            player_response: val["playerResponse"].as_str().unwrap_or("None").to_string(),
        })
    }

    async fn fetch_champ_select(&self) -> Option<ChampSelectState> {
        let val = self.get_json("/lol-champ-select/v1/session").await?;
        let local_cell_id = val["localPlayerCellId"].as_i64().unwrap_or(0);
        let phase = val["timer"]["phase"].as_str().unwrap_or("PLANNING").to_string();
        let raw_time_left = val["timer"]["adjustedTimeLeftInPhase"].as_i64().unwrap_or(0);
        let total_time_ms = val["timer"]["totalTimeInPhase"]
            .as_i64()
            .unwrap_or(raw_time_left.max(1000))
            .max(1000);
        let internal_now = val["timer"]["internalNowInEpochMs"].as_i64().unwrap_or(0);
        let time_remaining_ms = if internal_now > 0 {
            let now_ms = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_millis() as i64)
                .unwrap_or(internal_now);
            let elapsed = (now_ms - internal_now).max(0);
            (raw_time_left - elapsed).max(0)
        } else {
            raw_time_left.max(0)
        };

        let my_team_cells: Vec<i64> = val["myTeam"]
            .as_array()
            .map(|a| a.iter().filter_map(|p| p["cellId"].as_i64()).collect())
            .unwrap_or_default();

        let mut current_action: Option<ChampSelectAction> = None;
        let mut my_pick_action_id: Option<i64> = None;
        let mut active_cells: Vec<i64> = Vec::new();
        let mut active_action_types: Vec<(String, bool)> = Vec::new(); // (type, is_ally)
        let mut my_team_bans: Vec<BanEntry> = Vec::new();
        let mut their_team_bans: Vec<BanEntry> = Vec::new();

        if let Some(groups) = val["actions"].as_array() {
            for group in groups {
                if let Some(actions) = group.as_array() {
                    for a in actions {
                        let in_progress = a["isInProgress"].as_bool().unwrap_or(false);
                        let completed = a["completed"].as_bool().unwrap_or(false);
                        let actor = a["actorCellId"].as_i64().unwrap_or(-1);
                        let action_type = a["type"].as_str().unwrap_or("pick").to_string();
                        let action_id = a["id"].as_i64().unwrap_or(0);
                        let champ_id = a["championId"].as_i64().unwrap_or(0);
                        let is_ally = my_team_cells.contains(&actor);

                        if action_type == "ban" && (completed || (in_progress && champ_id > 0)) {
                            let entry = BanEntry {
                                champion_id: champ_id,
                                completed,
                                is_local: actor == local_cell_id,
                            };
                            if is_ally {
                                my_team_bans.push(entry);
                            } else {
                                their_team_bans.push(entry);
                            }
                        }

                        if actor == local_cell_id && !completed && action_type == "pick" {
                            my_pick_action_id = Some(action_id);
                        }

                        if in_progress && !completed {
                            active_cells.push(actor);
                            active_action_types.push((action_type.clone(), is_ally));
                            if actor == local_cell_id {
                                current_action = Some(ChampSelectAction {
                                    id: action_id,
                                    actor_cell_id: actor,
                                    action_type,
                                    champion_id: champ_id,
                                    completed,
                                    is_in_progress: in_progress,
                                });
                            }
                        }
                    }
                }
            }
        }

        let mut spell1_id = 4;
        let mut spell2_id = 14;

        let mut parse_team = |arr_val: &Value, is_my_team: bool| -> Vec<ChampSelectPlayer> {
            arr_val
                .as_array()
                .map(|arr| {
                    arr.iter()
                        .enumerate()
                        .map(|(idx, p)| {
                            let cell_id = p["cellId"].as_i64().unwrap_or(idx as i64);
                            let is_local = cell_id == local_cell_id;
                            let s1 = p["spell1Id"].as_i64().unwrap_or(4);
                            let s2 = p["spell2Id"].as_i64().unwrap_or(14);
                            if is_local {
                                spell1_id = s1;
                                spell2_id = s2;
                            }
                            ChampSelectPlayer {
                                cell_id,
                                summoner_name: if is_local {
                                    "Du".to_string()
                                } else if is_my_team {
                                    format!("Verbündeter {}", idx + 1)
                                } else {
                                    format!("Gegner {}", idx + 1)
                                },
                                assigned_position: p["assignedPosition"]
                                    .as_str()
                                    .unwrap_or("")
                                    .to_uppercase(),
                                champion_id: p["championId"].as_i64().unwrap_or(0),
                                champion_pick_intent: p["championPickIntent"].as_i64().unwrap_or(0),
                                spell1_id: s1,
                                spell2_id: s2,
                                is_local,
                                is_acting_now: active_cells.contains(&cell_id),
                            }
                        })
                        .collect()
                })
                .unwrap_or_default()
        };

        let my_team = parse_team(&val["myTeam"], true);
        let their_team = parse_team(&val["theirTeam"], false);

        // Fallback to session.bans if actions didn't carry bans
        if my_team_bans.is_empty() {
            my_team_bans = val["bans"]["myTeamBans"]
                .as_array()
                .map(|a| {
                    a.iter()
                        .filter_map(|v| v.as_i64())
                        .filter(|&id| id > 0)
                        .map(|id| BanEntry {
                            champion_id: id,
                            completed: true,
                            is_local: false,
                        })
                        .collect()
                })
                .unwrap_or_default();
        }
        if their_team_bans.is_empty() {
            their_team_bans = val["bans"]["theirTeamBans"]
                .as_array()
                .map(|a| {
                    a.iter()
                        .filter_map(|v| v.as_i64())
                        .filter(|&id| id > 0)
                        .map(|id| BanEntry {
                            champion_id: id,
                            completed: true,
                            is_local: false,
                        })
                        .collect()
                })
                .unwrap_or_default();
        }

        let bans = ChampSelectBans {
            my_team_bans,
            their_team_bans,
        };

        let bench_enabled = val["benchEnabled"].as_bool().unwrap_or(false);

        // Derive crystal-clear sub-phase for the mobile UI
        let sub_phase = if bench_enabled {
            "ARAM".to_string()
        } else if phase == "PLANNING" {
            "PLANNING".to_string()
        } else if phase == "FINALIZATION" {
            "FINALIZATION".to_string()
        } else if let Some(ref act) = current_action {
            if act.action_type == "ban" {
                "BAN_YOUR_TURN".to_string()
            } else {
                "PICK_YOUR_TURN".to_string()
            }
        } else if active_action_types.iter().any(|(t, _)| t == "ban") {
            "BAN_WAITING".to_string()
        } else if active_action_types.iter().any(|(t, is_ally)| t == "pick" && *is_ally) {
            "PICK_ALLY".to_string()
        } else if active_action_types.iter().any(|(t, is_ally)| t == "pick" && !*is_ally) {
            "PICK_ENEMY".to_string()
        } else {
            phase.clone()
        };
        let rerolls_remaining = val["rerollsRemaining"].as_i64().unwrap_or(0);
        let mut bench_champion_ids: Vec<i64> = val["benchChampions"]
            .as_array()
            .map(|a| {
                a.iter()
                    .filter_map(|v| v["championId"].as_i64().or_else(|| v.as_i64()))
                    .collect()
            })
            .unwrap_or_default();
        if bench_champion_ids.is_empty() {
            bench_champion_ids = val["benchChampionIds"]
                .as_array()
                .map(|a| a.iter().filter_map(|v| v.as_i64()).collect())
                .unwrap_or_default();
        }

        let local_champ_id = my_team
            .iter()
            .find(|p| p.is_local)
            .map(|p| {
                if p.champion_id > 0 {
                    p.champion_id
                } else {
                    p.champion_pick_intent
                }
            })
            .unwrap_or(0);
        let local_pos = my_team
            .iter()
            .find(|p| p.is_local)
            .map(|p| p.assigned_position.clone())
            .unwrap_or_default();

        let recommended_runes = if local_champ_id > 0 {
            self.fetch_recommended_runes(local_champ_id, &local_pos, bench_enabled)
                .await
        } else {
            Vec::new()
        };

        Some(ChampSelectState {
            phase,
            sub_phase,
            time_remaining_ms,
            total_time_ms,
            local_player_cell_id: local_cell_id,
            my_team,
            their_team,
            bans,
            current_action,
            my_pick_action_id,
            spell1_id,
            spell2_id,
            bench_enabled,
            bench_champion_ids,
            rerolls_remaining,
            recommended_runes,
        })
    }

    async fn fetch_recommended_runes(
        &self,
        champion_id: i64,
        position: &str,
        is_aram: bool,
    ) -> Vec<RecommendedRunePage> {
        let map_id = if is_aram { 12 } else { 11 };
        let pos = if is_aram || position.is_empty() {
            "NONE"
        } else {
            position
        };
        let path = format!(
            "/lol-perks/v1/recommended-pages/champion/{champion_id}/position/{pos}/map/{map_id}"
        );
        let Some(val) = self.get_json(&path).await else {
            return Vec::new();
        };
        let Some(arr) = val.as_array() else {
            return Vec::new();
        };
        arr.iter()
            .take(3)
            .filter_map(|r| {
                let primary_style_id = r["primaryPerkStyleId"].as_i64()?;
                let sub_style_id = r["secondaryPerkStyleId"].as_i64()?;
                let perks: Vec<i64> = r["perks"]
                    .as_array()
                    .map(|a| a.iter().filter_map(|p| p["id"].as_i64()).collect())
                    .unwrap_or_default();
                let keystone_id = r["keystone"]["id"]
                    .as_i64()
                    .or_else(|| perks.first().copied())
                    .unwrap_or(0);
                let title = r["keystone"]["name"]
                    .as_str()
                    .filter(|s| !s.is_empty())
                    .or_else(|| r["title"].as_str().filter(|s| !s.is_empty()))
                    .unwrap_or("Empfohlene Runen")
                    .to_string();
                Some(RecommendedRunePage {
                    title,
                    keystone_id,
                    primary_style_id,
                    sub_style_id,
                    selected_perk_ids: perks,
                })
            })
            .collect()
    }

    async fn fetch_rune_pages(&self) -> Vec<RunePage> {
        let Some(val) = self.get_json("/lol-perks/v1/pages").await else {
            return Vec::new();
        };
        let Some(arr) = val.as_array() else {
            return Vec::new();
        };
        arr.iter()
            .filter_map(|p| {
                Some(RunePage {
                    id: p["id"].as_i64()?,
                    name: p["name"].as_str().unwrap_or("Runenseite").to_string(),
                    primary_style_id: p["primaryStyleId"].as_i64().unwrap_or(8000),
                    sub_style_id: p["subStyleId"].as_i64().unwrap_or(8100),
                    selected_perk_ids: p["selectedPerkIds"]
                        .as_array()
                        .map(|a| a.iter().filter_map(|v| v.as_i64()).collect())
                        .unwrap_or_default(),
                    current: p["current"].as_bool().unwrap_or(false),
                    is_editable: p["isEditable"].as_bool().unwrap_or(true),
                })
            })
            .collect()
    }

    pub async fn execute(&self, cmd: &ClientCommand) -> Result<Option<String>, String> {
        match cmd {
            ClientCommand::CreateLobby { queue_id } => {
                self.send_json(
                    reqwest::Method::POST,
                    "/lol-lobby/v2/lobby",
                    Some(json!({ "queueId": queue_id })),
                )
                .await?;
                Ok(Some("Lobby erstellt".into()))
            }
            ClientCommand::LeaveLobby => {
                self.send_json(reqwest::Method::DELETE, "/lol-lobby/v2/lobby", None).await?;
                Ok(Some("Lobby verlassen".into()))
            }
            ClientCommand::SetPositions {
                first_preference,
                second_preference,
            } => {
                self.send_json(
                    reqwest::Method::PUT,
                    "/lol-lobby/v2/lobby/members/localMember/position-preferences",
                    Some(json!({
                        "firstPreference": first_preference,
                        "secondPreference": second_preference
                    })),
                )
                .await?;
                Ok(None)
            }
            ClientCommand::InviteFriend { puuid, game_name } => {
                self.send_json(
                    reqwest::Method::POST,
                    "/lol-lobby/v2/lobby/invitations",
                    Some(json!([{ "toSummonerId": 0, "puuid": puuid }])),
                )
                .await?;
                Ok(Some(format!("{game_name} eingeladen")))
            }
            ClientCommand::StartQueue => {
                self.send_json(
                    reqwest::Method::POST,
                    "/lol-lobby/v2/lobby/matchmaking/search",
                    None,
                )
                .await?;
                Ok(Some("Queue gestartet".into()))
            }
            ClientCommand::CancelQueue => {
                self.send_json(
                    reqwest::Method::DELETE,
                    "/lol-lobby/v2/lobby/matchmaking/search",
                    None,
                )
                .await?;
                Ok(Some("Queue abgebrochen".into()))
            }
            ClientCommand::AcceptReadyCheck => {
                self.send_json(
                    reqwest::Method::POST,
                    "/lol-matchmaking/v1/ready-check/accept",
                    None,
                )
                .await?;
                Ok(Some("Match angenommen".into()))
            }
            ClientCommand::DeclineReadyCheck => {
                self.send_json(
                    reqwest::Method::POST,
                    "/lol-matchmaking/v1/ready-check/decline",
                    None,
                )
                .await?;
                Ok(Some("Match abgelehnt".into()))
            }
            ClientCommand::HoverChampion {
                action_id,
                champion_id,
            } => {
                self.send_json(
                    reqwest::Method::PATCH,
                    &format!("/lol-champ-select/v1/session/actions/{action_id}"),
                    Some(json!({ "championId": champion_id })),
                )
                .await?;
                Ok(None)
            }
            ClientCommand::LockAction {
                action_id,
                champion_id,
            } => {
                self.send_json(
                    reqwest::Method::PATCH,
                    &format!("/lol-champ-select/v1/session/actions/{action_id}"),
                    Some(json!({ "championId": champion_id, "completed": true })),
                )
                .await?;
                Ok(Some("Eingeloggt!".into()))
            }
            ClientCommand::SetSummonerSpells {
                spell1_id,
                spell2_id,
            } => {
                self.send_json(
                    reqwest::Method::PATCH,
                    "/lol-champ-select/v1/session/my-selection",
                    Some(json!({ "spell1Id": spell1_id, "spell2Id": spell2_id })),
                )
                .await?;
                Ok(None)
            }
            ClientCommand::SelectRunePage { page_id } => {
                self.send_json(
                    reqwest::Method::PUT,
                    "/lol-perks/v1/currentpage",
                    Some(json!(page_id)),
                )
                .await?;
                Ok(Some("Runenseite gewechselt".into()))
            }
            ClientCommand::ApplyRecommendedRune {
                name,
                primary_style_id,
                sub_style_id,
                selected_perk_ids,
            } => {
                let pages = self.fetch_rune_pages().await;
                let target = pages
                    .iter()
                    .find(|p| p.current && p.is_editable)
                    .or_else(|| pages.iter().find(|p| p.is_editable));

                let body = json!({
                    "name": format!("SQ: {name}"),
                    "primaryStyleId": primary_style_id,
                    "subStyleId": sub_style_id,
                    "selectedPerkIds": selected_perk_ids,
                    "current": true
                });

                if let Some(page) = target {
                    self.send_json(
                        reqwest::Method::PUT,
                        &format!("/lol-perks/v1/pages/{}", page.id),
                        Some(body),
                    )
                    .await?;
                    let _ = self
                        .send_json(
                            reqwest::Method::PUT,
                            "/lol-perks/v1/currentpage",
                            Some(json!(page.id)),
                        )
                        .await;
                } else {
                    self.send_json(reqwest::Method::POST, "/lol-perks/v1/pages", Some(body))
                        .await?;
                }
                Ok(Some(format!("Empfohlene Runen ({name}) übernommen!")))
            }
            ClientCommand::Reroll => {
                self.send_json(
                    reqwest::Method::POST,
                    "/lol-champ-select/v1/session/my-selection/reroll",
                    None,
                )
                .await?;
                Ok(Some("Champion neu gewürfelt!".into()))
            }
            ClientCommand::BenchSwap { champion_id } => {
                self.send_json(
                    reqwest::Method::POST,
                    &format!("/lol-champ-select/v1/session/bench/swap/{champion_id}"),
                    None,
                )
                .await?;
                Ok(Some("Champion von der Bank getauscht!".into()))
            }
            ClientCommand::SetAutoAccept { .. }
            | ClientCommand::MockAdvance
            | ClientCommand::MockReset => Ok(None),
        }
    }
}

fn find_lockfile() -> Option<LcuCredentials> {
    let mut candidates: Vec<PathBuf> = Vec::new();
    if let Ok(custom) = std::env::var("LOL_LOCKFILE") {
        candidates.push(PathBuf::from(custom));
    }
    for drive in ["C", "D", "E", "F"] {
        candidates.push(PathBuf::from(format!(
            "{drive}:\\Riot Games\\League of Legends\\lockfile"
        )));
    }

    for path in candidates {
        if let Ok(content) = std::fs::read_to_string(&path) {
            let parts: Vec<&str> = content.trim().split(':').collect();
            if parts.len() >= 5 {
                if let Ok(port) = parts[2].parse::<u16>() {
                    return Some(LcuCredentials {
                        port,
                        password: parts[3].to_string(),
                        protocol: parts[4].to_string(),
                    });
                }
            }
        }
    }
    None
}
