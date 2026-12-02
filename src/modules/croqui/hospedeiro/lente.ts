/**
 * Correção radial de lente + recorte em resolução cheia, para o hospedeiro web.
 * Port de `src-tauri/src/image_processing/lens_correction.rs` (mesmos k1/k2, norma e amostragem).
 */

import type { CropRectInput } from "@domain/croqui";

export function coeficientes(intensidade: number): { k1: number; k2: number } {
  const t = Math.max(0, Math.min(1, intensidade));
  return { k1: -0.3 * t, k2: 0.08 * t };
}

/** Recorte limitado à imagem; null se não sobra área (igual ao `CropRect::clamped`). */
export function recorteValido(c: CropRectInput, w: number, h: number): CropRectInput | null {
  if (w <= 0 || h <= 0) return null;
  const x = Math.min(Math.max(0, Math.floor(c.x)), w - 1);
  const y = Math.min(Math.max(0, Math.floor(c.y)), h - 1);
  const width = Math.min(Math.floor(c.width), w - x);
  const height = Math.min(Math.floor(c.height), h - y);
  if (width <= 0 || height <= 0) return null;
  return { x, y, width, height };
}

/**
 * Corrige só os pixels do recorte (a saída da correção tem o tamanho da entrada; o recorte vem depois).
 * Fora da imagem = preto transparente, como no Rust.
 */
export function corrigirERecortar(
  src: Uint8ClampedArray,
  w: number,
  h: number,
  intensidade: number,
  recorte: CropRectInput,
): Uint8ClampedArray<ArrayBuffer> {
  const { k1, k2 } = coeficientes(intensidade);
  const out = new Uint8ClampedArray(recorte.width * recorte.height * 4);
  const mx = w / 2;
  const my = h / 2;
  const n = Math.max(w / 2, h / 2);
  const identidade = k1 === 0 && k2 === 0;
  for (let oy = 0; oy < recorte.height; oy++) {
    const yd = recorte.y + oy;
    const v = (yd - my) / n;
    for (let ox = 0; ox < recorte.width; ox++) {
      const xd = recorte.x + ox;
      const oi = (oy * recorte.width + ox) * 4;
      if (identidade) {
        const si = (yd * w + xd) * 4;
        out[oi] = src[si]!;
        out[oi + 1] = src[si + 1]!;
        out[oi + 2] = src[si + 2]!;
        out[oi + 3] = src[si + 3]!;
        continue;
      }
      const u = (xd - mx) / n;
      const r2 = u * u + v * v;
      const f = 1 + k1 * r2 + k2 * r2 * r2;
      const xs = u * f * n + mx;
      const ys = v * f * n + my;
      if (xs < 0 || ys < 0 || xs > w - 1 || ys > h - 1) continue; // já é 0,0,0,0
      const x0 = Math.floor(xs);
      const y0 = Math.floor(ys);
      const x1 = Math.min(x0 + 1, w - 1);
      const y1 = Math.min(y0 + 1, h - 1);
      const dx = xs - x0;
      const dy = ys - y0;
      const i00 = (y0 * w + x0) * 4;
      const i10 = (y0 * w + x1) * 4;
      const i01 = (y1 * w + x0) * 4;
      const i11 = (y1 * w + x1) * 4;
      for (let c = 0; c < 4; c++) {
        const top = src[i00 + c]! * (1 - dx) + src[i10 + c]! * dx;
        const bot = src[i01 + c]! * (1 - dx) + src[i11 + c]! * dx;
        out[oi + c] = Math.round(top * (1 - dy) + bot * dy);
      }
    }
  }
  return out;
}
