<script lang="ts" generics="T extends string | number">
  interface Option { value: T; label: string; hint?: string; disabled?: boolean }
  interface Props { options: Option[]; value: T; full?: boolean; onchange?: (v: T) => void }
  let { options, value = $bindable(), full = false, onchange }: Props = $props();
</script>

<div class="seg" class:full role="radiogroup">
  {#each options as o (o.value)}
    <button
      type="button"
      role="radio"
      aria-checked={value === o.value}
      class:on={value === o.value}
      disabled={o.disabled}
      title={o.hint}
      onclick={() => { value = o.value; onchange?.(o.value); }}
    >
      {o.label}
    </button>
  {/each}
</div>

<style>
  .seg {
    display: inline-flex;
    padding: 3px;
    gap: 2px;
    border-radius: var(--r);
    background: var(--panel-2);
    border: 1px solid var(--border);
    max-width: 100%;
    overflow-x: auto;
  }
  .seg.full { display: flex; width: 100%; }
  .seg.full button { flex: 1; }
  button {
    height: 30px;
    padding: 0 13px;
    border: 0;
    border-radius: 7px;
    background: transparent;
    color: var(--text-2);
    font-weight: 550;
    font-size: 12.5px;
    cursor: pointer;
    white-space: nowrap;
    transition: background 0.15s, color 0.15s;
  }
  button:hover:not(.on):not(:disabled) { color: var(--text); background: var(--panel-3); }
  button.on { background: var(--panel); color: var(--text); box-shadow: 0 1px 3px rgba(0, 0, 0, 0.25), inset 0 0 0 1px var(--border-2); }
  button:disabled { opacity: 0.4; cursor: not-allowed; }
</style>
