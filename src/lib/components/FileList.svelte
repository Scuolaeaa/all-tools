<script lang="ts">
  import type { FileEntry } from '../api';
  import { bytes } from '../format';
  import Icon from './Icon.svelte';

  interface Props { files: FileEntry[]; icon?: string }
  let { files = $bindable(), icon = 'film' }: Props = $props();

  const total = $derived(files.reduce((s, f) => s + f.size, 0));

  function remove(path: string) {
    files = files.filter((f) => f.path !== path);
  }
</script>

{#if files.length}
  <div class="list fade-in">
    <div class="head">
      <span><strong>{files.length}</strong> dosya · {bytes(total)}</span>
      <button class="btn ghost sm" onclick={() => (files = [])}><Icon name="trash" size={14} /> Temizle</button>
    </div>
    <div class="rows">
      {#each files as f (f.path)}
        <div class="item">
          <Icon name={icon} size={16} class="faint" />
          <span class="name ellipsis" title={f.path}>{f.name}</span>
          <span class="size faint small">{bytes(f.size)}</span>
          <button class="btn ghost sm icon" title="Kaldır" onclick={() => remove(f.path)}><Icon name="x" size={14} /></button>
        </div>
      {/each}
    </div>
  </div>
{/if}

<style>
  .list { border: 1px solid var(--border); border-radius: var(--r-lg); background: var(--panel); overflow: hidden; }
  .head { display: flex; align-items: center; justify-content: space-between; padding: 8px 8px 8px 14px; border-bottom: 1px solid var(--border); color: var(--text-2); font-size: 12.5px; }
  .rows { max-height: 236px; overflow-y: auto; }
  .item { display: flex; align-items: center; gap: 10px; padding: 6px 8px 6px 14px; }
  .item + .item { border-top: 1px solid var(--border); }
  .item:hover { background: var(--panel-2); }
  .name { flex: 1; }
  .size { font-variant-numeric: tabular-nums; }
</style>
