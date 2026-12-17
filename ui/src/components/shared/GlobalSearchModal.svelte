<script lang="ts">
  import { app } from '../../lib/appState.svelte';
  import * as api from '../../lib/backend';
  import type { GlobalSearchHit } from '../../lib/types';
  import AgIcon from './AgIcon.svelte';

  let query = $state('');
  let hits = $state<GlobalSearchHit[]>([]);
  let loading = $state(false);
  let inputEl = $state<HTMLInputElement | null>(null);
  let selectedIdx = $state(0);

  $effect(() => {
    if (app.searchModalOpen) {
      query = '';
      hits = [];
      selectedIdx = 0;
      queueMicrotask(() => inputEl?.focus());
    }
  });

  async function onInput() {
    const q = query.trim();
    if (!q) {
      hits = [];
      return;
    }
    loading = true;
    try {
      hits = await api.searchAll(q, 50);
      selectedIdx = 0;
    } finally {
      loading = false;
    }
  }

  async function openHit(hit: GlobalSearchHit) {
    app.searchModalOpen = false;
    await app.openConversation(hit.conversation_id, hit.turn_index);
  }

  function handleKeydown(e: KeyboardEvent) {
    if (e.key === 'Escape') {
      app.searchModalOpen = false;
    } else if (e.key === 'ArrowDown' && hits.length > 0) {
      e.preventDefault();
      selectedIdx = (selectedIdx + 1) % hits.length;
    } else if (e.key === 'ArrowUp' && hits.length > 0) {
      e.preventDefault();
      selectedIdx = (selectedIdx - 1 + hits.length) % hits.length;
    } else if (e.key === 'Enter' && hits[selectedIdx]) {
      e.preventDefault();
      void openHit(hits[selectedIdx]);
    }
  }

  function renderSnippetParts(snippet: string): { text: string; mark: boolean }[] {
    const parts: { text: string; mark: boolean }[] = [];
    const segments = snippet.split(/(\[\[.*?\]\])/g);
    for (const seg of segments) {
      if (seg.startsWith('[[') && seg.endsWith(']]')) {
        parts.push({ text: seg.slice(2, -2), mark: true });
      } else if (seg) {
        parts.push({ text: seg, mark: false });
      }
    }
    return parts;
  }
</script>

{#if app.searchModalOpen}
  <div
    class="modal-backdrop"
    role="dialog"
    aria-modal="true"
    aria-label={app.t.searchAllPlaceholder}
    onclick={(e) => {
      if (e.target === e.currentTarget) app.searchModalOpen = false;
    }}
    onkeydown={handleKeydown}
  >
    <div class="search-dialog">
      <div class="search-header">
        {#if app.mode === 'ai_studio'}
          <span class="ms-icon search-icon">search</span>
        {:else}
          <AgIcon name="search" size={16} />
        {/if}
        <input
          bind:this={inputEl}
          bind:value={query}
          oninput={onInput}
          type="text"
          class="search-input"
          placeholder={app.t.searchAllPlaceholder}
        />
        <button
          type="button"
          class="icon-btn close-btn"
          aria-label="Close search"
          onclick={() => (app.searchModalOpen = false)}
        >
          <AgIcon name="x" size={15} />
        </button>
      </div>

      <div class="search-results">
        {#if query.trim() && !loading && hits.length === 0}
          <div class="search-empty">{app.t.noMatches}</div>
        {:else}
          {#each hits as hit, idx}
            <button
              type="button"
              class="search-hit"
              class:selected={idx === selectedIdx}
              onclick={() => openHit(hit)}
            >
              <div class="hit-top">
                <span class="hit-title">{hit.title}</span>
                <span class="hit-turn">#{hit.turn_index + 1}</span>
              </div>
              <div class="hit-snippet">
                {#each renderSnippetParts(hit.snippet) as part}
                  {#if part.mark}
                    <mark class="find-hit">{part.text}</mark>
                  {:else}
                    {part.text}
                  {/if}
                {/each}
              </div>
            </button>
          {/each}
        {/if}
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
    align-items: flex-start;
    justify-content: center;
    padding: max(64px, env(safe-area-inset-top, 0px) + 16px) 16px max(24px, env(safe-area-inset-bottom, 0px));
    z-index: 100;
  }

  .search-dialog {
    width: 100%;
    max-width: 620px;
    background: var(--bg-modal);
    border: 1px solid var(--border-input);
    border-radius: var(--radius-lg);
    overflow: hidden;
    display: flex;
    flex-direction: column;
    max-height: 70vh;
  }

  .search-header {
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 12px 14px;
    border-bottom: 1px solid var(--border-subtle);
    color: var(--icon-muted);
  }

  .search-input {
    flex: 1;
    background: transparent;
    border: none;
    outline: none;
    font-size: var(--text-base);
    color: var(--text-primary);
  }

  .search-input::placeholder {
    color: var(--text-placeholder);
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

  .search-results {
    overflow-y: auto;
    padding: 6px;
  }

  .search-empty {
    padding: 24px 12px;
    text-align: center;
    font-size: var(--text-sm);
    color: var(--text-muted);
  }

  .search-hit {
    width: 100%;
    text-align: left;
    padding: 10px 12px;
    border-radius: var(--radius-md);
    display: flex;
    flex-direction: column;
    gap: 4px;
    transition: background var(--transition-fast);
  }

  .search-hit:hover,
  .search-hit.selected {
    background: var(--bg-surface-row);
  }

  .hit-top {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 8px;
  }

  .hit-title {
    font-size: var(--text-sm);
    font-weight: var(--font-weight-medium);
    color: var(--text-primary);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .hit-turn {
    font-size: var(--text-xs);
    color: var(--text-muted);
    flex-shrink: 0;
  }

  .hit-snippet {
    font-size: var(--text-xs);
    color: var(--text-secondary);
    line-height: 1.45;
    display: -webkit-box;
    -webkit-line-clamp: 2;
    -webkit-box-orient: vertical;
    overflow: hidden;
  }
</style>
