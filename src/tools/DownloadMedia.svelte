<script lang="ts">
  import { readText } from '../lib/clipboard';
  import { api, type UrlInfo } from '../lib/api';
  import { isUrl, time } from '../lib/format';
  import { deps, jobs, settings, toast } from '../lib/state.svelte';
  import ActionBar from '../lib/components/ActionBar.svelte';
  import DepBanner from '../lib/components/DepBanner.svelte';
  import Icon from '../lib/components/Icon.svelte';
  import Results from '../lib/components/Results.svelte';
  import Segmented from '../lib/components/Segmented.svelte';
  import Toggle from '../lib/components/Toggle.svelte';

  let url = $state('');
  let info = $state<UrlInfo | null>(null);
  let infoErr = $state('');
  let loading = $state(false);
  let mode = $state<'video' | 'audio'>('video');
  let quality = $state<number>(0);
  let container = $state('mp4');
  let audioFormat = $state('mp3');
  let playlist = $state(false);
  let subtitles = $state(false);
  let metadata = $state(true);
  let busy = $state(false);

  let reqSeq = 0;
  let timer: ReturnType<typeof setTimeout> | undefined;

  const hasListParam = $derived(/[?&]list=/.test(url));
  const qualityOpts = $derived.by(() => {
    const common = [2160, 1440, 1080, 720, 480, 360];
    const avail = info?.heights.length ? common.filter((h) => info!.heights.some((x) => x >= h)) : common;
    return [{ value: 0, label: 'En iyi' }, ...avail.map((h) => ({ value: h, label: h >= 2160 ? '4K' : h === 1440 ? '2K' : `${h}p` }))];
  });

  function scheduleInfo() {
    clearTimeout(timer);
    info = null;
    infoErr = '';
    if (!isUrl(url) || !deps.has('yt-dlp')) return;
    timer = setTimeout(fetchInfo, 500);
  }

  async function fetchInfo() {
    const my = ++reqSeq;
    loading = true;
    try {
      const r = await api.urlInfo(url.trim(), settings.cookieArg());
      if (my !== reqSeq) return;
      info = r;
      playlist = r.isPlaylist;
      if (!r.hasVideo) mode = 'audio';
    } catch (e) {
      if (my === reqSeq) infoErr = String(e);
    } finally {
      if (my === reqSeq) loading = false;
    }
  }

  async function paste() {
    const t = (await readText())?.trim();
    if (t) {
      url = t;
      scheduleInfo();
    }
  }

  async function start() {
    if (!isUrl(url)) return toast.show('Geçerli bir bağlantı girin', 'error');
    busy = true;
    try {
      await api.downloadMedia({
        url: url.trim(),
        mode,
        quality: quality || null,
        container,
        audioFormat,
        playlist: info?.isPlaylist ? true : playlist,
        subtitles,
        metadata,
        cookies: settings.cookieArg(),
        outputDir: settings.downloadOut(),
        title: info?.title ?? null,
      });
      jobs.started();
      url = '';
      info = null;
      infoErr = '';
      reqSeq++;
    } catch (e) {
      toast.error(e);
    } finally {
      busy = false;
    }
  }

  function onkey(e: KeyboardEvent) {
    if (e.key === 'Enter') start();
  }
</script>

<DepBanner need={['yt-dlp']} optional={['ffmpeg']} />

<div class="urlbox">
  <Icon name="link" size={18} class="faint" />
  <input
    class="url"
    placeholder="Video, şarkı ya da oynatma listesi bağlantısını yapıştırın"
    bind:value={url}
    oninput={scheduleInfo}
    onkeydown={onkey}
    spellcheck="false"
  />
  {#if url}
    <button class="btn ghost sm icon" title="Temizle" onclick={() => { url = ''; scheduleInfo(); }}><Icon name="x" size={15} /></button>
  {/if}
  <button class="btn sm" onclick={paste}><Icon name="clipboard" size={14} /> Yapıştır</button>
</div>

{#if loading}
  <div class="preview skeleton">
    <div class="thumb sk"></div>
    <div class="stack-sm" style="flex:1"><div class="sk line" style="width:70%"></div><div class="sk line" style="width:40%"></div></div>
  </div>
{:else if info}
  <div class="preview fade-in">
    {#if info.thumbnail}
      <img class="thumb" src={info.thumbnail} alt="" referrerpolicy="no-referrer" />
    {:else}
      <div class="thumb ph"><Icon name="film" size={26} /></div>
    {/if}
    <div class="pinfo">
      <strong class="ptitle">{info.title}</strong>
      <div class="row-wrap small muted">
        {#if info.site}<span class="badge">{info.site}</span>{/if}
        {#if info.uploader}<span>{info.uploader}</span>{/if}
        {#if info.duration}<span>· {time(info.duration)}</span>{/if}
        {#if info.isPlaylist}<span class="badge accent">Liste · {info.entries ?? '?'} öğe</span>{/if}
        {#if info.heights[0]}<span>· en fazla {info.heights[0]}p</span>{/if}
      </div>
    </div>
  </div>
{:else if infoErr}
  <div class="err fade-in"><Icon name="alert" size={16} /> <span class="selectable">{infoErr}</span></div>
{/if}

<section class="card stack">
  <Segmented
    full
    bind:value={mode}
    options={[
      { value: 'video', label: 'Video', disabled: info ? !info.hasVideo : false },
      { value: 'audio', label: 'Yalnızca ses' },
    ]}
  />
  {#if mode === 'video'}
    <div class="grid-2">
      <div class="field">
        <span class="label">Kalite</span>
        <Segmented bind:value={quality} options={qualityOpts} />
      </div>
      <div class="field">
        <span class="label">Format</span>
        <Segmented bind:value={container} options={[{ value: 'mp4', label: 'MP4' }, { value: 'mkv', label: 'MKV' }, { value: 'webm', label: 'WEBM' }]} />
      </div>
    </div>
  {:else}
    <div class="field">
      <span class="label">Ses formatı</span>
      <Segmented
        bind:value={audioFormat}
        options={[
          { value: 'mp3', label: 'MP3' },
          { value: 'm4a', label: 'M4A' },
          { value: 'opus', label: 'OPUS' },
          { value: 'flac', label: 'FLAC' },
          { value: 'wav', label: 'WAV' },
        ]}
      />
      <span class="hint">En yüksek kaynak kalitesiyle indirilir{audioFormat === 'mp3' ? ' (VBR ~245 kbps)' : ''}.</span>
    </div>
  {/if}
  <div class="divider"></div>
  {#if hasListParam && !info?.isPlaylist}
    <Toggle bind:checked={playlist} label="Tüm oynatma listesini indir" desc="Bağlantı bir listenin parçası. Kapalıysa yalnızca bu video indirilir." />
  {/if}
  <Toggle bind:checked={metadata} label="Başlık, kapak ve bölüm bilgilerini ekle" desc="Müzik çalarlarda kapak görseli ve sanatçı bilgisi görünür." />
  {#if mode === 'video'}
    <Toggle bind:checked={subtitles} label="Altyazıları ekle" desc="Varsa Türkçe ve İngilizce altyazılar videoya gömülür." />
  {/if}
</section>

<Results tools={['download-media', 'download-audio']} title="Son indirilenler" />

<ActionBar kind="download" label="İndir" icon="download" disabled={!isUrl(url) || !deps.has('yt-dlp')} {busy} onclick={start} />

<style>
  .urlbox {
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 6px 6px 6px 14px;
    border-radius: 14px;
    background: var(--panel);
    border: 1px solid var(--border-2);
    transition: border-color 0.15s, box-shadow 0.15s;
  }
  .urlbox:focus-within { border-color: var(--accent-line); box-shadow: 0 0 0 3px var(--accent-soft); }
  .url { flex: 1; min-width: 0; height: 38px; border: 0; outline: 0; background: none; font-size: 14.5px; }
  .url::placeholder { color: var(--text-3); }
  .preview { display: flex; gap: 14px; align-items: center; padding: 12px; border-radius: var(--r-lg); background: var(--panel); border: 1px solid var(--border); }
  .thumb { width: 168px; aspect-ratio: 16/9; object-fit: cover; border-radius: 9px; background: var(--panel-3); flex-shrink: 0; }
  .ph { display: grid; place-items: center; color: var(--text-3); }
  .pinfo { display: flex; flex-direction: column; gap: 8px; min-width: 0; }
  .ptitle { font-size: 14.5px; line-height: 1.35; display: -webkit-box; -webkit-line-clamp: 2; line-clamp: 2; -webkit-box-orient: vertical; overflow: hidden; }
  .sk { background: linear-gradient(90deg, var(--panel-2), var(--panel-3), var(--panel-2)); background-size: 200% 100%; animation: sh 1.2s linear infinite; border-radius: 6px; }
  .line { height: 12px; }
  @keyframes sh { from { background-position: 200% 0; } to { background-position: -200% 0; } }
  .err { display: flex; gap: 10px; align-items: flex-start; padding: 12px 14px; border-radius: var(--r); background: color-mix(in srgb, var(--err) 9%, transparent); color: var(--err); font-size: 12.5px; white-space: pre-wrap; }
</style>
