import type { Component } from 'svelte';
import type { DepId } from './api';
import ConvertMedia from '../tools/ConvertMedia.svelte';
import ConvertImage from '../tools/ConvertImage.svelte';
import DownloadMedia from '../tools/DownloadMedia.svelte';
import DownloadGallery from '../tools/DownloadGallery.svelte';
import Thumbnail from '../tools/Thumbnail.svelte';
import BgRemove from '../tools/BgRemove.svelte';
import ImageResize from '../tools/ImageResize.svelte';
import VideoTrim from '../tools/VideoTrim.svelte';
import VideoCompress from '../tools/VideoCompress.svelte';
import GifMaker from '../tools/GifMaker.svelte';
import QrCode from '../tools/QrCode.svelte';
import HashTool from '../tools/HashTool.svelte';

export type GroupId = 'convert' | 'download' | 'image' | 'video' | 'utils';

export interface ToolDef {
  id: string;
  group: GroupId;
  title: string;
  short: string;
  desc: string;
  icon: string;
  deps: DepId[];
  component: Component;
  keywords: string;
  /** Bu aracın iş kayıtlarındaki "tool" adları */
  jobTools?: string[];
}

export const GROUPS: { id: GroupId; title: string }[] = [
  { id: 'convert', title: 'Dönüştür' },
  { id: 'download', title: 'İndir' },
  { id: 'image', title: 'Görsel' },
  { id: 'video', title: 'Video' },
  { id: 'utils', title: 'Araçlar' },
];

export const TOOLS: ToolDef[] = [
  {
    id: 'convert-media', group: 'convert', title: 'Video & Ses Dönüştürücü', short: 'Video & Ses',
    desc: 'MP4, MKV, WEBM, MP3, WAV, FLAC ve daha fazlası arasında toplu dönüştürme.',
    icon: 'film', deps: ['ffmpeg'], component: ConvertMedia, keywords: 'mp4 mp3 mkv wav flac video ses convert dönüştür',
  },
  {
    id: 'convert-image', group: 'convert', title: 'Görsel Dönüştürücü', short: 'Görsel',
    desc: 'PNG, JPG, WEBP, ICO, BMP, TIFF ve GIF arasında toplu dönüştürme.',
    icon: 'image', deps: [], component: ConvertImage, keywords: 'png jpg webp ico resim fotoğraf convert',
  },
  {
    id: 'download-media', group: 'download', title: 'Video & Ses İndirici', short: 'Video & Ses',
    desc: 'YouTube, Instagram, TikTok, X, Twitch, Reddit ve 1000+ siteden video ya da MP3 indirin.',
    icon: 'download', deps: ['yt-dlp'], component: DownloadMedia, keywords: 'youtube instagram tiktok twitter mp3 mp4 indir',
    jobTools: ['download-media', 'download-audio'],
  },
  {
    id: 'download-gallery', group: 'download', title: 'Fotoğraf & Galeri İndirici', short: 'Fotoğraf & Galeri',
    desc: 'Instagram, X, Pinterest, Reddit gibi sitelerden fotoğrafları ve albümleri indirin.',
    icon: 'images', deps: ['gallery-dl'], component: DownloadGallery, keywords: 'instagram pinterest fotoğraf galeri resim indir',
  },
  {
    id: 'thumbnail', group: 'download', title: 'Küçük Resim İndirici', short: 'Thumbnail',
    desc: 'YouTube ve diğer videoların kapak görselini en yüksek çözünürlükte indirin.',
    icon: 'monitor-play', deps: [], component: Thumbnail, keywords: 'youtube thumbnail kapak küçük resim',
  },
  {
    id: 'bg-remove', group: 'image', title: 'Arka Plan Kaldırıcı', short: 'Arka Plan Kaldır',
    desc: 'Yapay zekâ ile otomatik ya da renk anahtarıyla (yeşil perde) arka planı kaldırın.',
    icon: 'eraser', deps: [], component: BgRemove, keywords: 'arka plan remove background chroma key yeşil perde ai',
    jobTools: ['bg-ai', 'color-key'],
  },
  {
    id: 'image-resize', group: 'image', title: 'Boyutlandır & Sıkıştır', short: 'Boyutlandır & Sıkıştır',
    desc: 'Görselleri toplu olarak yeniden boyutlandırın ve dosya boyutunu küçültün.',
    icon: 'scaling', deps: [], component: ImageResize, keywords: 'resize compress küçült boyut sıkıştır',
  },
  {
    id: 'video-trim', group: 'video', title: 'Kesici', short: 'Kes & Kare Yakala',
    desc: 'Video ya da sesin bir bölümünü kesin, istediğiniz kareyi PNG olarak kaydedin.',
    icon: 'scissors', deps: ['ffmpeg'], component: VideoTrim, keywords: 'kes trim cut kırp kare ekran görüntüsü',
  },
  {
    id: 'video-compress', group: 'video', title: 'Video Sıkıştırıcı', short: 'Hedef Boyuta Sıkıştır',
    desc: 'Videoyu istediğiniz dosya boyutuna (ör. Discord için 10 MB) sığdırın.',
    icon: 'shrink', deps: ['ffmpeg'], component: VideoCompress, keywords: 'compress sıkıştır discord whatsapp boyut',
  },
  {
    id: 'gif', group: 'video', title: 'GIF Oluşturucu', short: 'GIF Yap',
    desc: 'Videodan yüksek kaliteli ve optimize edilmiş GIF üretin.',
    icon: 'repeat', deps: ['ffmpeg'], component: GifMaker, keywords: 'gif animasyon',
  },
  {
    id: 'qr', group: 'utils', title: 'QR Kod Oluşturucu', short: 'QR Kod',
    desc: 'Bağlantı, metin ya da Wi-Fi ağı için QR kod oluşturun.',
    icon: 'qr', deps: [], component: QrCode, keywords: 'qr kod wifi karekod',
  },
  {
    id: 'hash', group: 'utils', title: 'Dosya Doğrulama', short: 'Hash Doğrula',
    desc: 'MD5, SHA-1, SHA-256, SHA-512 ve BLAKE3 özetlerini hesaplayıp karşılaştırın.',
    icon: 'hash', deps: [], component: HashTool, keywords: 'hash md5 sha256 checksum doğrula',
  },
];

export function toolById(id: string): ToolDef | undefined {
  return TOOLS.find((t) => t.id === id || t.jobTools?.includes(id));
}
