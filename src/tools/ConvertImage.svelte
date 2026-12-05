<script lang="ts">
  import { api, IMAGE_EXTS, type FileEntry } from '../lib/api';
  import { jobs, settings, toast } from '../lib/state.svelte';
  import ActionBar from '../lib/components/ActionBar.svelte';
  import DropZone from '../lib/components/DropZone.svelte';
  import FileList from '../lib/components/FileList.svelte';
  import FormatPicker from '../lib/components/FormatPicker.svelte';
  import Results from '../lib/components/Results.svelte';
  import Slider from '../lib/components/Slider.svelte';

  let files = $state<FileEntry[]>([]);
  let format = $state('webp');
  let quality = $state(88);
  let busy = $state(false);

  const groups = [
    {
      items: [
        { value: 'png', label: 'PNG', hint: 'Kayıpsız · saydam' },
        { value: 'jpg', label: 'JPG', hint: 'Fotoğraflar' },
        { value: 'webp', label: 'WEBP', hint: 'Küçük · saydam' },
        { value: 'ico', label: 'ICO', hint: 'Simge (16-256)' },
        { value: 'bmp', label: 'BMP', hint: 'Ham' },
        { value: 'tiff', label: 'TIFF', hint: 'Baskı' },
        { value: 'gif', label: 'GIF', hint: 'Tek kare' },
      ],
    },
  ];
  const lossy = $derived(format === 'jpg' || format === 'webp');

  async function start() {
    busy = true;
    try {
      await api.imageConvert({
        inputs: files.map((f) => f.path),
        format,
        quality,
        resize: null,
        suffix: null,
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
  <div>
    <div class="card-title">Hedef format</div>
    <FormatPicker {groups} bind:value={format} />
  </div>
  {#if lossy}
    <div class="divider"></div>
    <Slider
      label="Kalite"
      bind:value={quality}
      min={40}
      max={100}
      format={(v) => (format === 'webp' && v >= 100 ? 'Kayıpsız' : String(v))}
    />
    <span class="small faint">
      {format === 'jpg' ? 'Saydam alanlar beyaz ile doldurulur. ' : ''}80-90 arası çoğu fotoğraf için gözle ayırt edilemez kalite ve çok daha küçük dosya sağlar.
    </span>
  {/if}
</section>

<Results tools={['convert-image']} image checker />

<ActionBar label={files.length > 1 ? `${files.length} görseli dönüştür` : 'Dönüştür'} disabled={!files.length} {busy} onclick={start} />
