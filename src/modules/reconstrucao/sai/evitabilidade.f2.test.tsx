// @vitest-environment happy-dom
/**
 * "O que sai" da evitabilidade (T6): contrato-f2.md (h) e (k) T6. Tela montada sobre a store (ações de mentira) e a
 * fixture F2; nenhum comando sai daqui e nada toca a área de transferência.
 */

import { readFileSync } from "node:fs";
import { join } from "node:path";
import { createElement } from "react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { CalculoAberto, CalculoDoc, ResultadoCenario, ResultadoSaida } from "@domain/reconstrucao";

const tauri = vi.hoisted(() => ({ invoke: vi.fn() }));
vi.mock("@tauri-apps/api/core", () => ({ invoke: tauri.invoke, convertFileSrc: (p: string) => p }));
const clip = vi.hoisted(() => ({ writeText: vi.fn() }));
vi.mock("@tauri-apps/plugin-clipboard-manager", () => ({ writeText: clip.writeText }));
vi.mock("@core/reveal", () => ({ revealExported: vi.fn() }));

import { useToastStore } from "@components/toast/toastStore";
import { desmontarTudo, montar } from "@modules/edicao/inspetor/testeTela";
import { cenarioBase, rotuloDaEntrada } from "../documento";
import * as rotulos from "../rotulos";
import { EVITABILIDADE, SAI } from "../rotulos";
import { ESTADO_INICIAL, useReconstrucaoStore } from "../store/reconstrucaoStore";
import { fixtures } from "../testeFixtures";
import { reguaDrDne } from "./DrDne";
import { LARGURA, posicaoNoEixo } from "./Histograma";
import { PainelResultado } from "./PainelResultado";

const WS = "/caso";

async function abrir(aberto: CalculoAberto = fixtures.abertoEvitabilidade()) {
  const acoes = {
    definirCondicao: vi.fn().mockResolvedValue(undefined),
    darCiencia: vi.fn().mockResolvedValue(undefined),
    refazer: vi.fn().mockResolvedValue(undefined),
    relatorio: vi.fn().mockResolvedValue(fixtures.relatorio()),
    definirIteracoes: vi.fn().mockResolvedValue(undefined),
    definirSemente: vi.fn().mockResolvedValue(undefined),
  };
  useReconstrucaoStore.setState({ ...ESTADO_INICIAL, aberto, modelos: fixtures.modelos(), ...acoes });
  const tela = await montar(createElement(PainelResultado, { workspacePath: WS }));
  return { raiz: tela.raiz, acoes };
}

const sel = <T extends Element = HTMLElement>(de: ParentNode, s: string) => {
  const e = de.querySelector<T>(s);
  if (!e) throw new Error(`sem ${s}`);
  return e;
};
const texto = (e: Element | null) => (e?.textContent ?? "").replace(/\s+/g, " ").trim();
const modeloEvit = () => fixtures.modelos().find((m) => m.id === "evitabilidade_parada")!;

/** O documento F2 com o cenário base trocado. */
function comBase(f: (b: ResultadoCenario) => ResultadoCenario, doc = fixtures.evitabilidade()): CalculoDoc {
  const base = cenarioBase(doc)!;
  return { ...doc, resultado: { ...doc.resultado!, cenarios: [f(base)] } };
}
const aberto = (doc: CalculoDoc): CalculoAberto => ({ doc, origens: [], avisos: [] });

/** A probabilidade do critério com k de M e um texto marcado. */
const comProbabilidade = (k: number, m: number, t: string) =>
  comBase((b) => ({ ...b, probabilidades: b.probabilidades.map((p) => (p.chave === "evitavel" ? { ...p, favoraveis: k, validas: m, p: k / m, texto: t } : p)) }));

/** Saída com central, p2_5 e p97_5 dados (v e t marcados). */
function saidaCom(molde: ResultadoSaida, c: number, lo: number, hi: number, desvio = 1): ResultadoSaida {
  return {
    ...molde,
    central: { v: c, t: `C${c}` },
    desvio: { v: desvio, t: `U${desvio}` },
    percentis: { ...molde.percentis, p2_5: { v: lo, t: `L${lo}` }, p97_5: { v: hi, t: `H${hi}` } },
  };
}

beforeEach(() => {
  tauri.invoke.mockReset().mockRejectedValue(new Error("nenhum comando direto"));
  clip.writeText.mockReset().mockResolvedValue(undefined);
  useToastStore.getState().clear();
});

afterEach(() => {
  desmontarTudo();
  useReconstrucaoStore.setState(ESTADO_INICIAL);
  expect(tauri.invoke).not.toHaveBeenCalled();
  vi.restoreAllMocks();
});

describe("evitabilidade: os cartões", () => {
  it("na ordem de (h): resposta, margem, histograma, DR × DNE, o que mais pesa, ponto de virada, avisos, ações, simulação", async () => {
    const { raiz } = await abrir();
    const painel = sel(raiz, '[data-testid="painel-resultado"]');
    const ordem = [...painel.children].map((e) => e.getAttribute("data-testid")).filter(Boolean);
    expect(ordem).toEqual(["resposta", "destaque", "histograma", "dr-dne", "o-que-mais-pesa", "pontos-de-virada", "avisos", "acoes", "simulacao"]);
  });

  it("sem \"Limite\": nem o cartão, nem campo, nem a probabilidade do limite", async () => {
    const { raiz } = await abrir();
    expect(raiz.querySelector('[data-testid="limite"]')).toBeNull();
    expect(raiz.querySelector('[data-testid="por-item"]')).toBeNull();
    expect([...raiz.querySelectorAll("input")].map((i) => i.closest("[data-testid]")?.getAttribute("data-testid"))).toEqual(["simulacao", "simulacao"]);
    expect(texto(raiz)).not.toContain(SAI.acimaDoLimite);
    expect(texto(raiz)).not.toContain(SAI.limite);
  });
});

describe("evitabilidade: a resposta", () => {
  const casos: [number, number, "para" | "indefinido" | "nao_para", string][] = [
    [39, 40, "para", EVITABILIDADE.para],
    [38, 40, "indefinido", EVITABILIDADE.inconclusivo],
    [20, 40, "indefinido", EVITABILIDADE.inconclusivo],
    [2, 40, "indefinido", EVITABILIDADE.inconclusivo],
    [1, 40, "nao_para", EVITABILIDADE.naoPara],
    [0, 0, "indefinido", EVITABILIDADE.inconclusivo],
  ];
  for (const [k, m, lado, nome] of casos) {
    it(`${k} de ${m}: ícone "${nome}", a probabilidade como veio e a DNE na cor do lado`, async () => {
      const { raiz } = await abrir(aberto(comProbabilidade(k, m, `P${k}`)));
      const r = sel(raiz, '[data-testid="resposta"]');
      expect(r.getAttribute("data-lado")).toBe(lado);
      const icone = sel(r, '[role="img"]');
      expect(icone.getAttribute("aria-label")).toBe(nome);
      expect(icone.getAttribute("data-lado")).toBe(lado);
      expect(r.querySelectorAll('[role="img"]')).toHaveLength(1);
      expect(texto(r)).toBe(`${EVITABILIDADE.probabilidade} P${k}`);
      expect(sel(raiz, '[data-testid="dr-dne"]').getAttribute("data-lado")).toBe(lado);
    });
  }

  it("sem incerteza na margem: ícone pelo sinal, sem a probabilidade (como o destaque da lista)", async () => {
    const doc = comBase((b) => ({
      ...b,
      saidas: b.saidas.map((s) => (s.chave === "margem" ? saidaCom(s, 4.677, 4.677, 4.677, 0) : s)),
      probabilidades: b.probabilidades.map((p) => (p.chave === "evitavel" ? { ...p, favoraveis: 10, validas: 10, p: 1, texto: "PX" } : p)),
    }));
    const { raiz } = await abrir(aberto(doc));
    const r = sel(raiz, '[data-testid="resposta"]');
    expect(sel(r, '[role="img"]').getAttribute("aria-label")).toBe(EVITABILIDADE.para);
    expect(texto(r)).toBe(EVITABILIDADE.probabilidade);
  });

  it("fecho F2, pendência 1 (Q-F2-10): margem exatamente 0 sem incerteza dá \"Inconclusivo\" e a DNE na cor dele", async () => {
    const doc = comBase((b) => ({
      ...b,
      saidas: b.saidas.map((s) => (s.chave === "margem" ? saidaCom(s, 0, 0, 0, 0) : s)),
      probabilidades: b.probabilidades.map((p) => (p.chave === "evitavel" ? { ...p, favoraveis: 10, validas: 10, p: 1, texto: "PX" } : p)),
    }));
    const { raiz } = await abrir(aberto(doc));
    const r = sel(raiz, '[data-testid="resposta"]');
    expect(r.getAttribute("data-lado")).toBe("indefinido");
    expect(sel(r, '[role="img"]').getAttribute("aria-label")).toBe(EVITABILIDADE.inconclusivo);
    expect(sel(raiz, '[data-testid="dr-dne"]').getAttribute("data-lado")).toBe("indefinido");
  });

  it("o ícone é outro em cada lado (CircleCheck, CircleHelp, CircleX)", async () => {
    const classes: string[] = [];
    for (const [k, m] of [[39, 40], [20, 40], [1, 40]] as const) {
      const { raiz } = await abrir(aberto(comProbabilidade(k, m, "x")));
      classes.push(sel(raiz, '[data-testid="resposta"] svg').getAttribute("class") ?? "");
      desmontarTudo();
    }
    expect(classes[0]).toMatch(/circle-check/);
    expect(classes[1]).toMatch(/circle-(help|question)/);
    expect(classes[2]).toMatch(/circle-x/);
  });

  it("nunca \"evitável\"/\"inevitável\" no painel, nem em nome acessível ou título", async () => {
    for (const [k, m] of [[39, 40], [20, 40], [1, 40]] as const) {
      const { raiz } = await abrir(aberto(comProbabilidade(k, m, "x")));
      const atributos = [...raiz.querySelectorAll("*")].flatMap((e) => [e.getAttribute("aria-label"), e.getAttribute("title")]).join(" ");
      expect(`${raiz.textContent} ${atributos}`).not.toMatch(/evit[áa]vel|inevit/i);
      desmontarTudo();
    }
  });
});

describe("evitabilidade: nenhum número formatado no front", () => {
  it("cada texto de número mostrado é o `t` do documento", async () => {
    const doc = comBase((b) => ({
      ...b,
      saidas: b.saidas.map((s) => saidaCom(s, s.central.v, s.percentis.p2_5.v, s.percentis.p97_5.v, s.desvio.v)),
      viradas: b.viradas.map((v) => (v.valor ? { ...v, valor: { ...v.valor, t: `V${v.chave}` } } : v)),
      probabilidades: b.probabilidades.map((p) => ({ ...p, texto: "PX" })),
    }));
    const { raiz } = await abrir(aberto(doc));
    const base = cenarioBase(doc)!;
    const m = base.saidas.find((s) => s.chave === "margem")!;
    expect(texto(sel(raiz, '[data-testid="destaque"]'))).toContain(m.central.t);
    expect(texto(sel(raiz, '[data-testid="destaque"]'))).toContain(m.percentis.p2_5.t);
    expect(texto(sel(raiz, '[data-testid="resposta"]'))).toContain("PX");
    for (const c of ["dr", "dne"]) {
      const s = base.saidas.find((x) => x.chave === c)!;
      expect(texto(sel(raiz, `[data-testid="dr-dne"] [data-chave="${c}"]`))).toContain(`${s.central.t} · ${s.percentis.p2_5.t}–${s.percentis.p97_5.t} m`);
    }
    for (const v of base.viradas.filter((x) => x.valor)) expect(texto(sel(raiz, `[data-testid="pontos-de-virada"] [data-chave="${v.chave}"]`))).toContain(`V${v.chave}`);
  });

  it("o código da tela não formata número", () => {
    for (const f of ["Evitabilidade.tsx", "DrDne.tsx"]) {
      const src = readFileSync(join(process.cwd(), "src/modules/reconstrucao/sai", f), "utf8");
      expect([f, /toFixed|toPrecision|toLocaleString|Intl\.|String\(\s*[a-z.]*\.v\b|`\$\{[^}]*\.v\}/.test(src)]).toEqual([f, false]);
    }
  });
});

describe("evitabilidade: margem", () => {
  it("destaque com o rótulo da margem, central, intervalo e incerteza-padrão como vieram", async () => {
    const { raiz } = await abrir();
    const m = cenarioBase(fixtures.evitabilidade())!.saidas.find((s) => s.chave === "margem")!;
    const d = texto(sel(raiz, '[data-testid="destaque"]'));
    expect(d).toBe(`Margem (DR − DNE) ${m.central.t} m${SAI.intervalo} ${m.percentis.p2_5.t}–${m.percentis.p97_5.t} m${SAI.incerteza} ${m.desvio.t} m`);
  });

  it("histograma da margem com a marca no 0 (posicaoNoEixo), sem o nome \"Limite\"", async () => {
    // eixo de −2 a 6: o 0 fica a 2/8 da largura
    const doc = comBase((b) => ({
      ...b,
      saidas: b.saidas.map((s) => (s.chave === "margem" ? { ...s, histograma: { ...s.histograma!, min: -2, max: 6 } } : s)),
    }));
    const { raiz } = await abrir(aberto(doc));
    const linha = sel(raiz, '[data-testid="histograma"] [data-marca="limite"]');
    expect(Number(linha.getAttribute("x1"))).toBeCloseTo(posicaoNoEixo(0, -2, 6) * LARGURA, 9);
    expect(Number(linha.getAttribute("x1"))).toBeCloseTo(0.25 * LARGURA, 9);
    expect(linha.querySelector("title")).toBeNull();
  });

  it("margem negativa: a marca do 0 fica dentro do eixo, no lugar da regra de três", async () => {
    const doc = comBase((b) => ({
      ...b,
      saidas: b.saidas.map((s) => (s.chave === "margem" ? { ...s, histograma: { ...s.histograma!, min: -6, max: 2 } } : s)),
    }));
    const { raiz } = await abrir(aberto(doc));
    // 0 em [−6; 2] fica a 6/8 da largura
    expect(Number(sel(raiz, '[data-marca="limite"]').getAttribute("x1"))).toBeCloseTo(0.75 * LARGURA, 9);
  });

  it("0 fora do eixo (fixture: de 1,0 a 8,2): sem marca, para não parecer valor da margem na borda", async () => {
    const { raiz } = await abrir();
    expect(sel(raiz, '[data-testid="histograma"]').querySelector('[data-marca="limite"]')).toBeNull();
    const nas = (min: number, max: number) => comBase((b) => ({ ...b, saidas: b.saidas.map((s) => (s.chave === "margem" ? { ...s, histograma: { ...s.histograma!, min, max } } : s)) }));
    desmontarTudo();
    // o 0 na ponta do eixo ainda é do eixo
    const { raiz: r2 } = await abrir(aberto(nas(0, 5)));
    expect(Number(sel(r2, '[data-marca="limite"]').getAttribute("x1"))).toBe(0);
  });
});

describe("evitabilidade: DR × DNE", () => {
  const pos = (raiz: HTMLElement, attr: string, chave: string) => {
    const e = sel(raiz, `[data-${attr}="${chave}"]`);
    return { left: parseFloat(e.style.left), width: parseFloat(e.style.width || "0") };
  };

  it("duas linhas com o rótulo das saídas; posições por regra de três na régua de 0 a max(p97_5)", async () => {
    const { raiz } = await abrir();
    const linhas = [...raiz.querySelectorAll('[data-testid="dr-dne"] li')];
    expect(linhas.map((l) => l.getAttribute("data-chave"))).toEqual(["dr", "dne"]);
    expect(texto(sel(raiz, '[data-testid="dr-dne"] h4'))).toBe(EVITABILIDADE.distancias);
    expect(texto(linhas[0]!)).toMatch(/^Distância retroagida /);
    expect(texto(linhas[1]!)).toMatch(/^Distância de não escapada /);
    // fixture (regravada pelo motor, L6): DR 37,04916025244718–38,94995310386375 (central 38); DNE
    // 31,273046758216815–35,42831794733356 (central 33,323006402697). Régua de 0 a 38,94995310386375 (T6-2: origem no 0).
    const fim = 38.94995310386375;
    const f = (v: number) => (v / fim) * 100;
    const dr = pos(raiz, "faixa", "dr");
    expect(dr.left).toBeCloseTo(f(37.04916025244718), 9);
    expect(dr.width).toBeCloseTo(100 - f(37.04916025244718), 9);
    expect(pos(raiz, "central", "dr").left).toBeCloseTo(f(38), 9);
    const dne = pos(raiz, "faixa", "dne");
    expect(dne.left).toBeCloseTo(f(31.273046758216815), 9);
    expect(dne.width).toBeCloseTo(f(35.42831794733356) - f(31.273046758216815), 9);
    expect(pos(raiz, "central", "dne").left).toBeCloseTo(f(33.323006402697), 9);
    // conta independente (python3, refeita no fecho com a fixture do motor): 95,119910 % (início da DR), 97,561093 %
    // (central da DR), 80,290332 % (início da DNE), 85,553393 % (central da DNE)
    expect(dr.left).toBeCloseTo(95.11991, 4);
    expect(pos(raiz, "central", "dr").left).toBeCloseTo(97.561093, 4);
    expect(dne.left).toBeCloseTo(80.290332, 4);
    expect(pos(raiz, "central", "dne").left).toBeCloseTo(85.553393, 4);
  });

  it("a régua começa sempre no 0 m: a razão entre as posições é a razão entre as distâncias", () => {
    const molde = cenarioBase(fixtures.evitabilidade())!.saidas[0]!;
    // DR 10 a 12, DNE 15 a 25 → de 0 a 25
    const a = reguaDrDne(saidaCom(molde, 11, 10, 12), saidaCom(molde, 20, 15, 25));
    expect([a.min, a.max]).toEqual([0, 25]);
    expect(a.dr).toEqual({ ini: 0.4, fim: 0.48, central: 0.44 });
    expect(a.dne).toEqual({ ini: 0.6, fim: 1, central: 0.8 });
    // DR 30 a 31, DNE 32 a 40: longe do 0, ainda de 0 a 40
    const b = reguaDrDne(saidaCom(molde, 30.5, 30, 31), saidaCom(molde, 36, 32, 40));
    expect([b.min, b.max]).toEqual([0, 40]);
    expect(b.dr).toEqual({ ini: 0.75, fim: 0.775, central: 0.7625 });
    expect(b.dne.central / b.dr.central).toBeCloseTo(36 / 30.5, 12);
  });

  it("sem incerteza: só o central, e as duas iguais ficam na ponta da régua de 0 a 5", async () => {
    const molde = cenarioBase(fixtures.evitabilidade())!.saidas[0]!;
    const r = reguaDrDne(saidaCom(molde, 5, 5, 5, 0), saidaCom(molde, 5, 5, 5, 0));
    expect(r.dr).toEqual({ ini: 1, fim: 1, central: 1 });
    const doc = comBase((b) => ({ ...b, saidas: b.saidas.map((s) => (s.chave === "dr" ? saidaCom(s, 38, 38, 38, 0) : s)) }));
    const { raiz } = await abrir(aberto(doc));
    expect(texto(sel(raiz, '[data-testid="dr-dne"] [data-chave="dr"]'))).toBe("Distância retroagida C38 m");
  });
});

describe("evitabilidade: ponto de virada", () => {
  it("\"vira acima de\" / \"vira abaixo de\" pelo central da entrada; \"não vira\"; ícones de estado da F0", async () => {
    const doc = comBase((b) => ({ ...b, viradas: b.viradas.map((v) => (v.chave === "t_pr" ? { ...v, estado: "na_faixa" as const } : v)) }));
    const { raiz } = await abrir(aberto(doc));
    const modelo = modeloEvit();
    const linha = (c: string) => texto(sel(raiz, `[data-testid="pontos-de-virada"] [data-chave="${c}"]`));
    // fixture (regravada pelo motor no fecho): v_reg 65,45 > 60; t_PR 1,281 > 1; μ 0,664 < 0,85; DR 33,32 < 38; η 78,08 < 100; θ −17,61 < 0
    expect(linha("v_reg")).toBe(`${rotuloDaEntrada(modelo, "v_reg")} ${EVITABILIDADE.viraAcima} 65,45 km/h`);
    expect(linha("t_pr")).toBe(`${rotuloDaEntrada(modelo, "t_pr")} ${EVITABILIDADE.viraAcima} 1,281 s`);
    expect(linha("mu")).toBe(`${rotuloDaEntrada(modelo, "mu")} ${EVITABILIDADE.viraAbaixo} 0,664`);
    expect(linha("dr")).toBe(`${rotuloDaEntrada(modelo, "dr")} ${EVITABILIDADE.viraAbaixo} 33,32 m`);
    expect(linha("eta")).toContain(EVITABILIDADE.viraAbaixo);
    expect(linha("theta")).toContain(EVITABILIDADE.viraAbaixo);
    expect(linha("g")).toBe(`${rotuloDaEntrada(modelo, "g")} ${SAI.naoVira}`);
    const estados = [...raiz.querySelectorAll('[data-testid="pontos-de-virada"] [role="img"]')].map((i) => i.getAttribute("data-estado"));
    expect(estados).toEqual(["fora_da_faixa", "fora_da_faixa", "na_faixa", "fora_da_faixa", "fora_da_faixa", "fora_da_faixa", "nao_vira"]);
    expect(sel(raiz, '[data-chave="t_pr"] [role="img"]').getAttribute("aria-label")).toBe(rotulos.VIRADA.na_faixa);
  });

  it("virada igual ao central fica \"vira em\"", async () => {
    const doc = comBase((b) => ({ ...b, viradas: b.viradas.map((v) => (v.chave === "dr" ? { ...v, valor: { v: 38, t: "38" } } : v)) }));
    const { raiz } = await abrir(aberto(doc));
    expect(texto(sel(raiz, '[data-testid="pontos-de-virada"] [data-chave="dr"]'))).toContain(` ${SAI.viraEm} 38 m`);
  });

  it("só as viradas do critério \"evitavel\"", async () => {
    const doc = comBase((b) => ({ ...b, viradas: [...b.viradas, { ...b.viradas[0]!, condicao: "outra", chave: "g" }] }));
    const { raiz } = await abrir(aberto(doc));
    expect(raiz.querySelectorAll('[data-testid="pontos-de-virada"] li')).toHaveLength(7);
  });
});

describe("evitabilidade: texto de tela", () => {
  it("só rótulos do contrato, dados do documento e separadores; sem texto de exemplo", async () => {
    const a = fixtures.abertoEvitabilidade();
    const { raiz } = await abrir(a);
    const ok = new Set<string>(["–", "a", "·", "%", "°"]);
    const juntar = (o: unknown) => {
      if (typeof o === "string") ok.add(o.trim());
      else if (o && typeof o === "object") Object.values(o).forEach(juntar);
    };
    juntar(rotulos);
    juntar(a);
    juntar(fixtures.modelos());
    const fora: string[] = [];
    const andar = (n: Node) => {
      if (n.nodeType === Node.TEXT_NODE) {
        const t = (n.textContent ?? "").trim();
        if (t && !ok.has(t)) fora.push(t);
      }
      n.childNodes.forEach(andar);
    };
    andar(raiz);
    expect(fora).toEqual([]);
    expect(raiz.querySelector("[placeholder]")).toBeNull();
  });
});

describe("evitabilidade: layout", () => {
  it("nada de largura fixa nem texto sem quebra no CSS da evitabilidade (coluna de 370 px)", () => {
    const css = readFileSync(join(process.cwd(), "src/modules/reconstrucao/sai/Evitabilidade.module.css"), "utf8");
    const larguras = [...css.matchAll(/(?:^|[\s;{])(?:min-)?width:\s*(\d+(?:\.\d+)?)px/g)].map((m) => Number(m[1]));
    for (const l of larguras) expect(l).toBeLessThanOrEqual(2);
    expect(css).not.toMatch(/white-space:\s*nowrap/);
    expect(css).not.toMatch(/flex-wrap/);
    expect(css).toMatch(/\.reguaLinha\s*\{[^}]*grid-template-columns:\s*minmax\(0,\s*1fr\)\s+auto/);
    expect(css).toMatch(/\.resposta\s*\{[^}]*grid-template-columns:\s*auto\s+minmax\(0,\s*1fr\)\s+auto/);
  });

  it("tema claro: verde e vermelho do lado escurecidos no cartão e na DNE (contraste)", () => {
    const css = readFileSync(join(process.cwd(), "src/modules/reconstrucao/sai/Evitabilidade.module.css"), "utf8");
    for (const [lado, cor] of [["para", "success"], ["nao_para", "danger"]]) {
      const bloco = new RegExp(
        `:global\\(:root\\[data-theme="light"\\]\\) \\.resposta\\[data-lado="${lado}"\\],\\s*:global\\(:root\\[data-theme="light"\\]\\) \\[data-lado="${lado}"\\] \\.dne\\s*\\{[^}]*--lado: color-mix\\(in srgb, var\\(--sicro-${cor}\\) 55%, var\\(--sicro-fg\\)\\);[^}]*--cor: var\\(--lado\\)`,
      );
      expect([lado, bloco.test(css)]).toEqual([lado, true]);
    }
  });
});

// Fecho F2 (L5): o app real a 1366×768, criar → sete entradas → resultado → ícone, régua, viradas → PDF → Refazer:
// feita na verificação final da F2 (broadwayd), com capturas e medidas no relato.
