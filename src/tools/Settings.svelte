<script lang="ts">
  import { open } from '@tauri-apps/plugin-dialog';
  import { api } from '../lib/api';
  import { deps, jobs, models, settings, toast } from '../lib/state.svelte';
  import Icon from '../lib/components/Icon.svelte';
  import Segmented from '../lib/components/Segmented.svelte';
  import Toggle from '../lib/components/Toggle.svelte';

  async function pickDir() {
    const d = await open({ directory: true, defaultPath: settings.outputDir || settings.defaultDir || undefined });
    if (typeof d === 'string') settings.outputDir = d;
  }

  const COOKIE_OPTS = [
    { value: '', label: 'Kullanma' },
    { value: 'firefox', label: 'Firefox' },
    { value: 'chrome', label: 'Chrome' },
    { value: 'edge', label: 'Edge' },
    { value: 'brave', label: 'Brave' },
    { value: 'opera', label: 'Opera' },
  ];
</script>

<div class="stack fade-in" style="padding-bottom:40px">
  <header>
    <h1>Ayarlar</h1>
    <p class="muted" style="margin-top:4px">Çıktı konumu, görünüm ve bileşenler.</p>
  </header>

  <section class="card stack">
    <div class="card-title" style="margin:0">Çıktı konumu</div>
    <Toggle
      bind:checked={settings.nextToSource}
      label="Dönüştürülen dosyaları kaynağın yanına kaydet"
      desc="Kapalıysa tüm çıktılar aşağıdaki klasöre kaydedilir. İndirmeler her zaman bu klasöre gider."
    />
    <div class="field">
      <span class="label">Klasör</span>
      <div class="row">
        <input class="input" readonly value={settings.outputDir || settings.defaultDir} />
        <button class="btn" onclick={pickDir}><Icon name="folder" size={15} /> Seç</button>
        <button class="btn icon" title="Klasörü aç" onclick={() => api.open(settings.outputDir || settings.defaultDir).catch((e) => toast.error(e))}>
          <Icon name="external" size={15} />
        </button>
      </div>
      {#if settings.outputDir}
        <button class="reset" onclick={() => (settings.outputDir = '')}>Varsayılana dön ({settings.defaultDir})</button>
      {/if}
    </div>
  </section>

  <section class="card stack">
    <div class="card-title" style="margin:0">Görünüm ve davranış</div>
    <div class="row">
      <span style="flex:1;font-weight:550">Tema</span>
      <Segmented options={[{ value: 'dark', label: 'Koyu' }, { value: 'light', label: 'Açık' }]} bind:value={settings.theme} />
    </div>
    <Toggle bind:checked={settings.autoOpenJobs} label="İşlem başlayınca paneli aç" desc="İlerlemeyi sağdaki İşlemler panelinde gösterir." />
  </section>

  <section class="card stack">
    <div class="card-title" style="margin:0">İndirme</div>
    <div class="field">
      <span class="label">Tarayıcı çerezleri</span>
      <select class="select" bind:value={settings.cookies} style="max-width:260px">
        {#each COOKIE_OPTS as o (o.value)}<option value={o.value}>{o.label}</option>{/each}
      </select>
      <span class="hint">
        Giriş gerektiren içerikler için (ör. Instagram, yaş kısıtlamalı videolar) seçtiğiniz tarayıcıdaki oturum kullanılır.
        Chrome/Edge açıkken çerezler okunamayabilir; en sorunsuz seçenek Firefox'tur.
      </span>
    </div>
  </section>

  <section class="card">
    <div class="row" style="margin-bottom:12px">
      <div class="card-title" style="margin:0">Bileşenler</div>
      <div class="spacer"></div>
      <button class="btn ghost sm" onclick={() => deps.refresh()}><Icon name="refresh" size={14} /> Yenile</button>
    </div>
    <div class="deps">
      {#each deps.list as d (d.id)}
        {@const job = jobs.get(deps.installing[d.id])}
        <div class="dep">
          <div class="dinfo">
            <div class="row" style="gap:8px">
              <strong>{d.name}</strong>
              {#if d.installed}
                <span class="badge ok">Kurulu</span>
                {#if !d.managed}<span class="badge">Sistem</span>{/if}
              {:else}
                <span class="badge warn">Kurulu değil</span>
              {/if}
            </div>
            <span class="small faint ellipsis selectable" title={d.path ?? ''}>
              {#if d.version}{d.version}{:else if !d.installed}{d.id === 'ffmpeg' ? 'Video/ses dönüştürme, kesme, sıkıştırma ve GIF için' : d.id === 'yt-dlp' ? 'Video ve ses indirme için' : 'Fotoğraf ve galeri indirme için'}{/if}
            </span>
            {#if job}
              <div class="progress" class:indeterminate={job.progress == null} style="margin-top:6px">
                <i style:width="{(job.progress ?? 0) * 100}%"></i>
              </div>
              <span class="small faint">{job.message ?? 'Başlatılıyor…'}</span>
            {/if}
          </div>
          {#if !job}
            <button class="btn sm" class:primary={!d.installed} onclick={() => deps.install(d.id)}>
              <Icon name={d.installed ? 'refresh' : 'download'} size={14} />
              {d.installed ? (d.managed ? 'Güncelle' : 'Uygulamaya kur') : 'Kur'}
            </button>
          {/if}
        </div>
      {/each}
    </div>
    <p class="small faint" style="margin-top:12px">
      Bileşenler resmî GitHub sürümlerinden indirilir ve uygulama klasöründe tutulur. Siteler sık değiştiği için indirme sorunu yaşarsanız önce yt-dlp'yi güncelleyin.
    </p>
  </section>

  <section class="card">
    <div class="card-title">Yapay zekâ modelleri (arka plan kaldırma)</div>
    <div class="deps">
      {#each models.list as m (m.id)}
        {@const job = jobs.get(models.installing[m.id])}
        <div class="dep">
          <div class="dinfo">
            <div class="row" style="gap:8px">
              <strong>{m.name}</strong>
              <span class="small faint">~{m.sizeMb} MB</span>
              {#if m.installed}<span class="badge ok">İndirildi</span>{/if}
            </div>
            <span class="small faint">{m.desc}</span>
            {#if job}
              <div class="progress" class:indeterminate={job.progress == null} style="margin-top:6px">
                <i style:width="{(job.progress ?? 0) * 100}%"></i>
              </div>
            {/if}
          </div>
          {#if !m.installed && !job}
            <button class="btn sm" onclick={() => models.install(m.id)}><Icon name="download" size={14} /> İndir</button>
          {/if}
        </div>
      {/each}
    </div>
  </section>

  <section class="card about">
    <div class="card-title">Hakkında</div>
    <p class="small muted">
      Toolbox 0.1 · Rust + Tauri. Tüm işlemler bilgisayarınızda yapılır; dosyalarınız hiçbir sunucuya yüklenmez.
      FFmpeg, yt-dlp, gallery-dl ve ONNX Runtime kullanır.
    </p>
    <p class="small faint" style="margin-top:8px">
      İnternetten içerik indirirken sitelerin kullanım koşullarına ve telif haklarına uymak kullanıcının sorumluluğundadır.
      Yalnızca indirme hakkınız olan içerikleri indirin.
    </p>
  </section>
</div>

<style>
  h1 { font-size: 22px; }
  .reset { align-self: flex-start; border: 0; background: none; color: var(--text-3); font-size: 12px; cursor: pointer; padding: 0; }
  .reset:hover { color: var(--accent); }
  .deps { display: flex; flex-direction: column; border: 1px solid var(--border); border-radius: var(--r); }
  .dep { display: flex; align-items: center; gap: 14px; padding: 12px 14px; }
  .dep + .dep { border-top: 1px solid var(--border); }
  .dinfo { flex: 1; display: flex; flex-direction: column; gap: 3px; min-width: 0; }
</style>
