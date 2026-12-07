import { useEffect, useState } from "react";
import { FastForward, LogOut, Radio, RotateCcw, Settings, Sparkles, Sun, Wifi, WifiOff, X } from "lucide-react";
import { useSocket } from "./api/useSocket";
import { useWakeLock } from "./api/useWakeLock";
import { ChampSelectView } from "./components/ChampSelectView";
import { LobbyView } from "./components/LobbyView";
import { ModeSelectView } from "./components/ModeSelectView";
import { PairingView } from "./components/PairingView";
import { ReadyCheckView } from "./components/ReadyCheckView";
import {
  FALLBACK_CHAMPIONS,
  FALLBACK_VERSION,
  loadDDragonData,
  profileIconUrl,
  type ChampionEntry,
  type RuneIconEntry,
} from "./data/ddragon";
import {
  LANG_OPTIONS,
  ddragonLocale,
  detectInitialLang,
  saveLang,
  useStrings,
  type Lang,
} from "./i18n";

export function App() {
  const [lang, setLangState] = useState<Lang>(detectInitialLang);
  const strings = useStrings(lang);
  const { token, setToken, connected, authError, state, toasts, send } = useSocket(
    strings.authFailed
  );
  const [ddVersion, setDdVersion] = useState(FALLBACK_VERSION);
  const [champions, setChampions] = useState<ChampionEntry[]>(FALLBACK_CHAMPIONS);
  const [runeIcons, setRuneIcons] = useState<Record<number, RuneIconEntry>>({});
  const [showSettings, setShowSettings] = useState(false);
  const [wakeLockEnabled, setWakeLockEnabled] = useState<boolean>(
    () => localStorage.getItem("summonerqueue_wakelock") !== "0"
  );
  const wakeLock = useWakeLock(wakeLockEnabled && connected);

  const toggleWakeLock = () => {
    setWakeLockEnabled((prev) => {
      const next = !prev;
      localStorage.setItem("summonerqueue_wakelock", next ? "1" : "0");
      return next;
    });
  };

  const handleChangeLang = (next: Lang) => {
    setLangState(next);
    saveLang(next);
  };

  useEffect(() => {
    loadDDragonData(ddragonLocale(lang)).then(({ version, champions: list, runeIcons: rIcons }) => {
      setDdVersion(version);
      setChampions(list);
      setRuneIcons(rIcons);
    });
  }, [lang]);

  if (!token || (!connected && !state)) {
    return (
      <div className="mx-auto flex min-h-dvh max-w-md flex-col">
        <PairingView
          initialToken={token}
          error={authError}
          lang={lang}
          strings={strings}
          onChangeLang={handleChangeLang}
          onConnect={setToken}
        />
      </div>
    );
  }

  return (
    <div className="mx-auto flex min-h-dvh max-w-md flex-col">
      {/* Top Hextech Header */}
      <header className="sticky top-0 z-30 border-b border-[#785A28]/60 bg-[#010A13]/95 px-3.5 py-2.5 backdrop-blur-md">
        <div className="flex items-center justify-between gap-2">
          <div className="flex min-w-0 items-center gap-2.5">
            {state?.summoner ? (
              <img
                src={profileIconUrl(ddVersion, state.summoner.profileIconId)}
                alt=""
                className="h-9 w-9 rounded-full border-2 border-[#C8AA6E]"
              />
            ) : (
              <div className="flex h-9 w-9 items-center justify-center rounded-full border border-[#785A28] bg-[#091428]">
                <Radio className="h-4 w-4 text-[#0AC8B9]" />
              </div>
            )}
            <div className="min-w-0">
              <div className="flex items-center gap-1.5">
                <p className="truncate text-sm font-bold text-[#F0E6D2]">
                  {state?.summoner
                    ? `${state.summoner.displayName}#${state.summoner.tagLine}`
                    : "SummonerQueue"}
                </p>
                {state?.mode === "mock" && (
                  <span className="rounded bg-[#0AC8B9]/20 px-1.5 py-0.5 text-[9px] font-bold text-[#0AC8B9]">
                    MOCK
                  </span>
                )}
              </div>
              <div className="flex items-center gap-1 text-[10px] text-[#A09B8C]">
                {connected ? (
                  <Wifi className="h-3 w-3 text-[#0AC8B9]" />
                ) : (
                  <WifiOff className="h-3 w-3 text-[#D13639]" />
                )}
                <span>{connected ? strings.connected : strings.reconnecting}</span>
                {wakeLock.active && (
                  <span
                    title={strings.keepAwakeActive}
                    className="ml-1 inline-flex items-center text-[#C8AA6E]"
                  >
                    <Sun className="h-3 w-3" />
                  </span>
                )}
              </div>
            </div>
          </div>

          <div className="flex items-center gap-1.5">
            {state?.mode === "mock" && (
              <>
                <button
                  onClick={() => send({ type: "mock_advance" })}
                  className="rounded border border-[#0AC8B9]/60 bg-[#0AC8B9]/15 p-1.5 text-[#0AC8B9]"
                >
                  <FastForward className="h-3.5 w-3.5" />
                </button>
                <button
                  onClick={() => send({ type: "mock_reset" })}
                  className="rounded border border-[#785A28]/60 bg-[#091428] p-1.5 text-[#A09B8C]"
                >
                  <RotateCcw className="h-3.5 w-3.5" />
                </button>
              </>
            )}

            <button
              onClick={() => setShowSettings((v) => !v)}
              aria-label={strings.settings}
              className={`rounded border p-1.5 transition ${
                showSettings
                  ? "border-[#0AC8B9] bg-[#0AC8B9]/20 text-[#0AC8B9]"
                  : "border-[#785A28]/60 bg-[#091428] text-[#C8AA6E]"
              }`}
            >
              {showSettings ? <X className="h-4 w-4" /> : <Settings className="h-4 w-4" />}
            </button>
          </div>
        </div>
      </header>

      {/* Mobile Settings View (behind Gear icon) */}
      {showSettings ? (
        <main className="flex flex-1 flex-col gap-4 px-4 py-5">
          <h2 className="font-hextech text-lg font-bold text-[#F0E6D2]">
            {strings.settings.toUpperCase()}
          </h2>

          <div className="hex-card space-y-4 rounded-lg p-4">
            <div>
              <p className="mb-2 text-xs font-semibold tracking-wider text-[#C8AA6E] uppercase">
                {strings.language}
              </p>
              <div className="grid grid-cols-2 gap-2">
                {LANG_OPTIONS.map((opt) => (
                  <button
                    key={opt.id}
                    onClick={() => handleChangeLang(opt.id)}
                    className={`rounded border py-2 text-xs font-semibold transition ${
                      lang === opt.id
                        ? "border-[#0AC8B9] bg-[#0AC8B9]/20 text-[#F0E6D2]"
                        : "border-[#785A28]/50 bg-[#010A13]/80 text-[#A09B8C]"
                    }`}
                  >
                    {opt.label}
                  </button>
                ))}
              </div>
            </div>

            <div className="flex items-center justify-between border-t border-[#785A28]/40 pt-3">
              <div className="flex items-center gap-2">
                <Sun className="h-4 w-4 text-[#C8AA6E]" />
                <span className="text-sm text-[#F0E6D2]">{strings.keepAwake}</span>
              </div>
              <button
                onClick={toggleWakeLock}
                className={`rounded border px-3 py-1 text-xs font-bold uppercase ${
                  wakeLockEnabled
                    ? "border-[#0AC8B9] bg-[#0AC8B9]/20 text-[#0AC8B9]"
                    : "border-[#785A28]/60 bg-[#010A13] text-[#A09B8C]"
                }`}
              >
                {wakeLockEnabled ? "ON" : "OFF"}
              </button>
            </div>

            <div className="border-t border-[#785A28]/40 pt-3">
              <button
                onClick={() => {
                  setShowSettings(false);
                  setToken("");
                }}
                className="flex w-full items-center justify-center gap-2 rounded border border-[#D13639]/60 bg-[#D13639]/15 py-2.5 text-xs font-semibold text-[#F0E6D2]"
              >
                <LogOut className="h-3.5 w-3.5" />
                <span>{strings.disconnectPin}</span>
              </button>
            </div>
          </div>
        </main>
      ) : (
        <main className="flex flex-1 flex-col">
          {!state || !state.lcuConnected || state.phase === "Disconnected" ? (
            <div className="flex flex-1 flex-col items-center justify-center px-6 text-center">
              <div className="hex-card w-full rounded-lg p-6">
                <Sparkles className="mx-auto h-8 w-8 text-[#C8AA6E]" />
                <h2 className="font-hextech mt-3 text-lg font-bold text-[#F0E6D2]">
                  {strings.waitingLol}
                </h2>
                <p className="mt-2 text-xs text-[#A09B8C]">{strings.waitingLolDesc}</p>
              </div>
            </div>
          ) : state.phase === "ReadyCheck" && state.readyCheck ? (
            <ReadyCheckView readyCheck={state.readyCheck} strings={strings} onSend={send} />
          ) : state.phase === "ChampSelect" && state.champSelect ? (
            <ChampSelectView
              champSelect={state.champSelect}
              runePages={state.runePages}
              champions={champions}
              runeIcons={runeIcons}
              ddVersion={ddVersion}
              strings={strings}
              onSend={send}
            />
          ) : (state.phase === "Lobby" || state.phase === "Matchmaking") && state.lobby ? (
            <LobbyView
              lobby={state.lobby}
              matchmaking={state.matchmaking}
              friends={state.friends}
              ddVersion={ddVersion}
              strings={strings}
              onSend={send}
            />
          ) : state.phase === "InProgress" ? (
            <div className="flex flex-1 flex-col items-center justify-center px-6 text-center">
              <div className="hex-card w-full rounded-lg p-6">
                <div className="mx-auto mb-3 flex h-14 w-14 items-center justify-center rounded-full border-2 border-[#0AC8B9] bg-[#0AC8B9]/15">
                  <Sparkles className="h-6 w-6 text-[#0AC8B9]" />
                </div>
                <h2 className="font-hextech text-xl font-bold text-[#F0E6D2]">
                  {strings.matchRunning}
                </h2>
                <p className="mt-2 text-xs text-[#A09B8C]">{strings.matchRunningDesc}</p>
              </div>
            </div>
          ) : (
            <ModeSelectView strings={strings} onSend={send} />
          )}
        </main>
      )}

      {/* Toasts */}
      {toasts.length > 0 && (
        <div className="pointer-events-none fixed top-16 right-4 left-4 z-50 mx-auto flex max-w-md flex-col gap-2">
          {toasts.map((t) => (
            <div
              key={t.id}
              className={`rounded border px-3.5 py-2 text-xs font-medium shadow-lg backdrop-blur-md ${
                t.level === "error"
                  ? "border-[#D13639] bg-[#3B0D11]/95 text-[#F0E6D2]"
                  : "border-[#C8AA6E]/70 bg-[#091428]/95 text-[#F0E6D2]"
              }`}
            >
              {t.message}
            </div>
          ))}
        </div>
      )}
    </div>
  );
}

export default App;
