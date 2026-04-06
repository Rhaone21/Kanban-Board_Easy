<script lang="ts">
  import type { SearchResult } from '$lib/api';

  let {
    query = $bindable(''),
    results,
    onselect,
  }: {
    query: string;
    results: SearchResult[];
    onselect: (r: SearchResult) => void;
  } = $props();

  let focused = $state(false);
  let showDropdown = $derived(focused && results.length > 0);

  function priorityIcon(p: string) {
    return { urgent: '🔴', high: '🟠', medium: '🔵', low: '⚫' }[p] ?? '🔵';
  }
</script>

<div class="search-wrap" onfocusin={() => focused = true} onfocusout={() => setTimeout(() => focused = false, 150)}>
  <span class="search-icon">🔍</span>
  <input
    class="search-input"
    type="text"
    placeholder="Cari kartu..."
    bind:value={query}
  />
  {#if showDropdown}
    <div class="search-dropdown">
      {#each results as r (r.id)}
        <button class="search-result" onclick={() => onselect(r)}>
          <div class="search-result-title">{priorityIcon(r.priority)} {r.title}</div>
          <div class="search-result-meta">{r.board_name} › {r.list_name}</div>
        </button>
      {/each}
    </div>
  {/if}
</div>

<style>
  button { width: 100%; text-align: left; border: none; background: none; cursor: pointer; }
</style>
