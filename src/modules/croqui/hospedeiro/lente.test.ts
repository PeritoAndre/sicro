import { describe, expect, it } from "vitest";
import { coeficientes, corrigirERecortar, recorteValido } from "./lente";

function gradiente(w: number, h: number): Uint8ClampedArray {
  const p = new Uint8ClampedArray(w * h * 4);
  for (let y = 0; y < h; y++)
    for (let x = 0; x < w; x++) {
      const i = (y * w + x) * 4;
      p[i] = x * 4;
      p[i + 1] = y * 4;
      p[i + 2] = 100;
      p[i + 3] = 255;
    }
  return p;
}

describe("lente (port do Rust)", () => {
  it("coeficientes iguais ao coefficients_for_intensity", () => {
    expect(coeficientes(0.5)).toEqual({ k1: -0.15, k2: 0.04 });
    expect(coeficientes(2)).toEqual({ k1: -0.3, k2: 0.08 });
  });

  it("intensidade 0 só recorta", () => {
    const src = gradiente(40, 30);
    const out = corrigirERecortar(src, 40, 30, 0, { x: 5, y: 4, width: 10, height: 6 });
    expect(Array.from(out.slice(0, 4))).toEqual([20, 16, 100, 255]);
    expect(out.length).toBe(10 * 6 * 4);
  });

  it("o centro óptico não se move; a borda puxa para dentro", () => {
    const src = gradiente(40, 30);
    const out = corrigirERecortar(src, 40, 30, 0.5, { x: 0, y: 0, width: 40, height: 30 });
    const c = (20 * 40 + 20) * 4;
    expect(out[c]).toBe(src[c]);
    // x = 0 na saída vem de x > 0 na entrada (k1 < 0 encolhe o raio)
    const e = (15 * 40 + 0) * 4;
    expect(out[e]!).toBeGreaterThan(0);
  });

  it("recorte fora da imagem é limitado ou vazio", () => {
    expect(recorteValido({ x: 30, y: 20, width: 50, height: 50 }, 40, 30)).toEqual({ x: 30, y: 20, width: 10, height: 10 });
    expect(recorteValido({ x: 0, y: 0, width: 0, height: 5 }, 40, 30)).toBeNull();
  });
});
