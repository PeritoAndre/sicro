import { describe, expect, it } from "vitest";
import { TIPOS_LESAO, makeMedicinaDoc, marcar, regiao, todasAsVistas } from "../modelo";
import { urlDaPrancha } from "./arte";
import { LARGURA, blocosDaFigura, svgDasLesoes } from "./exportar";
import { desenharLesao } from "./lesoes";
import { lugarDoNumero, parametrosDoDesenho, raio } from "./marcas";

describe("figura do croqui de Medicina Legal", () => {
  it("toda vista do catálogo tem prancha", () => {
    for (const v of todasAsVistas()) expect(urlDaPrancha(v.imagem), v.id).toBeTruthy();
  });

  it("as 14 lesões desenham SVG com os parâmetros padrão", () => {
    for (const t of TIPOS_LESAO) {
      const d = marcar(makeMedicinaDoc("c", "o"), { regiao: "toracica_e", tipo: t.id });
      const m = d.marcas[0]!;
      const s = desenharLesao(t.id, parametrosDoDesenho(m, "u"));
      expect(s.startsWith("<g transform="), t.id).toBe(true);
      expect(s).not.toContain("NaN");
      expect(raio(m)).toBeGreaterThan(0);
      const q = lugarDoNumero(m, 1);
      expect(Number.isFinite(q.tx) && Number.isFinite(q.ty)).toBe(true);
    }
  });

  it("uma faixa por prancha marcada, das duas famílias, com as marcas no lugar", () => {
    let d = makeMedicinaDoc("c", "o");
    d = marcar(d, { regiao: "femur_d", tipo: "fratura", vista: "esqueleto_anterior" });
    d = marcar(d, { regiao: "toracica_e", tipo: "perfurocortante" });
    d = marcar(d, { regiao: "braco_d", vista: "corpo-masc-costas", tipo: "equimose" });
    const { blocos, fim } = blocosDaFigura(d);
    expect(blocos.map((b) => b.prancha)).toEqual(["corpo_masc", "esqueleto_anterior"]);
    const [corpo, esq] = blocos;
    expect(corpo!.vistas.map((v) => v.vista.id)).toEqual(["corpo-masc-frente", "corpo-masc-costas"]);
    for (const b of blocos) for (const v of b.vistas) {
      expect(v.x).toBeGreaterThanOrEqual(0);
      expect(v.x + v.w).toBeLessThanOrEqual(LARGURA);
    }
    expect(corpo!.vistas[0]!.marcas.map((m) => m.n)).toEqual([2]);
    expect(corpo!.vistas[1]!.marcas.map((m) => m.n)).toEqual([3]);
    expect(esq!.vistas[0]!.marcas.map((m) => m.n)).toEqual([1]);
    expect(esq!.y).toBeGreaterThan(corpo!.y + corpo!.vistas[0]!.h);
    expect(fim).toBeGreaterThan(esq!.y + esq!.vistas[0]!.h);
    const svg = svgDasLesoes(corpo!.vistas[0]!, 2);
    expect(svg).toContain('<clipPath id="s">');
    expect(svg).toContain(`d="${regiao("corpo-masc-frente", "toracica_e")!.d}"`);
  });
});
