import { listen } from '@tauri-apps/api/event';
import { api, type DepId, type DepStatus, type JobEvent, type ModelStatus } from './api';
import { errMsg } from './format';

// ───────────── Gezinme ─────────────
class NavState {
  current = $state<string>('home');
  go(id: string) {
    this.current = id;
  }
}
export const nav = new NavState();

// ───────────── Bildirimler ─────────────
export interface Toast { id: number; kind: 'info' | 'success' | 'error'; text: string }
class ToastState {
  list = $state<Toast[]>([]);
  private seq = 0;
  show(text: string, kind: Toast['kind'] = 'info', ms = 4000) {
    const id = ++this.seq;
    this.list.push({ id, kind, text });
    setTimeout(() => this.dismiss(id), ms);
  }
  error(e: unknown) {
    this.show(errMsg(e), 'error', 7000);
  }
  success(text: string) {
    this.show(text, 'success');
  }
  dismiss(id: number) {
    this.list = this.list.filter((t) => t.id !== id);
  }
}
export const toast = new ToastState();

// ───────────── Ayarlar ─────────────
const SETTINGS_KEY = 'toolbox.settings.v1';
class SettingsState {
  theme = $state<'dark' | 'light'>('dark');
  /** Dönüştürülen dosyaları kaynağın yanına kaydet */
  nextToSource = $state(true);
  /** Boşsa varsayılan klasör (İndirilenler/Toolbox) */
  outputDir = $state('');
  /** yt-dlp / gallery-dl için tarayıcı çerezleri */
  cookies = $state('');
  autoOpenJobs = $state(true);
  defaultDir = $state('');

  load() {
    try {
      const s = JSON.parse(localStorage.getItem(SETTINGS_KEY) ?? '{}');
      if (s.theme === 'light' || s.theme === 'dark') this.theme = s.theme;
      if (typeof s.nextToSource === 'boolean') this.nextToSource = s.nextToSource;
      if (typeof s.outputDir === 'string') this.outputDir = s.outputDir;
      if (typeof s.cookies === 'string') this.cookies = s.cookies;
      if (typeof s.autoOpenJobs === 'boolean') this.autoOpenJobs = s.autoOpenJobs;
    } catch { /* bozuk ayar: varsayılanlar */ }
  }
  save() {
    const data = {
      theme: this.theme, nextToSource: this.nextToSource, outputDir: this.outputDir,
      cookies: this.cookies, autoOpenJobs: this.autoOpenJobs,
    };
    localStorage.setItem(SETTINGS_KEY, JSON.stringify(data));
  }
  /** Dönüştürme çıktısı: null = kaynağın yanına */
  convertOut(): string | null {
    return this.nextToSource ? null : this.outputDir || this.defaultDir || null;
  }
  downloadOut(): string | null {
    return this.outputDir || this.defaultDir || null;
  }
  cookieArg(): string | null {
    return this.cookies || null;
  }
}
export const settings = new SettingsState();

// ───────────── İşler ─────────────
export type Job = JobEvent & { startedAt: number; updatedAt: number };
type JobListener = (j: Job) => void;

class JobsState {
  list = $state<Job[]>([]);
  panelOpen = $state(false);
  active = $derived(this.list.filter((j) => j.state === 'queued' || j.state === 'running').length);
  private listeners = new Set<JobListener>();

  async init() {
    await listen<JobEvent>('job', (e) => this.upsert(e.payload));
  }

  private upsert(ev: JobEvent) {
    const now = Date.now();
    const i = this.list.findIndex((j) => j.id === ev.id);
    let job: Job;
    if (i === -1) {
      job = { ...ev, startedAt: now, updatedAt: now };
      this.list.unshift(job);
      if (this.list.length > 200) this.list.length = 200;
    } else {
      const prev = this.list[i];
      job = {
        ...prev,
        ...ev,
        message: ev.message ?? (ev.state === 'running' ? prev.message : null),
        progress: ev.progress ?? (ev.state === 'running' ? prev.progress : null),
        outputs: ev.outputs.length ? ev.outputs : prev.outputs,
        updatedAt: now,
      };
      this.list[i] = job;
    }
    if (ev.state === 'done' && ev.message && ['deps', 'models'].includes(ev.tool)) toast.success(ev.message);
    this.listeners.forEach((fn) => fn(job));
  }

  /** Yeni başlatılan işler için çağrılır: paneli açar */
  started() {
    if (settings.autoOpenJobs) this.panelOpen = true;
  }

  on(fn: JobListener) {
    this.listeners.add(fn);
    return () => this.listeners.delete(fn);
  }

  get(id: string | null | undefined) {
    return id ? this.list.find((j) => j.id === id) : undefined;
  }

  byTool(...tools: string[]) {
    return this.list.filter((j) => tools.includes(j.tool));
  }

  clearFinished() {
    this.list = this.list.filter((j) => j.state === 'queued' || j.state === 'running');
  }

  remove(id: string) {
    this.list = this.list.filter((j) => j.id !== id);
  }

  cancel(id: string) {
    api.cancelJob(id).catch((e) => toast.error(e));
  }
}
export const jobs = new JobsState();

// ───────────── Bileşenler (FFmpeg, yt-dlp, gallery-dl) ─────────────
class DepsState {
  list = $state<DepStatus[]>([]);
  loaded = $state(false);
  /** dep → kurulum işinin kimliği */
  installing = $state<Partial<Record<DepId, string>>>({});

  async refresh() {
    try {
      this.list = await api.depsStatus();
    } catch (e) {
      toast.error(e);
    } finally {
      this.loaded = true;
    }
  }
  has(id: DepId) {
    return this.list.find((d) => d.id === id)?.installed ?? false;
  }
  get(id: DepId) {
    return this.list.find((d) => d.id === id);
  }
  async install(id: DepId) {
    try {
      const jobId = await api.installDep(id);
      this.installing[id] = jobId;
    } catch (e) {
      toast.error(e);
    }
  }
  onJob(j: Job) {
    if (j.tool !== 'deps' || (j.state !== 'done' && j.state !== 'error' && j.state !== 'cancelled')) return;
    for (const [k, v] of Object.entries(this.installing)) if (v === j.id) delete this.installing[k as DepId];
    if (j.state === 'error') toast.error(j.message ?? 'Kurulum başarısız');
    this.refresh();
  }
}
export const deps = new DepsState();

// ───────────── AI modelleri ─────────────
class ModelsState {
  list = $state<ModelStatus[]>([]);
  installing = $state<Record<string, string>>({});

  async refresh() {
    try {
      this.list = await api.modelsStatus();
    } catch (e) {
      toast.error(e);
    }
  }
  async install(id: string) {
    try {
      this.installing[id] = await api.installModel(id);
    } catch (e) {
      toast.error(e);
    }
  }
  onJob(j: Job) {
    if (j.tool !== 'models' || (j.state !== 'done' && j.state !== 'error' && j.state !== 'cancelled')) return;
    for (const [k, v] of Object.entries(this.installing)) if (v === j.id) delete this.installing[k];
    if (j.state === 'error') toast.error(j.message ?? 'Model indirilemedi');
    this.refresh();
  }
}
export const models = new ModelsState();

// ───────────── Sürükle-bırak ─────────────
class DropState {
  hovering = $state(false);
  handler: ((paths: string[]) => void) | null = null;
}
export const drop = new DropState();
