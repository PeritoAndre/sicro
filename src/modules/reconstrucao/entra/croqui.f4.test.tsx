// @vitest-environment happy-dom
/**
 * F4, T10 (contrato-f4, (e) e (n)): corda e flecha lidas do vestígio do croqui. O seletor da guinada lista só a
 * derrapagem e pede a medida de `medidaPedida`; a corda e a flecha que o Rust lê dos pontos são as que o Croqui
 * mostra ("Corda (C)", "Flecha (M)" do inspetor), inclusive com corda curta (n ímpar no `traceGeom`); "Ler de novo"
 * com a medida gravada, na estação certa depois de tirar ou acrescentar estação.
 */

import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { CalculoDoc, EntradaLida, EstadoOrigem, EntradaVinculada, LeituraCroqui, PedidoLeitura, PedidoSalvar, PontoPx, ProcCroqui } from "@domain/reconstrucao";

const cmd = vi.hoisted(() => ({
  listCroquis: vi.fn(),
  readCroqui: vi.fn(),
  reconstrucaoResumosBiblioteca: vi.fn(),
  reconstrucaoSalvar: vi.fn(),
  reconstrucaoListar: vi.fn(),
  reconstrucaoLerOrigem: vi.fn(),
}));
vi.mock("@core/commands", () => ({ commands: cmd }));

import { coerceCroquiDoc, makeTrace, traceGeom, traceGeomM, traceReadouts, type SicroCroquiDoc, type SicroTraceObject } from "@modules/croqui/engine";
import { botao, clicar, desmontarTudo, entradaDe as entradaDoCampo, esperar, montar } from "@modules/edicao/inspetor/testeTela";
import { comItemNovo, descricaoDaEntrada, entradaDe, medidaPedida, modeloDe, semItem, trocarItens } from "../documento";
import { ENTRA, mensagemDe, ORIGEM } from "../rotulos";
import { ESTADO_INICIAL, useReconstrucaoStore } from "../store/reconstrucaoStore";
import { fixtures } from "../testeFixtures";
import { EditorEntrada } from "./EditorEntrada";
import { medidasDoCroqui, releituraOuMotivo, type MedidaPedida } from "./leitorCroqui";
import { PainelEntradas } from "./PainelEntradas";
import { SeletorCroqui } from "./Seletores";

const WS = "/caso";
const CORDA: MedidaPedida = { tipo: "corda" };
const FLECHA: MedidaPedida = { tipo: "flecha" };

// ---------------------------------------------------------------------------------------------------------------
// O croqui de teste: um vestígio de derrapagem (o da fixture F4: 600 px de corda, flecha 24 px a 20 px/m), um de
// arrasto e um de frenagem (curvos) e uma cota.

const copiaC = fixtures.guinada().entradas.find((e) => e.chave === "c" && e.item === 0)!.procedencia as { tipo: "croqui" } & ProcCroqui;
const CROQUI_ID = copiaC.croqui_id;
const D1 = copiaC.objeto_id;

function vestigio(subtipo: "derrapagem" | "arrasto" | "frenagem", id: string, p0: PontoPx, p1: PontoPx, bend: number, escala = 20): SicroTraceObject {
  const t = makeTrace(subtipo, p0, p1, escala) as SicroTraceObject;
  t.id = id;
  t.bend = bend;
  if (subtipo === "frenagem") t.params.rodas = 2;
  return t;
}

const derrapagem = (bend = 24) => vestigio("derrapagem", D1, { x: 100, y: 300 }, { x: 700, y: 300 }, bend);
const arrasto = () => vestigio("arrasto", "a1", { x: 100, y: 500 }, { x: 500, y: 500 }, 20);
const frenagem = () => vestigio("frenagem", "f1", { x: 100, y: 700 }, { x: 600, y: 700 }, 10);
const cota = { id: "m1", layer_id: "layer_objects", kind: "measurement", p1: { x: 0, y: 0 }, p2: { x: 300, y: 400 } };

function croqui(objetos: unknown[], escala = 20): SicroCroquiDoc {
  return coerceCroquiDoc({ croqui_id: CROQUI_ID, occurrence_id: "o1", title: "Croqui do local", scale: { px_per_m: escala }, objects: objetos });
}
const todos = () => [derrapagem(), arrasto(), frenagem(), cota];
const envelope = (objetos: unknown[]) => ({ croqui: { id: CROQUI_ID }, doc: croqui(objetos) });

// ---------------------------------------------------------------------------------------------------------------
// `medida::corda_e_flecha_px` do Rust, linha a linha (só soma, produto e raiz: o mesmo f64 dos dois lados; a
// conferência com o próprio Rust sobre estes pontos está no relato do T10).

function cordaEFlechaPx(pontos: readonly PontoPx[]): [number, number] {
  const a = pontos[0]!;
  const b = pontos[pontos.length - 1]!;
  const dx = b.x - a.x;
  const dy = b.y - a.y;
  const corda = Math.sqrt(dx * dx + dy * dy);
  if (!(corda > 0) || pontos.length < 3) throw new Error("corda");
  const ux = dx / corda;
  const uy = dy / corda;
  const mx = (a.x + b.x) / 2;
  const my = (a.y + b.y) / 2;
  const aoLongo = (p: PontoPx) => (p.x - mx) * ux + (p.y - my) * uy;
  let achada: number | null = null;
  for (let i = 0; i + 1 < pontos.length; i++) {
    const s0 = aoLongo(pontos[i]!);
    const s1 = aoLongo(pontos[i + 1]!);
    if (!((s0 <= 0 && s1 > 0) || (s0 >= 0 && s1 < 0))) continue;
    if (achada != null) throw new Error("flecha");
    const t = s0 / (s0 - s1);
    const x = pontos[i]!.x + t * (pontos[i + 1]!.x - pontos[i]!.x);
    const y = pontos[i]!.y + t * (pontos[i + 1]!.y - pontos[i]!.y);
    const lado = (x - mx) * uy - (y - my) * ux;
    achada = lado < 0 ? -lado : lado;
  }
  if (achada == null || !(achada > 0)) throw new Error("flecha");
  return [corda, achada];
}

/** O que o inspetor do Croqui mostra em "Mostrar corda e flecha" (número e texto). */
function doInspetor(o: SicroTraceObject, ppm: number) {
  const linhas = new Map(traceReadouts(o, ppm).rows);
  return { corda: traceGeomM(o, ppm).chord, flecha: Math.abs(o.bend) / ppm, cordaTexto: linhas.get("Corda (C)")!, flechaTexto: linhas.get("Flecha (M)")! };
}

const texto = (v: number, casas: number) => `${v.toFixed(casas).replace(".", ",")} m`;
const leituraDe = (doc: SicroCroquiDoc, m: MedidaPedida) => medidasDoCroqui(CROQUI_ID, doc, m).find((x) => x.leitura.objeto_id === D1)!.leitura;
const n = (cPx: number) => Math.max(24, Math.min(400, Math.ceil(cPx * 4)));

describe("leitor: só a derrapagem, com a medida pedida", () => {
  const doc = croqui(todos());

  it("corda e flecha: só o vestígio de derrapagem, com a medida e o texto \"D1 · Corda\" / \"D1 · Flecha\"", () => {
    for (const [m, rot] of [[CORDA, "D1 · Corda"], [FLECHA, "D1 · Flecha"]] as const) {
      const lista = medidasDoCroqui(CROQUI_ID, doc, m);
      expect(lista.map((x) => [x.leitura.objeto_id, x.leitura.objeto_tipo, x.leitura.medida, x.leitura.marcas, x.resumo])).toEqual([[D1, "vestigio", m, null, rot]]);
    }
  });

  it("sem medida pedida, a lista de hoje: a derrapagem como traçado, ao lado do arrasto, da frenagem e da cota", () => {
    const lista = medidasDoCroqui(CROQUI_ID, doc);
    expect(lista.map((x) => [x.leitura.objeto_id, x.leitura.medida.tipo])).toEqual([
      [D1, "tracado"],
      ["a1", "tracado"],
      ["f1", "tracado"],
      ["m1", "tracado"],
    ]);
    expect(lista[0]!.resumo).toMatch(/^D1 · \d+,\d m$/);
  });

  it("os pontos são traceGeom(p0, p1, bend).pts do objeto, em px: 401 com corda de 100 px ou mais", () => {
    const l = leituraDe(doc, FLECHA);
    const g = traceGeom({ x: 100, y: 300 }, { x: 700, y: 300 }, 24);
    expect(l.pontos).toEqual(g.pts.map((p) => ({ x: p.x, y: p.y })));
    expect(l.pontos).toHaveLength(401);
    expect(l.px_por_m).toBe(20);
    expect(leituraDe(doc, CORDA).pontos).toEqual(l.pontos);
    // 99,8 px: ⌈4·99,8⌉ = 400 (par), os pontos do traceGeom
    const curta = croqui([vestigio("derrapagem", D1, { x: 0, y: 0 }, { x: 99.8, y: 0 }, 10)]);
    expect(leituraDe(curta, FLECHA).pontos).toHaveLength(401);
  });

  it("reta (flecha zero) não se oferece", () => {
    expect(medidasDoCroqui(CROQUI_ID, croqui([derrapagem(0)]), FLECHA)).toEqual([]);
    expect(medidasDoCroqui(CROQUI_ID, croqui([derrapagem(0)]), CORDA)).toEqual([]);
  });

  it("revisão: pontas iguais com flecha (laço sem corda) não se oferecem e o \"Ler de novo\" dá invalida", () => {
    const laco = croqui([vestigio("derrapagem", D1, { x: 300, y: 300 }, { x: 300, y: 300 }, 24)]);
    for (const m of [CORDA, FLECHA]) {
      expect(medidasDoCroqui(CROQUI_ID, laco, m)).toEqual([]);
      expect(releituraOuMotivo(CROQUI_ID, laco, D1, m)).toBe("invalida");
    }
    // a lista de hoje (frenagem) segue como era: o laço tem traçado
    expect(medidasDoCroqui(CROQUI_ID, laco)).toHaveLength(1);
  });
});

describe("a corda e a flecha lidas são as do Croqui (\"Mostrar corda e flecha\")", () => {
  // corda em px × escala × flecha (fração da corda) × sinal × inclinação; inclui as cordas curtas de n ímpar. Sem
  // empate exato na casa seguinte à impressa (0,375 m): aí o texto depende da regra de arredondamento (relato)
  const cordas = [6.1, 25.3, 30.1, 61.3, 99.7, 99.8, 100.3, 601.7, 1999.1];
  const escalas = [1, 2.3, 20, 87];
  const fracoes = [0.031, 0.207, 0.449];
  const casos: { o: SicroTraceObject; ppm: number; cPx: number }[] = [];
  for (const cPx of cordas)
    for (const ppm of escalas)
      for (const f of fracoes)
        for (const lado of [1, -1])
          for (const ang of [0, 37]) {
            const r = (ang * Math.PI) / 180;
            const p0 = { x: 50, y: 80 };
            const p1 = { x: 50 + cPx * Math.cos(r), y: 80 + cPx * Math.sin(r) };
            casos.push({ o: vestigio("derrapagem", D1, p0, p1, lado * f * cPx, ppm), ppm, cPx });
          }

  it(`${casos.length} vestígios: o mesmo número (10⁻¹² relativo) e o mesmo texto do inspetor`, () => {
    let impares = 0;
    for (const { o, ppm, cPx } of casos) {
      const l = leituraDe(croqui([o], ppm), FLECHA);
      const [cpx, fpx] = cordaEFlechaPx(l.pontos);
      const rust = { corda: cpx / l.px_por_m, flecha: fpx / l.px_por_m };
      const croq = doInspetor(o, ppm);
      const ctx = `C ${cPx} px, ${ppm} px/m, bend ${o.bend}`;
      expect(Math.abs(rust.corda - croq.corda) / croq.corda, ctx).toBeLessThan(1e-12);
      expect(Math.abs(rust.flecha - croq.flecha) / croq.flecha, ctx).toBeLessThan(1e-12);
      // as casas do inspetor: corda com 1, flecha com 2 (a da Reconstrução, `casas(m)`, também 2)
      expect(texto(rust.corda, 1), ctx).toBe(croq.cordaTexto);
      expect(texto(rust.flecha, 2), ctx).toBe(croq.flechaTexto);
      if (n(cPx) % 2 === 1) impares++;
    }
    expect(impares).toBeGreaterThan(0);
  });

  it("corda curta (n ímpar): sem o ponto do meio, a flecha ficaria bend/n² abaixo e o texto mudaria", () => {
    // 6,1 px a 2 px/m: n = 25; flecha 1,006 m → o Croqui mostra "1,01 m"
    const o = vestigio("derrapagem", D1, { x: 0, y: 0 }, { x: 6.1, y: 0 }, 2.012, 2);
    const croq = doInspetor(o, 2);
    expect(croq.flechaTexto).toBe("1,01 m");
    const soTraceGeom = traceGeom(o.p0, o.p1, o.bend).pts.map((p) => ({ x: p.x, y: p.y }));
    expect(soTraceGeom).toHaveLength(26);
    const errada = cordaEFlechaPx(soTraceGeom)[1] / 2;
    expect(Math.abs(croq.flecha - errada - croq.flecha / 625)).toBeLessThan(1e-12);
    expect(texto(errada, 2)).toBe("1,00 m");
    const l = leituraDe(croqui([o], 2), FLECHA);
    expect(l.pontos).toHaveLength(27);
    expect(texto(cordaEFlechaPx(l.pontos)[1] / 2, 2)).toBe("1,01 m");
    expect(texto(cordaEFlechaPx(l.pontos)[0] / 2, 1)).toBe(croq.cordaTexto);
  });
});

describe("\"Ler de novo\" no leitor: a medida gravada", () => {
  it("mesmo vestígio: a leitura com a corda ou a flecha e os pontos de agora; apagado: ausente; reta ou outro vestígio: invalida", () => {
    for (const m of [CORDA, FLECHA]) {
      const agora = croqui([derrapagem(30), arrasto()]);
      const r = releituraOuMotivo(CROQUI_ID, agora, D1, m) as LeituraCroqui;
      expect(r.medida).toEqual(m);
      expect(r.pontos).toEqual(leituraDe(agora, m).pontos);
      expect(releituraOuMotivo(CROQUI_ID, croqui([arrasto()]), D1, m)).toBe("ausente");
      expect(releituraOuMotivo(CROQUI_ID, croqui([derrapagem(0)]), D1, m)).toBe("invalida");
      const virouArrasto = { ...derrapagem(), subtype: "arrasto" };
      expect(releituraOuMotivo(CROQUI_ID, croqui([virouArrasto]), D1, m)).toBe("invalida");
    }
  });
});

// ---------------------------------------------------------------------------------------------------------------
// Tela: o editor e "O que entra" com a store de verdade (só os comandos são de mentira).

/** A leitura do Rust: o pedido vira a cópia, com o valor e o texto dados. */
function lidaDe(p: PedidoLeitura, valor: number, valorTexto: string): EntradaLida {
  if (p.tipo !== "croqui") throw new Error("só croqui");
  const { tipo: _t, leitor: _l, para: _p, ...l } = p as PedidoLeitura & { tipo: "croqui"; leitor?: string; para?: unknown };
  return {
    unidade: "m",
    distribuicao: { tipo: "fixo", valor },
    valor_texto: valorTexto,
    procedencia: { tipo: "croqui", ...(l as LeituraCroqui), croqui_titulo: "Croqui do local", tracado_m: 30.1, carimbo: "sha256:novo", lido_em: "2026-11-27T12:00:00Z" },
  };
}

let pedidos: PedidoSalvar[] = [];
const gravado = () => useReconstrucaoStore.getState().aberto!.doc;
const linhaDe = (raiz: HTMLElement, chave: string, item: number) => raiz.querySelector<HTMLElement>(`[data-chave="${chave}"][data-item="${item}"]`)!;
const icones = (el: HTMLElement) => [...el.querySelectorAll('[role="img"]')].map((i) => i.getAttribute("aria-label"));
const lerDeNovo = (raiz: HTMLElement, chave: string, item: number) => clicar(linhaDe(raiz, chave, item).querySelector<HTMLElement>(`button[aria-label="${ENTRA.lerDeNovo}"]`)!);
const opcoes = (raiz: HTMLElement) => [...raiz.querySelectorAll("li button")].map((b) => b.textContent);

function abrir(doc: CalculoDoc, origens: EstadoOrigem[] = []) {
  useReconstrucaoStore.setState({ ...ESTADO_INICIAL, aberto: { doc, origens, avisos: [] }, modelos: fixtures.modelos(), medidas: fixtures.medidas(), biblioteca: fixtures.biblioteca() });
}

beforeEach(() => {
  pedidos = [];
  cmd.listCroquis.mockReset().mockResolvedValue([{ id: CROQUI_ID, title: "Croqui do local", kind: "viario" }]);
  cmd.readCroqui.mockReset().mockResolvedValue(envelope(todos()));
  cmd.reconstrucaoResumosBiblioteca.mockReset().mockResolvedValue([]);
  cmd.reconstrucaoListar.mockReset().mockResolvedValue([]);
  cmd.reconstrucaoLerOrigem.mockReset().mockImplementation(async (_ws: string, p: PedidoLeitura) => lidaDe(p, 1.2, "1,20"));
  cmd.reconstrucaoSalvar.mockReset().mockImplementation(async (_ws: string, p: PedidoSalvar) => {
    pedidos.push(p);
    const a = useReconstrucaoStore.getState().aberto!;
    return { ...a, doc: { ...a.doc, entradas: p.entradas, ciencias: p.ciencias, config: p.config, revisao: p.revisao + 1 } };
  });
});
afterEach(() => {
  desmontarTudo();
  useReconstrucaoStore.setState(ESTADO_INICIAL);
});

const descricao = (chave: string) => descricaoDaEntrada(modeloDe(fixtures.modelos(), fixtures.guinada())!, chave)!;

describe("editor da corda e da flecha: aba \"Croqui\"", () => {
  it.each([
    ["c", CORDA, "D1 · Corda"],
    ["m", FLECHA, "D1 · Flecha"],
  ] as const)("entrada %s da estação 2: só a derrapagem, lida com a medida pedida, e o número do Rust no campo", async (chave, medida, rotulo) => {
    abrir(fixtures.guinada());
    const aplicar = vi.fn();
    const atual = entradaDe(fixtures.guinada(), chave, 1);
    const { raiz } = await montar(<EditorEntrada workspacePath={WS} descricao={descricao(chave)} atual={atual} item={1} onAplicar={aplicar} onCancelar={vi.fn()} />);
    await esperar();
    await clicar(botao(raiz, ENTRA.origem.croqui));
    expect(opcoes(raiz)).toEqual([rotulo]);
    await clicar(botao(raiz, rotulo));
    await esperar();
    const pedido = cmd.reconstrucaoLerOrigem.mock.calls[0]![1] as PedidoLeitura & { tipo: "croqui" };
    expect(pedido).toMatchObject({ tipo: "croqui", croqui_id: CROQUI_ID, objeto_id: D1, objeto_tipo: "vestigio", marcas: null, medida, px_por_m: 20 });
    expect(pedido.pontos).toEqual(traceGeom({ x: 100, y: 300 }, { x: 700, y: 300 }, 24).pts.map((p) => ({ x: p.x, y: p.y })));
    expect((entradaDoCampo(raiz, ENTRA.campo.valor) as HTMLInputElement).value).toBe("1,20");
    await clicar(botao(raiz, ENTRA.aplicar));
    const e = aplicar.mock.calls[0]![0] as EntradaVinculada;
    expect([e.chave, e.item, e.procedencia.tipo === "croqui" && e.procedencia.medida]).toEqual([chave, 1, medida]);
  });

  it("frenagem (entrada d): a lista de hoje, com a derrapagem como traçado", async () => {
    abrir(fixtures.calculo());
    const d = descricaoDaEntrada(modeloDe(fixtures.modelos(), fixtures.calculo())!, "d")!;
    const { raiz } = await montar(<EditorEntrada workspacePath={WS} descricao={d} atual={null} onAplicar={vi.fn()} onCancelar={vi.fn()} />);
    await esperar();
    await clicar(botao(raiz, ENTRA.origem.croqui));
    const lista = opcoes(raiz);
    expect(lista).toHaveLength(4);
    expect(lista[0]).toMatch(/^D1 · \d+,\d m$/);
    await clicar(botao(raiz, lista[0]!));
    expect((cmd.reconstrucaoLerOrigem.mock.calls[0]![1] as LeituraCroqui).medida).toEqual({ tipo: "tracado" });
  });

  it("croqui sem derrapagem: a corda não oferece a aba \"Croqui\"", async () => {
    cmd.readCroqui.mockResolvedValue(envelope([arrasto(), frenagem(), cota]));
    abrir(fixtures.guinada());
    const { raiz } = await montar(<EditorEntrada workspacePath={WS} descricao={descricao("c")} atual={null} item={1} onAplicar={vi.fn()} onCancelar={vi.fn()} />);
    await esperar();
    expect([...raiz.querySelector('[role="group"]')!.querySelectorAll("button")].map((b) => b.textContent)).toEqual([ENTRA.origem.informado]);
  });

  it("o seletor sozinho lê o croqui com a medida pedida e realça a escolha gravada", async () => {
    const escolher = vi.fn();
    const { raiz } = await montar(<SeletorCroqui workspacePath={WS} pedida={medidaPedida("velocidade_guinada", "m")} atual={copiaC} onEscolher={escolher} />);
    await esperar();
    const b = botao(raiz, "D1 · Flecha");
    expect(b.getAttribute("aria-pressed")).toBe("true");
    expect(opcoes(raiz)).toEqual(["D1 · Flecha"]);
  });
});

describe("\"O que entra\": estado da origem e \"Ler de novo\" por estação", () => {
  it("vestígio alterado: \"Origem alterada\" só na linha da estação dele; apagado: \"Origem não encontrada\"", async () => {
    abrir(fixtures.guinada(), [
      { chave: "c", item: 0, situacao: "desatualizada", valor_texto: "30,00" },
      { chave: "m", item: 0, situacao: "ausente", valor_texto: "" },
    ]);
    const { raiz } = await montar(<PainelEntradas workspacePath={WS} />);
    await esperar();
    expect(icones(linhaDe(raiz, "c", 0))).toContain(ORIGEM.desatualizada);
    expect(icones(linhaDe(raiz, "m", 0))).toContain(ORIGEM.ausente);
    for (const [k, i] of [["c", 1], ["m", 1]] as const) expect(icones(linhaDe(raiz, k, i))).not.toContain(ORIGEM.desatualizada);
  });

  it("\"Ler de novo\": a medida gravada, os pontos de agora, gravado na mesma estação", async () => {
    cmd.readCroqui.mockResolvedValue(envelope([derrapagem(30)]));
    cmd.reconstrucaoLerOrigem.mockImplementation(async (_ws: string, p: PedidoLeitura) => lidaDe(p, 1.5, "1,50"));
    abrir(fixtures.guinada());
    const { raiz } = await montar(<PainelEntradas workspacePath={WS} />);
    await lerDeNovo(raiz, "m", 0);
    await esperar();
    const p = cmd.reconstrucaoLerOrigem.mock.calls[0]![1] as LeituraCroqui;
    expect(p.medida).toEqual(FLECHA);
    expect(p.pontos).toEqual(traceGeom({ x: 100, y: 300 }, { x: 700, y: 300 }, 30).pts.map((q) => ({ x: q.x, y: q.y })));
    const m0 = entradaDe(gravado(), "m", 0)!;
    expect([m0.distribuicao, m0.procedencia.tipo === "croqui" && m0.procedencia.medida]).toEqual([{ ...(fixtures.guinada().entradas.find((e) => e.chave === "m" && e.item === 0)!.distribuicao as object), media: 1.5 }, FLECHA]);
    expect(entradaDe(gravado(), "c", 0)).toEqual(entradaDe(fixtures.guinada(), "c", 0));
  });

  it("vestígio que virou reta: \"Medida de origem inválida\", nada lido nem gravado", async () => {
    cmd.readCroqui.mockResolvedValue(envelope([derrapagem(0)]));
    abrir(fixtures.guinada());
    const { raiz } = await montar(<PainelEntradas workspacePath={WS} />);
    await lerDeNovo(raiz, "c", 0);
    await esperar();
    expect(icones(linhaDe(raiz, "c", 0))).toContain(mensagemDe("origem_invalida"));
    expect(cmd.reconstrucaoLerOrigem).not.toHaveBeenCalled();
    expect(pedidos).toHaveLength(0);
  });

  it("vestígio apagado: \"Origem não encontrada\" na linha, entrada como está", async () => {
    cmd.readCroqui.mockResolvedValue(envelope([arrasto()]));
    abrir(fixtures.guinada());
    const { raiz } = await montar(<PainelEntradas workspacePath={WS} />);
    await lerDeNovo(raiz, "m", 0);
    await esperar();
    expect(icones(linhaDe(raiz, "m", 0))).toContain(ORIGEM.ausente);
    expect(icones(linhaDe(raiz, "m", 1))).not.toContain(ORIGEM.ausente);
    expect(pedidos).toHaveLength(0);
  });

  /** Estação 1 informada, estação 2 lida do croqui (a fixture com as estações trocadas). */
  function docCroquiNa2(): CalculoDoc {
    const base = fixtures.guinada();
    return { ...base, entradas: base.entradas.map((e) => (e.chave === "c" || e.chave === "m" ? { ...e, item: 1 - (e.item ?? 0) } : e)) };
  }
  const modelo = () => modeloDe(fixtures.modelos(), fixtures.guinada())!;

  it("depois de tirar a estação 1, \"Ler de novo\" grava na estação que ficou com a leitura (agora a 1)", async () => {
    abrir(docCroquiNa2());
    const { raiz } = await montar(<PainelEntradas workspacePath={WS} />);
    await esperar(() => useReconstrucaoStore.getState().definirItens(WS, (m, d) => semItem(m, d, "estacao", 0)));
    await esperar();
    expect(entradaDe(gravado(), "m", 1)).toBeNull();
    await lerDeNovo(raiz, "m", 0);
    await esperar();
    const m0 = entradaDe(gravado(), "m", 0)!;
    expect(m0.procedencia.tipo === "croqui" && m0.procedencia.carimbo).toBe("sha256:novo");
    expect(entradaDe(gravado(), "c", 0)).toEqual({ ...entradaDe(docCroquiNa2(), "c", 1)!, item: 0 });
    expect(gravado().entradas.every((e) => (e.item ?? 0) < 1 || !["c", "m"].includes(e.chave))).toBe(true);
  });

  it("depois de acrescentar estação, \"Ler de novo\" grava na estação 2 e a nova fica vazia", async () => {
    abrir(docCroquiNa2());
    const { raiz } = await montar(<PainelEntradas workspacePath={WS} />);
    await esperar(() => useReconstrucaoStore.getState().definirItens(WS, (m, d) => comItemNovo(m, d, "estacao", 0)));
    await esperar();
    await lerDeNovo(raiz, "c", 1);
    await esperar();
    const c1 = entradaDe(gravado(), "c", 1)!;
    expect(c1.procedencia.tipo === "croqui" && [c1.procedencia.medida, c1.procedencia.carimbo]).toEqual([CORDA, "sha256:novo"]);
    expect(entradaDe(gravado(), "c", 2)).toBeNull();
    expect(entradaDe(gravado(), "c", 0)).toEqual(entradaDe(docCroquiNa2(), "c", 0));
  });

  it("estação tirada enquanto o croqui é lido: a leitura não grava na estação que ficou com o número", async () => {
    let chegou!: () => void;
    cmd.readCroqui.mockImplementation(() => new Promise((r) => (chegou = () => r(envelope([derrapagem(30)])))));
    abrir(docCroquiNa2());
    const { raiz } = await montar(<PainelEntradas workspacePath={WS} />);
    await lerDeNovo(raiz, "m", 1);
    // a estação 1 sai: a do croqui passa a ser a 1, e o item 1 deixa de existir
    await esperar(() => useReconstrucaoStore.getState().definirItens(WS, (m, d) => semItem(m, d, "estacao", 0)));
    const depois = gravado();
    await esperar(() => chegou());
    await esperar();
    expect(gravado().entradas).toEqual(depois.entradas);
    expect(pedidos).toHaveLength(1);
    expect(modelo().grupos[0]!.chave).toBe("estacao");
  });

  it("estações trocadas enquanto o croqui é lido, vestígio apagado: \"Origem não encontrada\" não vai para a estação que ficou com o número", async () => {
    let chegou!: () => void;
    // a estação 1 lida de outra derrapagem (D2), que continua no croqui; a D1 (estação 2) foi apagada
    const d2 = vestigio("derrapagem", "d2", { x: 100, y: 900 }, { x: 500, y: 900 }, 16);
    cmd.readCroqui.mockImplementation(() => new Promise((r) => (chegou = () => r(envelope([d2])))));
    const base = docCroquiNa2();
    const doD2 = (e: EntradaVinculada) =>
      (e.chave === "c" || e.chave === "m") && e.item === 0 ? { ...e, procedencia: { ...copiaC, objeto_id: "d2", objeto_rotulo: "D2", medida: e.chave === "c" ? CORDA : FLECHA } } : e;
    abrir({ ...base, entradas: base.entradas.map(doD2) });
    const { raiz } = await montar(<PainelEntradas workspacePath={WS} />);
    await lerDeNovo(raiz, "m", 1);
    await esperar(() => useReconstrucaoStore.getState().definirItens(WS, (m, d) => trocarItens(m, d, "estacao", 0, 1)));
    await esperar(() => chegou());
    await esperar();
    // a estação 2 agora é a da D2, que existe: nada de "não encontrada" nela; a 1 (D1) fica sem marca até ler de novo
    const m1 = entradaDe(gravado(), "m", 1)!;
    expect(m1.procedencia.tipo === "croqui" && m1.procedencia.objeto_id).toBe("d2");
    expect(icones(linhaDe(raiz, "m", 1))).not.toContain(ORIGEM.ausente);
  });
});
