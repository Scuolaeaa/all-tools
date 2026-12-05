<script lang="ts">
  import { api, IMAGE_EXTS, type Preview } from '../lib/api';
  import { applyKey, borderColor, fromHex, toHex } from '../lib/chroma';
  import { fileName } from '../lib/format';
  import { jobs, settings, toast } from '../lib/state.svelte';
  import ActionBar from '../lib/components/ActionBar.svelte';
  import DropZone from '../lib/components/DropZone.svelte';
  import Icon from '../lib/components/Icon.svelte';
  import Results from '../lib/components/Results.svelte';
  import Segmented from '../lib/components/Segmented.svelte';
  import Slider from '../lib/components/Slider.svelte';
  import Toggle from '../lib/components/Toggle.svelte';

  let path = $state<string | null>(null);
  let preview = $state<Preview | null>(null);
  let loading = $state(false);
  let color = $state<[number, number, number]>([0, 255, 0]);
  let tolerance = $state(18);
  let softness = $state(12);
  let despill = $state(true);
  let view = $state<'checker' | 'black' | 'white' | 'original'>('checker');
  let busy = $state(false);
  let canvas = $state<HTMLCanvasElement>();
  let out: ImageData | null = null;
  let raf = 0;

  const hex = $derived(toHex(color));

  async function load(p: string) {
    loading = true;
    try {
      preview = await api.imagePreview(p, 1400);
      path = p;
      color = borderColor(preview.data, preview.width, preview.height);
    } catch (e) {
      toast.error(e);
    } finally {
      loading = false;
    }
  }

  // Parametre değiştikçe bir sonraki karede yeniden çiz (önizleme anlık)
  $effect(() => {
    const p = preview;
    const c = canvas;
    const args = [color, tolerance, softness, despill, view] as const;
    if (!p || !c) return;
    cancelAnimationFrame(raf);
    raf = requestAnimationFrame(() => {
      if (c.width !== p.width || c.height !== p.height) {
        c.width = p.width;
        c.height = p.height;
        out = null;
      }
      const ctx = c.getContext('2d')!;
      if (!out) out = new ImageData(p.width, p.height);
      if (args[4] === 'original') out.data.set(p.data);
      else applyKey(p.data, out.data, args[0], args[1], args[2], args[3]);
      ctx.putImageData(out, 0, 0);
    });
  });

  function pick(e: MouseEvent) {
    if (!preview || !canvas) return;
    const r = canvas.getBoundingClientRect();
    const x = Math.floor(((e.clientX - r.left) / r.width) * preview.width);
    const y = Math.floor(((e.clientY - r.top) / r.height) * preview.height);
    const i = (Math.min(Math.max(y, 0), preview.height - 1) * preview.width + Math.min(Math.max(x, 0), preview.width - 1)) * 4;
    color = [preview.data[i], preview.data[i + 1], preview.data[i + 2]];
  }

  function setHex(v: string) {
    const c = fromHex(v);
    if (c) color = c;
  }

  async function save() {
    if (!path) return;
    busy = true;
    try {
      await api.colorKey({ input: path, color, tolerance, softness, despill, outputDir: settings.convertOut() });
      jobs.started();
    } catch (e) {
      toast.error(e);
    } finally {
      busy = false;
    }
  }
</script>

<DropZone
  exts={IMAGE_EXTS}
  multiple={false}
  onfiles={(f) => load(f[0].path)}
  compact={!!preview}
  title={preview ? 'Başka bir görsel seçin' : 'Görseli sürükleyip bırakın'}
  hint={preview && path ? `${fileName(path)} · ${preview.origWidth}×${preview.origHeight}` : undefined}
/>

{#if loading && !preview}
  <div class="card empty">Yükleniyor…</div>
{:else if preview}
  <div class="editor fade-in">
    <div class="stage" class:checker={view === 'checker'} style:background-color={view === 'black' ? '#000' : view === 'white' ? '#fff' : undefined}>
      <canvas bind:this={canvas} onclick={pick} title="Arka plan rengini seçmek için tıklayın"></canvas>
    </div>

    <div class="side card stack">
      <div class="field">
        <span class="label">Anahtar renk</span>
        <div class="row">
          <input type="color" value={hex} oninput={(e) => setHex(e.currentTarget.value)} />
          <input class="input mono" style="width:100px" value={hex} onchange={(e) => setHex(e.currentTarget.value)} />
          <button class="btn sm icon" title="Kenarlardan otomatik bul" onclick={() => preview && (color = borderColor(preview.data, preview.width, preview.height))}>
            <Icon name="sparkles" size={15} />
          </button>
        </div>
        <span class="hint"><Icon name="pipette" size={12} class="inl" /> Görselde bir yere tıklayarak renk seçin</span>
      </div>
      <Slider label="Tolerans" bind:value={tolerance} min={0} max={100} />
      <Slider label="Kenar yumuşaklığı" bind:value={softness} min={0} max={100} />
      <Toggle bind:checked={despill} label="Renk taşmasını temizle" desc="Kenarlardaki yeşil/mavi halkayı giderir." />
      <div class="field">
        <span class="label">Önizleme zemini</span>
        <Segmented
          bind:value={view}
          options={[
            { value: 'checker', label: 'Saydam' },
            { value: 'black', label: 'Siyah' },
            { value: 'white', label: 'Beyaz' },
            { value: 'original', label: 'Orijinal' },
          ]}
        />
      </div>
    </div>
  </div>
{/if}

<Results tools={['color-key']} image checker />

<ActionBar label="Saydam PNG olarak kaydet" icon="download" disabled={!path} {busy} onclick={save} />

<style>
  .editor { display: grid; grid-template-columns: 1fr 270px; gap: 14px; align-items: start; }
  .stage { border-radius: var(--r-lg); border: 1px solid var(--border); overflow: hidden; display: grid; place-items: center; padding: 12px; min-height: 300px; }
  canvas { max-width: 100%; max-height: 62vh; cursor: crosshair; display: block; }
  .side { padding: 16px; }
  .hint :global(.inl) { display: inline; vertical-align: -2px; }
  @media (max-width: 1050px) { .editor { grid-template-columns: 1fr; } }
</style>
