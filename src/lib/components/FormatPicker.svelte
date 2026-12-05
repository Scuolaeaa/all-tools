<script lang="ts" module>
  export interface FormatOption { value: string; label: string; hint?: string }
  export interface FormatGroup { label?: string; items: FormatOption[] }
</script>

<script lang="ts">
  interface Props { groups: FormatGroup[]; value: string }
  let { groups, value = $bindable() }: Props = $props();
</script>

<div class="fp">
  {#each groups as g, gi (gi)}
    <div class="grp">
      {#if g.label}<span class="glabel">{g.label}</span>{/if}
      <div class="items">
        {#each g.items as it (it.value)}
          <button type="button" class="fmt" class:on={value === it.value} onclick={() => (value = it.value)}>
            <span class="name">{it.label}</span>
            {#if it.hint}<span class="hint">{it.hint}</span>{/if}
          </button>
        {/each}
      </div>
    </div>
  {/each}
</div>

<style>
  .fp { display: flex; flex-direction: column; gap: 14px; }
  .grp { display: flex; flex-direction: column; gap: 8px; }
  .glabel { font-size: 12px; font-weight: 600; color: var(--text-3); }
  .items { display: grid; grid-template-columns: repeat(auto-fill, minmax(104px, 1fr)); gap: 8px; }
  .fmt {
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    gap: 2px;
    padding: 10px 12px;
    border-radius: var(--r);
    border: 1px solid var(--border);
    background: var(--panel-2);
    cursor: pointer;
    text-align: left;
    transition: all 0.15s;
  }
  .fmt:hover { border-color: var(--border-2); background: var(--panel-3); }
  .fmt.on { border-color: var(--accent); background: var(--accent-soft); box-shadow: inset 0 0 0 1px var(--accent); }
  .name { font-weight: 700; font-size: 13.5px; letter-spacing: 0.02em; }
  .fmt.on .name { color: var(--accent); }
  .hint { font-size: 11.5px; color: var(--text-3); }
</style>
