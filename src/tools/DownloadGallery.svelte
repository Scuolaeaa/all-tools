<script lang="ts">
  import { readText } from '../lib/clipboard';
  import { api } from '../lib/api';
  import { isUrl } from '../lib/format';
  import { deps, jobs, nav, settings, toast } from '../lib/state.svelte';
  import ActionBar from '../lib/components/ActionBar.svelte';
  import DepBanner from '../lib/components/DepBanner.svelte';
  import Icon from '../lib/components/Icon.svelte';
  import Results from '../lib/components/Results.svelte';

  let text = $state('');
  let busy = $state(false);

  const urls = $derived(
    text
      .split(/\s+/)
      .map((s) => s.trim())
      .filter(isUrl),
  );

  const SITES = ['Instagram', 'X / Twitter', 'Pinterest', 'Reddit', 'Tumblr', 'DeviantArt', 'Imgur', 'Pixiv', 'Flickr', 'ArtStation', 'Bluesky', 'Danbooru'];

  async function paste() {
    const t = (await readText())?.trim();
    if (t) text = text ? `${text}\n${t}` : t;
  }

  async function start() {
    busy = true;
    try {
      for (const url of urls) {
        await api.downloadGallery({ url, cookies: settings.cookieArg(), outputDir: settings.downloadOut() });
      }
      jobs.started();
      text = '';
    } catch (e) {
      toast.error(e);
    } finally {
      busy = false;
    }
  }
</script>

<DepBanner need={['gallery-dl']} />

<section class="card stack">
  <div class="row">
    <div class="card-title" style="margin:0">Bağlantılar</div>
    <div class="spacer"></div>
    <button class="btn sm" onclick={paste}><Icon name="clipboard" size={14} /> Yapıştır</button>
  </div>
  <textarea
    class="textarea"
    rows="4"
    bind:value={text}
    spellcheck="false"
    placeholder={'Gönderi, profil, pano ya da albüm bağlantıları — her satıra bir tane\nhttps://www.instagram.com/p/…\nhttps://www.pinterest.com/…/…'}
  ></textarea>
  <div class="row-wrap">
    {#each SITES as s (s)}<span class="badge">{s}</span>{/each}
    <span class="small faint">ve 150+ site daha</span>
  </div>
</section>

<div class="tip">
  <Icon name="sparkles" size={16} />
  <span>
    Instagram ve X gibi sitelerde çoğu içerik için oturum gerekir.
    {#if settings.cookies}
      Şu an <strong>{settings.cookies}</strong> tarayıcısının oturumu kullanılıyor.
    {:else}
      <button class="lnk" onclick={() => nav.go('settings')}>Ayarlar'dan tarayıcı çerezlerini</button> seçerseniz giriş yaptığınız hesapla indirilir.
    {/if}
    Videolar için <button class="lnk" onclick={() => nav.go('download-media')}>Video & Ses İndirici</button>'yi kullanın.
  </span>
</div>

<Results tools={['download-gallery']} title="Son indirilenler" image />

<ActionBar
  kind="download"
  label={urls.length > 1 ? `${urls.length} bağlantıyı indir` : 'İndir'}
  icon="download"
  disabled={!urls.length || !deps.has('gallery-dl')}
  {busy}
  onclick={start}
/>

<style>
  .tip { display: flex; gap: 10px; align-items: flex-start; padding: 12px 14px; border-radius: var(--r); background: var(--panel); border: 1px solid var(--border); color: var(--text-2); font-size: 12.5px; }
  .tip :global(.icon) { color: var(--accent); margin-top: 1px; }
  .lnk { border: 0; background: none; padding: 0; color: var(--accent); cursor: pointer; font-size: inherit; }
</style>
