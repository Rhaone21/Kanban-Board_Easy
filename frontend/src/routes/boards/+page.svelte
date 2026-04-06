<script lang="ts">
  import { onMount } from 'svelte';
  import { goto } from '$app/navigation';
  import { api, type Board } from '$lib/api';
  import { auth } from '$lib/auth';
  import { sortable } from '$lib/sortable';

  let boards = $state<Board[]>([]);
  let loading = $state(true);
  let showNew = $state(false);
  let newName = $state('');
  let newColor = $state('#6264a7');
  let creating = $state(false);
  let viewMode = $state<'grid' | 'list'>('grid');

  const COLORS = ['#6264a7','#0078d4','#107c10','#a4262c','#ca5010','#038387','#8764b8','#c239b3'];
  const ORDER_KEY = 'kanban_board_order';

  onMount(async () => {
    const unsub = auth.isAuthenticated.subscribe(async (v) => {
      if (!v) { goto('/login'); return; }
      try {
        const fetched = await api.listBoards();
        // Apply saved order from localStorage
        const savedOrder: string[] = JSON.parse(localStorage.getItem(ORDER_KEY) ?? '[]');
        if (savedOrder.length > 0) {
          const ordered = savedOrder.map(id => fetched.find(b => b.id === id)).filter(Boolean) as Board[];
          const rest = fetched.filter(b => !savedOrder.includes(b.id));
          boards = [...ordered, ...rest];
        } else {
          boards = fetched;
        }
      } finally {
        loading = false;
      }
    });
    return unsub;
  });

  async function createBoard() {
    if (!newName.trim()) return;
    creating = true;
    try {
      const board = await api.createBoard({ name: newName, bg_color: newColor });
      boards = [board, ...boards];
      saveOrder();
      newName = '';
      showNew = false;
    } finally {
      creating = false;
    }
  }

  function saveOrder() {
    localStorage.setItem(ORDER_KEY, JSON.stringify(boards.map(b => b.id)));
  }

  function handleBoardDrop(evt: any) {
    if (evt.oldIndex === evt.newIndex) return;
    const reordered = [...boards];
    const [moved] = reordered.splice(evt.oldIndex, 1);
    reordered.splice(evt.newIndex, 0, moved);
    boards = reordered;
    saveOrder();
  }
</script>

<div class="boards-page">
  <!-- View toggle -->
  <div class="page-header">
    <div class="view-toggle">
      <button
        class="toggle-btn"
        class:active={viewMode === 'grid'}
        onclick={() => viewMode = 'grid'}
        title="Grid view"
      >⊞</button>
      <button
        class="toggle-btn"
        class:active={viewMode === 'list'}
        onclick={() => viewMode = 'list'}
        title="List view"
      >☰</button>
    </div>
  </div>

  {#if loading}
    <div class="loading">Memuat boards...</div>
  {:else if viewMode === 'grid'}
    <!-- Grid View with DnD -->
    <div
      class="boards-grid"
      use:sortable={{ group: 'boards', onEnd: handleBoardDrop, animation: 150 }}
    >
      {#each boards as board (board.id)}
        <!-- svelte-ignore a11y_click_events_have_key_events a11y_no_static_element_interactions -->
        <div
          class="board-card"
          style="background:{board.bg_color}"
          onclick={() => goto(`/boards/${board.id}`)}
          role="link"
          tabindex="0"
          onkeydown={(e) => e.key === 'Enter' && goto(`/boards/${board.id}`)}
          data-board-id={board.id}
        >
          <span class="board-name">{board.name}</span>
          <span class="drag-hint">⠿</span>
        </div>
      {/each}

      {#if showNew}
        <!-- svelte-ignore a11y_click_events_have_key_events a11y_no_static_element_interactions -->
        <div class="board-card new-form" onclick={(e) => e.stopPropagation()}>
          <!-- svelte-ignore a11y_autofocus -->
          <input
            type="text"
            placeholder="Nama board"
            bind:value={newName}
            onkeydown={(e) => { if (e.key === 'Enter') createBoard(); if (e.key === 'Escape') showNew = false; }}
            autofocus
          />
          <div class="colors">
            {#each COLORS as c}
              <button
                class="color-btn"
                class:selected={newColor === c}
                style="background:{c}"
                onclick={() => newColor = c}
                aria-label={c}
              ></button>
            {/each}
          </div>
          <div class="form-actions">
            <button class="btn btn-primary" onclick={createBoard} disabled={creating}>Buat</button>
            <button class="btn btn-ghost" onclick={() => showNew = false}>Batal</button>
          </div>
        </div>
      {:else}
        <button class="board-card add-btn" onclick={() => showNew = true}>
          ＋ Buat Board Baru
        </button>
      {/if}
    </div>

  {:else}
    <!-- List View -->
    <div class="boards-list">
      {#each boards as board (board.id)}
        <!-- svelte-ignore a11y_click_events_have_key_events a11y_no_static_element_interactions -->
        <div
          class="board-row"
          onclick={() => goto(`/boards/${board.id}`)}
          role="link"
          tabindex="0"
          onkeydown={(e) => e.key === 'Enter' && goto(`/boards/${board.id}`)}
        >
          <div class="board-row-color" style="background:{board.bg_color}"></div>
          <span class="board-row-name">{board.name}</span>
          <span class="board-row-date">{new Date(board.created_at).toLocaleDateString('id-ID', { day:'numeric', month:'short', year:'numeric' })}</span>
          <span class="board-row-arrow">→</span>
        </div>
      {/each}

      <button class="board-row add-row" onclick={() => showNew = true}>
        <div class="board-row-color" style="background:var(--bg-tertiary)"></div>
        <span class="board-row-name">＋ Buat Board Baru</span>
      </button>

      {#if showNew}
        <div class="new-form-inline">
          <!-- svelte-ignore a11y_autofocus -->
          <input
            type="text"
            placeholder="Nama board"
            bind:value={newName}
            onkeydown={(e) => { if (e.key === 'Enter') createBoard(); if (e.key === 'Escape') showNew = false; }}
            autofocus
          />
          <div class="colors">
            {#each COLORS as c}
              <button
                class="color-btn"
                class:selected={newColor === c}
                style="background:{c}"
                onclick={() => newColor = c}
                aria-label={c}
              ></button>
            {/each}
          </div>
          <div class="form-actions">
            <button class="btn btn-primary" onclick={createBoard} disabled={creating}>Buat</button>
            <button class="btn btn-ghost" onclick={() => showNew = false}>Batal</button>
          </div>
        </div>
      {/if}
    </div>
  {/if}
</div>

<style>
  .boards-page { padding: 20px 24px; overflow-y: auto; height: 100%; }

  .page-header {
    display: flex; align-items: center; justify-content: flex-end;
    margin-bottom: 16px;
  }

  .view-toggle { display: flex; gap: 2px; }
  .toggle-btn {
    padding: 5px 10px; background: var(--bg-secondary); border: 1px solid var(--border);
    color: var(--text-muted); cursor: pointer; font-size: 1rem; border-radius: 4px;
  }
  .toggle-btn:hover { background: var(--bg-tertiary); color: var(--text-primary); }
  .toggle-btn.active { background: var(--accent); color: white; border-color: var(--accent); }

  .loading { color: var(--text-muted); }

  /* Grid View */
  .boards-grid {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(200px, 1fr));
    gap: 12px;
    max-width: 1100px;
  }

  .board-card {
    height: 100px;
    border-radius: 8px;
    padding: 12px 14px;
    color: white;
    font-weight: 600;
    display: flex;
    align-items: flex-start;
    cursor: pointer;
    border: none;
    transition: filter 0.15s, transform 0.1s;
    position: relative;
    overflow: hidden;
    justify-content: space-between;
  }
  .board-card:hover { filter: brightness(1.1); transform: translateY(-1px); }
  .board-name { font-size: 0.9rem; line-height: 1.3; }
  .drag-hint {
    font-size: 1.1rem; opacity: 0.4; cursor: grab;
    position: absolute; top: 8px; right: 8px;
  }

  .add-btn {
    background: var(--bg-tertiary);
    color: var(--text-muted);
    font-size: 0.875rem;
    justify-content: center;
    align-items: center;
    border: 1px dashed var(--border);
  }
  .add-btn:hover { background: var(--bg-hover); color: var(--text-primary); filter: none; transform: none; }

  .new-form {
    background: var(--bg-secondary);
    border: 1px solid var(--border);
    height: auto; flex-direction: column; gap: 10px;
    align-items: stretch; padding: 14px; cursor: default;
  }
  .new-form:hover { filter: none; transform: none; }
  .new-form input {
    width: 100%; padding: 7px 10px;
    background: var(--bg-tertiary); border: 1px solid var(--border);
    border-radius: 4px; color: var(--text-primary); font-size: 0.875rem; box-sizing: border-box;
  }
  .new-form input:focus { outline: none; border-color: var(--accent); }

  .colors { display: flex; gap: 5px; flex-wrap: wrap; }
  .color-btn {
    width: 22px; height: 22px; border-radius: 4px;
    border: 2px solid transparent; cursor: pointer; flex-shrink: 0;
  }
  .color-btn.selected { border-color: white; }

  .form-actions { display: flex; gap: 6px; }
  .btn {
    padding: 5px 12px; border-radius: 4px; border: none;
    cursor: pointer; font-size: 0.825rem; font-weight: 500;
  }
  .btn-primary { background: var(--accent); color: white; }
  .btn-primary:hover { filter: brightness(1.1); }
  .btn-ghost { background: none; color: var(--text-secondary); }
  .btn-ghost:hover { background: var(--bg-tertiary); color: var(--text-primary); }
  .btn:disabled { opacity: 0.6; cursor: not-allowed; }

  /* List View */
  .boards-list { display: flex; flex-direction: column; gap: 4px; max-width: 800px; }

  .board-row {
    display: flex; align-items: center; gap: 12px;
    padding: 10px 16px; background: var(--bg-secondary);
    border: 1px solid var(--border); border-radius: 6px;
    cursor: pointer; transition: border-color 0.15s;
    width: 100%; text-align: left;
  }
  .board-row:hover { border-color: var(--accent); }
  .board-row-color { width: 12px; height: 12px; border-radius: 3px; flex-shrink: 0; }
  .board-row-name { flex: 1; font-size: 0.9rem; color: var(--text-primary); font-weight: 500; }
  .board-row-date { font-size: 0.75rem; color: var(--text-muted); }
  .board-row-arrow { color: var(--text-muted); font-size: 0.875rem; }

  .add-row { background: none; border-style: dashed; }
  .add-row:hover { background: var(--bg-secondary); }
  .add-row .board-row-name { color: var(--text-muted); }

  .new-form-inline {
    padding: 14px; background: var(--bg-secondary);
    border: 1px solid var(--accent); border-radius: 6px;
    display: flex; flex-direction: column; gap: 10px;
  }
  .new-form-inline input {
    padding: 7px 10px; background: var(--bg-tertiary); border: 1px solid var(--border);
    border-radius: 4px; color: var(--text-primary); font-size: 0.875rem;
  }
  .new-form-inline input:focus { outline: none; border-color: var(--accent); }

  /* DnD */
  :global(.sortable-ghost) { opacity: 0.3; }
  :global(.sortable-chosen .board-card) { box-shadow: 0 4px 20px rgba(0,0,0,0.5); }
</style>
