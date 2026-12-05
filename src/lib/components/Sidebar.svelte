<script lang="ts">
  import { GROUPS, TOOLS } from '../tools';
  import { jobs, nav, settings } from '../state.svelte';
  import Icon from './Icon.svelte';

  let query = $state('');
  let searchEl: HTMLInputElement;

  const norm = (s: string) => s.toLocaleLowerCase('tr').normalize('NFD').replace(/[̀-ͯ]/g, '');
  const filtered = $derived.by(() => {
    const q = norm(query.trim());
    if (!q) return TOOLS;
    return TOOLS.filter((t) => norm(`${t.title} ${t.short} ${t.keywords}`).includes(q));
  });

  function onkey(e: KeyboardEvent) {
    if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === 'k') {
      e.preventDefault();
      searchEl?.focus();
      searchEl?.select();
    }
  }
  function onSearchKey(e: KeyboardEvent) {
    if (e.key === 'Enter' && filtered.length) {
      nav.go(filtered[0].id);
      query = '';
      searchEl.blur();
    } else if (e.key === 'Escape') {
      query = '';
      searchEl.blur();
    }
  }
</script>

<svelte:window onkeydown={onkey} />

<nav class="sb">
  <button class="brand" onclick={() => nav.go('home')}>
    <span class="logo" aria-hidden="true"><i></i><i class="a"></i><i class="d"></i><i></i></span>
    <span class="name">Toolbox</span>
  </button>

  <label class="search">
    <Icon name="search" size={15} />
    <input bind:this={searchEl} bind:value={query} placeholder="Araç ara" onkeydown={onSearchKey} />
    <kbd>Ctrl K</kbd>
  </label>

  <div class="scroll">
    <button class="item" class:on={nav.current === 'home'} onclick={() => nav.go('home')}>
      <Icon name="home" size={17} /> <span>Ana sayfa</span>
    </button>
    {#each GROUPS as g (g.id)}
      {@const items = filtered.filter((t) => t.group === g.id)}
      {#if items.length}
        <div class="group">{g.title}</div>
        {#each items as t (t.id)}
          <button class="item" class:on={nav.current === t.id} onclick={() => nav.go(t.id)}>
            <Icon name={t.icon} size={17} /> <span class="ellipsis">{t.short}</span>
          </button>
        {/each}
      {/if}
    {/each}
    {#if !filtered.length}
      <p class="none">“{query}” için araç yok</p>
    {/if}
  </div>

  <div class="foot">
    <button class="item" onclick={() => (jobs.panelOpen = !jobs.panelOpen)}>
      <Icon name="activity" size={17} /> <span>İşlemler</span>
      {#if jobs.active}<span class="count">{jobs.active}</span>{/if}
    </button>
    <div class="row" style="gap:4px">
      <button class="item" style="flex:1" class:on={nav.current === 'settings'} onclick={() => nav.go('settings')}>
        <Icon name="settings" size={17} /> <span>Ayarlar</span>
      </button>
      <button
        class="btn ghost icon"
        title={settings.theme === 'dark' ? 'Açık tema' : 'Koyu tema'}
        onclick={() => (settings.theme = settings.theme === 'dark' ? 'light' : 'dark')}
      >
        <Icon name={settings.theme === 'dark' ? 'sun' : 'moon'} size={16} />
      </button>
    </div>
  </div>
</nav>

<style>
  .sb { display: flex; flex-direction: column; height: 100%; background: var(--bg-2); border-right: 1px solid var(--border); padding: 14px 10px 10px; gap: 12px; }
  .brand { display: flex; align-items: center; gap: 10px; padding: 4px 8px; border: 0; background: none; cursor: pointer; }
  .logo { display: grid; grid-template-columns: 1fr 1fr; gap: 3px; width: 22px; height: 22px; }
  .logo i { border-radius: 3px; background: var(--text); }
  .logo i.a { background: var(--accent); border-radius: 50%; }
  .logo i.d { opacity: 0.5; }
  .name { font-family: var(--font-display); font-weight: 700; font-size: 16px; letter-spacing: -0.02em; }

  .search { display: flex; align-items: center; gap: 8px; padding: 0 8px 0 10px; height: 34px; border-radius: var(--r); background: var(--panel); border: 1px solid var(--border); color: var(--text-3); }
  .search:focus-within { border-color: var(--accent-line); }
  .search input { flex: 1; min-width: 0; border: 0; outline: 0; background: none; font-size: 13px; color: var(--text); }
  .search input::placeholder { color: var(--text-3); }
  kbd { font-family: var(--font); font-size: 10.5px; padding: 1px 5px; border-radius: 4px; border: 1px solid var(--border-2); color: var(--text-3); }

  .scroll { flex: 1; overflow-y: auto; display: flex; flex-direction: column; gap: 1px; margin: 0 -4px; padding: 0 4px; }
  .group { font-size: 11px; font-weight: 700; text-transform: uppercase; letter-spacing: 0.08em; color: var(--text-3); padding: 14px 10px 6px; }
  .item {
    display: flex;
    align-items: center;
    gap: 10px;
    width: 100%;
    height: 34px;
    padding: 0 10px;
    border: 0;
    border-radius: 8px;
    background: transparent;
    color: var(--text-2);
    font-weight: 500;
    cursor: pointer;
    text-align: left;
    transition: background 0.12s, color 0.12s;
  }
  .item:hover { background: var(--panel); color: var(--text); }
  .item.on { background: var(--panel-2); color: var(--text); box-shadow: inset 0 0 0 1px var(--border); }
  .item.on :global(.icon) { color: var(--accent); }
  .none { color: var(--text-3); font-size: 12.5px; padding: 10px; }
  .foot { display: flex; flex-direction: column; gap: 2px; border-top: 1px solid var(--border); padding-top: 8px; }
  .count { margin-left: auto; min-width: 20px; height: 20px; padding: 0 6px; border-radius: 99px; background: var(--accent); color: var(--accent-text); font-size: 11px; font-weight: 700; display: grid; place-items: center; }
</style>
