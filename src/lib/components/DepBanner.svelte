<script lang="ts">
  import type { DepId } from '../api';
  import { deps, jobs } from '../state.svelte';
  import Icon from './Icon.svelte';

  interface Props { need: DepId[]; optional?: DepId[] }
  let { need, optional = [] }: Props = $props();

  const INFO: Record<DepId, { name: string; why: string; size: string }> = {
    ffmpeg: { name: 'FFmpeg', why: 'video ve ses işlemek için', size: '~140 MB' },
    'yt-dlp': { name: 'yt-dlp', why: 'video sitelerinden indirmek için', size: '~18 MB' },
    'gallery-dl': { name: 'gallery-dl', why: 'fotoğraf ve galerileri indirmek için', size: '~14 MB' },
  };

  const missing = $derived(deps.loaded ? need.filter((d) => !deps.has(d)) : []);
  const missingOpt = $derived(deps.loaded ? optional.filter((d) => !deps.has(d)) : []);
</script>

{#each [...missing.map((d) => [d, true] as const), ...missingOpt.map((d) => [d, false] as const)] as [d, required] (d)}
  {@const job = jobs.get(deps.installing[d])}
  <div class="banner fade-in" class:soft={!required}>
    <div class="ic"><Icon name="box" size={18} /></div>
    <div class="body">
      <strong>{INFO[d].name} {required ? 'gerekli' : 'önerilir'}</strong>
      <span>
        {#if required}
          Bu araç {INFO[d].why} {INFO[d].name} kullanır.
        {:else}
          En yüksek kalite ve MP3 dönüştürme için {INFO[d].name} kurun.
        {/if}
        Tek tıkla indirilir ({INFO[d].size}).
      </span>
      {#if job}
        <div class="progress" class:indeterminate={job.progress == null}>
          <i style:width="{(job.progress ?? 0) * 100}%"></i>
        </div>
        <span class="small faint">{job.message ?? 'Başlatılıyor…'}</span>
      {/if}
    </div>
    {#if !job}
      <button class="btn primary sm" onclick={() => deps.install(d)}>
        <Icon name="download" size={15} /> Kur
      </button>
    {/if}
  </div>
{/each}

<style>
  .banner {
    display: flex;
    align-items: center;
    gap: 14px;
    padding: 14px 16px;
    border-radius: var(--r-lg);
    border: 1px solid var(--accent-line);
    background: var(--accent-soft);
  }
  .banner.soft { border-color: var(--border); background: var(--panel); }
  .ic { display: grid; place-items: center; width: 36px; height: 36px; border-radius: 10px; background: var(--accent); color: var(--accent-text); flex-shrink: 0; }
  .soft .ic { background: var(--panel-3); color: var(--text-2); }
  .body { flex: 1; display: flex; flex-direction: column; gap: 4px; min-width: 0; }
  .body span { color: var(--text-2); font-size: 12.5px; }
  .progress { margin-top: 4px; }
</style>
