/**
 * Medida do layout de "O que entra" em 1366×768 (contrato-f0.md, (j) T2; construtor, item 8): o happy-dom não faz
 * layout, então a conta sai das larguras declaradas. A coluna do painel na janela de 1366 px é
 * (1366 − rail − lista − margens da maquete) / 2; nada no CSS do painel tem largura mínima fixa, toda grade
 * encolhe (minmax(0, …)), texto sem quebra só com reticências ou unidade curta, e a soma das larguras fixas de
 * uma linha cabe na coluna. A fumaça com medida real é da L7 (fecho).
 */

import { readFileSync } from "node:fs";
import { join } from "node:path";
import { describe, expect, it } from "vitest";

const raiz = process.cwd();
const ler = (p: string) => readFileSync(join(raiz, p), "utf8");
const css = ler("src/modules/reconstrucao/entra/Entra.module.css");

/** Declarações por regra: `{ ".abrir": { padding: "13px 15px", … } }`. */
function regras(texto: string): Record<string, Record<string, string>> {
  const r: Record<string, Record<string, string>> = {};
  const limpo = texto.replace(/\/\*[\s\S]*?\*\//g, "");
  for (const m of limpo.matchAll(/([^{}]+)\{([^}]*)\}/g)) {
    const decl = Object.fromEntries([...m[2]!.matchAll(/([a-z-]+)\s*:\s*([^;]+);/g)].map((d) => [d[1]!, d[2]!.trim()]));
    for (const sel of m[1]!.split(",")) r[sel.trim()] = { ...r[sel.trim()], ...decl };
  }
  return r;
}

const px = (v: string | undefined) => Number(/^(\d+(?:\.\d+)?)px/.exec(v ?? "")?.[1] ?? 0);
const lados = (v: string | undefined) => {
  const p = (v ?? "0").split(/\s+/).map(px);
  return p.length === 1 ? 2 * p[0]! : p.length <= 3 ? 2 * p[1]! : p[1]! + p[3]!;
};

describe("layout de O que entra em 1366×768", () => {
  const r = regras(css);

  it("nenhuma largura mínima fixa; grades que encolhem; texto sem quebra só com reticências ou unidade", () => {
    for (const [sel, d] of Object.entries(r)) {
      if (d["min-width"] != null) expect([sel, d["min-width"]]).toEqual([sel, "0"]);
      if (d.width != null && d.width !== "100%") expect([sel, px(d.width) <= 26]).toEqual([sel, true]);
      const g = d["grid-template-columns"];
      if (g != null) expect([sel, /minmax\((0|min\(100%)/.test(g)]).toEqual([sel, true]);
      if (d["white-space"] === "nowrap") expect([sel, d["text-overflow"] === "ellipsis" || sel === ".unidade"]).toEqual([sel, true]);
    }
  });

  it("a soma das larguras fixas de uma linha e de um campo cabe na coluna", () => {
    const rail = Number(/--activity-rail-width:\s*(\d+)px/.exec(ler("src/design-system/tokens.css"))![1]);
    const lista = Number(/grid-template-columns:\s*(\d+)px/.exec(ler("src/modules/reconstrucao/ReconstrucaoModule.module.css"))![1]);
    // margens da maquete: canvas 26 px de cada lado e 20 px entre as colunas
    const coluna = (1366 - rail - lista - 2 * 26 - 20) / 2;
    expect(coluna).toBeGreaterThan(380);
    const linha = lados(r[".abrir"]!.padding) + lados(r[".icones"]!.padding) + px(r[".botaoIcone"]!.width) + 2;
    const campo = Number(/min\(100%,\s*(\d+)px\)/.exec(r[".campos"]!["grid-template-columns"]!)![1]) + lados(r[".editor"]!.padding);
    expect(linha).toBeLessThan(coluna / 4);
    expect(campo).toBeLessThan(coluna / 2);
  });
});
