<script lang="ts">
  import { convertFileSrc } from '@tauri-apps/api/core';
  import { readText } from '../lib/clipboard';
  import { api, type Thumb } from '../lib/api';
  import { deps, settings, toast } from '../lib/state.svelte';
  import Icon from '../lib/components/Icon.svelte';
  import Segmented from '../lib/components/Segmented.svelte';

  let url = $state('');
  let thumbs = $state<Thumb[]>([]);
  let loading = $state(false);
  let error = $state('');
  let format = $state('original');
  let saving = $state<string | null>(null);
  let saved = $state<string[]>([]);

  const isYoutube = $derived(/youtu\.?be|^[A-Za-z0-9_-]{11}$/.test(url.trim()));

  async function lookup() {
    if (!url.trim()) return;
    loading = true;
    error = '';
    thumbs = [];
    try {
      thumbs = await api.thumbLookup(url.trim());
    } catch (e) {
      error = String(e);
    } finally {
      loading = false;
    }
  }

  async function paste() {
    const t = (await readText())?.trim();
    if (t) {
      url = t;
      lookup();
    }
  }

  async function save(t: Thumb) {
    saving = t.url;
    try {
      const p = await api.saveImageUrl(t.url, format, 'kucuk-resim', settings.downloadOut());
      saved = [p, ...saved];
      toast.show('Kaydedildi', 'success');
    } catch (e) {
      toast.error(e);
    } finally {
      saving = null;
    }
  }
</script>

<div class="urlbox">
  <Icon name="link" size={18} class="faint" />
  <input
    class="url"
    placeholder="YouTube ya da başka bir video bağlantısı"
    bind:value={url}
    onkeydown={(e) => e.key === 'Enter' && lookup()}
    spellcheck="false"
  />
  <button class="btn sm" onclick={paste}><Icon name="clipboard" size={14} /> Yapıştır</button>
  <button class="btn primary sm" disabled={!url.trim() || loading} onclick={lookup}><Icon name="search" size={14} /> Bul</button>
</div>

{#if url.trim() && !isYoutube && !deps.has('yt-dlp')}
  <p class="small faint">YouTube dışındaki siteler için yt-dlp gerekir (Ayarlar → Bileşenler).</p>
{/if}

{#if error}
  <div class="err"><Icon name="alert" size={16} /> <span class="selectable">{error}</span></div>
{/if}

{#if loading}
  <div class="grid">
    {#each [0, 1, 2] as i (i)}<div class="tile sk"></div>{/each}
  </div>
{:else if thumbs.length}
  <section class="stack-sm fade-in">
    <div class="row">
      <span class="card-title" style="margin:0">{thumbs.length} görsel bulundu</span>
      <div class="spacer"></div>
      <span class="small faint">Kaydetme formatı</span>
      <Segmented
        bind:value={format}
        options={[
          { value: 'original', label: 'Orijinal' },
          { value: 'jpg', label: 'JPG' },
          { value: 'png', label: 'PNG' },
          { value: 'webp', label: 'WEBP' },
        ]}
      />
    </div>
    <div class="grid">
      {#each thumbs as t, i (t.url)}
        <div class="tile" class:best={i === 0}>
          <img src={t.url} alt={t.label} referrerpolicy="no-referrer" loading="lazy" />
          <div class="cap">
            <span class="small">{t.label}</span>
            {#if i === 0}<span class="badge accent">En iyi</span>{/if}
            <div class="spacer"></div>
            <button class="btn sm" class:primary={i === 0} disabled={saving !== null} onclick={() => save(t)}>
              <Icon name="download" size={14} /> {saving === t.url ? 'Kaydediliyor…' : 'Kaydet'}
            </button>
          </div>
        </div>
      {/each}
    </div>
  </section>
{:else if !error}
  <div class="card empty">
    <div class="stack-sm" style="align-items:center">
      <Icon name="monitor-play" size={30} />
      <span>Bir video bağlantısı yapıştırın; kapak görselinin tüm boyutlarını göstereyim.</span>
    </div>
  </div>
{/if}

{#if saved.length}
  <div class="stack-sm">
    <div class="card-title" style="margin:0">Kaydedilenler</div>
    <div class="saved">
      {#each saved as p (p)}
        <button class="sv" title="Aç" onclick={() => api.open(p).catch((e) => toast.error(e))}>
          <img src={convertFileSrc(p)} alt="" />
        </button>
      {/each}
    </div>
  </div>
{/if}

<style>
  .urlbox { display: flex; align-items: center; gap: 8px; padding: 6px 6px 6px 14px; border-radius: 14px; background: var(--panel); border: 1px solid var(--border-2); }
  .urlbox:focus-within { border-color: var(--accent-line); box-shadow: 0 0 0 3px var(--accent-soft); }
  .url { flex: 1; min-width: 0; height: 38px; border: 0; outline: 0; background: none; font-size: 14.5px; }
  .url::placeholder { color: var(--text-3); }
  .grid { display: grid; grid-template-columns: repeat(auto-fill, minmax(260px, 1fr)); gap: 12px; }
  .tile { border-radius: var(--r-lg); overflow: hidden; border: 1px solid var(--border); background: var(--panel); }
  .tile.best { border-color: var(--accent-line); }
  .tile img { display: block; width: 100%; aspect-ratio: 16/9; object-fit: cover; background: var(--panel-3); }
  .tile.sk { aspect-ratio: 16/11; background: linear-gradient(90deg, var(--panel), var(--panel-3), var(--panel)); background-size: 200% 100%; animation: sh 1.2s linear infinite; }
  @keyframes sh { from { background-position: 200% 0; } to { background-position: -200% 0; } }
  .cap { display: flex; align-items: center; gap: 8px; padding: 8px 8px 8px 12px; }
  .saved { display: flex; gap: 8px; flex-wrap: wrap; }
  .sv { width: 120px; aspect-ratio: 16/9; padding: 0; border: 1px solid var(--border); border-radius: 8px; overflow: hidden; cursor: pointer; background: var(--panel-3); }
  .sv img { width: 100%; height: 100%; object-fit: cover; display: block; }
  .sv:hover { border-color: var(--accent-line); }
  .err { display: flex; gap: 10px; padding: 12px 14px; border-radius: var(--r); background: color-mix(in srgb, var(--err) 9%, transparent); color: var(--err); font-size: 12.5px; white-space: pre-wrap; }
</style>
