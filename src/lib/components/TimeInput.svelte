<script lang="ts">
  import { parseTime, time } from '../format';

  interface Props { value: number; label: string; max?: number }
  let { value = $bindable(), label, max = Infinity }: Props = $props();

  let text = $state('');
  let focused = $state(false);
  $effect(() => {
    if (!focused) text = time(value, true);
  });

  function commit() {
    const v = parseTime(text);
    if (v != null) value = Math.min(v, max);
    text = time(value, true);
  }
</script>

<label class="field">
  <span class="label">{label}</span>
  <input
    class="input mono"
    style="width:120px"
    bind:value={text}
    onfocus={() => (focused = true)}
    onblur={() => { focused = false; commit(); }}
    onkeydown={(e) => e.key === 'Enter' && (e.currentTarget as HTMLInputElement).blur()}
  />
</label>
