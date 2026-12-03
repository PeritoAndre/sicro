import { describe, expect, it } from "vitest";
import { makeVetDoc, marcar, regiao } from "../modelo";
import { urlDaPrancha } from "./arte";
import { LARGURA, blocosDaFigura } from "./exportar";

describe("figura do croqui veterinário", () => {
  it("toda prancha do catálogo tem arquivo", () => {
    expect(urlDaPrancha("cao-lateral-esquerda.webp")).toBeTruthy();
    expect(urlDaPrancha("cao-ventral.webp")).toBeNull();
  });

  it("uma prancha por vista marcada, dentro da folha, com as marcas no lugar", () => {
    let d = makeVetDoc("v", "o", { especie: "equino" });
    d = marcar(d, { vista: "cabeca-frontal", regiao: "frontal", tipo: "escoriacao" });
    d = marcar(d, { vista: "lateral-esquerda", regiao: "cauda", tipo: "alopecia" });
    const { blocos, fim } = blocosDaFigura(d);
    expect(blocos.map((b) => b.vista.id)).toEqual(["lateral-esquerda", "cabeca-frontal"]);
    for (const b of blocos) {
      expect(b.x).toBeGreaterThanOrEqual(0);
      expect(b.x + b.w).toBeLessThanOrEqual(LARGURA);
      expect(b.h).toBeLessThanOrEqual(1000);
    }
    expect(blocos[0]!.marcas).toHaveLength(1);
    const [lat, cab] = blocos;
    expect(lat!.marcas[0]!.n).toBe(2);
    expect(cab!.marcas[0]!.n).toBe(1);
    const r = regiao("equino", "cabeca-frontal", "frontal")!;
    expect(cab!.marcas[0]!.x).toBeCloseTo(cab!.x + (r.centro[0] * cab!.w) / cab!.vista.largura);
    expect(cab!.y).toBeGreaterThan(lat!.y + lat!.h);
    expect(fim).toBeGreaterThan(cab!.y + cab!.h);
  });
});
