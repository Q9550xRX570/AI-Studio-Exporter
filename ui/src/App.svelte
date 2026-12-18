<script lang="ts">
  import { onDestroy, onMount } from 'svelte';
  import { app } from './lib/appState.svelte';
  import AiStudioShell from './components/aistudio/AiStudioShell.svelte';
  import AntigravityShell from './components/antigravity/AntigravityShell.svelte';
  import ExportModal from './components/shared/ExportModal.svelte';
  import GlobalSearchModal from './components/shared/GlobalSearchModal.svelte';
  import SettingsModal from './components/shared/SettingsModal.svelte';

  let swipeStartX = 0;
  let swipeStartY = 0;
  let swipeStartTime = 0;
  let swipeTracking = false;
  let swipeMode: 'open' | 'close' | null = null;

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

  onMount(() => {
    void app.init();
    window.addEventListener('touchstart', handleTouchStart, { passive: true });
    window.addEventListener('touchmove', handleTouchMove, { passive: true });
    window.addEventListener('touchend', handleTouchEnd, { passive: true });
    window.addEventListener('touchcancel', handleTouchCancel, { passive: true });
  });

  onDestroy(() => {
    app.destroy();
    window.removeEventListener('touchstart', handleTouchStart);
    window.removeEventListener('touchmove', handleTouchMove);
    window.removeEventListener('touchend', handleTouchEnd);
    window.removeEventListener('touchcancel', handleTouchCancel);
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

{#if app.toastMessage}
  <div class="exp-toast" role="status" aria-live="polite">{app.toastMessage}</div>
{/if}

<style>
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
    .exp-toast {
      left: 16px;
      right: 16px;
      bottom: max(16px, env(safe-area-inset-bottom, 0px));
    }
  }
</style>
