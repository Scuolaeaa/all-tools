<script lang="ts">
  import { api, AUDIO_EXTS, AUDIO_FORMATS, VIDEO_EXTS, type FileEntry } from '../lib/api';
  import { deps, jobs, settings, toast } from '../lib/state.svelte';
  import ActionBar from '../lib/components/ActionBar.svelte';
  import DepBanner from '../lib/components/DepBanner.svelte';
  import DropZone from '../lib/components/DropZone.svelte';
  import FileList from '../lib/components/FileList.svelte';
  import FormatPicker from '../lib/components/FormatPicker.svelte';
  import Results from '../lib/components/Results.svelte';
  import Segmented from '../lib/components/Segmented.svelte';
  import Toggle from '../lib/components/Toggle.svelte';

  let files = $state<FileEntry[]>([]);
  let format = $state('mp4');
  let quality = $state('balanced');
  let maxHeight = $state(0);
  let normalize = $state(false);
  let busy = $state(false);

  const groups = [
    {
      label: 'Video',
      items: [
        { value: 'mp4', label: 'MP4', hint: 'En uyumlu' },
        { value: 'mkv', label: 'MKV', hint: 'Her kodeği taşır' },
        { value: 'webm', label: 'WEBM', hint: 'Web için' },
        { value: 'mov', label: 'MOV', hint: 'Apple' },
        { value: 'avi', label: 'AVI', hint: 'Eski cihazlar' },
      ],
    },
    {
      label: 'Ses',
      items: [
        { value: 'mp3', label: 'MP3', hint: 'Her yerde çalar' },
        { value: 'm4a', label: 'M4A', hint: 'AAC · küçük' },
        { value: 'wav', label: 'WAV', hint: 'Sıkıştırmasız' },
        { value: 'flac', label: 'FLAC', hint: 'Kayıpsız' },
        { value: 'ogg', label: 'OGG', hint: 'Vorbis' },
        { value: 'opus', label: 'OPUS', hint: 'En verimli' },
      ],
    },
  ];

  const isAudio = $derived(AUDIO_FORMATS.includes(format));
  const lossless = $derived(format === 'wav' || format === 'flac');

  async function start() {
    busy = true;
    try {
      await api.mediaConvert({
        inputs: files.map((f) => f.path),
        format,
        quality: lossless ? 'high' : quality,
        maxHeight: isAudio || quality === 'copy' ? null : maxHeight || null,
        normalize: normalize && quality !== 'copy',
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

<DepBanner need={['ffmpeg']} />

<DropZone exts={[...VIDEO_EXTS, ...AUDIO_EXTS]} onfiles={(f) => (files = [...files, ...f.filter((x) => !files.some((y) => y.path === x.path))])} compact={files.length > 0} />
<FileList bind:files icon="film" />

<section class="card">
  <div class="card-title">Hedef format</div>
  <FormatPicker {groups} bind:value={format} />
</section>

<section class="card stack">
  <div class="card-title" style="margin:0">Seçenekler</div>
  {#if !lossless}
    <div class="field">
      <span class="label">Kalite</span>
      <Segmented
        bind:value={quality}
        options={[
          { value: 'copy', label: 'Orijinal', hint: 'Mümkünse yeniden kodlamadan kopyalar: kayıpsız ve çok hızlı' },
          { value: 'high', label: 'Yüksek' },
          { value: 'balanced', label: 'Dengeli' },
          { value: 'small', label: 'Küçük dosya' },
        ]}
      />
      <span class="hint">
        {#if quality === 'copy'}Kodekler uyumluysa kalite kaybı olmadan saniyeler içinde biter; değilse “Dengeli” ile dönüştürülür.
        {:else if quality === 'high'}Kaynağa en yakın kalite, daha büyük dosya.
        {:else if quality === 'balanced'}Çoğu kullanım için ideal kalite/boyut dengesi.
        {:else}Paylaşım için küçük dosya, belirgin ama kabul edilebilir kalite kaybı.{/if}
      </span>
    </div>
  {/if}
  {#if !isAudio && quality !== 'copy'}
    <div class="field">
      <span class="label">En fazla çözünürlük</span>
      <Segmented
        bind:value={maxHeight}
        options={[
          { value: 0, label: 'Orijinal' },
          { value: 2160, label: '4K' },
          { value: 1080, label: '1080p' },
          { value: 720, label: '720p' },
          { value: 480, label: '480p' },
        ]}
      />
    </div>
  {/if}
  {#if quality !== 'copy'}
    <Toggle bind:checked={normalize} label="Ses seviyesini dengele" desc="Çok kısık ya da çok yüksek sesleri standart yüksekliğe getirir (EBU R128)." />
  {/if}
</section>

<Results tools={['convert-media']} />

<ActionBar
  label={files.length > 1 ? `${files.length} dosyayı dönüştür` : 'Dönüştür'}
  disabled={!files.length || !deps.has('ffmpeg')}
  {busy}
  onclick={start}
/>
