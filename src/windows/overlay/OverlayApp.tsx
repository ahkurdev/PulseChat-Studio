import { useEffect, useLayoutEffect, useRef, useState } from 'react';
import { getCurrentWindow } from '@tauri-apps/api/window';
import {
  AppSettings,
  ChatMessage,
  DEFAULT_SETTINGS,
  OverlayBounds,
} from '@/types/chat';
import { fetchInitialState, isTauriRuntime, subscribeCoreEvents } from '@/services/tauriBridge';
import { ChatMessageCard } from '@/components/ChatMessageCard';

type ResizeDir =
  | 'North'
  | 'South'
  | 'East'
  | 'West'
  | 'NorthEast'
  | 'NorthWest'
  | 'SouthEast'
  | 'SouthWest';

interface ObsWirePacket {
  type: 'snapshot' | 'message' | 'pin' | 'clear' | 'settings' | 'streamMode';
  data?: unknown;
}

export function OverlayApp() {
  const [settings, setSettings] = useState<AppSettings>(DEFAULT_SETTINGS);
  const [messages, setMessages] = useState<ChatMessage[]>([]);
  const [exitingIds, setExitingIds] = useState<Set<string>>(new Set());
  const [pinned, setPinned] = useState<{ message: ChatMessage; expiresAt: number } | null>(null);
  const [bounds, setBounds] = useState<OverlayBounds>({ x: 36, y: 36, width: 440, height: 680 });
  const [burstMode, setBurstMode] = useState(false);

  const recentArrivalTimesRef = useRef<number[]>([]);
  const receivedAtRef = useRef<Map<string, number>>(new Map());
  const feedScrollRef = useRef<HTMLDivElement>(null);
  const fadeRef = useRef(settings.chatFadeDuration);
  fadeRef.current = settings.chatFadeDuration;
  const maxRef = useRef(settings.maxChats);
  maxRef.current = settings.maxChats;

  useEffect(() => {
    document.documentElement.style.backgroundColor = 'transparent';
    document.body.style.backgroundColor = 'transparent';

    const pushMessage = (msg: ChatMessage) => {
      const now = Date.now();
      receivedAtRef.current.set(msg.id, now);
      recentArrivalTimesRef.current = recentArrivalTimesRef.current.filter((t) => now - t < 1000);
      recentArrivalTimesRef.current.push(now);
      setBurstMode(recentArrivalTimesRef.current.length >= 12);

      setMessages((prev) => {
        if (prev.some((m) => m.id === msg.id)) return prev;
        const cap = Math.max(maxRef.current * 2, 24);
        const next = [...prev, msg];
        return next.length > cap ? next.slice(-cap) : next;
      });
    };

    if (isTauriRuntime()) {
      let cancelled = false;
      let unlistenFn: (() => void) | undefined;

      fetchInitialState().then((dto) => {
        if (cancelled) return;
        setSettings({ ...DEFAULT_SETTINGS, ...dto.settings });
        setBounds(dto.overlayBounds);
        setMessages((prev) => {
          const seen = new Set<string>();
          const merged: ChatMessage[] = [];
          for (const m of [...dto.recentMessages, ...prev]) {
            if (!seen.has(m.id)) {
              seen.add(m.id);
              merged.push(m);
            }
          }
          return merged.slice(-Math.max(dto.settings.maxChats, 24));
        });
      });

      subscribeCoreEvents((evt) => {
        if (cancelled) return;
        switch (evt.kind) {
          case 'chatMessage':
            pushMessage(evt.payload);
            break;
          case 'pinMessage':
            setPinned({
              message: evt.payload.message,
              expiresAt: Date.now() + evt.payload.durationSecs * 1000,
            });
            break;
          case 'clearMessages':
            setMessages([]);
            setPinned(null);
            break;
          case 'settingsUpdated':
            setSettings({ ...DEFAULT_SETTINGS, ...evt.payload });
            break;
          case 'overlayBoundsUpdated':
            setBounds(evt.payload);
            break;
          case 'streamModeChanged':
            setSettings((prev) => ({ ...prev, streamMode: evt.payload }));
            break;
        }
      }).then((fn) => {
        if (cancelled) {
          fn();
        } else {
          unlistenFn = fn;
        }
      });

      return () => {
        cancelled = true;
        unlistenFn?.();
      };
    }

    // OBS Browser Source WebSocket transport
    const params = new URLSearchParams(window.location.search);
    const token = params.get('token');
    const proto = window.location.protocol === 'https:' ? 'wss:' : 'ws:';
    const wsUrl = `${proto}//${window.location.host}/ws${token ? `?token=${encodeURIComponent(token)}` : ''}`;

    let socket: WebSocket | null = null;
    let reconnectTimer: number | undefined;
    let stopped = false;

    const connectWs = () => {
      if (stopped) return;
      socket = new WebSocket(wsUrl);
      socket.onmessage = (e) => {
        try {
          const pkt = JSON.parse(e.data) as ObsWirePacket;
          if (pkt.type === 'snapshot' && pkt.data && typeof pkt.data === 'object') {
            const snap = pkt.data as { settings: AppSettings; messages: ChatMessage[] };
            setSettings({ ...DEFAULT_SETTINGS, ...snap.settings });
            setMessages(snap.messages || []);
          } else if (pkt.type === 'message' && pkt.data) {
            pushMessage(pkt.data as ChatMessage);
          } else if (pkt.type === 'pin' && pkt.data) {
            const p = pkt.data as { message: ChatMessage; durationSecs: number };
            setPinned({ message: p.message, expiresAt: Date.now() + p.durationSecs * 1000 });
          } else if (pkt.type === 'clear') {
            setMessages([]);
            setPinned(null);
          } else if (pkt.type === 'settings' && pkt.data) {
            setSettings({ ...DEFAULT_SETTINGS, ...(pkt.data as AppSettings) });
          } else if (pkt.type === 'streamMode' && typeof pkt.data === 'boolean') {
            setSettings((prev) => ({ ...prev, streamMode: pkt.data as boolean }));
          }
        } catch {
          /* ignore malformed frames */
        }
      };
      socket.onclose = () => {
        if (!stopped) reconnectTimer = window.setTimeout(connectWs, 2500);
      };
    };
    connectWs();

    return () => {
      stopped = true;
      if (reconnectTimer) clearTimeout(reconnectTimer);
      socket?.close();
    };
  }, []);

  // Periodic fade cleanup with smooth side-exit animation (paid events hold 2.5x longer)
  useEffect(() => {
    const timer = setInterval(() => {
      const now = Date.now();
      const fadeMs = (fadeRef.current || 14) * 1000;
      const toExit: string[] = [];

      setMessages((prev) => {
        for (const m of prev) {
          const ttl = m.eventType !== 'chat' ? fadeMs * 2.5 : fadeMs;
          const baseTs = receivedAtRef.current.get(m.id) ?? m.timestamp;
          if (now - baseTs >= ttl) {
            toExit.push(m.id);
          }
        }
        return prev;
      });

      if (toExit.length > 0) {
        setExitingIds((prev) => {
          const next = new Set(prev);
          toExit.forEach((id) => next.add(id));
          return next;
        });
        window.setTimeout(() => {
          const expiredSet = new Set(toExit);
          toExit.forEach((id) => receivedAtRef.current.delete(id));
          setMessages((prev) => prev.filter((m) => !expiredSet.has(m.id)));
          setExitingIds((prev) => {
            const next = new Set(prev);
            toExit.forEach((id) => next.delete(id));
            return next;
          });
        }, 300);
      }

      setPinned((curr) => (curr && now >= curr.expiresAt ? null : curr));
    }, 1000);
    return () => clearInterval(timer);
  }, []);

  const visibleMessages = messages.slice(-settings.maxChats);
  const inEditMode = isTauriRuntime() && !settings.isLocked;
  const isTop = settings.chatAlign.startsWith('top');
  const isRight = settings.chatAlign.endsWith('right');

  // For bottom alignment, reverse DOM order inside flex-col-reverse so the newest
  // message is ALWAYS anchored flush at the bottom regardless of how small the window is.
  const orderedMessages = isTop ? visibleMessages : [...visibleMessages].reverse();

  // For top alignment in a short window, auto-scroll to keep the newest message visible.
  useLayoutEffect(() => {
    if (isTop && feedScrollRef.current) {
      feedScrollRef.current.scrollTop = feedScrollRef.current.scrollHeight;
    }
  }, [isTop, visibleMessages.length, bounds.height, settings.fontSize, settings.scale]);

  const alignPositionClass =
    settings.chatAlign === 'top-left'
      ? 'top-4 left-4 justify-start items-start'
      : settings.chatAlign === 'top-right'
        ? 'top-4 right-4 justify-start items-end'
        : settings.chatAlign === 'bottom-right'
          ? 'bottom-4 right-4 justify-end items-end'
          : 'bottom-4 left-4 justify-end items-start';

  const startDrag = () => {
    if (!inEditMode) return;
    getCurrentWindow().startDragging().catch(() => {});
  };

  const startResize = (dir: ResizeDir) => (e: React.MouseEvent) => {
    e.stopPropagation();
    if (!inEditMode) return;
    getCurrentWindow().startResizeDragging(dir).catch(() => {});
  };

  return (
    <div className="relative w-screen h-screen overflow-hidden select-none">
      {/* Edit Mode Frame & 8-Direction Resize Handles */}
      {inEditMode && (
        <div
          onMouseDown={startDrag}
          className="absolute inset-0 z-40 rounded-2xl border-2 border-[#FF6B2C] bg-[#070709]/45 shadow-[inset_0_0_40px_rgba(255,107,44,0.22)] cursor-move"
        >
          <div className="absolute top-3 left-1/2 -translate-x-1/2 px-3 py-1 rounded-full bg-[#0C0D12]/95 border border-[#FF6B2C]/50 text-[10px] font-bold text-white shadow-xl flex items-center gap-2 pointer-events-none whitespace-nowrap">
            <span className="w-2 h-2 rounded-full bg-[#FF6B2C] animate-pulse" />
            <span>Drag • Resize</span>
            <span className="font-mono text-[10px] text-[#FFB347] tabular-nums">
              {bounds.width}×{bounds.height}
            </span>
          </div>

          <div
            onMouseDown={startResize('NorthWest')}
            className="absolute top-0 left-0 w-4 h-4 cursor-nwse-resize"
          />
          <div
            onMouseDown={startResize('NorthEast')}
            className="absolute top-0 right-0 w-4 h-4 cursor-nesw-resize"
          />
          <div
            onMouseDown={startResize('SouthWest')}
            className="absolute bottom-0 left-0 w-4 h-4 cursor-nesw-resize"
          />
          <div
            onMouseDown={startResize('SouthEast')}
            className="absolute bottom-0 right-0 w-4 h-4 cursor-nwse-resize"
          />
          <div
            onMouseDown={startResize('North')}
            className="absolute top-0 left-4 right-4 h-2 cursor-ns-resize"
          />
          <div
            onMouseDown={startResize('South')}
            className="absolute bottom-0 left-4 right-4 h-2 cursor-ns-resize"
          />
          <div
            onMouseDown={startResize('West')}
            className="absolute left-0 top-4 bottom-4 w-2 cursor-ew-resize"
          />
          <div
            onMouseDown={startResize('East')}
            className="absolute right-0 top-4 bottom-4 w-2 cursor-ew-resize"
          />
        </div>
      )}

      {/* Chat Stream Feed */}
      <div
        className={`absolute flex flex-col gap-2 transition-opacity duration-300 ease-spring ${alignPositionClass} ${
          settings.streamMode ? 'opacity-0 pointer-events-none' : ''
        }`}
        style={{
          width: `min(${settings.chatWidth}px, calc((100vw - 32px) / ${settings.scale}))`,
          height: `calc((100vh - 32px) / ${settings.scale})`,
          opacity: settings.streamMode ? 0 : settings.opacity / 100,
          transform: `scale(${settings.scale})`,
          transformOrigin: `${isTop ? 'top' : 'bottom'} ${isRight ? 'right' : 'left'}`,
        }}
      >
        {pinned && (
          <div className="w-full shrink-0">
            <ChatMessageCard msg={pinned.message} settings={settings} isPinned />
          </div>
        )}

        <div
          ref={feedScrollRef}
          className={`w-full min-h-0 flex ${
            isTop ? 'flex-col overflow-y-auto' : 'flex-col-reverse overflow-hidden'
          } gap-2 no-scrollbar`}
        >
          {orderedMessages.map((msg) => (
            <div key={msg.id} className="w-full shrink-0">
              <ChatMessageCard
                msg={msg}
                settings={settings}
                burstMode={burstMode}
                isExiting={exitingIds.has(msg.id)}
              />
            </div>
          ))}
        </div>
      </div>
    </div>
  );
}
