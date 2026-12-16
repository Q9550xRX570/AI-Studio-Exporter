<script lang="ts">
  import { onDestroy, onMount } from 'svelte';
  import { app } from './lib/appState.svelte';
  import AiStudioShell from './components/aistudio/AiStudioShell.svelte';
  import AntigravityShell from './components/antigravity/AntigravityShell.svelte';
  import ExportModal from './components/shared/ExportModal.svelte';
  import GlobalSearchModal from './components/shared/GlobalSearchModal.svelte';
  import SettingsModal from './components/shared/SettingsModal.svelte';

  onMount(() => {
    void app.init();
  });

  onDestroy(() => {
    app.destroy();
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
    background: var(--bg-modal);
    border: 1px solid var(--border-input);
    color: var(--text-primary);
    font-size: var(--text-xs);
    padding: 8px 14px;
    border-radius: var(--radius-md);
    z-index: 200;
  }
</style>
