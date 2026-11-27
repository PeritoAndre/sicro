/**
 * Fecho F3 (leve 6): a marca do valor central da régua DR × DNE (2 px) fica inteira dentro do trilho com o central
 * no máximo; no meio, centrada na posição, como antes (`margin-left: -1px`).
 */
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { describe, expect, it } from "vitest";
import { estiloDaMarca, MARCA_CENTRAL_PX } from "./DrDne";

/** Posição efetiva (px) da marca num trilho de `w` px: `left + margin-left`. */
function emPx(e: { left: string; "--recuo": string }, w: number) {
  const pc = (s: string) => (parseFloat(s) / 100) * w;
  const m = /^min\(-(\d+(?:\.\d+)?)px, calc\(([-\d.e+]+)% - (\d+(?:\.\d+)?)px\)\)$/.exec(e["--recuo"]);
  if (!m) throw new Error(`recuo: ${e["--recuo"]}`);
  const left = pc(e.left) + Math.min(-Number(m[1]), (Number(m[2]) / 100) * w - Number(m[3]));
  return { left, right: left + MARCA_CENTRAL_PX };
}

describe("marca central da régua DR × DNE", () => {
  it("no máximo, a marca fica inteira dentro do trilho; no meio, centrada na posição", () => {
    for (const w of [40, 368, 402]) {
      const noMax = emPx(estiloDaMarca(1), w);
      expect(noMax.right).toBeLessThanOrEqual(w + 1e-9);
      expect(noMax.left).toBeCloseTo(w - MARCA_CENTRAL_PX, 9);
      const meio = emPx(estiloDaMarca(0.5), w);
      expect(meio.left).toBeCloseTo(0.5 * w - MARCA_CENTRAL_PX / 2, 9);
    }
    expect(estiloDaMarca(0.25)).toEqual({ left: "25%", "--recuo": "min(-1px, calc(75% - 2px))" });
  });

  it("o CSS usa o recuo, com a meia largura de antes quando não há estilo", () => {
    const css = readFileSync(join(process.cwd(), "src/modules/reconstrucao/sai/Evitabilidade.module.css"), "utf8");
    expect(css).toMatch(/\.centralMarca\s*\{[^}]*width:\s*2px;[^}]*margin-left:\s*var\(--recuo, -1px\)/);
  });
});
