<script lang="ts">
  import { api, type KpiRow } from '$lib/api';

  let { boardId, onclose }: { boardId: string; onclose: () => void } = $props();

  let tab = $state<'link' | 'preview'>('link');
  let sheetId = $state('');
  let jsonKey = $state('');
  let linking = $state(false);
  let linkMsg = $state('');
  let previewing = $state(false);
  let rows = $state<KpiRow[]>([]);
  let previewError = $state('');
  let syncing = $state(false);
  let syncMsg = $state('');

  async function linkSheet() {
    if (!sheetId.trim() || !jsonKey.trim()) { linkMsg = 'Sheet ID dan JSON key wajib diisi'; return; }
    let parsed: any;
    try { parsed = JSON.parse(jsonKey); } catch { linkMsg = 'JSON key tidak valid'; return; }
    linking = true; linkMsg = '';
    try {
      await api.linkGSheet(boardId, { sheet_id: sheetId.trim(), service_account_json: parsed });
      linkMsg = '✅ Berhasil dihubungkan!';
    } catch (e: any) {
      linkMsg = '❌ ' + (e.message ?? 'Gagal');
    } finally { linking = false; }
  }

  async function loadPreview() {
    previewing = true; previewError = ''; rows = [];
    try {
      rows = await api.previewKpi(boardId);
      tab = 'preview';
    } catch (e: any) {
      previewError = e.message ?? 'Gagal memuat preview';
    } finally { previewing = false; }
  }

  async function syncNow() {
    syncing = true; syncMsg = '';
    try {
      const res = await api.syncSheet(boardId);
      syncMsg = `✅ ${res.synced_rows} baris berhasil disync ke Sheet`;
    } catch (e: any) {
      syncMsg = '❌ ' + (e.message ?? 'Gagal sync');
    } finally { syncing = false; }
  }

  function priorityLabel(p: string) {
    return { urgent: '🔴', high: '🟠', medium: '🔵', low: '⚫' }[p] ?? p;
  }
  function progressLabel(p: string) {
    return { not_started: 'Belum', in_progress: 'Berjalan', completed: 'Selesai' }[p] ?? p;
  }
</script>

<!-- svelte-ignore a11y_click_events_have_key_events a11y_no_static_element_interactions -->
<div class="panel" onclick={(e) => e.stopPropagation()}>
  <div class="panel-header">
    <h3 class="panel-title">📊 Google Sheets KPI</h3>
    <button class="close-btn" onclick={onclose}>✕</button>
  </div>

  <div class="tabs">
    <button class="tab" class:active={tab === 'link'} onclick={() => tab = 'link'}>Hubungkan</button>
    <button class="tab" class:active={tab === 'preview'} onclick={loadPreview}>Preview KPI</button>
  </div>

  {#if tab === 'link'}
    <div class="form-section">
      <p class="hint">Hubungkan Google Sheet untuk sync data KPI dari board ini.</p>
      <label class="field-label">Google Sheet ID</label>
      <input class="input" placeholder="1BxiMVs0XRA5nFMdKvBdBZjgmUUqptlbs74OgVE2upms" bind:value={sheetId} />
      <label class="field-label" style="margin-top:12px">Service Account JSON Key</label>
      <textarea class="input textarea" placeholder="Paste isi file JSON service account di sini..." bind:value={jsonKey} rows="6"></textarea>
      {#if linkMsg}<p class="msg">{linkMsg}</p>{/if}
      <div class="btn-row" style="margin-top:12px">
        <button class="btn btn-primary" onclick={linkSheet} disabled={linking}>{linking ? 'Menyimpan...' : 'Hubungkan'}</button>
      </div>
    </div>

    <div class="form-section" style="margin-top:16px; border-top:1px solid var(--border); padding-top:16px;">
      <p class="field-label" style="margin-bottom:8px">Sync sekarang</p>
      {#if syncMsg}<p class="msg">{syncMsg}</p>{/if}
      <button class="btn btn-primary" onclick={syncNow} disabled={syncing}>{syncing ? 'Menyinkronkan...' : '⟳ Sync ke Sheet'}</button>
    </div>

  {:else}
    {#if previewing}
      <p class="hint">Memuat data...</p>
    {:else if previewError}
      <p class="msg error">{previewError}</p>
    {:else if rows.length === 0}
      <p class="hint">Belum ada data KPI. Pastikan board sudah dihubungkan ke Sheet.</p>
    {:else}
      <div class="table-wrap">
        <table class="kpi-table">
          <thead>
            <tr>
              <th>Card</th><th>List</th><th>Assignee</th><th>Prioritas</th><th>Status</th><th>Tenggat</th>
            </tr>
          </thead>
          <tbody>
            {#each rows as r}
              <tr>
                <td>{r.card_title}</td>
                <td>{r.list_name}</td>
                <td>{r.assigned_to || '—'}</td>
                <td>{priorityLabel(r.priority)}</td>
                <td>{progressLabel(r.progress)}</td>
                <td>{r.due_date ? r.due_date.slice(0,10) : '—'}</td>
              </tr>
            {/each}
          </tbody>
        </table>
      </div>
      <div style="margin-top:12px; display:flex; gap:8px; align-items:center;">
        <button class="btn btn-primary" onclick={syncNow} disabled={syncing}>{syncing ? 'Menyinkronkan...' : '⟳ Sync ke Sheet'}</button>
        {#if syncMsg}<span class="msg" style="font-size:0.82rem">{syncMsg}</span>{/if}
      </div>
    {/if}
  {/if}
</div>

<style>
  .panel {
    background: var(--bg-secondary); border: 1px solid var(--border);
    border-radius: 12px; width: 640px; max-height: 85vh;
    display: flex; flex-direction: column; overflow: hidden;
  }
  .panel-header { display: flex; align-items: center; padding: 16px 20px 0; gap: 8px; }
  .panel-title { margin: 0; font-size: 1rem; font-weight: 700; flex: 1; }
  .close-btn { background: none; border: none; color: var(--text-muted); cursor: pointer; font-size: 1.1rem; padding: 4px; }
  .close-btn:hover { color: var(--text-primary); }
  .tabs { display: flex; gap: 2px; padding: 12px 20px 0; border-bottom: 1px solid var(--border); }
  .tab { background: none; border: none; padding: 8px 16px; cursor: pointer; color: var(--text-muted); font-size: 0.875rem; border-bottom: 2px solid transparent; }
  .tab.active { color: var(--accent); border-bottom-color: var(--accent); }
  .form-section { padding: 16px 20px; }
  .field-label { display: block; font-size: 0.72rem; font-weight: 700; text-transform: uppercase; letter-spacing: 0.05em; color: var(--text-muted); margin-bottom: 4px; }
  .input { width: 100%; padding: 8px 10px; background: var(--bg-tertiary); border: 1px solid var(--border); border-radius: 6px; color: var(--text-primary); font-size: 0.875rem; box-sizing: border-box; }
  .input:focus { outline: none; border-color: var(--accent); }
  .textarea { resize: vertical; font-family: monospace; font-size: 0.78rem; }
  .hint { font-size: 0.82rem; color: var(--text-muted); margin: 12px 20px 0; }
  .msg { font-size: 0.82rem; margin: 6px 0 0; }
  .msg.error { color: var(--priority-urgent, #c4314b); }
  .btn-row { display: flex; gap: 8px; }
  .table-wrap { overflow: auto; padding: 12px 20px 0; flex: 1; }
  .kpi-table { width: 100%; border-collapse: collapse; font-size: 0.82rem; }
  .kpi-table th { text-align: left; padding: 6px 10px; font-size: 0.7rem; text-transform: uppercase; letter-spacing: 0.05em; color: var(--text-muted); border-bottom: 1px solid var(--border); }
  .kpi-table td { padding: 7px 10px; border-bottom: 1px solid var(--border); color: var(--text-primary); }
  .kpi-table tr:hover td { background: var(--bg-tertiary); }
</style>
