import { useCallback, useEffect, useRef, useState } from "react";
import type { AppState, ClientCommand, ServerMessage } from "../types";

export interface ToastItem {
  id: number;
  level: "info" | "success" | "error";
  message: string;
}

const TOKEN_STORAGE_KEY = "summonerqueue_token";

function getInitialToken(): string {
  const params = new URLSearchParams(window.location.search);
  const urlToken = params.get("token");
  if (urlToken) {
    localStorage.setItem(TOKEN_STORAGE_KEY, urlToken);
    const cleanUrl = window.location.pathname;
    window.history.replaceState({}, "", cleanUrl);
    return urlToken;
  }
  return localStorage.getItem(TOKEN_STORAGE_KEY) || "";
}

export function useSocket(authFailedMessage: string) {
  const [token, setTokenState] = useState<string>(getInitialToken);
  const [connected, setConnected] = useState(false);
  const [authError, setAuthError] = useState<string | null>(null);
  const [state, setState] = useState<AppState | null>(null);
  const [toasts, setToasts] = useState<ToastItem[]>([]);
  const wsRef = useRef<WebSocket | null>(null);
  const toastIdRef = useRef(1);
  const hasConnectedRef = useRef(false);

  const pushToast = useCallback((level: ToastItem["level"], message: string) => {
    const id = toastIdRef.current++;
    setToasts((prev) => [...prev.slice(-2), { id, level, message }]);
    setTimeout(() => {
      setToasts((prev) => prev.filter((t) => t.id !== id));
    }, 3200);
  }, []);

  const setToken = useCallback((next: string) => {
    const trimmed = next.trim();
    if (trimmed) {
      localStorage.setItem(TOKEN_STORAGE_KEY, trimmed);
    } else {
      localStorage.removeItem(TOKEN_STORAGE_KEY);
      setState(null);
    }
    hasConnectedRef.current = false;
    setAuthError(null);
    setTokenState(trimmed);
  }, []);

  useEffect(() => {
    if (!token) {
      setConnected(false);
      return;
    }

    let cancelled = false;
    let reconnectTimer: number | undefined;

    const connect = () => {
      if (cancelled) return;
      const proto = window.location.protocol === "https:" ? "wss:" : "ws:";
      const wsUrl = `${proto}//${window.location.host}/ws?token=${encodeURIComponent(token)}`;
      const ws = new WebSocket(wsUrl);
      wsRef.current = ws;

      ws.onopen = () => {
        if (cancelled) return;
        hasConnectedRef.current = true;
        setConnected(true);
        setAuthError(null);
      };

      ws.onmessage = (ev) => {
        try {
          const msg: ServerMessage = JSON.parse(ev.data);
          if (msg.type === "state_sync") {
            setState(msg.state);
          } else if (msg.type === "toast") {
            pushToast(msg.level, msg.message);
          }
        } catch {
          // ignore malformed messages
        }
      };

      ws.onclose = () => {
        if (cancelled) return;
        setConnected(false);
        if (!hasConnectedRef.current) {
          // Initial auth failed (wrong PIN or server down) — show error cleanly without spam loop
          setAuthError(authFailedMessage);
        } else {
          reconnectTimer = window.setTimeout(connect, 2000);
        }
      };

      ws.onerror = () => {
        ws.close();
      };
    };

    connect();

    return () => {
      cancelled = true;
      if (reconnectTimer) window.clearTimeout(reconnectTimer);
      wsRef.current?.close();
    };
  }, [token, pushToast, authFailedMessage]);

  const send = useCallback((cmd: ClientCommand) => {
    if (wsRef.current && wsRef.current.readyState === WebSocket.OPEN) {
      wsRef.current.send(JSON.stringify(cmd));
    }
  }, []);

  return {
    token,
    setToken,
    connected,
    authError,
    state,
    toasts,
    send,
  };
}
