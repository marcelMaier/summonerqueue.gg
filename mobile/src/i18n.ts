export type Lang = "en" | "de" | "fr" | "es";

export const LANG_OPTIONS: { id: Lang; label: string; ddragon: string }[] = [
  { id: "en", label: "English", ddragon: "en_US" },
  { id: "de", label: "Deutsch", ddragon: "de_DE" },
  { id: "fr", label: "Français", ddragon: "fr_FR" },
  { id: "es", label: "Español", ddragon: "es_ES" },
];

const LANG_STORAGE_KEY = "summonerqueue_lang";

export function detectInitialLang(): Lang {
  const saved = localStorage.getItem(LANG_STORAGE_KEY) as Lang | null;
  if (saved && ["en", "de", "fr", "es"].includes(saved)) {
    return saved;
  }
  const nav = (navigator.language || "en").toLowerCase();
  if (nav.startsWith("de")) return "de";
  if (nav.startsWith("fr")) return "fr";
  if (nav.startsWith("es")) return "es";
  return "en";
}

export function saveLang(lang: Lang) {
  localStorage.setItem(LANG_STORAGE_KEY, lang);
}

export function ddragonLocale(lang: Lang): string {
  return LANG_OPTIONS.find((l) => l.id === lang)?.ddragon ?? "en_US";
}

export interface MobileStrings {
  connected: string;
  reconnecting: string;
  pairDesc: string;
  connectBtn: string;
  localFooter: string;
  authFailed: string;
  waitingLol: string;
  waitingLolDesc: string;
  matchRunning: string;
  matchRunningDesc: string;
  settings: string;
  language: string;
  keepAwake: string;
  keepAwakeActive: string;
  disconnectPin: string;
  chooseMode: string;
  createLobby: string;
  summonersRift: string;
  howlingAbyss: string;
  activeLobby: string;
  leave: string;
  roleSelect: string;
  primaryRole: string;
  secondaryRole: string;
  fillAll: string;
  fillNote: string;
  party: string;
  invite: string;
  onlineFriends: string;
  noFriends: string;
  searching: string;
  cancel: string;
  findMatch: string;
  matchFound: string;
  readyPrompt: string;
  accepted: string;
  waitingOthers: string;
  accept: string;
  decline: string;
  champions: string;
  spellsRunes: string;
  searchChamp: string;
  banAction: string;
  lockAction: string;
  benchTitle: string;
  reroll: string;
  benchEmpty: string;
  summonerSpells: string;
  recommendedRunes: string;
  oneTapApply: string;
  apply: string;
  yourRunePages: string;
  stepPlan: string;
  stepBan: string;
  stepPick: string;
  stepReady: string;
  phasePlanning: string;
  phaseBanYourTurn: string;
  phaseBanWaiting: string;
  phasePickYourTurn: string;
  phasePickAlly: string;
  phasePickEnemy: string;
  phaseFinalization: string;
  allyBans: string;
  enemyBans: string;
  bannedTag: string;
}

const DICT: Record<Lang, MobileStrings> = {
  en: {
    connected: "Connected",
    reconnecting: "Reconnecting...",
    pairDesc: "Enter the 6-digit PIN from your desktop client or scan the QR code.",
    connectBtn: "Connect",
    localFooter: "100% local on Wi-Fi • No cloud",
    authFailed: "Connection failed — check PIN or make sure the desktop client is running.",
    waitingLol: "WAITING FOR LEAGUE CLIENT",
    waitingLolDesc: "Launch League of Legends on your PC or enable Mock Mode in desktop settings.",
    matchRunning: "MATCH IN PROGRESS",
    matchRunningDesc: "Good luck on the Rift! Come back here after the game to queue again.",
    settings: "Settings",
    language: "Language",
    keepAwake: "Keep screen awake (Wake Lock)",
    keepAwakeActive: "Screen stays awake",
    disconnectPin: "Disconnect / Change PIN",
    chooseMode: "Choose Game Mode",
    createLobby: "CREATE LOBBY",
    summonersRift: "Summoner's Rift",
    howlingAbyss: "Howling Abyss",
    activeLobby: "Active Lobby",
    leave: "Leave",
    roleSelect: "ROLE SELECT",
    primaryRole: "Primary Role",
    secondaryRole: "Secondary Role",
    fillAll: "Fill (All Positions)",
    fillNote: "Fill covers all 5 positions — no secondary role needed.",
    party: "PARTY",
    invite: "Invite",
    onlineFriends: "Online Friends",
    noFriends: "No friends online.",
    searching: "Finding Match...",
    cancel: "Cancel",
    findMatch: "Find Match",
    matchFound: "MATCH FOUND",
    readyPrompt: "Ready?",
    accepted: "Accepted!",
    waitingOthers: "WAITING FOR OTHER PLAYERS...",
    accept: "Accept",
    decline: "Decline",
    champions: "Champions",
    spellsRunes: "Spells & Runes",
    searchChamp: "Search champion...",
    banAction: "Ban",
    lockAction: "Lock In",
    benchTitle: "Available Bench",
    reroll: "Reroll",
    benchEmpty: "No champions on the bench yet — reroll or swap with teammates.",
    summonerSpells: "SUMMONER SPELLS",
    recommendedRunes: "RECOMMENDED RUNES (CLIENT)",
    oneTapApply: "1-tap apply",
    apply: "Apply",
    yourRunePages: "YOUR RUNE PAGES",
    stepPlan: "Plan",
    stepBan: "Ban",
    stepPick: "Pick",
    stepReady: "Ready",
    phasePlanning: "DECLARE YOUR CHAMPION",
    phaseBanYourTurn: "YOUR TURN — BAN A CHAMPION",
    phaseBanWaiting: "BAN PHASE IN PROGRESS",
    phasePickYourTurn: "YOUR TURN — PICK A CHAMPION",
    phasePickAlly: "ALLY IS PICKING",
    phasePickEnemy: "ENEMY IS PICKING",
    phaseFinalization: "FINALIZE SPELLS & RUNES",
    allyBans: "Team Bans",
    enemyBans: "Enemy Bans",
    bannedTag: "BANNED",
  },
  de: {
    connected: "Verbunden",
    reconnecting: "Verbinde neu...",
    pairDesc: "Gib den 6-stelligen PIN aus deinem Desktop-Client ein oder scanne den QR-Code.",
    connectBtn: "Verbinden",
    localFooter: "100% lokal im WLAN • Keine Cloud",
    authFailed: "Verbindung fehlgeschlagen – PIN prüfen oder Desktop-Client starten.",
    waitingLol: "WARTE AUF LEAGUE CLIENT",
    waitingLolDesc: "Starte League of Legends auf deinem PC oder aktiviere den Mock-Modus in den Einstellungen.",
    matchRunning: "MATCH LÄUFT",
    matchRunningDesc: "Viel Erfolg in der Kluft! Nach dem Spiel kannst du hier direkt die nächste Queue starten.",
    settings: "Einstellungen",
    language: "Sprache",
    keepAwake: "Bildschirm wach halten (Wake Lock)",
    keepAwakeActive: "Bildschirm bleibt an",
    disconnectPin: "Trennen / PIN ändern",
    chooseMode: "Spielmodus wählen",
    createLobby: "LOBBY ERSTELLEN",
    summonersRift: "Kluft der Beschwörer",
    howlingAbyss: "Heulende Schlucht",
    activeLobby: "Aktive Lobby",
    leave: "Verlassen",
    roleSelect: "ROLLENWAHL",
    primaryRole: "Primäre Rolle",
    secondaryRole: "Sekundäre Rolle",
    fillAll: "Auffüllen (Alle Positionen)",
    fillNote: "Auffüllen deckt alle 5 Positionen ab — keine Zweitrolle nötig.",
    party: "GRUPPE",
    invite: "Einladen",
    onlineFriends: "Online-Freunde",
    noFriends: "Keine Freunde online.",
    searching: "Suche Match...",
    cancel: "Abbrechen",
    findMatch: "Spiel finden",
    matchFound: "SPIEL GEFUNDEN",
    readyPrompt: "Bereit?",
    accepted: "Angenommen!",
    waitingOthers: "WARTE AUF ANDERE SPIELER...",
    accept: "Annehmen",
    decline: "Ablehnen",
    champions: "Champions",
    spellsRunes: "Spells & Runen",
    searchChamp: "Champion suchen...",
    banAction: "Bannen",
    lockAction: "Einloggen",
    benchTitle: "Verfügbare Bank",
    reroll: "Neu würfeln",
    benchEmpty: "Noch keine Champions auf der Bank — würfle neu oder tausche mit deinem Team.",
    summonerSpells: "BESCHWÖRERZAUBER",
    recommendedRunes: "EMPFOHLENE RUNEN (CLIENT)",
    oneTapApply: "1-Tap übernehmen",
    apply: "Wählen",
    yourRunePages: "DEINE RUNENSEITEN",
    stepPlan: "Planen",
    stepBan: "Bannen",
    stepPick: "Picken",
    stepReady: "Bereit",
    phasePlanning: "CHAMPION VORAUSWÄHLEN",
    phaseBanYourTurn: "DU BIST DRAN — CHAMPION BANNEN",
    phaseBanWaiting: "BAN-PHASE LÄUFT",
    phasePickYourTurn: "DU BIST DRAN — CHAMPION WÄHLEN",
    phasePickAlly: "VERBÜNDETER WÄHLT",
    phasePickEnemy: "GEGNER WÄHLT",
    phaseFinalization: "LETZTE VORBEREITUNGEN",
    allyBans: "Team-Bans",
    enemyBans: "Gegner-Bans",
    bannedTag: "GEBANNT",
  },
  fr: {
    connected: "Connecté",
    reconnecting: "Reconnexion...",
    pairDesc: "Saisissez le code PIN à 6 chiffres du client PC ou scannez le QR code.",
    connectBtn: "Connecter",
    localFooter: "100% local en Wi-Fi • Sans cloud",
    authFailed: "Échec de connexion — vérifiez le PIN ou lancez le client PC.",
    waitingLol: "EN ATTENTE DU CLIENT LEAGUE",
    waitingLolDesc: "Lancez League of Legends sur votre PC ou activez le mode Démo dans les paramètres.",
    matchRunning: "PARTIE EN COURS",
    matchRunningDesc: "Bonne chance dans la Faille ! Revenez ici après la partie pour relancer.",
    settings: "Paramètres",
    language: "Langue",
    keepAwake: "Garder l'écran allumé (Wake Lock)",
    keepAwakeActive: "Écran maintenu allumé",
    disconnectPin: "Déconnecter / Changer de PIN",
    chooseMode: "Choisir un mode",
    createLobby: "CRÉER UN SALON",
    summonersRift: "Faille de l'invocateur",
    howlingAbyss: "Abîme hurlant",
    activeLobby: "Salon actif",
    leave: "Quitter",
    roleSelect: "CHOIX DES RÔLES",
    primaryRole: "Rôle principal",
    secondaryRole: "Rôle secondaire",
    fillAll: "Polyvalent (Tous les postes)",
    fillNote: "Polyvalent couvre les 5 postes — aucun rôle secondaire requis.",
    party: "GROUPE",
    invite: "Inviter",
    onlineFriends: "Amis en ligne",
    noFriends: "Aucun ami en ligne.",
    searching: "Recherche de partie...",
    cancel: "Annuler",
    findMatch: "Trouver une partie",
    matchFound: "PARTIE TROUVÉE",
    readyPrompt: "Prêt ?",
    accepted: "Accepté !",
    waitingOthers: "EN ATTENTE DES AUTRES JOUEURS...",
    accept: "Accepter",
    decline: "Refuser",
    champions: "Champions",
    spellsRunes: "Sorts & Runes",
    searchChamp: "Rechercher un champion...",
    banAction: "Bannir",
    lockAction: "Verrouiller",
    benchTitle: "Banc disponible",
    reroll: "Relancer",
    benchEmpty: "Aucun champion sur le banc pour l'instant.",
    summonerSpells: "SORTS D'INVOCATEUR",
    recommendedRunes: "RUNES RECOMMANDÉES (CLIENT)",
    oneTapApply: "Appliquer en 1 clic",
    apply: "Choisir",
    yourRunePages: "VOS PAGES DE RUNES",
    stepPlan: "Plan",
    stepBan: "Bans",
    stepPick: "Choix",
    stepReady: "Prêt",
    phasePlanning: "DÉCLAREZ VOTRE CHAMPION",
    phaseBanYourTurn: "À VOUS — BANNIR UN CHAMPION",
    phaseBanWaiting: "PHASE DE BANNISSEMENT",
    phasePickYourTurn: "À VOUS — CHOISIR UN CHAMPION",
    phasePickAlly: "UN ALLIÉ CHOISIT",
    phasePickEnemy: "L'ENNEMI CHOISIT",
    phaseFinalization: "PRÉPARATION FINALE",
    allyBans: "Bans alliés",
    enemyBans: "Bans ennemis",
    bannedTag: "BANNI",
  },
  es: {
    connected: "Conectado",
    reconnecting: "Reconectando...",
    pairDesc: "Introduce el PIN de 6 dígitos de tu cliente de PC o escanea el código QR.",
    connectBtn: "Conectar",
    localFooter: "100% local por Wi-Fi • Sin nube",
    authFailed: "Error de conexión — comprueba el PIN o inicia el cliente de PC.",
    waitingLol: "ESPERANDO AL CLIENTE DE LEAGUE",
    waitingLolDesc: "Inicia League of Legends en tu PC o activa el modo Demo en Ajustes.",
    matchRunning: "PARTIDA EN CURSO",
    matchRunningDesc: "¡Buena suerte en la Grieta! Vuelve aquí tras la partida para buscar otra cola.",
    settings: "Ajustes",
    language: "Idioma",
    keepAwake: "Mantener pantalla activa (Wake Lock)",
    keepAwakeActive: "Pantalla activa",
    disconnectPin: "Desconectar / Cambiar PIN",
    chooseMode: "Elegir modo",
    createLobby: "CREAR SALA",
    summonersRift: "Grieta del Invocador",
    howlingAbyss: "Abismo de los Lamentos",
    activeLobby: "Sala activa",
    leave: "Salir",
    roleSelect: "SELECCIÓN DE ROL",
    primaryRole: "Rol principal",
    secondaryRole: "Rol secundario",
    fillAll: "Comodín (Todas las posiciones)",
    fillNote: "Comodín cubre las 5 posiciones — no hace falta rol secundario.",
    party: "GRUPO",
    invite: "Invitar",
    onlineFriends: "Amigos conectados",
    noFriends: "No hay amigos conectados.",
    searching: "Buscando partida...",
    cancel: "Cancelar",
    findMatch: "Buscar partida",
    matchFound: "PARTIDA ENCONTRADA",
    readyPrompt: "¿Listo?",
    accepted: "¡Aceptada!",
    waitingOthers: "ESPERANDO A OTROS JUGADORES...",
    accept: "Aceptar",
    decline: "Rechazar",
    champions: "Campeones",
    spellsRunes: "Hechizos y Runas",
    searchChamp: "Buscar campeón...",
    banAction: "Bloquear",
    lockAction: "Fijar",
    benchTitle: "Banquillo disponible",
    reroll: "Cambiar",
    benchEmpty: "Aún no hay campeones en el banquillo.",
    summonerSpells: "HECHIZOS DE INVOCADOR",
    recommendedRunes: "RUNAS RECOMENDADAS (CLIENTE)",
    oneTapApply: "Aplicar en 1 toque",
    apply: "Elegir",
    yourRunePages: "TUS PÁGINAS DE RUNAS",
    stepPlan: "Plan",
    stepBan: "Bloqueo",
    stepPick: "Selección",
    stepReady: "Listo",
    phasePlanning: "DECLARA TU CAMPEÓN",
    phaseBanYourTurn: "TU TURNO — BLOQUEA UN CAMPEÓN",
    phaseBanWaiting: "FASE DE BLOQUEO",
    phasePickYourTurn: "TU TURNO — ELIGE UN CAMPEÓN",
    phasePickAlly: "ALIADO ELIGIENDO",
    phasePickEnemy: "ENEMIGO ELIGIENDO",
    phaseFinalization: "PREPARACIÓN FINAL",
    allyBans: "Bans aliados",
    enemyBans: "Bans enemigos",
    bannedTag: "BLOQ.",
  },
};

export function useStrings(lang: Lang): MobileStrings {
  return DICT[lang] ?? DICT.en;
}
