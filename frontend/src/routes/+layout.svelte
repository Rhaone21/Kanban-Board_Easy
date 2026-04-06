<script lang="ts">
  import '../app.css';
  import { page } from '$app/stores';
  import { goto } from '$app/navigation';
  import { auth } from '$lib/auth';
  import { api } from '$lib/api';
  import { onMount } from 'svelte';
  import SearchBar from '$lib/components/SearchBar.svelte';
  import Toast from '$lib/components/Toast.svelte';
  import { toasts } from '$lib/toast';

  let { children } = $props();

  const authRoutes = ['/login', '/register'];
  let isAuthPage = $derived(authRoutes.some(r => $page.url.pathname.startsWith(r)));

  let searchQuery = $state('');
  let searchResults = $state<any[]>([]);
  let searchDebounce: ReturnType<typeof setTimeout>;
  let overdueCount = $state(0);

  $effect(() => {
    if (searchQuery.trim().length < 2) { searchResults = []; return; }
    clearTimeout(searchDebounce);
    searchDebounce = setTimeout(async () => {
      try { searchResults = await api.search(searchQuery); }
      catch { searchResults = []; }
    }, 300);
  });

  onMount(() => {
    // Only check overdue tasks if authenticated and not on an auth page
    const unsub = auth.isAuthenticated.subscribe(async (v) => {
      if (v && !isAuthPage) {
        try {
          const tasks = await api.myTasks();
          const today = new Date().toISOString().split('T')[0];
          const overdue = tasks.filter(t => !t.completed && t.due_date && t.due_date < today);
          overdueCount = overdue.length;
          
          if (overdueCount > 0) {
            toasts.send(`Anda memiliki ${overdueCount} task yang melewati tenggat waktu!`, 'warning', 6000);
          }
        } catch (err) {
          console.error('Gagal mengambil tasks', err);
        }
      }
    });
    return unsub;
  });

  function logout() {
    auth.logout();
    goto('/login');
  }

  function goSearch(result: any) {
    searchQuery = '';
    searchResults = [];
    goto(`/boards/${result.board_id}`);
  }
</script>

{#if isAuthPage}
  {@render children()}
{:else}
  <div class="app-shell">
    <!-- Left Sidebar -->
    <aside class="sidebar">
      <div class="sidebar-logo">
        <span>📋</span>
        <span>Kanban</span>
      </div>

      <div class="sidebar-section">
        <a
          href="/boards"
          class="sidebar-item"
          class:active={$page.url.pathname === '/boards'}
        >
          <span class="icon">🏠</span>
          <span>Home</span>
        </a>
        <a
          href="/tasks"
          class="sidebar-item"
          class:active={$page.url.pathname === '/tasks'}
        >
          <span class="icon">✓</span>
          <span>My Tasks</span>
          {#if overdueCount > 0}
            <span class="badge">{overdueCount}</span>
          {/if}
        </a>
      </div>

      <div class="sidebar-section">
        <div class="sidebar-label">Boards</div>
        <a href="/boards" class="sidebar-item">
          <span class="icon">📁</span>
          <span>All Boards</span>
        </a>
      </div>

      <div style="flex:1"></div>

      <div class="sidebar-section">
        <button class="sidebar-item" onclick={logout}>
          <span class="icon">↩</span>
          <span>Keluar</span>
        </button>
      </div>
    </aside>

    <!-- Main Content -->
    <div class="main-content">
      <!-- Top Bar -->
      <header class="top-bar">
        <span class="top-bar-title">
          {#if $page.url.pathname === '/boards'}
            Boards
          {:else if $page.url.pathname === '/tasks'}
            My Tasks
          {:else}
            Kanban Board
          {/if}
        </span>
        <div class="top-bar-spacer"></div>
        <SearchBar bind:query={searchQuery} results={searchResults} onselect={goSearch} />
      </header>

      {@render children()}
    </div>
  </div>
{/if}

<Toast />
