<script lang="ts">
  import { api, type MediaInfo } from '../lib/api';
  import { bytes } from '../lib/format';
  import { deps, jobs, settings, toast } from '../lib/state.svelte';
  import ActionBar from '../lib/components/ActionBar.svelte';
  import DepBanner from '../lib/components/DepBanner.svelte';
  import MediaSource from '../lib/components/MediaSource.svelte';
  import Results from '../lib/components/Results.svelte';
  import Segmented from '../lib/components/Segmented.svelte';

  let path = $state<string | null>(null);
  let info = $state<MediaInfo | null>(null);
  let preset = $state<number>(10);
  let custom = $state(20);
  let maxHeight = $state(0);
  let busy = $state(false);

  const PRESETS = [
    { value: 8, label: '8 MB', hint: 'Discord (eski)' },
    { value: 10, label: '10 MB', hint: 'Discord' },
    { value: 16, label: '16 MB', hint: 'WhatsApp' },
    { value: 25, label: '25 MB', hint: 'E-posta' },
    { value: 50, label: '50 MB', hint: 'Discord Nitro Basic' },
    { value: 100, label: '100 MB' },
    { value: -1, label: 'Özel' },
  ];

  const target = $derived(preset === -1 ? custom : preset);
  // Rust tarafındaki hesapla aynı mantık (tahmini gösterim için)
  const plan = $derived.by(() => {
    if (!info || info.duration <= 0) return null;
    const total = ((target * 8192) / info.duration) * 0.96;
    const audio = !info.hasAudio ? 0 : total < 400 ? 48 : total < 1000 ? 96 : 128;
    const video = total - audio;
    const autoH = video < 400 ? 480 : video < 1200 ? 720 : video < 3500 ? 1080 : Infinity;
    const h = Math.min(maxHeight || Infinity, autoH);
    const outH = info.height > h ? h : info.height;
    return { video, audio, outH, tooSmall: video < 60, bigger: target * 1048576 >= info.size };
  });

  async function start() {
    if (!path) return;
    busy = true;
    try {
      await api.mediaCompress({ input: path, targetMb: target, maxHeight: maxHeight || null, outputDir: settings.convertOut() });
      jobs.started();
    } catch (e) {
      toast.error(e);
    } finally {
      busy = false;
    }
  }
</script>

<DepBanner need={['ffmpeg']} />

<MediaSource bind:path bind:info videoOnly player={false} />

<section class="card stack">
  <div class="field">
    <span class="label">Hedef boyut</span>
    <div class="row-wrap">
      {#each PRESETS as p (p.value)}
        <button class="chip" class:on={preset === p.value} title={p.hint} onclick={() => (preset = p.value)}>
          {p.label}{#if p.hint}<span class="faint small">{p.hint}</span>{/if}
        </button>
      {/each}
    </div>
    {#if preset === -1}
      <div class="row" style="margin-top:4px">
        <input class="input input-num" type="number" min="1" step="1" bind:value={custom} />
        <span class="muted">MB</span>
      </div>
    {/if}
  </div>
  <div class="field">
    <span class="label">En fazla çözünürlük</span>
    <Segmented
      bind:value={maxHeight}
      options={[
        { value: 0, label: 'Otomatik' },
        { value: 1080, label: '1080p' },
        { value: 720, label: '720p' },
        { value: 480, label: '480p' },
      ]}
    />
    <span class="hint">Otomatik: hedef boyut küçüldükçe çözünürlük düşürülür, böylece görüntü bloklaşmaz.</span>
  </div>

  {#if plan && info}
    <div class="divider"></div>
    {#if plan.tooSmall}
      <p class="warn">Bu video ({Math.round(info.duration)} sn) için hedef çok küçük. Daha büyük bir boyut seçin ya da videoyu önce kesin.</p>
    {:else}
      <div class="plan">
        <div><span class="faint small">Şu an</span><strong>{bytes(info.size)}</strong></div>
        <div><span class="faint small">Hedef</span><strong>≤ {target} MB</strong></div>
        <div><span class="faint small">Video</span><strong>{Math.round(plan.video)} kbps</strong></div>
        <div><span class="faint small">Çözünürlük</span><strong>{plan.outH}p</strong></div>
      </div>
      {#if plan.bigger}<p class="small faint">Video zaten bu boyuttan küçük; sıkıştırmaya gerek olmayabilir.</p>{/if}
      <p class="small faint">İki geçişli kodlama ile hedef boyuta mümkün olan en yüksek kalitede sığdırılır.</p>
    {/if}
  {/if}
</section>

<Results tools={['video-compress']} />

<ActionBar label="Sıkıştır" icon="shrink" disabled={!path || !deps.has('ffmpeg') || !!plan?.tooSmall} {busy} onclick={start} />

<style>
  .chip { gap: 8px; }
  .plan { display: grid; grid-template-columns: repeat(4, 1fr); gap: 10px; }
  .plan div { display: flex; flex-direction: column; gap: 2px; padding: 10px 12px; border-radius: var(--r); background: var(--panel-2); }
  .plan strong { font-size: 15px; font-variant-numeric: tabular-nums; }
  .warn { color: var(--warn); font-size: 13px; }
</style>
