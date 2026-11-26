// @vitest-environment happy-dom
/**
 * F1, T4, revisão: trechos com a store de verdade (só os comandos são de mentira). O que se confere é o documento
 * que a store manda gravar (`reconstrucaoSalvar`), não só a função chamada: cliques durante a gravação, a leitura
 * do croqui que termina depois de um trecho mudar de lugar, gravação recusada, ciências e condições na renumeração.
 */

import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { CalculoDoc, DescricaoModelo, EntradaLida, EntradaVinculada, PedidoSalvar, ProcCroqui } from "@domain/reconstrucao";

const cmd = vi.hoisted(() => ({
  listCroquis: vi.fn(),
  readCroqui: vi.fn(),
  reconstrucaoResumosBiblioteca: vi.fn(),
  reconstrucaoSalvar: vi.fn(),
  reconstrucaoListar: vi.fn(),
  reconstrucaoLerOrigem: vi.fn(),
}));
vi.mock("@core/commands", () => ({ commands: cmd }));

import { makeTrace } from "@modules/croqui/engine";
import { botao, clicar, desmontarTudo, esperar, montar } from "@modules/edicao/inspetor/testeTela";
import { comItemNovo, contagemDeItens, modeloDe, tipoDoItem } from "../documento";
import { ENTRA, mensagemDe, ORIGEM, TRECHOS } from "../rotulos";
import { ESTADO_INICIAL, useReconstrucaoStore } from "../store/reconstrucaoStore";
import { fixtures } from "../testeFixtures";
import { PainelEntradas } from "./PainelEntradas";

const WS = "/caso";
const G = "trecho";
const modelo = (): DescricaoModelo => modeloDe(fixtures.modelos(), fixtures.trechos())!;

function docCom(n: number, base = fixtures.trechos()): CalculoDoc {
  let doc = base;
  for (let i = 0; i < 6 && contagemDeItens(modelo(), doc.entradas, G) < n; i++) doc = { ...doc, ...comItemNovo(modelo(), doc, G, 0) };
  return doc;
}

/** O que a store mandou gravar; `segurar` deixa a gravação pendente até `soltar`. */
let pedidos: PedidoSalvar[] = [];
let portas: Array<() => void> = [];
let segurar = false;
const soltar = () => {
  const p = portas;
  portas = [];
  p.forEach((f) => f());
};

function abrir(doc: CalculoDoc) {
  useReconstrucaoStore.setState({ ...ESTADO_INICIAL, aberto: { doc, origens: [], avisos: [] }, modelos: fixtures.modelos(), medidas: fixtures.medidas(), biblioteca: fixtures.biblioteca() });
}

const gravado = () => useReconstrucaoStore.getState().aberto!.doc;
const trecho = (raiz: HTMLElement, k: number) => raiz.querySelector<HTMLElement>(`[data-item-grupo="${k}"]`)!;
const acao = (raiz: HTMLElement, k: number, rotulo: string) => trecho(raiz, k).querySelector<HTMLButtonElement>(`button[aria-label="${rotulo}"]`)!;
const tiposNaTela = (raiz: HTMLElement) =>
  [...raiz.querySelectorAll<HTMLElement>("[data-item-grupo]")].map((t) => t.querySelector(`[aria-label="${TRECHOS.tipo}"] button[aria-pressed="true"]`)!.textContent);
const tiposNoDoc = (doc: Pick<CalculoDoc, "entradas">) =>
  Array.from({ length: contagemDeItens(modelo(), doc.entradas, G) }, (_, k) => modelo().grupos[0]!.tipos![tipoDoItem(modelo(), doc.entradas, G, k)]!.rotulo);
const linhaDe = (raiz: HTMLElement, chave: string, item: number) => raiz.querySelector<HTMLElement>(`[data-chave="${chave}"][data-item="${item}"]`)!;
const icones = (el: HTMLElement) => [...el.querySelectorAll('[role="img"]')].map((i) => i.getAttribute("aria-label"));
const dialogo = () => document.body.querySelector<HTMLElement>('[role="dialog"]');
const sem = (es: readonly EntradaVinculada[], chave: string, item: number) => es.find((e) => e.chave === chave && (e.item ?? 0) === item) ?? null;

beforeEach(() => {
  pedidos = [];
  portas = [];
  segurar = false;
  cmd.listCroquis.mockReset().mockResolvedValue([]);
  cmd.reconstrucaoResumosBiblioteca.mockReset().mockResolvedValue([]);
  cmd.reconstrucaoListar.mockReset().mockResolvedValue([]);
  cmd.reconstrucaoSalvar.mockReset().mockImplementation(async (_ws: string, p: PedidoSalvar) => {
    pedidos.push(p);
    if (segurar) await new Promise<void>((r) => portas.push(r));
    const a = useReconstrucaoStore.getState().aberto!;
    return { ...a, doc: { ...a.doc, entradas: p.entradas, ciencias: p.ciencias, config: p.config, revisao: p.revisao + 1 } };
  });
});
afterEach(() => {
  soltar();
  desmontarTudo();
  useReconstrucaoStore.setState(ESTADO_INICIAL);
});

describe("cliques durante a gravação", () => {
  it("Tirar pedido enquanto um Descer grava não tira o trecho que subiu para o lugar dele", async () => {
    abrir(docCom(3));
    const { raiz } = await montar(<PainelEntradas workspacePath={WS} />);
    segurar = true;
    await clicar(acao(raiz, 0, TRECHOS.descer));
    // o perito vê "Trecho 2" (arrasto, com f_a da biblioteca) e pede para tirar
    await clicar(acao(raiz, 1, TRECHOS.tirar));
    segurar = false;
    await esperar(soltar);
    await esperar();
    const d = dialogo();
    if (d) await clicar(botao(d, TRECHOS.tirarConfirma));
    await esperar();
    // o trecho de frenagem (μ informado) não pode sair no lugar do de arrasto
    expect(sem(gravado().entradas, "mu", 0) ?? sem(gravado().entradas, "mu", 1)).not.toBeNull();
    expect(tiposNaTela(raiz)).toEqual(tiposNoDoc(gravado()));
  });

  it("Descer duas vezes depressa: uma gravação, e o foco segue o trecho para o lugar novo", async () => {
    abrir(docCom(3));
    const { raiz } = await montar(<PainelEntradas workspacePath={WS} />);
    segurar = true;
    acao(raiz, 0, TRECHOS.descer).focus();
    await clicar(acao(raiz, 0, TRECHOS.descer));
    await clicar(acao(raiz, 0, TRECHOS.descer));
    segurar = false;
    await esperar(soltar);
    await esperar();
    expect(pedidos).toHaveLength(1);
    expect(tiposNaTela(raiz)).toEqual(["Arrasto", "Frenagem", "Frenagem"]);
    expect(document.activeElement).toBe(acao(raiz, 1, TRECHOS.descer));
  });

  it("trocar o tipo pedido durante a gravação não abre confirmação nem grava", async () => {
    abrir(docCom(3));
    const { raiz } = await montar(<PainelEntradas workspacePath={WS} />);
    segurar = true;
    await clicar(acao(raiz, 2, TRECHOS.subir));
    await clicar(botao(trecho(raiz, 0).querySelector(`[aria-label="${TRECHOS.tipo}"]`)!, "Arrasto"));
    expect(dialogo()).toBeNull();
    segurar = false;
    await esperar(soltar);
    await esperar();
    expect(pedidos).toHaveLength(1);
    expect(tiposNaTela(raiz)).toEqual(tiposNoDoc(gravado()));
  });
});

describe("\"Ler de novo\" do croqui que termina depois de um trecho mudar de lugar", () => {
  const copia = fixtures.calculo().entradas[0]!.procedencia as { tipo: "croqui" } & ProcCroqui;
  const lidaNova: EntradaLida = { unidade: "m", distribuicao: { tipo: "fixo", valor: 29.9 }, procedencia: { ...copia, tracado_m: 32.5, lido_em: "2026-11-25T20:00:00Z" } };
  const croquiAgora = (objetos: unknown[]) => ({ croqui: { id: copia.croqui_id }, doc: { croqui_id: copia.croqui_id, occurrence_id: "o1", scale: { px_per_m: 20 }, objects: objetos } });
  const marca = () => {
    const t = makeTrace("frenagem", { x: 100, y: 200 }, { x: 750, y: 200 }, 20);
    t.id = copia.objeto_id;
    t.params.rodas = 4;
    return t;
  };
  /** Trecho 2 com a distância do croqui. */
  function docCroqui(): CalculoDoc {
    const base = fixtures.trechos();
    return {
      ...base,
      entradas: base.entradas.map((e) => (e.chave === "d" && e.item === 1 ? { ...e, unidade: "m", distribuicao: { tipo: "fixo", valor: 27.5 }, procedencia: copia } : e)),
    };
  }

  it("a leitura não grava no trecho que ficou com o número dele", async () => {
    let chegou!: () => void;
    cmd.readCroqui.mockReset().mockImplementation(() => new Promise((r) => (chegou = () => r(croquiAgora([marca()])))));
    cmd.reconstrucaoLerOrigem.mockReset().mockResolvedValue(lidaNova);
    const doc = docCroqui();
    const d1 = sem(doc.entradas, "d", 0)!;
    abrir(doc);
    const { raiz } = await montar(<PainelEntradas workspacePath={WS} />);
    await clicar(linhaDe(raiz, "d", 1).querySelector<HTMLElement>(`button[aria-label="${ENTRA.lerDeNovo}"]`)!);
    await clicar(acao(raiz, 1, TRECHOS.subir));
    await esperar();
    expect(pedidos).toHaveLength(1);
    await esperar(() => chegou());
    await esperar();
    // o trecho 2 agora é o antigo trecho 1: a distância dele (trena) fica
    expect(sem(gravado().entradas, "d", 1)).toEqual({ ...d1, item: 1 });
    expect(sem(gravado().entradas, "d", 0)?.procedencia).toEqual(copia);
    expect(pedidos.every((p) => sem(p.entradas, "d", 1)?.procedencia.tipo !== "croqui" || p === pedidos[0])).toBe(true);
  });

  it("objeto que sumiu: \"Origem não encontrada\" não vai para o trecho que ficou com o número", async () => {
    let chegou!: () => void;
    cmd.readCroqui.mockReset().mockImplementation(() => new Promise((r) => (chegou = () => r(croquiAgora([])))));
    // o trecho 1 também do croqui (outro valor): a marca dele ficaria visível
    const doc = docCroqui();
    abrir({ ...doc, entradas: doc.entradas.map((e) => (e.chave === "d" && e.item === 0 ? { ...e, unidade: "m", distribuicao: { tipo: "fixo", valor: 20 }, procedencia: copia } : e)) });
    const { raiz } = await montar(<PainelEntradas workspacePath={WS} />);
    await clicar(linhaDe(raiz, "d", 1).querySelector<HTMLElement>(`button[aria-label="${ENTRA.lerDeNovo}"]`)!);
    await clicar(acao(raiz, 1, TRECHOS.subir));
    await esperar();
    await esperar(() => chegou());
    await esperar();
    expect(icones(linhaDe(raiz, "d", 1))).not.toContain(ORIGEM.ausente);
  });

  it("gravação do trecho recusada: o documento não mudou e a marca da linha fica", async () => {
    cmd.readCroqui.mockReset().mockResolvedValue(croquiAgora([]));
    abrir(docCroqui());
    const { raiz } = await montar(<PainelEntradas workspacePath={WS} />);
    await clicar(linhaDe(raiz, "d", 1).querySelector<HTMLElement>(`button[aria-label="${ENTRA.lerDeNovo}"]`)!);
    await esperar();
    expect(icones(linhaDe(raiz, "d", 1))).toContain(ORIGEM.ausente);
    cmd.reconstrucaoSalvar.mockRejectedValueOnce({ kind: "io", message: "io error: disco cheio" });
    await clicar(acao(raiz, 1, TRECHOS.subir));
    await esperar();
    expect(useReconstrucaoStore.getState().erro?.codigo).toBe("erro");
    expect(icones(linhaDe(raiz, "d", 1))).toContain(ORIGEM.ausente);
    expect(tiposNaTela(raiz)).toEqual(["Frenagem", "Arrasto"]);
  });
});

describe("ciências e condições no documento gravado", () => {
  it("tirar o do meio, trocar o tipo com valor, subir com o editor aberto, teto e único: o pedido de gravação leva tudo renumerado", async () => {
    const base = docCom(3);
    const doc: CalculoDoc = {
      ...base,
      ciencias: [
        { codigo: "eta_sem_referencia", chave: "eta", item: 2, n: null, ciente_em: "2026-11-26T10:00:00Z" },
        { codigo: "nao_conferida", chave: "fa", item: 1, n: null, ciente_em: "2026-11-26T10:00:00Z" },
        { codigo: "sem_incerteza", chave: "d", item: 0, n: null, ciente_em: "2026-11-26T10:00:00Z" },
      ],
      config: {
        ...base.config,
        condicoes: [
          ...(base.config.condicoes ?? []),
          { chave: "t2", saida: "v_t", item: 1, operador: "maior", valor: 40, unidade: "km_h" },
          { chave: "t3", saida: "v_t", item: 2, operador: "maior", valor: 30, unidade: "km_h" },
        ],
      },
    };
    abrir(doc);
    const { raiz } = await montar(<PainelEntradas workspacePath={WS} />);

    // tirar o trecho 2 (do meio, com f_a): confirmação fora do painel; a ciência e a condição do 3 descem para o 2
    await clicar(acao(raiz, 1, TRECHOS.tirar));
    expect(dialogo()).not.toBeNull();
    expect(raiz.contains(dialogo())).toBe(false);
    await clicar(botao(dialogo()!, TRECHOS.tirarConfirma));
    await esperar();
    let p = pedidos.at(-1)!;
    expect(p.ciencias!.map((c) => `${c.chave}${c.item}`)).toEqual(["eta1", "d0"]);
    expect(p.config.condicoes!.map((c) => `${c.chave}${c.item}`)).toEqual(["limite0", "t31"]);
    expect(p.entradas.filter((e) => e.chave === "fa")).toEqual([]);
    expect(tiposNaTela(raiz)).toEqual(tiposNoDoc(p));
    expect(document.activeElement).toBe(trecho(raiz, 1).querySelector("h4"));

    // trocar o trecho 1 (μ informado) para arrasto: μ e η saem, d e θ ficam, a ciência do d fica
    await clicar(botao(trecho(raiz, 0).querySelector(`[aria-label="${TRECHOS.tipo}"]`)!, "Arrasto"));
    await clicar(botao(dialogo()!, TRECHOS.trocarConfirma));
    await esperar();
    p = pedidos.at(-1)!;
    expect(p.entradas.filter((e) => (e.item ?? 0) === 0 && ["d", "mu", "eta", "fa", "theta"].includes(e.chave)).map((e) => e.chave)).toEqual(["d", "theta"]);
    expect(p.ciencias!.map((c) => `${c.chave}${c.item}`)).toEqual(["eta1", "d0"]);
    expect(tiposNaTela(raiz)).toEqual(["Arrasto", "Frenagem"]);

    // subir o trecho 2 com o editor do d dele aberto: troca tudo e o editor fecha
    await clicar(linhaDe(raiz, "d", 1).querySelector("button")!);
    await esperar();
    await clicar(acao(raiz, 1, TRECHOS.subir));
    await esperar();
    p = pedidos.at(-1)!;
    expect(p.ciencias!.map((c) => `${c.chave}${c.item}`)).toEqual(["eta0", "d1"]);
    expect(p.config.condicoes!.map((c) => `${c.chave}${c.item}`)).toEqual(["limite0", "t30"]);
    expect(tiposNaTela(raiz)).toEqual(["Frenagem", "Arrasto"]);
    expect([...raiz.querySelectorAll("button")].some((b) => b.textContent === ENTRA.aplicar)).toBe(false);

    // único: tirar até 1, e o botão desliga sem gravar
    const antes = pedidos.length;
    await clicar(acao(raiz, 1, TRECHOS.tirar));
    if (dialogo()) await clicar(botao(dialogo()!, TRECHOS.tirarConfirma));
    await esperar();
    expect(pedidos.length).toBe(antes + 1);
    expect(acao(raiz, 0, TRECHOS.tirar).disabled).toBe(true);
    await clicar(acao(raiz, 0, TRECHOS.tirar));
    await esperar();
    expect([pedidos.length, dialogo()]).toEqual([antes + 1, null]);
  });

  it("teto: com 6 trechos, Acrescentar desliga e não grava", async () => {
    abrir(docCom(6));
    const { raiz } = await montar(<PainelEntradas workspacePath={WS} />);
    const mais = botao(raiz, TRECHOS.acrescentar);
    expect(mais.disabled).toBe(true);
    await clicar(mais);
    await esperar();
    expect(pedidos).toHaveLength(0);
  });
});

describe("\"Ler de novo\" de outro cálculo: título só na recusa por pendência (contrato-f1 (h))", () => {
  it("ciencia leva o título; sem_resultado e encadeamento, só a mensagem (como na F0)", async () => {
    const aberto = fixtures.aberto();
    useReconstrucaoStore.setState({ ...ESTADO_INICIAL, aberto, modelos: fixtures.modelos(), medidas: fixtures.medidas(), biblioteca: fixtures.biblioteca() });
    const titulo = (aberto.doc.entradas.find((e) => e.chave === "v_f")!.procedencia as { titulo: string }).titulo;
    const { raiz } = await montar(<PainelEntradas workspacePath={WS} />);
    const linha = () => raiz.querySelector<HTMLElement>('[data-chave="v_f"]')!;
    const ler = async (codigo: string) => {
      cmd.reconstrucaoLerOrigem.mockReset().mockRejectedValue({ kind: "validation", message: `validation error: ${codigo}` });
      await clicar(linha().querySelector<HTMLElement>(`button[aria-label="${ENTRA.lerDeNovo}"]`)!);
      await esperar();
      return icones(linha());
    };
    expect(await ler("sem_resultado")).toContain(mensagemDe("sem_resultado"));
    expect(await ler("encadeamento")).toContain(mensagemDe("encadeamento"));
    expect((await ler("encadeamento")).some((t) => t?.includes(titulo))).toBe(false);
    expect(await ler("ciencia: origem_desatualizada")).toContain(`${mensagemDe("ciencia")} · ${titulo}`);
  });
});
