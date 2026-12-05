import { useState } from "react";
import { KeyRound, ShieldCheck } from "lucide-react";
import { LANG_OPTIONS, type Lang, type MobileStrings } from "../i18n";

interface Props {
  initialToken: string;
  error: string | null;
  lang: Lang;
  strings: MobileStrings;
  onChangeLang: (lang: Lang) => void;
  onConnect: (token: string) => void;
}

export function PairingView({
  initialToken,
  error,
  lang,
  strings,
  onChangeLang,
  onConnect,
}: Props) {
  const [pin, setPin] = useState(initialToken);

  const handleSubmit = (e: React.FormEvent) => {
    e.preventDefault();
    if (pin.trim().length > 0) {
      onConnect(pin.trim());
    }
  };

  return (
    <div className="flex flex-1 flex-col items-center justify-center px-5 py-10">
      <div className="hex-card w-full max-w-sm rounded-lg p-6 text-center">
        <div className="mx-auto mb-4 flex h-16 w-16 items-center justify-center rounded-full border-2 border-[#C8AA6E] bg-[#010A13] shadow-[0_0_24px_rgba(10,200,185,0.28)]">
          <KeyRound className="h-7 w-7 text-[#0AC8B9]" />
        </div>

        <h1 className="font-hextech text-xl font-bold tracking-wider text-[#F0E6D2]">
          SUMMONERQUEUE
        </h1>
        <p className="mt-1.5 text-xs text-[#A09B8C]">{strings.pairDesc}</p>

        <form onSubmit={handleSubmit} className="mt-6 space-y-4">
          <input
            type="text"
            inputMode="numeric"
            maxLength={12}
            value={pin}
            onChange={(e) => setPin(e.target.value)}
            placeholder="000000"
            className="w-full rounded border border-[#785A28] bg-[#010A13] px-4 py-3 text-center font-mono text-2xl tracking-[0.3em] text-[#0AC8B9] placeholder-[#A09B8C]/40 focus:border-[#0AC8B9] focus:outline-none"
          />

          {error && (
            <p className="rounded border border-[#D13639]/50 bg-[#D13639]/15 px-3 py-2 text-xs text-[#F0E6D2]">
              {error}
            </p>
          )}

          <button
            type="submit"
            disabled={!pin.trim()}
            className="hex-btn-primary font-hextech w-full rounded py-3.5 text-sm font-bold tracking-widest uppercase disabled:opacity-40"
          >
            {strings.connectBtn}
          </button>
        </form>

        <div className="mt-5 flex items-center justify-center gap-1.5">
          {LANG_OPTIONS.map((opt) => (
            <button
              key={opt.id}
              type="button"
              onClick={() => onChangeLang(opt.id)}
              className={`rounded border px-2 py-1 text-[10px] font-semibold uppercase ${
                lang === opt.id
                  ? "border-[#0AC8B9] bg-[#0AC8B9]/20 text-[#F0E6D2]"
                  : "border-[#785A28]/40 bg-[#010A13] text-[#A09B8C]"
              }`}
            >
              {opt.id}
            </button>
          ))}
        </div>

        <div className="mt-4 flex items-center justify-center gap-1.5 text-[11px] text-[#A09B8C]">
          <ShieldCheck className="h-3.5 w-3.5 text-[#0AC8B9]" />
          <span>{strings.localFooter}</span>
        </div>
      </div>
    </div>
  );
}
