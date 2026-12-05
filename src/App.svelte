<script lang="ts">
  import { onMount } from 'svelte';
  import { getCurrentWebview } from '@tauri-apps/api/webview';
  import { api } from './lib/api';
  import { deps, drop, jobs, models, nav, settings } from './lib/state.svelte';
  import { toolById } from './lib/tools';
  import Sidebar from './lib/components/Sidebar.svelte';
  import JobsPanel from './lib/components/JobsPanel.svelte';
  import Toasts from './lib/components/Toasts.svelte';
  import Icon from './lib/components/Icon.svelte';
  import Home from './tools/Home.svelte';
  import Settings from './tools/Settings.svelte';

  settings.load();

  onMount(() => {
    jobs.init();
    const offDeps = jobs.on((j) => deps.onJob(j));
    const offModels = jobs.on((j) => models.onJob(j));
    deps.refresh();
    models.refresh();
    api.defaultOutputDir().then((d) => (settings.defaultDir = d));

    const unlisten = getCurrentWebview().onDragDropEvent((e) => {
      const p = e.payload;
      if (p.type === 'enter' || p.type === 'over') drop.hovering = drop.handler != null;
      else if (p.type === 'drop') {
        drop.hovering = false;
        drop.handler?.(p.paths);
      } else drop.hovering = false;
    });

    return () => {
      offDeps();
      offModels();
      unlisten.then((f) => f());
    };
  });

  $effect(() => {
    document.documentElement.dataset.theme = settings.theme;
  });
  $effect(() => {
    settings.save();
  });

  const tool = $derived(toolById(nav.current));
  let mainEl: HTMLElement;
  $effect(() => {
    nav.current;
    mainEl?.scrollTo({ top: 0 });
  });
</script>

<div class="app">
  <Sidebar />
  <main bind:this={mainEl}>
    <div class="content">
      {#if nav.current === 'settings'}
        <Settings />
      {:else if tool}
        {#key tool.id}
          <header class="head fade-in">
            <span class="hic"><Icon name={tool.icon} size={22} /></span>
            <div>
              <h1>{tool.title}</h1>
              <p class="muted">{tool.desc}</p>
            </div>
          </header>
          <div class="body fade-in">
            <tool.component />
          </div>
        {/key}
      {:else}
        <Home />
      {/if}
    </div>
  </main>
  <JobsPanel />
  <Toasts />
</div>

<style>
  .app { display: grid; grid-template-columns: var(--sidebar) 1fr; height: 100vh; }
  main { overflow-y: auto; overflow-x: hidden; scrollbar-gutter: stable; }
  .content { max-width: 900px; margin: 0 auto; padding: 30px 34px 0; min-height: 100%; display: flex; flex-direction: column; }
  .head { display: flex; align-items: center; gap: 16px; margin-bottom: 24px; }
  .hic { display: grid; place-items: center; width: 48px; height: 48px; border-radius: 14px; background: var(--accent-soft); color: var(--accent); flex-shrink: 0; }
  h1 { font-size: 22px; }
  .head p { margin-top: 3px; }
  .body { flex: 1; display: flex; flex-direction: column; gap: 16px; }
</style>
