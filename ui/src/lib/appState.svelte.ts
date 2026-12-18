import * as api from './backend';
import { getTranslations, type Translations } from './i18n';
import type {
  AiStudioTheme,
  AppLang,
  ConversationFindResult,
  ConversationMeta,
  SidebarSnapshot,
  SortOrder,
  UiMode,
} from './types';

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

  toastMessage = $state<string | null>(null);
  private toastTimer: ReturnType<typeof setTimeout> | null = null;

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
    } catch (err) {
      this.showToast(`Settings load failed: ${String(err)}`);
    }

    this.applyDocumentAttrs();
    try {
      await this.refreshSidebar();
    } catch (err) {
      this.showToast(`Library load failed: ${String(err)}`);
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

  async importFiles(directory = false, projectId: string | null = null) {
    this.mobileSidebarOpen = false;
    this.mobileRightPanelOpen = false;
    try {
      const res = await api.pickAndImportFiles(directory, projectId);
      if (!res) return;
      await this.refreshSidebar();
      if (res.imported > 0) {
        this.showToast(`Imported ${res.imported} conversation${res.imported === 1 ? '' : 's'}`);
        if (res.imported_ids.length > 0) {
          await this.openConversation(res.imported_ids[0]);
        }
      } else if (res.duplicates_skipped > 0) {
        this.showToast(`Skipped ${res.duplicates_skipped} duplicate backup(s)`);
      } else if (res.errors.length > 0) {
        this.showToast(res.errors[0]);
      } else {
        this.showToast('No valid AI Studio JSON backups found');
      }
    } catch (err) {
      this.showToast(`Import failed: ${String(err)}`);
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

  showToast(msg: string) {
    this.toastMessage = msg;
    if (this.toastTimer) clearTimeout(this.toastTimer);
    this.toastTimer = setTimeout(() => {
      this.toastMessage = null;
    }, 2400);
  }
}

export const app = new AppStore();
