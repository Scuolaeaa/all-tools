<script lang="ts">
  // Tek medya dosyası seçimi + bilgi okuma + oynatıcı (kesici, sıkıştırıcı ve GIF araçları ortak kullanır).
  import { convertFileSrc } from '@tauri-apps/api/core';
  import { api, AUDIO_EXTS, VIDEO_EXTS, type MediaInfo } from '../api';
  import { bytes, fileName, time } from '../format';
  import { deps, toast } from '../state.svelte';
  import DropZone from './DropZone.svelte';
  import Icon from './Icon.svelte';

  interface Props {
    path: string | null;
    info: MediaInfo | null;
    currentTime?: number;
    videoOnly?: boolean;
    player?: boolean;
  }
  let {
    path = $bindable(),
    info = $bindable(),
    currentTime = $bindable(0),
    videoOnly = false,
    player = true,
  }: Props = $props();

  let loading = $state(false);
  let playable = $state(true);
  let el = $state<HTMLMediaElement>();

  async function load(p: string) {
    if (!deps.has('ffmpeg')) return toast.show('Önce FFmpeg kurulmalı', 'error');
    loading = true;
    try {
      const i = await api.probe(p);
      if (videoOnly && !i.hasVideo) throw 'Bu dosyada görüntü yok';
      path = p;
      info = i;
      playable = true;
      currentTime = 0;
    } catch (e) {
      toast.error(e);
    } finally {
      loading = false;
    }
  }

  export function seek(t: number) {
    if (el) el.currentTime = t;
    currentTime = t;
  }
</script>

<DropZone
  exts={videoOnly ? VIDEO_EXTS : [...VIDEO_EXTS, ...AUDIO_EXTS]}
  multiple={false}
  onfiles={(f) => load(f[0].path)}
  compact={!!info}
  title={info ? 'Başka bir dosya seçin' : loading ? 'Okunuyor…' : undefined}
/>

{#if path && info}
  <div class="src fade-in">
    {#if player}
      {#if info.hasVideo && playable}
        <!-- svelte-ignore a11y_media_has_caption -->
        <video
          bind:this={el}
          src={convertFileSrc(path)}
          bind:currentTime
          controls
          preload="metadata"
          onerror={() => (playable = false)}
        ></video>
      {:else if !info.hasVideo && playable}
        <div class="audio">
          <Icon name="music" size={28} />
          <audio bind:this={el} src={convertFileSrc(path)} bind:currentTime controls preload="metadata" onerror={() => (playable = false)}></audio>
        </div>
      {:else}
        <div class="noplay"><Icon name="film" size={24} /><span>Bu format önizlenemiyor (ör. MKV/AVI) — zamanları elle girebilirsiniz. İşlem yine de çalışır.</span></div>
      {/if}
    {/if}
    <div class="meta">
      <strong class="ellipsis" title={path}>{fileName(path)}</strong>
      <span class="row-wrap small muted">
        <span>{time(info.duration)}</span>
        <span>· {bytes(info.size)}</span>
        {#if info.hasVideo}<span>· {info.width}×{info.height}</span>{/if}
        {#if info.fps}<span>· {Math.round(info.fps * 100) / 100} fps</span>{/if}
        {#if info.vcodec}<span class="badge">{info.vcodec}</span>{/if}
        {#if info.acodec}<span class="badge">{info.acodec}</span>{/if}
      </span>
    </div>
  </div>
{/if}

<style>
  .src { border-radius: var(--r-lg); border: 1px solid var(--border); background: var(--panel); overflow: hidden; }
  video { display: block; width: 100%; max-height: 52vh; background: #000; }
  .audio { display: flex; align-items: center; gap: 14px; padding: 18px; color: var(--accent); }
  .audio audio { flex: 1; }
  .noplay { display: flex; gap: 12px; align-items: center; padding: 18px; color: var(--text-3); font-size: 12.5px; background: var(--panel-2); }
  .meta { display: flex; flex-direction: column; gap: 4px; padding: 12px 14px; }
</style>
