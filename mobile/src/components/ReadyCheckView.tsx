import { useEffect, useState } from "react";
import { Check, X } from "lucide-react";
import type { MobileStrings } from "../i18n";
import type { ClientCommand, ReadyCheckState } from "../types";

interface Props {
  readyCheck: ReadyCheckState;
  strings: MobileStrings;
  onSend: (cmd: ClientCommand) => void;
}

export function ReadyCheckView({ readyCheck, strings, onSend }: Props) {
  const accepted = readyCheck.playerResponse === "Accepted";
  const [liveTimer, setLiveTimer] = useState(readyCheck.timer);

  useEffect(() => {
    const syncedAt = Date.now();
    const base = readyCheck.timer;
    setLiveTimer(base);
    const id = window.setInterval(() => {
      setLiveTimer(base + (Date.now() - syncedAt) / 1000);
    }, 250);
    return () => window.clearInterval(id);
  }, [readyCheck.timer]);

  const remaining = Math.max(0, Math.ceil(12 - liveTimer));

  return (
    <div className="flex flex-1 flex-col items-center justify-center px-6 py-10 text-center">
      <div className="hex-pulse-ring relative flex h-44 w-44 flex-col items-center justify-center rounded-full border-4 border-[#0AC8B9] bg-[#091428]">
        <div className="absolute inset-2 rounded-full border border-[#C8AA6E]/50" />
        <p className="text-[10px] font-bold tracking-[0.24em] text-[#0AC8B9] uppercase">
          {strings.matchFound}
        </p>
        <p className="font-hextech mt-1 text-4xl font-extrabold text-[#F0E6D2]">
          {remaining}s
        </p>
        <p className="mt-1 text-[11px] text-[#C8AA6E]">
          {accepted ? strings.accepted : strings.readyPrompt}
        </p>
      </div>

      <h2 className="font-hextech mt-8 text-2xl font-bold tracking-wider text-[#F0E6D2]">
        {accepted ? strings.waitingOthers : strings.matchFound}
      </h2>

      {!accepted && (
        <div className="mt-8 flex w-full max-w-xs flex-col gap-3">
          <button
            onClick={() => onSend({ type: "accept_ready_check" })}
            className="hex-btn-primary font-hextech flex w-full items-center justify-center gap-2 rounded py-4 text-lg font-bold tracking-[0.18em] uppercase"
          >
            <Check className="h-5 w-5" />
            <span>{strings.accept}</span>
          </button>

          <button
            onClick={() => onSend({ type: "decline_ready_check" })}
            className="flex w-full items-center justify-center gap-1.5 rounded border border-[#785A28]/60 bg-[#091428]/80 py-2.5 text-xs font-semibold tracking-wider text-[#A09B8C] uppercase hover:text-[#D13639]"
          >
            <X className="h-4 w-4" />
            <span>{strings.decline}</span>
          </button>
        </div>
      )}
    </div>
  );
}
