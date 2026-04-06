<script lang="ts">
  import { onMount } from 'svelte';
  import { goto } from '$app/navigation';
  import { page } from '$app/stores';
  import { api, type Board, type BoardDetail, type CardItem, type ListWithCards } from '$lib/api';
  import { auth } from '$lib/auth';
  import { createBoardSocket } from '$lib/ws';
  import { sortable } from '$lib/sortable';
  import CardPanel from '$lib/components/CardPanel.svelte';
  import GSheetPanel from '$lib/components/GSheetPanel.svelte';
  import BoardMembers from '$lib/components/BoardMembers.svelte';

  const boardId = $derived($page.params.id);

  let board = $state<BoardDetail | null>(null);
  let loading = $state(true);
  let selectedCardId = $state<string | null>(null);
  let addingCardListId = $state<string | null>(null);
  let newCardTitle = $state('');
  let addingList = $state(false);
  let newListName = $state('');
  let socket: ReturnType<typeof createBoardSocket> | null = null;

  // Context menu
  let contextMenu = $state<{ cardId: string; listId: string; x: number; y: number } | null>(null);
  let showMoveSubmenu = $state(false);

  // Cross-board move dialog
  let crossBoardDialog = $state<{ cardId: string } | null>(null);
  let crossBoardBoards = $state<Board[]>([]);
  let crossBoardTargetId = $state('');
  let crossBoardLists = $state<ListWithCards[]>([]);
  let crossBoardListId = $state('');
  let crossBoardLoading = $state(false);
  let crossBoardMoving = $state(false);
  let crossBoardStatus = $state<{ ok: boolean; msg: string } | null>(null);

  // Pending moves — suppress WS echo for moves we already applied optimistically
  let pendingMoves = new Set<string>();

  // Drag dedup — SortableJS onEnd fires on EVERY sortable in the group (source + dest)
  // so handleCardDrop can be called twice for the same drag. Fingerprint + time gate prevents that.
  let lastDropKey = '';
  let lastDropTime = 0;

  // Visual settings
  let visualSettingsOpen = $state(false);
  let editBgColor = $state('');
  let editBgImage = $state('');
  let editIcon = $state('');
  let visualSaving = $state(false);

  // Members modal
  let membersOpen = $state(false);
  let gsheetOpen = $state(false);

  function openVisualSettings() {
    if (!board) return;
    editBgColor = board.bg_color;
    editBgImage = board.bg_image || '';
    editIcon = board.icon || '';
    visualSettingsOpen = true;
  }

  async function saveVisualSettings() {
    if (!board) return;
    visualSaving = true;
    try {
      const updated = await api.updateBoard(board.id, {
        bg_color: editBgColor,
        bg_image: editBgImage.trim() || undefined,
        icon: editIcon.trim() || undefined,
      });
      board.bg_color = updated.bg_color;
      board.bg_image = updated.bg_image;
      board.icon = updated.icon;
      visualSettingsOpen = false;
    } catch (err: any) {
      alert(err.message || 'Gagal menyimpan pengaturan visual');
    } finally {
      visualSaving = false;
    }
  }

  onMount(() => {
    const unsub = auth.isAuthenticated.subscribe(async (v) => {
      if (!v) { goto('/login'); return; }
    });

    async function init() {
      try {
        board = await api.getBoard(boardId!);
      } finally {
        loading = false;
      }
      const token = localStorage.getItem('token');
      if (token) {
        socket = createBoardSocket(boardId!, token);
        socket.on('card:created', (data) => {
          const card = data as CardItem;
          if (!board) return;
          board.lists = board.lists.map(l =>
            l.id === card.list_id ? { ...l, cards: [...l.cards, card] } : l
          );
        });
        socket.on('card:moved', (data) => {
          const { id, list_id, position } = data as any;
          if (!board) return;
          // Skip echo if we already applied this move optimistically
          if (pendingMoves.has(id)) { pendingMoves.delete(id); return; }
          
          let movedCard: CardItem | undefined;
          board.lists = board.lists.map(l => ({
            ...l,
            cards: l.cards.filter(c => {
              if (c.id === id) {
                movedCard = { ...c, list_id, position };
                return false;
              }
              return true;
            })
          }));

          if (movedCard) {
            const mc = movedCard;
            board.lists = board.lists.map(l =>
              l.id === list_id ? { ...l, cards: [...l.cards, mc].sort((a, b) => a.position - b.position) } : l
            );
          }
        });
      }
    }

    init();

    return () => {
      unsub();
      if (socket) socket.close();
    };
  });

  async function addCard(listId: string) {
    if (!newCardTitle.trim() || !board) return;
    const list = board.lists.find(l => l.id === listId);
    const maxPos = list?.cards.reduce((m, c) => Math.max(m, c.position), 0) ?? 0;
    const card = await api.createCard(listId, newCardTitle, maxPos + 1000);
    board.lists = board.lists.map(l =>
      l.id === listId ? { ...l, cards: [...l.cards, card] } : l
    );
    newCardTitle = '';
    addingCardListId = null;
    selectedCardId = card.id; // Auto-open card
  }

  async function addList() {
    if (!newListName.trim() || !board) return;
    const list = await api.createList(boardId!, newListName);
    board.lists = [...board.lists, { ...list, cards: [] }];
    newListName = '';
    addingList = false;
  }

  // SortableJS card drop handler — can fire on BOTH source and destination sortable in the same group
  function handleCardDrop(evt: any) {
    if (!board) return;
    const fromListId = evt.from.dataset.listId;
    const toListId = evt.to.dataset.listId;
    const cardId = evt.item.dataset.cardId;
    if (fromListId === toListId && evt.oldIndex === evt.newIndex) return;

    // Dedup: skip if this exact drag was already processed within 300ms
    const dropKey = `${cardId}_${fromListId}_${toListId}_${evt.oldIndex}_${evt.newIndex}`;
    const now = Date.now();
    if (dropKey === lastDropKey && now - lastDropTime < 300) return;
    lastDropKey = dropKey;
    lastDropTime = now;

    let movedCard: CardItem | undefined;
    // Find the moved card without mutating state yet
    const sourceList = board.lists.find(l => l.id === fromListId);
    movedCard = sourceList?.cards.find(c => c.id === cardId);

    if (movedCard) {
      // Retrieve original target cards to calculate position correctly
      const targetList = board.lists.find(l => l.id === toListId);
      const cards = targetList?.cards ?? [];
      const idx = cards.findIndex(c => c.id === cardId);
      const prev = cards[idx - 1]?.position ?? 0;
      const next = cards[idx + 1]?.position ?? (prev + 2000);
      const newPos = (prev + next) / 2;

      // Mark as pending so the WS echo doesn't double-apply it
      pendingMoves.add(cardId);

      // Perform a clean, single-pass update for Svelte 5 state
      board.lists = board.lists.map(l => {
        let newListCards = l.cards;
        if (l.id === fromListId) {
          newListCards = newListCards.filter(c => c.id !== cardId);
        }
        if (l.id === toListId) {
          if (fromListId === toListId) {
             newListCards = [...newListCards.filter(c => c.id !== cardId)];
          } else {
             newListCards = [...newListCards];
          }
          newListCards.splice(evt.newIndex, 0, { ...movedCard!, list_id: toListId, position: newPos });
        }
        return { ...l, cards: newListCards };
      });

      if (fromListId !== toListId) {
        api.moveCard(cardId, toListId, newPos);
      } else {
        api.updateCard(cardId, { position: newPos });
      }
    }
  }

  function handleListDrop(evt: any) {
    if (!board || evt.oldIndex === evt.newIndex) return;
    const reordered = [...board.lists];
    const [moved] = reordered.splice(evt.oldIndex, 1);
    reordered.splice(evt.newIndex, 0, moved);
    board.lists = reordered;
    reordered.forEach((l, i) => api.updateList(l.id, { position: (i + 1) * 1000 }));
  }

  // Context menu
  function openContextMenu(e: MouseEvent, cardId: string, listId: string) {
    e.preventDefault();
    contextMenu = { cardId, listId, x: e.clientX, y: e.clientY };
    showMoveSubmenu = false;
  }

  function closeContextMenu() {
    contextMenu = null;
    showMoveSubmenu = false;
  }

  async function moveCardToList(targetListId: string) {
    if (!contextMenu || !board) return;
    const { cardId } = contextMenu;
    const targetList = board.lists.find(l => l.id === targetListId);
    const maxPos = targetList?.cards.reduce((m, c) => Math.max(m, c.position), 0) ?? 0;
    await api.moveCard(cardId, targetListId, maxPos + 1000);
    let movedCard: CardItem | undefined;
    board.lists = board.lists.map(l => ({
      ...l,
      cards: l.cards.filter(c => { if (c.id === cardId) { movedCard = c; return false; } return true; })
    }));
    if (movedCard) {
      board.lists = board.lists.map(l =>
        l.id === targetListId ? { ...l, cards: [...l.cards, { ...movedCard!, list_id: targetListId, position: maxPos + 1000 }] } : l
      );
    }
    closeContextMenu();
  }

  async function copyCardTitle() {
    if (!contextMenu || !board) return;
    const card = board.lists.flatMap(l => l.cards).find(c => c.id === contextMenu!.cardId);
    if (card) {
      try { await navigator.clipboard.writeText(card.title); } catch {}
    }
    closeContextMenu();
  }

  async function deleteCardFromMenu() {
    if (!contextMenu || !board) return;
    const { cardId } = contextMenu;
    await api.deleteCard(cardId);
    board.lists = board.lists.map(l => ({ ...l, cards: l.cards.filter(c => c.id !== cardId) }));
    if (selectedCardId === cardId) selectedCardId = null;
    closeContextMenu();
  }

  async function openCrossBoardDialog() {
    if (!contextMenu) return;
    crossBoardDialog = { cardId: contextMenu.cardId };
    crossBoardTargetId = '';
    crossBoardLists = [];
    crossBoardListId = '';
    closeContextMenu();
    crossBoardBoards = await api.listBoards();
  }

  async function selectCrossBoardTarget(targetBoardId: string) {
    crossBoardTargetId = targetBoardId;
    crossBoardListId = '';
    crossBoardLoading = true;
    try {
      const detail = await api.getBoard(targetBoardId);
      crossBoardLists = detail.lists;
    } finally {
      crossBoardLoading = false;
    }
  }

  async function executeCrossBoardMove() {
    if (!crossBoardDialog || !crossBoardListId || !board) return;
    const { cardId } = crossBoardDialog;
    const targetList = crossBoardLists.find(l => l.id === crossBoardListId);
    const maxPos = targetList?.cards.reduce((m, c) => Math.max(m, c.position), 0) ?? 0;
    crossBoardMoving = true;
    crossBoardStatus = null;
    try {
      await api.moveCard(cardId, crossBoardListId, maxPos + 1000);
      // Remove card from current board
      board.lists = board.lists.map(l => ({ ...l, cards: l.cards.filter(c => c.id !== cardId) }));
      if (selectedCardId === cardId) selectedCardId = null;
      crossBoardStatus = { ok: true, msg: '✅ Card berhasil dipindahkan!' };
      setTimeout(() => { crossBoardDialog = null; crossBoardStatus = null; }, 1200);
    } catch (err: any) {
      crossBoardStatus = { ok: false, msg: `❌ Gagal: ${err.message ?? 'Error tidak diketahui'}` };
    } finally {
      crossBoardMoving = false;
    }
  }

  function priorityColor(p: string) {
    return { urgent: 'var(--priority-urgent)', high: 'var(--priority-high)', medium: 'var(--priority-medium)', low: 'var(--priority-low)' }[p] ?? 'var(--priority-medium)';
  }

  function isDueOverdue(due?: string) {
    if (!due) return false;
    return new Date(due) < new Date();
  }

  function formatDue(due?: string) {
    if (!due) return null;
    return new Date(due).toLocaleDateString('id-ID', { day: 'numeric', month: 'short' });
  }

  function onCardUpdated(updated: CardItem) {
    if (!board) return;
    board.lists = board.lists.map(l => ({
      ...l,
      cards: l.cards.map(c => c.id === updated.id ? { ...c, ...updated } : c)
    }));
  }
</script>

{#if loading}
  <div class="loading">Memuat board...</div>
{:else if !board}
  <div class="loading">Board tidak ditemukan. <a href="/boards">Kembali</a></div>
{:else}
  <div class="board-wrap" style="background: {board.bg_image ? `linear-gradient(rgba(0,0,0,0.4), rgba(0,0,0,0.4)), url('${board.bg_image}') center/cover` : board.bg_color}">
    <div class="board-topbar" style="position: relative; z-index: 1;">
      <span class="board-title">
        {#if board.icon}<span class="board-icon">{board.icon}</span>{/if}
        {board.name}
      </span>
      <div style="flex: 1"></div>
      <button class="btn btn-ghost topbar-btn" onclick={() => membersOpen = true}>👥 Anggota</button>
      <button class="btn btn-ghost topbar-btn" onclick={() => gsheetOpen = true}>📊 KPI</button>
      <button class="btn btn-ghost topbar-btn" onclick={openVisualSettings}>⚙ Visual</button>
    </div>

    <!-- Lists -->
    <div
      class="lists-row" style="position: relative; z-index: 1;"
      use:sortable={{ group: 'lists', onEnd: handleListDrop, animation: 150 }}
    >
      {#each board.lists as list (list.id)}
        <div class="list-col" data-list-id={list.id}>
          <!-- List header -->
          <div class="list-header">
            <span class="list-name">{list.name.toUpperCase()}</span>
            <span class="list-count">{list.cards.length}</span>
          </div>

          <!-- Add task button -->
          {#if addingCardListId === list.id}
            <div class="add-card-form">
              <!-- svelte-ignore a11y_autofocus -->
              <input
                type="text"
                placeholder="Nama task..."
                bind:value={newCardTitle}
                onkeydown={(e) => { if (e.key === 'Enter') addCard(list.id); if (e.key === 'Escape') addingCardListId = null; }}
                autofocus
              />
              <div class="add-form-actions">
                <button class="btn btn-primary" onclick={() => addCard(list.id)}>Tambah</button>
                <button class="btn btn-ghost" onclick={() => addingCardListId = null}>Batal</button>
              </div>
            </div>
          {:else}
            <button class="add-task-btn" onclick={() => { addingCardListId = list.id; newCardTitle = ''; }}>
              <span>＋</span> Add task
            </button>
          {/if}

          <!-- Cards -->
          <div
            class="cards-list"
            data-list-id={list.id}
            use:sortable={{ group: { name: 'cards', pull: true, put: true }, onEnd: handleCardDrop, animation: 150 }}
          >
            {#each list.cards as card (card.id)}
              <button
                class="card-item"
                class:completed={card.completed}
                data-card-id={card.id}
                onclick={() => selectedCardId = card.id}
                oncontextmenu={(e) => openContextMenu(e, card.id, list.id)}
              >
                <div class="card-priority-bar" style="background:{priorityColor(card.priority ?? 'medium')}"></div>
                <div class="card-body">
                  <div class="card-title">{card.title}</div>
                  <div class="card-meta">
                    {#if card.due_date}
                      <span class="card-due" class:overdue={isDueOverdue(card.due_date)}>
                        📅 {formatDue(card.due_date)}
                      </span>
                    {/if}
                    {#if card.progress === 'in_progress'}
                      <span class="progress-dot in-progress">●</span>
                    {:else if card.progress === 'completed'}
                      <span class="progress-dot done">✓</span>
                    {/if}
                  </div>
                </div>
              </button>
            {/each}
          </div>
        </div>
      {/each}

      <!-- Add list -->
      {#if addingList}
        <div class="list-col new-list">
          <!-- svelte-ignore a11y_autofocus -->
          <input
            type="text"
            placeholder="Nama kolom baru..."
            bind:value={newListName}
            onkeydown={(e) => { if (e.key === 'Enter') addList(); if (e.key === 'Escape') addingList = false; }}
            autofocus
          />
          <div class="add-form-actions">
            <button class="btn btn-primary" onclick={addList}>Tambah</button>
            <button class="btn btn-ghost" onclick={() => addingList = false}>Batal</button>
          </div>
        </div>
      {:else}
        <button class="add-list-btn" onclick={() => addingList = true}>＋ Add bucket</button>
      {/if}
    </div>
  </div>

  <!-- Card Panel (centered modal) -->
  {#if selectedCardId}
    <!-- svelte-ignore a11y_click_events_have_key_events a11y_no_static_element_interactions -->
    <div class="modal-overlay" onclick={(e) => { if (e.target === e.currentTarget) selectedCardId = null; }}>
      <CardPanel
        cardId={selectedCardId}
        onclose={() => selectedCardId = null}
        onupdated={onCardUpdated}
        lists={board.lists}
      />
    </div>
  {/if}

  <!-- Context Menu -->
  {#if contextMenu}
    <!-- svelte-ignore a11y_click_events_have_key_events a11y_no_static_element_interactions -->
    <div class="ctx-backdrop" onclick={closeContextMenu}></div>
    <div class="ctx-menu" style="top:{contextMenu.y}px; left:{contextMenu.x}px;" role="menu">
      <!-- svelte-ignore a11y_click_events_have_key_events a11y_no_static_element_interactions -->
      <div
        class="ctx-item"
        onclick={() => showMoveSubmenu = !showMoveSubmenu}
        role="menuitem"
      >
        → Pindah ke list...
        {#if showMoveSubmenu}
          <div class="ctx-submenu">
            {#each board.lists.filter(l => l.id !== contextMenu?.listId) as l}
              <button class="ctx-subitem" onclick={() => moveCardToList(l.id)} role="menuitem">
                {l.name}
              </button>
            {/each}
            {#if board.lists.filter(l => l.id !== contextMenu?.listId).length === 0}
              <span class="ctx-subitem muted">Tidak ada list lain</span>
            {/if}
          </div>
        {/if}
      </div>
      <button class="ctx-item" onclick={openCrossBoardDialog} role="menuitem">⇒ Pindah ke Board lain...</button>
      <button class="ctx-item" onclick={copyCardTitle} role="menuitem">📋 Salin judul</button>
      <div class="ctx-sep"></div>
      <button class="ctx-item danger" onclick={deleteCardFromMenu} role="menuitem">🗑 Hapus</button>
    </div>
  {/if}

  <!-- Cross-board move dialog -->
  {#if crossBoardDialog}
    <!-- svelte-ignore a11y_click_events_have_key_events a11y_no_static_element_interactions -->
    <div class="modal-overlay" onclick={(e) => { if (e.target === e.currentTarget) crossBoardDialog = null; }}>
      <div class="crossboard-dialog">
        <h3 class="cb-title">Pindah ke Board Lain</h3>

        <div class="cb-section">
          <p class="cb-label">Pilih Board Tujuan</p>
          <div class="cb-list">
            {#each crossBoardBoards.filter(b => b.id !== boardId) as b}
              <button
                class="cb-item"
                class:selected={crossBoardTargetId === b.id}
                onclick={() => selectCrossBoardTarget(b.id)}
                style="--dot: {b.bg_color}"
              >
                <span class="cb-dot"></span>{b.name}
              </button>
            {/each}
          </div>
        </div>

        {#if crossBoardTargetId}
          <div class="cb-section">
            <p class="cb-label">Pilih List Tujuan</p>
            {#if crossBoardLoading}
              <p class="cb-muted">Memuat...</p>
            {:else}
              <div class="cb-list">
                {#each crossBoardLists as l}
                  <button
                    class="cb-item"
                    class:selected={crossBoardListId === l.id}
                    onclick={() => crossBoardListId = l.id}
                  >
                    {l.name}
                  </button>
                {/each}
              </div>
            {/if}
          </div>
        {/if}

        <div class="cb-actions">
          <button class="btn btn-primary" onclick={executeCrossBoardMove} disabled={!crossBoardListId || crossBoardMoving}>
            {crossBoardMoving ? 'Memindahkan...' : 'Pindahkan'}
          </button>
          <button class="btn btn-ghost" onclick={() => { crossBoardDialog = null; crossBoardStatus = null; }}>Batal</button>
        </div>
        {#if crossBoardStatus}
          <p class="cb-status" class:cb-status-ok={crossBoardStatus.ok} class:cb-status-err={!crossBoardStatus.ok}>
            {crossBoardStatus.msg}
          </p>
        {/if}
      </div>
    </div>
  {/if}

  <!-- Visual Settings Modal -->
  {#if visualSettingsOpen}
    <!-- svelte-ignore a11y_click_events_have_key_events a11y_no_static_element_interactions -->
    <div class="modal-overlay" onclick={(e) => { if (e.target === e.currentTarget) visualSettingsOpen = false; }}>
      <div class="crossboard-dialog">
        <h3 class="cb-title">Pengaturan Visual Board</h3>
        
        <div class="cb-section">
          <label class="cb-label" for="color-picker">Warna Dasar</label>
          <input id="color-picker" type="color" bind:value={editBgColor} style="width:100%; height: 40px; cursor: pointer;" />
        </div>

        <div class="cb-section">
          <label class="cb-label" for="bg-img">Background Image (URL)</label>
          <input id="bg-img" type="text" class="modal-input" placeholder="https://..." bind:value={editBgImage} />
        </div>

        <div class="cb-section">
          <label class="cb-label" for="bg-icon">Icon (Emoji)</label>
          <input id="bg-icon" type="text" class="modal-input" placeholder="🔥" bind:value={editIcon} maxlength="2" />
        </div>

        <div class="cb-actions" style="margin-top: 16px;">
          <button class="btn btn-primary" onclick={saveVisualSettings} disabled={visualSaving}>
            {visualSaving ? 'Menyimpan...' : 'Simpan'}
          </button>
          <button class="btn btn-ghost" onclick={() => visualSettingsOpen = false}>Batal</button>
        </div>
      </div>
    </div>
  {/if}

  {#if membersOpen}
    <BoardMembers boardId={boardId!} onclose={() => membersOpen = false} />
  {/if}

  {#if gsheetOpen}
    <!-- svelte-ignore a11y_click_events_have_key_events a11y_no_static_element_interactions -->
    <div class="modal-overlay" onclick={(e) => { if (e.target === e.currentTarget) gsheetOpen = false; }}>
      <GSheetPanel boardId={boardId!} onclose={() => gsheetOpen = false} />
    </div>
  {/if}
{/if}

<style>
  .loading { padding: 40px; color: var(--text-muted); text-align: center; }
  .board-wrap { display: flex; flex-direction: column; height: 100%; overflow: hidden; background-color: var(--board-bg); background-image: var(--board-bg-img); background-size: cover; background-position: center; }
  .board-topbar {
    padding: 12px 20px;
    border-bottom: 1px solid var(--border);
    display: flex; align-items: center; gap: 12px;
    flex-shrink: 0;
  }
  .board-title { font-weight: 700; font-size: 1rem; }
  .lists-row {
    display: flex;
    gap: 0;
    padding: 0;
    overflow-x: auto;
    overflow-y: hidden;
    flex: 1;
  }
  .list-col {
    min-width: 320px;
    max-width: 320px;
    border-right: 1px solid var(--border);
    display: flex;
    flex-direction: column;
    background: rgba(18, 18, 18, 0.45);
    flex-shrink: 0;
  }
  .list-header {
    padding: 12px 16px 8px;
    display: flex; align-items: center; gap: 8px;
    cursor: grab;
  }
  .list-name { font-weight: 700; font-size: 0.75rem; letter-spacing: 0.06em; color: var(--text-secondary); }
  .list-count {
    font-size: 0.75rem; color: var(--text-muted);
    background: var(--bg-tertiary); border-radius: 10px;
    padding: 1px 7px;
  }
  .add-task-btn {
    display: flex; align-items: center; gap: 8px;
    margin: 0 10px 8px;
    padding: 8px 12px;
    background: var(--bg-secondary);
    border: 1px solid var(--border);
    border-radius: 6px;
    color: var(--text-secondary);
    cursor: pointer;
    font-size: 0.875rem;
    width: calc(100% - 20px);
    text-align: left;
    transition: background 0.1s, color 0.1s;
  }
  .add-task-btn:hover { background: var(--bg-tertiary); color: var(--text-primary); }
  .add-card-form {
    margin: 0 10px 8px;
    background: var(--bg-secondary);
    border: 1px solid var(--accent);
    border-radius: 6px;
    padding: 8px;
  }
  .add-card-form input {
    width: 100%; padding: 6px 8px; margin-bottom: 8px;
    background: var(--bg-tertiary); border: 1px solid var(--border);
    border-radius: 4px; color: var(--text-primary); font-size: 0.875rem;
    box-sizing: border-box;
  }
  .add-form-actions { display: flex; gap: 6px; }
  .btn {
    padding: 5px 12px; border-radius: 4px; border: none;
    cursor: pointer; font-size: 0.825rem; font-weight: 500;
  }
  .btn-primary { background: var(--accent); color: white; }
  .btn-primary:hover { filter: brightness(1.1); }
  .btn-ghost { background: none; color: var(--text-secondary); }
  .btn-ghost:hover { background: var(--bg-tertiary); color: var(--text-primary); }
  .cards-list {
    flex: 1;
    overflow-y: auto;
    padding: 0 10px 10px;
    display: flex;
    flex-direction: column;
    gap: 6px;
    min-height: 40px;
  }
  .card-item {
    background: var(--bg-card);
    border: 1px solid var(--border);
    border-radius: 6px;
    padding: 0;
    cursor: pointer;
    text-align: left;
    width: 100%;
    display: flex;
    overflow: hidden;
    transition: border-color 0.15s, box-shadow 0.15s;
  }
  .card-item:hover { border-color: var(--accent); box-shadow: 0 2px 8px rgba(0,0,0,0.3); }
  .card-item.completed { opacity: 0.55; }
  .card-priority-bar { width: 4px; min-width: 4px; }
  .card-body { padding: 10px 12px; flex: 1; }
  .card-title { font-size: 0.875rem; color: var(--text-primary); line-height: 1.4; }
  .card-meta { display: flex; align-items: center; gap: 8px; margin-top: 6px; flex-wrap: wrap; }
  .card-due { font-size: 0.72rem; color: var(--text-muted); }
  .card-due.overdue { color: var(--danger); }
  .progress-dot { font-size: 0.75rem; }
  .progress-dot.in-progress { color: var(--warning); }
  .progress-dot.done { color: var(--success); }
  .add-list-btn {
    min-width: 200px;
    margin: 12px;
    padding: 10px 16px;
    background: var(--bg-secondary);
    border: 1px dashed var(--border);
    border-radius: 6px;
    color: var(--text-muted);
    cursor: pointer;
    font-size: 0.875rem;
    white-space: nowrap;
    height: fit-content;
    transition: background 0.1s, color 0.1s;
  }
  .add-list-btn:hover { background: var(--bg-tertiary); color: var(--text-primary); }
  .new-list {
    min-width: 280px; max-width: 280px;
    padding: 12px;
    background: var(--bg-secondary);
  }
  .new-list input {
    width: 100%; padding: 8px; margin-bottom: 8px;
    background: var(--bg-tertiary); border: 1px solid var(--border);
    border-radius: 4px; color: var(--text-primary); font-size: 0.875rem;
    box-sizing: border-box;
  }

  /* Modal overlay (centered) */
  .modal-overlay {
    position: fixed; inset: 0;
    background: rgba(0,0,0,0.65);
    display: flex; align-items: center; justify-content: center;
    z-index: 500;
    padding: 16px;
  }

  /* Context menu */
  .ctx-backdrop {
    position: fixed; inset: 0; z-index: 800;
  }
  .ctx-menu {
    position: fixed;
    z-index: 900;
    background: var(--bg-secondary);
    border: 1px solid var(--border);
    border-radius: 8px;
    box-shadow: 0 8px 24px rgba(0,0,0,0.5);
    min-width: 180px;
    padding: 4px;
    overflow: visible;
  }
  .ctx-item {
    display: flex; align-items: center; justify-content: space-between;
    width: 100%; text-align: left;
    padding: 8px 12px;
    background: none; border: none;
    color: var(--text-primary); font-size: 0.825rem;
    cursor: pointer; border-radius: 4px;
    position: relative;
  }
  .ctx-item:hover { background: var(--bg-tertiary); }
  .ctx-item.danger { color: var(--danger); }
  .ctx-item.danger:hover { background: rgba(224,82,82,0.1); }
  .ctx-sep { height: 1px; background: var(--border); margin: 4px 0; }
  .ctx-submenu {
    position: absolute;
    left: 100%; top: 0;
    background: var(--bg-secondary);
    border: 1px solid var(--border);
    border-radius: 8px;
    box-shadow: 0 8px 24px rgba(0,0,0,0.5);
    min-width: 160px;
    padding: 4px;
  }
  .ctx-subitem {
    display: block; width: 100%; text-align: left;
    padding: 7px 12px;
    background: none; border: none;
    color: var(--text-primary); font-size: 0.825rem;
    cursor: pointer; border-radius: 4px;
  }
  .ctx-subitem:hover { background: var(--bg-tertiary); }
  .ctx-subitem.muted { color: var(--text-muted); cursor: default; }

  /* SortableJS */
  :global(.sortable-ghost) { opacity: 0.3; }
  :global(.sortable-chosen) { box-shadow: 0 4px 16px rgba(0,0,0,0.5); }

  /* Cross-board dialog */
  .crossboard-dialog {
    background: var(--bg-secondary);
    border: 1px solid var(--border);
    border-radius: 10px;
    padding: 24px;
    width: 360px;
    max-height: 80vh;
    overflow-y: auto;
    display: flex;
    flex-direction: column;
    gap: 16px;
  }
  .cb-title { font-size: 1rem; font-weight: 700; margin: 0; }
  .cb-section { display: flex; flex-direction: column; gap: 6px; }
  .cb-label { font-size: 0.75rem; color: var(--text-muted); text-transform: uppercase; letter-spacing: 0.05em; margin: 0; }
  .cb-list { display: flex; flex-direction: column; gap: 3px; }
  .cb-item {
    display: flex; align-items: center; gap: 8px;
    padding: 8px 10px; border-radius: 6px; border: none;
    background: var(--bg-tertiary); color: var(--text-primary);
    cursor: pointer; font-size: 0.875rem; text-align: left;
  }
  .cb-item:hover { background: var(--bg-hover, var(--bg-tertiary)); filter: brightness(1.1); }
  .cb-item.selected { background: var(--accent); color: white; }
  .cb-dot { width: 10px; height: 10px; border-radius: 50%; background: var(--dot); flex-shrink: 0; }
  .cb-muted { font-size: 0.8rem; color: var(--text-muted); margin: 0; }
  .cb-actions { display: flex; gap: 8px; }
  .cb-status { font-size: 0.8rem; margin: 0; padding: 6px 10px; border-radius: 4px; }
  .cb-status-ok { color: var(--success); background: rgba(71,207,132,0.08); }
  .cb-status-err { color: var(--danger); background: rgba(224,82,82,0.08); }

  .modal-input {
    width: 100%; padding: 8px; box-sizing: border-box; background: var(--bg-tertiary);
    border: 1px solid var(--border); border-radius: 4px; color: var(--text-primary); font-size: 0.9rem;
  }
  .modal-input:focus { outline: none; border-color: var(--accent); }
  .board-icon { margin-right: 8px; }
  .topbar-btn { padding: 4px 8px; font-size: 0.85rem; color: #fff; background: rgba(0,0,0,0.3); border: 1px solid rgba(255,255,255,0.2) }
  .topbar-btn:hover { background: rgba(0,0,0,0.5); }

  .bg-blur-overlay {
    position: absolute;
    top: 0; left: 0; right: 0; bottom: 0;
    backdrop-filter: blur(12px);
    -webkit-backdrop-filter: blur(12px);
    background: rgba(0, 0, 0, 0.35);
    z-index: 0;
    pointer-events: none;
  }
</style>
