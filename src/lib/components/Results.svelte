<script lang="ts">
  // Bir aracın son çıktılarını küçük önizlemelerle gösterir.
  import { convertFileSrc } from '@tauri-apps/api/core';
  import { api } from '../api';
  import { fileName } from '../format';
  import { jobs, toast } from '../state.svelte';
  import Icon from './Icon.svelte';

  interface Props { tools: string[]; title?: string; image?: boolean; limit?: number; checker?: boolean }
  let { tools, title = 'Son sonuçlar', image = false, limit = 12, checker = false }: Props = $props();

  const outputs = $derived(
    jobs
      .byTool(...tools)
      .filter((j) => j.state === 'done')
      .flatMap((j) => j.outputs)
      .slice(0, limit),
  );
</script>

{#if outputs.length}
  <div class="stack-sm fade-in">
    <div class="card-title" style="margin:0">{title}</div>
    {#if image}
      <div class="grid">
        {#each outputs as o (o)}
          <div class="tile">
            <button class="thumb" class:checker title="Aç" onclick={() => api.open(o).catch((e) => toast.error(e))}>
              <img src={convertFileSrc(o)} alt={fileName(o)} loading="lazy" />
            </button>
            <div class="cap">
              <span class="ellipsis small">{fileName(o)}</span>
              <button class="btn ghost sm icon" title="Klasörde göster" onclick={() => api.reveal(o)}><Icon name="folder-open" size={14} /></button>
            </div>
          </div>
        {/each}
      </div>
    {:else}
      <div class="rows">
        {#each outputs as o (o)}
          <div class="row-item">
            <Icon name="check" size={15} class="ok" />
            <button class="lnk ellipsis" onclick={() => api.open(o).catch((e) => toast.error(e))}>{fileName(o)}</button>
            <button class="btn ghost sm icon" title="Klasörde göster" onclick={() => api.reveal(o)}><Icon name="folder-open" size={14} /></button>
          </div>
        {/each}
      </div>
    {/if}
  </div>
{/if}

<style>
  .grid { display: grid; grid-template-columns: repeat(auto-fill, minmax(150px, 1fr)); gap: 10px; }
  .tile { border: 1px solid var(--border); border-radius: var(--r); overflow: hidden; background: var(--panel); }
  .thumb { display: block; width: 100%; aspect-ratio: 1; border: 0; padding: 8px; cursor: pointer; background-color: var(--panel-2); }
  .thumb img { width: 100%; height: 100%; object-fit: contain; display: block; }
  .cap { display: flex; align-items: center; gap: 4px; padding: 4px 4px 4px 10px; }
  .cap span { flex: 1; }
  .rows { border: 1px solid var(--border); border-radius: var(--r); background: var(--panel); }
  .row-item { display: flex; align-items: center; gap: 8px; padding: 4px 6px 4px 12px; }
  .row-item + .row-item { border-top: 1px solid var(--border); }
  .row-item :global(.ok) { color: var(--ok); }
  .lnk { flex: 1; text-align: left; border: 0; background: none; padding: 4px; color: var(--text); cursor: pointer; font-size: 13px; }
  .lnk:hover { color: var(--accent); }
</style>
