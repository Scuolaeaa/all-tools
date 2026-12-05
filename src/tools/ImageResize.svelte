<script lang="ts">
  import { api, IMAGE_EXTS, type FileEntry, type ResizeSpec } from '../lib/api';
  import { jobs, settings, toast } from '../lib/state.svelte';
  import ActionBar from '../lib/components/ActionBar.svelte';
  import DropZone from '../lib/components/DropZone.svelte';
  import FileList from '../lib/components/FileList.svelte';
  import Results from '../lib/components/Results.svelte';
  import Segmented from '../lib/components/Segmented.svelte';
  import Slider from '../lib/components/Slider.svelte';

  let files = $state<FileEntry[]>([]);
  let mode = $state<ResizeSpec['mode']>('fit');
  let percent = $state(50);
  let width = $state<number | null>(1920);
  let height = $state<number | null>(1920);
  let format = $state('keep');
  let quality = $state(82);
  let busy = $state(false);

  const PRESETS = [
    { label: 'Full HD', w: 1920, h: 1920 },
    { label: 'Web', w: 1280, h: 1280 },
    { label: 'Sosyal', w: 1080, h: 1080 },
    { label: 'Küçük', w: 640, h: 640 },
  ];

  const lossyOut = $derived(format === 'jpg' || format === 'webp' || format === 'keep');

  async function start() {
    busy = true;
    try {
      await api.imageConvert({
        inputs: files.map((f) => f.path),
        format,
        quality,
        resize: { mode, percent, width, height },
        suffix: '_yeni',
        outputDir: settings.convertOut(),
      });
      jobs.started();
      files = [];
    } catch (e) {
      toast.error(e);
    } finally {
      busy = false;
    }
  }
</script>

<DropZone exts={IMAGE_EXTS} onfiles={(f) => (files = [...files, ...f.filter((x) => !files.some((y) => y.path === x.path))])} compact={files.length > 0} />
<FileList bind:files icon="image" />

<section class="card stack">
  <div class="card-title" style="margin:0">Boyut</div>
  <Segmented
    bind:value={mode}
    options={[
      { value: 'fit', label: 'En fazla', hint: 'En-boy oranını koruyarak bu kutuya sığdır; küçük görselleri büyütmez' },
      { value: 'percent', label: 'Yüzde' },
      { value: 'exact', label: 'Tam boyut', hint: 'Tek kenar boş bırakılırsa oran korunur' },
    ]}
  />
  {#if mode === 'percent'}
    <Slider label="Ölçek" bind:value={percent} min={5} max={200} format={(v) => `%${v}`} />
  {:else}
    <div class="row">
      <label class="field"><span class="label">Genişlik</span><input class="input input-num" type="number" min="1" bind:value={width} placeholder="otomatik" /></label>
      <span class="faint" style="margin-top:22px">×</span>
      <label class="field"><span class="label">Yükseklik</span><input class="input input-num" type="number" min="1" bind:value={height} placeholder="otomatik" /></label>
      <span class="faint small" style="margin-top:22px">px</span>
    </div>
    {#if mode === 'fit'}
      <div class="row-wrap">
        {#each PRESETS as p (p.label)}
          <button class="chip" class:on={width === p.w && height === p.h} onclick={() => { width = p.w; height = p.h; }}>
            {p.label} <span class="faint">{p.w}</span>
          </button>
        {/each}
      </div>
    {/if}
  {/if}
</section>

<section class="card stack">
  <div class="card-title" style="margin:0">Format ve sıkıştırma</div>
  <Segmented
    bind:value={format}
    options={[
      { value: 'keep', label: 'Aynı kalsın' },
      { value: 'webp', label: 'WEBP', hint: 'En küçük dosya' },
      { value: 'jpg', label: 'JPG' },
      { value: 'png', label: 'PNG' },
    ]}
  />
  {#if lossyOut}
    <Slider label="Kalite" bind:value={quality} min={30} max={100} />
    <span class="small faint">Düşük kalite = daha küçük dosya. PNG çıktılarda 70'in altı en yüksek sıkıştırmayı (kayıpsız) kullanır.</span>
  {/if}
</section>

<Results tools={['image-resize']} image checker />

<ActionBar label={files.length > 1 ? `${files.length} görseli işle` : 'Uygula'} disabled={!files.length} {busy} onclick={start} />
