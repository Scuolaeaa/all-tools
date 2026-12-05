<script lang="ts">
  import { GROUPS, TOOLS } from '../lib/tools';
  import { deps, jobs, nav } from '../lib/state.svelte';
  import Icon from '../lib/components/Icon.svelte';

  const missing = $derived(deps.loaded ? deps.list.filter((d) => !d.installed) : []);
  const recent = $derived(jobs.list.filter((j) => j.state === 'done').length);
</script>

<div class="home fade-in">
  <header class="hero">
    <h1>Ne yapmak istersiniz?</h1>
    <p class="muted">Dosyaları dönüştürün, internetten indirin, görselleri düzenleyin. Her şey bilgisayarınızda çalışır, dosyalarınız hiçbir yere yüklenmez.</p>
  </header>

  {#if missing.length}
    <button class="setup" onclick={() => nav.go('settings')}>
      <span class="sic"><Icon name="box" size={18} /></span>
      <span class="stxt">
        <strong>Bazı bileşenler eksik</strong>
        <span>{missing.map((d) => d.name).join(', ')} kurulu değil. Ayarlar'dan tek tıkla kurun.</span>
      </span>
      <Icon name="arrow" size={16} />
    </button>
  {/if}

  {#each GROUPS as g (g.id)}
    <section>
      <h2>{g.title}</h2>
      <div class="grid">
        {#each TOOLS.filter((t) => t.group === g.id) as t (t.id)}
          <button class="tool" onclick={() => nav.go(t.id)}>
            <span class="tic"><Icon name={t.icon} size={20} /></span>
            <span class="ttl">{t.title}</span>
            <span class="tdesc">{t.desc}</span>
          </button>
        {/each}
      </div>
    </section>
  {/each}

  {#if recent}
    <p class="faint small foot">Bu oturumda {recent} işlem tamamlandı · <button class="linkish" onclick={() => (jobs.panelOpen = true)}>İşlemleri göster</button></p>
  {/if}
</div>

<style>
  .home { display: flex; flex-direction: column; gap: 26px; padding-bottom: 40px; }
  .hero { padding-top: 6px; }
  .hero h1 { font-size: 28px; letter-spacing: -0.025em; }
  .hero p { margin-top: 8px; max-width: 560px; font-size: 14px; }
  .setup { display: flex; align-items: center; gap: 14px; padding: 14px 16px; border-radius: var(--r-lg); border: 1px solid var(--accent-line); background: var(--accent-soft); cursor: pointer; text-align: left; color: var(--text); }
  .setup:hover { filter: brightness(1.08); }
  .sic { display: grid; place-items: center; width: 36px; height: 36px; border-radius: 10px; background: var(--accent); color: var(--accent-text); }
  .stxt { flex: 1; display: flex; flex-direction: column; gap: 2px; }
  .stxt span { color: var(--text-2); font-size: 12.5px; }
  h2 { font-size: 12px; font-weight: 700; text-transform: uppercase; letter-spacing: 0.08em; color: var(--text-3); margin-bottom: 10px; }
  .grid { display: grid; grid-template-columns: repeat(auto-fill, minmax(230px, 1fr)); gap: 10px; }
  .tool {
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    gap: 6px;
    padding: 16px;
    border-radius: var(--r-lg);
    border: 1px solid var(--border);
    background: var(--panel);
    text-align: left;
    cursor: pointer;
    transition: border-color 0.15s, transform 0.15s var(--ease), background 0.15s;
  }
  .tool:hover { border-color: var(--border-2); background: var(--panel-2); transform: translateY(-2px); }
  .tool:hover .tic { background: var(--accent); color: var(--accent-text); }
  .tic { display: grid; place-items: center; width: 38px; height: 38px; border-radius: 11px; background: var(--accent-soft); color: var(--accent); margin-bottom: 4px; transition: all 0.2s; }
  .ttl { font-weight: 650; font-size: 14px; }
  .tdesc { color: var(--text-3); font-size: 12.5px; line-height: 1.4; }
  .foot { text-align: center; }
  .linkish { border: 0; background: none; color: var(--accent); cursor: pointer; padding: 0; font-size: inherit; }
</style>
