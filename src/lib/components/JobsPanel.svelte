<script lang="ts">
  import { api } from '../api';
  import { fileName } from '../format';
  import { jobs, toast } from '../state.svelte';
  import { toolById } from '../tools';
  import Icon from './Icon.svelte';

  const STATE_LABEL = { queued: 'Sırada', running: 'Çalışıyor', done: 'Tamamlandı', error: 'Hata', cancelled: 'İptal edildi' };

  function reveal(p: string) {
    api.reveal(p).catch((e) => toast.error(e));
  }
  function openFile(p: string) {
    api.open(p).catch((e) => toast.error(e));
  }
  function onkey(e: KeyboardEvent) {
    if (e.key === 'Escape' && jobs.panelOpen) jobs.panelOpen = false;
  }
</script>

<svelte:window onkeydown={onkey} />

{#if jobs.panelOpen}
  <button class="scrim" aria-label="Kapat" onclick={() => (jobs.panelOpen = false)}></button>
{/if}

<aside class="panel" class:open={jobs.panelOpen} aria-hidden={!jobs.panelOpen}>
  <header>
    <h3>İşlemler</h3>
    {#if jobs.active}<span class="badge accent">{jobs.active} etkin</span>{/if}
    <div class="spacer"></div>
    <button class="btn ghost sm" disabled={jobs.list.length === jobs.active} onclick={() => jobs.clearFinished()}>Bitenleri temizle</button>
    <button class="btn ghost sm icon" title="Kapat" onclick={() => (jobs.panelOpen = false)}><Icon name="x" size={16} /></button>
  </header>

  <div class="list">
    {#each jobs.list as j (j.id)}
      {@const tool = toolById(j.tool)}
      <div class="job" class:done={j.state === 'done'} class:err={j.state === 'error'}>
        <div class="top">
          <span class="tic"><Icon name={tool?.icon ?? (j.tool === 'deps' || j.tool === 'models' ? 'box' : 'activity')} size={15} /></span>
          <div class="meta">
            <span class="title ellipsis" title={j.title}>{j.title}</span>
            <span class="sub">
              <span class="st st-{j.state}">{STATE_LABEL[j.state]}</span>
              {#if j.message && j.state !== 'error'}<span class="ellipsis">· {j.message}</span>{/if}
            </span>
          </div>
          {#if j.state === 'queued' || j.state === 'running'}
            <button class="btn ghost sm icon danger" title="İptal et" onclick={() => jobs.cancel(j.id)}><Icon name="x" size={15} /></button>
          {:else}
            <button class="btn ghost sm icon" title="Listeden kaldır" onclick={() => jobs.remove(j.id)}><Icon name="x" size={14} /></button>
          {/if}
        </div>

        {#if j.state === 'running' || j.state === 'queued'}
          <div class="progress" class:indeterminate={j.progress == null}>
            <i style:width="{(j.progress ?? 0) * 100}%"></i>
          </div>
        {/if}

        {#if j.state === 'error' && j.message}
          <p class="errmsg selectable">{j.message}</p>
        {/if}

        {#if j.state === 'done' && j.outputs.length}
          <div class="outs">
            {#each j.outputs.slice(0, 3) as o (o)}
              <div class="out">
                <button class="lnk ellipsis" title="Aç: {o}" onclick={() => openFile(o)}>{fileName(o)}</button>
                <button class="btn ghost sm icon" title="Klasörde göster" onclick={() => reveal(o)}><Icon name="folder-open" size={14} /></button>
              </div>
            {/each}
            {#if j.outputs.length > 3}
              <button class="more" onclick={() => reveal(j.outputs[0])}>+{j.outputs.length - 3} dosya daha · klasörü aç</button>
            {/if}
          </div>
        {/if}
      </div>
    {:else}
      <div class="empty">
        <div class="stack-sm" style="align-items:center">
          <Icon name="activity" size={28} />
          <span>Henüz bir işlem yok.<br />Başlattığınız dönüştürme ve indirmeler burada görünür.</span>
        </div>
      </div>
    {/each}
  </div>
</aside>

<style>
  .scrim { position: fixed; inset: 0; background: rgba(0, 0, 0, 0.25); border: 0; z-index: 40; animation: fade 0.2s; }
  @keyframes fade { from { opacity: 0; } }
  .panel {
    position: fixed;
    top: 0;
    right: 0;
    bottom: 0;
    width: 400px;
    max-width: 92vw;
    display: flex;
    flex-direction: column;
    background: var(--bg-2);
    border-left: 1px solid var(--border);
    box-shadow: var(--shadow);
    transform: translateX(105%);
    transition: transform 0.28s var(--ease);
    z-index: 50;
  }
  .panel.open { transform: none; }
  header { display: flex; align-items: center; gap: 8px; padding: 16px 14px 12px 18px; border-bottom: 1px solid var(--border); }
  h3 { font-size: 15px; }
  .list { flex: 1; overflow-y: auto; padding: 10px; display: flex; flex-direction: column; gap: 8px; }
  .job { background: var(--panel); border: 1px solid var(--border); border-radius: var(--r); padding: 10px 10px 10px 12px; display: flex; flex-direction: column; gap: 9px; }
  .top { display: flex; align-items: center; gap: 10px; }
  .tic { display: grid; place-items: center; width: 30px; height: 30px; border-radius: 8px; background: var(--panel-3); color: var(--text-2); flex-shrink: 0; }
  .done .tic { background: color-mix(in srgb, var(--ok) 16%, transparent); color: var(--ok); }
  .err .tic { background: color-mix(in srgb, var(--err) 16%, transparent); color: var(--err); }
  .meta { flex: 1; min-width: 0; display: flex; flex-direction: column; gap: 1px; }
  .title { font-weight: 600; font-size: 13px; }
  .sub { display: flex; gap: 5px; font-size: 12px; color: var(--text-3); min-width: 0; }
  .st { flex-shrink: 0; font-weight: 600; }
  .st-running { color: var(--accent); }
  .st-done { color: var(--ok); }
  .st-error { color: var(--err); }
  .errmsg { font-size: 12px; color: var(--err); background: color-mix(in srgb, var(--err) 8%, transparent); border-radius: var(--r-sm); padding: 8px 10px; white-space: pre-wrap; word-break: break-word; max-height: 120px; overflow-y: auto; }
  .outs { display: flex; flex-direction: column; gap: 2px; }
  .out { display: flex; align-items: center; gap: 4px; }
  .lnk { flex: 1; text-align: left; border: 0; background: none; padding: 4px 6px; border-radius: 6px; color: var(--text-2); font-size: 12.5px; cursor: pointer; }
  .lnk:hover { background: var(--panel-2); color: var(--accent); }
  .more { border: 0; background: none; color: var(--text-3); font-size: 12px; text-align: left; padding: 2px 6px; cursor: pointer; }
  .more:hover { color: var(--accent); }
</style>
