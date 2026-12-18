<script lang="ts">
  import { app } from '../../lib/appState.svelte';
  import * as api from '../../lib/backend';
  import { formatMessage } from '../../lib/i18n';
  import type {
    ExportFormat,
    ExportLanguage,
    ExportOptions,
    ExportRoleFilter,
    ExportTheme,
    JsonExportVariant,
  } from '../../lib/types';
  import AgIcon from './AgIcon.svelte';

  const FORMAT_LIST: { id: ExportFormat; ext: string }[] = [
    { id: 'html', ext: '.html' },
    { id: 'pdf', ext: '.pdf' },
    { id: 'markdown', ext: '.md' },
    { id: 'txt', ext: '.txt' },
    { id: 'json', ext: '.json' },
    { id: 'docx', ext: '.docx' },
    { id: 'jsonl', ext: '.jsonl' },
    { id: 'csv', ext: '.csv' },
  ];

  const isMobile = api.isMobilePlatform();
  let format = $state<ExportFormat>('html');
  let theme = $state<ExportTheme>('ai_studio_dark');
  let outputLang = $state<ExportLanguage>('en');
  let roleFilter = $state<ExportRoleFilter>('all');
  let turnStartInput = $state('');
  let turnEndInput = $state('');
  let includeThoughts = $state(true);
  let includeRunSettings = $state(true);
  let includeMetadata = $state(true);
  let jsonVariant = $state<JsonExportVariant>('normalized_pretty');
  let asZip = $state(isMobile);
  let busy = $state(false);

  let maxTurnCount = $derived.by(() => {
    if (app.exportModal.mode !== 'single') return null;
    if (app.activeConvMeta && app.activeConvMeta.id === app.exportModal.convId) {
      return app.activeConvMeta.turn_count;
    }
    return null;
  });

  let hasTargets = $derived.by(() => {
    if (app.exportModal.mode === 'single') return Boolean(app.exportModal.convId);
    if (app.exportModal.mode === 'project') {
      const proj = app.sidebar.projects.find((p) => p.id === app.exportModal.projectId);
      return (proj?.conversations.length ?? 0) > 0;
    }
    return app.sidebar.total_conversations > 0;
  });

  $effect(() => {
    if (app.exportModal.open) {
      const prefs = app.exportPrefs;
      format = prefs.format;
      includeThoughts = prefs.include_thoughts;
      includeRunSettings = prefs.include_run_settings;
      includeMetadata = prefs.include_timestamps_and_tokens;
      jsonVariant = prefs.json_variant;
      outputLang = prefs.language ?? app.lang;
      roleFilter = 'all';
      turnStartInput = '';
      turnEndInput = '';
      theme =
        app.mode === 'antigravity'
          ? 'antigravity_dark'
          : app.aiStudioTheme === 'light'
            ? 'ai_studio_light'
            : 'ai_studio_dark';
      if (isMobile && app.exportModal.mode !== 'single') {
        asZip = true;
      }
    }
  });

  function parseOptionalTurn(raw: string): number | null {
    const trimmed = raw.trim();
    if (!trimmed) return null;
    const n = Number.parseInt(trimmed, 10);
    if (!Number.isFinite(n) || n < 1) return null;
    return n;
  }

  async function runExport() {
    busy = true;
    try {
      await app.saveExportPrefs({
        format,
        include_thoughts: includeThoughts,
        include_run_settings: includeRunSettings,
        include_timestamps_and_tokens: includeMetadata,
        json_variant: jsonVariant,
        language: outputLang,
      });

      const isSingle = app.exportModal.mode === 'single';
      const options: ExportOptions = {
        format,
        theme,
        include_thoughts: includeThoughts,
        include_run_settings: includeRunSettings,
        include_timestamps_and_tokens: includeMetadata,
        json_variant: jsonVariant,
        language: outputLang,
        role_filter: isSingle ? roleFilter : 'all',
        turn_start: isSingle ? parseOptionalTurn(turnStartInput) : null,
        turn_end: isSingle ? parseOptionalTurn(turnEndInput) : null,
      };

      if (isSingle && app.exportModal.convId) {
        const safeStem =
          app.exportModal.title.replace(/[^\p{L}\p{N}_-]+/gu, '_').slice(0, 64) || 'conversation';
        const out = await app.runSingleExport(app.exportModal.convId, safeStem, options);
        if (out) {
          app.exportModal.open = false;
        }
      } else {
        const res = await app.runBatchExport(app.exportModal.projectId, asZip, options);
        if (res) {
          app.exportModal.open = false;
        }
      }
    } finally {
      busy = false;
    }
  }
</script>

{#if app.exportModal.open}
  <div
    class="modal-backdrop"
    role="dialog"
    aria-modal="true"
    aria-label={app.t.exportConversation}
    onclick={(e) => {
      if (e.target === e.currentTarget) app.exportModal.open = false;
    }}
  >
    <div class="dialog">
      <div class="dialog-header">
        <div class="dialog-title">
          {app.exportModal.mode === 'single'
            ? app.t.exportConversation
            : app.exportModal.mode === 'project'
              ? app.t.exportProject
              : app.t.batchExport}
        </div>
        <button
          type="button"
          class="icon-btn close-btn"
          aria-label={app.t.close}
          onclick={() => (app.exportModal.open = false)}
        >
          <AgIcon name="x" size={15} />
        </button>
      </div>

      <div class="dialog-body">
        {#if app.exportModal.title}
          <div class="target-label">{app.exportModal.title}</div>
        {/if}

        <div class="field-group">
          <div class="field-label">{app.t.exportFormat}</div>
          <div class="format-grid">
            {#each FORMAT_LIST as item}
              <button
                type="button"
                class="format-btn"
                class:active={format === item.id}
                onclick={() => (format = item.id)}
              >
                <span class="fmt-ext">{item.ext}</span>
                <span class="fmt-name">{app.t.exportFormats[item.id]}</span>
              </button>
            {/each}
          </div>
        </div>

        <div class="inline-row">
          <div class="field-label">{app.t.outputLanguage}</div>
          <div class="segmented" role="group" aria-label={app.t.outputLanguage}>
            <button
              type="button"
              data-export-lang="en"
              class:active={outputLang === 'en'}
              onclick={() => (outputLang = 'en')}
            >
              English
            </button>
            <button
              type="button"
              data-export-lang="tr"
              class:active={outputLang === 'tr'}
              onclick={() => (outputLang = 'tr')}
            >
              Türkçe
            </button>
          </div>
        </div>

        {#if format === 'html' || format === 'pdf'}
          <div class="field-group">
            <label class="field-label" for="exp-theme">{app.t.exportTheme}</label>
            <select id="exp-theme" class="select-input" bind:value={theme}>
              <option value="antigravity_dark">{app.t.exportThemes.antigravity_dark}</option>
              <option value="ai_studio_dark">{app.t.exportThemes.ai_studio_dark}</option>
              <option value="ai_studio_light">{app.t.exportThemes.ai_studio_light}</option>
              <option value="print_clean">{app.t.exportThemes.print_clean}</option>
            </select>
          </div>
        {/if}

        {#if format === 'json'}
          <div class="field-group">
            <label class="field-label" for="exp-json-var">{app.t.jsonStructure}</label>
            <select id="exp-json-var" class="select-input" bind:value={jsonVariant}>
              <option value="normalized_pretty">{app.t.jsonNormalizedPretty}</option>
              <option value="original_raw">{app.t.jsonOriginalRaw}</option>
            </select>
          </div>
        {/if}

        {#if app.exportModal.mode === 'single'}
          <div class="inline-row">
            <div class="field-label">{app.t.messagesFilter}</div>
            <div class="segmented" role="group" aria-label={app.t.messagesFilter}>
              <button
                type="button"
                data-export-role="all"
                class:active={roleFilter === 'all'}
                onclick={() => (roleFilter = 'all')}
              >
                {app.t.roleAll}
              </button>
              <button
                type="button"
                data-export-role="user"
                class:active={roleFilter === 'user'}
                onclick={() => (roleFilter = 'user')}
              >
                {app.t.roleUserOnly}
              </button>
              <button
                type="button"
                data-export-role="model"
                class:active={roleFilter === 'model'}
                onclick={() => (roleFilter = 'model')}
              >
                {app.t.roleModelOnly}
              </button>
            </div>
          </div>

          <div class="field-group">
            <div class="range-header">
              <span class="field-label">{app.t.turnRange}</span>
              {#if maxTurnCount}
                <span class="range-hint">
                  {formatMessage(app.t.turnRangeHint, { max: maxTurnCount })}
                </span>
              {/if}
            </div>
            <div class="range-inputs">
              <input
                type="number"
                class="range-input"
                min="1"
                max={maxTurnCount ?? undefined}
                placeholder={app.t.turnRangeFrom}
                aria-label={app.t.turnRangeFrom}
                bind:value={turnStartInput}
              />
              <span class="range-sep">–</span>
              <input
                type="number"
                class="range-input"
                min="1"
                max={maxTurnCount ?? undefined}
                placeholder={app.t.turnRangeTo}
                aria-label={app.t.turnRangeTo}
                bind:value={turnEndInput}
              />
            </div>
          </div>
        {/if}

        <div class="checks">
          <label class="check-row">
            <input type="checkbox" bind:checked={includeThoughts} />
            <span>{app.t.includeThoughts}</span>
          </label>
          <label class="check-row">
            <input type="checkbox" bind:checked={includeRunSettings} />
            <span>{app.t.includeRunSettings}</span>
          </label>
          <label class="check-row">
            <input type="checkbox" bind:checked={includeMetadata} />
            <span>{app.t.includeMetadata}</span>
          </label>
          {#if app.exportModal.mode !== 'single'}
            <label class="check-row">
              <input type="checkbox" bind:checked={asZip} disabled={isMobile} />
              <span>{app.t.bundleAsZip}</span>
            </label>
          {/if}
        </div>
      </div>

      <div class="dialog-footer">
        <button
          type="button"
          class="btn-secondary"
          onclick={() => (app.exportModal.open = false)}
        >
          {app.t.cancel}
        </button>
        <button
          type="button"
          class="btn-primary"
          disabled={busy || !hasTargets}
          onclick={runExport}
        >
          {busy ? '...' : app.t.exportNow}
        </button>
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
    max-width: 500px;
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
    gap: 14px;
  }

  .target-label {
    font-size: var(--text-sm);
    color: var(--text-muted);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .field-group {
    display: flex;
    flex-direction: column;
    gap: 6px;
  }

  .inline-row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 10px;
    flex-wrap: wrap;
  }

  .field-label {
    font-size: var(--text-xs);
    color: var(--text-muted);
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
    padding: 5px 10px;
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

  .range-header {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 8px;
  }

  .range-hint {
    font-size: var(--text-xs);
    color: var(--text-placeholder);
  }

  .range-inputs {
    display: flex;
    align-items: center;
    gap: 8px;
  }

  .range-input {
    flex: 1;
    min-width: 0;
    padding: 7px 10px;
    border-radius: var(--radius-md);
    border: 1px solid var(--border-input);
    background: var(--bg-input);
    color: var(--text-primary);
    font-size: var(--text-sm);
  }

  .range-sep {
    color: var(--text-muted);
    font-size: var(--text-sm);
  }

  .format-grid {
    display: grid;
    grid-template-columns: repeat(2, 1fr);
    gap: 6px;
  }

  .format-btn {
    display: flex;
    align-items: center;
    gap: 8px;
    min-width: 0;
    padding: 8px 10px;
    border: 1px solid var(--border-subtle);
    border-radius: var(--radius-md);
    background: var(--bg-input);
    text-align: left;
    transition: background var(--transition-fast), border-color var(--transition-fast);
  }

  .format-btn:hover {
    background: var(--bg-surface-hover);
  }

  .format-btn.active {
    background: var(--bg-surface-row);
    border-color: var(--border-focus);
  }

  .fmt-ext {
    font-family: var(--font-mono);
    font-size: var(--text-xs);
    color: var(--text-primary);
    font-weight: var(--font-weight-medium);
  }

  .fmt-name {
    font-size: var(--text-xs);
    color: var(--text-secondary);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .select-input {
    width: 100%;
    padding: 8px 10px;
    border-radius: var(--radius-md);
    border: 1px solid var(--border-input);
    background: var(--bg-input);
    color: var(--text-primary);
    font-size: var(--text-sm);
  }

  .checks {
    display: flex;
    flex-direction: column;
    gap: 8px;
  }

  .check-row {
    display: flex;
    align-items: center;
    gap: 8px;
    font-size: var(--text-sm);
    color: var(--text-secondary);
    cursor: pointer;
  }

  .dialog-footer {
    display: flex;
    justify-content: flex-end;
    gap: 8px;
    padding: 12px 16px;
    border-top: 1px solid var(--border-subtle);
  }

  .btn-secondary,
  .btn-primary {
    padding: 7px 14px;
    border-radius: var(--radius-md);
    font-size: var(--text-sm);
    font-weight: var(--font-weight-medium);
  }

  .btn-secondary {
    border: 1px solid var(--border-subtle);
    color: var(--text-secondary);
  }

  .btn-secondary:hover {
    background: var(--bg-surface-hover);
  }

  .btn-primary {
    background: var(--bg-input-btn);
    color: var(--text-primary);
    border: 1px solid var(--border-input);
  }

  .btn-primary:hover:not(:disabled) {
    background: var(--bg-input-btn-hover);
  }

  .btn-primary:disabled {
    opacity: 0.45;
    cursor: not-allowed;
  }
</style>
