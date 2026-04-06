import { writable } from 'svelte/store';

const BASE_WS = import.meta.env.VITE_WS_URL ?? 'ws://localhost:3000';

export interface WsEvent {
  event: string;
  data: unknown;
}

type EventHandler = (data: unknown) => void;

class BoardSocket {
  private ws: WebSocket | null = null;
  private boardId: string;
  private token: string;
  private handlers = new Map<string, Set<EventHandler>>();
  private reconnectTimer: ReturnType<typeof setTimeout> | null = null;
  private closed = false;

  connected = writable(false);

  constructor(boardId: string, token: string) {
    this.boardId = boardId;
    this.token = token;
    this.connect();
  }

  private connect() {
    this.ws = new WebSocket(`${BASE_WS}/ws/board/${this.boardId}?token=${this.token}`);

    this.ws.onopen = () => this.connected.set(true);

    this.ws.onmessage = (e) => {
      try {
        const event: WsEvent = JSON.parse(e.data);
        const handlers = this.handlers.get(event.event);
        handlers?.forEach((h) => h(event.data));
        // Wildcard handlers
        this.handlers.get('*')?.forEach((h) => h(event));
      } catch {}
    };

    this.ws.onclose = () => {
      this.connected.set(false);
      if (!this.closed) {
        this.reconnectTimer = setTimeout(() => this.connect(), 3000);
      }
    };

    this.ws.onerror = () => this.ws?.close();
  }

  on(event: string, handler: EventHandler): () => void {
    if (!this.handlers.has(event)) this.handlers.set(event, new Set());
    this.handlers.get(event)!.add(handler);
    return () => this.handlers.get(event)?.delete(handler);
  }

  close() {
    this.closed = true;
    if (this.reconnectTimer) clearTimeout(this.reconnectTimer);
    this.ws?.close();
  }
}

export function createBoardSocket(boardId: string, token: string): BoardSocket {
  return new BoardSocket(boardId, token);
}
