import { useEffect, useState } from "react";
import { FastForward, Radio, RotateCcw, Sparkles, Wifi, WifiOff } from "lucide-react";
import { useSocket } from "./api/useSocket";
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

export function App() {
  const { token, setToken, connected, authError, state, toasts, send } = useSocket();
  const [ddVersion, setDdVersion] = useState(FALLBACK_VERSION);
  const [champions, setChampions] = useState<ChampionEntry[]>(FALLBACK_CHAMPIONS);
  const [runeIcons, setRuneIcons] = useState<Record<number, RuneIconEntry>>({});

  useEffect(() => {
    loadDDragonData().then(({ version, champions: list, runeIcons: rIcons }) => {
      setDdVersion(version);
      setChampions(list);
      setRuneIcons(rIcons);
    });
  }, []);

  if (!token || (!connected && !state)) {
    return (
      <div className="mx-auto flex min-h-dvh max-w-md flex-col">
        <PairingView initialToken={token} error={authError} onConnect={setToken} />
      </div>
    );
  }

  return (
    <div className="mx-auto flex min-h-dvh max-w-md flex-col">
      {/* Top Hextech Header */}
      <header className="sticky top-0 z-30 border-b border-[#785A28]/60 bg-[#010A13]/92 px-3.5 py-2.5 backdrop-blur-md">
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
                <span>{connected ? "Verbunden" : "Verbinde neu..."}</span>
              </div>
            </div>
          </div>

          <div className="flex items-center gap-1.5">
            {state?.mode === "mock" && (
              <>
                <button
                  onClick={() => send({ type: "mock_advance" })}
                  title="Nächste Mock-Phase"
                  className="rounded border border-[#0AC8B9]/60 bg-[#0AC8B9]/15 p-1.5 text-[#0AC8B9]"
                >
                  <FastForward className="h-3.5 w-3.5" />
                </button>
                <button
                  onClick={() => send({ type: "mock_reset" })}
                  title="Mock zurücksetzen"
                  className="rounded border border-[#785A28]/60 bg-[#091428] p-1.5 text-[#A09B8C]"
                >
                  <RotateCcw className="h-3.5 w-3.5" />
                </button>
              </>
            )}

            <button
              onClick={() =>
                send({ type: "set_auto_accept", enabled: !(state?.autoAccept ?? false) })
              }
              className={`rounded border px-2 py-1 text-[10px] font-bold tracking-wider uppercase transition ${
                state?.autoAccept
                  ? "border-[#0AC8B9] bg-[#0AC8B9]/20 text-[#0AC8B9]"
                  : "border-[#785A28]/60 bg-[#091428] text-[#A09B8C]"
              }`}
            >
              Auto
            </button>
          </div>
        </div>
      </header>

      {/* Main Phase Content */}
      <main className="flex flex-1 flex-col">
        {!state || !state.lcuConnected || state.phase === "Disconnected" ? (
          <div className="flex flex-1 flex-col items-center justify-center px-6 text-center">
            <div className="hex-card w-full rounded-lg p-6">
              <Sparkles className="mx-auto h-8 w-8 text-[#C8AA6E]" />
              <h2 className="font-hextech mt-3 text-lg font-bold text-[#F0E6D2]">
                WARTE AUF LEAGUE CLIENT
              </h2>
              <p className="mt-2 text-xs text-[#A09B8C]">
                Starte League of Legends auf deinem PC oder aktiviere im Desktop-Client den{" "}
                <strong className="text-[#0AC8B9]">Mock-Modus</strong> zum Testen.
              </p>
            </div>
          </div>
        ) : state.phase === "ReadyCheck" && state.readyCheck ? (
          <ReadyCheckView readyCheck={state.readyCheck} onSend={send} />
        ) : state.phase === "ChampSelect" && state.champSelect ? (
          <ChampSelectView
            champSelect={state.champSelect}
            runePages={state.runePages}
            champions={champions}
            runeIcons={runeIcons}
            ddVersion={ddVersion}
            onSend={send}
          />
        ) : (state.phase === "Lobby" || state.phase === "Matchmaking") && state.lobby ? (
          <LobbyView
            lobby={state.lobby}
            matchmaking={state.matchmaking}
            friends={state.friends}
            ddVersion={ddVersion}
            onSend={send}
          />
        ) : state.phase === "InProgress" ? (
          <div className="flex flex-1 flex-col items-center justify-center px-6 text-center">
            <div className="hex-card w-full rounded-lg p-6">
              <div className="mx-auto mb-3 flex h-14 w-14 items-center justify-center rounded-full border-2 border-[#0AC8B9] bg-[#0AC8B9]/15">
                <Sparkles className="h-6 w-6 text-[#0AC8B9]" />
              </div>
              <h2 className="font-hextech text-xl font-bold text-[#F0E6D2]">
                MATCH LÄUFT
              </h2>
              <p className="mt-2 text-xs text-[#A09B8C]">
                Viel Erfolg in der Kluft der Beschwörer! Nach dem Spiel kannst du hier direkt die
                nächste Queue starten.
              </p>
            </div>
          </div>
        ) : (
          <ModeSelectView onSend={send} />
        )}
      </main>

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
