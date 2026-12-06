use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum AppMode {
    Live,
    Mock,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum GamePhase {
    Disconnected,
    None,
    Lobby,
    Matchmaking,
    ReadyCheck,
    ChampSelect,
    InProgress,
    EndOfGame,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SummonerInfo {
    pub display_name: String,
    pub tag_line: String,
    pub profile_icon_id: i64,
    pub summoner_level: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FriendInfo {
    pub puuid: String,
    pub game_name: String,
    pub tag_line: String,
    pub availability: String,
    pub status_message: String,
    pub icon: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LobbyMember {
    pub puuid: String,
    pub summoner_name: String,
    pub is_leader: bool,
    pub is_local: bool,
    pub first_position_preference: String,
    pub second_position_preference: String,
    pub ready: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LobbyState {
    pub queue_id: i64,
    pub queue_name: String,
    pub show_position_selector: bool,
    pub can_start_activity: bool,
    pub is_custom: bool,
    pub members: Vec<LobbyMember>,
    pub invited_names: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MatchmakingState {
    pub time_in_queue: f64,
    pub estimated_queue_time: f64,
    pub search_state: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ReadyCheckState {
    pub state: String,
    pub timer: f64,
    pub player_response: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ChampSelectPlayer {
    pub cell_id: i64,
    pub summoner_name: String,
    pub assigned_position: String,
    pub champion_id: i64,
    pub champion_pick_intent: i64,
    pub spell1_id: i64,
    pub spell2_id: i64,
    pub is_local: bool,
    pub is_acting_now: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BanEntry {
    pub champion_id: i64,
    pub completed: bool,
    pub is_local: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ChampSelectBans {
    pub my_team_bans: Vec<BanEntry>,
    pub their_team_bans: Vec<BanEntry>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ChampSelectAction {
    pub id: i64,
    pub actor_cell_id: i64,
    pub action_type: String,
    pub champion_id: i64,
    pub completed: bool,
    pub is_in_progress: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RecommendedRunePage {
    pub title: String,
    pub keystone_id: i64,
    pub primary_style_id: i64,
    pub sub_style_id: i64,
    pub selected_perk_ids: Vec<i64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ChampSelectState {
    pub phase: String,
    pub sub_phase: String,
    pub time_remaining_ms: i64,
    pub total_time_ms: i64,
    pub local_player_cell_id: i64,
    pub my_team: Vec<ChampSelectPlayer>,
    pub their_team: Vec<ChampSelectPlayer>,
    pub bans: ChampSelectBans,
    pub current_action: Option<ChampSelectAction>,
    pub my_pick_action_id: Option<i64>,
    pub spell1_id: i64,
    pub spell2_id: i64,
    pub bench_enabled: bool,
    pub bench_champion_ids: Vec<i64>,
    pub rerolls_remaining: i64,
    pub recommended_runes: Vec<RecommendedRunePage>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RunePage {
    pub id: i64,
    pub name: String,
    pub primary_style_id: i64,
    pub sub_style_id: i64,
    pub selected_perk_ids: Vec<i64>,
    pub current: bool,
    pub is_editable: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AppState {
    pub mode: AppMode,
    pub lcu_connected: bool,
    pub auto_accept: bool,
    pub phase: GamePhase,
    pub summoner: Option<SummonerInfo>,
    pub friends: Vec<FriendInfo>,
    pub lobby: Option<LobbyState>,
    pub matchmaking: Option<MatchmakingState>,
    pub ready_check: Option<ReadyCheckState>,
    pub champ_select: Option<ChampSelectState>,
    pub rune_pages: Vec<RunePage>,
}

impl Default for AppState {
    fn default() -> Self {
        Self {
            mode: AppMode::Live,
            lcu_connected: false,
            auto_accept: false,
            phase: GamePhase::Disconnected,
            summoner: None,
            friends: Vec::new(),
            lobby: None,
            matchmaking: None,
            ready_check: None,
            champ_select: None,
            rune_pages: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ServerMessage {
    StateSync { state: AppState },
    Toast { level: String, message: String },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ClientCommand {
    SetAutoAccept {
        enabled: bool,
    },
    CreateLobby {
        #[serde(rename = "queueId")]
        queue_id: i64,
    },
    LeaveLobby,
    SetPositions {
        #[serde(rename = "firstPreference")]
        first_preference: String,
        #[serde(rename = "secondPreference")]
        second_preference: String,
    },
    InviteFriend {
        puuid: String,
        #[serde(rename = "gameName")]
        game_name: String,
    },
    StartQueue,
    CancelQueue,
    AcceptReadyCheck,
    DeclineReadyCheck,
    HoverChampion {
        #[serde(rename = "actionId")]
        action_id: i64,
        #[serde(rename = "championId")]
        champion_id: i64,
    },
    LockAction {
        #[serde(rename = "actionId")]
        action_id: i64,
        #[serde(rename = "championId")]
        champion_id: i64,
    },
    SetSummonerSpells {
        #[serde(rename = "spell1Id")]
        spell1_id: i64,
        #[serde(rename = "spell2Id")]
        spell2_id: i64,
    },
    SelectRunePage {
        #[serde(rename = "pageId")]
        page_id: i64,
    },
    ApplyRecommendedRune {
        name: String,
        #[serde(rename = "primaryStyleId")]
        primary_style_id: i64,
        #[serde(rename = "subStyleId")]
        sub_style_id: i64,
        #[serde(rename = "selectedPerkIds")]
        selected_perk_ids: Vec<i64>,
    },
    Reroll,
    BenchSwap {
        #[serde(rename = "championId")]
        champion_id: i64,
    },
    MockAdvance,
    MockReset,
}

pub fn queue_name_from_id(queue_id: i64) -> String {
    match queue_id {
        400 => "Normal Draft Pick".to_string(),
        420 => "Ranked Solo/Duo".to_string(),
        440 => "Ranked Flex".to_string(),
        450 => "ARAM".to_string(),
        2400 => "ARAM: Mayhem".to_string(),
        _ => format!("Queue #{queue_id}"),
    }
}

pub fn is_aram_queue(queue_id: i64) -> bool {
    matches!(queue_id, 450 | 2400)
}
