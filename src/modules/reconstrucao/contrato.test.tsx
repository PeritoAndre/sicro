// @vitest-environment happy-dom
/**
 * Testes de contrato da abertura da F0 (front): as fixtures de forma que o Rust confere cabem nos tipos e nos
 * rótulos; as leituras do documento (`documento.ts`); os 12 comandos `reconstrucao_*` com os argumentos do Rust;
 * e a casca do módulo (sem caso e com caso). Dono: abertura / integrador.
 */

import { createElement } from "react";
import { renderToStaticMarkup } from "react-dom/server";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { Occurrence } from "@domain/occurrence";
import type { Aviso, EntradaVinculada, Nivel, Procedencia, Unidade } from "@domain/reconstrucao";
import { ENTRE_EIXOS_PADRAO_M, ESQUEMA, N_MAX, N_MIN, N_PADRAO, SEMENTE_MAX } from "@domain/reconstrucao";

const tauri = vi.hoisted(() => ({ invoke: vi.fn() }));
vi.mock("@tauri-apps/api/core", () => ({ invoke: tauri.invoke, convertFileSrc: (p: string) => p }));

import { commands } from "@core/commands";
import { desmontarTudo, montar } from "@modules/edicao/inspetor/testeTela";
import { useWorkspaceStore } from "@stores/workspaceStore";
import {
  avisosDe,
  balancoOrdenado,
  cenarioBase,
  cienciaDe,
  ciente,
  cobre,
  codigoDoErro,
  comEntrada,
  CONDICAO_LIMITE,
  descricaoDaEntrada,
  entradaDe,
  entradasQueFaltam,
  modeloDe,
  pedidoSalvar,
  periciaisPendentes,
  podeEmitir,
  resultadoPrincipal,
  resumoDaEntrada,
  semEntrada,
  situacaoDaOrigem,
} from "./documento";
import { textoDoValor, valorDoTexto } from "./entra/CampoValor";
import { ReconstrucaoModule } from "./ReconstrucaoModule";
import { ACOES, CASAS, comUnidade, ENTRA, LISTA, mensagemDe, MODULO, NIVEL, ORDEM_DAS_PERGUNTAS, PERGUNTA, PROCEDENCIA, SAI, UNIDADE } from "./rotulos";
import { ESTADO_INICIAL, useReconstrucaoStore } from "./store/reconstrucaoStore";
import { fixtures } from "./testeFixtures";

/** Todas as entradas do documento, com as das origens encadeadas. */
function todasAsEntradas(es: readonly EntradaVinculada[]): EntradaVinculada[] {
  return es.flatMap((e) => [e, ...(e.procedencia.tipo === "calculo" ? todasAsEntradas(e.procedencia.entradas) : [])]);
}

describe("fixtures de forma", () => {
  it("o documento completo traz cada procedência, com rótulo e unidade conhecidos", () => {
    const doc = fixtures.calculo();
    // CONTRATO: M-F4-6: a fixture da F0 é esquema 1; o programa lê até ESQUEMA (2 na F4)
    expect(doc.esquema).toBe(1);
    expect(doc.esquema).toBeLessThanOrEqual(ESQUEMA);
    const entradas = [...todasAsEntradas(doc.entradas), ...fixtures.lidas().map((l) => ({ chave: "", ...l }))];
    const tipos = new Set<Procedencia["tipo"]>(entradas.map((e) => e.procedencia.tipo));
    expect([...tipos].sort()).toEqual(Object.keys(PROCEDENCIA).sort());
    for (const e of entradas) expect(UNIDADE[e.unidade as Unidade]).toBeTypeOf("string");
    const distribuicoes = new Set(entradas.map((e) => e.distribuicao.tipo));
    expect([...distribuicoes].sort()).toEqual(["encadeada", "fixo", "normal", "triangular", "uniforme"]);
    // todo número de tela vem pronto: valor e texto (vírgula decimal; o menos é U+2212, nunca o hífen)
    const base = cenarioBase(doc)!;
    for (const s of base.saidas) for (const n of [s.central, s.media, s.desvio, ...Object.values(s.percentis)]) expect(n.t).toMatch(/^−?\d+(,\d+)?$/);
    expect(base.entradas.find((e) => e.chave === "theta")?.central.t).toBe("−2,00");
    // a marca de 4 rodas do croqui: o traçado inteiro e a escolha "descontado o entre-eixos" na cópia
    const d = entradaDe(doc, "d")!.procedencia;
    expect(d.tipo === "croqui" && [d.marcas, d.medida, d.tracado_m]).toEqual([4, { tipo: "descontado", entre_eixos_m: ENTRE_EIXOS_PADRAO_M, padrao: true }, 30.1]);
    const medidas = fixtures.lidas().flatMap((l) => (l.procedencia.tipo === "croqui" ? [l.procedencia.medida.tipo] : []));
    expect(medidas).toEqual(["tracado", "descontado"]);
    expect(doc.config.n).toBeGreaterThanOrEqual(N_MIN);
    expect(doc.config.n).toBeLessThanOrEqual(N_MAX);
    expect(Number.isSafeInteger(doc.config.semente) && doc.config.semente <= SEMENTE_MAX).toBe(true);
    expect(N_PADRAO).toBe(200_000);
  });

  it("modelos, lista e avisos têm rótulo", () => {
    const modelos = fixtures.modelos();
    // CONTRATO: F1 acrescenta o modelo de vários trechos (contrato-f1, (a)); M-F2-6: e a F2, o de evitabilidade; M-F3-7: e a F3, os dois de momentum; M-F4-6: e a F4, a guinada e a curva; M-F5-12: e a F5, as duas energias e o ΔV
    expect(modelos.map((m) => m.id)).toEqual([
      "frenagem_trecho_unico",
      "velocidade_trechos",
      "evitabilidade_parada",
      "momentum_plano",
      "momentum_colinear",
      "velocidade_guinada",
      "velocidade_critica_curva",
      "energia_deformacao",
      "energia_deformacao_ensaio",
      "delta_v_energia",
    ]);
    for (const m of modelos) expect(PERGUNTA[m.pergunta]).toBeTypeOf("string");
    expect(ORDEM_DAS_PERGUNTAS.every((p) => PERGUNTA[p])).toBe(true);
    const todos = [...avisosDe(fixtures.calculo(), fixtures.avisosDeEstado()), ...avisosDe(fixtures.incompleto())];
    const niveis = new Set<Nivel>(todos.map((a) => a.nivel));
    for (const n of niveis) expect(NIVEL[n]).toBeTypeOf("string");
    // a mensagem de cada aviso é a do mapa de tela (o mesmo catálogo do Rust)
    for (const a of todos) expect(mensagemDe(a.codigo)).toBe(a.mensagem);
    expect(mensagemDe("codigo_que_nao_existe")).toBe("codigo_que_nao_existe");
    expect(fixtures.resumos().filter((r) => !r.legivel)).toHaveLength(1);
    expect(fixtures.comparacoes().map((c) => c.tipo)).toEqual(["igual", "diferente", "nao_comparavel"]);
    expect(fixtures.leituras().map((l) => l.tipo)).toEqual(["croqui", "video_velocidade", "video_distancia", "calculo", "biblioteca"]);
    expect(fixtures.medidas().video.map((m) => m.medida)).toEqual(["velocidade", "distancia"]);
    expect(fixtures.biblioteca().entradas).toHaveLength(2);
    expect(fixtures.relatorio().relativo.startsWith("Exportações/Reconstrução/")).toBe(true);
  });

  it("rótulos curtos, sem frase", () => {
    const textos = (o: unknown): string[] => (typeof o === "string" ? [o] : o && typeof o === "object" ? Object.values(o).flatMap(textos) : []);
    const todos = [MODULO, ...textos(PERGUNTA), ...textos(LISTA), ...textos(ENTRA), ...textos(PROCEDENCIA), ...textos(SAI), ...textos(ACOES), ...textos(NIVEL)];
    expect(todos.length).toBeGreaterThan(60);
    for (const t of todos) {
      expect(t.length, t).toBeLessThanOrEqual(34);
      expect(t.endsWith("."), t).toBe(false);
    }
    expect(comUnidade("113,2", "km_h")).toBe("113,2 km/h");
    expect(comUnidade("85", "pct")).toBe("85 %");
    expect(comUnidade("2,5", "grau")).toBe("2,5°");
    expect(comUnidade("0,80", "adim")).toBe("0,80");
    expect([CASAS.m, CASAS.km_h, CASAS.adim]).toEqual([2, 1, 3]);
    expect(Object.keys(CASAS).sort()).toEqual(Object.keys(UNIDADE).sort());
  });

  it("o campo de valor devolve o número como foi digitado", () => {
    // o `CampoNumero` do app arredondava estes para 0,72 e 9,81
    for (const t of ["0,725", "9,80665", "0,7255", "100", "27,5"]) {
      const v = valorDoTexto(t);
      expect(v).toBe(Number(t.replace(",", ".")));
      expect(textoDoValor(v)).toBe(t);
    }
    expect(valorDoTexto("0.8")).toBe(0.8);
    expect(valorDoTexto(" −2 ")).toBe(-2);
    expect(valorDoTexto("-2,5")).toBe(-2.5);
    expect(textoDoValor(-2.5)).toBe("−2,5");
    expect(valorDoTexto("")).toBeNull();
    expect(textoDoValor(null)).toBe("");
    for (const t of ["abc", "1,2,3", "1e3", "--1", "1 2"]) expect(valorDoTexto(t)).toBeNaN();
  });
});

describe("leituras do documento", () => {
  const doc = fixtures.calculo();
  const modelos = fixtures.modelos();
  const modelo = modeloDe(modelos, doc)!;

  it("acha modelo, entradas, resumo, origem e a saída principal", () => {
    expect(modelo.id).toBe(doc.modelo_id);
    expect(modeloDe(modelos, { modelo_id: doc.modelo_id, modelo_versao: 99 })).toBeNull();
    expect(descricaoDaEntrada(modelo, "mu")?.simbolo).toBe("μ");
    expect(entradaDe(doc, "d")?.procedencia.tipo).toBe("croqui");
    expect(entradaDe(doc, "d", 1)).toBeNull();
    expect(resumoDaEntrada(doc, "mu")?.faixa).toBe("0,7 – 0,8");
    expect(situacaoDaOrigem(fixtures.origens(), "d")).toBe("desatualizada");
    expect(situacaoDaOrigem(fixtures.origens(), "mu")).toBeNull();
    const p = resultadoPrincipal(modelo, doc)!;
    expect([p.descricao.chave, p.saida.central.t, p.saida.unidade]).toEqual(["v", "91,0", "km_h"]);
    expect(resultadoPrincipal(modelo, fixtures.incompleto())).toBeNull();
    expect(balancoOrdenado(p.saida).map((l) => l.chave)).toEqual(["mu", "v_f", "d", "theta", "eta", "g"]);
    // histograma, GUM e balanço só na saída principal; válidas, falhas, entradas e memória são do cenário
    const base = cenarioBase(doc)!;
    expect(base.saidas.map((s) => [s.chave, s.histograma != null, s.gum != null, s.balanco.length])).toEqual([
      ["v", true, true, 6],
      ["f", false, false, 0],
    ]);
    expect([base.validas, base.falhas, base.entradas.length, base.memoria.length]).toEqual([200_000, [], 6, 7]);
    expect(p.saida.balanco[0]?.sensibilidade_texto).toBe("1,04 km/h por m");
    expect(base.probabilidades[0]?.erro_padrao_texto).toBe("0,11 %");
  });

  it("avisos periciais pedem ciência antes do relatório, um por aviso", () => {
    const chaves = (as: Aviso[]) => as.map((a) => [a.codigo, a.chave ?? null]);
    expect(periciaisPendentes(doc)).toEqual([]);
    expect(podeEmitir(fixtures.aberto())).toBe(true);
    const semCiencia = { ...doc, ciencias: [] };
    expect(chaves(periciaisPendentes(semCiencia))).toEqual([
      ["nao_conferida", "mu"],
      ["grandeza_repetida", "mu"],
    ]);
    expect(podeEmitir({ doc: semCiencia, avisos: [] })).toBe(false);
    expect(podeEmitir({ doc: fixtures.incompleto(), avisos: [] })).toBe(false);
    // ciência dada num aviso não vale para outro do mesmo código em outra entrada
    const naMarca: Aviso = { nivel: "pericial", codigo: "sem_incerteza", mensagem: "Entrada sem incerteza", chave: "d", item: 0 };
    const noAtrito: Aviso = { ...naMarca, chave: "mu" };
    const comAvisos = { ...doc, resultado: { ...doc.resultado!, avisos: [...doc.resultado!.avisos, naMarca, noAtrito] } };
    const cienteDaMarca = { ...comAvisos, ciencias: [...(doc.ciencias ?? []), cienciaDe(naMarca)] };
    expect(chaves(periciaisPendentes(comAvisos))).toEqual([
      ["sem_incerteza", "d"],
      ["sem_incerteza", "mu"],
    ]);
    expect(chaves(periciaisPendentes(cienteDaMarca))).toEqual([["sem_incerteza", "mu"]]);
    expect(cienciaDe(naMarca)).toEqual({ codigo: "sem_incerteza", chave: "d", item: 0, n: null, ciente_em: "" });
    // contagem: ciente de 3 falhas não cobre 40 000
    const falhas = (n: number): Aviso => ({ nivel: "pericial", codigo: "simulacoes_fora_do_dominio", mensagem: "", n });
    expect([cobre(cienciaDe(falhas(3)), falhas(3)), cobre(cienciaDe(falhas(3)), falhas(2)), cobre(cienciaDe(falhas(3)), falhas(40_000))]).toEqual([true, true, false]);
    // aviso que veio do cálculo de origem não pede ciência aqui
    const daOrigem = doc.resultado!.avisos.filter((a) => a.origem != null);
    expect(daOrigem.length).toBeGreaterThan(0);
    expect(daOrigem.every((a) => ciente(semCiencia, a))).toBe(true);
    // aviso de estado pericial (origem alterada) também segura o relatório; o de nível aviso, não
    const comEstado = fixtures.abertoComEstado();
    expect(chaves(periciaisPendentes(comEstado.doc, comEstado.avisos))).toEqual([["origem_desatualizada", "d"]]);
    expect(podeEmitir(comEstado)).toBe(false);
    const cienteDaOrigem = { ...comEstado, doc: { ...comEstado.doc, ciencias: [...(doc.ciencias ?? []), cienciaDe(comEstado.avisos[0]!)] } };
    expect(podeEmitir(cienteDaOrigem)).toBe(true);
    expect(avisosDe(fixtures.incompleto()).map((a) => [a.codigo, a.chave])).toEqual([
      ["falta_entrada", "d"],
      ["falta_entrada", "mu"],
    ]);
    expect(entradasQueFaltam(modelo, fixtures.incompleto()).map((e) => e.chave)).toEqual(["d", "mu"]);
    expect(entradasQueFaltam(modelo, doc)).toEqual([]);
  });

  it("monta o pedido de gravação e troca entradas na ordem do modelo", () => {
    expect(pedidoSalvar(doc)).toEqual(fixtures.pedidoSalvar());
    expect(pedidoSalvar(doc, { titulo: "x" }).titulo).toBe("x");
    const novo = fixtures.incompleto();
    const d: EntradaVinculada = { chave: "d", unidade: "m", distribuicao: { tipo: "fixo", valor: 20 }, procedencia: { tipo: "informado", fonte: "" } };
    expect(comEntrada(modelo, novo.entradas, d).map((e) => e.chave)).toEqual(["d", "eta", "theta", "v_f", "g"]);
    const eta: EntradaVinculada = { chave: "eta", unidade: "pct", distribuicao: { tipo: "fixo", valor: 80 }, procedencia: { tipo: "informado", fonte: "" } };
    const trocada = comEntrada(modelo, novo.entradas, eta);
    expect(trocada.map((e) => e.chave)).toEqual(["eta", "theta", "v_f", "g"]);
    // tirar: com padrão volta ao padrão; sem padrão fica faltando
    expect(semEntrada(modelo, trocada, "eta")).toEqual(novo.entradas);
    expect(semEntrada(modelo, comEntrada(modelo, novo.entradas, d), "d")).toEqual(novo.entradas);
    expect(CONDICAO_LIMITE).toBe(doc.config.condicoes![0]!.chave);
  });

  it("lê o código do erro do Rust", () => {
    expect(codigoDoErro({ kind: "validation", message: "validation error: revisao" })).toEqual({ codigo: "revisao", detalhe: "" });
    expect(codigoDoErro({ kind: "validation", message: "validation error: nao_implementado: reconstrucao_listar" })).toEqual({
      codigo: "nao_implementado",
      detalhe: "reconstrucao_listar",
    });
    expect(codigoDoErro({ kind: "database", message: "database error: disco" })).toEqual({ codigo: "erro", detalhe: "database error: disco" });
    expect(codigoDoErro({ kind: "validation", message: "validation error: Texto solto" }).codigo).toBe("erro");
  });
});

describe("comandos reconstrucao_*", () => {
  beforeEach(() => tauri.invoke.mockReset().mockResolvedValue(null));

  it("cada método chama o comando do Rust com os argumentos dele", async () => {
    const ws = "/caso";
    const pedidoSalvarFx = fixtures.pedidoSalvar();
    const leitura = fixtures.leituras()[0]!;
    await commands.reconstrucaoModelos();
    await commands.reconstrucaoBiblioteca();
    await commands.reconstrucaoListar(ws);
    await commands.reconstrucaoCriar(ws, { modelo_id: "frenagem_trecho_unico", titulo: "t" });
    await commands.reconstrucaoAbrir(ws, "id");
    await commands.reconstrucaoSalvar(ws, pedidoSalvarFx);
    await commands.reconstrucaoExcluir(ws, "id");
    await commands.reconstrucaoDuplicar(ws, "id");
    await commands.reconstrucaoRefazer(ws, "id");
    await commands.reconstrucaoMedidas(ws, "id");
    await commands.reconstrucaoLerOrigem(ws, leitura);
    await commands.reconstrucaoRelatorio(ws, "id");
    expect(tauri.invoke.mock.calls).toEqual([
      ["reconstrucao_modelos", {}],
      ["reconstrucao_biblioteca", {}],
      ["reconstrucao_listar", { workspacePath: ws }],
      ["reconstrucao_criar", { workspacePath: ws, pedido: { modelo_id: "frenagem_trecho_unico", titulo: "t" } }],
      ["reconstrucao_abrir", { workspacePath: ws, id: "id" }],
      ["reconstrucao_salvar", { workspacePath: ws, pedido: pedidoSalvarFx }],
      ["reconstrucao_excluir", { workspacePath: ws, id: "id" }],
      ["reconstrucao_duplicar", { workspacePath: ws, id: "id" }],
      ["reconstrucao_refazer", { workspacePath: ws, id: "id" }],
      ["reconstrucao_medidas", { workspacePath: ws, id: "id" }],
      ["reconstrucao_ler_origem", { workspacePath: ws, pedido: leitura }],
      ["reconstrucao_relatorio", { workspacePath: ws, id: "id" }],
    ]);
    const metodos = Object.keys(commands).filter((k) => k.startsWith("reconstrucao"));
    // CONTRATO: F1 acrescenta `reconstrucaoResumosBiblioteca` (contrato-f1, (g))
    expect(metodos).toHaveLength(13);
  });

  it("o erro do Rust chega normalizado", async () => {
    tauri.invoke.mockRejectedValueOnce({ kind: "validation", message: "validation error: nao_implementado: reconstrucao_listar" });
    await expect(commands.reconstrucaoListar("/caso")).rejects.toMatchObject({ kind: "validation" });
  });
});

describe("casca do módulo", () => {
  // o Rust da abertura responde `nao_implementado` (T1: a tela não cai com o erro do comando)
  beforeEach(() => {
    tauri.invoke.mockReset().mockRejectedValue({ kind: "validation", message: "validation error: nao_implementado: reconstrucao" });
  });
  afterEach(() => {
    desmontarTudo();
    useWorkspaceStore.setState({ activeOccurrence: null, activeWorkspacePath: null });
    useReconstrucaoStore.setState(ESTADO_INICIAL);
  });

  it("sem caso aberto mostra a tela padrão dos módulos", () => {
    const html = renderToStaticMarkup(createElement(ReconstrucaoModule));
    expect(html).toContain("Nenhuma ocorrência aberta");
    expect(html).toContain(MODULO);
    expect(html).not.toContain('data-testid="reconstrucao"');
  });

  // tela com estado: happy-dom e o `montar` da Edição (o render de servidor só vê o estado inicial da store)
  it("com caso aberto monta a lista e o cálculo", async () => {
    useWorkspaceStore.setState({ activeOccurrence: { id: "o" } as Occurrence, activeWorkspacePath: "/caso" });
    useReconstrucaoStore.setState({ aberto: fixtures.aberto(), modelos: fixtures.modelos() });
    const tela = await montar(createElement(ReconstrucaoModule));
    const raiz = tela.raiz.querySelector('[data-testid="reconstrucao"]');
    expect(raiz).not.toBeNull();
    expect([...raiz!.children].map((e) => e.tagName)).toEqual(["ASIDE", "MAIN"]);
    expect(tela.raiz.textContent).not.toContain("Nenhuma ocorrência aberta");
  });

  it("a store nasce vazia e o erro do comando chega à store sem derrubar", async () => {
    const s = useReconstrucaoStore.getState();
    expect([s.modelos, s.lista, s.aberto, s.medidas, s.refeito, s.ocupado, s.erro]).toEqual([[], [], null, null, null, false, null]);
    await expect(s.carregar("/caso")).rejects.toThrow("nao_implementado");
    expect(useReconstrucaoStore.getState().erro?.codigo).toBe("nao_implementado");
    useReconstrucaoStore.setState({ aberto: fixtures.aberto(), modelos: fixtures.modelos() });
    await expect(s.definirSemente("/caso", 1)).rejects.toThrow("nao_implementado");
    await expect(s.darCiencia("/caso", fixtures.avisosDeEstado()[0]!)).rejects.toThrow("nao_implementado");
    useReconstrucaoStore.setState({ aberto: fixtures.aberto(), erro: { codigo: "revisao", detalhe: "" } });
    useReconstrucaoStore.getState().limparErro();
    useReconstrucaoStore.getState().fechar();
    expect([useReconstrucaoStore.getState().aberto, useReconstrucaoStore.getState().erro]).toEqual([null, null]);
  });
});
