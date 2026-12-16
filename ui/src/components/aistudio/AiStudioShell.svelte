<script lang="ts">
  import { app } from '../../lib/appState.svelte';
  import * as api from '../../lib/backend';
  import AppMark from '../shared/AppMark.svelte';
  import VirtualTurnList from '../shared/VirtualTurnList.svelte';

  type ActiveNav = 'history' | 'projects';

  let activeNav = $state<ActiveNav>('history');
  let historyDrawerOpen = $state(false);
  let renamingTitle = $state(false);
  let titleDraft = $state('');
  let moreMenuOpen = $state(false);
  let moveSubmenuOpen = $state(false);
  let toolsExpanded = $state(true);
  let advancedExpanded = $state(true);
  let sysInstrExpanded = $state(false);
  let creatingProject = $state(false);
  let newProjectName = $state('');
  let findInputEl = $state<HTMLInputElement | null>(null);

  let hasRunSettings = $derived.by(() => {
    const m = app.activeConvMeta;
    if (!m) return false;
    return Boolean(m.system_instruction || m.run_settings);
  });

  function closeMenus() {
    moreMenuOpen = false;
    moveSubmenuOpen = false;
  }

  async function saveTitle() {
    if (titleDraft.trim()) {
      await app.renameActiveConversation(titleDraft);
    }
    renamingTitle = false;
  }

  async function handleDeleteConv() {
    if (!app.activeConvId) return;
    moreMenuOpen = false;
    if (window.confirm(app.t.confirmDeleteConv)) {
      await app.deleteConversationById(app.activeConvId);
    }
  }

  async function submitNewProject() {
    if (newProjectName.trim()) {
      await app.createProject(newProjectName);
    }
    newProjectName = '';
    creatingProject = false;
  }

  async function handleDeleteProject(projectId: string) {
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

  let allConversationsFlat = $derived.by(() => {
    const list = [...app.sidebar.ungrouped_conversations];
    for (const p of app.sidebar.projects) {
      list.push(...p.conversations);
    }
    return list;
  });
</script>

<svelte:window onclick={closeMenus} onkeydown={handleGlobalKeys} />

<div class="ais-shell">
  {#if app.mobileSidebarOpen || app.mobileRightPanelOpen}
    <div
      class="ais-mobile-backdrop"
      onclick={() => {
        app.mobileSidebarOpen = false;
        app.mobileRightPanelOpen = false;
      }}
      aria-hidden="true"
    ></div>
  {/if}

  <!-- Left Navigation Sidebar (216px desktop / 56px collapsed / slide-over drawer on Android) -->
  <aside
    class="ais-sidebar"
    class:collapsed={app.sidebarCollapsed}
    class:mobile-open={app.mobileSidebarOpen}
    aria-label="Primary navigation"
  >
    <div class="ais-brand-row">
      <div class="ais-wordmark">
        <AppMark size={18} />
        {#if !app.sidebarCollapsed}
          <span class="ais-wordmark-text">{app.t.appName}</span>
        {/if}
      </div>
      <button
        type="button"
        class="icon-btn ais-icon-btn"
        aria-label="Toggle sidebar"
        onclick={() => {
          if (window.innerWidth < 768) {
            app.mobileSidebarOpen = false;
          } else {
            app.sidebarCollapsed = !app.sidebarCollapsed;
          }
        }}
      >
        <span class="ms-icon">dock_to_right</span>
      </button>
    </div>

    <div class="ais-nav-scroll">
      {#if !app.sidebarCollapsed}
        <div class="ais-group-label">{app.t.libraryGroup}</div>
      {/if}

      <button
        type="button"
        class="ais-nav-row"
        class:selected={activeNav === 'history'}
        onclick={() => {
          activeNav = 'history';
          historyDrawerOpen = !historyDrawerOpen || activeNav !== 'history';
        }}
      >
        <span class="ms-icon">history</span>
        {#if !app.sidebarCollapsed}
          <span>{app.t.history}</span>
        {/if}
      </button>

      <button
        type="button"
        class="ais-nav-row"
        class:selected={activeNav === 'projects'}
        onclick={() => {
          activeNav = 'projects';
          historyDrawerOpen = true;
        }}
      >
        <span class="ms-icon">folder</span>
        {#if !app.sidebarCollapsed}
          <span>{app.t.projects}</span>
        {/if}
      </button>

      {#if !app.sidebarCollapsed}
        <div class="ais-group-label">{app.t.toolsGroup}</div>
      {/if}

      <button
        type="button"
        class="ais-nav-row"
        onclick={() => app.importFiles(false)}
      >
        <span class="ms-icon">upload_file</span>
        {#if !app.sidebarCollapsed}
          <span>{app.t.importBackups}</span>
        {/if}
      </button>

      <button
        type="button"
        class="ais-nav-row"
        onclick={() =>
          app.openExportModal('all', null, null, `${app.sidebar.total_conversations} conversations`)}
      >
        <span class="ms-icon">download</span>
        {#if !app.sidebarCollapsed}
          <span>{app.t.batchExport}</span>
        {/if}
      </button>

      <!-- Inline History / Projects list inside sidebar when expanded -->
      {#if !app.sidebarCollapsed}
        <div class="ais-list-panel">
          {#if activeNav === 'history'}
            {#if allConversationsFlat.length === 0}
              <div class="ais-list-empty">{app.t.noConversationsYet}</div>
            {:else}
              {#each allConversationsFlat as conv (conv.id)}
                <button
                  type="button"
                  class="ais-conv-item"
                  class:active={app.activeConvId === conv.id}
                  onclick={() => app.openConversation(conv.id)}
                >
                  <span class="ais-conv-title">{conv.title}</span>
                </button>
              {/each}
            {/if}
          {:else}
            <div class="ais-proj-toolbar">
              <button
                type="button"
                class="ais-small-action"
                onclick={() => {
                  creatingProject = !creatingProject;
                  newProjectName = '';
                }}
              >
                <span class="ms-icon">add</span>
                <span>{app.t.newProject}</span>
              </button>
            </div>
            {#if creatingProject}
              <div class="ais-inline-create">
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
              <div class="ais-proj-block">
                <div class="ais-proj-header">
                  <span class="ms-icon ais-proj-icon">folder</span>
                  <span class="ais-proj-name">{proj.name}</span>
                  <button
                    type="button"
                    class="icon-btn ais-proj-btn"
                    title={app.t.exportProject}
                    onclick={() => app.openExportModal('project', null, proj.id, proj.name)}
                  >
                    <span class="ms-icon">download</span>
                  </button>
                  <button
                    type="button"
                    class="icon-btn ais-proj-btn"
                    title={app.t.delete}
                    onclick={() => handleDeleteProject(proj.id)}
                  >
                    <span class="ms-icon">delete</span>
                  </button>
                </div>
                {#each proj.conversations as conv (conv.id)}
                  <button
                    type="button"
                    class="ais-conv-item ais-conv-nested"
                    class:active={app.activeConvId === conv.id}
                    onclick={() => app.openConversation(conv.id)}
                  >
                    <span class="ais-conv-title">{conv.title}</span>
                  </button>
                {/each}
              </div>
            {/each}
          {/if}
        </div>
      {/if}
    </div>

    <!-- Bottom Icon Row: ONLY Search + Settings (promo card, account row, PRO badge removed) -->
    <div class="ais-sidebar-bottom">
      <button
        type="button"
        class="icon-btn ais-icon-btn"
        title={app.t.searchAllPlaceholder}
        aria-label={app.t.searchAllPlaceholder}
        onclick={() => (app.searchModalOpen = true)}
      >
        <span class="ms-icon">search</span>
      </button>
      <button
        type="button"
        class="icon-btn ais-icon-btn"
        title={app.t.settings}
        aria-label={app.t.settings}
        onclick={() => (app.settingsModalOpen = true)}
      >
        <span class="ms-icon">settings</span>
      </button>
    </div>
  </aside>

  <!-- Main Conversation Area -->
  <div class="ais-center">
    <header class="ais-topbar">
      <div class="ais-topbar-left">
        <button
          type="button"
          class="icon-btn ais-icon-btn ais-mobile-only"
          aria-label="Open sidebar"
          onclick={() => (app.mobileSidebarOpen = true)}
        >
          <span class="ms-icon">menu</span>
        </button>

        {#if app.activeConvMeta}
          {#if renamingTitle}
            <input
              class="ais-title-input"
              bind:value={titleDraft}
              onblur={saveTitle}
              onkeydown={(e) => {
                if (e.key === 'Enter') void saveTitle();
                if (e.key === 'Escape') renamingTitle = false;
              }}
            />
          {:else}
            <span class="ais-conv-heading">{app.activeConvMeta.title}</span>
            <button
              type="button"
              class="icon-btn ais-icon-btn ais-pencil"
              title={app.t.rename}
              aria-label={app.t.rename}
              onclick={() => {
                titleDraft = app.activeConvMeta?.title ?? '';
                renamingTitle = true;
              }}
            >
              <span class="ms-icon">edit</span>
            </button>
          {/if}

          {#if app.activeConvMeta.total_tokens !== null}
            <span class="ais-token-count">
              {app.activeConvMeta.total_tokens.toLocaleString()} {app.t.tokensUnit}
            </span>
          {/if}
        {:else}
          <span class="ais-conv-heading ais-muted-title">{app.t.appName}</span>
        {/if}
      </div>

      <div class="ais-topbar-right">
        {#if app.activeConvMeta}
          <button
            type="button"
            class="icon-btn ais-icon-btn"
            title={app.t.exportConversation}
            aria-label={app.t.exportConversation}
            onclick={() =>
              app.openExportModal(
                'single',
                app.activeConvMeta!.id,
                null,
                app.activeConvMeta!.title,
              )}
          >
            <span class="ms-icon">share</span>
          </button>

          {#if hasRunSettings && !app.rightPanelOpen}
            <button
              type="button"
              class="icon-btn ais-icon-btn"
              title={app.t.runSettings}
              aria-label={app.t.runSettings}
              onclick={() => (app.rightPanelOpen = true)}
            >
              <span class="ms-icon">tune</span>
            </button>
          {/if}

          {#if hasRunSettings}
            <button
              type="button"
              class="icon-btn ais-icon-btn ais-mobile-only"
              title={app.t.runSettings}
              aria-label={app.t.runSettings}
              onclick={() => (app.mobileRightPanelOpen = !app.mobileRightPanelOpen)}
            >
              <span class="ms-icon">tune</span>
            </button>
          {/if}

          <div class="ais-menu-anchor">
            <button
              type="button"
              class="icon-btn ais-icon-btn"
              aria-label="More options"
              onclick={(e) => {
                e.stopPropagation();
                moreMenuOpen = !moreMenuOpen;
                moveSubmenuOpen = false;
              }}
            >
              <span class="ms-icon">more_vert</span>
            </button>
            {#if moreMenuOpen}
              <div class="ais-dropdown" role="menu" onclick={(e) => e.stopPropagation()}>
                <button type="button" onclick={() => (moveSubmenuOpen = !moveSubmenuOpen)}>
                  <span>{app.t.moveToProject}</span>
                  <span class="ms-icon">chevron_right</span>
                </button>
                {#if moveSubmenuOpen}
                  <div class="ais-submenu">
                    {#if app.activeConvMeta.project_id}
                      <button
                        type="button"
                        onclick={() => {
                          moreMenuOpen = false;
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
                          moreMenuOpen = false;
                          void app.moveConversationToProject(app.activeConvMeta!.id, proj.id);
                        }}
                      >
                        {proj.name}
                      </button>
                    {/each}
                  </div>
                {/if}
                <button type="button" class="danger" onclick={handleDeleteConv}>
                  <span>{app.t.delete}</span>
                </button>
              </div>
            {/if}
          </div>
        {/if}
      </div>
    </header>

    {#if !app.activeConvMeta}
      <div class="ais-empty-state">
        <AppMark size={40} opacity={0.35} />
        <p class="ais-empty-title">{app.t.emptyStateLine}</p>
        <p class="ais-empty-sub">{app.t.emptyStateHint}</p>
      </div>
    {:else}
      <VirtualTurnList meta={app.activeConvMeta} mode="ai_studio" showTurnRail={true} />
    {/if}

    <!-- Repurposed Prompt Box -> Find in Conversation (disclaimer, +, tools chips, mic removed) -->
    <div class="ais-bottom-wrap">
      <div class="ais-find-box">
        <input
          bind:this={findInputEl}
          type="text"
          class="ais-find-input"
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
        <div class="ais-find-controls">
          <span class="ais-match-count" aria-live="polite">
            {#if app.findQuery.trim()}
              {app.findResult.total_matches > 0
                ? `${app.activeMatchIndex + 1} / ${app.findResult.total_matches}`
                : '0 / 0'}
            {/if}
          </span>
          <div class="ais-find-nav">
            <button
              type="button"
              class="ais-find-btn"
              disabled={app.findResult.total_matches === 0}
              aria-label={app.t.prevMatch}
              title={app.t.prevMatch}
              onclick={() => app.stepFind(-1)}
            >
              <span class="ms-icon">keyboard_arrow_up</span>
            </button>
            <button
              type="button"
              class="ais-find-btn ais-find-btn-primary"
              disabled={app.findResult.total_matches === 0}
              aria-label={app.t.nextMatch}
              title={app.t.nextMatch}
              onclick={() => app.stepFind(1)}
            >
              <span>{app.t.nextMatch}</span>
              <span class="ms-icon">keyboard_arrow_down</span>
            </button>
          </div>
        </div>
      </div>
    </div>
  </div>

  <!-- Right Panel: Read-only Run settings record (hidden completely if export has no run settings) -->
  {#if hasRunSettings && (app.rightPanelOpen || app.mobileRightPanelOpen)}
    {@const rs = app.activeConvMeta?.run_settings}
    {@const si = app.activeConvMeta?.system_instruction}
    <aside
      class="ais-right-panel"
      class:mobile-open={app.mobileRightPanelOpen}
      aria-label={app.t.runSettings}
      aria-readonly="true"
    >
      <div class="ais-right-header">
        <span class="ais-right-title">{app.t.runSettings}</span>
        <button
          type="button"
          class="icon-btn ais-icon-btn"
          aria-label="Close run settings"
          onclick={() => {
            app.rightPanelOpen = false;
            app.mobileRightPanelOpen = false;
          }}
        >
          <span class="ms-icon">close</span>
        </button>
      </div>

      <div class="ais-right-scroll">
        {#if rs?.model}
          <div class="ais-ro-card" aria-readonly="true">
            <div class="ais-ro-card-title">{rs.model}</div>
          </div>
        {/if}

        {#if si}
          <div class="ais-ro-card" aria-readonly="true">
            <div class="ais-ro-card-title">{app.t.systemInstructions}</div>
            <div class="ais-ro-si" class:clamped={!sysInstrExpanded && si.length > 180}>
              {si}
            </div>
            {#if si.length > 180}
              <button
                type="button"
                class="ais-expand-si"
                onclick={() => (sysInstrExpanded = !sysInstrExpanded)}
              >
                {sysInstrExpanded ? app.t.collapse : app.t.expandAll}
              </button>
            {/if}
          </div>
        {/if}

        {#if rs?.temperature !== null && rs?.temperature !== undefined}
          <div class="ais-ro-section" aria-readonly="true">
            <div class="ais-ro-label">{app.t.temperature}</div>
            <div class="ais-ro-slider-row">
              <div class="ais-ro-track">
                <div
                  class="ais-ro-fill"
                  style:width={`${Math.min(100, Math.max(0, (rs.temperature / 2) * 100))}%`}
                ></div>
                <div
                  class="ais-ro-thumb"
                  style:left={`${Math.min(100, Math.max(0, (rs.temperature / 2) * 100))}%`}
                ></div>
              </div>
              <div class="ais-ro-numbox">{rs.temperature}</div>
            </div>
          </div>
        {/if}

        {#if rs?.thinking_level}
          <div class="ais-ro-section" aria-readonly="true">
            <div class="ais-ro-label">{app.t.thinkingLevel}</div>
            <div class="ais-ro-select">{rs.thinking_level}</div>
          </div>
        {/if}

        {#if rs && rs.tools.length > 0}
          <div class="ais-ro-divider"></div>
          <button
            type="button"
            class="ais-collapse-header"
            aria-expanded={toolsExpanded}
            onclick={() => (toolsExpanded = !toolsExpanded)}
          >
            <span>{app.t.tools}</span>
            <span class="ms-icon">{toolsExpanded ? 'keyboard_arrow_up' : 'keyboard_arrow_down'}</span>
          </button>

          {#if toolsExpanded}
            <div class="ais-tools-list" aria-readonly="true">
              {#each rs.tools as tool}
                <div class="ais-tool-row">
                  <div class="ais-tool-text">
                    <span class="ais-tool-label">{tool.label}</span>
                    {#if tool.enabled && tool.source_label}
                      <span class="ais-tool-source">Source: {tool.source_label}</span>
                    {/if}
                  </div>
                  <div
                    class="ais-ro-switch"
                    class:on={tool.enabled}
                    role="switch"
                    aria-checked={tool.enabled}
                    aria-readonly="true"
                  >
                    <div class="ais-ro-knob"></div>
                  </div>
                </div>
              {/each}
            </div>
          {/if}
        {/if}

        {#if rs && (rs.media_resolution || rs.top_p !== null || rs.max_output_tokens !== null || rs.safety_settings.length > 0)}
          <div class="ais-ro-divider"></div>
          <button
            type="button"
            class="ais-collapse-header"
            aria-expanded={advancedExpanded}
            onclick={() => (advancedExpanded = !advancedExpanded)}
          >
            <span>{app.t.advancedSettings}</span>
            <span class="ms-icon">
              {advancedExpanded ? 'keyboard_arrow_up' : 'keyboard_arrow_down'}
            </span>
          </button>

          {#if advancedExpanded}
            <div class="ais-adv-list" aria-readonly="true">
              {#if rs.media_resolution}
                <div class="ais-ro-section">
                  <div class="ais-ro-label">{app.t.mediaResolution}</div>
                  <div class="ais-ro-select">{rs.media_resolution}</div>
                </div>
              {/if}
              {#if rs.top_p !== null}
                <div class="ais-ro-kv">
                  <span>{app.t.topP}</span>
                  <span>{rs.top_p}</span>
                </div>
              {/if}
              {#if rs.max_output_tokens !== null}
                <div class="ais-ro-kv">
                  <span>{app.t.maxOutputTokens}</span>
                  <span>{rs.max_output_tokens}</span>
                </div>
              {/if}
              {#if rs.safety_settings.length > 0}
                <div class="ais-ro-section">
                  <div class="ais-ro-label">{app.t.safetySettings}</div>
                  {#each rs.safety_settings as ss}
                    <div class="ais-ro-kv">
                      <span>{ss.category}</span>
                      <span>{ss.threshold}</span>
                    </div>
                  {/each}
                </div>
              {/if}
            </div>
          {/if}
        {/if}
      </div>
    </aside>
  {/if}
</div>

<style>
  .ais-shell {
    display: flex;
    width: 100%;
    height: 100%;
    background: var(--bg-shell);
    color: var(--text-body);
    padding-top: env(safe-area-inset-top, 0px);
    padding-bottom: env(safe-area-inset-bottom, 0px);
  }

  .ais-sidebar {
    width: var(--sidebar-width);
    flex-shrink: 0;
    background: var(--bg-shell);
    border-right: 1px solid var(--border-subtle);
    display: flex;
    flex-direction: column;
    min-height: 0;
    transition: width var(--transition-panel);
  }

  .ais-sidebar.collapsed {
    width: var(--sidebar-collapsed-width);
  }

  .ais-brand-row {
    height: var(--topbar-height);
    flex-shrink: 0;
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 0 10px 0 14px;
  }

  .ais-sidebar.collapsed .ais-brand-row {
    padding: 0;
    justify-content: center;
  }

  .ais-sidebar.collapsed .ais-wordmark {
    display: none;
  }

  .ais-wordmark {
    display: flex;
    align-items: center;
    gap: 8px;
    color: var(--text-primary);
    min-width: 0;
  }

  .ais-wordmark-text {
    font-size: var(--text-md);
    font-weight: var(--font-weight-medium);
    letter-spacing: -0.01em;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .ais-icon-btn {
    width: 30px;
    height: 30px;
    border-radius: var(--radius-sm);
    display: inline-flex;
    align-items: center;
    justify-content: center;
    color: var(--icon-muted);
    transition: background var(--transition-fast), color var(--transition-fast);
  }

  .ais-icon-btn:hover {
    background: var(--bg-surface-hover);
    color: var(--text-primary);
  }

  .ais-nav-scroll {
    flex: 1;
    min-height: 0;
    overflow-y: auto;
    padding: 6px 8px;
    display: flex;
    flex-direction: column;
    gap: 2px;
  }

  .ais-group-label {
    font-size: 10px;
    letter-spacing: var(--letter-spacing-group);
    color: var(--text-muted);
    padding: 12px 10px 6px;
    font-weight: var(--font-weight-medium);
  }

  .ais-nav-row {
    width: 100%;
    height: 34px;
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 0 10px;
    border-radius: var(--radius-md);
    font-size: var(--text-sm);
    color: var(--text-secondary);
    text-align: left;
    transition: background var(--transition-fast), color var(--transition-fast);
  }

  .ais-sidebar.collapsed .ais-nav-row {
    justify-content: center;
    padding: 0;
  }

  .ais-nav-row:hover {
    background: var(--bg-surface-hover);
    color: var(--text-primary);
  }

  .ais-nav-row.selected {
    background: var(--bg-surface-row);
    color: var(--text-primary);
    font-weight: var(--font-weight-medium);
  }

  .ais-list-panel {
    margin-top: 10px;
    padding-top: 8px;
    border-top: 1px solid var(--border-subtle);
    display: flex;
    flex-direction: column;
    gap: 2px;
  }

  .ais-list-empty {
    padding: 10px;
    font-size: var(--text-xs);
    color: var(--text-muted);
  }

  .ais-conv-item {
    width: 100%;
    height: 30px;
    display: flex;
    align-items: center;
    padding: 0 10px;
    border-radius: var(--radius-sm);
    font-size: var(--text-xs);
    color: var(--text-secondary);
    text-align: left;
  }

  .ais-conv-nested {
    padding-left: 24px;
  }

  .ais-conv-item:hover {
    background: var(--bg-surface-hover);
    color: var(--text-primary);
  }

  .ais-conv-item.active {
    background: var(--bg-surface-row);
    color: var(--text-primary);
  }

  .ais-conv-title {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .ais-proj-toolbar {
    padding: 2px 4px 6px;
  }

  .ais-small-action {
    display: inline-flex;
    align-items: center;
    gap: 4px;
    padding: 4px 8px;
    border-radius: var(--radius-sm);
    font-size: var(--text-xs);
    color: var(--text-secondary);
  }

  .ais-small-action:hover {
    background: var(--bg-surface-hover);
    color: var(--text-primary);
  }

  .ais-small-action .ms-icon {
    font-size: 15px;
  }

  .ais-inline-create {
    display: flex;
    gap: 4px;
    padding: 0 4px 8px;
  }

  .ais-inline-create input {
    flex: 1;
    min-width: 0;
    background: var(--bg-input);
    border: 1px solid var(--border-input);
    border-radius: var(--radius-sm);
    padding: 4px 6px;
    font-size: var(--text-xs);
    color: var(--text-primary);
  }

  .ais-inline-create button {
    padding: 4px 8px;
    border-radius: var(--radius-sm);
    background: var(--bg-surface-row);
    font-size: var(--text-xs);
    color: var(--text-primary);
  }

  .ais-proj-header {
    display: flex;
    align-items: center;
    gap: 6px;
    height: 28px;
    padding: 0 8px;
    color: var(--text-muted);
    font-size: var(--text-xs);
  }

  .ais-proj-icon {
    font-size: 15px;
  }

  .ais-proj-name {
    flex: 1;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .ais-proj-btn {
    width: 22px;
    height: 22px;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    color: var(--icon-muted);
    opacity: 0;
  }

  .ais-proj-header:hover .ais-proj-btn {
    opacity: 1;
  }

  .ais-proj-btn .ms-icon {
    font-size: 14px;
  }

  .ais-sidebar-bottom {
    padding: 8px 10px;
    border-top: 1px solid var(--border-subtle);
    display: flex;
    align-items: center;
    gap: 4px;
  }

  .ais-sidebar.collapsed .ais-sidebar-bottom {
    flex-direction: column;
    padding: 8px 0;
  }

  /* Center Pane */
  .ais-center {
    flex: 1;
    min-width: 0;
    min-height: 0;
    background: var(--bg-main-panel);
    display: flex;
    flex-direction: column;
  }

  .ais-topbar {
    height: var(--topbar-height);
    flex-shrink: 0;
    border-bottom: 1px solid var(--border-subtle);
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 0 16px;
    gap: 12px;
  }

  .ais-topbar-left,
  .ais-topbar-right {
    display: flex;
    align-items: center;
    gap: 6px;
    min-width: 0;
  }

  .ais-conv-heading {
    font-size: var(--text-md);
    font-weight: var(--font-weight-regular);
    color: var(--text-primary);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .ais-muted-title {
    color: var(--text-muted);
  }

  .ais-pencil .ms-icon {
    font-size: 16px;
  }

  .ais-title-input {
    background: var(--bg-input);
    border: 1px solid var(--border-focus);
    border-radius: var(--radius-sm);
    padding: 4px 8px;
    font-size: var(--text-md);
    color: var(--text-primary);
    width: 280px;
    max-width: 100%;
  }

  .ais-token-count {
    margin-left: 8px;
    font-size: var(--text-xs);
    color: var(--text-muted);
    white-space: nowrap;
  }

  .ais-menu-anchor {
    position: relative;
  }

  .ais-dropdown {
    position: absolute;
    top: calc(100% + 4px);
    right: 0;
    min-width: 180px;
    background: var(--bg-modal);
    border: 1px solid var(--border-input);
    border-radius: var(--radius-md);
    padding: 4px;
    z-index: 60;
    display: flex;
    flex-direction: column;
    gap: 2px;
  }

  .ais-dropdown button {
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 7px 10px;
    border-radius: var(--radius-sm);
    font-size: var(--text-sm);
    color: var(--text-secondary);
    text-align: left;
  }

  .ais-dropdown button:hover {
    background: var(--bg-surface-row);
    color: var(--text-primary);
  }

  .ais-dropdown button.danger {
    color: var(--danger-color);
  }

  .ais-submenu {
    padding: 4px 0 4px 10px;
    border-top: 1px solid var(--border-subtle);
    border-bottom: 1px solid var(--border-subtle);
    display: flex;
    flex-direction: column;
    gap: 2px;
  }

  .ais-empty-state {
    flex: 1;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 10px;
    padding: 24px;
    text-align: center;
    color: var(--text-primary);
  }

  .ais-empty-title {
    margin: 6px 0 0;
    font-size: 18px;
    font-weight: var(--font-weight-regular);
    color: var(--text-primary);
  }

  .ais-empty-sub {
    margin: 0;
    font-size: var(--text-sm);
    color: var(--text-muted);
    max-width: 440px;
  }

  .ais-bottom-wrap {
    padding: 8px 28px 18px;
    display: flex;
    justify-content: center;
  }

  .ais-find-box {
    width: 100%;
    max-width: var(--stream-max-width);
    min-height: var(--prompt-box-min-height);
    background: var(--bg-input);
    border: 1px solid var(--border-subtle);
    border-radius: var(--radius-lg);
    padding: 14px 16px 10px;
    display: flex;
    flex-direction: column;
    justify-content: space-between;
    gap: 10px;
  }

  .ais-find-input {
    width: 100%;
    background: transparent;
    border: none;
    outline: none;
    font-size: var(--text-base);
    color: var(--text-primary);
  }

  .ais-find-input::placeholder {
    color: var(--text-placeholder);
  }

  .ais-find-controls {
    display: flex;
    align-items: center;
    justify-content: space-between;
  }

  .ais-match-count {
    font-size: var(--text-xs);
    color: var(--text-muted);
    font-variant-numeric: tabular-nums;
  }

  .ais-find-nav {
    display: flex;
    align-items: center;
    gap: 6px;
  }

  .ais-find-btn {
    height: 30px;
    padding: 0 8px;
    border-radius: var(--radius-md);
    background: var(--bg-surface-row);
    color: var(--text-secondary);
    display: inline-flex;
    align-items: center;
    gap: 4px;
    font-size: var(--text-xs);
    transition: background var(--transition-fast), color var(--transition-fast);
  }

  .ais-find-btn:hover:not(:disabled) {
    background: var(--bg-input-btn-hover);
    color: var(--text-primary);
  }

  .ais-find-btn:disabled {
    opacity: 0.4;
    cursor: default;
  }

  .ais-find-btn-primary {
    padding: 0 12px;
    background: var(--bg-input-btn);
    color: var(--text-primary);
  }

  /* Right Panel: Read-only Run settings record */
  .ais-right-panel {
    width: var(--right-panel-width);
    flex-shrink: 0;
    background: var(--bg-right-panel);
    border-left: 1px solid var(--border-subtle);
    display: flex;
    flex-direction: column;
    min-height: 0;
  }

  .ais-right-header {
    height: var(--topbar-height);
    flex-shrink: 0;
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 0 12px 0 16px;
  }

  .ais-right-title {
    font-size: var(--text-sm);
    font-weight: var(--font-weight-medium);
    color: var(--text-primary);
  }

  .ais-right-scroll {
    flex: 1;
    overflow-y: auto;
    padding: 4px 16px 20px;
    display: flex;
    flex-direction: column;
    gap: 12px;
  }

  .ais-ro-card {
    background: var(--bg-card);
    border: 1px solid var(--border-card);
    border-radius: var(--radius-md);
    padding: 12px;
    cursor: default;
  }

  .ais-ro-card-title {
    font-size: var(--text-sm);
    font-weight: var(--font-weight-medium);
    color: var(--text-primary);
    word-break: break-word;
  }

  .ais-ro-si {
    margin-top: 6px;
    font-size: var(--text-xs);
    color: var(--text-muted);
    white-space: pre-wrap;
    line-height: 1.5;
  }

  .ais-ro-si.clamped {
    display: -webkit-box;
    -webkit-line-clamp: 4;
    -webkit-box-orient: vertical;
    overflow: hidden;
  }

  .ais-expand-si {
    margin-top: 6px;
    font-size: var(--text-xs);
    color: var(--accent-primary);
  }

  .ais-ro-section {
    display: flex;
    flex-direction: column;
    gap: 8px;
    cursor: default;
  }

  .ais-ro-label {
    font-size: var(--text-xs);
    color: var(--text-secondary);
  }

  .ais-ro-slider-row {
    display: flex;
    align-items: center;
    gap: 10px;
  }

  .ais-ro-track {
    position: relative;
    flex: 1;
    height: 3px;
    border-radius: var(--radius-pill);
    background: var(--slider-track-bg);
  }

  .ais-ro-fill {
    position: absolute;
    left: 0;
    top: 0;
    bottom: 0;
    background: var(--slider-track);
    border-radius: var(--radius-pill);
  }

  .ais-ro-thumb {
    position: absolute;
    top: 50%;
    width: 12px;
    height: 12px;
    border-radius: 50%;
    background: var(--slider-track);
    transform: translate(-50%, -50%);
  }

  .ais-ro-numbox {
    min-width: 36px;
    padding: 4px 8px;
    border-radius: var(--radius-sm);
    border: 1px solid var(--border-card);
    background: var(--bg-card);
    text-align: center;
    font-size: var(--text-xs);
    color: var(--text-primary);
    font-variant-numeric: tabular-nums;
  }

  .ais-ro-select {
    padding: 8px 10px;
    border-radius: var(--radius-md);
    border: 1px solid var(--border-card);
    background: var(--bg-card);
    font-size: var(--text-sm);
    color: var(--text-primary);
    cursor: default;
  }

  .ais-ro-divider {
    height: 1px;
    background: var(--border-subtle);
    margin: 4px 0;
  }

  .ais-collapse-header {
    display: flex;
    align-items: center;
    justify-content: space-between;
    font-size: var(--text-xs);
    color: var(--text-muted);
    padding: 2px 0;
  }

  .ais-collapse-header .ms-icon {
    font-size: 16px;
  }

  .ais-tools-list,
  .ais-adv-list {
    display: flex;
    flex-direction: column;
    gap: 12px;
  }

  .ais-tool-row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 10px;
    cursor: default;
  }

  .ais-tool-text {
    display: flex;
    flex-direction: column;
    gap: 2px;
    min-width: 0;
  }

  .ais-tool-label {
    font-size: var(--text-sm);
    color: var(--text-secondary);
  }

  .ais-tool-source {
    font-size: var(--text-xs);
    color: var(--text-muted);
  }

  .ais-ro-switch {
    width: 34px;
    height: 18px;
    border-radius: var(--radius-pill);
    background: var(--toggle-off-bg);
    padding: 2px;
    flex-shrink: 0;
    display: flex;
    align-items: center;
    cursor: default;
  }

  .ais-ro-switch.on {
    background: var(--toggle-on-bg);
    justify-content: flex-end;
  }

  .ais-ro-knob {
    width: 14px;
    height: 14px;
    border-radius: 50%;
    background: var(--toggle-off-knob);
  }

  .ais-ro-switch.on .ais-ro-knob {
    background: var(--toggle-on-knob);
  }

  .ais-ro-kv {
    display: flex;
    align-items: center;
    justify-content: space-between;
    font-size: var(--text-xs);
    color: var(--text-secondary);
    cursor: default;
  }

  .ais-ro-kv span:last-child {
    color: var(--text-muted);
  }

  .ais-mobile-only {
    display: none;
  }

  .ais-mobile-backdrop {
    display: none;
  }

  @media (max-width: 767px) {
    .ais-mobile-only {
      display: inline-flex;
    }
    .ais-mobile-backdrop {
      display: block;
      position: fixed;
      inset: 0;
      background: var(--bg-backdrop);
      z-index: 40;
    }
    .ais-sidebar {
      position: fixed;
      top: 0;
      bottom: 0;
      left: 0;
      z-index: 50;
      width: 260px;
      transform: translateX(-100%);
      transition: transform var(--transition-panel);
    }
    .ais-sidebar.mobile-open {
      transform: translateX(0);
    }
    .ais-right-panel {
      position: fixed;
      top: 0;
      bottom: 0;
      right: 0;
      z-index: 50;
      width: min(300px, 86vw);
      transform: translateX(100%);
      transition: transform var(--transition-panel);
    }
    .ais-right-panel.mobile-open {
      transform: translateX(0);
    }
    .ais-bottom-wrap {
      padding: 8px 12px 12px;
    }
  }
</style>
