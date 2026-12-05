<script lang="ts">
  import { onMount } from 'svelte';
  import { open } from '@tauri-apps/plugin-dialog';
  import { api, type FileEntry } from '../api';
  import { drop, toast } from '../state.svelte';
  import Icon from './Icon.svelte';

  interface Props {
    exts: string[];
    multiple?: boolean;
    onfiles: (files: FileEntry[]) => void;
    title?: string;
    hint?: string;
    compact?: boolean;
  }
  let { exts, multiple = true, onfiles, title, hint, compact = false }: Props = $props();

  async function handle(paths: string[]) {
    if (!paths.length) return;
    try {
      const files = await api.collectFiles(paths, exts);
      if (!files.length) {
        toast.show('Bu araçla uyumlu dosya bulunamadı', 'error');
        return;
      }
      onfiles(multiple ? files : files.slice(0, 1));
    } catch (e) {
      toast.error(e);
    }
  }

  onMount(() => {
    drop.handler = handle;
    return () => {
      if (drop.handler === handle) drop.handler = null;
    };
  });

  async function browse() {
    const sel = await open({
      multiple,
      filters: exts.length ? [{ name: 'Desteklenen dosyalar', extensions: exts }] : undefined,
    });
    if (!sel) return;
    handle(Array.isArray(sel) ? sel : [sel]);
  }

  const extLabel = $derived(
    exts.length ? exts.slice(0, 7).map((e) => e.toUpperCase()).join(' · ') + (exts.length > 7 ? ' …' : '') : 'Tüm dosyalar',
  );
</script>

<button type="button" class="dz" class:hover={drop.hovering} class:compact onclick={browse}>
  <span class="ic"><Icon name="upload" size={compact ? 18 : 22} /></span>
  <span class="txt">
    <strong>{title ?? (multiple ? 'Dosyaları sürükleyip bırakın' : 'Dosyayı sürükleyip bırakın')}</strong>
    <span>{hint ?? `ya da seçmek için tıklayın — ${extLabel}`}</span>
  </span>
</button>

<style>
  .dz {
    width: 100%;
    display: flex;
    align-items: center;
    justify-content: center;
    gap: 16px;
    padding: 34px 20px;
    border-radius: var(--r-lg);
    border: 1.5px dashed var(--border-2);
    background: var(--panel);
    cursor: pointer;
    text-align: left;
    transition: border-color 0.15s, background 0.15s;
  }
  .dz:hover, .dz.hover { border-color: var(--accent-line); background: color-mix(in srgb, var(--accent-soft) 50%, var(--panel)); }
  .dz.hover .ic { transform: translateY(-2px); background: var(--accent); color: var(--accent-text); }
  .dz.compact { padding: 14px 16px; justify-content: flex-start; }
  .ic {
    display: grid;
    place-items: center;
    width: 46px;
    height: 46px;
    border-radius: 12px;
    background: var(--accent-soft);
    color: var(--accent);
    transition: all 0.2s var(--ease);
  }
  .compact .ic { width: 36px; height: 36px; border-radius: 10px; }
  .txt { display: flex; flex-direction: column; gap: 3px; }
  strong { font-size: 14px; font-weight: 600; }
  .compact strong { font-size: 13px; }
  .txt span { color: var(--text-3); font-size: 12.5px; }
</style>
