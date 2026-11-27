/**
 * Estado da Reconstrução: modelos, biblioteca, lista do caso e o cálculo aberto. Só o que veio do Rust mora aqui
 * (seleção e campos em edição ficam nos componentes). Toda mudança do cálculo passa por `commands.reconstrucaoSalvar`,
 * que recalcula e devolve o `CalculoAberto` novo. A interface é o contrato entre as três partes da tela (contrato-f0.md, (j)).
 * Dono: T1.
 *
 * Regras de toda ação que chama comando (contrato-f0.md, (j) T1):
 * - uma por vez: com `ocupado` a ação é recusada (a promessa rejeita com `Error("ocupado")`) e nada muda;
 * - a resposta de `criar`, `salvar` e `duplicar` é o `CalculoAberto` inteiro e vai para `aberto` (documento, origens
 *   e avisos de estado novos); a lista é recarregada;
 * - erro de comando vai para `erro` (`codigoDoErro`) e a promessa rejeita (`Error("<código>[: detalhe]")`); erro
 *   `revisao` ou `ciencia` reabre o cálculo.
 */

import { create } from "zustand";
import { commands } from "@core/commands";
import { toSicroError, type SicroError } from "@core/errors";
import type {
  Aviso,
  Biblioteca,
  CalculoAberto,
  CalculoDoc,
  Comparacao,
  Condicao,
  ConfigCalculo,
  DescricaoModelo,
  EntradaLida,
  EntradaVinculada,
  MedidasDisponiveis,
  PedidoLeitura,
  RelatorioGerado,
  ResumoCalculo,
} from "@domain/reconstrucao";
import { cienciaDe, codigoDoErro, comEntrada, modeloDe, pedidoSalvar, periciaisPendentes, semEntrada, type ErroReconstrucao, type MudancaDeItens } from "../documento";

export interface ReconstrucaoState {
  modelos: DescricaoModelo[];
  biblioteca: Biblioteca | null;
  lista: ResumoCalculo[];
  /** Cálculo aberto no painel central. */
  aberto: CalculoAberto | null;
  /** Medidas do caso oferecidas ao cálculo aberto (vídeo e outros cálculos). */
  medidas: MedidasDisponiveis | null;
  /** Resultado do último "Refazer" do cálculo aberto. */
  refeito: Comparacao | null;
  /** Há comando em curso. */
  ocupado: boolean;
  erro: ErroReconstrucao | null;

  /** Modelos e biblioteca (uma vez) e a lista do caso. */
  carregar(workspacePath: string): Promise<void>;
  /** Cria o cálculo com o título do modelo e abre. */
  criar(workspacePath: string, modeloId: string): Promise<void>;
  /** `reconstrucaoAbrir` e `reconstrucaoMedidas` do cálculo: enche `aberto` e `medidas`; limpa `refeito`. */
  abrir(workspacePath: string, id: string): Promise<void>;
  fechar(): void;
  renomear(workspacePath: string, titulo: string): Promise<void>;
  /** Troca (ou acrescenta) a entrada de mesma chave e item, grava e recalcula. */
  definirEntrada(workspacePath: string, entrada: EntradaVinculada): Promise<void>;
  /** Tira a entrada: volta ao padrão do modelo, ou fica faltando. */
  removerEntrada(workspacePath: string, chave: string, item?: number): Promise<void>;
  /** F1: grava de uma vez a mudança de itens de um grupo (acrescentar, tirar, ordem, tipo: `documento.comItemNovo`…),
   *  calculada sobre o documento aberto na hora de gravar. */
  definirItens(workspacePath: string, mudar: (modelo: DescricaoModelo, doc: CalculoDoc) => MudancaDeItens): Promise<void>;
  /** Lê uma medida da origem (não grava): o editor da entrada mostra antes de aplicar. */
  lerOrigem(workspacePath: string, pedido: PedidoLeitura): Promise<EntradaLida>;
  definirIteracoes(workspacePath: string, n: number): Promise<void>;
  /** Semente do Monte Carlo (inteiro de 0 a `SEMENTE_MAX`): quem refaz um cálculo a partir do PDF informa a dele. */
  definirSemente(workspacePath: string, semente: number): Promise<void>;
  /** `null` tira a condição de mesma chave. */
  definirCondicao(workspacePath: string, chave: string, condicao: Condicao | null): Promise<void>;
  /** Ciência do aviso pericial (do resultado ou de estado): acrescenta `cienciaDe(aviso)` às ciências e grava. */
  darCiencia(workspacePath: string, aviso: Aviso): Promise<void>;
  excluir(workspacePath: string, id: string): Promise<void>;
  /** Cria a cópia (semente nova) e abre. */
  duplicar(workspacePath: string, id: string): Promise<void>;
  /** Refaz o cálculo aberto e guarda a comparação em `refeito`. */
  refazer(workspacePath: string): Promise<void>;
  /** Gera o PDF do cálculo aberto. */
  relatorio(workspacePath: string): Promise<RelatorioGerado>;
  limparErro(): void;
}

export const ESTADO_INICIAL = {
  modelos: [],
  biblioteca: null,
  lista: [],
  aberto: null,
  medidas: null,
  refeito: null,
  ocupado: false,
  erro: null,
} satisfies Partial<ReconstrucaoState>;

/** Erro da própria store, no formato do Rust (lido pelo mesmo `codigoDoErro`). */
const falha = (codigo: string): SicroError => ({ kind: "validation", message: `validation error: ${codigo}` });

const textoDoErro = (e: ErroReconstrucao) => (e.detalhe ? `${e.codigo}: ${e.detalhe}` : e.codigo);

/** As pendências que a linha da lista deveria contar (como `listar_com_estado_impl`: as de estado só no calculado). */
const pendentesDaLinha = ({ doc, avisos }: CalculoAberto) => periciaisPendentes(doc, doc.estado === "calculado" ? avisos : []).length;

export const useReconstrucaoStore = create<ReconstrucaoState>((set, get) => {
  /** Abre o cálculo que o comando devolveu, com as medidas do caso para ele. */
  async function mostrar(ws: string, aberto: CalculoAberto) {
    const medidas = await commands.reconstrucaoMedidas(ws, aberto.doc.id);
    set({ aberto, medidas, refeito: null });
  }

  async function recarregarLista(ws: string) {
    set({ lista: await commands.reconstrucaoListar(ws) });
  }

  /** Uma ação por vez; o erro vai para `erro` e a promessa rejeita. */
  async function executar<T>(ws: string, f: () => Promise<T>): Promise<T> {
    if (get().ocupado) throw new Error("ocupado");
    const antes = get().aberto?.doc.id ?? null;
    set({ ocupado: true, erro: null });
    try {
      return await f();
    } catch (e) {
      const erro = codigoDoErro(toSicroError(e));
      set({ erro });
      // outra janela gravou antes, ou o Rust viu um aviso pericial que a tela não mostra (origem alterada depois
      // de aberto): o que está na tela já não é o estado de agora
      if ((erro.codigo === "revisao" || erro.codigo === "ciencia") && antes && get().aberto?.doc.id === antes) {
        try {
          await mostrar(ws, await commands.reconstrucaoAbrir(ws, antes));
          await recarregarLista(ws);
        } catch {
          // fica o erro do comando
        }
      }
      throw new Error(textoDoErro(erro));
    } finally {
      set({ ocupado: false });
    }
  }

  function docAberto(): CalculoDoc {
    const doc = get().aberto?.doc;
    if (!doc) throw falha("calculo_ausente");
    return doc;
  }

  function modeloAberto(doc: CalculoDoc): DescricaoModelo {
    const modelo = modeloDe(get().modelos, doc);
    if (!modelo) throw falha("modelo_desconhecido");
    return modelo;
  }

  /** Grava o documento aberto com as mudanças; a resposta substitui `aberto`. */
  function salvar(ws: string, mudancas: (doc: CalculoDoc) => Parameters<typeof pedidoSalvar>[1]) {
    return executar(ws, async () => {
      const doc = docAberto();
      const aberto = await commands.reconstrucaoSalvar(ws, pedidoSalvar(doc, mudancas(doc)));
      // fechado enquanto gravava: não reabre
      if (get().aberto?.doc.id === doc.id) set({ aberto, refeito: null });
      await recarregarLista(ws);
    });
  }

  const comConfig = (doc: CalculoDoc, config: Partial<ConfigCalculo>) => ({ config: { ...doc.config, ...config } });

  return {
    ...ESTADO_INICIAL,

    carregar: (ws) =>
      executar(ws, async () => {
        set({ lista: [] });
        if (get().modelos.length === 0) set({ modelos: await commands.reconstrucaoModelos() });
        if (!get().biblioteca) set({ biblioteca: await commands.reconstrucaoBiblioteca() });
        await recarregarLista(ws);
      }),

    criar: (ws, modeloId) =>
      executar(ws, async () => {
        // o título da versão em que o Rust cria (a mais nova)
        const versoes = get().modelos.filter((m) => m.id === modeloId);
        const titulo = versoes.reduce<DescricaoModelo | null>((a, m) => (a && a.versao >= m.versao ? a : m), null)?.titulo ?? "";
        await mostrar(ws, await commands.reconstrucaoCriar(ws, { modelo_id: modeloId, titulo }));
        await recarregarLista(ws);
      }),

    abrir: (ws, id) =>
      executar(ws, async () => {
        const aberto = await commands.reconstrucaoAbrir(ws, id);
        await mostrar(ws, aberto);
        // F3, P-2: origem alterada ou restaurada por fora; a linha da lista conta outras pendências: recarrega
        const linha = get().lista.find((r) => r.id === aberto.doc.id);
        if (linha && linha.pendentes !== pendentesDaLinha(aberto)) await recarregarLista(ws);
      }),

    fechar: () => set({ aberto: null, medidas: null, refeito: null }),

    renomear: (ws, titulo) => salvar(ws, () => ({ titulo })),

    definirEntrada: (ws, entrada) => salvar(ws, (doc) => ({ entradas: comEntrada(modeloAberto(doc), doc.entradas, entrada) })),

    removerEntrada: (ws, chave, item = 0) => salvar(ws, (doc) => ({ entradas: semEntrada(modeloAberto(doc), doc.entradas, chave, item) })),

    definirItens: (ws, mudar) =>
      salvar(ws, (doc) => {
        const m = mudar(modeloAberto(doc), doc);
        return { entradas: m.entradas, ciencias: m.ciencias, config: m.config };
      }),

    lerOrigem: (ws, pedido) => executar(ws, () => commands.reconstrucaoLerOrigem(ws, pedido)),

    definirIteracoes: (ws, n) => salvar(ws, (doc) => comConfig(doc, { n })),

    definirSemente: (ws, semente) => salvar(ws, (doc) => comConfig(doc, { semente })),

    definirCondicao: (ws, chave, condicao) =>
      salvar(ws, (doc) => {
        const atuais = doc.config.condicoes ?? [];
        const condicoes = !condicao
          ? atuais.filter((c) => c.chave !== chave)
          : atuais.some((c) => c.chave === chave)
            ? atuais.map((c) => (c.chave === chave ? condicao : c))
            : [...atuais, condicao];
        return comConfig(doc, { condicoes });
      }),

    darCiencia: (ws, aviso) => salvar(ws, (doc) => ({ ciencias: [...(doc.ciencias ?? []), cienciaDe(aviso)] })),

    excluir: (ws, id) =>
      executar(ws, async () => {
        await commands.reconstrucaoExcluir(ws, id);
        if (get().aberto?.doc.id === id) set({ aberto: null, medidas: null, refeito: null });
        await recarregarLista(ws);
      }),

    duplicar: (ws, id) =>
      executar(ws, async () => {
        await mostrar(ws, await commands.reconstrucaoDuplicar(ws, id));
        await recarregarLista(ws);
      }),

    refazer: (ws) =>
      executar(ws, async () => {
        set({ refeito: await commands.reconstrucaoRefazer(ws, docAberto().id) });
      }),

    relatorio: (ws) => executar(ws, () => commands.reconstrucaoRelatorio(ws, docAberto().id)),

    limparErro: () => set({ erro: null }),
  };
});
