import { Channel, invoke } from '@tauri-apps/api/core';
import { open, save } from '@tauri-apps/plugin-dialog';
import type {
  BatchExportResult,
  ConversationFindResult,
  ConversationMeta,
  ExportOptions,
  ExportProgress,
  GlobalSearchHit,
  ImportProgress,
  ImportSummary,
  MappedTurnVm,
  ProjectSummary,
  SidebarSnapshot,
  SortOrder,
  UiMode,
} from './types';

export function isTauriRuntime(): boolean {
  return typeof window !== 'undefined' && '__TAURI_INTERNALS__' in window;
}

export function isMobilePlatform(): boolean {
  if (typeof navigator === 'undefined') return false;
  return /Android|iPhone|iPad|iPod/i.test(navigator.userAgent);
}

/* ==========================================================================
   Browser Preview / E2E Test Harness (Strictly Neutral Synthetic Data)
   Used ONLY when running `vite` / Playwright outside the Tauri native runtime.
   Contains zero private data from reference screenshots.
   ========================================================================== */

interface PreviewConversation {
  meta: ConversationMeta;
  turns: MappedTurnVm[];
  rawMarkdown: string[];
}

class BrowserPreviewStore {
  settings: Record<string, string> = {};
  projects: ProjectSummary[] = [];
  conversations = new Map<string, PreviewConversation>();

  constructor() {
    this.seedNeutralFixtures();
  }

  private seedNeutralFixtures() {
    const now = new Date().toISOString();
    const projId = 'proj-neutral-1';
    this.projects = [
      {
        id: projId,
        name: 'Systems Notes',
        created_at: now,
        conversations: [],
      },
    ];

    const c1Id = 'conv-neutral-1';
    const c1Meta: ConversationMeta = {
      id: c1Id,
      project_id: projId,
      title: 'Memory Layout & Pagination Benchmark',
      model_id: 'sample-flash-preview',
      model_display_name: 'Sample Flash Preview',
      total_tokens: 18420,
      turn_count: 4,
      created_at: '2026-11-12T10:15:00Z',
      updated_at: '2026-11-12T10:18:00Z',
      system_instruction:
        'Provide concise engineering explanations with reproducible code snippets and clear trade-offs.',
      run_settings: {
        model: 'sample-flash-preview',
        model_display_name: 'Sample Flash Preview',
        temperature: 1.0,
        top_p: 0.95,
        top_k: 40,
        max_output_tokens: 8192,
        thinking_level: 'Medium',
        thinking_budget: null,
        response_mime_type: null,
        media_resolution: 'Default',
        tools: [
          { key: 'structured_outputs', label: 'Structured outputs', enabled: false },
          { key: 'code_execution', label: 'Code execution', enabled: true },
          { key: 'function_calling', label: 'Function calling', enabled: false },
          { key: 'web_search', label: 'Grounding with Web Search', enabled: true },
          { key: 'url_context', label: 'URL context', enabled: false },
        ],
        safety_settings: [{ category: 'Hate speech', threshold: 'None' }],
      },
      rail_ticks: [
        { turn_index: 0, role: 'user', estimated_height: 64 },
        { turn_index: 1, role: 'model', estimated_height: 220 },
        { turn_index: 2, role: 'user', estimated_height: 64 },
        { turn_index: 3, role: 'model', estimated_height: 240 },
      ],
    };

    const c1Turns: MappedTurnVm[] = [
      {
        turn_index: 0,
        role: 'user',
        mode: 'ai_studio',
        thought: null,
        blocks: [
          {
            kind: 'markdown_html',
            html: '<p>How should we paginate a 500-turn conversation between Rust and a WebView without frame drops?</p>',
            plain_text: 'How should we paginate a 500-turn conversation between Rust and a WebView without frame drops?',
          },
        ],
        timestamp: '2026-11-12T10:15:00Z',
        token_count: 28,
        estimated_height: 64,
      },
      {
        turn_index: 1,
        role: 'model',
        mode: 'ai_studio',
        thought: {
          label: 'Thoughts',
          collapsed_by_default: true,
          html: '<p>Break the solution into SQLite indexed range queries, Rust-side markdown compilation, and a height-cached virtual scroller.</p>',
          plain_text: 'Break the solution into SQLite indexed range queries, Rust-side markdown compilation, and a height-cached virtual scroller.',
        },
        blocks: [
          {
            kind: 'markdown_html',
            html: '<p>Store each turn under a composite primary key <code>(conversation_id, turn_index)</code> in <strong>SQLite WAL mode</strong>. Send only lightweight rail metadata on open, then stream windows of 25 turns on demand.</p><div class="exp-code-block" data-code-index="0"><div class="exp-code-header"><span class="exp-code-lang">rust</span><button type="button" class="exp-code-copy" data-action="copy-code">Copy</button></div><pre class="exp-code-pre"><code class="exp-code-body"><span class="tok-keyword">pub fn</span> <span class="tok-entity">window</span>(start: u32, limit: u32) -&gt; (u32, u32) {\n    (start, start.saturating_add(limit.clamp(1, 100)))\n}</code></pre></div>',
            plain_text: 'Store each turn under a composite primary key (conversation_id, turn_index) in SQLite WAL mode. Send only lightweight rail metadata on open, then stream windows of 25 turns on demand.',
          },
        ],
        timestamp: '2026-11-12T10:16:12Z',
        token_count: 145,
        estimated_height: 220,
      },
      {
        turn_index: 2,
        role: 'user',
        mode: 'ai_studio',
        thought: null,
        blocks: [
          {
            kind: 'markdown_html',
            html: '<p>What happens when a user searches for a phrase that lives in an off-screen turn?</p>',
            plain_text: 'What happens when a user searches for a phrase that lives in an off-screen turn?',
          },
        ],
        timestamp: '2026-11-12T10:17:01Z',
        token_count: 21,
        estimated_height: 64,
      },
      {
        turn_index: 3,
        role: 'model',
        mode: 'ai_studio',
        thought: null,
        blocks: [
          {
            kind: 'markdown_html',
            html: '<p>Run the find query directly inside <strong>Rust</strong> over all turns in SQLite. Return the ordered list of matching turn indices so pressing <strong>Enter</strong> jumps the virtual scroller straight to that turn and highlights the phrase.</p>',
            plain_text: 'Run the find query directly inside Rust over all turns in SQLite. Return the ordered list of matching turn indices so pressing Enter jumps the virtual scroller straight to that turn and highlights the phrase.',
          },
          {
            kind: 'grounding_sources',
            queries: ['sqlite fts5 unicode61'],
            sources: [{ title: 'SQLite FTS5 Documentation', uri: 'https://www.sqlite.org/fts5.html', reference_number: 1 }],
          },
        ],
        timestamp: '2026-11-12T10:18:00Z',
        token_count: 96,
        estimated_height: 240,
      },
    ];

    this.conversations.set(c1Id, {
      meta: c1Meta,
      turns: c1Turns,
      rawMarkdown: c1Turns.map((t) =>
        t.blocks
          .map((b) => (b.kind === 'markdown_html' ? b.plain_text : ''))
          .join('\n\n'),
      ),
    });

    // Minimal conversation with NO optional fields (no timestamps, no token count, no run settings, no model)
    const c2Id = 'conv-neutral-minimal';
    const c2Meta: ConversationMeta = {
      id: c2Id,
      project_id: null,
      title: 'Minimal Backup Without Optional Metadata',
      model_id: null,
      model_display_name: null,
      total_tokens: null,
      turn_count: 2,
      created_at: null,
      updated_at: null,
      system_instruction: null,
      run_settings: null,
      rail_ticks: [
        { turn_index: 0, role: 'user', estimated_height: 60 },
        { turn_index: 1, role: 'model', estimated_height: 90 },
      ],
    };
    const c2Turns: MappedTurnVm[] = [
      {
        turn_index: 0,
        role: 'user',
        mode: 'ai_studio',
        thought: null,
        blocks: [{ kind: 'markdown_html', html: '<p>Hello from a minimal backup.</p>', plain_text: 'Hello from a minimal backup.' }],
        timestamp: null,
        token_count: null,
        estimated_height: 60,
      },
      {
        turn_index: 1,
        role: 'model',
        mode: 'ai_studio',
        thought: null,
        blocks: [{ kind: 'markdown_html', html: '<p>No timestamps, no tokens, and no run settings are rendered when absent.</p>', plain_text: 'No timestamps, no tokens, and no run settings are rendered when absent.' }],
        timestamp: null,
        token_count: null,
        estimated_height: 90,
      },
    ];
    this.conversations.set(c2Id, {
      meta: c2Meta,
      turns: c2Turns,
      rawMarkdown: ['Hello from a minimal backup.', 'No timestamps, no tokens, and no run settings are rendered when absent.'],
    });

    // 400-turn synthetic conversation for Playwright virtual scroll verification
    const c3Id = 'conv-neutral-long';
    const longTicks = [];
    const longTurns: MappedTurnVm[] = [];
    const longMd: string[] = [];
    for (let i = 0; i < 400; i++) {
      const role = i % 2 === 0 ? 'user' : 'model';
      const txt =
        role === 'user'
          ? `Synthetic benchmark question #${i + 1} regarding scroll stability.`
          : `Synthetic benchmark reply #${i + 1} confirming constant DOM node count during rapid scrolling.`;
      longTicks.push({ turn_index: i, role: role as 'user' | 'model', estimated_height: role === 'user' ? 60 : 88 });
      longTurns.push({
        turn_index: i,
        role: role as 'user' | 'model',
        mode: 'ai_studio',
        thought: null,
        blocks: [{ kind: 'markdown_html', html: `<p>${txt}</p>`, plain_text: txt }],
        timestamp: null,
        token_count: null,
        estimated_height: role === 'user' ? 60 : 88,
      });
      longMd.push(txt);
    }
    this.conversations.set(c3Id, {
      meta: {
        id: c3Id,
        project_id: null,
        title: 'Long Session Virtual Scroll Stress Test (400 Turns)',
        model_id: 'sample-pro-preview',
        model_display_name: 'Sample Pro Preview',
        total_tokens: 94210,
        turn_count: 400,
        created_at: '2026-10-20T08:00:00Z',
        updated_at: '2026-10-20T09:15:00Z',
        system_instruction: null,
        run_settings: null,
        rail_ticks: longTicks,
      },
      turns: longTurns,
      rawMarkdown: longMd,
    });
  }

  sidebar(sort: SortOrder): SidebarSnapshot {
    const cmp = (a: { title: string; updated_at: string | null }, b: { title: string; updated_at: string | null }) =>
      sort === 'name'
        ? a.title.localeCompare(b.title)
        : (b.updated_at ?? '').localeCompare(a.updated_at ?? '');
    const projects = this.projects.map((p) => ({
      ...p,
      conversations: Array.from(this.conversations.values())
        .filter((c) => c.meta.project_id === p.id)
        .map((c) => this.toListItem(c.meta))
        .sort(cmp),
    }));
    if (sort === 'name') {
      projects.sort((a, b) => a.name.localeCompare(b.name));
    }
    const ungrouped = Array.from(this.conversations.values())
      .filter((c) => !c.meta.project_id)
      .map((c) => this.toListItem(c.meta))
      .sort(cmp);
    return {
      projects,
      ungrouped_conversations: ungrouped,
      total_conversations: this.conversations.size,
    };
  }

  private toListItem(m: ConversationMeta) {
    return {
      id: m.id,
      project_id: m.project_id,
      title: m.title,
      model_id: m.model_id,
      total_tokens: m.total_tokens,
      turn_count: m.turn_count,
      updated_at: m.updated_at,
      imported_at: m.created_at ?? new Date().toISOString(),
    };
  }
}

const previewStore = new BrowserPreviewStore();

export async function getSettings(): Promise<Record<string, string>> {
  if (isTauriRuntime()) {
    return invoke<Record<string, string>>('get_settings');
  }
  try {
    const raw = localStorage.getItem('ai_studio_exporter_settings');
    return raw ? JSON.parse(raw) : previewStore.settings;
  } catch {
    return previewStore.settings;
  }
}

export async function setSetting(key: string, value: string): Promise<void> {
  if (isTauriRuntime()) {
    return invoke('set_setting', { key, value });
  }
  previewStore.settings[key] = value;
  try {
    const cur = await getSettings();
    cur[key] = value;
    localStorage.setItem('ai_studio_exporter_settings', JSON.stringify(cur));
  } catch {
    // ignore storage quota errors
  }
}

export async function listSidebarState(sort: SortOrder): Promise<SidebarSnapshot> {
  if (isTauriRuntime()) {
    return invoke<SidebarSnapshot>('list_sidebar_state', { sort });
  }
  return previewStore.sidebar(sort);
}

export async function openConversationMeta(convId: string): Promise<ConversationMeta> {
  if (isTauriRuntime()) {
    return invoke<ConversationMeta>('open_conversation_meta', { convId });
  }
  const found = previewStore.conversations.get(convId);
  if (!found) throw new Error('Conversation not found');
  return found.meta;
}

export async function getTurnWindow(
  convId: string,
  mode: UiMode,
  startTurn: number,
  limit: number,
): Promise<MappedTurnVm[]> {
  if (isTauriRuntime()) {
    return invoke<MappedTurnVm[]>('get_turn_window', { convId, mode, startTurn, limit });
  }
  const found = previewStore.conversations.get(convId);
  if (!found) return [];
  return found.turns.slice(startTurn, startTurn + limit).map((t) => ({
    ...t,
    mode,
    thought: t.thought
      ? { ...t.thought, label: mode === 'antigravity' ? 'Thought' : 'Thoughts' }
      : null,
  }));
}

export async function getTurnMarkdown(
  convId: string,
  turnIndex: number,
  includeThoughts = false,
): Promise<string> {
  if (isTauriRuntime()) {
    return invoke<string>('get_turn_markdown', { convId, turnIndex, includeThoughts });
  }
  return previewStore.conversations.get(convId)?.rawMarkdown[turnIndex] ?? '';
}

export async function searchAll(query: string, limit = 60): Promise<GlobalSearchHit[]> {
  if (isTauriRuntime()) {
    return invoke<GlobalSearchHit[]>('search_all', { query, limit });
  }
  const q = query.trim().toLowerCase();
  if (!q) return [];
  const hits: GlobalSearchHit[] = [];
  for (const conv of previewStore.conversations.values()) {
    for (const turn of conv.turns) {
      const text = turn.blocks
        .map((b) => (b.kind === 'markdown_html' ? b.plain_text : ''))
        .join(' ');
      if (conv.meta.title.toLowerCase().includes(q) || text.toLowerCase().includes(q)) {
        hits.push({
          conversation_id: conv.meta.id,
          title: conv.meta.title,
          turn_index: turn.turn_index,
          snippet: text.slice(0, 140),
          updated_at: conv.meta.updated_at,
        });
        if (hits.length >= limit) return hits;
      }
    }
  }
  return hits;
}

export async function findInConversation(
  convId: string,
  query: string,
): Promise<ConversationFindResult> {
  if (isTauriRuntime()) {
    return invoke<ConversationFindResult>('find_in_conv', { convId, query });
  }
  const q = query.trim().toLowerCase();
  if (!q) return { query: '', total_matches: 0, matches: [] };
  const conv = previewStore.conversations.get(convId);
  if (!conv) return { query, total_matches: 0, matches: [] };
  const matches: { turn_index: number; match_index_in_turn: number }[] = [];
  for (const turn of conv.turns) {
    const text = turn.blocks
      .map((b) => (b.kind === 'markdown_html' ? b.plain_text : ''))
      .join('\n')
      .toLowerCase();
    let idx = 0;
    let pos = 0;
    while ((pos = text.indexOf(q, pos)) !== -1) {
      matches.push({ turn_index: turn.turn_index, match_index_in_turn: idx++ });
      pos += q.length;
    }
  }
  return { query, total_matches: matches.length, matches };
}

export async function createProject(name: string): Promise<ProjectSummary> {
  if (isTauriRuntime()) {
    return invoke<ProjectSummary>('create_project', { name });
  }
  const p: ProjectSummary = {
    id: `proj-${Date.now()}`,
    name: name.trim(),
    created_at: new Date().toISOString(),
    conversations: [],
  };
  previewStore.projects.push(p);
  return p;
}

export async function renameProject(projectId: string, newName: string): Promise<void> {
  if (isTauriRuntime()) {
    return invoke('rename_project', { projectId, newName });
  }
  const p = previewStore.projects.find((x) => x.id === projectId);
  if (p) p.name = newName.trim();
}

export async function deleteProject(projectId: string): Promise<void> {
  if (isTauriRuntime()) {
    return invoke('delete_project', { projectId });
  }
  previewStore.projects = previewStore.projects.filter((x) => x.id !== projectId);
  for (const conv of previewStore.conversations.values()) {
    if (conv.meta.project_id === projectId) {
      conv.meta.project_id = null;
    }
  }
}

export async function moveConversation(convId: string, projectId: string | null): Promise<void> {
  if (isTauriRuntime()) {
    return invoke('move_conversation', { convId, projectId });
  }
  const c = previewStore.conversations.get(convId);
  if (c) c.meta.project_id = projectId;
}

export async function renameConversation(convId: string, newTitle: string): Promise<void> {
  if (isTauriRuntime()) {
    return invoke('rename_conversation', { convId, newTitle });
  }
  const c = previewStore.conversations.get(convId);
  if (c) c.meta.title = newTitle.trim();
}

export async function deleteConversation(convId: string): Promise<void> {
  if (isTauriRuntime()) {
    return invoke('delete_conversation', { convId });
  }
  previewStore.conversations.delete(convId);
}

export async function importLocalPaths(
  paths: string[],
  projectId: string | null = null,
  onProgress?: (progress: ImportProgress) => void,
): Promise<ImportSummary> {
  if (!isTauriRuntime()) {
    return {
      imported: 0,
      duplicates_skipped: 0,
      ignored_non_backups: paths.length,
      errors: [],
      imported_ids: [],
    };
  }
  const ch = new Channel<ImportProgress>();
  ch.onmessage = (msg) => {
    onProgress?.(msg);
  };
  return invoke<ImportSummary>('import_paths', {
    paths,
    projectId,
    onProgress: ch,
  });
}

export async function importBrowserFileList(
  files: FileList | File[],
  projectId: string | null = null,
  onProgress?: (progress: ImportProgress) => void,
): Promise<ImportSummary> {
  const list = Array.from(files);
  let imported = 0;
  let skipped = 0;
  const imported_ids: string[] = [];

  for (let i = 0; i < list.length; i++) {
    const f = list[i];
    onProgress?.({
      current_file: f.name,
      processed: i + 1,
      total: list.length,
      imported,
      skipped,
    });
    try {
      const text = await f.text();
      const parsed = JSON.parse(text);
      if (parsed && (parsed.chunkedPrompt || parsed.contents)) {
        const id = `conv-imp-${Date.now()}-${imported}`;
        const chunks = parsed.chunkedPrompt?.chunks ?? [];
        const turns: MappedTurnVm[] = [];
        chunks.forEach((c: { role?: string; text?: string; createTime?: string }) => {
          if (!c.text) return;
          turns.push({
            turn_index: turns.length,
            role: c.role === 'user' ? 'user' : 'model',
            mode: 'ai_studio',
            thought: null,
            blocks: [{ kind: 'markdown_html', html: `<p>${c.text}</p>`, plain_text: c.text }],
            timestamp: c.createTime ?? null,
            token_count: null,
            estimated_height: 80,
          });
        });
        previewStore.conversations.set(id, {
          meta: {
            id,
            project_id: projectId,
            title: f.name.replace(/\.json$/i, '').replace(/_/g, ' '),
            model_id: parsed.runSettings?.model?.replace(/^models\//, '') ?? null,
            model_display_name: parsed.runSettings?.model?.replace(/^models\//, '') ?? null,
            total_tokens: null,
            turn_count: turns.length,
            created_at: null,
            updated_at: null,
            system_instruction: null,
            run_settings: null,
            rail_ticks: turns.map((t) => ({
              turn_index: t.turn_index,
              role: t.role,
              estimated_height: t.estimated_height,
            })),
          },
          turns,
          rawMarkdown: turns.map((t) =>
            t.blocks.map((b) => (b.kind === 'markdown_html' ? b.plain_text : '')).join('\n'),
          ),
        });
        imported++;
        imported_ids.push(id);
      } else {
        skipped++;
      }
    } catch {
      skipped++;
    }
  }

  return {
    imported,
    duplicates_skipped: 0,
    ignored_non_backups: list.length - imported,
    errors: [],
    imported_ids,
  };
}

export async function pickAndImportFiles(
  directory = false,
  projectId: string | null = null,
  onProgress?: (progress: ImportProgress) => void,
): Promise<ImportSummary | null> {
  if (isTauriRuntime()) {
    const effectiveDir = directory && !isMobilePlatform();
    const selected = await open({
      multiple: !effectiveDir,
      directory: effectiveDir,
    });
    if (!selected) return null;
    const paths = Array.isArray(selected) ? selected : [selected];
    return importLocalPaths(paths, projectId, onProgress);
  }
  // Browser fallback: trigger native <input type="file"> allowing extensionless files
  return new Promise((resolve) => {
    const input = document.createElement('input');
    input.type = 'file';
    input.multiple = true;
    input.onchange = async () => {
      const files = Array.from(input.files ?? []);
      const summary = await importBrowserFileList(files, projectId, onProgress);
      resolve(summary);
    };
    input.click();
  });
}

export async function exportSingleConversation(
  conversationId: string,
  defaultFilename: string,
  options: ExportOptions,
): Promise<string | null> {
  const ext = options.format === 'markdown' ? 'md' : options.format;
  if (isTauriRuntime()) {
    const dest = await save({
      defaultPath: `${defaultFilename}.${ext}`,
      filters: [{ name: ext.toUpperCase(), extensions: [ext] }],
    });
    if (!dest) return null;
    return invoke<string>('export_single', {
      req: { conversation_id: conversationId, destination: dest, options },
    });
  }
  return `${defaultFilename}.${ext}`;
}

export async function exportBatchConversations(
  projectId: string | null,
  asZip: boolean,
  options: ExportOptions,
  onProgress?: (progress: ExportProgress) => void,
): Promise<BatchExportResult | null> {
  if (isTauriRuntime()) {
    const effectiveZip = asZip || isMobilePlatform();
    const dest = effectiveZip
      ? await save({
          defaultPath: 'ai-studio-export.zip',
          filters: [{ name: 'ZIP Archive', extensions: ['zip'] }],
        })
      : await open({ directory: true, multiple: false });
    if (!dest || Array.isArray(dest)) return null;
    const ch = new Channel<ExportProgress>();
    ch.onmessage = (msg) => {
      onProgress?.(msg);
    };
    return invoke<BatchExportResult>('export_batch', {
      req: {
        conversation_ids: null,
        project_id: projectId,
        destination: dest,
        as_zip: effectiveZip,
        options,
      },
      onProgress: ch,
    });
  }
  const total = previewStore.conversations.size;
  onProgress?.({ current_title: '', completed: total, total });
  return { exported_count: total, output_paths: ['preview-export'], errors: [] };
}

export function formatRelativeTime(iso: string | null): string | null {
  if (!iso) return null;
  const dt = new Date(iso);
  if (Number.isNaN(dt.getTime())) return null;
  const diffSec = Math.max(0, Math.floor((Date.now() - dt.getTime()) / 1000));
  if (diffSec < 60) return 'now';
  const mins = Math.floor(diffSec / 60);
  if (mins < 60) return `${mins}m`;
  const hrs = Math.floor(mins / 60);
  if (hrs < 24) return `${hrs}h`;
  const days = Math.floor(hrs / 24);
  if (days < 365) return `${days}d`;
  return `${Math.floor(days / 365)}y`;
}

export function formatShortTimestamp(iso: string | null): string | null {
  if (!iso) return null;
  const dt = new Date(iso);
  if (Number.isNaN(dt.getTime())) return null;
  return dt.toLocaleString('en-US', {
    month: 'short',
    day: 'numeric',
    hour: 'numeric',
    minute: '2-digit',
  });
}
