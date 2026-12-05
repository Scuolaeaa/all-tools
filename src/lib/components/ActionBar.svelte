<script lang="ts">
  import type { Snippet } from 'svelte';
  import { nav, settings } from '../state.svelte';
  import Icon from './Icon.svelte';

  interface Props {
    /** convert: kaynağın yanına ya da seçilen klasör; download: her zaman klasör */
    kind?: 'convert' | 'download';
    label: string;
    icon?: string;
    disabled?: boolean;
    busy?: boolean;
    onclick: () => void;
    extra?: Snippet;
  }
  let { kind = 'convert', label, icon = 'arrow', disabled = false, busy = false, onclick, extra }: Props = $props();

  const dest = $derived(
    kind === 'convert' && settings.nextToSource ? 'Kaynak dosyanın yanına' : settings.outputDir || settings.defaultDir || '…',
  );
</script>

<div class="bar">
  <button class="dest" title="Çıktı konumunu değiştir" onclick={() => nav.go('settings')}>
    <Icon name="folder" size={15} />
    <span class="ellipsis">{dest}</span>
  </button>
  <div class="spacer"></div>
  {@render extra?.()}
  <button class="btn primary lg" disabled={disabled || busy} {onclick}>
    {#if busy}<span class="spin"></span>{:else}<Icon name={icon} size={17} />{/if}
    {label}
  </button>
</div>

<style>
  .bar {
    position: sticky;
    bottom: 0;
    display: flex;
    align-items: center;
    gap: 12px;
    padding: 14px 0 18px;
    margin-top: 4px;
    background: linear-gradient(to top, var(--bg) 70%, transparent);
    z-index: 2;
  }
  .dest {
    display: flex;
    align-items: center;
    gap: 8px;
    min-width: 0;
    max-width: 60%;
    padding: 6px 10px;
    border-radius: var(--r-sm);
    border: 0;
    background: transparent;
    color: var(--text-3);
    font-size: 12.5px;
    cursor: pointer;
  }
  .dest:hover { background: var(--panel); color: var(--text-2); }
  .spin { width: 15px; height: 15px; border-radius: 50%; border: 2px solid currentColor; border-right-color: transparent; animation: spin 0.7s linear infinite; }
  @keyframes spin { to { transform: rotate(360deg); } }
</style>
