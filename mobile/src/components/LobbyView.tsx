import { useEffect, useState } from "react";
import { Crown, LogOut, Play, Snowflake, UserPlus, Users, X } from "lucide-react";
import { ROLES, formatRoleLabel, profileIconUrl, roleIconUrl } from "../data/ddragon";
import type { MobileStrings } from "../i18n";
import type { ClientCommand, FriendInfo, LobbyState, MatchmakingState } from "../types";

interface Props {
  lobby: LobbyState;
  matchmaking: MatchmakingState | null;
  friends: FriendInfo[];
  ddVersion: string;
  strings: MobileStrings;
  onSend: (cmd: ClientCommand) => void;
}

function formatTimer(seconds: number): string {
  const s = Math.max(0, Math.floor(seconds));
  const mins = Math.floor(s / 60);
  const secs = s % 60;
  return `${mins}:${secs.toString().padStart(2, "0")}`;
}

function RoleBadgeIcon({ roleId, className = "h-5 w-5" }: { roleId: string; className?: string }) {
  const url = roleIconUrl(roleId);
  if (!url) return null;
  return (
    <img
      src={url}
      alt={roleId}
      className={className}
      onError={(e) => {
        (e.currentTarget as HTMLImageElement).style.display = "none";
      }}
    />
  );
}

export function LobbyView({ lobby, matchmaking, friends, ddVersion, strings, onSend }: Props) {
  const [showFriends, setShowFriends] = useState(false);
  const localMember = lobby.members.find((m) => m.isLocal) ?? lobby.members[0];

  const primary = localMember?.firstPositionPreference || "MIDDLE";
  const isFillPrimary = primary === "FILL";
  const secondary = isFillPrimary
    ? "UNSELECTED"
    : localMember?.secondPositionPreference || "FILL";

  const isSearching = matchmaking !== null;
  const [liveQueueTime, setLiveQueueTime] = useState(matchmaking?.timeInQueue ?? 0);

  useEffect(() => {
    if (!matchmaking) {
      setLiveQueueTime(0);
      return;
    }
    const syncedAt = Date.now();
    const base = matchmaking.timeInQueue;
    setLiveQueueTime(base);
    const id = window.setInterval(() => {
      setLiveQueueTime(base + (Date.now() - syncedAt) / 1000);
    }, 250);
    return () => window.clearInterval(id);
  }, [matchmaking?.timeInQueue, isSearching]);

  // Clean League-accurate role selection (no duplicate lanes, FILL disables secondary)
  const handleSelectPrimary = (role: string) => {
    if (role === primary) return;

    if (role === "FILL") {
      onSend({
        type: "set_positions",
        firstPreference: "FILL",
        secondPreference: "UNSELECTED",
      });
      return;
    }

    // If clicking the current secondary role, cleanly swap Primary <-> Secondary
    if (role === secondary) {
      const nextSecondary = primary === "FILL" || primary === "UNSELECTED" ? "FILL" : primary;
      onSend({
        type: "set_positions",
        firstPreference: role,
        secondPreference: nextSecondary,
      });
      return;
    }

    const nextSecondary =
      secondary === "UNSELECTED" || !secondary ? "FILL" : secondary;
    onSend({
      type: "set_positions",
      firstPreference: role,
      secondPreference: nextSecondary,
    });
  };

  const handleSelectSecondary = (role: string) => {
    if (isFillPrimary || role === secondary) return;

    // If clicking the current primary role, cleanly swap Primary <-> Secondary
    if (role === primary) {
      const fallbackPrimary = secondary === "FILL" || secondary === "UNSELECTED" ? "MIDDLE" : secondary;
      onSend({
        type: "set_positions",
        firstPreference: fallbackPrimary === role ? "TOP" : fallbackPrimary,
        secondPreference: role,
      });
      return;
    }

    onSend({
      type: "set_positions",
      firstPreference: primary,
      secondPreference: role,
    });
  };

  return (
    <div className="flex flex-1 flex-col gap-4 px-4 py-4 pb-28">
      {/* Lobby Header */}
      <div className="hex-card flex items-center justify-between rounded-lg px-4 py-3">
        <div className="flex items-center gap-2.5">
          {!lobby.showPositionSelector && (
            <div className="flex h-9 w-9 items-center justify-center rounded border border-[#38BDF8]/40 bg-[#010A13] text-[#38BDF8]">
              <Snowflake className="h-4 w-4" />
            </div>
          )}
          <div>
            <p className="text-[10px] font-semibold tracking-[0.2em] text-[#0AC8B9] uppercase">
              {strings.activeLobby}
            </p>
            <h2 className="font-hextech text-lg font-bold text-[#F0E6D2]">
              {lobby.queueName}
            </h2>
          </div>
        </div>
        <button
          onClick={() => onSend({ type: "leave_lobby" })}
          disabled={isSearching}
          className="flex items-center gap-1.5 rounded border border-[#785A28]/70 bg-[#010A13]/80 px-2.5 py-1.5 text-xs text-[#A09B8C] hover:text-[#F0E6D2] disabled:opacity-40"
        >
          <LogOut className="h-3.5 w-3.5" />
          <span>{strings.leave}</span>
        </button>
      </div>

      {/* Role Selector (Only for Draft/Ranked queues, hidden in ARAM / ARAM: Mayhem) */}
      {lobby.showPositionSelector && (
        <div className="hex-card rounded-lg p-4">
          <div className="mb-3 flex items-center justify-between">
            <span className="font-hextech text-xs font-bold tracking-wider text-[#C8AA6E]">
              {strings.roleSelect}
            </span>
            <span className="text-[11px] font-medium text-[#A09B8C]">
              {isFillPrimary
                ? strings.fillAll
                : `${formatRoleLabel(primary)} / ${formatRoleLabel(secondary)}`}
            </span>
          </div>

          <div className="space-y-3.5">
            {/* Primary Role */}
            <div>
              <p className="mb-2 text-[10px] font-semibold tracking-wider text-[#A09B8C] uppercase">
                {strings.primaryRole}
              </p>
              <div className="grid grid-cols-6 gap-1.5">
                {ROLES.map((r) => {
                  const active = primary === r.id;
                  return (
                    <button
                      key={r.id}
                      disabled={isSearching}
                      onClick={() => handleSelectPrimary(r.id)}
                      className={`flex flex-col items-center justify-center gap-1 rounded border py-2 transition ${
                        active
                          ? "border-[#0AC8B9] bg-[#0AC8B9]/20 text-[#F0E6D2] shadow-[0_0_12px_rgba(10,200,185,0.28)]"
                          : "border-[#785A28]/45 bg-[#010A13]/75 text-[#A09B8C] hover:border-[#C8AA6E]/60"
                      }`}
                    >
                      <RoleBadgeIcon
                        roleId={r.id}
                        className={`h-5 w-5 ${active ? "opacity-100" : "opacity-65"}`}
                      />
                      <span className="text-[9.5px] font-bold">{r.short}</span>
                    </button>
                  );
                })}
              </div>
            </div>

            {/* Secondary Role (hidden with explanation when Primary is FILL) */}
            {isFillPrimary ? (
              <div className="flex items-center gap-2.5 rounded border border-[#0AC8B9]/30 bg-[#0AC8B9]/8 px-3 py-2 text-xs text-[#A09B8C]">
                <RoleBadgeIcon roleId="FILL" className="h-4 w-4 shrink-0" />
                <span>{strings.fillNote}</span>
              </div>
            ) : (
              <div>
                <p className="mb-2 text-[10px] font-semibold tracking-wider text-[#A09B8C] uppercase">
                  {strings.secondaryRole}
                </p>
                <div className="grid grid-cols-6 gap-1.5">
                  {ROLES.map((r) => {
                    const active = secondary === r.id;
                    const isPrimary = primary === r.id;
                    return (
                      <button
                        key={r.id}
                        disabled={isSearching}
                        onClick={() => handleSelectSecondary(r.id)}
                        title={isPrimary ? "Klicken zum Tauschen mit Primärrolle" : r.label}
                        className={`flex flex-col items-center justify-center gap-1 rounded border py-2 transition ${
                          active
                            ? "border-[#C8AA6E] bg-[#C89B3C]/22 text-[#F0E6D2] shadow-[0_0_10px_rgba(200,155,60,0.25)]"
                            : isPrimary
                              ? "border-[#785A28]/25 bg-[#010A13]/35 text-[#A09B8C]/45"
                              : "border-[#785A28]/45 bg-[#010A13]/75 text-[#A09B8C] hover:border-[#C8AA6E]/60"
                        }`}
                      >
                        <RoleBadgeIcon
                          roleId={r.id}
                          className={`h-5 w-5 ${
                            active ? "opacity-100" : isPrimary ? "opacity-25" : "opacity-60"
                          }`}
                        />
                        <span className="text-[9.5px] font-bold">{r.short}</span>
                      </button>
                    );
                  })}
                </div>
              </div>
            )}
          </div>
        </div>
      )}

      {/* Party Members */}
      <div className="hex-card rounded-lg p-4">
        <div className="mb-3 flex items-center justify-between">
          <div className="flex items-center gap-2">
            <Users className="h-4 w-4 text-[#C8AA6E]" />
            <span className="font-hextech text-xs font-bold tracking-wider text-[#C8AA6E]">
              {strings.party} ({lobby.members.length}/5)
            </span>
          </div>
          <button
            onClick={() => setShowFriends((v) => !v)}
            className="flex items-center gap-1 rounded border border-[#0AC8B9]/60 bg-[#0AC8B9]/15 px-2.5 py-1 text-xs font-semibold text-[#0AC8B9]"
          >
            <UserPlus className="h-3.5 w-3.5" />
            <span>{strings.invite}</span>
          </button>
        </div>

        <div className="space-y-2">
          {lobby.members.map((m) => (
            <div
              key={m.puuid}
              className="flex items-center justify-between rounded border border-[#785A28]/40 bg-[#010A13]/75 px-3 py-2"
            >
              <div className="flex items-center gap-2">
                {m.isLeader && <Crown className="h-3.5 w-3.5 text-[#C89B3C]" />}
                <span className="text-sm font-medium text-[#F0E6D2]">
                  {m.summonerName}
                  {m.isLocal && <span className="ml-1.5 text-xs text-[#0AC8B9]">(Du)</span>}
                </span>
              </div>
              {lobby.showPositionSelector && (
                <div className="flex items-center gap-1.5">
                  <RoleBadgeIcon roleId={m.firstPositionPreference} className="h-4 w-4" />
                  {m.firstPositionPreference !== "FILL" &&
                    m.secondPositionPreference &&
                    m.secondPositionPreference !== "UNSELECTED" && (
                      <>
                        <span className="text-[10px] text-[#785A28]">/</span>
                        <RoleBadgeIcon roleId={m.secondPositionPreference} className="h-4 w-4 opacity-75" />
                      </>
                    )}
                </div>
              )}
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
              {strings.onlineFriends} ({friends.length})
            </p>
            {friends.length === 0 ? (
              <p className="text-xs text-[#A09B8C]">{strings.noFriends}</p>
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
                  {strings.searching}
                </p>
                <p className="font-mono text-2xl font-bold text-[#F0E6D2]">
                  {formatTimer(liveQueueTime)}{" "}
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
                <span>{strings.cancel}</span>
              </button>
            </div>
          ) : (
            <button
              onClick={() => onSend({ type: "start_queue" })}
              disabled={!lobby.canStartActivity}
              className="hex-btn-primary font-hextech flex w-full items-center justify-center gap-2.5 rounded py-4 text-base font-bold tracking-[0.16em] uppercase disabled:opacity-40"
            >
              <Play className="h-4 w-4 fill-current" />
              <span>{strings.findMatch}</span>
            </button>
          )}
        </div>
      </div>
    </div>
  );
}
