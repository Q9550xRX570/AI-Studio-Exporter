<script lang="ts">
  import { app } from '../../lib/appState.svelte';
  import * as api from '../../lib/backend';
  import AgIcon from './AgIcon.svelte';

  const isMobile = api.isMobilePlatform();
</script>

{#if app.settingsModalOpen}
  <div
    class="modal-backdrop"
    role="dialog"
    aria-modal="true"
    aria-label={app.t.settings}
    onclick={(e) => {
      if (e.target === e.currentTarget) app.settingsModalOpen = false;
    }}
  >
    <div class="dialog">
      <div class="dialog-header">
        <div class="dialog-title">{app.t.settings}</div>
        <button
          type="button"
          class="icon-btn close-btn"
          aria-label="Close"
          onclick={() => (app.settingsModalOpen = false)}
        >
          <AgIcon name="x" size={15} />
        </button>
      </div>

      <div class="dialog-body">
        <div class="setting-row">
          <div class="setting-label">{app.t.interfaceMode}</div>
          <div class="segmented">
            <button
              type="button"
              class:active={app.mode === 'antigravity'}
              onclick={() => app.setMode('antigravity')}
            >
              Antigravity
            </button>
            <button
              type="button"
              class:active={app.mode === 'ai_studio'}
              onclick={() => app.setMode('ai_studio')}
            >
              AI Studio
            </button>
          </div>
        </div>

        {#if app.mode === 'ai_studio'}
          <div class="setting-row">
            <div class="setting-label">{app.t.theme}</div>
            <div class="segmented">
              <button
                type="button"
                class:active={app.aiStudioTheme === 'dark'}
                onclick={() => app.setAiStudioTheme('dark')}
              >
                {app.t.dark}
              </button>
              <button
                type="button"
                class:active={app.aiStudioTheme === 'light'}
                onclick={() => app.setAiStudioTheme('light')}
              >
                {app.t.light}
              </button>
            </div>
          </div>
        {/if}

        <div class="setting-row">
          <div class="setting-label">{app.t.language}</div>
          <div class="segmented">
            <button
              type="button"
              class:active={app.lang === 'en'}
              onclick={() => app.setLang('en')}
            >
              English (1:1)
            </button>
            <button
              type="button"
              class:active={app.lang === 'tr'}
              onclick={() => app.setLang('tr')}
            >
              Türkçe
            </button>
          </div>
        </div>

        <div class="setting-actions">
          {#if isMobile}
            <button
              type="button"
              class="action-row-btn"
              onclick={() => {
                app.settingsModalOpen = false;
                void app.importFiles(false);
              }}
            >
              <AgIcon name="plus" size={15} />
              <span>{app.t.importBackups}</span>
            </button>
          {:else}
            <button
              type="button"
              class="action-row-btn"
              onclick={() => {
                app.settingsModalOpen = false;
                void app.importFiles(true);
              }}
            >
              <AgIcon name="folder" size={15} />
              <span>{app.t.importFolder}</span>
            </button>
          {/if}
          <button
            type="button"
            class="action-row-btn"
            onclick={() => {
              app.settingsModalOpen = false;
              app.openExportModal('all', null, null, `${app.sidebar.total_conversations} conversations`);
            }}
          >
            <AgIcon name="download" size={15} />
            <span>{app.t.batchExport}</span>
          </button>
        </div>
      </div>
    </div>
  </div>
{/if}

<style>
  .modal-backdrop {
    position: fixed;
    inset: 0;
    background: var(--bg-backdrop);
    display: flex;
    align-items: center;
    justify-content: center;
    padding: max(16px, env(safe-area-inset-top, 0px)) 16px max(16px, env(safe-area-inset-bottom, 0px));
    z-index: 110;
  }

  .dialog {
    width: 100%;
    max-width: 440px;
    max-height: 100%;
    overflow-y: auto;
    background: var(--bg-modal);
    border: 1px solid var(--border-input);
    border-radius: var(--radius-lg);
  }

  .dialog-header {
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 14px 16px;
    border-bottom: 1px solid var(--border-subtle);
  }

  .dialog-title {
    font-size: var(--text-md);
    font-weight: var(--font-weight-medium);
    color: var(--text-primary);
  }

  .close-btn {
    width: 26px;
    height: 26px;
    border-radius: var(--radius-sm);
    display: inline-flex;
    align-items: center;
    justify-content: center;
    color: var(--icon-muted);
  }

  .close-btn:hover {
    background: var(--bg-surface-hover);
    color: var(--text-primary);
  }

  .dialog-body {
    padding: 16px;
    display: flex;
    flex-direction: column;
    gap: 16px;
  }

  .setting-row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
  }

  .setting-label {
    font-size: var(--text-sm);
    color: var(--text-secondary);
  }

  .segmented {
    display: inline-flex;
    border: 1px solid var(--border-input);
    border-radius: var(--radius-md);
    background: var(--bg-input);
    padding: 2px;
    gap: 2px;
  }

  .segmented button {
    padding: 5px 11px;
    border-radius: var(--radius-sm);
    font-size: var(--text-xs);
    color: var(--text-muted);
    transition: background var(--transition-fast), color var(--transition-fast);
  }

  .segmented button.active {
    background: var(--bg-surface-row);
    color: var(--text-primary);
    font-weight: var(--font-weight-medium);
  }

  .setting-actions {
    border-top: 1px solid var(--border-subtle);
    padding-top: 12px;
    display: flex;
    flex-direction: column;
    gap: 6px;
  }

  .action-row-btn {
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 9px 12px;
    border-radius: var(--radius-md);
    border: 1px solid var(--border-subtle);
    font-size: var(--text-sm);
    color: var(--text-secondary);
    transition: background var(--transition-fast), color var(--transition-fast);
  }

  .action-row-btn:hover {
    background: var(--bg-surface-row);
    color: var(--text-primary);
  }
</style>
