<script lang="ts">
  import { api, IMAGE_EXTS, type FileEntry } from '../lib/api';
  import { jobs, models, settings, toast } from '../lib/state.svelte';
  import ActionBar from '../lib/components/ActionBar.svelte';
  import DropZone from '../lib/components/DropZone.svelte';
  import FileList from '../lib/components/FileList.svelte';
  import Icon from '../lib/components/Icon.svelte';
  import Results from '../lib/components/Results.svelte';
  import Segmented from '../lib/components/Segmented.svelte';
  import Toggle from '../lib/components/Toggle.svelte';
  import ColorKey from './ColorKey.svelte';

  let tab = $state<'ai' | 'key'>('ai');
  let files = $state<FileEntry[]>([]);
  let model = $state(localStorage.getItem('toolbox.bgModel') ?? 'isnet');
  let bgMode = $state<'none' | 'white' | 'black' | 'custom'>('none');
  let custom = $state('#2f6bff');
  let crop = $state(false);
  let busy = $state(false);

  $effect(() => localStorage.setItem('toolbox.bgModel', model));

  const current = $derived(models.list.find((m) => m.id === model));
  const background = $derived(bgMode === 'none' ? null : bgMode === 'white' ? '#ffffff' : bgMode === 'black' ? '#000000' : custom);

  async function start() {
    busy = true;
    try {
      await api.bgRemove({ inputs: files.map((f) => f.path), model, background, crop, outputDir: settings.convertOut() });
      jobs.started();
      files = [];
    } catch (e) {
      toast.error(e);
    } finally {
      busy = false;
    }
  }
</script>

<Segmented
  full
  bind:value={tab}
  options={[
    { value: 'ai', label: 'Otomatik (yapay zekâ)' },
    { value: 'key', label: 'Renk anahtarı (chroma key)' },
  ]}
/>

{#if tab === 'ai'}
  <section class="card">
    <div class="card-title">Model</div>
    <div class="models">
      {#each models.list as m (m.id)}
        {@const job = jobs.get(models.installing[m.id])}
        <button class="model" class:on={model === m.id} onclick={() => (model = m.id)}>
          <span class="mtop">
            <strong>{m.name}</strong>
            {#if m.installed}<Icon name="check" size={14} class="okc" />{:else}<span class="small faint">~{m.sizeMb} MB</span>{/if}
          </span>
          <span class="mdesc">{m.desc}</span>
          {#if job}
            <span class="progress" class:indeterminate={job.progress == null}><i style:width="{(job.progress ?? 0) * 100}%"></i></span>
          {/if}
        </button>
      {/each}
    </div>
    {#if current && !current.installed}
      {@const job = jobs.get(models.installing[current.id])}
      <div class="need fade-in">
        <Icon name="download" size={16} />
        <span>
          <strong>{current.name}</strong> modeli bir kereliğine indirilmeli (~{current.sizeMb} MB). Sonrasında tamamen çevrimdışı çalışır.
        </span>
        {#if !job}
          <button class="btn primary sm" onclick={() => models.install(current.id)}>İndir</button>
        {:else}
          <span class="small faint">{job.message ?? 'Başlatılıyor…'}</span>
        {/if}
      </div>
    {/if}
  </section>

  <DropZone exts={IMAGE_EXTS} onfiles={(f) => (files = [...files, ...f.filter((x) => !files.some((y) => y.path === x.path))])} compact={files.length > 0} />
  <FileList bind:files icon="image" />

  <section class="card stack">
    <div class="field">
      <span class="label">Yeni arka plan</span>
      <div class="row">
        <Segmented
          bind:value={bgMode}
          options={[
            { value: 'none', label: 'Saydam' },
            { value: 'white', label: 'Beyaz' },
            { value: 'black', label: 'Siyah' },
            { value: 'custom', label: 'Renk' },
          ]}
        />
        {#if bgMode === 'custom'}<input type="color" bind:value={custom} />{/if}
      </div>
    </div>
    <Toggle bind:checked={crop} label="Boşlukları kırp" desc="Nesnenin etrafındaki boş alanı keserek görseli nesneye sığdırır." />
  </section>

  <Results tools={['bg-ai']} image checker />

  <ActionBar
    label={files.length > 1 ? `${files.length} görselin arka planını kaldır` : 'Arka planı kaldır'}
    icon="wand"
    disabled={!files.length || !current?.installed}
    {busy}
    onclick={start}
  />
{:else}
  <ColorKey />
{/if}

<style>
  .models { display: grid; grid-template-columns: repeat(auto-fill, minmax(150px, 1fr)); gap: 8px; }
  .model {
    display: flex;
    flex-direction: column;
    gap: 5px;
    padding: 11px 12px;
    border-radius: var(--r);
    border: 1px solid var(--border);
    background: var(--panel-2);
    text-align: left;
    cursor: pointer;
    transition: all 0.15s;
  }
  .model:hover { border-color: var(--border-2); }
  .model.on { border-color: var(--accent); background: var(--accent-soft); box-shadow: inset 0 0 0 1px var(--accent); }
  .mtop { display: flex; align-items: center; justify-content: space-between; gap: 6px; }
  .mtop :global(.okc) { color: var(--ok); }
  .mdesc { font-size: 11.5px; color: var(--text-3); line-height: 1.35; }
  .need { display: flex; align-items: center; gap: 12px; margin-top: 12px; padding: 10px 12px; border-radius: var(--r); background: var(--accent-soft); color: var(--text-2); font-size: 12.5px; }
  .need :global(.icon) { color: var(--accent); }
  .need span { flex: 1; }
</style>
