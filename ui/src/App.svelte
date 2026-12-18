<script lang="ts">
  import { onDestroy, onMount } from 'svelte';
  import { getCurrentWebview } from '@tauri-apps/api/webview';
  import { app } from './lib/appState.svelte';
  import * as api from './lib/backend';
  import AiStudioShell from './components/aistudio/AiStudioShell.svelte';
  import AntigravityShell from './components/antigravity/AntigravityShell.svelte';
  import ExportModal from './components/shared/ExportModal.svelte';
  import GlobalSearchModal from './components/shared/GlobalSearchModal.svelte';
  import SettingsModal from './components/shared/SettingsModal.svelte';

  type BackBridgeWindow = Window & {
    __AI_STUDIO_EXPORTER_HANDLE_BACK__?: () => 'handled' | 'exit';
  };

  let swipeStartX = 0;
  let swipeStartY = 0;
  let swipeStartTime = 0;
  let swipeTracking = false;
  let swipeMode: 'open' | 'close' | null = null;

  let dragActive = $state(false);
  let browserDragDepth = 0;
  let unlistenDragDrop: (() => void) | null = null;

  let progressPct = $derived.by(() => {
    const p = app.progress;
    if (!p || !p.total || p.total <= 0) return null;
    return Math.min(100, Math.max(0, Math.round((p.current / p.total) * 100)));
  });

  function isHorizontallyScrollableTarget(target: EventTarget | null): boolean {
    if (!(target instanceof Element)) return false;
    return Boolean(
      target.closest('pre, table, input, textarea, select, .exp-code-block, .tool-pre, .exec-output'),
    );
  }

  function handleTouchStart(e: TouchEvent) {
    if (e.touches.length !== 1 || window.innerWidth >= 768) {
      swipeTracking = false;
      return;
    }
    if (app.searchModalOpen || app.settingsModalOpen || app.exportModal.open) {
      swipeTracking = false;
      return;
    }

    const touch = e.touches[0];
    if (app.mobileSidebarOpen) {
      swipeTracking = true;
      swipeMode = 'close';
    } else if (!app.mobileRightPanelOpen && !isHorizontallyScrollableTarget(e.target)) {
      swipeTracking = true;
      swipeMode = 'open';
    } else {
      swipeTracking = false;
      swipeMode = null;
      return;
    }

    swipeStartX = touch.clientX;
    swipeStartY = touch.clientY;
    swipeStartTime = Date.now();
  }

  function handleTouchMove(e: TouchEvent) {
    if (!swipeTracking || e.touches.length !== 1) {
      swipeTracking = false;
      return;
    }
    const touch = e.touches[0];
    const dx = touch.clientX - swipeStartX;
    const dy = touch.clientY - swipeStartY;

    // Cancel if the user is clearly scrolling vertically
    if (Math.abs(dy) > 24 && Math.abs(dy) > Math.abs(dx)) {
      swipeTracking = false;
    }
  }

  function handleTouchEnd(e: TouchEvent) {
    if (!swipeTracking || e.changedTouches.length !== 1) {
      swipeTracking = false;
      return;
    }
    const touch = e.changedTouches[0];
    const dx = touch.clientX - swipeStartX;
    const dy = touch.clientY - swipeStartY;
    const elapsed = Date.now() - swipeStartTime;
    swipeTracking = false;

    if (elapsed > 600) return;

    const absDx = Math.abs(dx);
    const absDy = Math.abs(dy);
    if (absDx < 52 || absDx < absDy * 1.4) return;

    if (swipeMode === 'open' && dx > 0) {
      app.mobileSidebarOpen = true;
    } else if (swipeMode === 'close' && dx < 0) {
      app.mobileSidebarOpen = false;
    }
    swipeMode = null;
  }

  function handleTouchCancel() {
    swipeTracking = false;
    swipeMode = null;
  }

  function handleAppShortcuts(e: KeyboardEvent) {
    if (e.key === 'Escape') {
      if (app.exportModal.open) {
        e.preventDefault();
        app.exportModal.open = false;
        return;
      }
      if (app.settingsModalOpen) {
        e.preventDefault();
        app.settingsModalOpen = false;
        return;
      }
      if (app.searchModalOpen) {
        e.preventDefault();
        app.searchModalOpen = false;
        return;
      }
      if (app.mobileRightPanelOpen || app.mobileSidebarOpen) {
        e.preventDefault();
        app.mobileRightPanelOpen = false;
        app.mobileSidebarOpen = false;
      }
      return;
    }

    if ((e.ctrlKey || e.metaKey) && !e.altKey) {
      const key = e.key.toLowerCase();
      if (key === 'e') {
        e.preventDefault();
        if (app.activeConvId && app.activeConvMeta) {
          app.openExportModal('single', app.activeConvId, null, app.activeConvMeta.title);
        } else {
          app.openBatchExportAll();
        }
      } else if (e.key === ',') {
        e.preventDefault();
        app.exportModal.open = false;
        app.searchModalOpen = false;
        app.settingsModalOpen = true;
      }
    }
  }

  function hasDraggedFiles(e: DragEvent): boolean {
    const types = e.dataTransfer?.types;
    if (!types) return false;
    return Array.from(types).includes('Files');
  }

  function handleBrowserDragEnter(e: DragEvent) {
    if (!hasDraggedFiles(e)) return;
    e.preventDefault();
    browserDragDepth += 1;
    dragActive = true;
  }

  function handleBrowserDragOver(e: DragEvent) {
    if (!hasDraggedFiles(e)) return;
    e.preventDefault();
    if (e.dataTransfer) {
      e.dataTransfer.dropEffect = 'copy';
    }
    dragActive = true;
  }

  function handleBrowserDragLeave(e: DragEvent) {
    if (!dragActive) return;
    e.preventDefault();
    browserDragDepth = Math.max(0, browserDragDepth - 1);
    if (browserDragDepth === 0) {
      dragActive = false;
    }
  }

  function handleBrowserDrop(e: DragEvent) {
    if (!hasDraggedFiles(e)) return;
    e.preventDefault();
    browserDragDepth = 0;
    dragActive = false;
    const files = e.dataTransfer?.files;
    if (files && files.length > 0) {
      void app.importDroppedBrowserFiles(files);
    }
  }

  onMount(() => {
    void app.init();

    (window as BackBridgeWindow).__AI_STUDIO_EXPORTER_HANDLE_BACK__ = () =>
      app.handleSystemBack();

    window.addEventListener('keydown', handleAppShortcuts);
    window.addEventListener('touchstart', handleTouchStart, { passive: true });
    window.addEventListener('touchmove', handleTouchMove, { passive: true });
    window.addEventListener('touchend', handleTouchEnd, { passive: true });
    window.addEventListener('touchcancel', handleTouchCancel, { passive: true });

    if (api.isTauriRuntime() && !api.isMobilePlatform()) {
      void getCurrentWebview()
        .onDragDropEvent((event) => {
          const kind = event.payload.type;
          if (kind === 'enter' || kind === 'over') {
            dragActive = true;
          } else if (kind === 'leave') {
            dragActive = false;
          } else if (kind === 'drop') {
            dragActive = false;
            const paths = event.payload.paths ?? [];
            if (paths.length > 0) {
              void app.importDroppedPaths(paths);
            }
          }
        })
        .then((unlisten) => {
          unlistenDragDrop = unlisten;
        })
        .catch(() => {
          // ignore if drag-drop listener is unsupported on this platform
        });
    } else if (!api.isTauriRuntime()) {
      window.addEventListener('dragenter', handleBrowserDragEnter);
      window.addEventListener('dragover', handleBrowserDragOver);
      window.addEventListener('dragleave', handleBrowserDragLeave);
      window.addEventListener('drop', handleBrowserDrop);
    }
  });

  onDestroy(() => {
    app.destroy();
    delete (window as BackBridgeWindow).__AI_STUDIO_EXPORTER_HANDLE_BACK__;
    window.removeEventListener('keydown', handleAppShortcuts);
    window.removeEventListener('touchstart', handleTouchStart);
    window.removeEventListener('touchmove', handleTouchMove);
    window.removeEventListener('touchend', handleTouchEnd);
    window.removeEventListener('touchcancel', handleTouchCancel);
    if (unlistenDragDrop) {
      unlistenDragDrop();
      unlistenDragDrop = null;
    }
    if (!api.isTauriRuntime()) {
      window.removeEventListener('dragenter', handleBrowserDragEnter);
      window.removeEventListener('dragover', handleBrowserDragOver);
      window.removeEventListener('dragleave', handleBrowserDragLeave);
      window.removeEventListener('drop', handleBrowserDrop);
    }
  });
</script>

{#if app.mode === 'antigravity'}
  <AntigravityShell />
{:else}
  <AiStudioShell />
{/if}

<GlobalSearchModal />
<ExportModal />
<SettingsModal />

{#if dragActive}
  <div class="drop-overlay" role="status" aria-live="polite">
    <div class="drop-overlay-card">
      <div class="drop-overlay-title">{app.t.dropOverlayTitle}</div>
      <div class="drop-overlay-hint">{app.t.dropOverlayHint}</div>
    </div>
  </div>
{/if}

{#if app.progress}
  <div class="exp-progress-card" role="status" aria-live="polite">
    <div class="exp-progress-top">
      <span class="exp-progress-title">
        {app.progress.kind === 'import' ? app.t.importingTitle : app.t.exportingTitle}
      </span>
      <span class="exp-progress-count">
        {#if app.progress.total !== null}
          {app.progress.current} / {app.progress.total}
          {#if progressPct !== null}
            ({progressPct}%)
          {/if}
        {:else}
          {app.progress.current}
        {/if}
      </span>
    </div>
    {#if app.progress.label}
      <div class="exp-progress-label" title={app.progress.label}>{app.progress.label}</div>
    {/if}
    <div class="exp-progress-track">
      <div
        class="exp-progress-fill"
        class:indeterminate={progressPct === null}
        style={progressPct !== null ? `width: ${progressPct}%` : ''}
      ></div>
    </div>
  </div>
{/if}

{#if app.toastMessage}
  <div class="exp-toast" role="status" aria-live="polite">{app.toastMessage}</div>
{/if}

<style>
  .drop-overlay {
    position: fixed;
    inset: 0;
    background: var(--bg-backdrop);
    display: flex;
    align-items: center;
    justify-content: center;
    padding: 24px;
    z-index: 250;
    pointer-events: none;
  }

  .drop-overlay-card {
    max-width: 460px;
    width: 100%;
    padding: 28px 24px;
    border-radius: var(--radius-lg);
    background: var(--bg-modal);
    border: 2px dashed var(--accent-primary);
    text-align: center;
    display: flex;
    flex-direction: column;
    gap: 8px;
  }

  .drop-overlay-title {
    font-size: var(--text-md);
    font-weight: var(--font-weight-medium);
    color: var(--text-primary);
  }

  .drop-overlay-hint {
    font-size: var(--text-xs);
    color: var(--text-muted);
    line-height: 1.5;
  }

  .exp-progress-card {
    position: fixed;
    bottom: 64px;
    right: 22px;
    width: 280px;
    max-width: calc(100vw - 32px);
    background: var(--bg-modal);
    border: 1px solid var(--border-input);
    border-radius: var(--radius-md);
    padding: 10px 12px;
    z-index: 210;
    display: flex;
    flex-direction: column;
    gap: 6px;
  }

  .exp-progress-top {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 8px;
    font-size: var(--text-xs);
  }

  .exp-progress-title {
    color: var(--text-primary);
    font-weight: var(--font-weight-medium);
  }

  .exp-progress-count {
    color: var(--text-muted);
    font-variant-numeric: tabular-nums;
    flex-shrink: 0;
  }

  .exp-progress-label {
    font-size: var(--text-xs);
    color: var(--text-secondary);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .exp-progress-track {
    height: 4px;
    border-radius: var(--radius-pill);
    background: var(--bg-input);
    overflow: hidden;
  }

  .exp-progress-fill {
    height: 100%;
    background: var(--accent-primary);
    border-radius: var(--radius-pill);
    transition: width var(--transition-fast);
  }

  .exp-progress-fill.indeterminate {
    width: 40%;
    animation: exp-progress-slide 1.1s ease-in-out infinite;
  }

  @keyframes exp-progress-slide {
    0% {
      transform: translateX(-100%);
    }
    100% {
      transform: translateX(300%);
    }
  }

  .exp-toast {
    position: fixed;
    bottom: 22px;
    right: 22px;
    max-width: calc(100vw - 32px);
    background: var(--bg-modal);
    border: 1px solid var(--border-input);
    color: var(--text-primary);
    font-size: var(--text-xs);
    padding: 8px 14px;
    border-radius: var(--radius-md);
    z-index: 200;
    word-break: break-word;
  }

  @media (max-width: 767px) {
    .exp-progress-card {
      left: 16px;
      right: 16px;
      width: auto;
      bottom: calc(max(16px, env(safe-area-inset-bottom, 0px)) + 48px);
    }

    .exp-toast {
      left: 16px;
      right: 16px;
      bottom: max(16px, env(safe-area-inset-bottom, 0px));
    }
  }
</style>
