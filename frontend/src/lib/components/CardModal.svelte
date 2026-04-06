<script lang="ts">
  import { api, type CardDetail, type Checklist, type ChecklistItem, type Comment } from '$lib/api';

  let { cardId, onclose }: { cardId: string; onclose: () => void } = $props();

  let card = $state<CardDetail | null>(null);
  let loading = $state(true);
  let editingTitle = $state(false);
  let titleDraft = $state('');
  let editingDesc = $state(false);
  let descDraft = $state('');
  let newComment = $state('');
  let newChecklistName = $state('');
  let addingChecklist = $state(false);
  let newItemContent: Record<string, string> = $state({});

  async function load() {
    loading = true;
    try { card = await api.getCard(cardId); }
    finally { loading = false; }
  }

  $effect(() => { load(); });

  async function saveTitle() {
    if (!card || !titleDraft.trim()) return;
    await api.updateCard(card.id, { title: titleDraft });
    card.title = titleDraft;
    editingTitle = false;
  }

  async function saveDesc() {
    if (!card) return;
    await api.updateCard(card.id, { description: descDraft });
    card.description = descDraft;
    editingDesc = false;
  }

  async function toggleComplete() {
    if (!card) return;
    await api.updateCard(card.id, { completed: !card.completed });
    card.completed = !card.completed;
  }

  async function saveDueDate(e: Event) {
    if (!card) return;
    const val = (e.target as HTMLInputElement).value;
    await api.updateCard(card.id, { due_date: val || undefined });
    card.due_date = val || undefined;
  }

  async function addComment() {
    if (!card || !newComment.trim()) return;
    const c = await api.createComment(card.id, newComment);
    card.comments = [...card.comments, c];
    newComment = '';
  }

  async function deleteComment(commentId: string) {
    if (!card) return;
    await api.deleteComment(commentId);
    card.comments = card.comments.filter(c => c.id !== commentId);
  }

  async function addChecklist() {
    if (!card || !newChecklistName.trim()) return;
    const cl = await api.createChecklist(card.id, newChecklistName);
    card.checklists = [...card.checklists, { ...cl, items: [] }];
    newChecklistName = '';
    addingChecklist = false;
  }

  async function addItem(checklistId: string) {
    if (!card || !newItemContent[checklistId]?.trim()) return;
    const item = await api.createItem(checklistId, newItemContent[checklistId]);
    card.checklists = card.checklists.map(cl =>
      cl.id === checklistId ? { ...cl, items: [...cl.items, item] } : cl
    );
    newItemContent[checklistId] = '';
  }

  async function toggleItem(checklistId: string, item: ChecklistItem) {
    if (!card) return;
    await api.updateItem(item.id, { is_completed: !item.is_completed });
    card.checklists = card.checklists.map(cl =>
      cl.id === checklistId
        ? { ...cl, items: cl.items.map(i => i.id === item.id ? { ...i, is_completed: !i.is_completed } : i) }
        : cl
    );
  }

  async function deleteChecklist(clId: string) {
    if (!card) return;
    await api.deleteChecklist(clId);
    card.checklists = card.checklists.filter(cl => cl.id !== clId);
  }

  async function uploadFile(e: Event) {
    if (!card) return;
    const file = (e.target as HTMLInputElement).files?.[0];
    if (!file) return;
    const att = await api.uploadAttachment(card.id, file);
    card.attachments = [...card.attachments, att];
  }

  async function deleteAttachment(attId: string) {
    if (!card) return;
    await api.deleteAttachment(attId);
    card.attachments = card.attachments.filter(a => a.id !== attId);
  }

  function checklistProgress(cl: Checklist) {
    const total = cl.items.length;
    const done = cl.items.filter(i => i.is_completed).length;
    return { done, total, pct: total ? Math.round((done / total) * 100) : 0 };
  }

  function formatDate(d: string) {
    return new Date(d).toLocaleDateString('id-ID', { day:'numeric', month:'short', year:'numeric' });
  }

  function formatBytes(b?: number) {
    if (!b) return '';
    if (b < 1024) return `${b} B`;
    if (b < 1024 * 1024) return `${(b/1024).toFixed(1)} KB`;
    return `${(b/(1024*1024)).toFixed(1)} MB`;
  }
</script>

<!-- svelte-ignore a11y_click_events_have_key_events -->
<!-- svelte-ignore a11y_no_static_element_interactions -->
<div class="overlay" onclick={(e) => e.target === e.currentTarget && onclose()}>
  <div class="modal">
    {#if loading || !card}
      <div class="loading">Memuat...</div>
    {:else}
      <button class="close-btn" onclick={onclose}>✕</button>

      <!-- Title -->
      <div class="section">
        {#if editingTitle}
          <input
            class="title-input"
            bind:value={titleDraft}
            onblur={saveTitle}
            onkeydown={(e) => e.key === 'Enter' && saveTitle()}
            autofocus
          />
        {:else}
          <h2
            class="title"
            onclick={() => { editingTitle = true; titleDraft = card!.title; }}
            role="button"
            tabindex="0"
            onkeydown={(e) => e.key === 'Enter' && (editingTitle = true)}
          >{card.title}</h2>
        {/if}

        <!-- Labels -->
        {#if card.labels.length}
          <div class="labels">
            {#each card.labels as label}
              <span class="label" style="background:{label.color}">{label.name ?? ''}</span>
            {/each}
          </div>
        {/if}
      </div>

      <div class="body">
        <div class="main-col">
          <!-- Due date + complete -->
          <div class="meta-row">
            <label class="meta-item">
              <span>Tenggat</span>
              <input
                type="date"
                value={card.due_date?.slice(0, 10) ?? ''}
                onchange={saveDueDate}
              />
            </label>
            <label class="meta-item check">
              <input type="checkbox" checked={card.completed} onchange={toggleComplete} />
              <span>{card.completed ? 'Selesai ✓' : 'Tandai Selesai'}</span>
            </label>
          </div>

          <!-- Description -->
          <div class="section-title">Deskripsi</div>
          {#if editingDesc}
            <textarea
              class="desc-input"
              bind:value={descDraft}
              rows="5"
              placeholder="Tambah deskripsi..."
            ></textarea>
            <div class="btn-row">
              <button class="btn-primary" onclick={saveDesc}>Simpan</button>
              <button class="btn-ghost" onclick={() => editingDesc = false}>Batal</button>
            </div>
          {:else}
            <div
              class="desc"
              onclick={() => { editingDesc = true; descDraft = card!.description ?? ''; }}
              role="button"
              tabindex="0"
              onkeydown={(e) => e.key === 'Enter' && (editingDesc = true)}
            >
              {card.description || 'Klik untuk tambah deskripsi...'}
            </div>
          {/if}

          <!-- Checklists -->
          {#each card.checklists as cl (cl.id)}
            {@const prog = checklistProgress(cl)}
            <div class="checklist">
              <div class="cl-header">
                <span>☑ {cl.name}</span>
                <button class="btn-ghost small" onclick={() => deleteChecklist(cl.id)}>Hapus</button>
              </div>
              <div class="progress-bar">
                <div class="progress-fill" style="width:{prog.pct}%"></div>
              </div>
              <span class="prog-label">{prog.pct}% ({prog.done}/{prog.total})</span>
              {#each cl.items as item (item.id)}
                <label class="cl-item">
                  <input
                    type="checkbox"
                    checked={item.is_completed}
                    onchange={() => toggleItem(cl.id, item)}
                  />
                  <span class:done={item.is_completed}>{item.content}</span>
                </label>
              {/each}
              <div class="add-item-row">
                <input
                  type="text"
                  placeholder="Tambah item..."
                  bind:value={newItemContent[cl.id]}
                  onkeydown={(e) => e.key === 'Enter' && addItem(cl.id)}
                />
                <button onclick={() => addItem(cl.id)}>+</button>
              </div>
            </div>
          {/each}

          {#if addingChecklist}
            <div class="add-cl-form">
              <input placeholder="Nama checklist" bind:value={newChecklistName} onkeydown={(e) => e.key === 'Enter' && addChecklist()} autofocus />
              <button class="btn-primary" onclick={addChecklist}>Tambah</button>
              <button class="btn-ghost" onclick={() => addingChecklist = false}>Batal</button>
            </div>
          {:else}
            <button class="sidebar-action" onclick={() => addingChecklist = true}>+ Checklist</button>
          {/if}

          <!-- Attachments -->
          {#if card.attachments.length > 0}
            <div class="section-title">Lampiran</div>
            {#each card.attachments as att (att.id)}
              <div class="attachment">
                <a href={api.downloadAttachmentUrl(att.id)} target="_blank" rel="noopener">
                  📎 {att.filename}
                </a>
                <span class="att-size">{formatBytes(att.file_size)}</span>
                <button onclick={() => deleteAttachment(att.id)}>✕</button>
              </div>
            {/each}
          {/if}
          <label class="upload-btn">
            📎 Upload File
            <input type="file" hidden onchange={uploadFile} />
          </label>

          <!-- Comments -->
          <div class="section-title">Komentar</div>
          {#each card.comments as comment (comment.id)}
            <div class="comment">
              <div class="comment-meta">
                <strong>{comment.user_name}</strong>
                <span>{formatDate(comment.created_at)}</span>
              </div>
              <p>{comment.content}</p>
              <button class="del-comment" onclick={() => deleteComment(comment.id)}>Hapus</button>
            </div>
          {/each}
          <div class="comment-form">
            <textarea
              placeholder="Tulis komentar..."
              bind:value={newComment}
              rows="2"
            ></textarea>
            <button class="btn-primary" onclick={addComment}>Kirim</button>
          </div>
        </div>

        <!-- Sidebar: Members -->
        <div class="sidebar">
          <div class="section-title">Anggota</div>
          {#each card.members as m}
            <div class="member">
              <div class="avatar">{m.name[0]}</div>
              <span>{m.name}</span>
            </div>
          {/each}
        </div>
      </div>
    {/if}
  </div>
</div>

<style>
  .overlay {
    position: fixed; inset: 0;
    background: rgba(0,0,0,0.5);
    display: flex; align-items: flex-start; justify-content: center;
    padding: 2rem 1rem;
    z-index: 1000;
    overflow-y: auto;
  }
  .modal {
    background: white;
    border-radius: 8px;
    width: 100%;
    max-width: 720px;
    padding: 1.5rem;
    position: relative;
    min-height: 200px;
  }
  .close-btn {
    position: absolute; top: 1rem; right: 1rem;
    background: none; border: none; font-size: 1.2rem; cursor: pointer; color: #666;
  }
  .loading { padding: 2rem; text-align: center; color: #666; }
  .title {
    font-size: 1.25rem; margin: 0 2rem 0.5rem 0;
    cursor: pointer; padding: 4px;
  }
  .title:hover { background: #f0f0f0; border-radius: 4px; }
  .title-input {
    font-size: 1.25rem; width: 100%;
    border: 2px solid #0079BF; border-radius: 4px; padding: 4px 8px;
    margin-bottom: 0.5rem;
  }
  .labels { display: flex; gap: 4px; flex-wrap: wrap; margin-bottom: 0.75rem; }
  .label {
    padding: 2px 8px; border-radius: 3px; color: white; font-size: 0.75rem; font-weight: 600;
  }
  .body { display: grid; grid-template-columns: 1fr 200px; gap: 1.5rem; }
  .meta-row { display: flex; gap: 1rem; align-items: center; margin-bottom: 1rem; }
  .meta-item { display: flex; flex-direction: column; gap: 2px; font-size: 0.8rem; }
  .meta-item.check { flex-direction: row; align-items: center; gap: 6px; }
  .meta-item input[type="date"] { padding: 4px; border: 1px solid #ddd; border-radius: 4px; }
  .section-title { font-weight: 700; font-size: 0.8rem; text-transform: uppercase; color: #666; margin: 1rem 0 0.5rem; }
  .desc {
    padding: 8px; border-radius: 4px; min-height: 60px;
    cursor: pointer; color: #555; font-size: 0.9rem;
    background: #f8f8f8;
  }
  .desc:hover { background: #f0f0f0; }
  .desc-input { width: 100%; padding: 8px; border: 1px solid #ddd; border-radius: 4px; font-size: 0.9rem; resize: vertical; box-sizing: border-box; }
  .btn-row { display: flex; gap: 8px; margin-top: 6px; }
  .btn-primary { background: #0079BF; color: white; border: none; padding: 6px 14px; border-radius: 4px; cursor: pointer; font-size: 0.875rem; }
  .btn-ghost { background: none; border: none; padding: 6px 10px; cursor: pointer; color: #555; font-size: 0.875rem; }
  .btn-ghost:hover { background: #f0f0f0; border-radius: 4px; }
  .checklist { margin-top: 1rem; }
  .cl-header { display: flex; align-items: center; justify-content: space-between; font-weight: 600; margin-bottom: 6px; }
  .progress-bar { height: 6px; background: #e0e0e0; border-radius: 3px; overflow: hidden; }
  .progress-fill { height: 100%; background: #0079BF; border-radius: 3px; transition: width 0.2s; }
  .prog-label { font-size: 0.75rem; color: #888; }
  .cl-item { display: flex; align-items: center; gap: 8px; padding: 4px 0; font-size: 0.9rem; }
  .cl-item span.done { text-decoration: line-through; color: #aaa; }
  .add-item-row { display: flex; gap: 6px; margin-top: 6px; }
  .add-item-row input { flex: 1; padding: 4px 8px; border: 1px solid #ddd; border-radius: 4px; font-size: 0.85rem; }
  .add-item-row button { padding: 4px 10px; background: #eee; border: none; border-radius: 4px; cursor: pointer; }
  .add-cl-form { display: flex; gap: 6px; margin-top: 0.75rem; }
  .add-cl-form input { flex: 1; padding: 6px 8px; border: 1px solid #ddd; border-radius: 4px; }
  .sidebar-action {
    margin-top: 0.5rem; display: block;
    background: #f0f0f0; border: none; padding: 6px 12px; border-radius: 4px;
    cursor: pointer; font-size: 0.85rem; color: #333;
  }
  .attachment { display: flex; align-items: center; gap: 8px; padding: 4px 0; font-size: 0.875rem; }
  .attachment a { flex: 1; color: #0079BF; text-decoration: none; }
  .attachment button { background: none; border: none; cursor: pointer; color: #aaa; }
  .att-size { color: #888; font-size: 0.75rem; }
  .upload-btn {
    display: inline-block; margin-top: 8px;
    padding: 6px 12px; background: #f0f0f0; border-radius: 4px;
    cursor: pointer; font-size: 0.85rem;
  }
  .comment { border-left: 3px solid #e0e0e0; padding: 6px 10px; margin-bottom: 8px; }
  .comment-meta { display: flex; gap: 8px; align-items: center; margin-bottom: 4px; }
  .comment-meta strong { font-size: 0.875rem; }
  .comment-meta span { font-size: 0.75rem; color: #888; }
  .comment p { margin: 0; font-size: 0.9rem; }
  .del-comment { background: none; border: none; color: #aaa; cursor: pointer; font-size: 0.75rem; padding: 2px 0; }
  .comment-form { display: flex; flex-direction: column; gap: 6px; margin-top: 8px; }
  .comment-form textarea { border: 1px solid #ddd; border-radius: 4px; padding: 6px 8px; font-size: 0.9rem; resize: none; }
  .small { font-size: 0.75rem; padding: 2px 6px; }
  .sidebar { padding-top: 0.5rem; }
  .member { display: flex; align-items: center; gap: 8px; padding: 4px 0; font-size: 0.875rem; }
  .avatar {
    width: 28px; height: 28px; border-radius: 50%;
    background: #0079BF; color: white;
    display: flex; align-items: center; justify-content: center;
    font-size: 0.75rem; font-weight: 700;
  }
</style>
