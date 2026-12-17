<script lang="ts">
  import { onDestroy } from 'svelte';
  import { app } from '../../lib/appState.svelte';
  import * as api from '../../lib/backend';
  import type { ConversationMeta, MappedTurnVm, UiMode } from '../../lib/types';
  import AgIcon from './AgIcon.svelte';

  interface Props {
    meta: ConversationMeta;
    mode: UiMode;
    showTurnRail?: boolean;
  }

  let { meta, mode, showTurnRail = false }: Props = $props();

  const OVERSCAN = 6;
  const WINDOW_SIZE = 24;
  const TURN_GAP = 28;

  let scrollerEl = $state<HTMLDivElement | null>(null);
  let scrollTop = $state(0);
  let viewportHeight = $state(800);
  let activeTurnIndex = $state(0);

  // Height cache per turn index (seeded from Rust's estimated_height, refined via ResizeObserver)
  let heights = $state<number[]>([]);
  let turnCache = $state<Map<number, MappedTurnVm>>(new Map());
  let expandedThoughts = $state<Set<number>>(new Set());
  let openTurnMenu = $state<number | null>(null);
  let copiedTurn = $state<number | null>(null);

  let inflightWindows = new Set<number>();
  let lastConvKey = '';

  // Re-initialize heights and turn cache whenever conversation or mode changes
  $effect(() => {
    const key = `${meta.id}::${mode}`;
    if (key !== lastConvKey) {
      lastConvKey = key;
      heights = meta.rail_ticks.map((t) => Math.max(48, t.estimated_height));
      turnCache = new Map();
      expandedThoughts = new Set();
      inflightWindows = new Set();
      openTurnMenu = null;
      scrollTop = 0;
      if (scrollerEl) scrollerEl.scrollTop = 0;
    }
  });

  // Cumulative Y offsets for O(log N) binary search
  let offsets = $derived.by(() => {
    const arr = new Array<number>(heights.length + 1);
    arr[0] = 0;
    for (let i = 0; i < heights.length; i++) {
      arr[i + 1] = arr[i] + heights[i] + TURN_GAP;
    }
    return arr;
  });

  let totalHeight = $derived(offsets[offsets.length - 1] ?? 0);

  function findIndexAtOffset(y: number): number {
    const n = heights.length;
    if (n === 0) return 0;
    let lo = 0;
    let hi = n - 1;
    while (lo < hi) {
      const mid = (lo + hi) >>> 1;
      if (offsets[mid + 1] <= y) lo = mid + 1;
      else hi = mid;
    }
    return lo;
  }

  let visibleRange = $derived.by(() => {
    const n = heights.length;
    if (n === 0) return { start: 0, end: 0 };
    const first = findIndexAtOffset(scrollTop);
    const last = findIndexAtOffset(scrollTop + viewportHeight);
    return {
      start: Math.max(0, first - OVERSCAN),
      end: Math.min(n, last + 1 + OVERSCAN),
    };
  });

  // Fetch paginated turn windows from Rust only for currently visible buckets
  $effect(() => {
    const { start, end } = visibleRange;
    const convId = meta.id;
    const currentMode = mode;
    if (end <= start) return;

    const firstBucket = Math.floor(start / WINDOW_SIZE);
    const lastBucket = Math.floor((end - 1) / WINDOW_SIZE);
    for (let b = firstBucket; b <= lastBucket; b++) {
      const bucketStart = b * WINDOW_SIZE;
      if (turnCache.has(bucketStart) || inflightWindows.has(bucketStart)) continue;
      inflightWindows.add(bucketStart);
      api
        .getTurnWindow(convId, currentMode, bucketStart, WINDOW_SIZE)
        .then((rows) => {
          if (lastConvKey !== `${convId}::${currentMode}`) return;
          const next = new Map(turnCache);
          for (const row of rows) {
            next.set(row.turn_index, row);
          }
          turnCache = next;
        })
        .finally(() => {
          inflightWindows.delete(bucketStart);
        });
    }
  });

  // Handle programmatic jump to turn (from Turn Rail, Global Search, Find in Conversation, URL hash)
  $effect(() => {
    const nonce = app.targetTurnNonce;
    const target = app.targetTurn;
    void nonce;
    if (target === null || !scrollerEl || heights.length === 0) return;
    const clamped = Math.max(0, Math.min(heights.length - 1, target));
    const y = offsets[clamped] ?? 0;
    scrollerEl.scrollTo({ top: Math.max(0, y - 24), behavior: 'auto' });
    activeTurnIndex = clamped;
  });

  function handleScroll() {
    if (!scrollerEl) return;
    scrollTop = scrollerEl.scrollTop;
    viewportHeight = scrollerEl.clientHeight || 800;
    activeTurnIndex = findIndexAtOffset(scrollTop + 48);
  }

  // Action to measure real rendered turn height with ResizeObserver
  function measureTurn(node: HTMLElement, idx: number) {
    const ro = new ResizeObserver((entries) => {
      for (const entry of entries) {
        const h = Math.ceil(entry.borderBoxSize?.[0]?.blockSize ?? node.offsetHeight);
        if (h > 20 && Math.abs((heights[idx] ?? 0) - h) > 2) {
          heights[idx] = h;
        }
      }
    });
    ro.observe(node);
    return {
      destroy() {
        ro.disconnect();
      },
    };
  }

  function toggleThought(idx: number) {
    const next = new Set(expandedThoughts);
    if (next.has(idx)) next.delete(idx);
    else next.add(idx);
    expandedThoughts = next;
  }

  async function copyTurnMarkdown(idx: number) {
    const md = await api.getTurnMarkdown(meta.id, idx, false);
    await navigator.clipboard?.writeText(md);
    copiedTurn = idx;
    setTimeout(() => {
      if (copiedTurn === idx) copiedTurn = null;
    }, 1400);
  }

  async function copyTurnLink(idx: number) {
    const url = app.buildTurnLink(idx);
    await navigator.clipboard?.writeText(url);
    openTurnMenu = null;
    app.showToast(app.t.copied);
  }

  function handleContentClick(e: MouseEvent) {
    const btn = (e.target as HTMLElement | null)?.closest('[data-action="copy-code"]') as HTMLButtonElement | null;
    if (!btn) return;
    const code = btn.closest('.exp-code-block')?.querySelector('code')?.textContent ?? '';
    navigator.clipboard?.writeText(code).then(() => {
      const prev = btn.textContent;
      btn.textContent = app.t.copied;
      setTimeout(() => {
        btn.textContent = prev;
      }, 1400);
    });
  }

  // Highlight active search query safely inside text nodes of rendered HTML
  function highlightHtml(html: string, turnIdx: number): string {
    const q = app.findQuery.trim();
    if (!q) return html;
    const activeLoc = app.findResult.matches[app.activeMatchIndex];
    const isActiveTurn = activeLoc?.turn_index === turnIdx;
    const escaped = q.replace(/[.*+?^${}()|[\]\\]/g, '\\$&');
    const regex = new RegExp(`(${escaped})`, 'gi');
    let matchCounter = 0;
    // Only replace outside HTML tags
    return html.replace(/(<[^>]+>)|([^<]+)/g, (_whole, tag, text) => {
      if (tag) return tag;
      return text.replace(regex, (m: string) => {
        const cls =
          isActiveTurn && matchCounter === activeLoc.match_index_in_turn
            ? 'find-hit find-hit-active'
            : 'find-hit';
        matchCounter += 1;
        return `<mark class="${cls}">${m}</mark>`;
      });
    });
  }

  // Keyboard shortcuts for previous/next turn (Alt+Up / Alt+Down)
  function handleKeydown(e: KeyboardEvent) {
    if (e.altKey && e.key === 'ArrowDown') {
      e.preventDefault();
      app.jumpToTurn(Math.min(heights.length - 1, activeTurnIndex + 1));
    } else if (e.altKey && e.key === 'ArrowUp') {
      e.preventDefault();
      app.jumpToTurn(Math.max(0, activeTurnIndex - 1));
    }
  }

  if (typeof window !== 'undefined') {
    window.addEventListener('keydown', handleKeydown);
  }
  onDestroy(() => {
    if (typeof window !== 'undefined') {
      window.removeEventListener('keydown', handleKeydown);
    }
  });

  let visibleIndices = $derived.by(() => {
    const list: number[] = [];
    for (let i = visibleRange.start; i < visibleRange.end; i++) {
      list.push(i);
    }
    return list;
  });

  // Cap rendered Turn Rail ticks to <= 64 and enforce a minimum vertical spacing
  // (minDeltaPct = 1.5%) so adjacent ticks never cluster or overlap at any conversation length.
  let sampledRailTicks = $derived.by(() => {
    const all = meta.rail_ticks;
    if (all.length === 0) return [];
    const maxTicks = 64;
    const minDeltaPct = 1.5;
    const minTop = 1;
    const maxTop = 98;

    const picked =
      all.length <= maxTicks
        ? all
        : Array.from({ length: maxTicks }, (_, k) => {
            const idx = Math.round((k * (all.length - 1)) / (maxTicks - 1));
            return all[idx];
          });

    const positions = picked.map((tick, i) => {
      const raw =
        totalHeight > 0
          ? ((offsets[tick.turn_index] ?? 0) / totalHeight) * 100
          : picked.length > 1
            ? (i / (picked.length - 1)) * (maxTop - minTop) + minTop
            : minTop;
      return Math.min(maxTop, Math.max(minTop, raw));
    });

    // Forward pass: push down any tick closer than minDeltaPct to its predecessor
    for (let i = 1; i < positions.length; i++) {
      if (positions[i] < positions[i - 1] + minDeltaPct) {
        positions[i] = positions[i - 1] + minDeltaPct;
      }
    }

    // Backward clamp: keep the last tick <= maxTop while preserving >= minDeltaPct spacing
    if (positions.length > 0 && positions[positions.length - 1] > maxTop) {
      positions[positions.length - 1] = maxTop;
      for (let i = positions.length - 2; i >= 0; i--) {
        if (positions[i] > positions[i + 1] - minDeltaPct) {
          positions[i] = Math.max(minTop, positions[i + 1] - minDeltaPct);
        }
      }
    }

    return picked.map((tick, i) => ({
      tick,
      topPct: positions[i],
    }));
  });
</script>

<div class="vscroll-host">
  <div
    class="vscroll-viewport"
    bind:this={scrollerEl}
    onscroll={handleScroll}
    onclick={handleContentClick}
    role="log"
    aria-label="Conversation turns"
  >
    <div class="vscroll-column" style:height={`${Math.max(totalHeight + 72, 200)}px`}>
      {#each visibleIndices as idx (idx)}
        {@const turn = turnCache.get(idx)}
        {@const top = offsets[idx] ?? 0}
        <article
          class="turn-row"
          class:turn-user={meta.rail_ticks[idx]?.role === 'user'}
          class:turn-model={meta.rail_ticks[idx]?.role === 'model'}
          class:mode-ag={mode === 'antigravity'}
          data-turn-index={idx}
          style:transform={`translateY(${top}px)`}
          use:measureTurn={idx}
        >
          {#if !turn}
            <div class="turn-skeleton" style:height={`${heights[idx] ?? 72}px`}></div>
          {:else}
            {#if turn.thought}
              {@const isOpen = expandedThoughts.has(idx)}
              <div class="thought-box">
                <button
                  type="button"
                  class="thought-toggle"
                  aria-expanded={isOpen}
                  onclick={() => toggleThought(idx)}
                >
                  {#if mode === 'ai_studio'}
                    <span class="ms-icon thought-chevron">
                      {isOpen ? 'keyboard_arrow_down' : 'keyboard_arrow_right'}
                    </span>
                  {:else}
                    <AgIcon name={isOpen ? 'chevron-down' : 'chevron-right'} size={14} />
                  {/if}
                  <span>{turn.thought.label}</span>
                </button>
                {#if isOpen}
                  <div class="thought-body md-content">
                    {@html highlightHtml(turn.thought.html, idx)}
                  </div>
                {/if}
              </div>
            {/if}

            <div class="turn-body">
              {#each turn.blocks as block}
                {#if block.kind === 'markdown_html'}
                  <div class="md-content">
                    {@html highlightHtml(block.html, idx)}
                  </div>
                {:else if block.kind === 'code_execution'}
                  <div class="exec-card">
                    <div class="exec-title">{block.title}</div>
                    {@html block.code_html}
                    {#if block.output_text}
                      <pre class="exec-output"><code>{block.output_text}</code></pre>
                    {/if}
                  </div>
                {:else if block.kind === 'tool_call'}
                  <div class="tool-card">
                    <div class="tool-name">{block.name}</div>
                    {#if block.args_json}
                      <pre class="tool-pre"><code>{block.args_json}</code></pre>
                    {/if}
                    {#if block.response_json}
                      <pre class="tool-pre"><code>{block.response_json}</code></pre>
                    {/if}
                  </div>
                {:else if block.kind === 'attachment'}
                  <div class="attachment-chip">
                    <span class="attachment-kind">{block.attachment_type}</span>
                    <span class="attachment-label">{block.label}</span>
                    {#if block.mime_type}
                      <span class="attachment-mime">{block.mime_type}</span>
                    {/if}
                  </div>
                {:else if block.kind === 'grounding_sources'}
                  <div class="grounding-block">
                    {#if block.queries.length > 0}
                      <div class="grounding-queries">
                        {block.queries.join(' · ')}
                      </div>
                    {/if}
                    {#if block.sources.length > 0}
                      <div class="grounding-links">
                        {#each block.sources as src}
                          <a href={src.uri} target="_blank" rel="noopener noreferrer" class="source-pill">
                            {src.title}
                          </a>
                        {/each}
                      </div>
                    {/if}
                  </div>
                {/if}
              {/each}
            </div>

            {#if turn.role === 'model'}
              <div class="turn-actions">
                <button
                  type="button"
                  class="icon-btn turn-action-btn"
                  title={app.t.copyMarkdown}
                  aria-label={app.t.copyMarkdown}
                  onclick={() => copyTurnMarkdown(idx)}
                >
                  {#if mode === 'ai_studio'}
                    <span class="ms-icon">{copiedTurn === idx ? 'check' : 'content_copy'}</span>
                  {:else}
                    <AgIcon name={copiedTurn === idx ? 'check' : 'copy'} size={14} />
                  {/if}
                </button>

                <div class="turn-menu-wrap">
                  <button
                    type="button"
                    class="icon-btn turn-action-btn"
                    aria-label="Turn actions"
                    onclick={(e) => {
                      e.stopPropagation();
                      openTurnMenu = openTurnMenu === idx ? null : idx;
                    }}
                  >
                    {#if mode === 'ai_studio'}
                      <span class="ms-icon">more_vert</span>
                    {:else}
                      <AgIcon name="more" size={14} />
                    {/if}
                  </button>
                  {#if openTurnMenu === idx}
                    <div class="turn-popover" role="menu">
                      <button type="button" role="menuitem" onclick={() => copyTurnLink(idx)}>
                        {app.t.copyTurnLink}
                      </button>
                    </div>
                  {/if}
                </div>

                {#if turn.timestamp}
                  {@const formatted = api.formatShortTimestamp(turn.timestamp)}
                  {#if formatted}
                    <span class="turn-timestamp">{formatted}</span>
                  {/if}
                {/if}
              </div>
            {/if}
          {/if}
        </article>
      {/each}
    </div>
  </div>

  {#if showTurnRail && sampledRailTicks.length > 0}
    <nav class="turn-rail" aria-label="Turn navigation">
      {#each sampledRailTicks as entry (entry.tick.turn_index)}
        <button
          type="button"
          class="rail-tick"
          class:rail-tick-user={entry.tick.role === 'user'}
          class:rail-tick-active={Math.abs(entry.tick.turn_index - activeTurnIndex) <= Math.ceil(meta.rail_ticks.length / 64)}
          data-rail-turn={entry.tick.turn_index}
          style:top={`${entry.topPct}%`}
          title={`Turn ${entry.tick.turn_index + 1}`}
          aria-label={`Jump to turn ${entry.tick.turn_index + 1}`}
          onclick={() => app.jumpToTurn(entry.tick.turn_index)}
        ></button>
      {/each}
    </nav>
  {/if}
</div>

<style>
  .vscroll-host {
    position: relative;
    flex: 1;
    min-height: 0;
    display: flex;
    overflow: hidden;
  }

  .vscroll-viewport {
    flex: 1;
    overflow-y: auto;
    overflow-x: hidden;
    padding: 20px 28px 64px;
  }

  .vscroll-column {
    position: relative;
    width: 100%;
    max-width: var(--stream-max-width);
    margin: 0 auto;
  }

  .turn-row {
    position: absolute;
    left: 0;
    right: 0;
    top: 0;
    will-change: transform;
  }

  .turn-skeleton {
    border-radius: var(--radius-md);
    background: var(--bg-surface-hover);
    opacity: 0.35;
  }

  .turn-user {
    display: flex;
    flex-direction: column;
    align-items: flex-end;
  }

  .turn-user .turn-body {
    background: var(--bg-user-bubble);
    color: var(--text-primary);
    border-radius: var(--radius-user-pill, var(--radius-lg));
    padding: 10px 18px;
    max-width: 78%;
    min-height: var(--user-pill-min-height, 36px);
    display: flex;
    flex-direction: column;
    justify-content: center;
  }

  .turn-user.mode-ag .turn-body {
    border: 1px solid var(--border-subtle);
    border-radius: var(--radius-md);
  }

  .turn-model .turn-body {
    width: 100%;
    color: var(--text-body);
  }

  .thought-box {
    margin-bottom: 10px;
    border-radius: var(--radius-md);
    background: var(--bg-thought-row);
    border: 1px solid var(--border-subtle);
  }

  .thought-toggle {
    width: 100%;
    display: flex;
    align-items: center;
    gap: 6px;
    padding: 7px 10px;
    font-size: var(--text-sm);
    font-weight: var(--font-weight-medium);
    color: var(--text-muted);
    text-align: left;
    transition: color var(--transition-fast);
  }

  .thought-toggle:hover {
    color: var(--text-secondary);
  }

  .thought-chevron {
    font-size: 16px;
  }

  .thought-body {
    padding: 4px 12px 12px 26px;
    font-size: var(--text-sm);
    color: var(--text-muted);
    border-top: 1px solid var(--border-subtle);
  }

  .turn-actions {
    display: flex;
    align-items: center;
    gap: 6px;
    margin-top: 10px;
    color: var(--text-muted);
  }

  .turn-action-btn {
    width: 26px;
    height: 26px;
    border-radius: var(--radius-sm);
    display: inline-flex;
    align-items: center;
    justify-content: center;
    color: var(--icon-muted);
    transition: background var(--transition-fast), color var(--transition-fast);
  }

  .turn-action-btn:hover {
    background: var(--bg-surface-hover);
    color: var(--text-primary);
  }

  .turn-action-btn .ms-icon {
    font-size: 16px;
  }

  .turn-timestamp {
    font-size: var(--text-xs);
    color: var(--text-muted);
    margin-left: 4px;
  }

  .turn-menu-wrap {
    position: relative;
  }

  .turn-popover {
    position: absolute;
    left: 0;
    top: 100%;
    margin-top: 4px;
    min-width: 160px;
    background: var(--bg-modal);
    border: 1px solid var(--border-subtle);
    border-radius: var(--radius-md);
    padding: 4px;
    z-index: 30;
  }

  .turn-popover button {
    width: 100%;
    text-align: left;
    padding: 7px 10px;
    border-radius: var(--radius-sm);
    font-size: var(--text-sm);
    color: var(--text-secondary);
  }

  .turn-popover button:hover {
    background: var(--bg-surface-hover);
    color: var(--text-primary);
  }

  .exec-card,
  .tool-card,
  .grounding-block {
    margin: 10px 0;
    padding: 10px 12px;
    border: 1px solid var(--border-subtle);
    border-radius: var(--radius-md);
    background: var(--bg-thought-row);
    font-size: var(--text-sm);
  }

  .exec-title,
  .tool-name {
    font-size: var(--text-xs);
    color: var(--text-muted);
    margin-bottom: 6px;
    font-weight: var(--font-weight-medium);
  }

  .exec-output,
  .tool-pre {
    margin: 6px 0 0;
    padding: 8px 10px;
    border-radius: var(--radius-sm);
    background: var(--bg-code-block);
    font-family: var(--font-mono);
    font-size: 12px;
    overflow-x: auto;
  }

  .attachment-chip {
    display: inline-flex;
    align-items: center;
    gap: 8px;
    padding: 5px 10px;
    margin: 4px 6px 4px 0;
    border: 1px solid var(--border-subtle);
    border-radius: var(--radius-sm);
    background: var(--bg-thought-row);
    font-size: var(--text-xs);
    color: var(--text-secondary);
  }

  .attachment-kind,
  .attachment-mime {
    color: var(--text-muted);
  }

  .grounding-queries {
    font-size: var(--text-xs);
    color: var(--text-muted);
    margin-bottom: 6px;
  }

  .grounding-links {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
  }

  .source-pill {
    font-size: var(--text-xs);
    color: var(--text-secondary);
    padding: 3px 9px;
    border-radius: var(--radius-pill);
    border: 1px solid var(--border-subtle);
    text-decoration: none;
    transition: background var(--transition-fast), color var(--transition-fast);
  }

  .source-pill:hover {
    background: var(--bg-surface-hover);
    color: var(--text-primary);
  }

  /* AI Studio Turn Rail */
  .turn-rail {
    position: relative;
    width: 18px;
    flex-shrink: 0;
    margin: 16px 6px 16px 0;
  }

  .rail-tick {
    position: absolute;
    right: 2px;
    width: 8px;
    height: 2px;
    background: var(--rail-tick, var(--border-input));
    border-radius: 1px;
    transition: width var(--transition-fast), background var(--transition-fast);
  }

  .rail-tick-user {
    width: 12px;
  }

  .rail-tick:hover,
  .rail-tick-active {
    width: 14px;
    background: var(--rail-tick-active, var(--text-primary));
  }

  @media (max-width: 767px) {
    .vscroll-viewport {
      padding: 14px 14px 56px;
    }
    .turn-user .turn-body {
      max-width: 90%;
    }
    .turn-rail {
      width: 14px;
      margin-right: 2px;
    }
  }
</style>
