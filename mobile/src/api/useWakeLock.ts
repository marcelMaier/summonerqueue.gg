import { useEffect, useRef, useState } from "react";

interface WakeLockSentinelLike {
  released: boolean;
  release: () => Promise<void>;
  addEventListener?: (type: string, listener: () => void) => void;
}

export function useWakeLock(enabled: boolean) {
  const [active, setActive] = useState(false);
  const [supported] = useState<boolean>(
    () => typeof navigator !== "undefined" && "wakeLock" in navigator
  );
  const sentinelRef = useRef<WakeLockSentinelLike | null>(null);

  useEffect(() => {
    if (!enabled || !supported) {
      sentinelRef.current?.release().catch(() => {});
      sentinelRef.current = null;
      setActive(false);
      return;
    }

    let cancelled = false;

    const requestLock = async () => {
      if (cancelled || document.visibilityState !== "visible") return;
      try {
        const wl = (navigator as any).wakeLock;
        if (!wl) return;
        const sentinel: WakeLockSentinelLike = await wl.request("screen");
        if (cancelled) {
          sentinel.release().catch(() => {});
          return;
        }
        sentinelRef.current = sentinel;
        setActive(true);
        sentinel.addEventListener?.("release", () => {
          if (!cancelled) setActive(false);
        });
      } catch {
        // Browsers may block Wake Lock on non-HTTPS LAN origins or low battery
        if (!cancelled) setActive(false);
      }
    };

    requestLock();

    const onVisibility = () => {
      if (document.visibilityState === "visible") {
        requestLock();
      }
    };
    document.addEventListener("visibilitychange", onVisibility);

    return () => {
      cancelled = true;
      document.removeEventListener("visibilitychange", onVisibility);
      sentinelRef.current?.release().catch(() => {});
      sentinelRef.current = null;
      setActive(false);
    };
  }, [enabled, supported]);

  return { active, supported };
}
