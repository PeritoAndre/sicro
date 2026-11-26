/**
 * F1, T4: o cabeçalho de cada trecho numa linha só a 1366×768 (contrato-f1.md, (i), E-4). O happy-dom não faz
 * layout: a largura sai do CSS declarado e dos rótulos, com 0,62 em por caractere (acima da média do Inter
 * seminegrito, ~0,55 em). Nada quebra linha, nada rola na horizontal, nada fica fora do fluxo (menu e confirmação
 * não se cortam no painel com `overflow: hidden`). A medida real é da L5 (fecho).
 */

import { readFileSync } from "node:fs";
import { join } from "node:path";
import { describe, expect, it } from "vitest";
import { TRECHOS } from "../rotulos";
import { fixtures } from "../testeFixtures";

const ler = (p: string) => readFileSync(join(process.cwd(), p), "utf8");
const css = ler("src/modules/reconstrucao/entra/Entra.module.css");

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
/** [cima, direita, baixo, esquerda] de `padding`. */
function caixa(v: string | undefined): [number, number, number, number] {
  const p = (v ?? "0").split(/\s+/).map(px);
  if (p.length === 1) return [p[0]!, p[0]!, p[0]!, p[0]!];
  if (p.length === 2) return [p[0]!, p[1]!, p[0]!, p[1]!];
  if (p.length === 3) return [p[0]!, p[1]!, p[2]!, p[1]!];
  return [p[0]!, p[1]!, p[2]!, p[3]!];
}
const horizontal = (v: string | undefined) => caixa(v)[1] + caixa(v)[3];
const EM = 0.62;

describe("cabeçalho do trecho a 1366×768", () => {
  const r = regras(css);
  const cab = r[".trechoCabecalho"]!;

  it("uma linha: flex sem quebra; título e tipos encolhem com reticências; ícones não encolhem", () => {
    expect(cab.display).toBe("flex");
    expect(cab["flex-wrap"] ?? "nowrap").toBe("nowrap");
    expect(cab["min-width"]).toBe("0");
    for (const sel of [".trechoTitulo", ".segmento"]) {
      expect([sel, r[sel]!["white-space"], r[sel]!["text-overflow"], r[sel]!["min-width"]]).toEqual([sel, "nowrap", "ellipsis", "0"]);
    }
    expect(r[".segmentos"]!["min-width"]).toBe("0");
    expect(r[".trechoAcoes"]!.flex).toBe("none");
  });

  it("nada fora do fluxo, nada com altura fixa, nada rolando dentro do painel", () => {
    for (const [sel, d] of Object.entries(r)) {
      expect([sel, d.position ?? ""]).not.toEqual([sel, expect.stringMatching(/absolute|fixed|sticky/)]);
      expect([sel, d["max-height"] ?? ""]).toEqual([sel, ""]);
      expect([sel, /auto|scroll/.test(d.overflow ?? "") || /auto|scroll/.test(d["overflow-x"] ?? "")]).toEqual([sel, false]);
    }
  });

  it("a largura do cabeçalho com o maior título e os rótulos dos tipos cabe nos ~370 px úteis da coluna", () => {
    const modelo = fixtures.modelos().find((m) => m.id === "velocidade_trechos")!;
    const g = modelo.grupos[0]!;
    const fonte = (sel: string) => px(r[sel]!["font-size"]);
    const texto = (s: string, sel: string) => s.length * fonte(sel) * EM;
    const gap = px(cab.gap);
    const titulo = texto(`${g.rotulo} ${g.max}`, ".trechoTitulo");
    const seg = r[".segmento"]!;
    const tipos = (g.tipos ?? []).reduce((s, t) => s + texto(t.rotulo, ".segmento") + horizontal(seg.padding), 0) + (g.tipos!.length - 1) + 2;
    const icones = 3 * px(r[".botaoIcone"]!.width) + 2 * px(r[".trechoAcoes"]!.gap);
    const total = horizontal(cab.padding) + titulo + gap + tipos + gap + icones;
    // a coluna de 1366 px (layout.test.ts: ~409 px) menos o preenchimento das linhas: ~370 px (contrato-f1, (i))
    expect(total).toBeLessThan(370);
    // e o botão de acrescentar, com ícone, cabe com folga
    const ac = r[".botaoAcrescentar"]!;
    expect(horizontal(r[".acrescentar"]!.padding) + horizontal(ac.padding) + 13 + px(ac.gap) + texto(TRECHOS.acrescentar, ".botaoAcrescentar") + 2).toBeLessThan(370);
  });
});
