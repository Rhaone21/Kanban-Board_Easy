<script lang="ts">
  import { onMount } from 'svelte';
  import { goto } from '$app/navigation';
  import { auth } from '$lib/auth';
  import { api, type MyTask } from '$lib/api';
  import CardPanel from '$lib/components/CardPanel.svelte';

  type Tab = 'all' | 'overdue' | 'today' | 'completed';

  let tasks = $state<MyTask[]>([]);
  let loading = $state(true);
  let activeTab = $state<Tab>('all');
  let selectedCardId = $state<string | null>(null);

  onMount(async () => {
    const unsub = auth.isAuthenticated.subscribe(async (v) => {
      if (!v) { goto('/login'); return; }
    });
    try {
      tasks = await api.myTasks();
    } finally {
      loading = false;
    }
    return unsub;
  });

  const now = new Date();
  const todayStr = now.toISOString().slice(0, 10);

  function isOverdue(t: MyTask) {
    return !t.completed && !!t.due_date && new Date(t.due_date) < now;
  }

  function isDueToday(t: MyTask) {
    return !t.completed && t.due_date?.slice(0, 10) === todayStr;
  }

  const filtered = $derived(
    activeTab === 'all' ? tasks.filter(t => !t.completed) :
    activeTab === 'overdue' ? tasks.filter(isOverdue) :
    activeTab === 'today' ? tasks.filter(isDueToday) :
    tasks.filter(t => t.completed)
  );

  // Group by board
  const grouped = $derived(() => {
    const map = new Map<string, { board_name: string; tasks: MyTask[] }>();
    for (const t of filtered) {
      if (!map.has(t.board_id)) map.set(t.board_id, { board_name: t.board_name, tasks: [] });
      map.get(t.board_id)!.tasks.push(t);
    }
    return [...map.values()];
  });

  const overdueCount = $derived(tasks.filter(isOverdue).length);
  const todayCount = $derived(tasks.filter(isDueToday).length);

  function priorityColor(p: string) {
    return { urgent: 'var(--priority-urgent)', high: 'var(--priority-high)', medium: 'var(--priority-medium)', low: 'var(--priority-low)' }[p] ?? 'var(--priority-medium)';
  }

  function formatDue(due?: string) {
    if (!due) return null;
    return new Date(due).toLocaleDateString('id-ID', { day: 'numeric', month: 'short' });
  }

  function onCardUpdated() {
    // Refresh tasks after update
    api.myTasks().then(t => { tasks = t; });
  }
</script>

<div class="tasks-page">
  <div class="tasks-tabs">
    <button class="tab" class:active={activeTab === 'all'} onclick={() => activeTab = 'all'}>
      Semua <span class="tab-count">{tasks.filter(t => !t.completed).length}</span>
    </button>
    <button class="tab" class:active={activeTab === 'overdue'} onclick={() => activeTab = 'overdue'}>
      Terlambat
      {#if overdueCount > 0}<span class="tab-count overdue">{overdueCount}</span>{/if}
    </button>
    <button class="tab" class:active={activeTab === 'today'} onclick={() => activeTab = 'today'}>
      Due Hari Ini
      {#if todayCount > 0}<span class="tab-count today">{todayCount}</span>{/if}
    </button>
    <button class="tab" class:active={activeTab === 'completed'} onclick={() => activeTab = 'completed'}>
      Selesai <span class="tab-count">{tasks.filter(t => t.completed).length}</span>
    </button>
  </div>

  <div class="tasks-content" class:panel-open={!!selectedCardId}>
    <div class="tasks-list">
      {#if loading}
        <div class="empty">Memuat...</div>
      {:else if grouped().length === 0}
        <div class="empty">
          {activeTab === 'overdue' ? 'Tidak ada task terlambat.' :
           activeTab === 'today' ? 'Tidak ada task jatuh tempo hari ini.' :
           activeTab === 'completed' ? 'Belum ada task selesai.' :
           'Belum ada task yang di-assign ke kamu.'}
        </div>
      {:else}
        {#each grouped() as group}
          <div class="board-group">
            <div class="board-group-header">
              <a href="/boards/{group.tasks[0].board_id}" class="board-link">📁 {group.board_name}</a>
            </div>
            {#each group.tasks as task (task.id)}
              <button
                class="task-row"
                class:completed={task.completed}
                onclick={() => selectedCardId = task.id}
              >
                <div class="task-priority-bar" style="background:{priorityColor(task.priority)}"></div>
                <div class="task-body">
                  <div class="task-title">{task.title}</div>
                  <div class="task-meta">
                    <span class="task-list">{task.list_name}</span>
                    {#if task.due_date}
                      <span class="task-due" class:overdue={isOverdue(task)}>
                        📅 {formatDue(task.due_date)}
                      </span>
                    {/if}
                    {#if task.progress === 'in_progress'}
                      <span class="prog-dot inprog">● In Progress</span>
                    {:else if task.completed}
                      <span class="prog-dot done">✓ Selesai</span>
                    {/if}
                  </div>
                </div>
              </button>
            {/each}
          </div>
        {/each}
      {/if}
    </div>

    {#if selectedCardId}
      <CardPanel
        cardId={selectedCardId}
        onclose={() => selectedCardId = null}
        onupdated={onCardUpdated}
      />
    {/if}
  </div>
</div>

<style>
  .tasks-page { display: flex; flex-direction: column; height: 100%; overflow: hidden; }

  .tasks-tabs {
    display: flex;
    gap: 0;
    border-bottom: 1px solid var(--border);
    padding: 0 20px;
    flex-shrink: 0;
  }

  .tab {
    display: flex; align-items: center; gap: 6px;
    padding: 10px 16px;
    background: none;
    border: none;
    border-bottom: 2px solid transparent;
    color: var(--text-muted);
    cursor: pointer;
    font-size: 0.875rem;
    font-weight: 500;
    margin-bottom: -1px;
    transition: color 0.15s;
  }
  .tab:hover { color: var(--text-primary); }
  .tab.active { color: var(--text-primary); border-bottom-color: var(--accent); }

  .tab-count {
    font-size: 0.7rem;
    padding: 1px 6px;
    border-radius: 8px;
    background: var(--bg-tertiary);
    color: var(--text-muted);
  }
  .tab-count.overdue { background: rgba(224,82,82,0.2); color: var(--priority-urgent); }
  .tab-count.today { background: rgba(212,160,23,0.2); color: var(--priority-high); }

  .tasks-content {
    display: flex;
    flex: 1;
    overflow: hidden;
  }

  .tasks-list {
    flex: 1;
    overflow-y: auto;
    padding: 20px;
  }

  .empty {
    color: var(--text-muted);
    padding: 2rem;
    text-align: center;
    font-size: 0.875rem;
  }

  .board-group { margin-bottom: 24px; }

  .board-group-header {
    padding: 0 0 8px;
    border-bottom: 1px solid var(--border);
    margin-bottom: 8px;
  }

  .board-link {
    color: var(--text-muted);
    text-decoration: none;
    font-size: 0.75rem;
    font-weight: 700;
    text-transform: uppercase;
    letter-spacing: 0.06em;
  }
  .board-link:hover { color: var(--accent); }

  .task-row {
    display: flex;
    width: 100%;
    text-align: left;
    background: var(--bg-card);
    border: 1px solid var(--border);
    border-radius: 6px;
    margin-bottom: 6px;
    cursor: pointer;
    padding: 0;
    overflow: hidden;
    transition: border-color 0.15s, box-shadow 0.15s;
  }
  .task-row:hover { border-color: var(--accent); box-shadow: 0 2px 8px rgba(0,0,0,0.3); }
  .task-row.completed { opacity: 0.5; }

  .task-priority-bar { width: 4px; min-width: 4px; }

  .task-body { padding: 10px 14px; flex: 1; }

  .task-title { font-size: 0.875rem; color: var(--text-primary); line-height: 1.4; margin-bottom: 4px; }

  .task-meta {
    display: flex; align-items: center; gap: 10px; flex-wrap: wrap;
  }

  .task-list {
    font-size: 0.72rem;
    color: var(--text-muted);
    background: var(--bg-tertiary);
    padding: 1px 6px;
    border-radius: 3px;
  }

  .task-due { font-size: 0.72rem; color: var(--text-muted); }
  .task-due.overdue { color: var(--danger); }

  .prog-dot { font-size: 0.72rem; }
  .prog-dot.inprog { color: var(--warning); }
  .prog-dot.done { color: var(--success); }
</style>
