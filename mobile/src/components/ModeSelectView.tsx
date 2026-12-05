import { Shield, Swords, Trophy } from "lucide-react";
import type { ClientCommand } from "../types";

interface Props {
  onSend: (cmd: ClientCommand) => void;
}

const MODES = [
  {
    queueId: 400,
    title: "Normal Draft Pick",
    subtitle: "5v5 Kluft der Beschwörer • Abwechselnde Wahl",
    badge: "NORMAL",
    icon: Swords,
    accent: "from-[#0AC8B9]/20 to-transparent border-[#0AC8B9]/40",
  },
  {
    queueId: 420,
    title: "Ranked Solo / Duo",
    subtitle: "5v5 Rangliste • Allein oder zu zweit",
    badge: "RANKED",
    icon: Trophy,
    accent: "from-[#C89B3C]/25 to-transparent border-[#C8AA6E]/55",
  },
  {
    queueId: 440,
    title: "Ranked Flex",
    subtitle: "5v5 Flexi-Rangliste • 1, 2, 3 oder 5 Spieler",
    badge: "FLEX",
    icon: Shield,
    accent: "from-[#8B7CE8]/20 to-transparent border-[#8B7CE8]/45",
  },
];

export function ModeSelectView({ onSend }: Props) {
  return (
    <div className="flex flex-1 flex-col gap-4 px-4 py-5">
      <div className="text-center">
        <p className="text-[11px] font-semibold tracking-[0.2em] text-[#0AC8B9] uppercase">
          Kluft der Beschwörer
        </p>
        <h2 className="font-hextech mt-1 text-2xl font-bold text-[#F0E6D2]">
          LOBBY ERSTELLEN
        </h2>
      </div>

      <div className="mt-1 flex flex-col gap-3">
        {MODES.map((m) => {
          const Icon = m.icon;
          return (
            <button
              key={m.queueId}
              onClick={() => onSend({ type: "create_lobby", queueId: m.queueId })}
              className={`hex-card group relative overflow-hidden rounded-lg border bg-gradient-to-r p-4 text-left transition active:scale-[0.99] ${m.accent}`}
            >
              <div className="flex items-center gap-4">
                <div className="flex h-12 w-12 shrink-0 items-center justify-center rounded-md border border-[#C8AA6E]/45 bg-[#010A13]/85 text-[#C8AA6E] shadow-inner">
                  <Icon className="h-6 w-6" />
                </div>
                <div className="min-w-0 flex-1">
                  <div className="flex items-center gap-2">
                    <span className="font-hextech text-base font-bold text-[#F0E6D2]">
                      {m.title}
                    </span>
                  </div>
                  <p className="mt-0.5 text-xs text-[#A09B8C]">{m.subtitle}</p>
                </div>
                <span className="rounded border border-[#C8AA6E]/40 bg-[#010A13]/70 px-2 py-0.5 text-[10px] font-bold tracking-wider text-[#C8AA6E]">
                  {m.badge}
                </span>
              </div>
            </button>
          );
        })}
      </div>
    </div>
  );
}
