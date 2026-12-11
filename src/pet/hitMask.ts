interface Mask {
  w: number;
  h: number;
  alpha: Uint8ClampedArray;
}

const ALPHA_MIN = 24;
const masks = new Map<string, Mask>();

function load(url: string): Promise<void> {
  return new Promise((resolve) => {
    const img = new Image();
    img.onload = () => {
      const canvas = document.createElement("canvas");
      canvas.width = img.naturalWidth;
      canvas.height = img.naturalHeight;
      const ctx = canvas.getContext("2d");
      if (ctx) {
        ctx.drawImage(img, 0, 0);
        const { data } = ctx.getImageData(0, 0, canvas.width, canvas.height);
        const alpha = new Uint8ClampedArray(canvas.width * canvas.height);
        for (let i = 0; i < alpha.length; i++) alpha[i] = data[i * 4 + 3];
        masks.set(url, { w: canvas.width, h: canvas.height, alpha });
      }
      resolve();
    };
    img.onerror = () => resolve();
    img.src = url;
  });
}

export function preloadMasks(urls: string[]): Promise<void> {
  return Promise.all(urls.map(load)).then(() => undefined);
}

/** u, v in [0, 1] of the frame. Unknown frames count as solid. */
export function opaqueAt(url: string, u: number, v: number): boolean {
  if (u < 0 || u >= 1 || v < 0 || v >= 1) return false;
  const m = masks.get(url);
  if (!m) return true;
  return m.alpha[Math.floor(v * m.h) * m.w + Math.floor(u * m.w)] >= ALPHA_MIN;
}
