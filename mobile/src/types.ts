export type AppMode = "live" | "mock";

export type GamePhase =
  | "Disconnected"
  | "None"
  | "Lobby"
  | "Matchmaking"
  | "ReadyCheck"
  | "ChampSelect"
  | "InProgress"
  | "EndOfGame";

export interface SummonerInfo {
  displayName: string;
  tagLine: string;
  profileIconId: number;
  summonerLevel: number;
}

export interface FriendInfo {
  puuid: string;
  gameName: string;
  tagLine: string;
  availability: string;
  statusMessage: string;
  icon: number;
}

export interface LobbyMember {
  puuid: string;
  summonerName: string;
  isLeader: boolean;
  isLocal: boolean;
  firstPositionPreference: string;
  secondPositionPreference: string;
  ready: boolean;
}

export interface LobbyState {
  queueId: number;
  queueName: string;
  showPositionSelector: boolean;
  canStartActivity: boolean;
  isCustom: boolean;
  members: LobbyMember[];
  invitedNames: string[];
}

export interface MatchmakingState {
  timeInQueue: number;
  estimatedQueueTime: number;
  searchState: string;
}

export interface ReadyCheckState {
  state: string;
  timer: number;
  playerResponse: string;
}

export interface ChampSelectPlayer {
  cellId: number;
  summonerName: string;
  assignedPosition: string;
  championId: number;
  championPickIntent: number;
  spell1Id: number;
  spell2Id: number;
  isLocal: boolean;
  isActingNow: boolean;
}

export interface BanEntry {
  championId: number;
  completed: boolean;
  isLocal: boolean;
}

export interface ChampSelectBans {
  myTeamBans: BanEntry[];
  theirTeamBans: BanEntry[];
}

export interface ChampSelectAction {
  id: number;
  actorCellId: number;
  actionType: string; // "ban" | "pick"
  championId: number;
  completed: boolean;
  isInProgress: boolean;
}

export interface RecommendedRunePage {
  title: string;
  keystoneId: number;
  primaryStyleId: number;
  subStyleId: number;
  selectedPerkIds: number[];
}

export interface ChampSelectState {
  phase: string;
  subPhase: string;
  timeRemainingMs: number;
  totalTimeMs: number;
  localPlayerCellId: number;
  myTeam: ChampSelectPlayer[];
  theirTeam: ChampSelectPlayer[];
  bans: ChampSelectBans;
  currentAction: ChampSelectAction | null;
  myPickActionId: number | null;
  spell1Id: number;
  spell2Id: number;
  benchEnabled: boolean;
  benchChampionIds: number[];
  rerollsRemaining: number;
  recommendedRunes: RecommendedRunePage[];
}

export interface RunePage {
  id: number;
  name: string;
  primaryStyleId: number;
  subStyleId: number;
  selectedPerkIds: number[];
  current: boolean;
  isEditable: boolean;
}

export interface AppState {
  mode: AppMode;
  lcuConnected: boolean;
  autoAccept: boolean;
  phase: GamePhase;
  summoner: SummonerInfo | null;
  friends: FriendInfo[];
  lobby: LobbyState | null;
  matchmaking: MatchmakingState | null;
  readyCheck: ReadyCheckState | null;
  champSelect: ChampSelectState | null;
  runePages: RunePage[];
}

export type ServerMessage =
  | { type: "state_sync"; state: AppState }
  | { type: "toast"; level: "info" | "success" | "error"; message: string };

export type ClientCommand =
  | { type: "set_auto_accept"; enabled: boolean }
  | { type: "create_lobby"; queueId: number }
  | { type: "leave_lobby" }
  | { type: "set_positions"; firstPreference: string; secondPreference: string }
  | { type: "invite_friend"; puuid: string; gameName: string }
  | { type: "start_queue" }
  | { type: "cancel_queue" }
  | { type: "accept_ready_check" }
  | { type: "decline_ready_check" }
  | { type: "hover_champion"; actionId: number; championId: number }
  | { type: "lock_action"; actionId: number; championId: number }
  | { type: "set_summoner_spells"; spell1Id: number; spell2Id: number }
  | { type: "select_rune_page"; pageId: number }
  | {
      type: "apply_recommended_rune";
      name: string;
      primaryStyleId: number;
      subStyleId: number;
      selectedPerkIds: number[];
    }
  | { type: "reroll" }
  | { type: "bench_swap"; championId: number }
  | { type: "mock_advance" }
  | { type: "mock_reset" };
