import { invoke } from '@tauri-apps/api/core';

export type DepId = 'ffmpeg' | 'yt-dlp' | 'gallery-dl';
export type JobState = 'queued' | 'running' | 'done' | 'error' | 'cancelled';

export interface JobEvent {
  id: string;
  tool: string;
  title: string;
  state: JobState;
  progress: number | null;
  message: string | null;
  outputs: string[];
}
export interface FileEntry { path: string; name: string; size: number }
export interface DepStatus { id: DepId; name: string; installed: boolean; path: string | null; version: string | null; managed: boolean }
export interface MediaInfo {
  duration: number; width: number; height: number; fps: number;
  vcodec: string | null; acodec: string | null; bitrate: number; size: number;
  hasVideo: boolean; hasAudio: boolean;
}
export interface UrlInfo {
  title: string; thumbnail: string | null; duration: number | null; uploader: string | null; site: string | null;
  isPlaylist: boolean; entries: number | null; heights: number[]; webpageUrl: string; hasVideo: boolean;
}
export interface Thumb { url: string; width: number | null; height: number | null; label: string }
export interface ModelStatus { id: string; name: string; desc: string; sizeMb: number; installed: boolean }
export interface HashResult { path: string; name: string; size: number; hashes: Record<string, string>; error: string | null }
export interface QrMatrix { size: number; modules: boolean[] }
export interface ResizeSpec { mode: 'percent' | 'fit' | 'exact'; width?: number | null; height?: number | null; percent?: number | null }
export interface Preview { width: number; height: number; origWidth: number; origHeight: number; data: Uint8ClampedArray<ArrayBuffer> }

export const VIDEO_EXTS = ['mp4', 'mkv', 'webm', 'mov', 'avi', 'm4v', 'flv', 'wmv', 'mpg', 'mpeg', 'ts', 'm2ts', 'mts', '3gp', 'ogv'];
export const AUDIO_EXTS = ['mp3', 'm4a', 'aac', 'wav', 'flac', 'ogg', 'opus', 'wma', 'aiff', 'aif', 'amr'];
export const IMAGE_EXTS = ['png', 'jpg', 'jpeg', 'webp', 'bmp', 'gif', 'tif', 'tiff', 'ico', 'tga', 'qoi', 'pnm', 'ppm', 'pgm'];
export const AUDIO_FORMATS = ['mp3', 'm4a', 'aac', 'wav', 'flac', 'ogg', 'opus'];

export const api = {
  collectFiles: (paths: string[], exts: string[]) => invoke<FileEntry[]>('collect_files', { paths, exts }),
  defaultOutputDir: () => invoke<string>('default_output_dir'),
  reveal: (path: string) => invoke<void>('reveal_path', { path }),
  open: (path: string) => invoke<void>('open_path', { path }),
  cancelJob: (id: string) => invoke<void>('cancel_job', { id }),

  depsStatus: () => invoke<DepStatus[]>('deps_status'),
  installDep: (dep: DepId) => invoke<string>('install_dep', { dep }),

  probe: (path: string) => invoke<MediaInfo>('media_probe', { path }),
  mediaConvert: (opts: {
    inputs: string[]; format: string; quality: string; maxHeight: number | null; normalize: boolean; outputDir: string | null;
  }) => invoke<string[]>('media_convert', { opts }),
  mediaTrim: (opts: { input: string; start: number; end: number; precise: boolean; outputDir: string | null }) =>
    invoke<string>('media_trim', { opts }),
  mediaCompress: (opts: { input: string; targetMb: number; maxHeight: number | null; outputDir: string | null }) =>
    invoke<string>('media_compress', { opts }),
  mediaGif: (opts: { input: string; start: number; duration: number; fps: number; width: number; outputDir: string | null }) =>
    invoke<string>('media_gif', { opts }),
  mediaFrame: (path: string, time: number, outputDir: string | null) => invoke<string>('media_frame', { path, time, outputDir }),

  urlInfo: (url: string, cookies: string | null) => invoke<UrlInfo>('url_info', { url, cookies }),
  downloadMedia: (opts: {
    url: string; mode: 'video' | 'audio'; quality: number | null; container: string; audioFormat: string;
    playlist: boolean; subtitles: boolean; metadata: boolean; cookies: string | null; outputDir: string | null; title: string | null;
  }) => invoke<string>('download_media', { opts }),
  downloadGallery: (opts: { url: string; cookies: string | null; outputDir: string | null }) =>
    invoke<string>('download_gallery', { opts }),
  thumbLookup: (url: string) => invoke<Thumb[]>('thumb_lookup', { url }),
  saveImageUrl: (url: string, format: string, name: string | null, outputDir: string | null) =>
    invoke<string>('save_image_url', { url, format, name, outputDir }),

  imageConvert: (opts: {
    inputs: string[]; format: string; quality: number; resize: ResizeSpec | null; suffix: string | null; outputDir: string | null;
  }) => invoke<string>('image_convert', { opts }),
  imagePreview: async (path: string, max: number): Promise<Preview> => {
    const buf = await invoke<ArrayBuffer>('image_preview', { path, max });
    const v = new DataView(buf);
    const width = v.getUint32(0, true), height = v.getUint32(4, true);
    return {
      width, height,
      origWidth: v.getUint32(8, true), origHeight: v.getUint32(12, true),
      data: new Uint8ClampedArray(buf, 16, width * height * 4),
    };
  },
  colorKey: (opts: {
    input: string; color: [number, number, number]; tolerance: number; softness: number; despill: boolean; outputDir: string | null;
  }) => invoke<string>('color_key', { opts }),

  modelsStatus: () => invoke<ModelStatus[]>('models_status'),
  installModel: (id: string) => invoke<string>('install_model', { id }),
  bgRemove: (opts: { inputs: string[]; model: string; background: string | null; crop: boolean; outputDir: string | null }) =>
    invoke<string>('bg_remove', { opts }),

  hashFiles: (paths: string[], algos: string[]) => invoke<HashResult[]>('hash_files', { paths, algos }),
  qrMatrix: (text: string, ec: string) => invoke<QrMatrix>('qr_matrix', { text, ec }),
  qrSave: (opts: { text: string; ec: string; path: string; scale: number; margin: number; fg: string; bg: string }) =>
    invoke<string>('qr_save', { opts }),
};
