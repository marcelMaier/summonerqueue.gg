import { Flame, Shield, Snowflake, Swords, Trophy } from "lucide-react";
import type { MobileStrings } from "../i18n";
import type { ClientCommand } from "../types";

interface Props {
  strings: MobileStrings;
  onSend: (cmd: ClientCommand) => void;
}

const RIFT_MODES = [
  {
    queueId: 400,
    title: "Normal Draft Pick",
    subtitle: "5v5 Kluft der Beschwörer • Abwechselnde Wahl",
    badge: "NORMAL",
    icon: Swords,
    accent: "from-[#0AC8B9]/20 via-[#091428] to-[#091428] border-[#0AC8B9]/45",
    iconColor: "text-[#0AC8B9]",
  },
  {
    queueId: 420,
    title: "Ranked Solo / Duo",
    subtitle: "5v5 Rangliste • Allein oder zu zweit",
    badge: "RANKED",
    icon: Trophy,
    accent: "from-[#C89B3C]/25 via-[#091428] to-[#091428] border-[#C8AA6E]/55",
    iconColor: "text-[#C8AA6E]",
  },
  {
    queueId: 440,
    title: "Ranked Flex",
    subtitle: "5v5 Flexi-Rangliste • 1, 2, 3 oder 5 Spieler",
    badge: "FLEX",
    icon: Shield,
    accent: "from-[#8B7CE8]/22 via-[#091428] to-[#091428] border-[#8B7CE8]/45",
    iconColor: "text-[#A79BF2]",
  },
];

const ARAM_MODES = [
  {
    queueId: 450,
    title: "ARAM",
    subtitle: "5v5 Heulende Schlucht • All Random All Mid",
    badge: "ARAM",
    icon: Snowflake,
    accent: "from-[#38BDF8]/20 via-[#091428] to-[#091428] border-[#38BDF8]/45",
    iconColor: "text-[#38BDF8]",
  },
  {
    queueId: 2400,
    title: "ARAM: Mayhem",
    subtitle: "5v5 Heulende Schlucht • Chaos & Augments",
    badge: "MAYHEM",
    icon: Flame,
    accent: "from-[#F97316]/22 via-[#091428] to-[#091428] border-[#FB923C]/50",
    iconColor: "text-[#FB923C]",
  },
];

export function ModeSelectView({ strings, onSend }: Props) {
  const renderCard = (m: (typeof RIFT_MODES)[number]) => {
    const Icon = m.icon;
    return (
      <button
        key={m.queueId}
        onClick={() => onSend({ type: "create_lobby", queueId: m.queueId })}
        className={`hex-card group relative overflow-hidden rounded-lg border bg-gradient-to-r p-3.5 text-left transition active:scale-[0.985] ${m.accent}`}
      >
        <div className="flex items-center gap-3.5">
          <div
            className={`flex h-11 w-11 shrink-0 items-center justify-center rounded-md border border-[#C8AA6E]/40 bg-[#010A13]/90 shadow-inner ${m.iconColor}`}
          >
            <Icon className="h-5 w-5" />
          </div>
          <div className="min-w-0 flex-1">
            <span className="font-hextech block text-sm font-bold text-[#F0E6D2]">
              {m.title}
            </span>
            <p className="mt-0.5 text-[11px] text-[#A09B8C]">{m.subtitle}</p>
          </div>
          <span className="rounded border border-[#C8AA6E]/35 bg-[#010A13]/80 px-2 py-0.5 text-[9.5px] font-bold tracking-wider text-[#C8AA6E]">
            {m.badge}
          </span>
        </div>
      </button>
    );
  };

  return (
    <div className="flex flex-1 flex-col gap-5 px-4 py-5 pb-8">
      <div className="text-center">
        <p className="text-[10px] font-bold tracking-[0.22em] text-[#0AC8B9] uppercase">
          {strings.chooseMode}
        </p>
        <h2 className="font-hextech mt-1 text-2xl font-bold text-[#F0E6D2]">
          {strings.createLobby}
        </h2>
      </div>

      {/* Summoner's Rift */}
      <section className="space-y-2.5">
        <div className="flex items-center gap-2 px-0.5">
          <span className="font-hextech text-[11px] font-bold tracking-widest text-[#C8AA6E] uppercase">
            {strings.summonersRift}
          </span>
          <div className="h-px flex-1 bg-gradient-to-r from-[#785A28]/70 to-transparent" />
        </div>
        <div className="flex flex-col gap-2.5">{RIFT_MODES.map(renderCard)}</div>
      </section>

      {/* Howling Abyss */}
      <section className="space-y-2.5">
        <div className="flex items-center gap-2 px-0.5">
          <span className="font-hextech text-[11px] font-bold tracking-widest text-[#38BDF8] uppercase">
            {strings.howlingAbyss}
          </span>
          <div className="h-px flex-1 bg-gradient-to-r from-[#38BDF8]/50 to-transparent" />
        </div>
        <div className="flex flex-col gap-2.5">{ARAM_MODES.map(renderCard)}</div>
      </section>
    </div>
  );
}
