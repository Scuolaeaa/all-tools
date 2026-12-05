<script lang="ts">
  import { toast } from '../state.svelte';
  import Icon from './Icon.svelte';
</script>

<div class="toasts">
  {#each toast.list as t (t.id)}
    <div class="toast {t.kind}" role="status">
      <Icon name={t.kind === 'error' ? 'alert' : t.kind === 'success' ? 'check' : 'sparkles'} size={16} />
      <span class="selectable">{t.text}</span>
      <button class="x" aria-label="Kapat" onclick={() => toast.dismiss(t.id)}><Icon name="x" size={13} /></button>
    </div>
  {/each}
</div>

<style>
  .toasts { position: fixed; left: 50%; bottom: 22px; transform: translateX(-50%); display: flex; flex-direction: column; gap: 8px; z-index: 100; align-items: center; pointer-events: none; }
  .toast {
    pointer-events: auto;
    display: flex;
    align-items: flex-start;
    gap: 10px;
    max-width: 560px;
    padding: 10px 10px 10px 14px;
    border-radius: 12px;
    background: var(--panel-3);
    border: 1px solid var(--border-2);
    box-shadow: var(--shadow);
    font-size: 13px;
    animation: pop 0.25s var(--ease);
  }
  .toast :global(.icon) { margin-top: 1px; }
  .toast.error { border-color: color-mix(in srgb, var(--err) 40%, transparent); }
  .toast.error :global(.icon:first-child) { color: var(--err); }
  .toast.success :global(.icon:first-child) { color: var(--ok); }
  span { white-space: pre-wrap; word-break: break-word; }
  .x { border: 0; background: none; color: var(--text-3); cursor: pointer; padding: 2px; border-radius: 4px; }
  .x:hover { color: var(--text); }
  @keyframes pop { from { opacity: 0; transform: translateY(8px) scale(0.98); } }
</style>
