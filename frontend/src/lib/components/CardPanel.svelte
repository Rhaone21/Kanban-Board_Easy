<script lang="ts">
  import { api, type CardDetail, type CardItem, type CardLink, type Checklist, type ChecklistItem, type ListWithCards } from '$lib/api';

  let {
    cardId,
    onclose,
    onupdated,
    lists = [],
  }: {
    cardId: string;
    onclose: () => void;
    onupdated?: (card: CardItem) => void;
    lists?: ListWithCards[];
  } = $props();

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
  let addingLink = $state(false);
  let newLinkUrl = $state('');
  let newLinkTitle = $state('');
  let editingLinkId = $state<string | null>(null);
  let editingLinkUrl = $state('');
  let editingLinkTitle = $state('');
  let attachError = $state('');
  
  // Card Assignment
  let showAssignPopup = $state(false);
  let assigning = $state(false);

  // Labels
  let boardLabels = $state<import('$lib/api').Label[]>([]);
  let showLabelPopup = $state(false);

  // @mention state
  let mentionQuery = $state('');
  let mentionAnchor = $state(-1); // position of @ in text
  let boardMembers = $state<import('$lib/api').BoardMember[]>([]);
  let showMention = $state(false);
  let commentRef: HTMLTextAreaElement | undefined = $state();

  async function load() {
    loading = true;
    try {
      card = await api.getCard(cardId);
      // Pre-load board members for @mention
      if (card) {
        try {
          [boardMembers, boardLabels] = await Promise.all([
            api.listMembers(card.board_id),
            api.listLabels(card.board_id),
          ]);
        } catch {}
      }
    } finally {
      loading = false;
    }
  }

  $effect(() => {
    const id = cardId;
    if (id) load();
  });

  function notifyUpdated() {
    if (card && onupdated) onupdated({ ...card } as CardItem);
  }

  async function saveTitle() {
    if (!card || !titleDraft.trim()) return;
    await api.updateCard(card.id, { title: titleDraft });
    card.title = titleDraft;
    editingTitle = false;
    notifyUpdated();
  }

  async function saveDesc() {
    if (!card) return;
    await api.updateCard(card.id, { description: descDraft });
    card.description = descDraft;
    editingDesc = false;
  }

  async function saveDueDate(e: Event) {
    if (!card) return;
    const val = (e.target as HTMLInputElement).value;
    await api.updateCard(card.id, { due_date: val || undefined });
    card.due_date = val || undefined;
    notifyUpdated();
  }

  async function saveStartDate(e: Event) {
    if (!card) return;
    const val = (e.target as HTMLInputElement).value;
    await api.updateCard(card.id, { start_date: val || undefined });
    card.start_date = val || undefined;
  }

  async function savePriority(e: Event) {
    if (!card) return;
    const val = (e.target as HTMLSelectElement).value;
    await api.updateCard(card.id, { priority: val });
    card.priority = val;
    notifyUpdated();
  }

  async function saveProgress(e: Event) {
    if (!card) return;
    const val = (e.target as HTMLSelectElement).value;
    await api.updateCard(card.id, { progress: val });
    card.progress = val;
    card.completed = val === 'completed';
    notifyUpdated();
  }

  // @mention detection
  function onCommentInput(e: Event) {
    const ta = e.target as HTMLTextAreaElement;
    const text = ta.value;
    const pos = ta.selectionStart;

    // Scan backward from cursor for @
    let atIdx = -1;
    for (let i = pos - 1; i >= 0; i--) {
      if (text[i] === '@') { atIdx = i; break; }
      if (text[i] === ' ' || text[i] === '\n') break;
    }

    if (atIdx >= 0) {
      const query = text.slice(atIdx + 1, pos);
      mentionQuery = query;
      mentionAnchor = atIdx;
      showMention = true;
    } else {
      showMention = false;
      mentionAnchor = -1;
    }
    newComment = text;
  }

  function insertMention(name: string) {
    if (!commentRef) return;
    const text = newComment;
    const before = text.slice(0, mentionAnchor);
    const pos = commentRef.selectionStart;
    const after = text.slice(pos);
    const inserted = `@${name} `;
    newComment = before + inserted + after;
    showMention = false;
    mentionAnchor = -1;
    setTimeout(() => {
      commentRef!.focus();
      const newPos = before.length + inserted.length;
      commentRef!.setSelectionRange(newPos, newPos);
    }, 0);
  }

  const filteredMembers = $derived(
    mentionQuery
      ? boardMembers.filter(m => m.name.toLowerCase().includes(mentionQuery.toLowerCase()))
      : boardMembers
  );

  async function addComment() {
    if (!card || !newComment.trim()) return;
    const c = await api.createComment(card.id, newComment);
    card.comments = [...card.comments, c];
    newComment = '';
    showMention = false;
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
    attachError = '';
    try {
      const att = await api.uploadAttachment(card.id, file);
      card.attachments = [...card.attachments, att];
    } catch (err: any) {
      attachError = err.message ?? 'Gagal upload file';
    }
    (e.target as HTMLInputElement).value = '';
  }

  async function deleteAttachment(attId: string) {
    if (!card) return;
    await api.deleteAttachment(attId);
    card.attachments = card.attachments.filter(a => a.id !== attId);
  }

  function normalizeUrl(url: string): string {
    const trimmed = url.trim();
    if (!trimmed) return trimmed;
    if (/^https?:\/\//i.test(trimmed)) return trimmed;
    return 'https://' + trimmed;
  }

  async function addLink() {
    if (!card || !newLinkUrl.trim()) return;
    attachError = '';
    try {
      const link = await api.addLink(card.id, { url: normalizeUrl(newLinkUrl), title: newLinkTitle.trim() || undefined });
      card.links = [...(card.links ?? []), link];
      newLinkUrl = '';
      newLinkTitle = '';
      addingLink = false;
    } catch (err: any) {
      attachError = err.message ?? 'Gagal menambah link';
    }
  }

  async function updateLink(linkId: string) {
    if (!card || !editingLinkUrl.trim()) return;
    try {
      const updated = await api.updateLink(linkId, {
        url: normalizeUrl(editingLinkUrl),
        title: editingLinkTitle.trim() || undefined,
      });
      card.links = card.links.map(l => l.id === linkId ? { ...l, url: updated.url, title: updated.title } : l);
      editingLinkId = null;
    } catch (err: any) {
      attachError = err.message ?? 'Gagal update link';
    }
  }

  async function deleteLink(linkId: string) {
    if (!card) return;
    await api.deleteLink(linkId);
    card.links = card.links.filter(l => l.id !== linkId);
  }

  function checklistProgress(cl: Checklist) {
    const total = cl.items.length;
    const done = cl.items.filter(i => i.is_completed).length;
    return { done, total, pct: total ? Math.round((done / total) * 100) : 0 };
  }

  function formatDate(d: string) {
    return new Date(d).toLocaleDateString('id-ID', { day: 'numeric', month: 'short', year: 'numeric' });
  }

  async function toggleAssign(userId: string) {
    if (!card) return;
    assigning = true;
    try {
      const isAssigned = card.members?.some(m => m.user_id === userId);
      if (isAssigned) {
        await api.removeCardMember(card.id, userId);
        card.members = card.members?.filter(m => m.user_id !== userId) || [];
      } else {
        await api.addCardMember(card.id, userId);
        const member = boardMembers.find(m => m.user_id === userId);
        if (member) card.members = [...(card.members || []), { user_id: member.user_id, name: member.name, avatar_url: member.avatar_url || '' }];
      }
      if (onupdated) onupdated(card as any);
    } catch (err: any) {
      alert(err.message || 'Gagal mengubah penugasan');
    } finally {
      assigning = false;
    }
  }

  async function toggleLabel(labelId: string) {
    if (!card) return;
    const has = card.labels.some(l => l.id === labelId);
    try {
      if (has) {
        await api.removeCardLabel(card.id, labelId);
        card.labels = card.labels.filter(l => l.id !== labelId);
      } else {
        await api.addCardLabel(card.id, labelId);
        const lbl = boardLabels.find(l => l.id === labelId);
        if (lbl) card.labels = [...card.labels, lbl];
      }
    } catch {}
  }

  function formatBytes(b?: number) {
    if (!b) return '';
    if (b < 1024) return `${b} B`;
    if (b < 1024 * 1024) return `${(b / 1024).toFixed(1)} KB`;
    return `${(b / (1024 * 1024)).toFixed(1)} MB`;
  }

  function priorityColor(p: string) {
    return { urgent: 'var(--priority-urgent)', high: 'var(--priority-high)', medium: 'var(--priority-medium)', low: 'var(--priority-low)' }[p] ?? 'var(--priority-medium)';
  }

  function renderComment(content: string) {
    return content.replace(/@(\w[\w\s]*?)(?=\s|$|@)/g, '<strong class="mention">@$1</strong>');
  }

  const listName = $derived(
    lists.find(l => l.id === card?.list_id)?.name ?? ''
  );
</script>

<!-- svelte-ignore a11y_click_events_have_key_events a11y_no_static_element_interactions -->
<div class="modal" onclick={(e) => e.stopPropagation()}>
  {#if loading || !card}
    <div class="modal-loading">Memuat...</div>
  {:else}
    <!-- Header -->
    <div class="modal-header">
      <div class="modal-breadcrumb">
        <span class="breadcrumb-list">{listName}</span>
      </div>
      <button class="close-btn" onclick={onclose}>✕</button>
    </div>

    <div class="modal-scroll">
      <!-- Title -->
      <div class="title-row">
        <div class="title-circle" class:done={card.completed}>{card.completed ? '✓' : ''}</div>
        {#if editingTitle}
          <!-- svelte-ignore a11y_autofocus -->
          <input
            class="title-input"
            bind:value={titleDraft}
            onblur={saveTitle}
            onkeydown={(e) => { if (e.key === 'Enter') saveTitle(); if (e.key === 'Escape') editingTitle = false; }}
            autofocus
          />
        {:else}
          <div
            class="title-text"
            onclick={() => { editingTitle = true; titleDraft = card!.title; }}
            role="button"
            tabindex="0"
            onkeydown={(e) => e.key === 'Enter' && (editingTitle = true, titleDraft = card!.title)}
          >{card.title}</div>
        {/if}
      </div>

      <!-- Members + Labels -->
      <div class="meta-top">
        {#each card.members as m}
          <div class="avatar" title={m.name}>{m.name[0].toUpperCase()}</div>
        {/each}
        {#each card.labels as label}
          <span class="label" style="background:{label.color}">{label.name ?? ''}</span>
        {/each}

        <!-- Assign popup -->
        <div class="popup-wrap">
          <button class="avatar avatar-add" title="Assign anggota" onclick={() => { showAssignPopup = !showAssignPopup; showLabelPopup = false; }}>＋</button>
          {#if showAssignPopup}
            <div class="popup">
              <div class="popup-title">Tugaskan Anggota</div>
              {#each boardMembers as m}
                {@const assigned = card.members.some(cm => cm.user_id === m.user_id)}
                <button class="popup-item" class:active={assigned} onclick={() => toggleAssign(m.user_id)} disabled={assigning}>
                  <span class="popup-avatar">{m.name[0].toUpperCase()}</span>
                  {m.name}
                  {#if assigned}<span class="popup-check">✓</span>{/if}
                </button>
              {/each}
            </div>
          {/if}
        </div>

        <!-- Label popup -->
        {#if boardLabels.length > 0}
          <div class="popup-wrap">
            <button class="label label-add" onclick={() => { showLabelPopup = !showLabelPopup; showAssignPopup = false; }}>🏷 Label</button>
            {#if showLabelPopup}
              <div class="popup">
                <div class="popup-title">Label</div>
                {#each boardLabels as lbl}
                  {@const active = card.labels.some(l => l.id === lbl.id)}
                  <button class="popup-item" class:active onclick={() => toggleLabel(lbl.id)}>
                    <span class="lbl-dot" style="background:{lbl.color}"></span>
                    {lbl.name ?? lbl.color}
                    {#if active}<span class="popup-check">✓</span>{/if}
                  </button>
                {/each}
              </div>
            {/if}
          </div>
        {/if}
      </div>

      <!-- Fields row -->
      <div class="fields-row">
        <div class="field">
          <label class="field-label" for="f-priority">Prioritas</label>
          <select id="f-priority" class="field-select" value={card.priority} onchange={savePriority}>
            <option value="urgent">🔴 Urgent</option>
            <option value="high">🟠 High</option>
            <option value="medium">🔵 Medium</option>
            <option value="low">⚫ Low</option>
          </select>
        </div>
        <div class="field">
          <label class="field-label" for="f-progress">Status</label>
          <select id="f-progress" class="field-select" value={card.progress} onchange={saveProgress}>
            <option value="not_started">Belum Dimulai</option>
            <option value="in_progress">In Progress</option>
            <option value="completed">Selesai</option>
          </select>
        </div>
        <div class="field">
          <label class="field-label" for="f-start">Mulai</label>
          <input id="f-start" class="field-input" type="date" value={card.start_date?.slice(0,10) ?? ''} onchange={saveStartDate} />
        </div>
        <div class="field">
          <label class="field-label" for="f-due">Tenggat</label>
          <input id="f-due" class="field-input" type="date" value={card.due_date?.slice(0,10) ?? ''} onchange={saveDueDate} />
        </div>
      </div>

      <!-- Description / Notes -->
      <div class="section">
        <div class="section-title">Notes</div>
        {#if editingDesc}
          <textarea
            class="desc-input"
            bind:value={descDraft}
            rows="5"
            placeholder="Tambah catatan..."
          ></textarea>
          <div class="btn-row">
            <button class="btn btn-primary" onclick={saveDesc}>Simpan</button>
            <button class="btn btn-ghost" onclick={() => editingDesc = false}>Batal</button>
          </div>
        {:else}
          <div
            class="desc"
            onclick={() => { editingDesc = true; descDraft = card!.description ?? ''; }}
            role="button"
            tabindex="0"
            onkeydown={(e) => e.key === 'Enter' && (editingDesc = true, descDraft = card!.description ?? '')}
          >
            {card.description || 'Klik untuk tambah catatan...'}
          </div>
        {/if}
      </div>

      <!-- Checklists -->
      {#each card.checklists as cl (cl.id)}
        {@const prog = checklistProgress(cl)}
        <div class="section">
          <div class="section-header">
            <div class="section-title" style="margin:0">☑ {cl.name}</div>
            <div class="prog-info">{prog.pct}% ({prog.done}/{prog.total})</div>
            <button class="btn btn-ghost small" onclick={() => deleteChecklist(cl.id)}>Hapus</button>
          </div>
          <div class="progress-bar"><div class="progress-fill" style="width:{prog.pct}%"></div></div>
          {#each cl.items as item (item.id)}
            <label class="cl-item">
              <input type="checkbox" checked={item.is_completed} onchange={() => toggleItem(cl.id, item)} />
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
          <!-- svelte-ignore a11y_autofocus -->
          <input placeholder="Nama checklist" bind:value={newChecklistName}
            onkeydown={(e) => { if (e.key === 'Enter') addChecklist(); if (e.key === 'Escape') addingChecklist = false; }}
            autofocus />
          <button class="btn btn-primary" onclick={addChecklist}>Tambah</button>
          <button class="btn btn-ghost" onclick={() => addingChecklist = false}>Batal</button>
        </div>
      {:else}
        <button class="action-link" onclick={() => addingChecklist = true}>+ Tambah Checklist</button>
      {/if}

      <!-- Attachments + Links -->
      <div class="section">
        <div class="section-title">Lampiran</div>

        <!-- Files -->
        {#each card.attachments as att (att.id)}
          <div class="attachment-row">
            <span class="att-icon">📎</span>
            <a href={api.downloadAttachmentUrl(att.id)} target="_blank" rel="noopener" class="att-name">{att.filename}</a>
            <span class="att-meta">{formatBytes(att.file_size)}</span>
            <button class="btn btn-ghost small" onclick={() => deleteAttachment(att.id)}>✕</button>
          </div>
        {/each}

        <!-- Links -->
        {#each card.links ?? [] as link (link.id)}
          <div class="attachment-row">
            {#if editingLinkId === link.id}
              <div class="link-edit-inline">
                <input type="url" placeholder="URL..." bind:value={editingLinkUrl} class="link-input" />
                <input type="text" placeholder="Judul (opsional)" bind:value={editingLinkTitle} class="link-input" />
                <div class="btn-row">
                  <button class="btn btn-primary small" onclick={() => updateLink(link.id)}>Simpan</button>
                  <button class="btn btn-ghost small" onclick={() => editingLinkId = null}>Batal</button>
                </div>
              </div>
            {:else}
              <span class="att-icon">🔗</span>
              <a href={link.url} target="_blank" rel="noopener" class="att-name">{link.title || link.url}</a>
              <button class="btn btn-ghost small" title="Edit" onclick={() => { editingLinkId = link.id; editingLinkUrl = link.url; editingLinkTitle = link.title ?? ''; }}>✏</button>
              <button class="btn btn-ghost small" onclick={() => deleteLink(link.id)}>✕</button>
            {/if}
          </div>
        {/each}

        <!-- Add link form -->
        {#if addingLink}
          <div class="add-link-form">
            <input type="url" placeholder="https://..." bind:value={newLinkUrl} class="link-input" />
            <input type="text" placeholder="Judul (opsional)" bind:value={newLinkTitle} class="link-input" />
            <div class="btn-row">
              <button class="btn btn-primary" onclick={addLink}>Tambah</button>
              <button class="btn btn-ghost" onclick={() => addingLink = false}>Batal</button>
            </div>
          </div>
        {/if}

        <div class="att-actions">
          <label class="action-link">
            📎 Upload File
            <input type="file" hidden onchange={uploadFile} />
          </label>
          <button class="action-link" onclick={() => { addingLink = !addingLink; attachError = ''; }}>🔗 Tambah Link</button>
        </div>
        {#if attachError}
          <p class="attach-error">{attachError}</p>
        {/if}
      </div>

      <!-- Comments -->
      <div class="section">
        <div class="section-title">Komentar</div>
        {#each card.comments as comment (comment.id)}
          <div class="comment">
            <div class="comment-meta">
              <span class="comment-author">{comment.user_name}</span>
              <span class="comment-date">{formatDate(comment.created_at)}</span>
            </div>
            <!-- eslint-disable-next-line svelte/no-at-html-tags -->
            <p class="comment-body">{@html renderComment(comment.content)}</p>
            <button class="btn btn-ghost small" onclick={() => deleteComment(comment.id)}>Hapus</button>
          </div>
        {/each}

        <!-- Comment input with @mention -->
        <div class="comment-form" style="position:relative">
          <textarea
            class="comment-input"
            placeholder="Tulis komentar... (ketik @ untuk mention)"
            bind:value={newComment}
            bind:this={commentRef}
            oninput={onCommentInput}
            rows="3"
            onkeydown={(e) => {
              if (e.key === 'Enter' && !e.shiftKey && !showMention) { e.preventDefault(); addComment(); }
              if (e.key === 'Escape') showMention = false;
            }}
          ></textarea>

          {#if showMention && filteredMembers.length > 0}
            <div class="mention-dropdown">
              {#each filteredMembers.slice(0, 6) as m}
                <button class="mention-item" onclick={() => insertMention(m.name)}>
                  <span class="mention-avatar">{m.name[0]}</span>
                  {m.name}
                </button>
              {/each}
            </div>
          {/if}

          <button class="btn btn-primary" onclick={addComment}>Kirim</button>
        </div>
      </div>
    </div>
  {/if}
</div>

<style>
  .modal {
    background: var(--bg-secondary);
    border-radius: 8px;
    width: 100%;
    max-width: 720px;
    max-height: 88vh;
    display: flex;
    flex-direction: column;
    overflow: hidden;
    box-shadow: 0 20px 60px rgba(0,0,0,0.6);
  }

  .modal-loading {
    padding: 2rem;
    color: var(--text-muted);
    text-align: center;
  }

  .modal-header {
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 12px 20px;
    border-bottom: 1px solid var(--border);
    flex-shrink: 0;
  }

  .modal-breadcrumb { font-size: 0.75rem; color: var(--accent); font-weight: 600; text-transform: uppercase; letter-spacing: 0.05em; }
  .breadcrumb-list { color: var(--accent); }

  .close-btn {
    background: none; border: none; color: var(--text-muted);
    font-size: 1rem; cursor: pointer; padding: 4px 8px; border-radius: 4px;
  }
  .close-btn:hover { background: var(--bg-tertiary); color: var(--text-primary); }

  .modal-scroll {
    overflow-y: auto;
    padding: 20px 24px;
    display: flex;
    flex-direction: column;
    gap: 4px;
  }

  /* Title */
  .title-row {
    display: flex;
    align-items: flex-start;
    gap: 14px;
    margin-bottom: 12px;
  }
  .title-circle {
    width: 22px; height: 22px; min-width: 22px;
    border-radius: 50%; border: 2px solid var(--text-muted);
    display: flex; align-items: center; justify-content: center;
    font-size: 0.7rem; color: var(--success); margin-top: 3px;
  }
  .title-circle.done { background: var(--success); border-color: var(--success); color: white; }
  .title-text {
    font-size: 1.25rem; font-weight: 600; color: var(--text-primary);
    line-height: 1.4; cursor: pointer; padding: 2px 6px;
    border-radius: 4px; flex: 1;
  }
  .title-text:hover { background: var(--bg-tertiary); }
  .title-input {
    font-size: 1.25rem; font-weight: 600; flex: 1;
    background: var(--bg-tertiary); border: 1px solid var(--accent);
    border-radius: 4px; color: var(--text-primary); padding: 4px 8px;
  }

  .meta-top {
    display: flex; align-items: center; gap: 6px;
    flex-wrap: wrap; margin-bottom: 16px; margin-left: 36px;
  }
  .avatar {
    width: 28px; height: 28px; border-radius: 50%;
    background: var(--accent); color: white;
    display: flex; align-items: center; justify-content: center;
    font-size: 0.72rem; font-weight: 700; cursor: default;
  }
  .avatar-add { cursor: pointer; background: var(--bg-tertiary); color: var(--text-secondary); border: 1px dashed var(--border); font-size: 1rem; }
  .avatar-add:hover { background: var(--accent); color: white; }
  .label { padding: 2px 8px; border-radius: 3px; color: white; font-size: 0.72rem; font-weight: 600; cursor: default; }
  .label-add { background: var(--bg-tertiary); color: var(--text-secondary); border: 1px dashed var(--border); cursor: pointer; }
  .label-add:hover { background: var(--accent); color: white; }
  .popup-wrap { position: relative; }
  .popup {
    position: absolute; top: 110%; left: 0; z-index: 100;
    background: var(--bg-secondary); border: 1px solid var(--border);
    border-radius: 8px; padding: 6px; min-width: 180px;
    box-shadow: 0 4px 16px rgba(0,0,0,0.4);
  }
  .popup-title { font-size: 0.7rem; font-weight: 700; color: var(--text-muted); text-transform: uppercase; padding: 4px 8px 6px; }
  .popup-item {
    display: flex; align-items: center; gap: 8px; width: 100%;
    padding: 6px 8px; border-radius: 5px; border: none;
    background: none; color: var(--text-primary); cursor: pointer; font-size: 0.85rem;
  }
  .popup-item:hover { background: var(--bg-tertiary); }
  .popup-item.active { background: rgba(98,100,167,0.15); }
  .popup-avatar { width: 22px; height: 22px; border-radius: 50%; background: var(--accent); color: white; display: flex; align-items: center; justify-content: center; font-size: 0.65rem; font-weight: 700; flex-shrink: 0; }
  .popup-check { margin-left: auto; color: var(--accent); font-weight: 700; }
  .lbl-dot { width: 12px; height: 12px; border-radius: 3px; flex-shrink: 0; }

  /* Fields row */
  .fields-row {
    display: flex; gap: 16px; flex-wrap: wrap;
    margin-bottom: 16px; margin-left: 36px;
    padding-bottom: 16px; border-bottom: 1px solid var(--border);
  }
  .field { display: flex; flex-direction: column; gap: 4px; min-width: 140px; }
  .field-label { font-size: 0.68rem; font-weight: 700; text-transform: uppercase; letter-spacing: 0.05em; color: var(--text-muted); }
  .field-select, .field-input {
    background: var(--bg-tertiary); border: 1px solid var(--border);
    border-radius: 4px; color: var(--text-primary);
    padding: 5px 8px; font-size: 0.825rem;
  }
  .field-select:focus, .field-input:focus { outline: none; border-color: var(--accent); }

  /* Sections */
  .section { margin-top: 16px; }
  .section-title {
    font-size: 0.7rem; font-weight: 700; text-transform: uppercase;
    letter-spacing: 0.05em; color: var(--text-muted); margin-bottom: 8px;
  }
  .section-header { display: flex; align-items: center; gap: 8px; margin-bottom: 6px; }
  .prog-info { font-size: 0.72rem; color: var(--text-muted); flex: 1; }

  .desc {
    background: var(--bg-tertiary); border-radius: 4px; padding: 10px 12px;
    min-height: 50px; cursor: pointer; color: var(--text-secondary);
    font-size: 0.875rem; line-height: 1.6; border: 1px solid transparent;
    white-space: pre-wrap;
  }
  .desc:hover { border-color: var(--border); }
  .desc-input {
    width: 100%; background: var(--bg-tertiary); border: 1px solid var(--accent);
    border-radius: 4px; color: var(--text-primary); padding: 10px 12px;
    font-size: 0.875rem; resize: vertical; box-sizing: border-box; line-height: 1.6;
  }

  .btn-row { display: flex; gap: 6px; margin-top: 6px; }
  .btn {
    padding: 5px 12px; border-radius: 4px; border: none;
    cursor: pointer; font-size: 0.825rem; font-weight: 500;
  }
  .btn-primary { background: var(--accent); color: white; }
  .btn-primary:hover { filter: brightness(1.1); }
  .btn-ghost { background: none; color: var(--text-secondary); }
  .btn-ghost:hover { background: var(--bg-tertiary); color: var(--text-primary); }
  .btn.small { padding: 2px 7px; font-size: 0.75rem; }

  /* Checklist */
  .progress-bar { height: 4px; background: var(--bg-tertiary); border-radius: 2px; overflow: hidden; margin-bottom: 8px; }
  .progress-fill { height: 100%; background: var(--accent); border-radius: 2px; transition: width 0.3s; }
  .cl-item { display: flex; align-items: center; gap: 8px; padding: 4px 0; font-size: 0.875rem; color: var(--text-primary); cursor: pointer; }
  .cl-item span.done { text-decoration: line-through; color: var(--text-muted); }
  .add-item-row { display: flex; gap: 6px; margin-top: 6px; }
  .add-item-row input {
    flex: 1; padding: 5px 8px; background: var(--bg-tertiary);
    border: 1px solid var(--border); border-radius: 4px; color: var(--text-primary); font-size: 0.825rem;
  }
  .add-item-row button {
    padding: 5px 10px; background: var(--bg-tertiary); border: 1px solid var(--border);
    border-radius: 4px; cursor: pointer; color: var(--text-secondary);
  }
  .add-item-row button:hover { background: var(--bg-hover); color: var(--text-primary); }

  .add-cl-form { display: flex; gap: 6px; align-items: center; margin-top: 8px; }
  .add-cl-form input {
    flex: 1; padding: 6px 8px; background: var(--bg-tertiary);
    border: 1px solid var(--accent); border-radius: 4px; color: var(--text-primary); font-size: 0.875rem;
  }

  .action-link {
    background: none; border: none; cursor: pointer;
    color: var(--accent); font-size: 0.825rem; padding: 4px 0;
    display: inline-block; margin-top: 8px;
  }
  .action-link:hover { text-decoration: underline; }

  /* Attachments */
  .attachment-row {
    display: flex; align-items: center; gap: 8px;
    padding: 5px 8px; border-radius: 4px; background: var(--bg-tertiary);
    margin-bottom: 4px; font-size: 0.825rem;
  }
  .att-icon { font-size: 0.9rem; }
  .att-name { flex: 1; color: var(--accent); text-decoration: none; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .att-name:hover { text-decoration: underline; }
  .att-meta { font-size: 0.72rem; color: var(--text-muted); white-space: nowrap; }

  .add-link-form { margin-top: 8px; display: flex; flex-direction: column; gap: 6px; }
  .link-edit-inline { display: flex; flex-direction: column; gap: 4px; flex: 1; padding: 4px 0; }
  .link-input {
    padding: 6px 8px; background: var(--bg-tertiary); border: 1px solid var(--border);
    border-radius: 4px; color: var(--text-primary); font-size: 0.875rem; width: 100%; box-sizing: border-box;
  }
  .link-input:focus { outline: none; border-color: var(--accent); }

  .att-actions { display: flex; gap: 16px; margin-top: 6px; }
  .attach-error { color: var(--priority-urgent, #c4314b); font-size: 0.8rem; margin: 4px 0 0; }

  /* Comments */
  .comment {
    padding: 10px 12px; background: var(--bg-tertiary); border-radius: 6px; margin-bottom: 8px;
  }
  .comment-meta { display: flex; align-items: center; gap: 8px; margin-bottom: 4px; }
  .comment-author { font-size: 0.825rem; font-weight: 600; color: var(--text-primary); }
  .comment-date { font-size: 0.72rem; color: var(--text-muted); }
  .comment-body { margin: 0 0 4px; font-size: 0.875rem; color: var(--text-secondary); line-height: 1.5; white-space: pre-wrap; }
  :global(.mention) { color: var(--accent); font-weight: 600; }

  .comment-form { display: flex; flex-direction: column; gap: 8px; margin-top: 8px; }
  .comment-input {
    width: 100%; background: var(--bg-tertiary); border: 1px solid var(--border);
    border-radius: 4px; color: var(--text-primary); padding: 8px 10px;
    font-size: 0.875rem; resize: none; line-height: 1.5; box-sizing: border-box;
  }
  .comment-input:focus { outline: none; border-color: var(--accent); }

  /* @mention dropdown */
  .mention-dropdown {
    position: absolute; bottom: 100%; left: 0; right: 0;
    background: var(--bg-secondary); border: 1px solid var(--border);
    border-radius: 6px; box-shadow: 0 4px 16px rgba(0,0,0,0.4);
    z-index: 100; overflow: hidden; margin-bottom: 4px;
  }
  .mention-item {
    display: flex; align-items: center; gap: 8px;
    width: 100%; text-align: left; padding: 8px 12px;
    background: none; border: none; color: var(--text-primary);
    font-size: 0.825rem; cursor: pointer;
  }
  .mention-item:hover { background: var(--bg-tertiary); }
  .mention-avatar {
    width: 22px; height: 22px; border-radius: 50%;
    background: var(--accent); color: white;
    display: flex; align-items: center; justify-content: center;
    font-size: 0.65rem; font-weight: 700; flex-shrink: 0;
  }
</style>
