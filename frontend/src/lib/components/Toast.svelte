<script lang="ts">
  import { toasts } from '$lib/toast';
  import { fade, fly } from 'svelte/transition';
</script>

<div class="toast-container">
  {#each $toasts as toast (toast.id)}
    <div
      class="toast toast-{toast.type}"
      in:fly={{ y: 20, duration: 300 }}
      out:fade={{ duration: 200 }}
    >
      <div class="toast-content">{toast.message}</div>
      <button class="toast-close" onclick={() => toasts.remove(toast.id)}>✕</button>
    </div>
  {/each}
</div>

<style>
  .toast-container {
    position: fixed;
    bottom: 20px;
    right: 20px;
    display: flex;
    flex-direction: column;
    gap: 10px;
    z-index: 9999;
    pointer-events: none;
  }
  .toast {
    pointer-events: auto;
    min-width: 250px;
    max-width: 350px;
    padding: 12px 16px;
    border-radius: 8px;
    background: var(--bg-secondary);
    color: var(--text-primary);
    box-shadow: 0 4px 12px rgba(0, 0, 0, 0.15);
    display: flex;
    align-items: flex-start;
    justify-content: space-between;
    gap: 12px;
    border-left: 4px solid var(--border);
  }
  .toast-info { border-left-color: var(--accent); }
  .toast-success { border-left-color: var(--success); }
  .toast-warning { border-left-color: var(--warning); }
  .toast-error { border-left-color: var(--danger); }

  .toast-content {
    font-size: 0.9rem;
    line-height: 1.4;
    flex: 1;
  }
  .toast-close {
    background: none;
    border: none;
    color: var(--text-muted);
    cursor: pointer;
    font-size: 1rem;
    padding: 0;
    margin: 0;
    line-height: 1;
  }
  .toast-close:hover {
    color: var(--text-primary);
  }
</style>
