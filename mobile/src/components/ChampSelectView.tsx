import { useEffect, useMemo, useState } from "react";
import { Ban, CheckCircle2, Dices, Search, Snowflake, Sparkles, Swords } from "lucide-react";
import {
  RUNE_TREES,
  SUMMONER_SPELLS,
  champIconUrl,
  roleIconUrl,
  spellIconUrl,
  type ChampionEntry,
  type RuneIconEntry,
} from "../data/ddragon";
import type { MobileStrings } from "../i18n";
import type { ChampSelectState, ClientCommand, RunePage } from "../types";

interface Props {
  champSelect: ChampSelectState;
  runePages: RunePage[];
  champions: ChampionEntry[];
  runeIcons: Record<number, RuneIconEntry>;
  ddVersion: string;
  strings: MobileStrings;
  onSend: (cmd: ClientCommand) => void;
}

export function ChampSelectView({
  champSelect,
  runePages,
  champions,
  runeIcons,
  ddVersion,
  strings,
  onSend,
}: Props) {
  const isAram = champSelect.benchEnabled;
  const [tab, setTab] = useState<"champions" | "loadout">(isAram ? "loadout" : "champions");
  const [query, setQuery] = useState("");
  const [selectedChampId, setSelectedChampId] = useState<number>(
    champSelect.currentAction?.championId || 0
  );
  const [pickingSpellSlot, setPickingSpellSlot] = useState<1 | 2 | null>(null);
  const [liveMsLeft, setLiveMsLeft] = useState<number>(champSelect.timeRemainingMs);

  // Smooth live countdown anchored to every server sync
  useEffect(() => {
    const syncedAt = Date.now();
    const baseMs = champSelect.timeRemainingMs;
    setLiveMsLeft(baseMs);
    const id = window.setInterval(() => {
      const elapsed = Date.now() - syncedAt;
      setLiveMsLeft(Math.max(0, baseMs - elapsed));
    }, 250);
    return () => window.clearInterval(id);
  }, [champSelect.timeRemainingMs, champSelect.phase, champSelect.currentAction?.id]);

  // Reset local selection when transitioning between actions (e.g. Ban -> Wait -> Pick)
  useEffect(() => {
    const localPlayer = champSelect.myTeam.find((p) => p.isLocal);
    const nextDefault =
      champSelect.currentAction?.championId ||
      localPlayer?.championId ||
      localPlayer?.championPickIntent ||
      0;
    setSelectedChampId(nextDefault);
  }, [champSelect.currentAction?.id, champSelect.currentAction?.actionType]);

  const champMap = useMemo(() => {
    const map = new Map<number, ChampionEntry>();
    for (const c of champions) map.set(c.id, c);
    return map;
  }, [champions]);

  const filteredChampions = useMemo(() => {
    const q = query.trim().toLowerCase();
    if (!q) return champions;
    return champions.filter((c) => c.name.toLowerCase().includes(q));
  }, [champions, query]);

  const currentAction = champSelect.currentAction;
  const isBanning = currentAction?.actionType === "ban";
  const isPicking = currentAction?.actionType === "pick";
  const canPreSelect = !currentAction && !isAram && champSelect.myPickActionId !== null;
  const localPlayer = champSelect.myTeam.find((p) => p.isLocal);
  const activeChampId =
    selectedChampId ||
    currentAction?.championId ||
    localPlayer?.championPickIntent ||
    localPlayer?.championId ||
    0;
  const activeChamp = champMap.get(activeChampId);

  const secondsLeft = Math.max(0, Math.ceil(liveMsLeft / 1000));
  const progressPct = Math.max(
    0,
    Math.min(100, (liveMsLeft / Math.max(1000, champSelect.totalTimeMs || 30000)) * 100)
  );

  const sub = champSelect.subPhase || champSelect.phase;
  const bannedChampIds = useMemo(() => {
    const set = new Set<number>();
    for (const b of champSelect.bans.myTeamBans) {
      if (b.completed && b.championId > 0) set.add(b.championId);
    }
    for (const b of champSelect.bans.theirTeamBans) {
      if (b.completed && b.championId > 0) set.add(b.championId);
    }
    return set;
  }, [champSelect.bans]);

  const phaseMeta = (() => {
    if (isAram) {
      return {
        title: "HEULENDE SCHLUCHT — ARAM",
        accent: "border-[#38BDF8]/60 from-[#0E243D] to-[#091428]",
        barColor: "bg-[#38BDF8]",
        badgeColor: "text-[#38BDF8]",
        stepIndex: 3,
      };
    }
    switch (sub) {
      case "PLANNING":
        return {
          title: strings.phasePlanning,
          accent: "border-[#C8AA6E]/60 from-[#1C1A12] to-[#091428]",
          barColor: "bg-[#C8AA6E]",
          badgeColor: "text-[#C8AA6E]",
          stepIndex: 0,
        };
      case "BAN_YOUR_TURN":
        return {
          title: strings.phaseBanYourTurn,
          accent: "border-[#D13639] from-[#3B0F16] to-[#091428]",
          barColor: "bg-[#D13639]",
          badgeColor: "text-[#FF6B6E]",
          stepIndex: 1,
        };
      case "BAN_WAITING":
        return {
          title: strings.phaseBanWaiting,
          accent: "border-[#D13639]/50 from-[#230E14] to-[#091428]",
          barColor: "bg-[#D13639]/80",
          badgeColor: "text-[#E88587]",
          stepIndex: 1,
        };
      case "PICK_YOUR_TURN":
        return {
          title: strings.phasePickYourTurn,
          accent: "border-[#0AC8B9] from-[#0B2D36] to-[#091428]",
          barColor: "bg-[#0AC8B9]",
          badgeColor: "text-[#0AC8B9]",
          stepIndex: 2,
        };
      case "PICK_ALLY":
        return {
          title: strings.phasePickAlly,
          accent: "border-[#0AC8B9]/50 from-[#0A1F2C] to-[#091428]",
          barColor: "bg-[#0AC8B9]/80",
          badgeColor: "text-[#0AC8B9]",
          stepIndex: 2,
        };
      case "PICK_ENEMY":
        return {
          title: strings.phasePickEnemy,
          accent: "border-[#D13639]/55 from-[#251018] to-[#091428]",
          barColor: "bg-[#D13639]/80",
          badgeColor: "text-[#F0787B]",
          stepIndex: 2,
        };
      case "FINALIZATION":
        return {
          title: strings.phaseFinalization,
          accent: "border-[#C89B3C] from-[#261E0F] to-[#091428]",
          barColor: "bg-[#C89B3C]",
          badgeColor: "text-[#C8AA6E]",
          stepIndex: 3,
        };
      default:
        return {
          title: champSelect.phase,
          accent: "border-[#785A28]/60 from-[#0E1E38] to-[#091428]",
          barColor: "bg-[#C8AA6E]",
          badgeColor: "text-[#C8AA6E]",
          stepIndex: 2,
        };
    }
  })();

  const steps = [strings.stepPlan, strings.stepBan, strings.stepPick, strings.stepReady];

  const handleSelectChamp = (cid: number) => {
    setSelectedChampId(cid);
    if (currentAction) {
      onSend({
        type: "hover_champion",
        actionId: currentAction.id,
        championId: cid,
      });
    } else if (champSelect.myPickActionId !== null) {
      onSend({
        type: "hover_champion",
        actionId: champSelect.myPickActionId,
        championId: cid,
      });
    }
  };

  const handleLock = () => {
    if (!currentAction || !activeChampId) return;
    onSend({
      type: "lock_action",
      actionId: currentAction.id,
      championId: activeChampId,
    });
  };

  const spell1 = SUMMONER_SPELLS.find((s) => s.id === champSelect.spell1Id) ?? SUMMONER_SPELLS[0];
  const spell2 = SUMMONER_SPELLS.find((s) => s.id === champSelect.spell2Id) ?? SUMMONER_SPELLS[1];

  const handlePickSpell = (spellId: number) => {
    if (!pickingSpellSlot) return;
    if (pickingSpellSlot === 1) {
      const nextS2 =
        spellId === champSelect.spell2Id ? champSelect.spell1Id : champSelect.spell2Id;
      onSend({ type: "set_summoner_spells", spell1Id: spellId, spell2Id: nextS2 });
    } else {
      const nextS1 =
        spellId === champSelect.spell1Id ? champSelect.spell2Id : champSelect.spell1Id;
      onSend({ type: "set_summoner_spells", spell1Id: nextS1, spell2Id: spellId });
    }
    setPickingSpellSlot(null);
  };

  return (
    <div className="flex flex-1 flex-col pb-24">
      {/* High-Visibility Phase Banner + Stepper + Countdown Bar */}
      <div className={`border-b bg-gradient-to-b px-4 pt-2.5 pb-2 ${phaseMeta.accent}`}>
        {/* 4-Step Draft Stepper */}
        {!isAram && (
          <div className="mb-2 grid grid-cols-4 gap-1">
            {steps.map((label, idx) => {
              const isCurrent = idx === phaseMeta.stepIndex;
              const isDone = idx < phaseMeta.stepIndex;
              return (
                <div key={label} className="flex flex-col items-center gap-1">
                  <div
                    className={`h-1 w-full rounded-full ${
                      isCurrent
                        ? phaseMeta.barColor
                        : isDone
                          ? "bg-[#C8AA6E]/60"
                          : "bg-[#785A28]/25"
                    }`}
                  />
                  <span
                    className={`text-[9px] font-bold tracking-wider uppercase ${
                      isCurrent
                        ? "text-[#F0E6D2]"
                        : isDone
                          ? "text-[#C8AA6E]/75"
                          : "text-[#A09B8C]/50"
                    }`}
                  >
                    {label}
                  </span>
                </div>
              );
            })}
          </div>
        )}

        <div className="flex items-center justify-between gap-2">
          <div className="min-w-0 flex-1">
            <p className={`text-[10px] font-bold tracking-[0.18em] uppercase ${phaseMeta.badgeColor}`}>
              {isAram ? "ARAM / MAYHEM" : sub.replaceAll("_", " ")}
            </p>
            <h2 className="font-hextech truncate text-sm font-bold text-[#F0E6D2]">
              {phaseMeta.title}
            </h2>
          </div>
          <div className="flex h-10 w-10 shrink-0 items-center justify-center rounded-full border-2 border-[#C8AA6E] bg-[#010A13] font-mono text-base font-bold text-[#F0E6D2] shadow-[0_0_14px_rgba(200,170,110,0.22)]">
            {secondsLeft}
          </div>
        </div>

        {/* Live Countdown Progress Bar */}
        <div className="mt-2 h-1.5 w-full overflow-hidden rounded-full bg-[#010A13]/85">
          <div
            className={`h-full transition-all duration-200 ${phaseMeta.barColor}`}
            style={{ width: `${progressPct}%` }}
          />
        </div>

        {/* Always-Visible 5v5 Bans Strip (Draft) */}
        {!isAram && (
          <div className="mt-2.5 flex items-center justify-between gap-2">
            <div>
              <p className="mb-1 text-[8.5px] font-bold tracking-wider text-[#0AC8B9]/85 uppercase">
                {strings.allyBans}
              </p>
              <div className="flex items-center gap-1">
                {[0, 1, 2, 3, 4].map((slotIdx) => {
                  const ban = champSelect.bans.myTeamBans[slotIdx];
                  const c = ban ? champMap.get(ban.championId) : undefined;
                  return (
                    <div
                      key={`mb-${slotIdx}`}
                      className={`relative h-7 w-7 overflow-hidden rounded-sm border ${
                        ban?.isLocal
                          ? "border-[#C89B3C] shadow-[0_0_8px_rgba(200,155,60,0.5)]"
                          : ban && !ban.completed
                            ? "animate-pulse border-[#D13639]"
                            : ban
                              ? "border-[#785A28]"
                              : "border-[#785A28]/30 bg-[#010A13]/70"
                      }`}
                    >
                      {c ? (
                        <>
                          <img
                            src={champIconUrl(ddVersion, c.key)}
                            alt={c.name}
                            className={`h-full w-full object-cover ${
                              ban.completed ? "opacity-65 grayscale" : "opacity-90"
                            }`}
                          />
                          {ban.completed && (
                            <div className="pointer-events-none absolute inset-0 flex items-center justify-center bg-[#D13639]/25">
                              <Ban className="h-4 w-4 text-[#FF6B6E] drop-shadow" />
                            </div>
                          )}
                        </>
                      ) : (
                        <div className="flex h-full w-full items-center justify-center">
                          <Ban className="h-3 w-3 text-[#785A28]/35" />
                        </div>
                      )}
                    </div>
                  );
                })}
              </div>
            </div>

            <div className="text-right">
              <p className="mb-1 text-[8.5px] font-bold tracking-wider text-[#F0787B]/85 uppercase">
                {strings.enemyBans}
              </p>
              <div className="flex items-center justify-end gap-1">
                {[0, 1, 2, 3, 4].map((slotIdx) => {
                  const ban = champSelect.bans.theirTeamBans[slotIdx];
                  const c = ban ? champMap.get(ban.championId) : undefined;
                  return (
                    <div
                      key={`tb-${slotIdx}`}
                      className={`relative h-7 w-7 overflow-hidden rounded-sm border ${
                        ban && !ban.completed
                          ? "animate-pulse border-[#D13639]"
                          : ban
                            ? "border-[#D13639]/65"
                            : "border-[#785A28]/30 bg-[#010A13]/70"
                      }`}
                    >
                      {c ? (
                        <>
                          <img
                            src={champIconUrl(ddVersion, c.key)}
                            alt={c.name}
                            className={`h-full w-full object-cover ${
                              ban.completed ? "opacity-65 grayscale" : "opacity-90"
                            }`}
                          />
                          {ban.completed && (
                            <div className="pointer-events-none absolute inset-0 flex items-center justify-center bg-[#D13639]/25">
                              <Ban className="h-4 w-4 text-[#FF6B6E] drop-shadow" />
                            </div>
                          )}
                        </>
                      ) : (
                        <div className="flex h-full w-full items-center justify-center">
                          <Ban className="h-3 w-3 text-[#785A28]/35" />
                        </div>
                      )}
                    </div>
                  );
                })}
              </div>
            </div>
          </div>
        )}
      </div>

      {/* ARAM Bench & Reroll Bar */}
      {isAram && (
        <div className="border-b border-[#38BDF8]/35 bg-gradient-to-b from-[#0E243D]/90 to-[#091428] px-3.5 py-3">
          <div className="mb-2 flex items-center justify-between">
            <div className="flex items-center gap-1.5 text-[#38BDF8]">
              <Snowflake className="h-3.5 w-3.5" />
              <span className="font-hextech text-[11px] font-bold tracking-wider uppercase">
                {strings.benchTitle} ({champSelect.benchChampionIds.length})
              </span>
            </div>
            <button
              onClick={() => onSend({ type: "reroll" })}
              disabled={champSelect.rerollsRemaining <= 0}
              className="flex items-center gap-1.5 rounded border border-[#0AC8B9] bg-[#0AC8B9]/18 px-2.5 py-1 text-[11px] font-bold text-[#F0E6D2] transition active:scale-95 disabled:border-[#785A28]/40 disabled:bg-[#010A13]/60 disabled:text-[#A09B8C]"
            >
              <Dices className="h-3.5 w-3.5 text-[#0AC8B9]" />
              <span>
                {strings.reroll} ({champSelect.rerollsRemaining})
              </span>
            </button>
          </div>

          {champSelect.benchChampionIds.length === 0 ? (
            <p className="text-[11px] text-[#A09B8C]">{strings.benchEmpty}</p>
          ) : (
            <div className="flex gap-2 overflow-x-auto pb-1">
              {champSelect.benchChampionIds.map((cid) => {
                const c = champMap.get(cid);
                return (
                  <button
                    key={cid}
                    onClick={() => onSend({ type: "bench_swap", championId: cid })}
                    className="flex shrink-0 flex-col items-center rounded border border-[#C8AA6E]/55 bg-[#010A13]/85 p-1.5 transition hover:border-[#0AC8B9] active:scale-95"
                  >
                    {c ? (
                      <img
                        src={champIconUrl(ddVersion, c.key)}
                        alt={c.name}
                        className="h-11 w-11 rounded-sm border border-[#785A28]"
                      />
                    ) : (
                      <div className="h-11 w-11 rounded-sm bg-[#091428]" />
                    )}
                    <span className="mt-1 max-w-[52px] truncate text-[9.5px] font-medium text-[#F0E6D2]">
                      {c?.name ?? `#${cid}`}
                    </span>
                  </button>
                );
              })}
            </div>
          )}
        </div>
      )}

      {/* Teams Strip */}
      <div
        className={`grid gap-2 border-b border-[#785A28]/35 bg-[#010A13]/65 px-3 py-2 ${
          isAram ? "grid-cols-1" : "grid-cols-2"
        }`}
      >
        <div className={isAram ? "grid grid-cols-5 gap-1.5" : "space-y-1"}>
          {champSelect.myTeam.map((p) => {
            const c = champMap.get(p.championId || p.championPickIntent);
            const laneUrl = roleIconUrl(p.assignedPosition);
            if (isAram) {
              return (
                <div
                  key={p.cellId}
                  className={`flex flex-col items-center rounded border p-1.5 text-center ${
                    p.isLocal
                      ? "border-[#0AC8B9] bg-[#0AC8B9]/15"
                      : "border-[#785A28]/40 bg-[#091428]/80"
                  }`}
                >
                  {c ? (
                    <img
                      src={champIconUrl(ddVersion, c.key)}
                      alt={c.name}
                      className="h-10 w-10 rounded-sm border border-[#C8AA6E]/60"
                    />
                  ) : (
                    <div className="h-10 w-10 rounded-sm bg-[#010A13]" />
                  )}
                  <span className="mt-1 w-full truncate text-[9.5px] font-semibold text-[#F0E6D2]">
                    {c ? c.name : p.summonerName}
                  </span>
                </div>
              );
            }
            return (
              <div
                key={p.cellId}
                className={`flex items-center gap-1.5 rounded px-1.5 py-1 text-[11px] ${
                  p.isActingNow
                    ? "border border-[#0AC8B9] bg-[#0AC8B9]/15"
                    : p.isLocal
                      ? "border border-[#C8AA6E]/55 bg-[#C89B3C]/12"
                      : "bg-[#091428]/75"
                }`}
              >
                {c ? (
                  <img
                    src={champIconUrl(ddVersion, c.key)}
                    alt={c.name}
                    className={`h-7 w-7 rounded-sm border border-[#785A28] ${
                      p.championId === 0 ? "opacity-55" : ""
                    }`}
                  />
                ) : (
                  <div className="h-7 w-7 rounded-sm border border-[#785A28]/40 bg-[#010A13]" />
                )}
                <div className="min-w-0 flex-1 truncate">
                  <p className="truncate font-medium text-[#F0E6D2]">
                    {c ? c.name : p.summonerName}
                  </p>
                  <div className="flex items-center gap-1">
                    {laneUrl && <img src={laneUrl} alt="" className="h-3 w-3 opacity-80" />}
                    <p className="text-[9px] text-[#A09B8C]">{p.assignedPosition || "TEAM"}</p>
                  </div>
                </div>
              </div>
            );
          })}
        </div>

        {!isAram && (
          <div className="space-y-1">
            {champSelect.theirTeam.map((p) => {
              const c = champMap.get(p.championId);
              const laneUrl = roleIconUrl(p.assignedPosition);
              return (
                <div
                  key={p.cellId}
                  className={`flex flex-row-reverse items-center gap-1.5 rounded px-1.5 py-1 text-right text-[11px] ${
                    p.isActingNow
                      ? "border border-[#D13639] bg-[#D13639]/15"
                      : "bg-[#091428]/75"
                  }`}
                >
                  {c ? (
                    <img
                      src={champIconUrl(ddVersion, c.key)}
                      alt={c.name}
                      className="h-7 w-7 rounded-sm border border-[#D13639]/60"
                    />
                  ) : (
                    <div className="h-7 w-7 rounded-sm border border-[#785A28]/40 bg-[#010A13]" />
                  )}
                  <div className="min-w-0 flex-1 truncate">
                    <p className="truncate font-medium text-[#F0E6D2]">
                      {c ? c.name : p.summonerName}
                    </p>
                    <div className="flex flex-row-reverse items-center gap-1">
                      {laneUrl && <img src={laneUrl} alt="" className="h-3 w-3 opacity-70" />}
                      <p className="text-[9px] text-[#A09B8C]">{p.assignedPosition || "GEGNER"}</p>
                    </div>
                  </div>
                </div>
              );
            })}
          </div>
        )}
      </div>

      {/* Workspace Tabs (Hide Champion Search tab in ARAM) */}
      {!isAram && (
        <div className="grid grid-cols-2 border-b border-[#785A28]/40 bg-[#091428]">
          <button
            onClick={() => setTab("champions")}
            className={`flex items-center justify-center gap-1.5 py-2.5 text-xs font-bold tracking-wider uppercase ${
              tab === "champions"
                ? "border-b-2 border-[#0AC8B9] text-[#F0E6D2]"
                : "text-[#A09B8C]"
            }`}
          >
            <Swords className="h-3.5 w-3.5" />
            <span>{strings.champions}</span>
          </button>
          <button
            onClick={() => setTab("loadout")}
            className={`flex items-center justify-center gap-1.5 py-2.5 text-xs font-bold tracking-wider uppercase ${
              tab === "loadout"
                ? "border-b-2 border-[#C8AA6E] text-[#F0E6D2]"
                : "text-[#A09B8C]"
            }`}
          >
            <Sparkles className="h-3.5 w-3.5" />
            <span>{strings.spellsRunes}</span>
          </button>
        </div>
      )}

      {/* Tab Content */}
      {!isAram && tab === "champions" ? (
        <div className="flex flex-1 flex-col px-3 pt-3">
          <div className="relative mb-3">
            <Search className="pointer-events-none absolute top-1/2 left-3 h-4 w-4 -translate-y-1/2 text-[#A09B8C]" />
            <input
              type="text"
              value={query}
              onChange={(e) => setQuery(e.target.value)}
              placeholder={strings.searchChamp}
              className="w-full rounded border border-[#785A28]/70 bg-[#091428] py-2 pr-3 pl-9 text-sm text-[#F0E6D2] placeholder-[#A09B8C]/60 focus:border-[#0AC8B9] focus:outline-none"
            />
          </div>

          <div className="grid grid-cols-4 gap-2 sm:grid-cols-5">
            {filteredChampions.map((c) => {
              const isSelected = activeChampId === c.id;
              const isBanned = bannedChampIds.has(c.id);
              return (
                <button
                  key={c.id}
                  disabled={isBanned}
                  onClick={() => handleSelectChamp(c.id)}
                  className={`relative flex flex-col items-center rounded border p-1.5 transition ${
                    isBanned
                      ? "border-[#D13639]/35 bg-[#010A13]/60 opacity-45"
                      : isSelected
                        ? isBanning
                          ? "border-[#D13639] bg-[#D13639]/25 shadow-[0_0_12px_rgba(209,54,57,0.35)]"
                          : "border-[#0AC8B9] bg-[#0AC8B9]/20 shadow-[0_0_12px_rgba(10,200,185,0.35)]"
                        : "border-[#785A28]/35 bg-[#091428]/70"
                  }`}
                >
                  <div className="relative">
                    <img
                      src={champIconUrl(ddVersion, c.key)}
                      alt={c.name}
                      loading="lazy"
                      className={`h-12 w-12 rounded-sm border border-[#785A28]/60 ${
                        isBanned ? "grayscale" : ""
                      }`}
                    />
                    {isBanned && (
                      <div className="absolute inset-0 flex items-center justify-center bg-[#D13639]/35">
                        <Ban className="h-5 w-5 text-[#FF6B6E]" />
                      </div>
                    )}
                  </div>
                  <span className="mt-1 w-full truncate text-center text-[10px] font-medium text-[#F0E6D2]">
                    {c.name}
                  </span>
                </button>
              );
            })}
          </div>
        </div>
      ) : (
        <div className="flex flex-1 flex-col gap-4 px-4 pt-4">
          {/* Summoner Spells */}
          <div className="hex-card rounded-lg p-4">
            <p className="font-hextech mb-3 text-xs font-bold tracking-wider text-[#C8AA6E]">
              {strings.summonerSpells}
            </p>
            <div className="grid grid-cols-2 gap-3">
              {[
                { slot: 1 as const, spell: spell1, label: "D-Slot" },
                { slot: 2 as const, spell: spell2, label: "F-Slot" },
              ].map((item) => (
                <button
                  key={item.slot}
                  onClick={() =>
                    setPickingSpellSlot(pickingSpellSlot === item.slot ? null : item.slot)
                  }
                  className={`flex items-center gap-3 rounded border p-2.5 text-left ${
                    pickingSpellSlot === item.slot
                      ? "border-[#0AC8B9] bg-[#0AC8B9]/15"
                      : "border-[#785A28]/60 bg-[#010A13]/80"
                  }`}
                >
                  <img
                    src={spellIconUrl(ddVersion, item.spell.key)}
                    alt={item.spell.name}
                    className="h-10 w-10 rounded border border-[#C8AA6E]/60"
                  />
                  <div className="min-w-0">
                    <p className="text-[10px] text-[#A09B8C]">{item.label}</p>
                    <p className="truncate text-sm font-semibold text-[#F0E6D2]">
                      {item.spell.name}
                    </p>
                  </div>
                </button>
              ))}
            </div>

            {pickingSpellSlot && (
              <div className="mt-3 grid grid-cols-3 gap-2 border-t border-[#785A28]/40 pt-3">
                {SUMMONER_SPELLS.map((s) => (
                  <button
                    key={s.id}
                    onClick={() => handlePickSpell(s.id)}
                    className="flex items-center gap-2 rounded border border-[#785A28]/40 bg-[#010A13]/80 p-1.5 text-left hover:border-[#0AC8B9]"
                  >
                    <img
                      src={spellIconUrl(ddVersion, s.key)}
                      alt={s.name}
                      className="h-7 w-7 rounded"
                    />
                    <span className="truncate text-xs text-[#F0E6D2]">{s.name}</span>
                  </button>
                ))}
              </div>
            )}
          </div>

          {/* Riot Recommended Rune Pages */}
          {champSelect.recommendedRunes && champSelect.recommendedRunes.length > 0 && (
            <div className="hex-card rounded-lg border-[#0AC8B9]/40 p-4">
              <div className="mb-3 flex items-center justify-between">
                <p className="font-hextech text-xs font-bold tracking-wider text-[#0AC8B9]">
                  {strings.recommendedRunes}
                </p>
                <span className="text-[10px] text-[#A09B8C]">{strings.oneTapApply}</span>
              </div>
              <div className="space-y-2">
                {champSelect.recommendedRunes.map((rec, idx) => {
                  const keystone = runeIcons[rec.keystoneId];
                  const primaryTree = runeIcons[rec.primaryStyleId];
                  const subTree = runeIcons[rec.subStyleId];
                  const primaryMeta = RUNE_TREES[rec.primaryStyleId] ?? {
                    name: "Runen",
                    color: "#C8AA6E",
                  };
                  const subMeta = RUNE_TREES[rec.subStyleId] ?? {
                    name: "",
                    color: "#A09B8C",
                  };
                  return (
                    <button
                      key={`rec-${idx}`}
                      onClick={() =>
                        onSend({
                          type: "apply_recommended_rune",
                          name: keystone?.name || rec.title,
                          primaryStyleId: rec.primaryStyleId,
                          subStyleId: rec.subStyleId,
                          selectedPerkIds: rec.selectedPerkIds,
                        })
                      }
                      className="flex w-full items-center gap-3 rounded border border-[#0AC8B9]/40 bg-[#010A13]/85 px-3 py-2.5 text-left transition hover:border-[#0AC8B9] active:scale-[0.99]"
                    >
                      <div className="relative flex h-10 w-10 shrink-0 items-center justify-center rounded-full border border-[#C8AA6E]/70 bg-[#091428]">
                        {keystone ? (
                          <img src={keystone.iconUrl} alt={keystone.name} className="h-9 w-9" />
                        ) : primaryTree ? (
                          <img src={primaryTree.iconUrl} alt="" className="h-6 w-6" />
                        ) : (
                          <Sparkles className="h-4 w-4 text-[#C8AA6E]" />
                        )}
                        {subTree && (
                          <img
                            src={subTree.iconUrl}
                            alt=""
                            className="absolute -right-1 -bottom-1 h-4 w-4 rounded-full border border-[#010A13] bg-[#091428] p-0.5"
                          />
                        )}
                      </div>
                      <div className="min-w-0 flex-1">
                        <p className="truncate text-sm font-semibold text-[#F0E6D2]">
                          {keystone?.name || rec.title}
                        </p>
                        <p className="mt-0.5 text-[11px]">
                          <span style={{ color: primaryMeta.color }}>{primaryMeta.name}</span>
                          {subMeta.name && (
                            <>
                              <span className="text-[#A09B8C]"> • </span>
                              <span style={{ color: subMeta.color }}>{subMeta.name}</span>
                            </>
                          )}
                        </p>
                      </div>
                      <span className="rounded border border-[#0AC8B9]/50 bg-[#0AC8B9]/15 px-2 py-1 text-[10px] font-bold text-[#0AC8B9]">
                        {strings.apply}
                      </span>
                    </button>
                  );
                })}
              </div>
            </div>
          )}

          {/* Own Rune Pages */}
          <div className="hex-card rounded-lg p-4">
            <p className="font-hextech mb-3 text-xs font-bold tracking-wider text-[#C8AA6E]">
              {strings.yourRunePages}
            </p>
            <div className="space-y-2">
              {runePages.map((page) => {
                const keystoneId = page.selectedPerkIds[0] || 0;
                const keystone = runeIcons[keystoneId];
                const primaryTree = runeIcons[page.primaryStyleId];
                const subTree = runeIcons[page.subStyleId];
                const primary = RUNE_TREES[page.primaryStyleId] ?? {
                  name: "Runen",
                  color: "#C8AA6E",
                };
                const sub = RUNE_TREES[page.subStyleId] ?? {
                  name: "",
                  color: "#A09B8C",
                };
                return (
                  <button
                    key={page.id}
                    onClick={() => onSend({ type: "select_rune_page", pageId: page.id })}
                    className={`flex w-full items-center justify-between gap-3 rounded border px-3 py-2.5 text-left transition ${
                      page.current
                        ? "border-[#0AC8B9] bg-[#0AC8B9]/15"
                        : "border-[#785A28]/45 bg-[#010A13]/75"
                    }`}
                  >
                    <div className="relative flex h-9 w-9 shrink-0 items-center justify-center rounded-full border border-[#785A28] bg-[#091428]">
                      {keystone ? (
                        <img src={keystone.iconUrl} alt={keystone.name} className="h-8 w-8" />
                      ) : primaryTree ? (
                        <img src={primaryTree.iconUrl} alt="" className="h-5 w-5" />
                      ) : (
                        <Sparkles className="h-4 w-4 text-[#C8AA6E]" />
                      )}
                      {subTree && (
                        <img
                          src={subTree.iconUrl}
                          alt=""
                          className="absolute -right-1 -bottom-1 h-4 w-4 rounded-full border border-[#010A13] bg-[#091428] p-0.5"
                        />
                      )}
                    </div>
                    <div className="min-w-0 flex-1">
                      <p className="truncate text-sm font-semibold text-[#F0E6D2]">{page.name}</p>
                      <p className="mt-0.5 text-[11px]">
                        <span style={{ color: primary.color }}>{primary.name}</span>
                        {sub.name && (
                          <>
                            <span className="text-[#A09B8C]"> • </span>
                            <span style={{ color: sub.color }}>{sub.name}</span>
                          </>
                        )}
                      </p>
                    </div>
                    {page.current && <CheckCircle2 className="h-4 w-4 shrink-0 text-[#0AC8B9]" />}
                  </button>
                );
              })}
            </div>
          </div>
        </div>
      )}

      {/* Sticky Lock-In / Ban / Pre-Select Bar (Draft only) */}
      {!isAram && (currentAction || (canPreSelect && activeChamp)) && (
        <div className="fixed inset-x-0 bottom-0 z-20 border-t border-[#785A28]/60 bg-[#010A13]/95 px-4 py-3 backdrop-blur-md">
          <div className="mx-auto flex max-w-md items-center gap-3">
            {activeChamp && (
              <img
                src={champIconUrl(ddVersion, activeChamp.key)}
                alt={activeChamp.name}
                className="h-11 w-11 rounded border border-[#C8AA6E]"
              />
            )}
            {currentAction ? (
              <button
                onClick={handleLock}
                disabled={!activeChampId}
                className={`font-hextech flex-1 rounded py-3.5 text-sm font-bold tracking-[0.16em] uppercase disabled:opacity-40 ${
                  isBanning ? "hex-btn-danger" : "hex-btn-gold"
                }`}
              >
                {isBanning
                  ? `${strings.banAction} ${activeChamp?.name ?? "Champion"}`
                  : `${strings.lockAction} ${activeChamp?.name ?? "Champion"}`}
              </button>
            ) : (
              <div className="flex-1">
                <p className="text-[10px] font-bold tracking-wider text-[#0AC8B9] uppercase">
                  Pre-Select
                </p>
                <p className="text-sm font-semibold text-[#F0E6D2]">
                  {activeChamp?.name}
                </p>
              </div>
            )}
          </div>
        </div>
      )}
    </div>
  );
}
