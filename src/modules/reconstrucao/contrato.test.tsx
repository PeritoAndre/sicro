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
import type { EntradaVinculada, Nivel, Procedencia, Unidade } from "@domain/reconstrucao";
import { ESQUEMA, N_MAX, N_MIN, N_PADRAO, SEMENTE_MAX } from "@domain/reconstrucao";

const tauri = vi.hoisted(() => ({ invoke: vi.fn() }));
vi.mock("@tauri-apps/api/core", () => ({ invoke: tauri.invoke, convertFileSrc: (p: string) => p }));

import { commands } from "@core/commands";
import { desmontarTudo, montar } from "@modules/edicao/inspetor/testeTela";
import { useWorkspaceStore } from "@stores/workspaceStore";
import {
  avisosDe,
  balancoOrdenado,
  cenarioBase,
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
import { ReconstrucaoModule } from "./ReconstrucaoModule";
import { ACOES, comUnidade, ENTRA, LISTA, MODULO, NIVEL, ORDEM_DAS_PERGUNTAS, PERGUNTA, PROCEDENCIA, SAI, UNIDADE } from "./rotulos";
import { ESTADO_INICIAL, useReconstrucaoStore } from "./store/reconstrucaoStore";
import { fixtures } from "./testeFixtures";

/** Todas as entradas do documento, com as das origens encadeadas. */
function todasAsEntradas(es: readonly EntradaVinculada[]): EntradaVinculada[] {
  return es.flatMap((e) => [e, ...(e.procedencia.tipo === "calculo" ? todasAsEntradas(e.procedencia.entradas) : [])]);
}

describe("fixtures de forma", () => {
  it("o documento completo traz cada procedência, com rótulo e unidade conhecidos", () => {
    const doc = fixtures.calculo();
    expect(doc.esquema).toBe(ESQUEMA);
    const entradas = [...todasAsEntradas(doc.entradas), ...fixtures.lidas().map((l) => ({ chave: "", ...l }))];
    const tipos = new Set<Procedencia["tipo"]>(entradas.map((e) => e.procedencia.tipo));
    expect([...tipos].sort()).toEqual(Object.keys(PROCEDENCIA).sort());
    for (const e of entradas) expect(UNIDADE[e.unidade as Unidade]).toBeTypeOf("string");
    const distribuicoes = new Set(entradas.map((e) => e.distribuicao.tipo));
    expect([...distribuicoes].sort()).toEqual(["encadeada", "fixo", "normal", "triangular", "uniforme"]);
    // todo número de tela vem pronto: valor e texto
    const base = cenarioBase(doc)!;
    for (const s of base.saidas) for (const n of [s.central, s.media, s.desvio, ...Object.values(s.percentis)]) expect(n.t).toMatch(/^-?\d+(,\d+)?$/);
    expect(doc.config.n).toBeGreaterThanOrEqual(N_MIN);
    expect(doc.config.n).toBeLessThanOrEqual(N_MAX);
    expect(Number.isSafeInteger(doc.config.semente) && doc.config.semente <= SEMENTE_MAX).toBe(true);
    expect(N_PADRAO).toBe(200_000);
  });

  it("modelos, lista e avisos têm rótulo", () => {
    const modelos = fixtures.modelos();
    expect(modelos.map((m) => m.id)).toEqual(["frenagem_trecho_unico"]);
    for (const m of modelos) expect(PERGUNTA[m.pergunta]).toBeTypeOf("string");
    expect(ORDEM_DAS_PERGUNTAS.every((p) => PERGUNTA[p])).toBe(true);
    const niveis = new Set<Nivel>([...avisosDe(fixtures.calculo()), ...avisosDe(fixtures.incompleto())].map((a) => a.nivel));
    for (const n of niveis) expect(NIVEL[n]).toBeTypeOf("string");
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
    expect(balancoOrdenado(cenarioBase(doc)!).map((l) => l.chave)).toEqual(["mu", "v_f", "d", "theta", "eta", "g"]);
  });

  it("avisos periciais pedem ciência antes do relatório", () => {
    expect(periciaisPendentes(doc)).toEqual([]);
    expect(podeEmitir(doc)).toBe(true);
    const semCiencia = { ...doc, ciencias: [] };
    expect(periciaisPendentes(semCiencia)).toEqual(["nao_conferida"]);
    expect(podeEmitir(semCiencia)).toBe(false);
    expect(podeEmitir(fixtures.incompleto())).toBe(false);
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
    expect(metodos).toHaveLength(12);
  });

  it("o erro do Rust chega normalizado", async () => {
    tauri.invoke.mockRejectedValueOnce({ kind: "validation", message: "validation error: nao_implementado: reconstrucao_listar" });
    await expect(commands.reconstrucaoListar("/caso")).rejects.toMatchObject({ kind: "validation" });
  });
});

describe("casca do módulo", () => {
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

  it("a store nasce vazia e as ações da abertura recusam sem derrubar", async () => {
    const s = useReconstrucaoStore.getState();
    expect([s.modelos, s.lista, s.aberto, s.medidas, s.refeito, s.ocupado, s.erro]).toEqual([[], [], null, null, null, false, null]);
    await expect(s.carregar("/caso")).rejects.toThrow("nao_implementado");
    useReconstrucaoStore.setState({ aberto: fixtures.aberto(), erro: { codigo: "revisao", detalhe: "" } });
    useReconstrucaoStore.getState().limparErro();
    useReconstrucaoStore.getState().fechar();
    expect([useReconstrucaoStore.getState().aberto, useReconstrucaoStore.getState().erro]).toEqual([null, null]);
  });
});
