<script lang="ts">
  import { app } from '../../lib/appState.svelte';
  import * as api from '../../lib/backend';
  import AgIcon from '../shared/AgIcon.svelte';
  import AppMark from '../shared/AppMark.svelte';
  import VirtualTurnList from '../shared/VirtualTurnList.svelte';

  let modeMenuOpen = $state(false);
  let convMenuOpen = $state(false);
  let moveSubmenuOpen = $state(false);
  let creatingProject = $state(false);
  let newProjectName = $state('');
  let renamingConv = $state(false);
  let renameDraft = $state('');
  let activeProjectMenu = $state<string | null>(null);
  let renamingProjectId = $state<string | null>(null);
  let projectRenameDraft = $state('');
  let findInputEl = $state<HTMLInputElement | null>(null);

  function closeMenus() {
    modeMenuOpen = false;
    convMenuOpen = false;
    moveSubmenuOpen = false;
    activeProjectMenu = null;
  }

  async function submitNewProject() {
    if (!newProjectName.trim()) {
      creatingProject = false;
      return;
    }
    await app.createProject(newProjectName);
    newProjectName = '';
    creatingProject = false;
  }

  async function submitConvRename() {
    if (renameDraft.trim()) {
      await app.renameActiveConversation(renameDraft);
    }
    renamingConv = false;
  }

  async function submitProjectRename(projectId: string) {
    if (projectRenameDraft.trim()) {
      await app.renameProject(projectId, projectRenameDraft);
    }
    renamingProjectId = null;
  }

  async function handleDeleteActiveConv() {
    if (!app.activeConvId) return;
    convMenuOpen = false;
    if (window.confirm(app.t.confirmDeleteConv)) {
      await app.deleteConversationById(app.activeConvId);
    }
  }

  async function handleDeleteProject(projectId: string) {
    activeProjectMenu = null;
    if (window.confirm(app.t.confirmDeleteProject)) {
      await app.deleteProject(projectId);
    }
  }

  function handleFindKeydown(e: KeyboardEvent) {
    if (e.key === 'Enter') {
      e.preventDefault();
      if (app.findResult.total_matches === 0 && app.findQuery.trim()) {
        void app.runFind(app.findQuery);
      } else {
        app.stepFind(e.shiftKey ? -1 : 1);
      }
    } else if (e.key === 'Escape') {
      app.clearFind();
    }
  }

  function handleGlobalKeys(e: KeyboardEvent) {
    if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === 'k') {
      e.preventDefault();
      app.searchModalOpen = true;
    } else if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === 'f' && app.activeConvMeta) {
      e.preventDefault();
      findInputEl?.focus();
    }
  }
</script>

<svelte:window onclick={closeMenus} onkeydown={handleGlobalKeys} />

<div class="ag-shell">
  <!-- Top Strip (46px, flat #121116, no OS window controls, no unreferenced right panel icon) -->
  <header class="ag-topbar">
    <div class="ag-topbar-left">
      <div class="ag-menu-anchor">
        <button
          type="button"
          class="icon-btn ag-brand-btn"
          aria-haspopup="menu"
          aria-expanded={modeMenuOpen}
          aria-label="Switch interface mode"
          onclick={(e) => {
            e.stopPropagation();
            modeMenuOpen = !modeMenuOpen;
          }}
        >
          <AppMark size={18} />
          <AgIcon name="chevron-down" size={12} />
        </button>

        {#if modeMenuOpen}
          <div class="ag-dropdown" role="menu" onclick={(e) => e.stopPropagation()}>
            <button
              type="button"
              role="menuitem"
              class:selected={app.mode === 'antigravity'}
              onclick={() => {
                modeMenuOpen = false;
                void app.setMode('antigravity');
              }}
            >
              <span>Antigravity</span>
              {#if app.mode === 'antigravity'}<AgIcon name="check" size={13} />{/if}
            </button>
            <button
              type="button"
              role="menuitem"
              class:selected={app.mode === 'ai_studio'}
              onclick={() => {
                modeMenuOpen = false;
                void app.setMode('ai_studio');
              }}
            >
              <span>AI Studio</span>
            </button>
          </div>
        {/if}
      </div>

      <button
        type="button"
        class="icon-btn ag-top-icon"
        aria-label="Toggle sidebar"
        onclick={() => {
          if (window.innerWidth < 768) {
            app.mobileSidebarOpen = !app.mobileSidebarOpen;
          } else {
            app.sidebarCollapsed = !app.sidebarCollapsed;
          }
        }}
      >
        <AgIcon name="sidebar" size={15} />
      </button>

      <button
        type="button"
        class="icon-btn ag-top-icon"
        aria-label="Back"
        disabled={!app.canGoBack}
        onclick={() => app.goBack()}
      >
        <AgIcon name="arrow-left" size={15} />
      </button>

      <button
        type="button"
        class="icon-btn ag-top-icon"
        aria-label="Forward"
        disabled={!app.canGoForward}
        onclick={() => app.goForward()}
      >
        <AgIcon name="arrow-right" size={15} />
      </button>

      <button
        type="button"
        class="icon-btn ag-top-icon"
        aria-label={app.t.searchAllPlaceholder}
        onclick={() => (app.searchModalOpen = true)}
      >
        <AgIcon name="search" size={15} />
      </button>
    </div>

    <div class="ag-topbar-center">
      {#if app.activeConvMeta}
        {#if renamingConv}
          <input
            class="ag-rename-input"
            bind:value={renameDraft}
            onblur={submitConvRename}
            onkeydown={(e) => {
              if (e.key === 'Enter') void submitConvRename();
              if (e.key === 'Escape') renamingConv = false;
            }}
          />
        {:else}
          <span class="ag-active-title">{app.activeConvMeta.title}</span>
        {/if}
      {/if}
    </div>

    <div class="ag-topbar-right">
      {#if app.activeConvMeta}
        <div class="ag-menu-anchor">
          <button
            type="button"
            class="icon-btn ag-top-icon"
            aria-label="Conversation menu"
            aria-haspopup="menu"
            onclick={(e) => {
              e.stopPropagation();
              convMenuOpen = !convMenuOpen;
              moveSubmenuOpen = false;
            }}
          >
            <AgIcon name="more" size={15} />
          </button>

          {#if convMenuOpen}
            <div class="ag-dropdown ag-dropdown-right" role="menu" onclick={(e) => e.stopPropagation()}>
              <button
                type="button"
                role="menuitem"
                onclick={() => {
                  convMenuOpen = false;
                  renameDraft = app.activeConvMeta?.title ?? '';
                  renamingConv = true;
                }}
              >
                <span>{app.t.rename}</span>
                <AgIcon name="edit" size={13} />
              </button>

              <button
                type="button"
                role="menuitem"
                onclick={() => (moveSubmenuOpen = !moveSubmenuOpen)}
              >
                <span>{app.t.moveToProject}</span>
                <AgIcon name="chevron-right" size={13} />
              </button>

              {#if moveSubmenuOpen}
                <div class="ag-submenu">
                  {#if app.activeConvMeta.project_id}
                    <button
                      type="button"
                      onclick={() => {
                        convMenuOpen = false;
                        void app.moveConversationToProject(app.activeConvMeta!.id, null);
                      }}
                    >
                      {app.t.removeFromProject}
                    </button>
                  {/if}
                  {#each app.sidebar.projects as proj}
                    <button
                      type="button"
                      onclick={() => {
                        convMenuOpen = false;
                        void app.moveConversationToProject(app.activeConvMeta!.id, proj.id);
                      }}
                    >
                      {proj.name}
                    </button>
                  {/each}
                </div>
              {/if}

              <button
                type="button"
                role="menuitem"
                onclick={() => {
                  convMenuOpen = false;
                  app.openExportModal(
                    'single',
                    app.activeConvMeta!.id,
                    null,
                    app.activeConvMeta!.title,
                  );
                }}
              >
                <span>{app.t.exportConversation}</span>
                <AgIcon name="download" size={13} />
              </button>

              <button type="button" role="menuitem" class="danger" onclick={handleDeleteActiveConv}>
                <span>{app.t.delete}</span>
                <AgIcon name="trash" size={13} />
              </button>
            </div>
          {/if}
        </div>
      {/if}
    </div>
  </header>

  <div class="ag-body">
    <!-- Mobile Drawer Backdrop -->
    {#if app.mobileSidebarOpen}
      <div
        class="ag-mobile-backdrop"
        onclick={() => (app.mobileSidebarOpen = false)}
        aria-hidden="true"
      ></div>
    {/if}

    <!-- Left Sidebar (258px desktop, slide-over drawer on mobile) -->
    {#if !app.sidebarCollapsed || app.mobileSidebarOpen}
      <aside class="ag-sidebar" class:mobile-open={app.mobileSidebarOpen} aria-label="Sidebar">
        <div class="ag-sidebar-top">
          <!-- Relabeled primary row: Import Backups (replaces New Conversation; Automations & Plugins removed cleanly) -->
          <button
            type="button"
            class="ag-import-pill"
            onclick={() => app.importFiles(false)}
          >
            <AgIcon name="plus" size={14} />
            <span>{app.t.importBackups}</span>
          </button>
        </div>

        <div class="ag-sidebar-scroll">
          <!-- Projects Section -->
          <div class="ag-section-header">
            <span>{app.t.projects}</span>
            <div class="ag-section-actions">
              <button
                type="button"
                class="icon-btn ag-mini-btn"
                title={app.t.newProject}
                aria-label={app.t.newProject}
                onclick={() => {
                  creatingProject = !creatingProject;
                  newProjectName = '';
                }}
              >
                <AgIcon name="plus" size={13} />
              </button>
              <button
                type="button"
                class="icon-btn ag-mini-btn"
                title={app.sortOrder === 'recent' ? app.t.sortRecent : app.t.sortName}
                aria-label="Toggle sort order"
                onclick={() => app.toggleSortOrder()}
              >
                <AgIcon name="filter" size={13} />
              </button>
            </div>
          </div>

          {#if creatingProject}
            <div class="ag-inline-create">
              <input
                type="text"
                bind:value={newProjectName}
                placeholder={app.t.projectNamePlaceholder}
                onkeydown={(e) => {
                  if (e.key === 'Enter') void submitNewProject();
                  if (e.key === 'Escape') creatingProject = false;
                }}
              />
              <button type="button" onclick={submitNewProject}>{app.t.create}</button>
            </div>
          {/if}

          {#each app.sidebar.projects as proj (proj.id)}
            <div class="ag-project-group">
              <div class="ag-project-row">
                <AgIcon name="folder" size={14} />
                {#if renamingProjectId === proj.id}
                  <input
                    class="ag-inline-rename"
                    bind:value={projectRenameDraft}
                    onblur={() => submitProjectRename(proj.id)}
                    onkeydown={(e) => {
                      if (e.key === 'Enter') void submitProjectRename(proj.id);
                      if (e.key === 'Escape') renamingProjectId = null;
                    }}
                  />
                {:else}
                  <span class="ag-project-name">{proj.name}</span>
                {/if}
                <div class="ag-menu-anchor">
                  <button
                    type="button"
                    class="icon-btn ag-mini-btn ag-proj-more"
                    aria-label="Project options"
                    onclick={(e) => {
                      e.stopPropagation();
                      activeProjectMenu = activeProjectMenu === proj.id ? null : proj.id;
                    }}
                  >
                    <AgIcon name="more" size={12} />
                  </button>
                  {#if activeProjectMenu === proj.id}
                    <div class="ag-dropdown ag-dropdown-right" role="menu" onclick={(e) => e.stopPropagation()}>
                      <button
                        type="button"
                        onclick={() => {
                          activeProjectMenu = null;
                          projectRenameDraft = proj.name;
                          renamingProjectId = proj.id;
                        }}
                      >
                        <span>{app.t.rename}</span>
                      </button>
                      <button
                        type="button"
                        onclick={() => {
                          activeProjectMenu = null;
                          app.openExportModal('project', null, proj.id, proj.name);
                        }}
                      >
                        <span>{app.t.exportProject}</span>
                      </button>
                      <button
                        type="button"
                        class="danger"
                        onclick={() => handleDeleteProject(proj.id)}
                      >
                        <span>{app.t.delete}</span>
                      </button>
                    </div>
                  {/if}
                </div>
              </div>

              {#each proj.conversations as conv (conv.id)}
                {@const rel = api.formatRelativeTime(conv.updated_at)}
                <button
                  type="button"
                  class="ag-conv-row ag-conv-indented"
                  class:active={app.activeConvId === conv.id}
                  onclick={() => app.openConversation(conv.id)}
                >
                  <span class="ag-conv-title">{conv.title}</span>
                  {#if rel}
                    <span class="ag-conv-time">{rel}</span>
                  {/if}
                </button>
              {/each}
            </div>
          {/each}

          <!-- Conversations Section -->
          <div class="ag-section-header ag-section-conversations">
            <span>{app.t.conversations}</span>
            <button
              type="button"
              class="icon-btn ag-mini-btn"
              title={app.t.importBackups}
              aria-label={app.t.importBackups}
              onclick={() => app.importFiles(false)}
            >
              <AgIcon name="plus" size={13} />
            </button>
          </div>

          {#if app.sidebar.ungrouped_conversations.length === 0 && app.sidebar.projects.length === 0}
            <div class="ag-sidebar-empty">{app.t.noConversationsYet}</div>
          {:else}
            {#each app.sidebar.ungrouped_conversations as conv (conv.id)}
              {@const rel = api.formatRelativeTime(conv.updated_at)}
              <button
                type="button"
                class="ag-conv-row"
                class:active={app.activeConvId === conv.id}
                onclick={() => app.openConversation(conv.id)}
              >
                <span class="ag-conv-title">{conv.title}</span>
                {#if rel}
                  <span class="ag-conv-time">{rel}</span>
                {/if}
              </button>
            {/each}
          {/if}
        </div>

        <!-- Fixed Bottom Settings Row -->
        <div class="ag-sidebar-footer">
          <button
            type="button"
            class="ag-footer-btn"
            onclick={() => (app.settingsModalOpen = true)}
          >
            <AgIcon name="settings" size={15} />
            <span>{app.t.settings}</span>
          </button>
        </div>
      </aside>
    {/if}

    <!-- Main Rounded Content Panel (#050507, inset from right/bottom) -->
    <main class="ag-main-panel">
      {#if !app.activeConvMeta}
        <div class="ag-empty-state">
          <div class="ag-empty-mark">
            <AppMark size={54} opacity={0.22} />
          </div>
          <h1 class="ag-empty-heading">{app.t.emptyStateLine}</h1>
        </div>
      {:else}
        <VirtualTurnList meta={app.activeConvMeta} mode="antigravity" showTurnRail={false} />
      {/if}

      <!-- Repurposed Bottom Find-in-Conversation Box (top selector row, +, Turbo, mic completely removed) -->
      <div class="ag-bottom-bar">
        <div class="ag-find-box">
          <input
            bind:this={findInputEl}
            type="text"
            class="ag-find-input"
            placeholder={app.activeConvMeta ? app.t.findInConversation : app.t.searchAllPlaceholder}
            value={app.findQuery}
            oninput={(e) => {
              const v = (e.currentTarget as HTMLInputElement).value;
              if (app.activeConvMeta) {
                void app.runFind(v);
              } else if (v.trim()) {
                app.searchModalOpen = true;
              }
            }}
            onkeydown={handleFindKeydown}
          />
          <div class="ag-find-footer">
            <div class="ag-find-left">
              {#if app.activeConvMeta?.model_id}
                <span class="ag-model-label">{app.activeConvMeta.model_id}</span>
              {/if}
            </div>
            <div class="ag-find-right">
              {#if app.findQuery.trim()}
                <span class="ag-match-count" aria-live="polite">
                  {app.findResult.total_matches > 0
                    ? `${app.activeMatchIndex + 1} / ${app.findResult.total_matches}`
                    : '0 / 0'}
                </span>
              {/if}
              <button
                type="button"
                class="ag-next-circle"
                aria-label={app.t.nextMatch}
                title={app.t.nextMatch}
                disabled={app.findResult.total_matches === 0}
                onclick={() => app.stepFind(1)}
              >
                <AgIcon name="arrow-right" size={14} />
              </button>
            </div>
          </div>
        </div>
      </div>
    </main>
  </div>
</div>

<style>
  .ag-shell {
    display: flex;
    flex-direction: column;
    width: 100%;
    height: 100%;
    background: var(--bg-shell);
    color: var(--text-secondary);
    padding-top: env(safe-area-inset-top, 0px);
    padding-bottom: env(safe-area-inset-bottom, 0px);
  }

  .ag-topbar {
    height: var(--topbar-height);
    flex-shrink: 0;
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 0 12px;
    background: var(--bg-shell);
  }

  .ag-topbar-left,
  .ag-topbar-right {
    display: flex;
    align-items: center;
    gap: 6px;
  }

  .ag-topbar-center {
    flex: 1;
    min-width: 0;
    display: flex;
    justify-content: center;
    padding: 0 16px;
  }

  .ag-active-title {
    font-size: var(--text-sm);
    color: var(--text-secondary);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .ag-rename-input {
    background: var(--bg-input);
    border: 1px solid var(--border-focus);
    border-radius: var(--radius-sm);
    padding: 3px 8px;
    font-size: var(--text-sm);
    color: var(--text-primary);
    width: 280px;
    max-width: 100%;
  }

  .ag-brand-btn {
    display: inline-flex;
    align-items: center;
    gap: 4px;
    padding: 4px 6px;
    border-radius: var(--radius-sm);
    color: var(--text-primary);
    transition: background var(--transition-fast);
  }

  .ag-brand-btn:hover {
    background: var(--bg-surface-hover);
  }

  .ag-top-icon {
    width: 28px;
    height: 28px;
    border-radius: var(--radius-sm);
    display: inline-flex;
    align-items: center;
    justify-content: center;
    color: var(--icon-primary);
    transition: background var(--transition-fast), color var(--transition-fast);
  }

  .ag-top-icon:hover:not(:disabled) {
    background: var(--bg-surface-hover);
    color: var(--text-primary);
  }

  .ag-top-icon:disabled {
    opacity: 0.32;
    cursor: default;
  }

  .ag-menu-anchor {
    position: relative;
  }

  .ag-dropdown {
    position: absolute;
    top: calc(100% + 4px);
    left: 0;
    min-width: 176px;
    background: var(--bg-modal);
    border: 1px solid var(--border-input);
    border-radius: var(--radius-md);
    padding: 4px;
    z-index: 60;
    display: flex;
    flex-direction: column;
    gap: 2px;
  }

  .ag-dropdown-right {
    left: auto;
    right: 0;
  }

  .ag-dropdown button {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 10px;
    padding: 7px 10px;
    border-radius: var(--radius-sm);
    font-size: var(--text-sm);
    color: var(--text-secondary);
    text-align: left;
  }

  .ag-dropdown button:hover,
  .ag-dropdown button.selected {
    background: var(--bg-surface-row);
    color: var(--text-primary);
  }

  .ag-dropdown button.danger {
    color: var(--danger-color);
  }

  .ag-submenu {
    border-top: 1px solid var(--border-subtle);
    border-bottom: 1px solid var(--border-subtle);
    padding: 4px 0 4px 10px;
    display: flex;
    flex-direction: column;
    gap: 2px;
  }

  .ag-body {
    flex: 1;
    min-height: 0;
    display: flex;
    position: relative;
  }

  .ag-sidebar {
    width: var(--sidebar-width);
    flex-shrink: 0;
    display: flex;
    flex-direction: column;
    background: var(--bg-shell);
    padding: 4px 10px 8px;
    min-height: 0;
  }

  .ag-sidebar-top {
    padding-bottom: 12px;
  }

  .ag-import-pill {
    width: 100%;
    height: var(--row-height-primary);
    display: flex;
    align-items: center;
    gap: 9px;
    padding: 0 11px;
    border-radius: var(--radius-md);
    background: var(--bg-surface-row);
    color: var(--text-primary);
    font-size: var(--text-sm);
    font-weight: var(--font-weight-medium);
    transition: background var(--transition-fast);
  }

  .ag-import-pill:hover {
    background: var(--bg-input-btn);
  }

  .ag-sidebar-scroll {
    flex: 1;
    min-height: 0;
    overflow-y: auto;
    padding-right: 2px;
  }

  .ag-section-header {
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 10px 8px 6px;
    font-size: var(--text-xs);
    color: var(--text-muted);
    font-weight: var(--font-weight-medium);
  }

  .ag-section-conversations {
    margin-top: 8px;
  }

  .ag-section-actions {
    display: flex;
    align-items: center;
    gap: 4px;
  }

  .ag-mini-btn {
    width: 22px;
    height: 22px;
    border-radius: var(--radius-sm);
    display: inline-flex;
    align-items: center;
    justify-content: center;
    color: var(--icon-muted);
  }

  .ag-mini-btn:hover {
    background: var(--bg-surface-hover);
    color: var(--text-primary);
  }

  .ag-inline-create {
    display: flex;
    gap: 4px;
    padding: 4px 6px 8px;
  }

  .ag-inline-create input,
  .ag-inline-rename {
    flex: 1;
    min-width: 0;
    background: var(--bg-input);
    border: 1px solid var(--border-input);
    border-radius: var(--radius-sm);
    padding: 4px 7px;
    font-size: var(--text-xs);
    color: var(--text-primary);
  }

  .ag-inline-create button {
    padding: 4px 8px;
    border-radius: var(--radius-sm);
    background: var(--bg-surface-row);
    font-size: var(--text-xs);
    color: var(--text-primary);
  }

  .ag-project-group {
    margin-bottom: 4px;
  }

  .ag-project-row {
    height: var(--row-height-item);
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 0 8px;
    border-radius: var(--radius-sm);
    color: var(--text-muted);
    font-size: var(--text-sm);
  }

  .ag-project-name {
    flex: 1;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .ag-proj-more {
    opacity: 0;
    transition: opacity var(--transition-fast);
  }

  .ag-project-row:hover .ag-proj-more {
    opacity: 1;
  }

  .ag-conv-row {
    width: 100%;
    height: var(--row-height-item);
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 8px;
    padding: 0 8px;
    border-radius: var(--radius-sm);
    text-align: left;
    font-size: var(--text-sm);
    color: var(--text-secondary);
    transition: background var(--transition-fast), color var(--transition-fast);
  }

  .ag-conv-indented {
    padding-left: 24px;
  }

  .ag-conv-row:hover {
    background: var(--bg-surface-hover);
    color: var(--text-primary);
  }

  .ag-conv-row.active {
    background: var(--bg-surface-row);
    color: var(--text-primary);
  }

  .ag-conv-title {
    flex: 1;
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .ag-conv-time {
    font-size: var(--text-xs);
    color: var(--text-muted);
    flex-shrink: 0;
  }

  .ag-sidebar-empty {
    padding: 12px 8px;
    font-size: var(--text-xs);
    color: var(--text-muted);
  }

  .ag-sidebar-footer {
    padding-top: 8px;
    border-top: 1px solid var(--border-subtle);
  }

  .ag-footer-btn {
    width: 100%;
    height: var(--row-height-item);
    display: flex;
    align-items: center;
    gap: 9px;
    padding: 0 8px;
    border-radius: var(--radius-sm);
    font-size: var(--text-sm);
    color: var(--text-secondary);
  }

  .ag-footer-btn:hover {
    background: var(--bg-surface-hover);
    color: var(--text-primary);
  }

  /* Inset rounded near-black main panel */
  .ag-main-panel {
    flex: 1;
    min-width: 0;
    min-height: 0;
    background: var(--bg-main-panel);
    margin: 0 var(--panel-inset-right) var(--panel-inset-bottom) 0;
    border-radius: var(--panel-radius);
    display: flex;
    flex-direction: column;
    overflow: hidden;
  }

  .ag-empty-state {
    flex: 1;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 18px;
    padding: 24px;
    text-align: center;
  }

  .ag-empty-mark {
    color: var(--text-primary);
  }

  .ag-empty-heading {
    margin: 0;
    font-size: var(--text-welcome);
    font-weight: var(--font-weight-regular);
    letter-spacing: var(--letter-spacing-tight);
    color: var(--text-primary);
  }

  .ag-bottom-bar {
    padding: 10px 24px 20px;
    display: flex;
    justify-content: center;
  }

  .ag-find-box {
    width: 100%;
    max-width: var(--input-max-width);
    background: var(--bg-input);
    border: 1px solid var(--border-input);
    border-radius: var(--radius-lg);
    padding: 12px 14px 10px;
    display: flex;
    flex-direction: column;
    gap: 10px;
  }

  .ag-find-input {
    width: 100%;
    background: transparent;
    border: none;
    outline: none;
    font-size: var(--text-base);
    color: var(--text-primary);
  }

  .ag-find-input::placeholder {
    color: var(--text-placeholder);
  }

  .ag-find-footer {
    display: flex;
    align-items: center;
    justify-content: space-between;
    min-height: 28px;
  }

  .ag-find-left,
  .ag-find-right {
    display: flex;
    align-items: center;
    gap: 10px;
  }

  .ag-model-label {
    font-size: var(--text-xs);
    color: var(--text-muted);
    cursor: default;
  }

  .ag-match-count {
    font-size: var(--text-xs);
    color: var(--text-muted);
    font-variant-numeric: tabular-nums;
  }

  .ag-next-circle {
    width: 28px;
    height: 28px;
    border-radius: var(--radius-pill);
    background: var(--bg-input-btn);
    color: var(--text-primary);
    display: inline-flex;
    align-items: center;
    justify-content: center;
    transition: background var(--transition-fast);
  }

  .ag-next-circle:hover:not(:disabled) {
    background: var(--bg-input-btn-hover);
  }

  .ag-next-circle:disabled {
    opacity: 0.4;
    cursor: default;
  }

  .ag-mobile-backdrop {
    display: none;
  }

  @media (max-width: 767px) {
    .ag-sidebar {
      position: fixed;
      top: var(--topbar-height);
      bottom: 0;
      left: 0;
      z-index: 50;
      border-right: 1px solid var(--border-subtle);
      transform: translateX(-100%);
      transition: transform var(--transition-panel);
    }
    .ag-sidebar.mobile-open {
      transform: translateX(0);
    }
    .ag-mobile-backdrop {
      display: block;
      position: fixed;
      inset: var(--topbar-height) 0 0 0;
      background: var(--bg-backdrop);
      z-index: 40;
    }
    .ag-main-panel {
      margin: 0;
      border-radius: 0;
    }
    .ag-bottom-bar {
      padding: 8px 12px 12px;
    }
  }
</style>
