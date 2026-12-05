// Renk anahtarı: src-tauri/src/images.rs içindeki apply_key ile birebir aynı algoritma.
// Önizleme burada (anında), son çıktı Rust tarafında tam çözünürlükte üretilir.

function ycbcr(r: number, g: number, b: number): [number, number, number] {
  return [
    0.299 * r + 0.587 * g + 0.114 * b,
    -0.168736 * r - 0.331264 * g + 0.5 * b,
    0.5 * r - 0.418688 * g - 0.081312 * b,
  ];
}

export function applyKey(
  src: Uint8ClampedArray,
  dst: Uint8ClampedArray,
  color: [number, number, number],
  tolerance: number,
  softness: number,
  despill: boolean,
) {
  const k = [color[0] / 255, color[1] / 255, color[2] / 255];
  const [ky, kcb, kcr] = ycbcr(k[0], k[1], k[2]);
  const t0 = (Math.min(Math.max(tolerance, 0), 100) / 100) * 0.6;
  const t1 = t0 + (Math.min(Math.max(softness, 0), 100) / 100) * 0.6 + 1e-4;
  const span = t1 - t0;
  for (let i = 0; i < src.length; i += 4) {
    const r = src[i] / 255, g = src[i + 1] / 255, b = src[i + 2] / 255;
    const y = 0.299 * r + 0.587 * g + 0.114 * b;
    const cb = -0.168736 * r - 0.331264 * g + 0.5 * b;
    const cr = 0.5 * r - 0.418688 * g - 0.081312 * b;
    const d = Math.sqrt(0.25 * (y - ky) ** 2 + (cb - kcb) ** 2 + (cr - kcr) ** 2);
    let a: number;
    if (d <= t0) a = 0;
    else if (d >= t1) a = 1;
    else { const x = (d - t0) / span; a = x * x * (3 - 2 * x); }
    if (despill && a > 0 && a < 1) {
      dst[i] = ((r - (1 - a) * k[0]) / a) * 255;
      dst[i + 1] = ((g - (1 - a) * k[1]) / a) * 255;
      dst[i + 2] = ((b - (1 - a) * k[2]) / a) * 255;
    } else {
      dst[i] = src[i]; dst[i + 1] = src[i + 1]; dst[i + 2] = src[i + 2];
    }
    dst[i + 3] = src[i + 3] * a;
  }
}

/** Kenar piksellerinin medyan rengi: çoğu fotoğrafta arka plan rengi budur. */
export function borderColor(data: Uint8ClampedArray, w: number, h: number): [number, number, number] {
  const rs: number[] = [], gs: number[] = [], bs: number[] = [];
  const push = (x: number, y: number) => {
    const i = (y * w + x) * 4;
    rs.push(data[i]); gs.push(data[i + 1]); bs.push(data[i + 2]);
  };
  const step = Math.max(1, Math.floor(Math.max(w, h) / 200));
  for (let x = 0; x < w; x += step) { push(x, 0); push(x, h - 1); }
  for (let y = 0; y < h; y += step) { push(0, y); push(w - 1, y); }
  const med = (a: number[]) => a.sort((p, q) => p - q)[a.length >> 1];
  return [med(rs), med(gs), med(bs)];
}

export function toHex([r, g, b]: [number, number, number]): string {
  return '#' + [r, g, b].map((v) => v.toString(16).padStart(2, '0')).join('');
}

export function fromHex(hex: string): [number, number, number] | null {
  const m = /^#?([0-9a-f]{6})$/i.exec(hex.trim());
  if (!m) return null;
  const v = parseInt(m[1], 16);
  return [(v >> 16) & 255, (v >> 8) & 255, v & 255];
}
