<script lang="ts">
  interface Props { checked: boolean; label: string; desc?: string; disabled?: boolean }
  let { checked = $bindable(), label, desc, disabled = false }: Props = $props();
</script>

<label class="tg" class:disabled>
  <span class="txt">
    <span class="lbl">{label}</span>
    {#if desc}<span class="desc">{desc}</span>{/if}
  </span>
  <input type="checkbox" bind:checked {disabled} />
  <span class="sw" aria-hidden="true"></span>
</label>

<style>
  .tg { display: flex; align-items: center; gap: 14px; cursor: pointer; padding: 4px 0; }
  .tg.disabled { opacity: 0.5; cursor: not-allowed; }
  .txt { flex: 1; display: flex; flex-direction: column; gap: 2px; }
  .lbl { font-weight: 550; }
  .desc { font-size: 12px; color: var(--text-3); }
  input { position: absolute; opacity: 0; pointer-events: none; }
  .sw { position: relative; width: 36px; height: 21px; border-radius: 99px; background: var(--panel-3); border: 1px solid var(--border-2); transition: background 0.18s; flex-shrink: 0; }
  .sw::after { content: ''; position: absolute; top: 2px; left: 2px; width: 15px; height: 15px; border-radius: 50%; background: var(--text-2); transition: transform 0.2s var(--ease), background 0.18s; }
  input:checked + .sw { background: var(--accent); border-color: transparent; }
  input:checked + .sw::after { transform: translateX(15px); background: #fff; }
  input:focus-visible + .sw { outline: 2px solid var(--accent); outline-offset: 2px; }
</style>
