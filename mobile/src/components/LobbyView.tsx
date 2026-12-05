import { useState } from "react";
import { Crown, LogOut, Play, UserPlus, Users, X } from "lucide-react";
import { ROLES, profileIconUrl } from "../data/ddragon";
import type { ClientCommand, FriendInfo, LobbyState, MatchmakingState } from "../types";

interface Props {
  lobby: LobbyState;
  matchmaking: MatchmakingState | null;
  friends: FriendInfo[];
  ddVersion: string;
  onSend: (cmd: ClientCommand) => void;
}

function formatTimer(seconds: number): string {
  const s = Math.max(0, Math.floor(seconds));
  const mins = Math.floor(s / 60);
  const secs = s % 60;
  return `${mins}:${secs.toString().padStart(2, "0")}`;
}

export function LobbyView({ lobby, matchmaking, friends, ddVersion, onSend }: Props) {
  const [showFriends, setShowFriends] = useState(false);
  const localMember = lobby.members.find((m) => m.isLocal) ?? lobby.members[0];
  const primary = localMember?.firstPositionPreference || "MIDDLE";
  const secondary = localMember?.secondPositionPreference || "FILL";

  const isSearching = matchmaking !== null;

  const setPrimary = (role: string) => {
    const nextSecondary = role === secondary && role !== "FILL" ? "FILL" : secondary;
    onSend({
      type: "set_positions",
      firstPreference: role,
      secondPreference: nextSecondary,
    });
  };

  const setSecondary = (role: string) => {
    const nextPrimary = role === primary && role !== "FILL" ? "FILL" : primary;
    onSend({
      type: "set_positions",
      firstPreference: nextPrimary,
      secondPreference: role,
    });
  };

  return (
    <div className="flex flex-1 flex-col gap-4 px-4 py-4 pb-28">
      {/* Lobby Header */}
      <div className="hex-card flex items-center justify-between rounded-lg px-4 py-3">
        <div>
          <p className="text-[10px] font-semibold tracking-[0.2em] text-[#0AC8B9] uppercase">
            Aktive Lobby
          </p>
          <h2 className="font-hextech text-lg font-bold text-[#F0E6D2]">
            {lobby.queueName}
          </h2>
        </div>
        <button
          onClick={() => onSend({ type: "leave_lobby" })}
          disabled={isSearching}
          className="flex items-center gap-1.5 rounded border border-[#785A28]/70 bg-[#010A13]/80 px-2.5 py-1.5 text-xs text-[#A09B8C] hover:text-[#F0E6D2] disabled:opacity-40"
        >
          <LogOut className="h-3.5 w-3.5" />
          <span>Verlassen</span>
        </button>
      </div>

      {/* Role Selector */}
      <div className="hex-card rounded-lg p-4">
        <div className="mb-2.5 flex items-center justify-between">
          <span className="font-hextech text-xs font-bold tracking-wider text-[#C8AA6E]">
            ROLLENWAHL
          </span>
          <span className="text-[11px] text-[#A09B8C]">
            {primary} / {secondary}
          </span>
        </div>

        <div className="space-y-3">
          <div>
            <p className="mb-1.5 text-[10px] tracking-wider text-[#A09B8C] uppercase">
              Primäre Rolle
            </p>
            <div className="grid grid-cols-6 gap-1.5">
              {ROLES.map((r) => {
                const active = primary === r.id;
                return (
                  <button
                    key={r.id}
                    disabled={isSearching}
                    onClick={() => setPrimary(r.id)}
                    className={`rounded border py-2 text-[11px] font-bold transition ${
                      active
                        ? "border-[#0AC8B9] bg-[#0AC8B9]/20 text-[#F0E6D2] shadow-[0_0_12px_rgba(10,200,185,0.3)]"
                        : "border-[#785A28]/50 bg-[#010A13]/70 text-[#A09B8C]"
                    }`}
                  >
                    {r.short}
                  </button>
                );
              })}
            </div>
          </div>

          <div>
            <p className="mb-1.5 text-[10px] tracking-wider text-[#A09B8C] uppercase">
              Sekundäre Rolle
            </p>
            <div className="grid grid-cols-6 gap-1.5">
              {ROLES.map((r) => {
                const active = secondary === r.id;
                return (
                  <button
                    key={r.id}
                    disabled={isSearching}
                    onClick={() => setSecondary(r.id)}
                    className={`rounded border py-2 text-[11px] font-bold transition ${
                      active
                        ? "border-[#C8AA6E] bg-[#C89B3C]/25 text-[#F0E6D2]"
                        : "border-[#785A28]/50 bg-[#010A13]/70 text-[#A09B8C]"
                    }`}
                  >
                    {r.short}
                  </button>
                );
              })}
            </div>
          </div>
        </div>
      </div>

      {/* Party Members */}
      <div className="hex-card rounded-lg p-4">
        <div className="mb-3 flex items-center justify-between">
          <div className="flex items-center gap-2">
            <Users className="h-4 w-4 text-[#C8AA6E]" />
            <span className="font-hextech text-xs font-bold tracking-wider text-[#C8AA6E]">
              GRUPPE ({lobby.members.length}/5)
            </span>
          </div>
          <button
            onClick={() => setShowFriends((v) => !v)}
            className="flex items-center gap-1 rounded border border-[#0AC8B9]/60 bg-[#0AC8B9]/15 px-2.5 py-1 text-xs font-semibold text-[#0AC8B9]"
          >
            <UserPlus className="h-3.5 w-3.5" />
            <span>Einladen</span>
          </button>
        </div>

        <div className="space-y-2">
          {lobby.members.map((m) => (
            <div
              key={m.puuid}
              className="flex items-center justify-between rounded border border-[#785A28]/40 bg-[#010A13]/70 px-3 py-2"
            >
              <div className="flex items-center gap-2">
                {m.isLeader && <Crown className="h-3.5 w-3.5 text-[#C89B3C]" />}
                <span className="text-sm font-medium text-[#F0E6D2]">
                  {m.summonerName}
                  {m.isLocal && <span className="ml-1.5 text-xs text-[#0AC8B9]">(Du)</span>}
                </span>
              </div>
              <span className="text-[11px] text-[#A09B8C]">
                {m.firstPositionPreference} / {m.secondPositionPreference}
              </span>
            </div>
          ))}

          {lobby.invitedNames.length > 0 && (
            <div className="pt-1 text-xs text-[#A09B8C]">
              Eingeladen:{" "}
              <span className="text-[#C8AA6E]">{lobby.invitedNames.join(", ")}</span>
            </div>
          )}
        </div>

        {/* Friends Drawer */}
        {showFriends && (
          <div className="mt-3 border-t border-[#785A28]/40 pt-3">
            <p className="mb-2 text-[11px] font-semibold tracking-wider text-[#A09B8C] uppercase">
              Online-Freunde ({friends.length})
            </p>
            {friends.length === 0 ? (
              <p className="text-xs text-[#A09B8C]">Keine Freunde online.</p>
            ) : (
              <div className="max-h-48 space-y-1.5 overflow-y-auto pr-1">
                {friends.map((f) => (
                  <div
                    key={f.puuid}
                    className="flex items-center justify-between rounded border border-[#785A28]/30 bg-[#010A13]/60 px-2.5 py-2"
                  >
                    <div className="flex items-center gap-2.5">
                      <img
                        src={profileIconUrl(ddVersion, f.icon)}
                        alt=""
                        className="h-7 w-7 rounded-full border border-[#785A28]"
                      />
                      <div>
                        <p className="text-xs font-semibold text-[#F0E6D2]">{f.gameName}</p>
                        <p className="text-[10px] text-[#A09B8C]">
                          {f.statusMessage || f.availability}
                        </p>
                      </div>
                    </div>
                    <button
                      onClick={() =>
                        onSend({
                          type: "invite_friend",
                          puuid: f.puuid,
                          gameName: f.gameName,
                        })
                      }
                      className="rounded border border-[#C8AA6E]/60 bg-[#C89B3C]/20 px-2.5 py-1 text-[11px] font-semibold text-[#F0E6D2]"
                    >
                      + Einladen
                    </button>
                  </div>
                ))}
              </div>
            )}
          </div>
        )}
      </div>

      {/* Bottom Sticky Queue Action */}
      <div className="fixed inset-x-0 bottom-0 z-20 border-t border-[#785A28]/50 bg-[#010A13]/95 px-4 py-3.5 backdrop-blur-md">
        <div className="mx-auto max-w-md">
          {isSearching ? (
            <div className="flex items-center justify-between gap-3">
              <div>
                <p className="text-[10px] font-bold tracking-[0.18em] text-[#0AC8B9] uppercase">
                  Suche Match...
                </p>
                <p className="font-mono text-2xl font-bold text-[#F0E6D2]">
                  {formatTimer(matchmaking.timeInQueue)}{" "}
                  <span className="text-xs font-normal text-[#A09B8C]">
                    / ~{formatTimer(matchmaking.estimatedQueueTime)}
                  </span>
                </p>
              </div>
              <button
                onClick={() => onSend({ type: "cancel_queue" })}
                className="hex-btn-danger flex items-center gap-1.5 rounded px-4 py-3 text-xs font-bold tracking-wider uppercase"
              >
                <X className="h-4 w-4" />
                <span>Abbrechen</span>
              </button>
            </div>
          ) : (
            <button
              onClick={() => onSend({ type: "start_queue" })}
              disabled={!lobby.canStartActivity}
              className="hex-btn-primary font-hextech flex w-full items-center justify-center gap-2.5 rounded py-4 text-base font-bold tracking-[0.16em] uppercase disabled:opacity-40"
            >
              <Play className="h-4 w-4 fill-current" />
              <span>Spiel finden</span>
            </button>
          )}
        </div>
      </div>
    </div>
  );
}
