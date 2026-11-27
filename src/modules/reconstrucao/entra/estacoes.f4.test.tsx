// @vitest-environment happy-dom
/**
 * F4, T9 (contrato-f4, (j) e (n) T9): "O que entra" da guinada sem o croqui. O grupo `estacao` em blocos "Estação k"
 * (a 1: "Estação 1 · início da marca") com as ações de `ESTACOES`, sem tipo; tirar e acrescentar no começo, no meio e
 * no fim renumeram certo; o lado da superelevação ao lado do valor, pelo sinal do centro (% e grau), só nessa linha
 * e só na guinada e na curva; a flecha abre o informado em cm; nada na tela fora dos rótulos; nada rola na
 * horizontal a 370 px.
 */

import { readFileSync } from "node:fs";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { CalculoAberto, CalculoDoc, DescricaoModelo, Distribuicao, EntradaVinculada, Unidade } from "@domain/reconstrucao";

const cmd = vi.hoisted(() => ({ listCroquis: vi.fn(), readCroqui: vi.fn(), reconstrucaoResumosBiblioteca: vi.fn() }));
vi.mock("@core/commands", () => ({ commands: cmd }));

import { botao, clicar, desmontarTudo, esperar, montar, textosVisiveis } from "@modules/edicao/inspetor/testeTela";
import { comItemNovo, modeloDe, semItem, trocarItens, type MudancaDeItens } from "../documento";
import * as ROTULOS from "../rotulos";
import { ENTRA, ESTACOES, GUINADA, TRECHOS, UNIDADE } from "../rotulos";
import { ESTADO_INICIAL, useReconstrucaoStore } from "../store/reconstrucaoStore";
import { fixtures } from "../testeFixtures";
import { SEM_UNIDADE } from "./CampoDistribuicao";
import { PainelEntradas } from "./PainelEntradas";
import { sinalDaSuperelevacao } from "./Superelevacao";

const WS = "/caso";
const G = "estacao";
const modelo = (): DescricaoModelo => modeloDe(fixtures.modelos(), fixtures.guinada())!;
type Mudar = (m: DescricaoModelo, d: CalculoDoc) => MudancaDeItens;

const informado = (chave: string, item: number, valor: number, unidade: Unidade = "m"): EntradaVinculada => ({
  chave,
  item,
  unidade,
  distribuicao: { tipo: "fixo", valor },
  procedencia: { tipo: "informado", fonte: "trena" },
});

/** A guinada sem resultado com as estações dadas (corda em m, flecha em cm): os valores aparecem como digitados. */
function guinadaCom(estacoes: [number, number][], e: Distribuicao = { tipo: "fixo", valor: 4 }, ue: Unidade = "rampa_pct"): CalculoDoc {
  const doc = fixtures.guinada();
  const fora = doc.entradas.filter((x) => x.chave !== "c" && x.chave !== "m" && x.chave !== "e");
  return {
    ...doc,
    estado: "incompleto",
    resultado: null,
    problemas: [],
    entradas: [
      ...fora,
      { chave: "e", item: 0, unidade: ue, distribuicao: e, procedencia: { tipo: "informado", fonte: "nível" } },
      ...estacoes.flatMap(([c, m], k) => [informado("c", k, c), informado("m", k, m, "cm")]),
    ],
  };
}

function preparar(doc: CalculoDoc, extra: Partial<CalculoAberto> = {}) {
  const mudancas: Mudar[] = [];
  const definirItens = vi.fn(async (_ws: string, mudar: Mudar) => {
    mudancas.push(mudar);
    const atual = useReconstrucaoStore.getState().aberto!;
    const m = modeloDe(fixtures.modelos(), atual.doc)!;
    useReconstrucaoStore.setState({ aberto: { ...atual, doc: { ...atual.doc, ...mudar(m, atual.doc) } } });
  });
  useReconstrucaoStore.setState({
    aberto: { doc, origens: [], avisos: [], ...extra },
    modelos: fixtures.modelos(),
    medidas: fixtures.medidas(),
    biblioteca: fixtures.biblioteca(),
    definirItens,
    definirEntrada: vi.fn(async () => {}),
    lerOrigem: vi.fn(async () => fixtures.lidas()[0]!),
  });
  return { definirItens, mudancas };
}

const itens = (raiz: HTMLElement) => [...raiz.querySelectorAll<HTMLElement>("[data-item-grupo]")];
const titulos = (raiz: HTMLElement) => itens(raiz).map((t) => t.querySelector("h4")!.textContent);
const cabecalho = (raiz: HTMLElement, k: number) => raiz.querySelector<HTMLElement>(`[data-item-grupo="${k}"]`)!.firstElementChild as HTMLElement;
const acao = (raiz: HTMLElement, k: number, rotulo: string) => cabecalho(raiz, k).querySelector<HTMLButtonElement>(`button[aria-label="${rotulo}"]`)!;
const linha = (raiz: ParentNode, chave: string, item?: number) =>
  raiz.querySelector<HTMLElement>(item == null ? `[data-chave="${chave}"]:not([data-item])` : `[data-chave="${chave}"][data-item="${item}"]`)!;
const valor = (raiz: ParentNode, chave: string, item?: number) => linha(raiz, chave, item).querySelector("[data-dado]")!.textContent;
/** As cordas na tela, na ordem dos blocos (o valor da linha `c` de cada estação). */
const cordas = (raiz: HTMLElement) => itens(raiz).map((t) => t.querySelector('[data-chave="c"] [data-dado]')?.textContent ?? ENTRA.escolher);
/** As cordas gravadas no documento da store, por item. */
const cordasGravadas = () =>
  Object.fromEntries(
    useReconstrucaoStore
      .getState()
      .aberto!.doc.entradas.filter((e) => e.chave === "c")
      .map((e) => [e.item ?? 0, e.distribuicao.tipo === "fixo" ? e.distribuicao.valor : null]),
  );
const dialogo = () => document.body.querySelector<HTMLElement>('[role="dialog"]');
const lado = (raiz: ParentNode) => raiz.querySelector<HTMLElement>("[data-superelevacao]");

beforeEach(() => cmd.listCroquis.mockReset().mockResolvedValue([]));
afterEach(() => {
  desmontarTudo();
  useReconstrucaoStore.setState(ESTADO_INICIAL);
});

describe("estações em blocos", () => {
  it("'Estação 1 · início da marca' e 'Estação 2', com Corda e Flecha; μ, Superelevação e Gravidade fora do grupo", async () => {
    preparar(fixtures.guinada());
    const { raiz } = await montar(<PainelEntradas workspacePath={WS} />);
    expect(titulos(raiz)).toEqual([`Estação 1 · ${ESTACOES.inicio}`, "Estação 2"]);
    const grupo = raiz.querySelector<HTMLElement>(`[data-grupo="${G}"]`)!;
    expect(grupo.hasAttribute("data-fixo")).toBe(false);
    const ordem = [...raiz.querySelectorAll<HTMLElement>("[data-grupo], [data-chave]")].map((e) =>
      e.hasAttribute("data-grupo") ? "grupo" : `${e.getAttribute("data-chave")}${e.getAttribute("data-item") ?? ""}`,
    );
    const fora = modelo()
      .entradas.filter((d) => !d.grupo)
      .map((d) => d.chave);
    expect(ordem.filter((x) => x !== "grupo")).toEqual(expect.arrayContaining([...fora, "c0", "m0", "c1", "m1"]));
    expect(itens(raiz).map((t) => [...t.querySelectorAll("[data-chave]")].map((l) => l.querySelector("span")!.textContent))).toEqual([
      ["Corda", "Flecha"],
      ["Corda", "Flecha"],
    ]);
    for (const c of fora) expect(grupo.contains(linha(raiz, c))).toBe(false);
    // ações com os rótulos das estações; sem seletor de tipo
    for (let k = 0; k < 2; k++) {
      expect([ESTACOES.subir, ESTACOES.descer, ESTACOES.tirar].map((r) => acao(raiz, k, r) != null)).toEqual([true, true, true]);
      expect(cabecalho(raiz, k).querySelector(`[aria-label="${TRECHOS.tipo}"]`)).toBeNull();
    }
    // um tipo só: o botão acrescenta direto, não abre menu
    expect([botao(raiz, ESTACOES.acrescentar).getAttribute("aria-haspopup"), botao(raiz, ESTACOES.acrescentar).getAttribute("aria-expanded")]).toEqual([null, null]);
    expect(raiz.textContent).not.toContain(TRECHOS.acrescentar);
    expect(raiz.querySelector(`[aria-label="${TRECHOS.tirar}"]`)).toBeNull();
  });

  it("os trechos seguem com TRECHOS e sem o 'início'", async () => {
    preparar(fixtures.trechos());
    const { raiz } = await montar(<PainelEntradas workspacePath={WS} />);
    expect(titulos(raiz)).toEqual(["Trecho 1", "Trecho 2"]);
    expect(raiz.textContent).not.toContain(ESTACOES.inicio);
    expect(botao(raiz, TRECHOS.acrescentar)).not.toBeNull();
    expect(raiz.querySelector(`[aria-label="${ESTACOES.tirar}"]`)).toBeNull();
  });

  it("os veículos do momentum seguem 'Veículo 1' e 'Veículo 2'", async () => {
    preparar(fixtures.abertoMomentum().doc);
    const { raiz } = await montar(<PainelEntradas workspacePath={WS} />);
    expect(titulos(raiz)).toEqual(["Veículo 1", "Veículo 2"]);
  });
});

describe("tirar e acrescentar estação: o item certo e a numeração", () => {
  const TRES: [number, number][] = [
    [30, 120],
    [20, 60],
    [15, 45],
  ];

  for (const [k, sobram] of [
    [0, ["20 m", "15 m"]],
    [1, ["30 m", "15 m"]],
    [2, ["30 m", "20 m"]],
  ] as const) {
    it(`tirar a estação ${k + 1} de três: confirmação "Tirar estação?", grava semItem(${k}); ficam ${sobram.join(", ")}`, async () => {
      const doc = guinadaCom(TRES);
      const { mudancas } = preparar(doc);
      const { raiz } = await montar(<PainelEntradas workspacePath={WS} />);
      expect(cordas(raiz)).toEqual(["30 m", "20 m", "15 m"]);
      await clicar(acao(raiz, k, ESTACOES.tirar));
      expect(dialogo()?.getAttribute("aria-label")).toBe(ESTACOES.tirarTitulo);
      const titulo = k === 0 ? `Estação 1 · ${ESTACOES.inicio}` : `Estação ${k + 1}`;
      expect(textosVisiveis(dialogo()!)).toEqual([ESTACOES.tirarTitulo, titulo, ESTACOES.cancelar, ESTACOES.tirarConfirma]);
      await clicar(botao(dialogo()!, ESTACOES.tirarConfirma));
      await esperar();
      expect(mudancas).toHaveLength(1);
      expect(mudancas[0]!(modelo(), doc)).toEqual(semItem(modelo(), doc, G, k));
      expect(cordas(raiz)).toEqual(sobram);
      expect(titulos(raiz)).toEqual([`Estação 1 · ${ESTACOES.inicio}`, "Estação 2"]);
      // a flecha anda junto com a corda do mesmo item
      const flechas = TRES.filter((_, j) => j !== k).map(([, m]) => `${m} cm`);
      expect([valor(raiz, "m", 0), valor(raiz, "m", 1)]).toEqual(flechas);
      // o foco vai para o título do item que ficou no lugar (ou o último)
      expect(document.activeElement).toBe(itens(raiz)[Math.min(k, 1)]!.querySelector("h4"));
    });
  }

  it("acrescentar no fim (sem menu, nada a gravar: corda e flecha sem padrão), subir para o meio e para o começo, tirar do começo", async () => {
    const doc = guinadaCom(TRES.slice(0, 2));
    const { mudancas } = preparar(doc);
    const { raiz } = await montar(<PainelEntradas workspacePath={WS} />);
    await clicar(botao(raiz, ESTACOES.acrescentar));
    await esperar();
    expect(raiz.querySelector('[role="menu"]')).toBeNull();
    expect(comItemNovo(modelo(), doc, G, 0).entradas).toHaveLength(doc.entradas.length);
    expect(mudancas).toHaveLength(0);
    expect(titulos(raiz)).toEqual([`Estação 1 · ${ESTACOES.inicio}`, "Estação 2", "Estação 3"]);
    expect(cordas(raiz)).toEqual(["30 m", "20 m", ENTRA.escolher]);
    expect(document.activeElement).toBe(itens(raiz)[2]!.querySelector("h4"));
    expect([ESTACOES.subir, ESTACOES.descer, ESTACOES.tirar].map((r) => acao(raiz, 2, r).disabled)).toEqual([false, true, false]);
    // subir: meio (a 2 vai para o lugar 3; o lugar 2 fica sem entradas, que o documento representa)
    await clicar(acao(raiz, 2, ESTACOES.subir));
    await esperar();
    expect(mudancas).toHaveLength(1);
    expect(cordasGravadas()).toEqual({ 0: 30, 2: 20 });
    expect(cordas(raiz)).toEqual(["30 m", ENTRA.escolher, "20 m"]);
    expect(document.activeElement).toBe(acao(raiz, 1, ESTACOES.subir));
    // subir: começo (a vazia vira a estação 1, a do início da marca)
    const antes = useReconstrucaoStore.getState().aberto!.doc;
    await clicar(acao(raiz, 1, ESTACOES.subir));
    await esperar();
    expect(mudancas[1]!(modelo(), antes)).toEqual(trocarItens(modelo(), antes, G, 1, 0));
    expect(cordas(raiz)).toEqual([ENTRA.escolher, "30 m", "20 m"]);
    expect(titulos(raiz)).toEqual([`Estação 1 · ${ESTACOES.inicio}`, "Estação 2", "Estação 3"]);
    // Subir desligado na 1ª: o foco passa ao título
    expect(acao(raiz, 0, ESTACOES.subir).disabled).toBe(true);
    expect(document.activeElement).toBe(itens(raiz)[0]!.querySelector("h4"));
    // a vazia sai sem confirmação, do começo
    const antes2 = useReconstrucaoStore.getState().aberto!.doc;
    await clicar(acao(raiz, 0, ESTACOES.tirar));
    await esperar();
    expect(dialogo()).toBeNull();
    expect(mudancas[2]!(modelo(), antes2)).toEqual(semItem(modelo(), antes2, G, 0));
    expect(cordas(raiz)).toEqual(["30 m", "20 m"]);
    expect(cordasGravadas()).toEqual({ 0: 30, 1: 20 });
  });

  it("vazia no fim: descer a última para ela, tirar a vazia (só na tela), tirar uma do meio com a vazia atrás", async () => {
    const doc = guinadaCom(TRES);
    const { mudancas } = preparar(doc);
    const { raiz } = await montar(<PainelEntradas workspacePath={WS} />);
    await clicar(botao(raiz, ESTACOES.acrescentar));
    await esperar();
    expect(cordas(raiz)).toEqual(["30 m", "20 m", "15 m", ENTRA.escolher]);
    // tirar a vazia do fim: nada grava
    await clicar(acao(raiz, 3, ESTACOES.tirar));
    await esperar();
    expect([mudancas.length, dialogo(), cordas(raiz)]).toEqual([0, null, ["30 m", "20 m", "15 m"]]);
    expect(document.activeElement).toBe(itens(raiz)[2]!.querySelector("h4"));
    // de novo; descer a 3 para o lugar da vazia
    await clicar(botao(raiz, ESTACOES.acrescentar));
    await esperar();
    await clicar(acao(raiz, 2, ESTACOES.descer));
    await esperar();
    expect(cordasGravadas()).toEqual({ 0: 30, 1: 20, 3: 15 });
    expect(cordas(raiz)).toEqual(["30 m", "20 m", ENTRA.escolher, "15 m"]);
    // tirar a 2 (do meio, com valor): confirmação; a vazia anda junto e o total cai a 3
    await clicar(acao(raiz, 1, ESTACOES.tirar));
    await clicar(botao(dialogo()!, ESTACOES.tirarConfirma));
    await esperar();
    expect(cordasGravadas()).toEqual({ 0: 30, 2: 15 });
    expect(cordas(raiz)).toEqual(["30 m", ENTRA.escolher, "15 m"]);
    expect(titulos(raiz)).toEqual([`Estação 1 · ${ESTACOES.inicio}`, "Estação 2", "Estação 3"]);
  });

  it("uma estação gravada e uma vazia no fim: tirar a 1 deixa a vazia (o mínimo é 1)", async () => {
    preparar(guinadaCom([[20, 50]]));
    const { raiz } = await montar(<PainelEntradas workspacePath={WS} />);
    await clicar(botao(raiz, ESTACOES.acrescentar));
    await esperar();
    expect(acao(raiz, 0, ESTACOES.tirar).disabled).toBe(false);
    await clicar(acao(raiz, 0, ESTACOES.tirar));
    await clicar(botao(dialogo()!, ESTACOES.tirarConfirma));
    await esperar();
    expect(cordasGravadas()).toEqual({});
    expect([cordas(raiz), acao(raiz, 0, ESTACOES.tirar).disabled]).toEqual([[ENTRA.escolher], true]);
  });

  it("revisão: duas vazias seguidas, só a flecha da 3, tirar a 2 (vazia do meio); reabrir com vazia no fim", async () => {
    const { mudancas } = preparar(guinadaCom([[20, 50]]));
    const { raiz } = await montar(<PainelEntradas workspacePath={WS} />);
    await clicar(botao(raiz, ESTACOES.acrescentar));
    await esperar();
    await clicar(botao(raiz, ESTACOES.acrescentar));
    await esperar();
    expect([titulos(raiz), mudancas.length]).toEqual([[`Estação 1 · ${ESTACOES.inicio}`, "Estação 2", "Estação 3"], 0]);
    // a flecha da estação 3 gravada (como o editor grava: item 2)
    const a = useReconstrucaoStore.getState().aberto!;
    await esperar(() => useReconstrucaoStore.setState({ aberto: { ...a, doc: { ...a.doc, entradas: [...a.doc.entradas, informado("m", 2, 40, "cm")] } } }));
    expect([valor(raiz, "m", 2), cordas(raiz)]).toEqual(["40 cm", ["20 m", ENTRA.escolher, ENTRA.escolher]]);
    // a 2 está vazia: sai sem confirmação e a flecha da 3 vira a da 2, na tela e no documento
    await clicar(acao(raiz, 1, ESTACOES.tirar));
    await esperar();
    expect(dialogo()).toBeNull();
    const flechas = useReconstrucaoStore.getState().aberto!.doc.entradas.filter((e) => e.chave === "m").map((e) => [e.item, e.distribuicao]);
    expect(flechas).toEqual([
      [0, { tipo: "fixo", valor: 50 }],
      [1, { tipo: "fixo", valor: 40 }],
    ]);
    expect([titulos(raiz), valor(raiz, "m", 1)]).toEqual([[`Estação 1 · ${ESTACOES.inicio}`, "Estação 2"], "40 cm"]);
    // vazia no fim e reabrir: a vazia não foi gravada; o número das gravadas não muda
    await clicar(botao(raiz, ESTACOES.acrescentar));
    await esperar();
    expect(itens(raiz)).toHaveLength(3);
    desmontarTudo();
    const r2 = await montar(<PainelEntradas workspacePath={WS} />);
    expect([titulos(r2.raiz), valor(r2.raiz, "m", 1)]).toEqual([[`Estação 1 · ${ESTACOES.inicio}`, "Estação 2"], "40 cm"]);
  });

  it("outro cálculo aberto: a vazia do fim não passa para ele", async () => {
    preparar(guinadaCom(TRES.slice(0, 2)));
    const { raiz } = await montar(<PainelEntradas workspacePath={WS} />);
    await clicar(botao(raiz, ESTACOES.acrescentar));
    await esperar();
    expect(itens(raiz)).toHaveLength(3);
    await esperar(() => useReconstrucaoStore.setState({ aberto: { doc: { ...guinadaCom(TRES.slice(0, 2)), id: "outro" }, origens: [], avisos: [] } }));
    expect(itens(raiz)).toHaveLength(2);
  });

  it("teto de 6: 'Acrescentar estação' desliga; com uma estação, Tirar desliga", async () => {
    preparar(guinadaCom([1, 2, 3, 4, 5, 6].map((k) => [10 + k, 30 + k])));
    const t6 = await montar(<PainelEntradas workspacePath={WS} />);
    expect([itens(t6.raiz).length, botao(t6.raiz, ESTACOES.acrescentar).disabled]).toEqual([6, true]);
    expect(titulos(t6.raiz)).toEqual([`Estação 1 · ${ESTACOES.inicio}`, "Estação 2", "Estação 3", "Estação 4", "Estação 5", "Estação 6"]);
    desmontarTudo();
    const { definirItens } = preparar(guinadaCom([[20, 50]]));
    const t1 = await montar(<PainelEntradas workspacePath={WS} />);
    expect([ESTACOES.subir, ESTACOES.descer, ESTACOES.tirar].map((r) => acao(t1.raiz, 0, r).disabled)).toEqual([true, true, true]);
    await clicar(acao(t1.raiz, 0, ESTACOES.tirar));
    expect([dialogo(), definirItens.mock.calls.length]).toEqual([null, 0]);
  });
});

describe("superelevação: o lado pelo sinal", () => {
  const casos: [string, Distribuicao, Unidade, "dentro" | "fora" | null][] = [
    ["+4 %", { tipo: "fixo", valor: 4 }, "rampa_pct", "dentro"],
    ["−4 %", { tipo: "fixo", valor: -4 }, "rampa_pct", "fora"],
    ["0 %", { tipo: "fixo", valor: 0 }, "rampa_pct", null],
    ["+4°", { tipo: "fixo", valor: 4 }, "grau", "dentro"],
    ["−4°", { tipo: "fixo", valor: -4 }, "grau", "fora"],
    ["0°", { tipo: "fixo", valor: 0 }, "grau", null],
    ["± média −2", { tipo: "normal", media: -2, desvio: 0.5 }, "rampa_pct", "fora"],
    ["mais provável +3", { tipo: "triangular", min: -1, moda: 3, max: 5 }, "rampa_pct", "dentro"],
    ["faixa 2 a 6", { tipo: "uniforme", min: 2, max: 6 }, "rampa_pct", "dentro"],
    ["faixa −6 a −2", { tipo: "uniforme", min: -6, max: -2 }, "grau", "fora"],
    // revisão: o lado é o do central que o Rust imprime (meio da faixa; (mín + moda + máx)/3), não o dos limites nem a moda
    ["faixa −1 a 3", { tipo: "uniforme", min: -1, max: 3 }, "rampa_pct", "dentro"],
    ["faixa −3 a 1", { tipo: "uniforme", min: -3, max: 1 }, "grau", "fora"],
    ["faixa −2 a 2", { tipo: "uniforme", min: -2, max: 2 }, "rampa_pct", null],
    ["triangular −5, 0,5, 1 (central −1,2)", { tipo: "triangular", min: -5, moda: 0.5, max: 1 }, "rampa_pct", "fora"],
  ];
  for (const [nome, d, u, esperado] of casos) {
    it(`${nome} → ${esperado ?? "nada"}`, async () => {
      preparar(guinadaCom([[20, 50]], d, u));
      const { raiz } = await montar(<PainelEntradas workspacePath={WS} />);
      const l = lado(linha(raiz, "e"));
      if (!esperado) {
        expect(l).toBeNull();
        return;
      }
      expect(l!.getAttribute("data-superelevacao")).toBe(esperado);
      const nomeIcone = esperado === "dentro" ? GUINADA.paraDentro : GUINADA.paraFora;
      const icone = l!.querySelector('[role="img"]')!;
      expect([icone.getAttribute("aria-label"), icone.getAttribute("title")]).toEqual([nomeIcone, nomeIcone]);
      expect(textosVisiveis(l!)).toEqual([esperado === "dentro" ? GUINADA.dentro : GUINADA.fora]);
      // ao lado do valor, na mesma célula, antes dele
      const v = linha(raiz, "e").querySelector("[data-dado]")!;
      expect(v.parentElement).toBe(l!.parentElement);
      expect(l!.nextElementSibling).toBe(v);
      // o desenho: o centro (⊙) na ponta baixa da pista (dentro) ou na alta (fora)
      const svg = icone.querySelector("svg")!;
      const centro = Number(svg.querySelector("circle")!.getAttribute("cy"));
      const pista = /M8 (\d+) L20 (\d+)/.exec(svg.querySelector("path")!.getAttribute("d")!)!;
      const [perto, longe] = [Number(pista[1]), Number(pista[2])];
      expect(centro).toBe(perto);
      // y da tela para baixo: dentro, a ponta do centro é a mais baixa (y maior)
      expect(esperado === "dentro" ? perto > longe : perto < longe).toBe(true);
    });
  }

  it("o sinal: +, −, 0, vazio e encadeada", () => {
    expect(sinalDaSuperelevacao({ tipo: "fixo", valor: 0.001 })).toBe(1);
    expect(sinalDaSuperelevacao({ tipo: "fixo", valor: -0.001 })).toBe(-1);
    expect(sinalDaSuperelevacao({ tipo: "fixo", valor: Number.NaN })).toBe(0);
    expect(sinalDaSuperelevacao({ tipo: "normal", media: 0, desvio: 1 })).toBe(0);
    expect(sinalDaSuperelevacao({ tipo: "encadeada" })).toBe(0);
    expect(sinalDaSuperelevacao(null)).toBe(0);
  });

  it("na fixture (± 4 %, com resultado): 'para dentro' ao lado de '4,00 %'; segue à vista com o editor aberto", async () => {
    preparar(fixtures.guinada());
    const { raiz } = await montar(<PainelEntradas workspacePath={WS} />);
    expect(lado(linha(raiz, "e"))!.getAttribute("data-superelevacao")).toBe("dentro");
    expect(valor(raiz, "e")).toBe("4,00 %");
    await clicar(linha(raiz, "e").querySelector("button")!);
    await esperar();
    expect(linha(raiz, "e").querySelector("button")!.getAttribute("aria-expanded")).toBe("true");
    expect(lado(linha(raiz, "e"))!.getAttribute("data-superelevacao")).toBe("dentro");
  });

  it("com resultado, o lado é o do central do Rust, o número da linha (normal truncada: média +0,2, central −1,3)", async () => {
    const doc = fixtures.guinada();
    const e = { tipo: "normal" as const, media: 0.2, desvio: 3, min: -10, max: 1 };
    const res = doc.resultado!;
    const cenarios = res.cenarios.map((c, i) =>
      i === 0 ? { ...c, entradas: c.entradas.map((x) => (x.chave === "e" ? { ...x, central: { v: -1.3, t: "−1,3" } } : x)) } : c,
    );
    preparar({ ...doc, entradas: doc.entradas.map((x) => (x.chave === "e" ? { ...x, distribuicao: e } : x)), resultado: { ...res, cenarios } });
    const { raiz } = await montar(<PainelEntradas workspacePath={WS} />);
    expect(valor(raiz, "e")).toBe("−1,3 %");
    expect(lado(linha(raiz, "e"))!.getAttribute("data-superelevacao")).toBe("fora");
  });

  it("padrão (0 %): nada", async () => {
    const doc = guinadaCom([[20, 50]]);
    doc.entradas = doc.entradas.map((e) => (e.chave === "e" ? { ...e, distribuicao: { tipo: "fixo", valor: 0 }, procedencia: { tipo: "padrao" } } : e));
    preparar(doc);
    const { raiz } = await montar(<PainelEntradas workspacePath={WS} />);
    expect(lado(raiz)).toBeNull();
  });

  it("nenhum lado nas outras entradas nem nos outros modelos (inclinação da via negativa nos trechos); na curva, sim", async () => {
    preparar(guinadaCom([[20, 50]], { tipo: "fixo", valor: -3 }));
    const g = await montar(<PainelEntradas workspacePath={WS} />);
    expect([...g.raiz.querySelectorAll("[data-superelevacao]")].map((x) => x.closest("[data-chave]")!.getAttribute("data-chave"))).toEqual(["e"]);
    desmontarTudo();
    const outros: CalculoDoc[] = [fixtures.calculo(), fixtures.trechos(), fixtures.evitabilidade(), fixtures.momentum()];
    for (const doc of outros) {
      // toda inclinação vira negativa e positiva: nenhuma das duas mostra lado
      for (const v of [-4, 4]) {
        const d = { ...doc, entradas: doc.entradas.map((e) => (e.chave === "theta" ? { ...e, distribuicao: { tipo: "fixo" as const, valor: v } } : e)) };
        preparar(d);
        const t = await montar(<PainelEntradas workspacePath={WS} />);
        expect([doc.modelo_id, t.raiz.querySelector("[data-chave]") != null, lado(t.raiz)]).toEqual([doc.modelo_id, true, null]);
        desmontarTudo();
      }
    }
    // a curva tem a mesma pista: o lado aparece na linha `e`
    const curva: CalculoDoc = {
      ...guinadaCom([], { tipo: "fixo", valor: -4 }),
      modelo_id: "velocidade_critica_curva",
      modelo_versao: 1,
    };
    curva.entradas = curva.entradas.filter((e) => e.chave !== "c" && e.chave !== "m");
    preparar(curva);
    const c = await montar(<PainelEntradas workspacePath={WS} />);
    expect(lado(linha(c.raiz, "e"))!.getAttribute("data-superelevacao")).toBe("fora");
  });
});

describe("flecha", () => {
  it("o informado de uma flecha nova abre em cm, com cm e m; a corda, só m", async () => {
    preparar(guinadaCom([[20, 50]]));
    const { raiz } = await montar(<PainelEntradas workspacePath={WS} />);
    await clicar(botao(raiz, ESTACOES.acrescentar));
    await esperar();
    for (const [chave, unidades] of [
      ["m", ["cm", "m"]],
      ["c", ["m"]],
    ] as const) {
      await clicar(linha(raiz, chave, 1).querySelector("button")!);
      await esperar();
      const li = linha(raiz, chave, 1).parentElement!;
      const informar = [...li.querySelectorAll("button")].find((b) => b.textContent === ENTRA.origem.informado)!;
      await clicar(informar);
      await esperar();
      const sel = li.querySelector<HTMLSelectElement>("select");
      if (unidades.length > 1) {
        expect([...sel!.options].map((o) => o.textContent)).toEqual(unidades.map((u) => UNIDADE[u]));
        expect(sel!.value).toBe("cm");
      } else {
        // uma unidade só: sem seletor, o símbolo ao lado do campo
        expect(sel?.options.length ?? 1).toBe(1);
        expect(li.textContent).toContain(UNIDADE.m);
      }
      await clicar(linha(raiz, chave, 1).querySelector("button")!);
      await esperar();
    }
  });
});

describe("rótulos e layout", () => {
  it("só rótulos do contrato (e os números e o detalhe como dado)", async () => {
    preparar(fixtures.guinada());
    const { raiz } = await montar(<PainelEntradas workspacePath={WS} />);
    const conhecidos = new Set<string>();
    const juntar = (o: unknown) => {
      if (typeof o === "string") conhecidos.add(o);
      else if (o && typeof o === "object") for (const v of Object.values(o)) juntar(v);
    };
    juntar(ROTULOS);
    for (const m of fixtures.modelos()) {
      conhecidos.add(m.titulo);
      for (const d of m.entradas) conhecidos.add(d.rotulo);
      for (const g of m.grupos) conhecidos.add(g.rotulo);
    }
    conhecidos.add(SEM_UNIDADE);
    const estranhos = textosVisiveis(raiz).filter((t) => !conhecidos.has(t) && !/^Estação \d( · início da marca)?$/.test(t) && !/^[\d,.\s−–a-z%°/²]*$/i.test(t));
    expect(estranhos).toEqual([]);
    expect(raiz.querySelector("[placeholder]")).toBeNull();
  });

  // O happy-dom não faz layout: a largura sai do CSS declarado e dos rótulos (0,62 em por caractere, acima do Inter
  // seminegrito). A medida real (Brave sem tela) está em adendos/f4/T9-medida.
  it("a 370 px: o cabeçalho da estação 1 e a linha da superelevação cabem; o CSS novo não rola nem sai do fluxo", () => {
    const css = readFileSync(join(process.cwd(), "src/modules/reconstrucao/entra/Superelevacao.module.css"), "utf8").replace(/\/\*[\s\S]*?\*\//g, "");
    expect(css).not.toMatch(/position\s*:|overflow|max-height|(?<![-\w])width\s*:\s*\d/);
    expect(css).toMatch(/\.sentido\s*\{[^}]*white-space:\s*nowrap/);
    const EM = 0.62;
    const COLUNA = 370 - 2; // borda do painel
    // cabeçalho: padding 15 + 10, título 12,5 px, gap 8, três botões de 26 px com gap 4
    const titulo = `Estação 1 · ${ESTACOES.inicio}`.length * 12.5 * EM;
    expect(15 + 10 + titulo + 8 + 3 * 26 + 2 * 4).toBeLessThan(COLUNA);
    // linha: padding 15 + 15, rótulo 12,5 px, gap 12, ícone 22 + 4 + texto 11,5 px + 8 + "−26,8 %" a 15 px mono (0,6 em), ícones da linha 25
    const linhaE = 30 + "Superelevação".length * 12.5 * EM + 12 + 22 + 4 + GUINADA.dentro.length * 11.5 * EM + 8 + "−26,8 %".length * 15 * 0.6 + 25;
    expect(linhaE).toBeLessThan(COLUNA);
  });

  // Fecho F4 (L5), a fumaça: feita na verificação final da F4 no app inteiro (broadwayd, 1366×768), com capturas e
  // medidas no relato: croqui desenhado → guinada com corda e flecha do croqui → estação acrescentada → PDF → Refazer.
});
