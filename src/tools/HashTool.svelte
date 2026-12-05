<script lang="ts">
  import { writeText } from '../lib/clipboard';
  import { api, type FileEntry, type HashResult } from '../lib/api';
  import { bytes } from '../lib/format';
  import { toast } from '../lib/state.svelte';
  import DropZone from '../lib/components/DropZone.svelte';
  import Icon from '../lib/components/Icon.svelte';

  const ALGOS = [
    { id: 'md5', label: 'MD5' },
    { id: 'sha1', label: 'SHA-1' },
    { id: 'sha256', label: 'SHA-256' },
    { id: 'sha512', label: 'SHA-512' },
    { id: 'blake3', label: 'BLAKE3' },
  ];

  let algos = $state<string[]>(['md5', 'sha256']);
  let results = $state<HashResult[]>([]);
  let busy = $state(false);
  let compare = $state('');
  let lastFiles = $state<FileEntry[]>([]);

  const cmp = $derived(compare.trim().toLowerCase().replace(/\s+/g, ''));
  const matchFound = $derived(!!cmp && results.some((r) => Object.values(r.hashes).includes(cmp)));

  async function run(files: FileEntry[]) {
    lastFiles = files;
    if (!algos.length) return toast.show('En az bir algoritma seçin', 'error');
    busy = true;
    try {
      results = await api.hashFiles(files.map((f) => f.path), algos);
    } catch (e) {
      toast.error(e);
    } finally {
      busy = false;
    }
  }

  function toggle(id: string) {
    algos = algos.includes(id) ? algos.filter((a) => a !== id) : [...algos, id];
  }

  async function copy(v: string) {
    if (await writeText(v)) toast.show('Kopyalandı', 'success');
  }
</script>

<section class="card stack-sm">
  <div class="card-title" style="margin:0">Algoritmalar</div>
  <div class="row-wrap">
    {#each ALGOS as a (a.id)}
      <button class="chip" class:on={algos.includes(a.id)} onclick={() => toggle(a.id)}>
        {#if algos.includes(a.id)}<Icon name="check" size={13} />{/if}
        {a.label}
      </button>
    {/each}
    {#if lastFiles.length}
      <div class="spacer"></div>
      <button class="btn sm" disabled={busy} onclick={() => run(lastFiles)}><Icon name="refresh" size={14} /> Yeniden hesapla</button>
    {/if}
  </div>
</section>

<DropZone exts={[]} onfiles={run} compact={results.length > 0} title={busy ? 'Hesaplanıyor…' : undefined} hint="Her boyutta dosya — büyük dosyalar tek geçişte, paralel okunur" />

<label class="cmp" class:ok={cmp && matchFound} class:bad={cmp && results.length && !matchFound}>
  <Icon name={cmp && results.length ? (matchFound ? 'check' : 'alert') : 'search'} size={16} />
  <input class="mono" bind:value={compare} placeholder="Karşılaştırmak için beklenen özeti yapıştırın (isteğe bağlı)" spellcheck="false" />
  {#if cmp && results.length}<strong>{matchFound ? 'Eşleşti' : 'Eşleşmedi'}</strong>{/if}
</label>

{#each results as r (r.path)}
  <section class="card res fade-in">
    <div class="row" style="margin-bottom:10px">
      <Icon name="hash" size={16} class="faint" />
      <strong class="ellipsis" title={r.path}>{r.name}</strong>
      <span class="faint small">{bytes(r.size)}</span>
    </div>
    {#if r.error}
      <p class="small" style="color:var(--err)">{r.error}</p>
    {:else}
      {#each ALGOS.filter((a) => r.hashes[a.id]) as a (a.id)}
        {@const v = r.hashes[a.id]}
        <div class="hrow" class:hit={cmp && v === cmp}>
          <span class="alg">{a.label}</span>
          <code class="selectable">{v}</code>
          <button class="btn ghost sm icon" title="Kopyala" onclick={() => copy(v)}><Icon name="copy" size={14} /></button>
        </div>
      {/each}
    {/if}
  </section>
{/each}

<style>
  .cmp { display: flex; align-items: center; gap: 10px; padding: 0 14px; height: 42px; border-radius: var(--r); border: 1px solid var(--border); background: var(--panel); color: var(--text-3); }
  .cmp input { flex: 1; border: 0; outline: 0; background: none; color: var(--text); }
  .cmp.ok { border-color: color-mix(in srgb, var(--ok) 50%, transparent); color: var(--ok); }
  .cmp.bad { border-color: color-mix(in srgb, var(--err) 50%, transparent); color: var(--err); }
  .res { padding: 14px 16px; }
  .hrow { display: flex; align-items: center; gap: 12px; padding: 5px 4px 5px 8px; border-radius: var(--r-sm); }
  .hrow:hover { background: var(--panel-2); }
  .hrow.hit { background: color-mix(in srgb, var(--ok) 12%, transparent); }
  .alg { width: 64px; flex-shrink: 0; font-size: 11.5px; font-weight: 700; color: var(--text-3); }
  code { flex: 1; font-family: var(--mono); font-size: 12px; word-break: break-all; }
</style>
