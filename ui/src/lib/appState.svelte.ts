import * as api from './backend';
import { formatMessage, getTranslations, type Translations } from './i18n';
import type {
  ActiveProgressState,
  AiStudioTheme,
  AppLang,
  BatchExportResult,
  ConversationFindResult,
  ConversationMeta,
  ExportFormat,
  ExportLanguage,
  ExportOptions,
  ExportPreferences,
  ImportSummary,
  JsonExportVariant,
  SidebarSnapshot,
  SortOrder,
  UiMode,
} from './types';

const VALID_EXPORT_FORMATS: ExportFormat[] = [
  'html',
  'pdf',
  'markdown',
  'txt',
  'json',
  'docx',
  'jsonl',
  'csv',
];

function isExportFormat(v: string | undefined): v is ExportFormat {
  return Boolean(v && (VALID_EXPORT_FORMATS as string[]).includes(v));
}

function isJsonVariant(v: string | undefined): v is JsonExportVariant {
  return v === 'normalized_pretty' || v === 'original_raw';
}

function isExportLang(v: string | undefined): v is ExportLanguage {
  return v === 'en' || v === 'tr';
}

export interface HistoryEntry {
  mode: UiMode;
  convId: string | null;
  turn: number | null;
}

class AppStore {
  mode = $state<UiMode>('ai_studio');
  aiStudioTheme = $state<AiStudioTheme>('dark');
  lang = $state<AppLang>('en');
  sortOrder = $state<SortOrder>('recent');

  sidebarCollapsed = $state(false);
  rightPanelOpen = $state(true);
  mobileSidebarOpen = $state(false);
  mobileRightPanelOpen = $state(false);

  sidebar = $state<SidebarSnapshot>({
    projects: [],
    ungrouped_conversations: [],
    total_conversations: 0,
  });

  activeConvId = $state<string | null>(null);
  activeConvMeta = $state<ConversationMeta | null>(null);
  targetTurn = $state<number | null>(null);
  targetTurnNonce = $state(0);

  // Navigation history for Antigravity Back/Forward arrows
  navStack = $state<HistoryEntry[]>([]);
  navIndex = $state(-1);

  // In-conversation find
  findQuery = $state('');
  findResult = $state<ConversationFindResult>({ query: '', total_matches: 0, matches: [] });
  activeMatchIndex = $state(0);

  // Modals
  searchModalOpen = $state(false);
  settingsModalOpen = $state(false);
  exportModal = $state<{
    open: boolean;
    mode: 'single' | 'project' | 'all';
    convId: string | null;
    projectId: string | null;
    title: string;
  }>({ open: false, mode: 'single', convId: null, projectId: null, title: '' });

  // Live import/export progress card state
  progress = $state<ActiveProgressState | null>(null);

  // Persisted export preferences (backed by SQLite app_settings)
  exportPrefs = $state<ExportPreferences>({
    format: 'html',
    include_thoughts: true,
    include_run_settings: true,
    include_timestamps_and_tokens: true,
    json_variant: 'normalized_pretty',
    language: null,
  });

  toastMessage = $state<string | null>(null);
  private toastTimer: ReturnType<typeof setTimeout> | null = null;
  private lastBackPressAt = 0;

  get t(): Translations {
    return getTranslations(this.lang);
  }

  get canGoBack(): boolean {
    return this.navIndex > 0;
  }

  get canGoForward(): boolean {
    return this.navIndex >= 0 && this.navIndex < this.navStack.length - 1;
  }

  async init() {
    this.applyDocumentAttrs();

    try {
      const settings = await api.getSettings();
      if (settings.mode === 'antigravity' || settings.mode === 'ai_studio') {
        this.mode = settings.mode;
      }
      if (settings.theme === 'dark' || settings.theme === 'light') {
        this.aiStudioTheme = settings.theme;
      }
      if (settings.lang === 'en' || settings.lang === 'tr') {
        this.lang = settings.lang;
      }
      if (settings.sort === 'recent' || settings.sort === 'name') {
        this.sortOrder = settings.sort;
      }

      const nextPrefs: ExportPreferences = { ...this.exportPrefs };
      if (isExportFormat(settings.export_format)) {
        nextPrefs.format = settings.export_format;
      }
      if (settings.export_include_thoughts === 'true' || settings.export_include_thoughts === 'false') {
        nextPrefs.include_thoughts = settings.export_include_thoughts === 'true';
      }
      if (
        settings.export_include_run_settings === 'true' ||
        settings.export_include_run_settings === 'false'
      ) {
        nextPrefs.include_run_settings = settings.export_include_run_settings === 'true';
      }
      if (
        settings.export_include_metadata === 'true' ||
        settings.export_include_metadata === 'false'
      ) {
        nextPrefs.include_timestamps_and_tokens = settings.export_include_metadata === 'true';
      }
      if (isJsonVariant(settings.export_json_variant)) {
        nextPrefs.json_variant = settings.export_json_variant;
      }
      if (isExportLang(settings.export_lang)) {
        nextPrefs.language = settings.export_lang;
      }
      this.exportPrefs = nextPrefs;
    } catch (err) {
      this.showToast(formatMessage(this.t.toastSettingsLoadFailed, { error: String(err) }));
    }

    this.applyDocumentAttrs();
    try {
      await this.refreshSidebar();
    } catch (err) {
      this.showToast(formatMessage(this.t.toastLibraryLoadFailed, { error: String(err) }));
    }

    // Parse addressable URL hash if present: #/<mode>/c/<convId>?turn=<n>
    const parsed = this.parseHash(window.location.hash);
    if (parsed.mode) {
      this.mode = parsed.mode;
      this.applyDocumentAttrs();
    }
    if (parsed.convId) {
      await this.openConversation(parsed.convId, parsed.turn, false);
    } else {
      this.pushNavEntry({ mode: this.mode, convId: null, turn: null }, false);
    }

    window.addEventListener('hashchange', this.handleHashChange);
  }

  destroy() {
    window.removeEventListener('hashchange', this.handleHashChange);
  }

  private handleHashChange = () => {
    const parsed = this.parseHash(window.location.hash);
    if (parsed.mode && parsed.mode !== this.mode) {
      this.mode = parsed.mode;
      this.applyDocumentAttrs();
    }
    if (parsed.convId !== this.activeConvId) {
      if (parsed.convId) {
        void this.openConversation(parsed.convId, parsed.turn, false);
      } else {
        this.activeConvId = null;
        this.activeConvMeta = null;
        this.clearFind();
      }
    } else if (parsed.turn !== null && parsed.turn !== this.targetTurn) {
      this.jumpToTurn(parsed.turn);
    }
  };

  private parseHash(hash: string): { mode: UiMode | null; convId: string | null; turn: number | null } {
    const cleaned = hash.replace(/^#\/?/, '');
    if (!cleaned) return { mode: null, convId: null, turn: null };
    const [pathPart, queryPart] = cleaned.split('?');
    const segs = pathPart.split('/').filter(Boolean);
    let mode: UiMode | null = null;
    let convId: string | null = null;
    if (segs[0] === 'antigravity' || segs[0] === 'ai_studio') {
      mode = segs[0];
    }
    if (segs[1] === 'c' && segs[2]) {
      convId = decodeURIComponent(segs[2]);
    }
    let turn: number | null = null;
    if (queryPart) {
      const sp = new URLSearchParams(queryPart);
      const tVal = sp.get('turn');
      if (tVal !== null && !Number.isNaN(Number(tVal))) {
        turn = Math.max(0, Math.floor(Number(tVal)));
      }
    }
    return { mode, convId, turn };
  }

  private syncHash() {
    const base = `#/${this.mode}`;
    const path = this.activeConvId ? `${base}/c/${encodeURIComponent(this.activeConvId)}` : base;
    const full =
      this.activeConvId && this.targetTurn !== null ? `${path}?turn=${this.targetTurn}` : path;
    if (window.location.hash !== full) {
      history.replaceState(null, '', full);
    }
  }

  private pushNavEntry(entry: HistoryEntry, updateHash = true) {
    const truncated = this.navStack.slice(0, this.navIndex + 1);
    const prev = truncated[truncated.length - 1];
    if (!prev || prev.convId !== entry.convId || prev.mode !== entry.mode) {
      truncated.push(entry);
      this.navStack = truncated;
      this.navIndex = truncated.length - 1;
    }
    if (updateHash) this.syncHash();
  }

  applyDocumentAttrs() {
    if (typeof document === 'undefined') return;
    document.documentElement.dataset.mode = this.mode;
    document.documentElement.dataset.theme = this.mode === 'ai_studio' ? this.aiStudioTheme : 'dark';
  }

  async setMode(next: UiMode) {
    if (this.mode === next) return;
    this.mode = next;
    this.applyDocumentAttrs();
    await api.setSetting('mode', next);
    this.pushNavEntry({ mode: this.mode, convId: this.activeConvId, turn: this.targetTurn });
  }

  async setAiStudioTheme(next: AiStudioTheme) {
    this.aiStudioTheme = next;
    this.applyDocumentAttrs();
    await api.setSetting('theme', next);
  }

  async setLang(next: AppLang) {
    this.lang = next;
    await api.setSetting('lang', next);
  }

  async toggleSortOrder() {
    this.sortOrder = this.sortOrder === 'recent' ? 'name' : 'recent';
    await api.setSetting('sort', this.sortOrder);
    await this.refreshSidebar();
  }

  async refreshSidebar() {
    this.sidebar = await api.listSidebarState(this.sortOrder);
  }

  async openConversation(convId: string, turn: number | null = null, recordHistory = true) {
    try {
      const meta = await api.openConversationMeta(convId);
      this.activeConvId = convId;
      this.activeConvMeta = meta;
      this.clearFind();
      this.mobileSidebarOpen = false;
      this.targetTurn = turn;
      this.targetTurnNonce += 1;
      if (recordHistory) {
        this.pushNavEntry({ mode: this.mode, convId, turn });
      } else {
        this.syncHash();
      }
    } catch {
      this.activeConvId = null;
      this.activeConvMeta = null;
    }
  }

  closeConversation() {
    this.activeConvId = null;
    this.activeConvMeta = null;
    this.targetTurn = null;
    this.clearFind();
    this.pushNavEntry({ mode: this.mode, convId: null, turn: null });
  }

  async goBack() {
    if (!this.canGoBack) return;
    this.navIndex -= 1;
    const target = this.navStack[this.navIndex];
    await this.applyHistoryEntry(target);
  }

  async goForward() {
    if (!this.canGoForward) return;
    this.navIndex += 1;
    const target = this.navStack[this.navIndex];
    await this.applyHistoryEntry(target);
  }

  private async applyHistoryEntry(entry: HistoryEntry) {
    if (entry.mode !== this.mode) {
      this.mode = entry.mode;
      this.applyDocumentAttrs();
    }
    if (entry.convId) {
      await this.openConversation(entry.convId, entry.turn, false);
    } else {
      this.activeConvId = null;
      this.activeConvMeta = null;
      this.targetTurn = null;
      this.clearFind();
      this.syncHash();
    }
  }

  jumpToTurn(turnIndex: number) {
    this.targetTurn = turnIndex;
    this.targetTurnNonce += 1;
    this.syncHash();
  }

  buildTurnLink(turnIndex: number): string {
    const base = window.location.href.split('#')[0];
    return `${base}#/${this.mode}/c/${encodeURIComponent(this.activeConvId ?? '')}?turn=${turnIndex}`;
  }

  async runFind(query: string) {
    this.findQuery = query;
    if (!this.activeConvId || !query.trim()) {
      this.findResult = { query: '', total_matches: 0, matches: [] };
      this.activeMatchIndex = 0;
      return;
    }
    const res = await api.findInConversation(this.activeConvId, query);
    this.findResult = res;
    this.activeMatchIndex = 0;
    if (res.matches.length > 0) {
      this.jumpToTurn(res.matches[0].turn_index);
    }
  }

  stepFind(delta: 1 | -1) {
    const total = this.findResult.matches.length;
    if (total === 0) return;
    this.activeMatchIndex = (this.activeMatchIndex + delta + total) % total;
    const loc = this.findResult.matches[this.activeMatchIndex];
    this.jumpToTurn(loc.turn_index);
  }

  clearFind() {
    this.findQuery = '';
    this.findResult = { query: '', total_matches: 0, matches: [] };
    this.activeMatchIndex = 0;
  }

  private async finishImportSummary(res: ImportSummary | null) {
    if (!res) return;
    await this.refreshSidebar();
    if (res.imported > 0) {
      this.showToast(
        res.imported === 1
          ? this.t.toastImportedOne
          : formatMessage(this.t.toastImportedMany, { count: res.imported }),
      );
      if (res.imported_ids.length > 0) {
        await this.openConversation(res.imported_ids[0]);
      }
    } else if (res.duplicates_skipped > 0) {
      this.showToast(
        formatMessage(this.t.toastDuplicatesSkipped, { count: res.duplicates_skipped }),
      );
    } else if (res.errors.length > 0) {
      this.showToast(res.errors[0]);
    } else {
      this.showToast(this.t.toastNoValidBackups);
    }
  }

  async importFiles(directory = false, projectId: string | null = null) {
    this.mobileSidebarOpen = false;
    this.mobileRightPanelOpen = false;
    try {
      const res = await api.pickAndImportFiles(directory, projectId, (p) => {
        this.progress = {
          kind: 'import',
          label: p.current_file,
          current: p.processed,
          total: p.total ?? null,
        };
      });
      await this.finishImportSummary(res);
    } catch (err) {
      this.showToast(formatMessage(this.t.toastImportFailed, { error: String(err) }));
    } finally {
      this.progress = null;
    }
  }

  async importDroppedPaths(paths: string[], projectId: string | null = null) {
    if (paths.length === 0) return;
    this.mobileSidebarOpen = false;
    this.mobileRightPanelOpen = false;
    this.progress = {
      kind: 'import',
      label: '',
      current: 0,
      total: paths.length,
    };
    try {
      const res = await api.importLocalPaths(paths, projectId, (p) => {
        this.progress = {
          kind: 'import',
          label: p.current_file,
          current: p.processed,
          total: p.total ?? null,
        };
      });
      await this.finishImportSummary(res);
    } catch (err) {
      this.showToast(formatMessage(this.t.toastImportFailed, { error: String(err) }));
    } finally {
      this.progress = null;
    }
  }

  async importDroppedBrowserFiles(files: FileList | File[], projectId: string | null = null) {
    const list = Array.from(files);
    if (list.length === 0) return;
    this.mobileSidebarOpen = false;
    this.mobileRightPanelOpen = false;
    this.progress = {
      kind: 'import',
      label: list[0]?.name ?? '',
      current: 0,
      total: list.length,
    };
    try {
      const res = await api.importBrowserFileList(list, projectId, (p) => {
        this.progress = {
          kind: 'import',
          label: p.current_file,
          current: p.processed,
          total: p.total ?? null,
        };
      });
      await this.finishImportSummary(res);
    } catch (err) {
      this.showToast(formatMessage(this.t.toastImportFailed, { error: String(err) }));
    } finally {
      this.progress = null;
    }
  }

  async saveExportPrefs(prefs: ExportPreferences) {
    this.exportPrefs = { ...prefs };
    const entries: [string, string][] = [
      ['export_format', prefs.format],
      ['export_include_thoughts', String(prefs.include_thoughts)],
      ['export_include_run_settings', String(prefs.include_run_settings)],
      ['export_include_metadata', String(prefs.include_timestamps_and_tokens)],
      ['export_json_variant', prefs.json_variant],
    ];
    if (prefs.language) {
      entries.push(['export_lang', prefs.language]);
    }
    await Promise.all(entries.map(([k, v]) => api.setSetting(k, v).catch(() => {})));
  }

  async runSingleExport(
    conversationId: string,
    defaultFilename: string,
    options: ExportOptions,
  ): Promise<string | null> {
    try {
      const out = await api.exportSingleConversation(conversationId, defaultFilename, options);
      if (out) {
        this.showToast(formatMessage(this.t.toastExportedTo, { path: out }));
      }
      return out;
    } catch (err) {
      this.showToast(formatMessage(this.t.toastExportFailed, { error: String(err) }));
      return null;
    }
  }

  async runBatchExport(
    projectId: string | null,
    asZip: boolean,
    options: ExportOptions,
  ): Promise<BatchExportResult | null> {
    try {
      const res = await api.exportBatchConversations(projectId, asZip, options, (p) => {
        this.progress = {
          kind: 'export',
          label: p.current_title,
          current: p.completed,
          total: p.total > 0 ? p.total : null,
        };
      });
      if (res) {
        this.showToast(
          formatMessage(this.t.toastExportedCount, { count: res.exported_count }),
        );
      }
      return res;
    } catch (err) {
      this.showToast(formatMessage(this.t.toastExportFailed, { error: String(err) }));
      return null;
    } finally {
      this.progress = null;
    }
  }

  async renameActiveConversation(newTitle: string) {
    if (!this.activeConvId || !newTitle.trim()) return;
    await api.renameConversation(this.activeConvId, newTitle.trim());
    if (this.activeConvMeta) {
      this.activeConvMeta = { ...this.activeConvMeta, title: newTitle.trim() };
    }
    await this.refreshSidebar();
  }

  async deleteConversationById(convId: string) {
    await api.deleteConversation(convId);
    if (this.activeConvId === convId) {
      this.closeConversation();
    }
    await this.refreshSidebar();
  }

  async moveConversationToProject(convId: string, projectId: string | null) {
    await api.moveConversation(convId, projectId);
    if (this.activeConvId === convId && this.activeConvMeta) {
      this.activeConvMeta = { ...this.activeConvMeta, project_id: projectId };
    }
    await this.refreshSidebar();
  }

  async createProject(name: string) {
    if (!name.trim()) return;
    await api.createProject(name.trim());
    await this.refreshSidebar();
  }

  async renameProject(projectId: string, name: string) {
    if (!name.trim()) return;
    await api.renameProject(projectId, name.trim());
    await this.refreshSidebar();
  }

  async deleteProject(projectId: string) {
    await api.deleteProject(projectId);
    if (this.activeConvMeta?.project_id === projectId) {
      this.activeConvMeta = { ...this.activeConvMeta, project_id: null };
    }
    await this.refreshSidebar();
  }

  openExportModal(
    mode: 'single' | 'project' | 'all',
    convId: string | null,
    projectId: string | null,
    title: string,
  ) {
    this.mobileSidebarOpen = false;
    this.mobileRightPanelOpen = false;
    this.exportModal = { open: true, mode, convId, projectId, title };
  }

  openBatchExportAll() {
    this.openExportModal(
      'all',
      null,
      null,
      formatMessage(this.t.conversationsCount, { count: this.sidebar.total_conversations }),
    );
  }

  /**
   * Layered Android hardware/gesture Back handler:
   * 1) Open modal -> close modal
   * 2) Mobile right/left drawer -> close drawer
   * 3) Active conversation -> return to home screen
   * 4) Home screen -> show "Press back again to exit" toast; exit on second press within 2s
   */
  handleSystemBack(): 'handled' | 'exit' {
    if (this.exportModal.open) {
      this.exportModal.open = false;
      return 'handled';
    }
    if (this.settingsModalOpen) {
      this.settingsModalOpen = false;
      return 'handled';
    }
    if (this.searchModalOpen) {
      this.searchModalOpen = false;
      return 'handled';
    }
    if (this.mobileRightPanelOpen) {
      this.mobileRightPanelOpen = false;
      return 'handled';
    }
    if (this.mobileSidebarOpen) {
      this.mobileSidebarOpen = false;
      return 'handled';
    }
    if (this.activeConvId) {
      this.closeConversation();
      return 'handled';
    }
    const now = Date.now();
    if (now - this.lastBackPressAt <= 2000) {
      this.lastBackPressAt = 0;
      return 'exit';
    }
    this.lastBackPressAt = now;
    this.showToast(this.t.pressBackAgainToExit);
    return 'handled';
  }

  showToast(msg: string) {
    this.toastMessage = msg;
    if (this.toastTimer) clearTimeout(this.toastTimer);
    this.toastTimer = setTimeout(() => {
      this.toastMessage = null;
    }, 2400);
  }
}

export const app = new AppStore();
