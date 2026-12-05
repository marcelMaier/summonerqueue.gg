import { useMemo, useState } from "react";
import { Ban, CheckCircle2, Search, Sparkles, Swords } from "lucide-react";
import {
  RUNE_TREES,
  SUMMONER_SPELLS,
  champIconUrl,
  spellIconUrl,
  type ChampionEntry,
} from "../data/ddragon";
import type { ChampSelectState, ClientCommand, RunePage } from "../types";

interface Props {
  champSelect: ChampSelectState;
  runePages: RunePage[];
  champions: ChampionEntry[];
  ddVersion: string;
  onSend: (cmd: ClientCommand) => void;
}

export function ChampSelectView({
  champSelect,
  runePages,
  champions,
  ddVersion,
  onSend,
}: Props) {
  const [tab, setTab] = useState<"champions" | "loadout">("champions");
  const [query, setQuery] = useState("");
  const [selectedChampId, setSelectedChampId] = useState<number>(
    champSelect.currentAction?.championId || 0
  );
  const [pickingSpellSlot, setPickingSpellSlot] = useState<1 | 2 | null>(null);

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
  const activeChampId = selectedChampId || currentAction?.championId || 0;
  const activeChamp = champMap.get(activeChampId);

  const secondsLeft = Math.max(0, Math.ceil(champSelect.timeRemainingMs / 1000));

  const phaseTitle = isBanning
    ? "WÄHLE DEINEN BAN"
    : isPicking
      ? "WÄHLE DEINEN CHAMPION"
      : champSelect.phase === "FINALIZATION"
        ? "LETZTE VORBEREITUNGEN"
        : "CHAMPION-AUSWAHL";

  const handleSelectChamp = (cid: number) => {
    setSelectedChampId(cid);
    if (currentAction) {
      onSend({
        type: "hover_champion",
        actionId: currentAction.id,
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
      const nextS2 = spellId === champSelect.spell2Id ? champSelect.spell1Id : champSelect.spell2Id;
      onSend({ type: "set_summoner_spells", spell1Id: spellId, spell2Id: nextS2 });
    } else {
      const nextS1 = spellId === champSelect.spell1Id ? champSelect.spell2Id : champSelect.spell1Id;
      onSend({ type: "set_summoner_spells", spell1Id: nextS1, spell2Id: spellId });
    }
    setPickingSpellSlot(null);
  };

  return (
    <div className="flex flex-1 flex-col pb-24">
      {/* Phase & Timer Banner */}
      <div className="border-b border-[#785A28]/50 bg-[#091428]/90 px-4 py-2.5">
        <div className="flex items-center justify-between">
          <div>
            <p className="text-[10px] font-bold tracking-[0.2em] text-[#0AC8B9] uppercase">
              {champSelect.phase}
            </p>
            <h2 className="font-hextech text-base font-bold text-[#F0E6D2]">
              {phaseTitle}
            </h2>
          </div>
          <div className="flex h-11 w-11 items-center justify-center rounded-full border-2 border-[#C8AA6E] bg-[#010A13] font-mono text-lg font-bold text-[#F0E6D2]">
            {secondsLeft}
          </div>
        </div>

        {/* Bans Strip */}
        {(champSelect.bans.myTeamBans.length > 0 ||
          champSelect.bans.theirTeamBans.length > 0) && (
          <div className="mt-2 flex items-center justify-between gap-2 text-[10px] text-[#A09B8C]">
            <div className="flex items-center gap-1">
              <Ban className="h-3 w-3 text-[#0AC8B9]" />
              {champSelect.bans.myTeamBans.map((cid, i) => {
                const c = champMap.get(cid);
                return c ? (
                  <img
                    key={`mb-${i}`}
                    src={champIconUrl(ddVersion, c.key)}
                    alt={c.name}
                    className="h-5 w-5 rounded-sm border border-[#785A28] opacity-75 grayscale"
                  />
                ) : null;
              })}
            </div>
            <div className="flex items-center gap-1">
              {champSelect.bans.theirTeamBans.map((cid, i) => {
                const c = champMap.get(cid);
                return c ? (
                  <img
                    key={`tb-${i}`}
                    src={champIconUrl(ddVersion, c.key)}
                    alt={c.name}
                    className="h-5 w-5 rounded-sm border border-[#D13639]/60 opacity-75 grayscale"
                  />
                ) : null;
              })}
              <Ban className="h-3 w-3 text-[#D13639]" />
            </div>
          </div>
        )}
      </div>

      {/* Compact Teams Strip */}
      <div className="grid grid-cols-2 gap-2 border-b border-[#785A28]/35 bg-[#010A13]/65 px-3 py-2">
        <div className="space-y-1">
          {champSelect.myTeam.map((p) => {
            const c = champMap.get(p.championId || p.championPickIntent);
            return (
              <div
                key={p.cellId}
                className={`flex items-center gap-1.5 rounded px-1.5 py-1 text-[11px] ${
                  p.isActingNow
                    ? "border border-[#0AC8B9] bg-[#0AC8B9]/15"
                    : p.isLocal
                      ? "border border-[#C8AA6E]/50 bg-[#C89B3C]/10"
                      : "bg-[#091428]/70"
                }`}
              >
                {c ? (
                  <img
                    src={champIconUrl(ddVersion, c.key)}
                    alt={c.name}
                    className={`h-6 w-6 rounded-sm border border-[#785A28] ${
                      p.championId === 0 ? "opacity-55" : ""
                    }`}
                  />
                ) : (
                  <div className="h-6 w-6 rounded-sm border border-[#785A28]/40 bg-[#010A13]" />
                )}
                <div className="min-w-0 flex-1 truncate">
                  <p className="truncate font-medium text-[#F0E6D2]">
                    {c ? c.name : p.summonerName}
                  </p>
                  <p className="text-[9px] text-[#A09B8C]">{p.assignedPosition || "TEAM"}</p>
                </div>
              </div>
            );
          })}
        </div>

        <div className="space-y-1">
          {champSelect.theirTeam.map((p) => {
            const c = champMap.get(p.championId);
            return (
              <div
                key={p.cellId}
                className={`flex flex-row-reverse items-center gap-1.5 rounded px-1.5 py-1 text-right text-[11px] ${
                  p.isActingNow
                    ? "border border-[#D13639] bg-[#D13639]/15"
                    : "bg-[#091428]/70"
                }`}
              >
                {c ? (
                  <img
                    src={champIconUrl(ddVersion, c.key)}
                    alt={c.name}
                    className="h-6 w-6 rounded-sm border border-[#D13639]/60"
                  />
                ) : (
                  <div className="h-6 w-6 rounded-sm border border-[#785A28]/40 bg-[#010A13]" />
                )}
                <div className="min-w-0 flex-1 truncate">
                  <p className="truncate font-medium text-[#F0E6D2]">
                    {c ? c.name : p.summonerName}
                  </p>
                  <p className="text-[9px] text-[#A09B8C]">{p.assignedPosition || "GEGNER"}</p>
                </div>
              </div>
            );
          })}
        </div>
      </div>

      {/* Workspace Tabs */}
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
          <span>Champions</span>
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
          <span>Spells & Runen</span>
        </button>
      </div>

      {/* Tab Content */}
      {tab === "champions" ? (
        <div className="flex flex-1 flex-col px-3 pt-3">
          <div className="relative mb-3">
            <Search className="pointer-events-none absolute top-1/2 left-3 h-4 w-4 -translate-y-1/2 text-[#A09B8C]" />
            <input
              type="text"
              value={query}
              onChange={(e) => setQuery(e.target.value)}
              placeholder="Champion suchen..."
              className="w-full rounded border border-[#785A28]/70 bg-[#091428] py-2 pr-3 pl-9 text-sm text-[#F0E6D2] placeholder-[#A09B8C]/60 focus:border-[#0AC8B9] focus:outline-none"
            />
          </div>

          <div className="grid grid-cols-4 gap-2 sm:grid-cols-5">
            {filteredChampions.map((c) => {
              const isSelected = activeChampId === c.id;
              return (
                <button
                  key={c.id}
                  onClick={() => handleSelectChamp(c.id)}
                  className={`flex flex-col items-center rounded border p-1.5 transition ${
                    isSelected
                      ? isBanning
                        ? "border-[#D13639] bg-[#D13639]/25 shadow-[0_0_12px_rgba(209,54,57,0.35)]"
                        : "border-[#0AC8B9] bg-[#0AC8B9]/20 shadow-[0_0_12px_rgba(10,200,185,0.35)]"
                      : "border-[#785A28]/35 bg-[#091428]/70"
                  }`}
                >
                  <img
                    src={champIconUrl(ddVersion, c.key)}
                    alt={c.name}
                    loading="lazy"
                    className="h-12 w-12 rounded-sm border border-[#785A28]/60"
                  />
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
              BESCHWÖRERZAUBER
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
                  <div>
                    <p className="text-[10px] text-[#A09B8C]">{item.label}</p>
                    <p className="text-sm font-semibold text-[#F0E6D2]">{item.spell.name}</p>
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

          {/* Rune Pages */}
          <div className="hex-card rounded-lg p-4">
            <p className="font-hextech mb-3 text-xs font-bold tracking-wider text-[#C8AA6E]">
              RUNENSEITEN
            </p>
            <div className="space-y-2">
              {runePages.map((page) => {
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
                    className={`flex w-full items-center justify-between rounded border px-3 py-2.5 text-left transition ${
                      page.current
                        ? "border-[#0AC8B9] bg-[#0AC8B9]/15"
                        : "border-[#785A28]/45 bg-[#010A13]/75"
                    }`}
                  >
                    <div>
                      <p className="text-sm font-semibold text-[#F0E6D2]">{page.name}</p>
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
                    {page.current && <CheckCircle2 className="h-4 w-4 text-[#0AC8B9]" />}
                  </button>
                );
              })}
            </div>
          </div>
        </div>
      )}

      {/* Sticky Lock-In / Ban Bar */}
      {currentAction && (
        <div className="fixed inset-x-0 bottom-0 z-20 border-t border-[#785A28]/60 bg-[#010A13]/95 px-4 py-3 backdrop-blur-md">
          <div className="mx-auto flex max-w-md items-center gap-3">
            {activeChamp && (
              <img
                src={champIconUrl(ddVersion, activeChamp.key)}
                alt={activeChamp.name}
                className="h-11 w-11 rounded border border-[#C8AA6E]"
              />
            )}
            <button
              onClick={handleLock}
              disabled={!activeChampId}
              className={`font-hextech flex-1 rounded py-3.5 text-sm font-bold tracking-[0.16em] uppercase disabled:opacity-40 ${
                isBanning ? "hex-btn-danger" : "hex-btn-gold"
              }`}
            >
              {isBanning
                ? `${activeChamp?.name ?? "Champion"} bannen`
                : `${activeChamp?.name ?? "Champion"} einloggen`}
            </button>
          </div>
        </div>
      )}
    </div>
  );
}
