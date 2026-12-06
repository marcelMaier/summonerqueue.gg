use crate::protocol::{
    is_aram_queue, queue_name_from_id, AppMode, AppState, BanEntry, ChampSelectAction,
    ChampSelectBans, ChampSelectPlayer, ChampSelectState, ClientCommand, FriendInfo, GamePhase,
    LobbyMember, LobbyState, MatchmakingState, ReadyCheckState, RecommendedRunePage, RunePage,
    SummonerInfo,
};

pub struct MockEngine {
    pub state: AppState,
}

impl MockEngine {
    pub fn new(auto_accept: bool) -> Self {
        Self {
            state: AppState {
                mode: AppMode::Mock,
                lcu_connected: true,
                auto_accept,
                phase: GamePhase::None,
                summoner: Some(SummonerInfo {
                    display_name: "HextechTester".into(),
                    tag_line: "EUW".into(),
                    profile_icon_id: 588,
                    summoner_level: 214,
                }),
                friends: vec![
                    FriendInfo {
                        puuid: "friend-1".into(),
                        game_name: "JinxMain".into(),
                        tag_line: "EUW".into(),
                        availability: "chat".into(),
                        status_message: "Ready for Duo!".into(),
                        icon: 5367,
                    },
                    FriendInfo {
                        puuid: "friend-2".into(),
                        game_name: "ThreshHook".into(),
                        tag_line: "EUW".into(),
                        availability: "chat".into(),
                        status_message: "In Lobby".into(),
                        icon: 4568,
                    },
                    FriendInfo {
                        puuid: "friend-3".into(),
                        game_name: "AhriCharm".into(),
                        tag_line: "EUW".into(),
                        availability: "away".into(),
                        status_message: "Kurz Kaffee holen".into(),
                        icon: 4904,
                    },
                    FriendInfo {
                        puuid: "friend-4".into(),
                        game_name: "LeeSinDiff".into(),
                        tag_line: "EUW".into(),
                        availability: "dnd".into(),
                        status_message: "In Game (18m)".into(),
                        icon: 5022,
                    },
                ],
                lobby: None,
                matchmaking: None,
                ready_check: None,
                champ_select: None,
                rune_pages: vec![
                    RunePage {
                        id: 101,
                        name: "Mid — Electrocute Burst".into(),
                        primary_style_id: 8100,
                        sub_style_id: 8200,
                        selected_perk_ids: vec![8112, 8126, 8138, 8135, 8226, 8210],
                        current: true,
                        is_editable: true,
                    },
                    RunePage {
                        id: 102,
                        name: "Bruiser — Conqueror".into(),
                        primary_style_id: 8000,
                        sub_style_id: 8400,
                        selected_perk_ids: vec![8010, 9111, 9104, 8299, 8444, 8451],
                        current: false,
                        is_editable: true,
                    },
                    RunePage {
                        id: 103,
                        name: "ADC — Lethal Tempo".into(),
                        primary_style_id: 8000,
                        sub_style_id: 8300,
                        selected_perk_ids: vec![8008, 9111, 9103, 8014, 8304, 8345],
                        current: false,
                        is_editable: true,
                    },
                    RunePage {
                        id: 104,
                        name: "Mage — Arcane Comet".into(),
                        primary_style_id: 8200,
                        sub_style_id: 8300,
                        selected_perk_ids: vec![8229, 8226, 8210, 8237, 8345, 8347],
                        current: false,
                        is_editable: true,
                    },
                ],
            },
        }
    }

    pub fn tick(&mut self) -> bool {
        match self.state.phase {
            GamePhase::Matchmaking => {
                if let Some(ref mut mm) = self.state.matchmaking {
                    mm.time_in_queue += 1.0;
                    if mm.time_in_queue >= 4.0 {
                        self.enter_ready_check();
                    }
                    return true;
                }
            }
            GamePhase::ReadyCheck => {
                if let Some(ref mut rc) = self.state.ready_check {
                    rc.timer += 1.0;
                    if self.state.auto_accept && rc.player_response == "None" {
                        rc.player_response = "Accepted".into();
                    }
                    if rc.player_response == "Accepted" && rc.timer >= 2.0 {
                        self.enter_champ_select();
                    } else if rc.timer >= 12.0 {
                        self.state.phase = GamePhase::Lobby;
                        self.state.ready_check = None;
                    }
                    return true;
                }
            }
            GamePhase::ChampSelect => {
                if let Some(ref mut cs) = self.state.champ_select {
                    cs.time_remaining_ms = (cs.time_remaining_ms - 1000).max(0);
                    if cs.time_remaining_ms == 0 && cs.phase == "FINALIZATION" {
                        self.state.phase = GamePhase::InProgress;
                        self.state.champ_select = None;
                    }
                    return true;
                }
            }
            _ => {}
        }
        false
    }

    pub fn execute(&mut self, cmd: &ClientCommand) -> Option<String> {
        match cmd {
            ClientCommand::SetAutoAccept { enabled } => {
                self.state.auto_accept = *enabled;
                None
            }
            ClientCommand::CreateLobby { queue_id } => {
                let aram = is_aram_queue(*queue_id);
                self.state.phase = GamePhase::Lobby;
                self.state.lobby = Some(LobbyState {
                    queue_id: *queue_id,
                    queue_name: queue_name_from_id(*queue_id),
                    show_position_selector: !aram,
                    can_start_activity: true,
                    is_custom: false,
                    members: vec![LobbyMember {
                        puuid: "local".into(),
                        summoner_name: "HextechTester".into(),
                        is_leader: true,
                        is_local: true,
                        first_position_preference: if aram {
                            "UNSELECTED".into()
                        } else {
                            "MIDDLE".into()
                        },
                        second_position_preference: if aram {
                            "UNSELECTED".into()
                        } else {
                            "BOTTOM".into()
                        },
                        ready: true,
                    }],
                    invited_names: Vec::new(),
                });
                self.state.matchmaking = None;
                self.state.ready_check = None;
                self.state.champ_select = None;
                Some(format!("{} Lobby erstellt", queue_name_from_id(*queue_id)))
            }
            ClientCommand::LeaveLobby => {
                self.state.phase = GamePhase::None;
                self.state.lobby = None;
                self.state.matchmaking = None;
                Some("Lobby verlassen".into())
            }
            ClientCommand::SetPositions {
                first_preference,
                second_preference,
            } => {
                if let Some(ref mut lobby) = self.state.lobby {
                    if let Some(m) = lobby.members.iter_mut().find(|m| m.is_local) {
                        m.first_position_preference = first_preference.clone();
                        m.second_position_preference = second_preference.clone();
                    }
                }
                None
            }
            ClientCommand::InviteFriend { game_name, .. } => {
                if let Some(ref mut lobby) = self.state.lobby {
                    if !lobby.invited_names.contains(game_name) {
                        lobby.invited_names.push(game_name.clone());
                    }
                }
                Some(format!("{game_name} eingeladen"))
            }
            ClientCommand::StartQueue => {
                if self.state.lobby.is_some() {
                    self.state.phase = GamePhase::Matchmaking;
                    self.state.matchmaking = Some(MatchmakingState {
                        time_in_queue: 0.0,
                        estimated_queue_time: 42.0,
                        search_state: "Searching".into(),
                    });
                    return Some("Queue gestartet (Mock poppt in 4s)".into());
                }
                None
            }
            ClientCommand::CancelQueue => {
                self.state.phase = GamePhase::Lobby;
                self.state.matchmaking = None;
                Some("Queue abgebrochen".into())
            }
            ClientCommand::AcceptReadyCheck => {
                if let Some(ref mut rc) = self.state.ready_check {
                    rc.player_response = "Accepted".into();
                }
                self.enter_champ_select();
                Some("Match angenommen!".into())
            }
            ClientCommand::DeclineReadyCheck => {
                self.state.phase = GamePhase::Lobby;
                self.state.ready_check = None;
                self.state.matchmaking = None;
                Some("Match abgelehnt".into())
            }
            ClientCommand::HoverChampion { action_id, champion_id } => {
                if let Some(ref mut cs) = self.state.champ_select {
                    if let Some(ref mut action) = cs.current_action {
                        if action.id == *action_id {
                            action.champion_id = *champion_id;
                            if action.action_type == "pick" {
                                if let Some(me) = cs.my_team.iter_mut().find(|p| p.is_local) {
                                    me.champion_id = *champion_id;
                                }
                            }
                            return None;
                        }
                    }
                    if cs.my_pick_action_id == Some(*action_id) {
                        if let Some(me) = cs.my_team.iter_mut().find(|p| p.is_local) {
                            me.champion_pick_intent = *champion_id;
                        }
                    }
                }
                None
            }
            ClientCommand::LockAction { champion_id, .. } => {
                if let Some(ref mut cs) = self.state.champ_select {
                    let action_type = cs
                        .current_action
                        .as_ref()
                        .map(|a| a.action_type.clone())
                        .unwrap_or_default();

                    if action_type == "ban" {
                        cs.bans.my_team_bans.push(BanEntry {
                            champion_id: *champion_id,
                            completed: true,
                            is_local: true,
                        });
                        cs.bans.their_team_bans = [157, 238, 11, 555, 104]
                            .into_iter()
                            .map(|id| BanEntry {
                                champion_id: id,
                                completed: true,
                                is_local: false,
                            })
                            .collect();
                        cs.phase = "BAN_PICK".into();
                        cs.sub_phase = "PICK_YOUR_TURN".into();
                        cs.time_remaining_ms = 27_000;
                        cs.total_time_ms = 27_000;
                        cs.current_action = Some(ChampSelectAction {
                            id: 2,
                            actor_cell_id: 2,
                            action_type: "pick".into(),
                            champion_id: 103,
                            completed: false,
                            is_in_progress: true,
                        });
                        if let Some(me) = cs.my_team.iter_mut().find(|p| p.is_local) {
                            me.champion_id = 103;
                        }
                        return Some("Ban eingeloggt – jetzt Pick-Phase!".into());
                    } else if action_type == "pick" {
                        if let Some(me) = cs.my_team.iter_mut().find(|p| p.is_local) {
                            me.champion_id = *champion_id;
                            me.is_acting_now = false;
                        }
                        cs.phase = "FINALIZATION".into();
                        cs.sub_phase = "FINALIZATION".into();
                        cs.time_remaining_ms = 25_000;
                        cs.total_time_ms = 25_000;
                        cs.current_action = None;
                        return Some("Champion eingeloggt! Runen & Spells prüfen.".into());
                    }
                }
                None
            }
            ClientCommand::SetSummonerSpells {
                spell1_id,
                spell2_id,
            } => {
                if let Some(ref mut cs) = self.state.champ_select {
                    cs.spell1_id = *spell1_id;
                    cs.spell2_id = *spell2_id;
                    if let Some(me) = cs.my_team.iter_mut().find(|p| p.is_local) {
                        me.spell1_id = *spell1_id;
                        me.spell2_id = *spell2_id;
                    }
                }
                None
            }
            ClientCommand::SelectRunePage { page_id } => {
                for page in &mut self.state.rune_pages {
                    page.current = page.id == *page_id;
                }
                Some("Runenseite aktiviert".into())
            }
            ClientCommand::ApplyRecommendedRune {
                name,
                primary_style_id,
                sub_style_id,
                selected_perk_ids,
            } => {
                if let Some(first) = self.state.rune_pages.first_mut() {
                    first.name = format!("SQ: {name}");
                    first.primary_style_id = *primary_style_id;
                    first.sub_style_id = *sub_style_id;
                    first.selected_perk_ids = selected_perk_ids.clone();
                    first.current = true;
                }
                for page in self.state.rune_pages.iter_mut().skip(1) {
                    page.current = false;
                }
                Some(format!("Empfohlene Runen ({name}) übernommen!"))
            }
            ClientCommand::Reroll => {
                if let Some(ref mut cs) = self.state.champ_select {
                    if cs.bench_enabled && cs.rerolls_remaining > 0 {
                        cs.rerolls_remaining -= 1;
                        let pool = [99, 81, 145, 777, 84, 555, 86];
                        if let Some(me) = cs.my_team.iter_mut().find(|p| p.is_local) {
                            let prev = me.champion_id;
                            if prev > 0 && !cs.bench_champion_ids.contains(&prev) {
                                cs.bench_champion_ids.push(prev);
                            }
                            let next = pool
                                .iter()
                                .copied()
                                .find(|&id| id != prev && !cs.bench_champion_ids.contains(&id))
                                .unwrap_or(99);
                            me.champion_id = next;
                        }
                        return Some("Champion neu gewürfelt!".into());
                    }
                }
                None
            }
            ClientCommand::BenchSwap { champion_id } => {
                if let Some(ref mut cs) = self.state.champ_select {
                    if let Some(pos) = cs.bench_champion_ids.iter().position(|&id| id == *champion_id) {
                        if let Some(me) = cs.my_team.iter_mut().find(|p| p.is_local) {
                            let prev = me.champion_id;
                            me.champion_id = *champion_id;
                            if prev > 0 {
                                cs.bench_champion_ids[pos] = prev;
                            } else {
                                cs.bench_champion_ids.remove(pos);
                            }
                            return Some("Champion von der Bank getauscht!".into());
                        }
                    }
                }
                None
            }
            ClientCommand::MockAdvance => {
                self.advance();
                None
            }
            ClientCommand::MockReset => {
                let auto_accept = self.state.auto_accept;
                *self = Self::new(auto_accept);
                Some("Mock zurückgesetzt".into())
            }
        }
    }

    pub fn advance(&mut self) {
        match self.state.phase {
            GamePhase::None | GamePhase::Disconnected => {
                self.execute(&ClientCommand::CreateLobby { queue_id: 420 });
            }
            GamePhase::Lobby => {
                self.execute(&ClientCommand::StartQueue);
            }
            GamePhase::Matchmaking => {
                self.enter_ready_check();
            }
            GamePhase::ReadyCheck => {
                self.enter_champ_select();
            }
            GamePhase::ChampSelect => {
                let next_cid = self
                    .state
                    .champ_select
                    .as_ref()
                    .and_then(|c| c.current_action.as_ref())
                    .map(|a| if a.champion_id > 0 { a.champion_id } else { 103 });
                if let Some(cid) = next_cid {
                    self.execute(&ClientCommand::LockAction {
                        action_id: 1,
                        champion_id: cid,
                    });
                } else {
                    self.state.phase = GamePhase::InProgress;
                    self.state.champ_select = None;
                }
            }
            GamePhase::InProgress | GamePhase::EndOfGame => {
                let auto_accept = self.state.auto_accept;
                *self = Self::new(auto_accept);
            }
        }
    }

    fn enter_ready_check(&mut self) {
        self.state.phase = GamePhase::ReadyCheck;
        self.state.matchmaking = None;
        self.state.ready_check = Some(ReadyCheckState {
            state: "InProgress".into(),
            timer: 0.0,
            player_response: "None".into(),
        });
    }

    fn enter_champ_select(&mut self) {
        let is_aram = self
            .state
            .lobby
            .as_ref()
            .map(|l| is_aram_queue(l.queue_id))
            .unwrap_or(false);

        self.state.phase = GamePhase::ChampSelect;
        self.state.ready_check = None;

        if is_aram {
            self.state.champ_select = Some(ChampSelectState {
                phase: "FINALIZATION".into(),
                sub_phase: "ARAM".into(),
                time_remaining_ms: 48_000,
                total_time_ms: 60_000,
                local_player_cell_id: 2,
                my_team: vec![
                    ChampSelectPlayer {
                        cell_id: 0,
                        summoner_name: "Verbündeter 1".into(),
                        assigned_position: String::new(),
                        champion_id: 99,
                        champion_pick_intent: 0,
                        spell1_id: 4,
                        spell2_id: 32,
                        is_local: false,
                        is_acting_now: false,
                    },
                    ChampSelectPlayer {
                        cell_id: 1,
                        summoner_name: "Verbündeter 2".into(),
                        assigned_position: String::new(),
                        champion_id: 122,
                        champion_pick_intent: 0,
                        spell1_id: 4,
                        spell2_id: 32,
                        is_local: false,
                        is_acting_now: false,
                    },
                    ChampSelectPlayer {
                        cell_id: 2,
                        summoner_name: "Du".into(),
                        assigned_position: String::new(),
                        champion_id: 103,
                        champion_pick_intent: 0,
                        spell1_id: 4,
                        spell2_id: 32,
                        is_local: true,
                        is_acting_now: false,
                    },
                    ChampSelectPlayer {
                        cell_id: 3,
                        summoner_name: "JinxMain".into(),
                        assigned_position: String::new(),
                        champion_id: 222,
                        champion_pick_intent: 0,
                        spell1_id: 4,
                        spell2_id: 7,
                        is_local: false,
                        is_acting_now: false,
                    },
                    ChampSelectPlayer {
                        cell_id: 4,
                        summoner_name: "ThreshHook".into(),
                        assigned_position: String::new(),
                        champion_id: 412,
                        champion_pick_intent: 0,
                        spell1_id: 4,
                        spell2_id: 32,
                        is_local: false,
                        is_acting_now: false,
                    },
                ],
                their_team: Vec::new(),
                bans: ChampSelectBans {
                    my_team_bans: Vec::new(),
                    their_team_bans: Vec::new(),
                },
                current_action: None,
                my_pick_action_id: None,
                spell1_id: 4,
                spell2_id: 32,
                bench_enabled: true,
                bench_champion_ids: vec![81, 157, 51, 238],
                rerolls_remaining: 2,
                recommended_runes: mock_recommended_runes(),
            });
            return;
        }

        self.state.champ_select = Some(ChampSelectState {
            phase: "BAN_PICK".into(),
            sub_phase: "BAN_YOUR_TURN".into(),
            time_remaining_ms: 27_000,
            total_time_ms: 27_000,
            local_player_cell_id: 2,
            my_team: vec![
                ChampSelectPlayer {
                    cell_id: 0,
                    summoner_name: "Verbündeter 1".into(),
                    assigned_position: "TOP".into(),
                    champion_id: 122,
                    champion_pick_intent: 0,
                    spell1_id: 4,
                    spell2_id: 12,
                    is_local: false,
                    is_acting_now: false,
                },
                ChampSelectPlayer {
                    cell_id: 1,
                    summoner_name: "Verbündeter 2".into(),
                    assigned_position: "JUNGLE".into(),
                    champion_id: 64,
                    champion_pick_intent: 0,
                    spell1_id: 4,
                    spell2_id: 11,
                    is_local: false,
                    is_acting_now: false,
                },
                ChampSelectPlayer {
                    cell_id: 2,
                    summoner_name: "Du".into(),
                    assigned_position: "MIDDLE".into(),
                    champion_id: 0,
                    champion_pick_intent: 103,
                    spell1_id: 4,
                    spell2_id: 14,
                    is_local: true,
                    is_acting_now: true,
                },
                ChampSelectPlayer {
                    cell_id: 3,
                    summoner_name: "JinxMain".into(),
                    assigned_position: "BOTTOM".into(),
                    champion_id: 222,
                    champion_pick_intent: 0,
                    spell1_id: 4,
                    spell2_id: 7,
                    is_local: false,
                    is_acting_now: false,
                },
                ChampSelectPlayer {
                    cell_id: 4,
                    summoner_name: "ThreshHook".into(),
                    assigned_position: "UTILITY".into(),
                    champion_id: 412,
                    champion_pick_intent: 0,
                    spell1_id: 4,
                    spell2_id: 14,
                    is_local: false,
                    is_acting_now: false,
                },
            ],
            their_team: vec![
                ChampSelectPlayer {
                    cell_id: 5,
                    summoner_name: "Gegner 1".into(),
                    assigned_position: "TOP".into(),
                    champion_id: 266,
                    champion_pick_intent: 0,
                    spell1_id: 4,
                    spell2_id: 12,
                    is_local: false,
                    is_acting_now: false,
                },
                ChampSelectPlayer {
                    cell_id: 6,
                    summoner_name: "Gegner 2".into(),
                    assigned_position: "JUNGLE".into(),
                    champion_id: 254,
                    champion_pick_intent: 0,
                    spell1_id: 4,
                    spell2_id: 11,
                    is_local: false,
                    is_acting_now: false,
                },
                ChampSelectPlayer {
                    cell_id: 7,
                    summoner_name: "Gegner 3".into(),
                    assigned_position: "MIDDLE".into(),
                    champion_id: 0,
                    champion_pick_intent: 0,
                    spell1_id: 4,
                    spell2_id: 14,
                    is_local: false,
                    is_acting_now: false,
                },
                ChampSelectPlayer {
                    cell_id: 8,
                    summoner_name: "Gegner 4".into(),
                    assigned_position: "BOTTOM".into(),
                    champion_id: 51,
                    champion_pick_intent: 0,
                    spell1_id: 4,
                    spell2_id: 7,
                    is_local: false,
                    is_acting_now: false,
                },
                ChampSelectPlayer {
                    cell_id: 9,
                    summoner_name: "Gegner 5".into(),
                    assigned_position: "UTILITY".into(),
                    champion_id: 89,
                    champion_pick_intent: 0,
                    spell1_id: 4,
                    spell2_id: 14,
                    is_local: false,
                    is_acting_now: false,
                },
            ],
            bans: ChampSelectBans {
                my_team_bans: vec![
                    BanEntry { champion_id: 238, completed: true, is_local: false },
                    BanEntry { champion_id: 157, completed: false, is_local: false },
                ],
                their_team_bans: vec![
                    BanEntry { champion_id: 555, completed: true, is_local: false },
                    BanEntry { champion_id: 104, completed: true, is_local: false },
                ],
            },
            current_action: Some(ChampSelectAction {
                id: 1,
                actor_cell_id: 2,
                action_type: "ban".into(),
                champion_id: 238,
                completed: false,
                is_in_progress: true,
            }),
            my_pick_action_id: Some(2),
            spell1_id: 4,
            spell2_id: 14,
            bench_enabled: false,
            bench_champion_ids: Vec::new(),
            rerolls_remaining: 0,
            recommended_runes: mock_recommended_runes(),
        });
    }
}

fn mock_recommended_runes() -> Vec<RecommendedRunePage> {
    vec![
        RecommendedRunePage {
            title: "Elektrisieren".into(),
            keystone_id: 8112,
            primary_style_id: 8100,
            sub_style_id: 8200,
            selected_perk_ids: vec![8112, 8126, 8138, 8135, 8226, 8210, 5008, 5008, 5001],
        },
        RecommendedRunePage {
            title: "Arkaner Komet".into(),
            keystone_id: 8229,
            primary_style_id: 8200,
            sub_style_id: 8300,
            selected_perk_ids: vec![8229, 8226, 8210, 8237, 8345, 8347, 5007, 5008, 5001],
        },
        RecommendedRunePage {
            title: "Erstschlag".into(),
            keystone_id: 8369,
            primary_style_id: 8300,
            sub_style_id: 8100,
            selected_perk_ids: vec![8369, 8304, 8345, 8347, 8126, 8135, 5008, 5008, 5001],
        },
    ]
}
