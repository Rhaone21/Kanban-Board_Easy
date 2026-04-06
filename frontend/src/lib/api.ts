const BASE = import.meta.env.VITE_API_URL ?? 'http://localhost:3000';

function getToken(): string | null {
  return typeof localStorage !== 'undefined' ? localStorage.getItem('token') : null;
}

async function request<T>(
  method: string,
  path: string,
  body?: unknown,
  isFormData = false
): Promise<T> {
  const token = getToken();
  const headers: Record<string, string> = {};

  if (token) headers['Authorization'] = `Bearer ${token}`;
  if (!isFormData && body) headers['Content-Type'] = 'application/json';

  const res = await fetch(`${BASE}${path}`, {
    method,
    headers,
    body: isFormData ? (body as FormData) : body ? JSON.stringify(body) : undefined,
  });

  if (!res.ok) {
    const err = await res.json().catch(() => ({ error: 'Unknown error' }));
    throw new Error(err.error ?? `HTTP ${res.status}`);
  }

  if (res.status === 204) return undefined as T;
  return res.json();
}

export const api = {
  // Auth
  register: (data: { email: string; name: string; password: string }) =>
    request<{ token: string; user: User }>('POST', '/api/auth/register', data),
  login: (data: { email: string; password: string }) =>
    request<{ token: string; user: User }>('POST', '/api/auth/login', data),
  me: () => request<User>('GET', '/api/auth/me'),

  // Boards
  listBoards: () => request<Board[]>('GET', '/api/boards'),
  createBoard: (data: { name: string; description?: string; bg_color?: string }) =>
    request<Board>('POST', '/api/boards', data),
  getBoard: (id: string) => request<BoardDetail>('GET', `/api/boards/${id}`),
  updateBoard: (id: string, data: Partial<Board>) =>
    request<Board>('PATCH', `/api/boards/${id}`, data),
  deleteBoard: (id: string) => request<void>('DELETE', `/api/boards/${id}`),
  listMembers: (id: string) => request<BoardMember[]>('GET', `/api/boards/${id}/members`),
  addMember: (id: string, data: { email: string; role?: string }) =>
    request<BoardMember>('POST', `/api/boards/${id}/members`, data),
  removeMember: (boardId: string, userId: string) =>
    request<void>('DELETE', `/api/boards/${boardId}/members/${userId}`),

  // Labels
  listLabels: (boardId: string) => request<Label[]>('GET', `/api/boards/${boardId}/labels`),
  createLabel: (boardId: string, data: { name?: string; color: string }) =>
    request<Label>('POST', `/api/boards/${boardId}/labels`, data),
  updateLabel: (id: string, data: { name?: string; color?: string }) =>
    request<Label>('PATCH', `/api/labels/${id}`, data),
  deleteLabel: (id: string) => request<void>('DELETE', `/api/labels/${id}`),
  addCardLabel: (cardId: string, labelId: string) =>
    request<void>('POST', `/api/cards/${cardId}/labels/${labelId}`),
  removeCardLabel: (cardId: string, labelId: string) =>
    request<void>('DELETE', `/api/cards/${cardId}/labels/${labelId}`),

  // Lists
  createList: (boardId: string, name: string) =>
    request<List>('POST', `/api/boards/${boardId}/lists`, { name }),
  updateList: (id: string, data: { name?: string; position?: number }) =>
    request<List>('PATCH', `/api/lists/${id}`, data),
  deleteList: (id: string) => request<void>('DELETE', `/api/lists/${id}`),

  // Cards
  createCard: (listId: string, title: string, position?: number) =>
    request<CardItem>('POST', `/api/lists/${listId}/cards`, { title, position }),
  getCard: (id: string) => request<CardDetail>('GET', `/api/cards/${id}`),
  updateCard: (id: string, data: Partial<CardItem>) =>
    request<CardItem>('PATCH', `/api/cards/${id}`, data),
  moveCard: (id: string, list_id: string, position: number) =>
    request<CardItem>('POST', `/api/cards/${id}/move`, { list_id, position }),
  deleteCard: (id: string) => request<void>('DELETE', `/api/cards/${id}`),
  assignMember: (cardId: string, userId: string) =>
    request<void>('POST', `/api/cards/${cardId}/members/${userId}`),
  unassignMember: (cardId: string, userId: string) =>
    request<void>('DELETE', `/api/cards/${cardId}/members/${userId}`),

  // Checklists
  createChecklist: (cardId: string, name: string) =>
    request<Checklist>('POST', `/api/cards/${cardId}/checklists`, { name }),
  updateChecklist: (id: string, name: string) =>
    request<Checklist>('PATCH', `/api/checklists/${id}`, { name }),
  deleteChecklist: (id: string) => request<void>('DELETE', `/api/checklists/${id}`),
  createItem: (checklistId: string, content: string) =>
    request<ChecklistItem>('POST', `/api/checklists/${checklistId}/items`, { content }),
  updateItem: (id: string, data: { content?: string; is_completed?: boolean; position?: number }) =>
    request<ChecklistItem>('PATCH', `/api/checklist-items/${id}`, data),
  deleteItem: (id: string) => request<void>('DELETE', `/api/checklist-items/${id}`),

  // Comments
  listComments: (cardId: string) => request<Comment[]>('GET', `/api/cards/${cardId}/comments`),
  createComment: (cardId: string, content: string) =>
    request<Comment>('POST', `/api/cards/${cardId}/comments`, { content }),
  updateComment: (id: string, content: string) =>
    request<Comment>('PATCH', `/api/comments/${id}`, { content }),
  deleteComment: (id: string) => request<void>('DELETE', `/api/comments/${id}`),

  // Attachments
  uploadAttachment: (cardId: string, file: File) => {
    const form = new FormData();
    form.append('file', file);
    return request<Attachment>('POST', `/api/cards/${cardId}/attachments`, form, true);
  },
  downloadAttachmentUrl: (id: string) => `${BASE}/api/attachments/${id}`,
  deleteAttachment: (id: string) => request<void>('DELETE', `/api/attachments/${id}`),

  // Card links
  addLink: (cardId: string, data: { url: string; title?: string }) =>
    request<CardLink>('POST', `/api/cards/${cardId}/links`, data),
  updateLink: (id: string, data: { url?: string; title?: string }) =>
    request<CardLink>('PATCH', `/api/card-links/${id}`, data),
  deleteLink: (id: string) => request<void>('DELETE', `/api/card-links/${id}`),

  // My Tasks
  myTasks: () => request<MyTask[]>('GET', '/api/me/tasks'),

  // Search
  search: (q: string) => request<SearchResult[]>('GET', `/api/search?q=${encodeURIComponent(q)}`),

  // Google Sheets KPI
  linkSheet: (boardId: string, data: { sheet_id: string; creds_json: string }) =>
    request<void>('POST', `/api/boards/${boardId}/gsheet/link`, data),
  previewKpi: (boardId: string) => request<KpiRow[]>('GET', `/api/boards/${boardId}/gsheet/preview`),
  syncSheet: (boardId: string) => request<{ synced_rows: number; sheet_id: string }>('POST', `/api/boards/${boardId}/gsheet/sync`),

  // Card Assignment
  addCardMember: (cardId: string, userId: string) =>
    request<void>('POST', `/api/cards/${cardId}/members/${userId}`),
  removeCardMember: (cardId: string, userId: string) =>
    request<void>('DELETE', `/api/cards/${cardId}/members/${userId}`),
};

// Types
export interface User {
  id: string;
  email: string;
  name: string;
  avatar_url?: string;
}

export interface Board {
  id: string;
  name: string;
  description?: string;
  owner_id: string;
  bg_color: string;
  bg_image?: string;
  icon?: string;
  created_at: string;
}

export interface BoardDetail extends Board {
  lists: ListWithCards[];
}

export interface BoardMember {
  user_id: string;
  name: string;
  email: string;
  avatar_url?: string;
  role: string;
}

export interface Label {
  id: string;
  board_id: string;
  name?: string;
  color: string;
}

export interface List {
  id: string;
  board_id: string;
  name: string;
  position: number;
  archived: number;
  created_at: string;
}

export interface ListWithCards extends List {
  cards: CardItem[];
}

export interface CardItem {
  id: string;
  list_id: string;
  board_id: string;
  title: string;
  description?: string;
  position: number;
  start_date?: string;
  due_date?: string;
  priority: string;
  progress: string;
  completed: boolean;
  archived: boolean;
  created_at: string;
}

export interface CardLink {
  id: string;
  card_id: string;
  url: string;
  title?: string;
  created_at: string;
}

export interface CardDetail extends CardItem {
  members: { user_id: string; name: string; avatar_url?: string }[];
  labels: Label[];
  checklists: Checklist[];
  comments: Comment[];
  attachments: Attachment[];
  links: CardLink[];
}

export interface Checklist {
  id: string;
  card_id: string;
  name: string;
  position: number;
  items: ChecklistItem[];
}

export interface ChecklistItem {
  id: string;
  checklist_id: string;
  content: string;
  is_completed: boolean;
  position: number;
}

export interface Comment {
  id: string;
  card_id: string;
  user_id: string;
  user_name: string;
  content: string;
  created_at: string;
  updated_at?: string;
}

export interface Attachment {
  id: string;
  filename: string;
  file_size?: number;
  created_at: string;
}

export interface MyTask {
  id: string;
  title: string;
  list_id: string;
  list_name: string;
  board_id: string;
  board_name: string;
  due_date?: string;
  priority: string;
  progress: string;
  completed: number;
}

export interface SearchResult {
  id: string;
  title: string;
  board_id: string;
  board_name: string;
  list_name: string;
  progress: string;
  priority: string;
}

export interface KpiRow {
  card_id: string;
  card_title: string;
  board_name: string;
  list_name: string;
  assigned_to: string;
  start_date?: string;
  due_date?: string;
  priority: string;
  progress: string;
  completed: boolean;
  completed_at?: string;
  created_at: string;
}
