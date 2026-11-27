// @vitest-environment happy-dom
/**
 * "O que sai" do momentum (T7): contrato-f3.md (j), (m) P-3 e (o) T7. Tela montada sobre a store (ações de mentira)
 * e a fixture F3; nenhum comando sai daqui e nada toca a área de transferência.
 */

import { readFileSync } from "node:fs";
import { join } from "node:path";
import { createElement } from "react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { CalculoAberto, CalculoDoc, EntradaResumo, ResultadoCenario, ResultadoSaida } from "@domain/reconstrucao";

const tauri = vi.hoisted(() => ({ invoke: vi.fn() }));
vi.mock("@tauri-apps/api/core", () => ({ invoke: tauri.invoke, convertFileSrc: (p: string) => p }));
const clip = vi.hoisted(() => ({ writeText: vi.fn() }));
vi.mock("@tauri-apps/plugin-clipboard-manager", () => ({ writeText: clip.writeText }));
vi.mock("@core/reveal", () => ({ revealExported: vi.fn() }));

import { useToastStore } from "@components/toast/toastStore";
import { desmontarTudo, montar } from "@modules/edicao/inspetor/testeTela";
import { cenarioBase } from "../documento";
import { MOMENTUM, SAI } from "../rotulos";
import { ESTADO_INICIAL, useReconstrucaoStore } from "../store/reconstrucaoStore";
import { fixtures } from "../testeFixtures";
import { CENTRO, RAIO, setasDasDirecoes } from "./Direcoes";
import { estiloDaFaixa, FAIXA_MINIMA_PX } from "./DrDne";
import { PainelResultado } from "./PainelResultado";

const WS = "/caso";

async function abrir(aberto: CalculoAberto = fixtures.abertoMomentum()) {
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
const todos = (de: ParentNode, s: string) => [...de.querySelectorAll<HTMLElement>(s)];
const texto = (e: Element | null) => (e?.textContent ?? "").replace(/\s+/g, " ").trim();
/** Texto de uma linha de tabela, célula a célula. */
const celulas = (tr: Element) => [...tr.children].map(texto).join(" | ");
const aberto = (doc: CalculoDoc): CalculoAberto => ({ doc, origens: [], avisos: [] });

function comBase(f: (b: ResultadoCenario) => ResultadoCenario, doc = fixtures.momentum()): CalculoDoc {
  const base = cenarioBase(doc)!;
  return { ...doc, resultado: { ...doc.resultado!, cenarios: [f(base)] } };
}

/** O documento F3 com o central de uma entrada de ângulo trocado (o resultado fica o da fixture: só a figura muda). */
const comAngulo = (chave: string, item: number, v: number, unidade: EntradaResumo["unidade"] = "grau") =>
  comBase((b) => ({ ...b, entradas: b.entradas.map((e) => (e.chave === chave && (e.item ?? 0) === item ? { ...e, unidade, central: { v, t: "A" } } : e)) }));

/** Saída com todos os textos marcados (`C`, `L`, `H`, `U` + chave e item): o que a tela mostra tem de ser isso. */
const marcada = (s: ResultadoSaida): ResultadoSaida => {
  const k = `${s.chave}${s.item ?? 0}`;
  return {
    ...s,
    central: { ...s.central, t: `C${k}` },
    desvio: { ...s.desvio, t: `U${k}` },
    percentis: { ...s.percentis, p2_5: { ...s.percentis.p2_5, t: `L${k}` }, p97_5: { ...s.percentis.p97_5, t: `H${k}` } },
  };
};

/** Sem incerteza: central = percentis, desvio 0, histograma num ponto. */
const semIncerteza = (s: ResultadoSaida): ResultadoSaida => ({
  ...s,
  desvio: { v: 0, t: "0" },
  percentis: { ...s.percentis, p2_5: s.central, p97_5: s.central },
  histograma: s.histograma ? { ...s.histograma, min: s.central.v, max: s.central.v } : s.histograma,
});

/** O momentum alinhado montado a partir da fixture F3 (forma do resultado de `momentum_colinear`). */
function colinear(): CalculoDoc {
  const doc = fixtures.momentum();
  const modelo = fixtures.modelos().find((m) => m.id === "momentum_colinear")!;
  const base = cenarioBase(doc)!;
  const v0 = base.saidas.find((s) => s.chave === "v" && (s.item ?? 0) === 0)!;
  const saidas = [
    { ...v0, chave: "v_1", item: 0 },
    base.saidas.find((s) => s.chave === "ec")!,
    base.saidas.find((s) => s.chave === "dv" && s.item === 0)!,
    base.saidas.find((s) => s.chave === "dv" && s.item === 1)!,
  ];
  const entradas = base.entradas.filter((e) => e.chave === "m" || e.chave === "v_s");
  return {
    ...doc,
    modelo_id: modelo.id,
    modelo_versao: modelo.versao,
    resultado: { ...doc.resultado!, cenarios: [{ ...base, saidas, entradas, viradas: [], probabilidades: [] }] },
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

describe("momentum em ângulo: as duas velocidades", () => {
  it("ordem: as duas principais, por veículo, direções, o que mais pesa de cada uma, avisos, ações, simulação", async () => {
    const { raiz } = await abrir();
    const painel = sel(raiz, '[data-testid="painel-resultado"]');
    const ordem = [...painel.children].map((e) => e.getAttribute("data-testid")).filter(Boolean);
    expect(ordem).toEqual(["principais", "por-veiculo", "direcoes", "pesos", "avisos", "acoes", "simulacao"]);
  });

  it("dois destaques na ordem dos veículos, cada um com o rótulo do veículo e o seu histograma", async () => {
    const { raiz } = await abrir();
    const pares = todos(raiz, '[data-testid="principal"]');
    expect(pares.map((p) => p.getAttribute("data-item"))).toEqual(["0", "1"]);
    const base = cenarioBase(fixtures.momentum())!;
    for (const [i, p] of pares.entries()) {
      const s = base.saidas.find((x) => x.chave === "v" && (x.item ?? 0) === i)!;
      const d = sel(p, '[data-testid="destaque"]');
      expect(texto(d).replace(/\s/g, "")).toBe(
        `Velocidade no impacto · Veículo ${i + 1} ${s.central.t} km/h ${SAI.intervalo} ${s.percentis.p2_5.t}–${s.percentis.p97_5.t} km/h ${SAI.incerteza} ${s.desvio.t} km/h`.replace(/\s/g, ""),
      );
      // o histograma da própria saída: as classes dela
      const barras = todos(p, '[data-testid="histograma"] rect');
      expect(barras).toHaveLength(s.histograma!.contagens.length);
      expect(texto(sel(p, '[data-testid="histograma"]'))).toContain(s.minimo.t);
    }
    // nenhuma das duas é "o" resultado: nenhum destaque fora dos pares
    expect(todos(raiz, '[data-testid="destaque"]')).toHaveLength(2);
    expect(todos(raiz, '[data-testid="histograma"]')).toHaveLength(2);
  });

  it("sem \"Limite\" e sem pontos de virada", async () => {
    const { raiz } = await abrir();
    expect(raiz.querySelector('[data-testid="limite"]')).toBeNull();
    expect(raiz.querySelector('[data-testid="pontos-de-virada"]')).toBeNull();
    expect(raiz.querySelector('[data-marca="limite"]')).toBeNull();
    expect(raiz.querySelector('[data-testid="por-item"]')).toBeNull();
    expect(texto(raiz)).not.toContain(SAI.limite);
    expect([...raiz.querySelectorAll("input")].map((i) => i.closest("[data-testid]")?.getAttribute("data-testid"))).toEqual(["simulacao", "simulacao"]);
  });

  it("\"O que mais pesa\" de cada velocidade, com o rótulo da saída", async () => {
    const { raiz } = await abrir();
    const blocos = todos(raiz, '[data-testid="pesos"] [data-testid="o-que-mais-pesa"]');
    expect(blocos).toHaveLength(2);
    expect(blocos.map((b) => texto(b.querySelector("p")))).toEqual(["Velocidade no impacto · Veículo 1", "Velocidade no impacto · Veículo 2"]);
    const base = cenarioBase(fixtures.momentum())!;
    for (const [i, b] of blocos.entries()) {
      const s = base.saidas.find((x) => x.chave === "v" && (x.item ?? 0) === i)!;
      const fracoes = todos(b, "li").map((l) => texto(l.querySelector("span + span")));
      const esperadas = s.balanco.filter((l) => l.incerteza_padrao.v > 0).sort((a, c) => c.fracao - a.fracao).map((l) => l.fracao_texto);
      expect(fracoes).toEqual(esperadas);
    }
  });

  it("sem incerteza: os dois destaques só com o central, sem histograma; por veículo só os centrais", async () => {
    const { raiz } = await abrir(aberto(comBase((b) => ({ ...b, saidas: b.saidas.map(semIncerteza) }))));
    const ds = todos(raiz, '[data-testid="destaque"]');
    expect(ds.map(texto)).toEqual(["Velocidade no impacto · Veículo 1 108,6 km/h", "Velocidade no impacto · Veículo 2 65,7 km/h"]);
    expect(raiz.querySelector('[data-testid="histograma"]')).toBeNull();
    expect(celulas(sel(raiz, '[data-testid="por-veiculo"] tr[data-item="0"]'))).toBe("Veículo 1 | 64,0 km/h | 31,9°");
    expect(texto(sel(raiz, '[data-testid="energia"]'))).toBe("Energia cinética depois / antes 50,82 %");
  });
});

describe("momentum em ângulo: por veículo e energia", () => {
  it("tabela de duas linhas com ΔV e PDOF (central · p2,5–p97,5 do Rust) e a energia", async () => {
    const { raiz } = await abrir();
    const t = sel(raiz, '[data-testid="por-veiculo"]');
    expect(texto(t.querySelector("h4"))).toBe(MOMENTUM.porVeiculo);
    expect(todos(t, "thead th").map(texto)).toEqual([MOMENTUM.dv, MOMENTUM.pdof]);
    expect(todos(t, "tbody tr").map(celulas)).toEqual(["Veículo 1 | 64,0 · 59,7–68,4 km/h | 31,9 · 28,9–35,1°", "Veículo 2 | 68,0 · 64,0–72,1 km/h | −58,1 · −61,1 a −54,9°"]);
    expect(texto(sel(raiz, '[data-testid="energia"]'))).toBe("Energia cinética depois / antes 50,82 · 49,27–52,44 %");
  });
});

describe("momentum: nenhum número formatado no front", () => {
  it("todo texto de número mostrado é o `t` do documento", async () => {
    const doc = comBase((b) => ({ ...b, saidas: b.saidas.map(marcada) }));
    const { raiz } = await abrir(aberto(doc));
    const t = texto(raiz);
    for (const k of ["v0", "v1"]) for (const p of ["C", "L", "H", "U"]) expect([k, p, t.includes(`${p}${k}`)]).toEqual([k, p, true]);
    expect(celulas(sel(raiz, '[data-testid="por-veiculo"] tr[data-item="1"]'))).toBe("Veículo 2 | Cdv1 · Ldv1–Hdv1 km/h | Cpdof1 · Lpdof1–Hpdof1°");
    expect(texto(sel(raiz, '[data-testid="energia"]'))).toBe("Energia cinética depois / antes Cec0 · Lec0–Hec0 %");
    // nenhum dígito fora dos textos do Rust nos cartões do momentum (rótulos "Veículo 1/2", "95 %" e as marcas do histograma à parte)
    const resto = ["principais", "por-veiculo", "pesos"]
      .map((id) => texto(sel(raiz, `[data-testid="${id}"]`)))
      .join(" ")
      .replace(/[CLHU](v|dv|pdof|ec)[01]/g, "")
      .replace(/[Vv]eículo [12]/g, "") // "Aproximação do veículo 2" é rótulo de entrada
      .replaceAll(SAI.intervalo, "")
      .replace(/2,5 %|50 %|97,5 %/g, "")
      .replace(/\d+ %/g, ""); // frações do balanço (`fracao_texto`)
    const base = cenarioBase(doc)!;
    const minMax = base.saidas.flatMap((s) => [s.minimo.t, s.maximo.t]);
    const sobra = minMax.reduce((r, m) => r.replace(m, ""), resto);
    expect(sobra.match(/\S*\d\S*/g) ?? []).toEqual([]);
  });

  it("o código da tela não formata número", () => {
    for (const f of ["Momentum.tsx", "PorVeiculo.tsx", "Direcoes.tsx"]) {
      const src = readFileSync(join(process.cwd(), "src/modules/reconstrucao/sai", f), "utf8");
      expect([f, /toFixed|toPrecision|toLocaleString|Intl\.|String\(\s*[a-z.]*\.v\b|`\$\{[^}]*\.v\}/.test(src)]).toEqual([f, false]);
    }
  });
});

describe("momentum alinhado", () => {
  it("o painel da F0 (destaque, histograma, limite, o que mais pesa) e \"Por veículo\" com ΔV e a energia, sem PDOF nem direções", async () => {
    const { raiz } = await abrir(aberto(colinear()));
    const painel = sel(raiz, '[data-testid="painel-resultado"]');
    const ordem = [...painel.children].map((e) => e.getAttribute("data-testid")).filter(Boolean);
    expect(ordem).toEqual(["destaque", "histograma", "limite", "o-que-mais-pesa", "por-veiculo", "avisos", "acoes", "simulacao"]);
    expect(texto(sel(raiz, '[data-testid="destaque"]'))).toMatch(/^Velocidade do veículo 1 no impacto 108,6 km\/h/);
    const t = sel(raiz, '[data-testid="por-veiculo"]');
    expect(todos(t, "thead th").map(texto)).toEqual([MOMENTUM.dv]);
    expect(todos(t, "tbody tr").map(celulas)).toEqual(["Veículo 1 | 64,0 · 59,7–68,4 km/h", "Veículo 2 | 68,0 · 64,0–72,1 km/h"]);
    expect(texto(sel(raiz, '[data-testid="energia"]'))).toBe("Energia cinética depois / antes 50,82 · 49,27–52,44 %");
    // o ΔV sai do "Por veículo", não repetido na saída por item da F1
    expect(raiz.querySelector('[data-testid="por-item"]')).toBeNull();
    expect(raiz.querySelector('[data-testid="direcoes"]')).toBeNull();
  });
});

describe("figura de direções", () => {
  const seta = (raiz: ParentNode, s: string) => {
    const l = sel(raiz, `[data-seta="${s}"] line`);
    return { x1: Number(l.getAttribute("x1")), y1: Number(l.getAttribute("y1")), x2: Number(l.getAttribute("x2")), y2: Number(l.getAttribute("y2")) };
  };

  it("com a fixture: quatro setas do mesmo comprimento; a saída do veículo 2 (φ₂ = +27,3°) acima do centro", async () => {
    const { raiz } = await abrir();
    const fig = sel(raiz, '[data-testid="direcoes"]');
    expect(todos(fig, "[data-seta]").map((g) => g.getAttribute("data-seta"))).toEqual(["aproximacao-1", "aproximacao-2", "saida-1", "saida-2"]);
    for (const s of ["aproximacao-1", "aproximacao-2", "saida-1", "saida-2"]) {
      const { x1, y1, x2, y2 } = seta(fig, s);
      expect([s, Math.hypot(x2 - x1, y2 - y1)]).toEqual([s, expect.closeTo(RAIO, 9)]);
    }
    const s2 = seta(fig, "saida-2");
    expect([s2.x1, s2.y1]).toEqual([CENTRO, CENTRO]);
    expect(s2.y2).toBeLessThan(CENTRO);
    expect(s2.x2).toBeGreaterThan(CENTRO);
    // na tela: anti-horário positivo (y para baixo); conta independente: 80 − 64·sen 27,3° = 50,6438…
    expect(s2.y2).toBeCloseTo(80 - 64 * Math.sin((27.3 * Math.PI) / 180), 9);
    expect(s2.y2).toBeCloseTo(50.646428513, 6);
    // a aproximação do veículo 1 entra no centro vinda da esquerda
    const a1 = seta(fig, "aproximacao-1");
    expect([a1.x1, a1.y1, a1.x2, a1.y2].map((v) => Math.round(v * 1e9) / 1e9)).toEqual([CENTRO - RAIO, CENTRO, CENTRO, CENTRO]);
  });

  it("φ₂ = −27,3° (sinal trocado, G8): a saída do veículo 2 abaixo do centro", async () => {
    const { raiz } = await abrir(aberto(comAngulo("phi", 1, -27.3)));
    const s2 = seta(raiz, "saida-2");
    expect(s2.y2).toBeGreaterThan(CENTRO);
    expect(s2.y2).toBeCloseTo(109.353571487, 6);
  });

  it("θ₂ = +90°: o veículo 2 vem de baixo (indo para cima); −90°: vem de cima", async () => {
    const { raiz } = await abrir();
    const a = seta(raiz, "aproximacao-2");
    expect(a.x1).toBeCloseTo(CENTRO, 9);
    expect(a.y1).toBeCloseTo(CENTRO + RAIO, 9);
    expect([a.x2, a.y2]).toEqual([CENTRO, CENTRO]);
    desmontarTudo();
    const { raiz: r2 } = await abrir(aberto(comAngulo("theta_2", 0, -90)));
    const b = seta(r2, "aproximacao-2");
    expect(b.x1).toBeCloseTo(CENTRO, 9);
    expect(b.y1).toBeCloseTo(CENTRO - RAIO, 9);
  });

  it("φ = +90° aponta para cima e −90° para baixo; o ângulo em rad dá o mesmo desenho que em graus", () => {
    const g = (d: number) => (d * Math.PI) / 180;
    const cima = setasDasDirecoes(g(90), g(90), g(-90));
    expect(cima[2]!.x2).toBeCloseTo(CENTRO, 9);
    expect(cima[2]!.y2).toBeCloseTo(CENTRO - RAIO, 9);
    expect(cima[3]!.y2).toBeCloseTo(CENTRO + RAIO, 9);
  });

  it("theta_2 em rad (π/2) desenha igual a 90°", async () => {
    const { raiz } = await abrir();
    const emGraus = seta(raiz, "aproximacao-2");
    desmontarTudo();
    const { raiz: r2 } = await abrir(aberto(comAngulo("theta_2", 0, Math.PI / 2, "rad")));
    const emRad = seta(r2, "aproximacao-2");
    expect(emRad.x1).toBeCloseTo(emGraus.x1, 9);
    expect(emRad.y1).toBeCloseTo(emGraus.y1, 9);
  });

  it("nenhum texto além do título e de \"1\"/\"2\"; cada rótulo na ponta de fora da sua seta; nome acessível = título", async () => {
    const { raiz } = await abrir();
    const fig = sel(raiz, '[data-testid="direcoes"]');
    expect(texto(fig.querySelector("h4"))).toBe(MOMENTUM.direcoes);
    expect(sel(fig, "svg").getAttribute("aria-label")).toBe(MOMENTUM.direcoes);
    expect((sel(fig, "svg").textContent ?? "").replace(/[12]/g, "")).toBe("");
    expect(texto(fig).replace(MOMENTUM.direcoes, "").replace(/[12\s]/g, "")).toBe("");
    const rot = todos(fig, "[data-rotulo-seta]");
    expect(rot.map((r) => [r.getAttribute("data-rotulo-seta"), r.textContent])).toEqual([
      ["aproximacao-1", "1"],
      ["aproximacao-2", "2"],
      ["saida-1", "1"],
      ["saida-2", "2"],
    ]);
    // perto da ponta de fora (a menos de 14 unidades) e longe dos outros rótulos (φ₁ e φ₂ a 4,6° um do outro)
    const pos = rot.map((r) => [Number(r.getAttribute("x")), Number(r.getAttribute("y"))] as const);
    const fora = (s: string) => (s.startsWith("aproximacao") ? [seta(fig, s).x1, seta(fig, s).y1] : [seta(fig, s).x2, seta(fig, s).y2]);
    for (const [i, s] of ["aproximacao-1", "aproximacao-2", "saida-1", "saida-2"].entries()) {
      const [x, y] = fora(s);
      expect([s, Math.hypot(pos[i]![0] - x!, pos[i]![1] - y!) < 14]).toEqual([s, true]);
    }
    for (let i = 0; i < 4; i++) for (let j = i + 1; j < 4; j++) expect(Math.hypot(pos[i]![0] - pos[j]![0], pos[i]![1] - pos[j]![1])).toBeGreaterThan(20);
    // veículo 1 e 2 em classes diferentes, aproximação tracejada e saída cheia
    const classe = (s: string) => sel(fig, `[data-seta="${s}"]`).getAttribute("class");
    expect(classe("aproximacao-1")).toBe(classe("saida-1"));
    expect(classe("aproximacao-2")).toBe(classe("saida-2"));
    expect(classe("saida-1")).not.toBe(classe("saida-2"));
    expect(sel(fig, '[data-seta="aproximacao-1"] line').getAttribute("class")).not.toBe(sel(fig, '[data-seta="saida-1"] line').getAttribute("class"));
  });

  it("rótulos afastados sem trocar de ordem: o \"2\" nunca vai para o lado da seta do veículo 1 (revisão T7)", () => {
    const g = (d: number) => (d * Math.PI) / 180;
    const dif = (a: number, b: number) => Math.atan2(Math.sin(a - b), Math.cos(a - b));
    const trocas: string[] = [];
    // aproximação quase frontal com o 1 voltando: três pontas a 2° (antes, o "1" e o "2" das saídas trocavam de lado)
    const casos: [number, number, number][] = [[-168, -179, -177]];
    for (let t = -170; t <= 170; t += 6) if (Math.abs(Math.sin(g(t))) >= Math.sin(g(10))) for (let p1 = -177; p1 <= 180; p1 += 6) for (let p2 = -179; p2 <= 180; p2 += 6) casos.push([t, p1, p2]);
    for (const [t, p1, p2] of casos) {
      const s = setasDasDirecoes(g(t), g(p1), g(p2));
      const fora = [Math.PI, g(t) + Math.PI, g(p1), g(p2)];
      const rot = s.map((x) => Math.atan2(CENTRO - x.ry, x.rx - CENTRO));
      for (let i = 0; i < 4; i++)
        for (let j = i + 1; j < 4; j++) {
          const df = dif(fora[j]!, fora[i]!);
          if (s[i]!.veiculo !== s[j]!.veiculo && Math.abs(df) > g(0.5) && Math.abs(df) < g(90) && Math.sign(df) !== Math.sign(dif(rot[j]!, rot[i]!))) trocas.push(`${t},${p1},${p2}:${i}${j}`);
        }
    }
    expect(trocas).toEqual([]);
  });

  it("sem uma das três direções no cenário, sem figura", async () => {
    const doc = comBase((b) => ({ ...b, entradas: b.entradas.filter((e) => !(e.chave === "phi" && e.item === 1)) }));
    const { raiz } = await abrir(aberto(doc));
    expect(raiz.querySelector('[data-testid="direcoes"]')).toBeNull();
  });
});

describe("pendência P-3 da F2: faixa de valor fixo no máximo da régua DR × DNE", () => {
  /** Posição efetiva (px) da faixa num trilho de `w` px: `left + margin-left`, e a largura com o `min-width`. */
  function emPx(e: { left: string; width: string; "--recuo": string }, w: number) {
    const pc = (s: string) => (parseFloat(s) / 100) * w;
    const m = /^min\(0px, calc\(([-\d.e+]+)% - (\d+(?:\.\d+)?)px\)\)$/.exec(e["--recuo"]);
    if (!m) throw new Error(`recuo: ${e["--recuo"]}`);
    const left = pc(e.left) + Math.min(0, (Number(m[1]) / 100) * w - Number(m[2]));
    return { left, right: left + Math.max(pc(e.width), FAIXA_MINIMA_PX) };
  }

  it("no máximo, a faixa de 2 px fica inteira dentro do trilho; no meio, a posição não muda", () => {
    for (const w of [40, 368, 402]) {
      const noMax = emPx(estiloDaFaixa({ ini: 1, fim: 1, central: 1 }), w);
      expect(noMax.left).toBeCloseTo(w - FAIXA_MINIMA_PX, 9);
      expect(noMax.right).toBeLessThanOrEqual(w + 1e-9);
      const meio = emPx(estiloDaFaixa({ ini: 0.5, fim: 0.6, central: 0.55 }), w);
      expect(meio.left).toBeCloseTo(0.5 * w, 9);
      const zero = emPx(estiloDaFaixa({ ini: 0, fim: 0, central: 0 }), w);
      expect(zero.left).toBe(0);
    }
  });

  it("o `left` segue a posição da régua (teste da F2) e o mínimo é o `min-width` do CSS", () => {
    expect(estiloDaFaixa({ ini: 0.25, fim: 0.5, central: 0.3 })).toEqual({ left: "25%", width: "25%", "--recuo": "min(0px, calc(75% - 2px))" });
    const css = readFileSync(join(process.cwd(), "src/modules/reconstrucao/sai/Evitabilidade.module.css"), "utf8");
    expect(css).toMatch(new RegExp(`\\.faixa\\s*\\{[^}]*min-width:\\s*${FAIXA_MINIMA_PX}px;[^}]*margin-left:\\s*var\\(--recuo, 0\\)`));
  });

  it("na tela: a DNE fixa no máximo da régua leva o recuo", async () => {
    const doc = fixtures.evitabilidade();
    const base = cenarioBase(doc)!;
    const m = Math.max(...base.saidas.filter((s) => s.chave === "dr").map((s) => s.percentis.p97_5.v)) + 3;
    const fixa = (s: ResultadoSaida): ResultadoSaida => ({ ...s, central: { ...s.central, v: m }, desvio: { v: 0, t: "0" }, percentis: { ...s.percentis, p2_5: { ...s.central, v: m }, p97_5: { ...s.central, v: m } } });
    const d2: CalculoDoc = { ...doc, resultado: { ...doc.resultado!, cenarios: [{ ...base, saidas: base.saidas.map((s) => (s.chave === "dne" ? fixa(s) : s)) }] } };
    const { raiz } = await abrir(aberto(d2));
    const f = sel(raiz, '[data-faixa="dne"]');
    expect(parseFloat(f.style.left)).toBe(100);
    const recuo = f.style.getPropertyValue("--recuo");
    expect(recuo).toBe("min(0px, calc(0% - 2px))");
    expect(emPx({ left: f.style.left, width: f.style.width || "0%", "--recuo": recuo }, 368)).toEqual({ left: 366, right: 368 });
  });
});

describe("momentum: layout", () => {
  it("nada de largura fixa nem texto sem quebra no CSS do momentum (coluna de 370 px); pares lado a lado só acima de ~640 px", () => {
    const css = readFileSync(join(process.cwd(), "src/modules/reconstrucao/sai/Momentum.module.css"), "utf8");
    const larguras = [...css.matchAll(/(?:^|[\s;{])(?:min-)?width:\s*(\d+(?:\.\d+)?)px/g)].map((m) => Number(m[1]));
    expect(larguras).toEqual([]);
    // só os grupos curtos da tabela ("Veículo 1", "59,7–68,4 km/h") ficam sem quebra por dentro
    expect([...css.matchAll(/([.\w-]+)\s*\{[^}]*white-space:\s*nowrap/g)].map((m) => m[1])).toEqual([".semQuebra"]);
    expect(css).toMatch(/\.pares\s*\{[^}]*grid-template-columns:\s*repeat\(auto-fit,\s*minmax\(min\(100%,\s*300px\),\s*1fr\)\)/);
    // a figura encolhe com o contêiner e não passa de 160 px
    expect(css).toMatch(/\.direcoes\s*\{[^}]*width:\s*100%;[^}]*max-width:\s*160px/);
  });
});

// Fecho F3 (L5): o app real a 1366×768 (broadwayd): criar → θ₂, dois veículos → resultado → dois destaques, por
// veículo, energia, direções → PDF → Refazer "Igual"; `scrollWidth ≤ clientWidth`: feita na verificação final da F3
// (broadwayd), com capturas e medidas no relato.
