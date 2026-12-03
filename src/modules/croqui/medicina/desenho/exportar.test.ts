import { describe, expect, it } from "vitest";
import { ACHADOS_NECROPSIA, TIPOS_LESAO, abrirPrancha, makeMedicinaDoc, marcar, regiao, todasAsVistas } from "../modelo";
import { urlDaPrancha } from "./arte";
import { LARGURA, blocosDaFigura, svgDasLesoes } from "./exportar";
import { desenharLesao } from "./lesoes";
import { lugarDoNumero, parametrosDoDesenho, raio, recortaNaSilhueta, svgDaLesao } from "./marcas";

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

  it("os 15 achados da necropsia desenham SVG no osso e no órgão, com bisel e opções", () => {
    for (const [vista, reg] of [["cranio_lateral", "parietal_d"], ["figado_anterior", "figado_lobo_direito"]] as const) {
      for (const t of ACHADOS_NECROPSIA) {
        const opcoes: Record<string, string | boolean> | undefined = t.id === "orificio_entrada" || t.id === "orificio_saida" ? { bisel: "externo" } : t.id === "fratura" ? { desvio: true } : t.id === "hemorragia" ? { coagulos: true } : t.id === "corpo_estranho" ? { deformado: true } : undefined;
        const d = marcar(abrirPrancha(makeMedicinaDoc("c", "o"), vista), { regiao: reg, tipo: t.id, opcoes });
        const m = d.marcas[0]!;
        const s = svgDaLesao(m, "u");
        expect(s.startsWith("<g transform="), `${vista} ${t.id}`).toBe(true);
        expect(s).not.toContain("NaN");
        expect(s).not.toContain("undefined");
        expect(raio(m)).toBeGreaterThan(0);
        const q = lugarDoNumero(m, 2);
        expect(Number.isFinite(q.tx) && Number.isFinite(q.ty)).toBe(true);
        expect(recortaNaSilhueta(m)).toBe(!["trajeto", "corpo_estranho", "outro", "fratura"].includes(t.id));
      }
    }
    // bisel só no osso
    const osso = marcar(abrirPrancha(makeMedicinaDoc("c", "o"), "cranio_lateral"), { regiao: "parietal_d", tipo: "orificio_entrada", opcoes: { bisel: "interno" } }).marcas[0]!;
    expect(svgDaLesao(osso, "u")).toContain("stroke-dasharray");
    const orgao = marcar(abrirPrancha(makeMedicinaDoc("c", "o"), "figado_anterior"), { regiao: "figado_lobo_direito", tipo: "orificio_entrada", opcoes: { bisel: "interno" } }).marcas[0]!;
    expect(svgDaLesao(orgao, "u")).not.toContain("stroke-dasharray");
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
    // necropsia: a fratura sai sem recorte
    expect(svgDasLesoes(esq!.vistas[0]!, 2)).not.toContain('clip-path="url(#s)"');
    expect(svg).toContain(`d="${regiao("corpo-masc-frente", "toracica_e")!.d}"`);
  });
});
