<script lang="ts">
  import { onMount } from 'svelte';
  import { api, type BoardMember } from '$lib/api';
  import { auth } from '$lib/auth';

  let { boardId, onclose } = $props<{
    boardId: string;
    onclose: () => void;
  }>();

  let members = $state<BoardMember[]>([]);
  let loading = $state(true);
  let error = $state('');

  // auth.user is a Svelte store; use $auth.user destructuring via the nested store
  const { user: userStore } = auth;
  let isAdmin = $derived(members.find(m => m.user_id === $userStore?.id)?.role === 'admin');

  // Add member
  let inviteEmail = $state('');
  let inviteRole = $state('member');
  let inviting = $state(false);

  async function loadMembers() {
    try {
      loading = true;
      members = await api.listMembers(boardId);
    } catch (err: any) {
      error = err.message || 'Gagal memuat anggota';
    } finally {
      loading = false;
    }
  }

  onMount(loadMembers);

  async function addMember() {
    if (!inviteEmail.trim()) return;
    inviting = true;
    error = '';
    try {
      await api.addMember(boardId, { email: inviteEmail.trim(), role: inviteRole });
      inviteEmail = '';
      await loadMembers();
    } catch (err: any) {
      error = err.message || 'Gagal menambahkan anggota';
    } finally {
      inviting = false;
    }
  }

  async function removeMember(targetId: string) {
    if (!confirm('Hapus anggota ini dari board?')) return;
    try {
      await api.removeMember(boardId, targetId);
      await loadMembers();
    } catch (err: any) {
      alert(err.message || 'Gagal menghapus anggota');
    }
  }
</script>

<!-- svelte-ignore a11y_click_events_have_key_events a11y_no_static_element_interactions -->
<div class="modal-overlay" onclick={(e) => { if (e.target === e.currentTarget) onclose(); }}>
  <div class="members-dialog">
    <div class="dialog-header">
      <h3 class="dialog-title">Anggota Board</h3>
      <button class="btn-close" onclick={onclose}>✕</button>
    </div>

    {#if loading}
      <div class="dialog-body"><p class="muted">Memuat anggota...</p></div>
    {:else}
      <div class="dialog-body">
        {#if error}
          <div class="error-msg">{error}</div>
        {/if}

        {#if isAdmin}
          <div class="invite-form">
            <input type="email" placeholder="Email pengguna..." bind:value={inviteEmail} class="member-input" />
            <select bind:value={inviteRole} class="member-select">
              <option value="member">Member</option>
              <option value="admin">Admin</option>
            </select>
            <button class="btn btn-primary" disabled={inviting || !inviteEmail} onclick={addMember}>
              {inviting ? '...' : 'Tambah'}
            </button>
          </div>
        {/if}

        <div class="members-list">
          {#each members as m (m.user_id)}
            <div class="member-item">
              <div class="member-avatar">
                {#if m.avatar_url}
                  <img src={m.avatar_url} alt={m.name} />
                {:else}
                  {m.name.charAt(0).toUpperCase()}
                {/if}
              </div>
              <div class="member-info">
                <div class="member-name">{m.name} {#if m.user_id === $userStore?.id}<span class="muted">(Anda)</span>{/if}</div>
                <div class="member-email">{m.email}</div>
              </div>
              <div class="member-role">
                <span class="badge" class:admin={m.role === 'admin'}>{m.role.toUpperCase()}</span>
                {#if isAdmin && m.user_id !== $userStore?.id}
                  <button class="btn-remove" onclick={() => removeMember(m.user_id)} title="Hapus">✕</button>
                {/if}
              </div>
            </div>
          {/each}
        </div>
      </div>
    {/if}
  </div>
</div>

<style>
  .members-dialog {
    background: var(--bg-secondary);
    border-radius: 8px;
    width: 90%;
    max-width: 480px;
    border: 1px solid var(--border);
    box-shadow: 0 8px 24px rgba(0,0,0,0.4);
    display: flex;
    flex-direction: column;
    max-height: 85vh;
  }
  .dialog-header {
    padding: 16px 20px;
    border-bottom: 1px solid var(--border);
    display: flex; justify-content: space-between; align-items: center;
  }
  .dialog-title { margin: 0; font-size: 1.1rem; color: var(--text-primary); }
  .btn-close { background: none; border: none; color: var(--text-muted); cursor: pointer; font-size: 1.2rem; }
  .btn-close:hover { color: var(--text-primary); }
  
  .dialog-body { padding: 20px; overflow-y: auto; }
  .error-msg { background: rgba(224,82,82,0.1); color: var(--danger); padding: 10px; border-radius: 6px; margin-bottom: 16px; font-size: 0.9rem; }
  
  .invite-form {
    display: flex;
    gap: 8px;
    margin-bottom: 24px;
  }
  .member-input, .member-select {
    background: var(--bg-tertiary);
    border: 1px solid var(--border);
    color: var(--text-primary);
    padding: 8px;
    border-radius: 4px;
    font-size: 0.9rem;
  }
  .member-input { flex: 1; }
  
  .members-list {
    display: flex;
    flex-direction: column;
    gap: 12px;
  }
  .member-item {
    display: flex;
    align-items: center;
    gap: 12px;
    padding: 8px 0;
    border-bottom: 1px solid var(--border);
  }
  .member-item:last-child { border-bottom: none; }
  
  .member-avatar {
    width: 40px; height: 40px;
    border-radius: 50%;
    background: var(--accent);
    color: #fff;
    display: flex; align-items: center; justify-content: center;
    font-weight: bold;
    font-size: 1.1rem;
    overflow: hidden;
  }
  .member-avatar img { width: 100%; height: 100%; object-fit: cover; }
  
  .member-info { flex: 1; display: flex; flex-direction: column; gap: 4px; }
  .member-name { font-size: 0.95rem; font-weight: 600; color: var(--text-primary); }
  .member-email { font-size: 0.8rem; color: var(--text-muted); }
  
  .member-role { display: flex; align-items: center; gap: 12px; }
  .badge { font-size: 0.7rem; padding: 2px 6px; border-radius: 10px; background: var(--bg-tertiary); color: var(--text-muted); }
  .badge.admin { background: rgba(0, 121, 191, 0.2); color: var(--accent); }
  
  .btn-remove {
    background: none; border: none; color: var(--text-muted); cursor: pointer; padding: 4px;
  }
  .btn-remove:hover { color: var(--danger); background: rgba(224,82,82,0.1); border-radius: 4px; }
  .muted { color: var(--text-muted); }
</style>
