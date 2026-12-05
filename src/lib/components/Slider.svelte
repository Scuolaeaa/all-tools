<script lang="ts">
  interface Props {
    value: number;
    min?: number;
    max?: number;
    step?: number;
    label?: string;
    format?: (v: number) => string;
    oninput?: (v: number) => void;
  }
  let { value = $bindable(), min = 0, max = 100, step = 1, label, format = (v) => String(v), oninput }: Props = $props();
  const fill = $derived(`${((value - min) / (max - min || 1)) * 100}%`);
</script>

<div class="sl">
  {#if label}
    <div class="top"><span class="lbl">{label}</span><span class="val">{format(value)}</span></div>
  {/if}
  <input
    type="range"
    {min}
    {max}
    {step}
    bind:value
    style:--fill={fill}
    oninput={() => oninput?.(value)}
  />
</div>

<style>
  .sl { display: flex; flex-direction: column; gap: 4px; }
  .top { display: flex; justify-content: space-between; font-size: 12.5px; }
  .lbl { font-weight: 600; color: var(--text-2); }
  .val { font-variant-numeric: tabular-nums; color: var(--text); font-weight: 600; }
</style>
