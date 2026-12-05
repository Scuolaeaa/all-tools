<script lang="ts">
  import { api, type MediaInfo } from '../lib/api';
  import { time } from '../lib/format';
  import { deps, jobs, settings, toast } from '../lib/state.svelte';
  import ActionBar from '../lib/components/ActionBar.svelte';
  import DepBanner from '../lib/components/DepBanner.svelte';
  import MediaSource from '../lib/components/MediaSource.svelte';
  import RangeBar from '../lib/components/RangeBar.svelte';
  import Results from '../lib/components/Results.svelte';
  import Segmented from '../lib/components/Segmented.svelte';

  let path = $state<string | null>(null);
  let info = $state<MediaInfo | null>(null);
  let current = $state(0);
  let start = $state(0);
  let end = $state(5);
  let fps = $state(15);
  let width = $state(480);
  let busy = $state(false);

  let lastPath: string | null = null;
  $effect(() => {
    if (path !== lastPath && info) {
      lastPath = path;
      start = 0;
      end = Math.min(info.duration, 5);
    }
  });

  const duration = $derived(Math.max(end - start, 0));
  // Kabaca tahmin: piksel × kare × ~0.12 bayt (palet + LZW)
  const estimate = $derived.by(() => {
    if (!info) return null;
    const w = width || info.width;
    const h = (w / (info.width || 1)) * info.height;
    return (w * h * fps * duration * 0.12) / 1048576;
  });

  async function start_() {
    if (!path) return;
    busy = true;
    try {
      await api.mediaGif({ input: path, start, duration, fps, width, outputDir: settings.convertOut() });
      jobs.started();
    } catch (e) {
      toast.error(e);
    } finally {
      busy = false;
    }
  }
</script>

<DepBanner need={['ffmpeg']} />

<MediaSource bind:path bind:info bind:currentTime={current} videoOnly />

{#if info}
  <section class="card stack fade-in">
    <RangeBar bind:start bind:end duration={info.duration} {current} onseek={(t) => (current = t)} />
    <div class="row small muted">
      <span>{time(start, true)} → {time(end, true)}</span>
      <span>· {duration.toFixed(1)} sn</span>
      {#if duration > 15}<span class="badge warn">Uzun GIF'ler çok büyük olur</span>{/if}
    </div>
    <div class="grid-2">
      <div class="field">
        <span class="label">Kare hızı</span>
        <Segmented bind:value={fps} options={[10, 15, 20, 25, 30].map((v) => ({ value: v, label: `${v} fps` }))} />
      </div>
      <div class="field">
        <span class="label">Genişlik</span>
        <Segmented
          bind:value={width}
          options={[
            { value: 320, label: '320' },
            { value: 480, label: '480' },
            { value: 640, label: '640' },
            { value: 800, label: '800' },
            { value: 0, label: 'Orijinal' },
          ]}
        />
      </div>
    </div>
    {#if estimate != null}
      <p class="small faint">Tahmini boyut: ~{estimate < 1 ? `${Math.round(estimate * 1024)} KB` : `${estimate.toFixed(1)} MB`} · Videoya özel 256 renklik palet kullanılır.</p>
    {/if}
  </section>
{/if}

<Results tools={['gif']} image />

<ActionBar label="GIF oluştur" icon="repeat" disabled={!path || !deps.has('ffmpeg') || duration <= 0} {busy} onclick={start_} />
