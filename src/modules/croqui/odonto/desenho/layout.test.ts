import { describe, expect, it } from "vitest";
import { makeOdontoDoc, trocarDenticao } from "../modelo";
import { calcularLayouts } from "./OdontoDesenho";

describe("layout do odontograma", () => {
  it("técnica: 32 permanentes; com decíduos, 52 em duas faixas", () => {
    const p = calcularLayouts(makeOdontoDoc("a", "b"), 1000, 620);
    expect(p.tec.poses.size).toBe(32);
    expect(p.tec.faixas).toHaveLength(1);
    const m = calcularLayouts(trocarDenticao(makeOdontoDoc("a", "b"), "mista"), 1000, 620);
    expect(m.tec.poses.size).toBe(52);
    expect(m.tec.faixas).toHaveLength(2);
    // Decíduos abaixo dos permanentes; números entre as arcadas.
    expect(m.tec.poses.get(55)!.oy).toBeGreaterThan(m.tec.poses.get(48)!.fy);
    expect(m.tec.poses.get(11)!.ny).toBeLessThan(m.tec.faixas[0]!.ySep);
    expect(m.tec.poses.get(41)!.ny).toBeGreaterThan(m.tec.faixas[0]!.ySep);
  });
  it("boca: arcadas simétricas, 18 à esquerda, vestibular para fora", () => {
    const { boca } = calcularLayouts(makeOdontoDoc("a", "b"), 1000, 620);
    const e = boca.poses.get(16)!;
    const d = boca.poses.get(26)!;
    expect(e.ox).toBeLessThan(500);
    expect(e.ox + d.ox).toBeCloseTo(1000, 3);
    expect(e.oy).toBeCloseTo(d.oy, 3);
    expect(e.rot).toBeCloseTo(-d.rot, 3);
    // Incisivos quase sem giro; molar superior direito girado para a esquerda (vestibular para fora).
    expect(Math.abs(boca.poses.get(11)!.rot)).toBeLessThan(15);
    expect(e.rot).toBeLessThan(-45);
    // Inferior embaixo do superior.
    expect(boca.poses.get(41)!.oy).toBeGreaterThan(boca.poses.get(11)!.oy);
    for (const p of [...boca.poses.values()]) {
      expect(p.ox).toBeGreaterThan(0);
      expect(p.ox).toBeLessThan(1000);
      expect(p.oy).toBeGreaterThan(0);
      expect(p.oy).toBeLessThan(620);
    }
  });
});
