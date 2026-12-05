<script lang="ts">
  import { save } from '@tauri-apps/plugin-dialog';
  import { api, type QrMatrix } from '../lib/api';
  import { settings, toast } from '../lib/state.svelte';
  import Icon from '../lib/components/Icon.svelte';
  import Segmented from '../lib/components/Segmented.svelte';
  import Toggle from '../lib/components/Toggle.svelte';

  let kind = $state<'text' | 'wifi'>('text');
  let text = $state('https://');
  let ssid = $state('');
  let password = $state('');
  let security = $state<'WPA' | 'WEP' | 'nopass'>('WPA');
  let hidden = $state(false);
  let ec = $state('M');
  let fg = $state('#111111');
  let bg = $state('#ffffff');
  let transparent = $state(false);
  let margin = $state(2);
  let matrix = $state<QrMatrix | null>(null);
  let error = $state('');

  // Wi-Fi QR biçiminde özel karakterler kaçışlanmalı
  const esc = (s: string) => s.replace(/([\\;,:"])/g, '\\$1');
  const payload = $derived(
    kind === 'wifi'
      ? `WIFI:T:${security};S:${esc(ssid)};${security !== 'nopass' ? `P:${esc(password)};` : ''}${hidden ? 'H:true;' : ''};`
      : text,
  );

  let timer: ReturnType<typeof setTimeout>;
  $effect(() => {
    const p = payload;
    const e = ec;
    clearTimeout(timer);
    timer = setTimeout(async () => {
      if (!p || (kind === 'wifi' && !ssid)) {
        matrix = null;
        error = '';
        return;
      }
      try {
        matrix = await api.qrMatrix(p, e);
        error = '';
      } catch (err) {
        matrix = null;
        error = String(err);
      }
    }, 120);
  });

  const svgPath = $derived.by(() => {
    if (!matrix) return '';
    let d = '';
    const n = matrix.size;
    for (let y = 0; y < n; y++)
      for (let x = 0; x < n; x++) if (matrix.modules[y * n + x]) d += `M${x + margin},${y + margin}h1v1h-1z`;
    return d;
  });
  const total = $derived(matrix ? matrix.size + margin * 2 : 0);

  async function download(fmt: 'png' | 'svg') {
    const base = (settings.outputDir || settings.defaultDir || '').replace(/[\\/]$/, '');
    const name = kind === 'wifi' ? `wifi-${ssid || 'qr'}` : 'qr-kod';
    const path = await save({
      defaultPath: base ? `${base}\\${name}.${fmt}` : `${name}.${fmt}`,
      filters: [{ name: fmt.toUpperCase(), extensions: [fmt] }],
    });
    if (!path) return;
    try {
      await api.qrSave({ text: payload, ec, path, scale: 16, margin, fg, bg: transparent ? 'transparent' : bg });
      toast.success('QR kod kaydedildi');
      api.reveal(path);
    } catch (e) {
      toast.error(e);
    }
  }
</script>

<div class="layout">
  <div class="stack">
    <Segmented full bind:value={kind} options={[{ value: 'text', label: 'Bağlantı / Metin' }, { value: 'wifi', label: 'Wi-Fi ağı' }]} />

    <section class="card stack">
      {#if kind === 'text'}
        <label class="field">
          <span class="label">İçerik</span>
          <textarea class="textarea" rows="4" bind:value={text} spellcheck="false" placeholder="https://ornek.com ya da herhangi bir metin"></textarea>
          <span class="hint">{new TextEncoder().encode(text).length} bayt</span>
        </label>
      {:else}
        <label class="field"><span class="label">Ağ adı (SSID)</span><input class="input" bind:value={ssid} placeholder="Ev_WiFi" /></label>
        <div class="field">
          <span class="label">Güvenlik</span>
          <Segmented bind:value={security} options={[{ value: 'WPA', label: 'WPA/WPA2/WPA3' }, { value: 'WEP', label: 'WEP' }, { value: 'nopass', label: 'Şifresiz' }]} />
        </div>
        {#if security !== 'nopass'}
          <label class="field"><span class="label">Şifre</span><input class="input" bind:value={password} type="text" spellcheck="false" /></label>
        {/if}
        <Toggle bind:checked={hidden} label="Gizli ağ" />
        <p class="small faint">Telefon kamerasıyla okutunca şifre yazmadan ağa bağlanır.</p>
      {/if}
    </section>

    <section class="card stack">
      <div class="card-title" style="margin:0">Görünüm</div>
      <div class="field">
        <span class="label">Hata düzeltme</span>
        <Segmented
          bind:value={ec}
          options={[
            { value: 'L', label: 'Düşük', hint: '%7 — en küçük kod' },
            { value: 'M', label: 'Orta', hint: '%15 — önerilen' },
            { value: 'Q', label: 'Yüksek', hint: '%25' },
            { value: 'H', label: 'En yüksek', hint: '%30 — üzerine logo koyacaksanız' },
          ]}
        />
      </div>
      <div class="row-wrap" style="gap:18px">
        <label class="row"><input type="color" bind:value={fg} /> <span>Ön plan</span></label>
        <label class="row" class:dim={transparent}><input type="color" bind:value={bg} disabled={transparent} /> <span>Arka plan</span></label>
        <label class="row"><input type="checkbox" bind:checked={transparent} /> <span>Saydam</span></label>
        <label class="row">
          <span>Kenar</span>
          <input class="input input-num" type="number" min="0" max="8" bind:value={margin} style="width:64px" />
        </label>
      </div>
    </section>
  </div>

  <aside class="preview card">
    <div class="qr" class:checker={transparent} style:background={transparent ? undefined : bg}>
      {#if matrix}
        <svg viewBox="0 0 {total} {total}" shape-rendering="crispEdges">
          <path d={svgPath} fill={fg} />
        </svg>
      {:else}
        <div class="ph">{error || (kind === 'wifi' ? 'Ağ adını girin' : 'İçerik girin')}</div>
      {/if}
    </div>
    <div class="row" style="width:100%">
      <button class="btn primary" style="flex:1" disabled={!matrix} onclick={() => download('png')}><Icon name="download" size={15} /> PNG</button>
      <button class="btn" style="flex:1" disabled={!matrix} onclick={() => download('svg')}><Icon name="download" size={15} /> SVG</button>
    </div>
    {#if matrix}<span class="small faint">{matrix.size}×{matrix.size} modül</span>{/if}
  </aside>
</div>

<style>
  .layout { display: grid; grid-template-columns: 1fr 300px; gap: 16px; align-items: start; padding-bottom: 30px; }
  .preview { position: sticky; top: 0; display: flex; flex-direction: column; align-items: center; gap: 12px; }
  .qr { width: 100%; aspect-ratio: 1; border-radius: var(--r); overflow: hidden; display: grid; place-items: center; border: 1px solid var(--border); }
  .qr svg { width: 100%; height: 100%; display: block; }
  .ph { color: #888; font-size: 12.5px; padding: 20px; text-align: center; }
  .dim { opacity: 0.45; }
  label.row { gap: 8px; font-size: 13px; cursor: pointer; }
  @media (max-width: 1000px) { .layout { grid-template-columns: 1fr; } .preview { position: static; } }
</style>
