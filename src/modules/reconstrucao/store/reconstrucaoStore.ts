/**
 * Estado da Reconstrução: modelos, biblioteca, lista do caso e o cálculo aberto. Só o que veio do Rust mora aqui
 * (seleção e campos em edição ficam nos componentes). Toda mudança do cálculo passa por `commands.reconstrucaoSalvar`,
 * que recalcula e devolve o `CalculoAberto` novo. A interface é o contrato entre as três partes da tela (contrato-f0.md, (j)).
 * Dono: T1. Na abertura as ações existem e rejeitam com `nao_implementado`.
 *
 * Regras de toda ação que chama comando (contrato-f0.md, (j) T1):
 * - uma por vez: com `ocupado` a ação é recusada (a promessa rejeita com `Error("ocupado")`) e nada muda;
 * - a resposta de `criar`, `salvar` e `duplicar` é o `CalculoAberto` inteiro e vai para `aberto` (documento, origens
 *   e avisos de estado novos); a lista é recarregada;
 * - erro de comando vai para `erro` (`codigoDoErro`) e a promessa rejeita; erro `revisao` reabre o cálculo.
 */

import { create } from "zustand";
import type {
  Aviso,
  Biblioteca,
  CalculoAberto,
  Comparacao,
  Condicao,
  DescricaoModelo,
  EntradaLida,
  EntradaVinculada,
  MedidasDisponiveis,
  PedidoLeitura,
  RelatorioGerado,
  ResumoCalculo,
} from "@domain/reconstrucao";
import type { ErroReconstrucao } from "../documento";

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

const pendente = (acao: string) => Promise.reject(new Error(`nao_implementado: reconstrucaoStore.${acao}`));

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

export const useReconstrucaoStore = create<ReconstrucaoState>((set) => ({
  ...ESTADO_INICIAL,
  carregar: () => pendente("carregar"),
  criar: () => pendente("criar"),
  abrir: () => pendente("abrir"),
  fechar: () => set({ aberto: null, medidas: null, refeito: null }),
  renomear: () => pendente("renomear"),
  definirEntrada: () => pendente("definirEntrada"),
  removerEntrada: () => pendente("removerEntrada"),
  lerOrigem: () => pendente("lerOrigem"),
  definirIteracoes: () => pendente("definirIteracoes"),
  definirSemente: () => pendente("definirSemente"),
  definirCondicao: () => pendente("definirCondicao"),
  darCiencia: () => pendente("darCiencia"),
  excluir: () => pendente("excluir"),
  duplicar: () => pendente("duplicar"),
  refazer: () => pendente("refazer"),
  relatorio: () => pendente("relatorio"),
  limparErro: () => set({ erro: null }),
}));
