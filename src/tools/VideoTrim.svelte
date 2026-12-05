<script lang="ts">
  import { api, type MediaInfo } from '../lib/api';
  import { time } from '../lib/format';
  import { deps, jobs, settings, toast } from '../lib/state.svelte';
  import ActionBar from '../lib/components/ActionBar.svelte';
  import DepBanner from '../lib/components/DepBanner.svelte';
  import Icon from '../lib/components/Icon.svelte';
  import MediaSource from '../lib/components/MediaSource.svelte';
  import RangeBar from '../lib/components/RangeBar.svelte';
  import Results from '../lib/components/Results.svelte';
  import TimeInput from '../lib/components/TimeInput.svelte';
  import Toggle from '../lib/components/Toggle.svelte';

  let path = $state<string | null>(null);
  let info = $state<MediaInfo | null>(null);
  let current = $state(0);
  let start = $state(0);
  let end = $state(0);
  let precise = $state(false);
  let busy = $state(false);
  let grabbing = $state(false);

  // Yeni dosyada aralığı sıfırla
  let lastPath: string | null = null;
  $effect(() => {
    if (path !== lastPath && info) {
      lastPath = path;
      start = 0;
      end = info.duration;
    }
  });

  async function trim() {
    if (!path) return;
    busy = true;
    try {
      await api.mediaTrim({ input: path, start, end, precise, outputDir: settings.convertOut() });
      jobs.started();
    } catch (e) {
      toast.error(e);
    } finally {
      busy = false;
    }
  }

  async function grab() {
    if (!path) return;
    grabbing = true;
    try {
      const p = await api.mediaFrame(path, current, settings.convertOut());
      toast.show(`Kare kaydedildi: ${p.split(/[\\/]/).pop()}`, 'success');
    } catch (e) {
      toast.error(e);
    } finally {
      grabbing = false;
    }
  }
</script>

<DepBanner need={['ffmpeg']} />

<MediaSource bind:path bind:info bind:currentTime={current} />

{#if info && path}
  <section class="card stack fade-in">
    <RangeBar bind:start bind:end duration={info.duration} {current} onseek={(t) => (current = t)} />
    <div class="row-wrap" style="align-items:flex-end;gap:12px">
      <TimeInput label="Başlangıç" bind:value={start} max={end} />
      <button class="btn sm" title="Oynatıcının şu anki konumu" onclick={() => (start = Math.min(current, end - 0.1))}>↦ Şu an</button>
      <TimeInput label="Bitiş" bind:value={end} max={info.duration} />
      <button class="btn sm" onclick={() => (end = Math.max(current, start + 0.1))}>Şu an ↤</button>
      <div class="spacer"></div>
      <div class="dur">
        <span class="small faint">Süre</span>
        <strong class="mono">{time(Math.max(end - start, 0), true)}</strong>
      </div>
    </div>
    <div class="divider"></div>
    <Toggle
      bind:checked={precise}
      label="Kare hassasiyetinde kes"
      desc={precise
        ? 'Video yeniden kodlanır: tam istenen karede başlar ama daha yavaştır.'
        : 'Yeniden kodlamadan, kayıpsız ve anında keser. Başlangıç en yakın anahtar kareye (birkaç saniye içinde) kayabilir.'}
    />
  </section>
{/if}

<Results tools={['video-trim']} />

<ActionBar label="Kes ve kaydet" icon="scissors" disabled={!path || !deps.has('ffmpeg') || end - start <= 0} {busy} onclick={trim}>
  {#snippet extra()}
    {#if info?.hasVideo}
      <button class="btn lg" disabled={grabbing} onclick={grab}><Icon name="camera" size={16} /> Bu kareyi kaydet</button>
    {/if}
  {/snippet}
</ActionBar>

<style>
  .dur { display: flex; flex-direction: column; align-items: flex-end; gap: 2px; }
  .dur strong { font-size: 16px; }
</style>
