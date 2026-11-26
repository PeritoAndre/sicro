/**
 * Store da Reconstrução (T1): cada ação chama o comando certo com o pedido certo e guarda a resposta; uma ação
 * por vez; erro na store; conflito de revisão reabre. Comandos de mentira (`vi.mock("@core/commands")`).
 */

import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { Aviso, CalculoAberto, Condicao, EntradaVinculada } from "@domain/reconstrucao";

const cmd = vi.hoisted(() => ({
  reconstrucaoModelos: vi.fn(),
  reconstrucaoBiblioteca: vi.fn(),
  reconstrucaoListar: vi.fn(),
  reconstrucaoCriar: vi.fn(),
  reconstrucaoAbrir: vi.fn(),
  reconstrucaoSalvar: vi.fn(),
  reconstrucaoExcluir: vi.fn(),
  reconstrucaoDuplicar: vi.fn(),
  reconstrucaoRefazer: vi.fn(),
  reconstrucaoMedidas: vi.fn(),
  reconstrucaoLerOrigem: vi.fn(),
  reconstrucaoRelatorio: vi.fn(),
}));
vi.mock("@core/commands", () => ({ commands: cmd }));

import { cienciaDe, comEntrada, pedidoSalvar, semEntrada } from "../documento";
import { fixtures } from "../testeFixtures";
import { ESTADO_INICIAL, useReconstrucaoStore } from "./reconstrucaoStore";

const WS = "/caso";
const st = () => useReconstrucaoStore.getState();
const todos = () => Object.values(cmd);
const chamados = () => todos().reduce((n, f) => n + f.mock.calls.length, 0);
const erroDoRust = (corpo: string) => ({ kind: "validation", message: `validation error: ${corpo}` });

/** A resposta do Rust: o mesmo documento com a revisão seguinte e o que mudar. */
function resposta(base: CalculoAberto, mudar: Partial<CalculoAberto["doc"]> = {}, resto: Partial<CalculoAberto> = {}): CalculoAberto {
  return { ...base, ...resto, doc: { ...base.doc, revisao: base.doc.revisao + 1, ...mudar } };
}

const modelo = () => fixtures.modelos()[0]!;
const docAberto = () => st().aberto!.doc;

beforeEach(() => {
  for (const f of todos()) f.mockReset();
  cmd.reconstrucaoListar.mockResolvedValue(fixtures.resumos());
  cmd.reconstrucaoMedidas.mockResolvedValue(fixtures.medidas());
  useReconstrucaoStore.setState({ ...ESTADO_INICIAL, modelos: fixtures.modelos(), aberto: fixtures.aberto() });
});
afterEach(() => useReconstrucaoStore.setState(ESTADO_INICIAL));

describe("carregar, abrir, criar, duplicar, excluir", () => {
  it("carregar traz modelos e biblioteca uma vez e a lista do caso a cada vez", async () => {
    useReconstrucaoStore.setState(ESTADO_INICIAL);
    cmd.reconstrucaoModelos.mockResolvedValue(fixtures.modelos());
    cmd.reconstrucaoBiblioteca.mockResolvedValue(fixtures.biblioteca());
    await st().carregar(WS);
    expect([st().modelos, st().biblioteca, st().lista]).toEqual([fixtures.modelos(), fixtures.biblioteca(), fixtures.resumos()]);
    await st().carregar("/outro");
    expect(cmd.reconstrucaoModelos).toHaveBeenCalledTimes(1);
    expect(cmd.reconstrucaoBiblioteca).toHaveBeenCalledTimes(1);
    expect(cmd.reconstrucaoListar.mock.calls).toEqual([[WS], ["/outro"]]);
  });

  it("abrir enche aberto e medidas e limpa o Refazer", async () => {
    useReconstrucaoStore.setState({ aberto: null, medidas: null, refeito: { tipo: "igual" } });
    const aberto = fixtures.abertoComEstado();
    cmd.reconstrucaoAbrir.mockResolvedValue(aberto);
    await st().abrir(WS, aberto.doc.id);
    expect(cmd.reconstrucaoAbrir.mock.calls).toEqual([[WS, aberto.doc.id]]);
    expect(cmd.reconstrucaoMedidas.mock.calls).toEqual([[WS, aberto.doc.id]]);
    expect([st().aberto, st().medidas, st().refeito]).toEqual([aberto, fixtures.medidas(), null]);
  });

  it("criar pede o modelo com o título dele, abre o criado e recarrega a lista", async () => {
    useReconstrucaoStore.setState({ aberto: null, medidas: null });
    const criado: CalculoAberto = { doc: fixtures.incompleto(), origens: [], avisos: [] };
    cmd.reconstrucaoCriar.mockResolvedValue(criado);
    await st().criar(WS, "frenagem_trecho_unico");
    expect(cmd.reconstrucaoCriar.mock.calls).toEqual([[WS, { modelo_id: "frenagem_trecho_unico", titulo: "Frenagem · trecho único" }]]);
    expect(cmd.reconstrucaoMedidas.mock.calls).toEqual([[WS, criado.doc.id]]);
    expect(cmd.reconstrucaoListar.mock.calls).toEqual([[WS]]);
    expect([st().aberto, st().medidas]).toEqual([criado, fixtures.medidas()]);
  });

  it("duplicar abre a cópia", async () => {
    const copia = resposta(fixtures.aberto(), { id: "9a9a9a9a-0000-4000-8000-000000000001", titulo: "Velocidade — Veículo 1 (cópia)", revisao: 1 });
    cmd.reconstrucaoDuplicar.mockResolvedValue(copia);
    useReconstrucaoStore.setState({ refeito: { tipo: "igual" } });
    await st().duplicar(WS, docAberto().id);
    expect(cmd.reconstrucaoDuplicar.mock.calls).toEqual([[WS, fixtures.calculo().id]]);
    expect(cmd.reconstrucaoMedidas.mock.calls).toEqual([[WS, copia.doc.id]]);
    expect([st().aberto, st().refeito]).toEqual([copia, null]);
    expect(cmd.reconstrucaoListar).toHaveBeenCalledTimes(1);
  });

  it("excluir o aberto fecha; excluir outro não", async () => {
    cmd.reconstrucaoExcluir.mockResolvedValue(undefined);
    await st().excluir(WS, "1c7b5b63-8e1f-4a72-9d2c-4b6e0f3a2d02");
    expect(st().aberto).toEqual(fixtures.aberto());
    await st().excluir(WS, fixtures.calculo().id);
    expect([st().aberto, st().medidas, st().refeito]).toEqual([null, null, null]);
    expect(cmd.reconstrucaoExcluir.mock.calls).toEqual([
      [WS, "1c7b5b63-8e1f-4a72-9d2c-4b6e0f3a2d02"],
      [WS, fixtures.calculo().id],
    ]);
    expect(cmd.reconstrucaoListar).toHaveBeenCalledTimes(2);
  });
});

describe("gravações: o pedido certo e a resposta inteira em `aberto`", () => {
  /** Roda a ação contra um salvar que devolve `volta`; devolve o pedido que saiu. */
  async function gravar(acao: () => Promise<void>, volta = resposta(fixtures.aberto())) {
    cmd.reconstrucaoSalvar.mockResolvedValue(volta);
    await acao();
    expect(cmd.reconstrucaoSalvar).toHaveBeenCalledTimes(1);
    expect(cmd.reconstrucaoSalvar.mock.calls[0]![0]).toBe(WS);
    expect(st().aberto).toEqual(volta);
    expect(cmd.reconstrucaoListar.mock.calls).toEqual([[WS]]);
    return cmd.reconstrucaoSalvar.mock.calls[0]![1];
  }

  it("renomear", async () => {
    expect(await gravar(() => st().renomear(WS, "Veículo 1, marca F1"))).toEqual(pedidoSalvar(fixtures.calculo(), { titulo: "Veículo 1, marca F1" }));
  });

  it("definirEntrada troca a entrada e guarda as origens e os avisos de estado da resposta", async () => {
    const theta: EntradaVinculada = { chave: "theta", item: 0, unidade: "grau", distribuicao: { tipo: "fixo", valor: -1.5 }, procedencia: { tipo: "informado", fonte: "trena" } };
    const volta = resposta(fixtures.aberto(), {}, { origens: [{ chave: "d", item: 0, situacao: "ausente" }], avisos: fixtures.avisosDeEstado() });
    const pedido = await gravar(() => st().definirEntrada(WS, theta), volta);
    expect(pedido).toEqual(pedidoSalvar(fixtures.calculo(), { entradas: comEntrada(modelo(), fixtures.calculo().entradas, theta) }));
    expect(pedido.entradas.find((e: EntradaVinculada) => e.chave === "theta")).toEqual(theta);
    expect([st().aberto!.origens, st().aberto!.avisos]).toEqual([volta.origens, volta.avisos]);
  });

  it("removerEntrada volta ao padrão ou deixa faltando", async () => {
    const pedido = await gravar(() => st().removerEntrada(WS, "eta"));
    expect(pedido).toEqual(pedidoSalvar(fixtures.calculo(), { entradas: semEntrada(modelo(), fixtures.calculo().entradas, "eta") }));
    cmd.reconstrucaoSalvar.mockClear();
    cmd.reconstrucaoListar.mockClear();
    useReconstrucaoStore.setState({ aberto: fixtures.aberto() });
    const semD = await gravar(() => st().removerEntrada(WS, "d", 0));
    expect(semD.entradas.map((e: EntradaVinculada) => e.chave)).toEqual(["mu", "eta", "theta", "v_f", "g"]);
  });

  it("definirIteracoes e definirSemente mexem só no campo deles", async () => {
    const config = fixtures.calculo().config;
    expect((await gravar(() => st().definirIteracoes(WS, 50_000))).config).toEqual({ ...config, n: 50_000 });
    cmd.reconstrucaoSalvar.mockClear();
    cmd.reconstrucaoListar.mockClear();
    useReconstrucaoStore.setState({ aberto: fixtures.aberto() });
    const pedido = await gravar(() => st().definirSemente(WS, 9_007_199_254_740_991));
    expect(pedido).toEqual(pedidoSalvar(fixtures.calculo(), { config: { ...config, semente: 9_007_199_254_740_991 } }));
  });

  it("definirCondicao acrescenta, troca a de mesma chave e tira com null", async () => {
    const limite = fixtures.calculo().config.condicoes![0]!;
    const outra: Condicao = { chave: "acima_de_60", saida: "v", item: 0, operador: "maior_igual", valor: 60, unidade: "km_h" };
    const passos: [string, Condicao | null, Condicao[]][] = [
      ["acima_de_60", outra, [limite, outra]],
      ["limite", { ...limite, valor: 80 }, [{ ...limite, valor: 80 }]],
      ["limite", null, []],
    ];
    for (const [chave, condicao, esperadas] of passos) {
      cmd.reconstrucaoSalvar.mockClear();
      cmd.reconstrucaoListar.mockClear();
      useReconstrucaoStore.setState({ aberto: fixtures.aberto() });
      const pedido = await gravar(() => st().definirCondicao(WS, chave, condicao));
      expect(pedido.config).toEqual({ ...fixtures.calculo().config, condicoes: esperadas });
    }
  });

  it("darCiencia acrescenta a ciência do aviso às gravadas", async () => {
    const aviso: Aviso = fixtures.avisosDeEstado()[0]!;
    const pedido = await gravar(() => st().darCiencia(WS, aviso));
    expect(pedido.ciencias).toEqual([...fixtures.calculo().ciencias!, cienciaDe(aviso)]);
    expect(pedido).toEqual(pedidoSalvar(fixtures.calculo(), { ciencias: [...fixtures.calculo().ciencias!, cienciaDe(aviso)] }));
  });

  it("gravar limpa o Refazer antigo", async () => {
    useReconstrucaoStore.setState({ refeito: { tipo: "igual" } });
    await gravar(() => st().definirSemente(WS, 7));
    expect(st().refeito).toBeNull();
  });
});

describe("leituras sem gravar", () => {
  it("lerOrigem devolve a leitura e não grava", async () => {
    const lida = fixtures.lidas()[0]!;
    const pedido = fixtures.leituras()[0]!;
    cmd.reconstrucaoLerOrigem.mockResolvedValue(lida);
    expect(await st().lerOrigem(WS, pedido)).toEqual(lida);
    expect(cmd.reconstrucaoLerOrigem.mock.calls).toEqual([[WS, pedido]]);
    expect(cmd.reconstrucaoSalvar).not.toHaveBeenCalled();
    expect(st().aberto).toEqual(fixtures.aberto());
  });

  it("refazer guarda a comparação; relatório devolve o gerado", async () => {
    const diferente = fixtures.comparacoes()[1]!;
    cmd.reconstrucaoRefazer.mockResolvedValue(diferente);
    await st().refazer(WS);
    expect(cmd.reconstrucaoRefazer.mock.calls).toEqual([[WS, fixtures.calculo().id]]);
    expect(st().refeito).toEqual(diferente);
    cmd.reconstrucaoRelatorio.mockResolvedValue(fixtures.relatorio());
    expect(await st().relatorio(WS)).toEqual(fixtures.relatorio());
    expect(cmd.reconstrucaoRelatorio.mock.calls).toEqual([[WS, fixtures.calculo().id]]);
  });
});

describe("uma ação por vez, erro e revisão", () => {
  const acoes = (aviso: Aviso) =>
    [
      () => st().carregar(WS),
      () => st().criar(WS, "frenagem_trecho_unico"),
      () => st().abrir(WS, "x"),
      () => st().renomear(WS, "t"),
      () => st().definirEntrada(WS, fixtures.calculo().entradas[0]!),
      () => st().removerEntrada(WS, "eta"),
      () => st().lerOrigem(WS, fixtures.leituras()[0]!),
      () => st().definirIteracoes(WS, 1000),
      () => st().definirSemente(WS, 1),
      () => st().definirCondicao(WS, "limite", null),
      () => st().darCiencia(WS, aviso),
      () => st().excluir(WS, "x"),
      () => st().duplicar(WS, "x"),
      () => st().refazer(WS),
      () => st().relatorio(WS),
    ] as (() => Promise<unknown>)[];

  it("com `ocupado` toda ação rejeita, nada muda e nenhum comando sai", async () => {
    useReconstrucaoStore.setState({ ocupado: true, erro: { codigo: "revisao", detalhe: "" } });
    const antes = JSON.stringify(st());
    const lista = acoes(fixtures.avisosDeEstado()[0]!);
    expect(lista).toHaveLength(15);
    for (const a of lista) await expect(a()).rejects.toThrow(/^ocupado$/);
    expect(chamados()).toBe(0);
    expect(JSON.stringify(st())).toBe(antes);
  });

  it("a segunda ação, com a primeira em curso, é recusada", async () => {
    let soltar!: (v: CalculoAberto) => void;
    cmd.reconstrucaoSalvar.mockReturnValue(new Promise((r) => (soltar = r)));
    const primeira = st().definirSemente(WS, 11);
    expect(st().ocupado).toBe(true);
    await expect(st().definirSemente(WS, 12)).rejects.toThrow("ocupado");
    await expect(st().abrir(WS, "x")).rejects.toThrow("ocupado");
    expect(cmd.reconstrucaoSalvar).toHaveBeenCalledTimes(1);
    expect(cmd.reconstrucaoAbrir).not.toHaveBeenCalled();
    soltar(resposta(fixtures.aberto()));
    await primeira;
    expect(st().ocupado).toBe(false);
    expect(cmd.reconstrucaoSalvar.mock.calls[0]![1].config.semente).toBe(11);
  });

  it("erro do comando vai para `erro`, a promessa rejeita e o cálculo fica como estava", async () => {
    cmd.reconstrucaoSalvar.mockRejectedValue(erroDoRust("valor_alterado: d"));
    await expect(st().definirEntrada(WS, fixtures.calculo().entradas[0]!)).rejects.toThrow(/^valor_alterado: d$/);
    expect([st().erro, st().ocupado, st().aberto]).toEqual([{ codigo: "valor_alterado", detalhe: "d" }, false, fixtures.aberto()]);
    expect(cmd.reconstrucaoAbrir).not.toHaveBeenCalled();
    // a próxima ação limpa o erro antigo
    cmd.reconstrucaoRefazer.mockResolvedValue({ tipo: "igual" });
    await st().refazer(WS);
    expect(st().erro).toBeNull();
    useReconstrucaoStore.setState({ erro: { codigo: "x", detalhe: "" } });
    st().limparErro();
    expect(st().erro).toBeNull();
  });

  it("conflito de revisão reabre o cálculo", async () => {
    const gravadoEmOutraJanela = resposta(fixtures.aberto(), { titulo: "Outro título" });
    cmd.reconstrucaoSalvar.mockRejectedValue(erroDoRust("revisao"));
    cmd.reconstrucaoAbrir.mockResolvedValue(gravadoEmOutraJanela);
    useReconstrucaoStore.setState({ refeito: { tipo: "igual" } });
    await expect(st().renomear(WS, "t")).rejects.toThrow(/^revisao$/);
    expect(cmd.reconstrucaoAbrir.mock.calls).toEqual([[WS, fixtures.calculo().id]]);
    expect([st().aberto, st().refeito, st().erro, st().ocupado]).toEqual([gravadoEmOutraJanela, null, { codigo: "revisao", detalhe: "" }, false]);
  });

  it("relatório ou leitura recusados por aviso pericial sem ciência reabrem o cálculo: a tela mostra o aviso que o Rust viu", async () => {
    const comOrigemAlterada: CalculoAberto = { ...fixtures.aberto(), avisos: fixtures.avisosDeEstado() };
    cmd.reconstrucaoRelatorio.mockRejectedValue(erroDoRust("ciencia: origem_desatualizada"));
    cmd.reconstrucaoAbrir.mockResolvedValue(comOrigemAlterada);
    useReconstrucaoStore.setState({ aberto: { ...fixtures.aberto(), avisos: [] } });
    await expect(st().relatorio(WS)).rejects.toThrow(/^ciencia: origem_desatualizada$/);
    expect(cmd.reconstrucaoAbrir.mock.calls).toEqual([[WS, fixtures.calculo().id]]);
    expect([st().aberto, st().erro, st().ocupado]).toEqual([comOrigemAlterada, { codigo: "ciencia", detalhe: "origem_desatualizada" }, false]);
  });

  it("fechado enquanto gravava: a resposta não reabre, nem o conflito de revisão", async () => {
    let soltar!: (v: CalculoAberto) => void;
    cmd.reconstrucaoSalvar.mockReturnValue(new Promise((r) => (soltar = r)));
    const gravando = st().definirSemente(WS, 11);
    st().fechar();
    soltar(resposta(fixtures.aberto()));
    await gravando;
    expect([st().aberto, st().ocupado]).toEqual([null, false]);
    expect(cmd.reconstrucaoListar.mock.calls).toEqual([[WS]]);

    let recusar!: (e: unknown) => void;
    useReconstrucaoStore.setState({ aberto: fixtures.aberto() });
    cmd.reconstrucaoSalvar.mockReturnValue(new Promise((_, r) => (recusar = r)));
    const conflito = st().renomear(WS, "t");
    st().fechar();
    recusar(erroDoRust("revisao"));
    await expect(conflito).rejects.toThrow(/^revisao$/);
    expect([st().aberto, st().erro]).toEqual([null, { codigo: "revisao", detalhe: "" }]);
    expect(cmd.reconstrucaoAbrir).not.toHaveBeenCalled();
  });

  it("criar usa o título da versão mais nova do modelo (a que o Rust cria)", async () => {
    const v1 = modelo();
    useReconstrucaoStore.setState({ modelos: [v1, { ...v1, versao: 2, titulo: "Frenagem v2" }], aberto: null });
    cmd.reconstrucaoCriar.mockResolvedValue({ doc: fixtures.incompleto(), origens: [], avisos: [] });
    await st().criar(WS, v1.id);
    expect(cmd.reconstrucaoCriar.mock.calls).toEqual([[WS, { modelo_id: v1.id, titulo: "Frenagem v2" }]]);
  });

  it("sem cálculo aberto, as ações do cálculo recusam sem comando", async () => {
    useReconstrucaoStore.setState({ aberto: null });
    await expect(st().definirSemente(WS, 1)).rejects.toThrow(/^calculo_ausente$/);
    await expect(st().refazer(WS)).rejects.toThrow(/^calculo_ausente$/);
    expect(chamados()).toBe(0);
    expect(st().erro).toEqual({ codigo: "calculo_ausente", detalhe: "" });
  });

  it("modelo que a tela não tem: definirEntrada recusa sem comando", async () => {
    useReconstrucaoStore.setState({ modelos: [] });
    await expect(st().removerEntrada(WS, "eta")).rejects.toThrow(/^modelo_desconhecido$/);
    expect(chamados()).toBe(0);
  });

  // Fecho F0 (L7): a store com os comandos de verdade foi exercida no app real, do criar ao excluir:
  // adendos/f0/verificacao-final.md, roteiro, passos 2 a 14.
});
