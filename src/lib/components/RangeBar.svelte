<script lang="ts">
  // Başlangıç–bitiş seçimi için çift tutamaçlı zaman çizgisi.
  import { time } from '../format';

  interface Props { start: number; end: number; duration: number; current?: number; onseek?: (t: number) => void }
  let { start = $bindable(), end = $bindable(), duration, current = 0, onseek }: Props = $props();

  let track = $state<HTMLDivElement>();
  let dragging: 'start' | 'end' | null = null;

  const pct = (t: number) => `${(Math.min(Math.max(t / (duration || 1), 0), 1)) * 100}%`;

  function tAt(clientX: number) {
    const r = track!.getBoundingClientRect();
    return Math.min(Math.max((clientX - r.left) / r.width, 0), 1) * duration;
  }
  function down(which: 'start' | 'end', e: PointerEvent) {
    dragging = which;
    (e.currentTarget as HTMLElement).setPointerCapture(e.pointerId);
    e.stopPropagation();
  }
  function move(e: PointerEvent) {
    if (!dragging) return;
    const t = Math.round(tAt(e.clientX) * 10) / 10;
    if (dragging === 'start') start = Math.min(t, end - 0.1);
    else end = Math.max(t, start + 0.1);
    onseek?.(dragging === 'start' ? start : end);
  }
  function up() {
    dragging = null;
  }
  function clickTrack(e: MouseEvent) {
    onseek?.(tAt(e.clientX));
  }
</script>

<div class="rb">
  <!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
  <div class="track" bind:this={track} onclick={clickTrack}>
    <div class="sel" style:left={pct(start)} style:width="calc({pct(end)} - {pct(start)})"></div>
    <div class="cur" style:left={pct(current)}></div>
    <button class="h" style:left={pct(start)} aria-label="Başlangıç" onpointerdown={(e) => down('start', e)} onpointermove={move} onpointerup={up}></button>
    <button class="h" style:left={pct(end)} aria-label="Bitiş" onpointerdown={(e) => down('end', e)} onpointermove={move} onpointerup={up}></button>
  </div>
  <div class="labels small faint"><span>0:00</span><span>{time(duration)}</span></div>
</div>

<style>
  .rb { padding: 8px 8px 0; }
  .track { position: relative; height: 34px; border-radius: 8px; background: var(--panel-3); cursor: pointer; }
  .sel { position: absolute; top: 0; bottom: 0; background: var(--accent-soft); border-top: 2px solid var(--accent); border-bottom: 2px solid var(--accent); }
  .cur { position: absolute; top: -3px; bottom: -3px; width: 2px; background: var(--text); transform: translateX(-1px); pointer-events: none; opacity: 0.8; }
  .h {
    position: absolute;
    top: -2px;
    bottom: -2px;
    width: 12px;
    transform: translateX(-6px);
    border-radius: 4px;
    border: 0;
    background: var(--accent);
    cursor: ew-resize;
    touch-action: none;
    padding: 0;
  }
  .h::after { content: ''; position: absolute; left: 5px; top: 30%; bottom: 30%; width: 2px; border-radius: 2px; background: var(--accent-text); opacity: 0.6; }
  .labels { display: flex; justify-content: space-between; margin-top: 4px; font-variant-numeric: tabular-nums; }
</style>
