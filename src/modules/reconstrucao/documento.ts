/**
 * Leituras puras do documento do cálculo, usadas pelas três partes da tela (lista, "o que entra", "o que sai").
 * Só procura e monta pedidos: nenhuma conta. Dono: abertura.
 */

import type { SicroError } from "@core/errors";
import type {
  Aviso,
  CalculoDoc,
  Ciencia,
  ConfigCalculo,
  DescricaoEntrada,
  DescricaoModelo,
  DescricaoSaida,
  EntradaResumo,
  EntradaVinculada,
  EstadoOrigem,
  LinhaBalanco,
  PedidoSalvar,
  ResultadoCenario,
  ResultadoSaida,
  SituacaoOrigem,
} from "@domain/reconstrucao";

/** Chave da condição do campo "Limite". */
export const CONDICAO_LIMITE = "limite";
/** Chave do cenário que é o cálculo como está. */
export const CENARIO_BASE = "base";

export interface ErroReconstrucao {
  codigo: string;
  detalhe: string;
}

/** `"validation error: revisao: 7"` → `{ codigo: "revisao", detalhe: "7" }`. Mensagem fora do padrão: código "erro". */
export function codigoDoErro(e: SicroError): ErroReconstrucao {
  const corpo = e.message.replace(/^[a-z/ ]+ error: /, "");
  const m = /^([a-z_]+)(?:: ([\s\S]*))?$/.exec(corpo);
  if (e.kind !== "validation" || !m) return { codigo: "erro", detalhe: e.message };
  return { codigo: m[1]!, detalhe: m[2] ?? "" };
}

export const mesmoItem = (a: { chave: string; item?: number }, chave: string, item = 0) => a.chave === chave && (a.item ?? 0) === item;

export function modeloDe(modelos: readonly DescricaoModelo[], doc: Pick<CalculoDoc, "modelo_id" | "modelo_versao">): DescricaoModelo | null {
  return modelos.find((m) => m.id === doc.modelo_id && m.versao === doc.modelo_versao) ?? null;
}

export function descricaoDaEntrada(modelo: DescricaoModelo, chave: string): DescricaoEntrada | null {
  return modelo.entradas.find((e) => e.chave === chave) ?? null;
}

export function entradaDe(doc: CalculoDoc, chave: string, item = 0): EntradaVinculada | null {
  return doc.entradas.find((e) => mesmoItem(e, chave, item)) ?? null;
}

export function resumoDaEntrada(doc: CalculoDoc, chave: string, item = 0): EntradaResumo | null {
  return doc.resultado?.entradas.find((e) => mesmoItem(e, chave, item)) ?? null;
}

export function situacaoDaOrigem(origens: readonly EstadoOrigem[], chave: string, item = 0): SituacaoOrigem | null {
  return origens.find((o) => mesmoItem(o, chave, item))?.situacao ?? null;
}

export function cenarioBase(doc: CalculoDoc): ResultadoCenario | null {
  return doc.resultado?.cenarios.find((c) => c.chave === CENARIO_BASE) ?? null;
}

export function saidaPrincipal(modelo: DescricaoModelo): DescricaoSaida | null {
  return modelo.saidas.find((s) => s.papel === "principal") ?? null;
}

/** A saída principal do cenário base, com a descrição dela. */
export function resultadoPrincipal(modelo: DescricaoModelo, doc: CalculoDoc): { descricao: DescricaoSaida; saida: ResultadoSaida } | null {
  const descricao = saidaPrincipal(modelo);
  const saida = descricao && cenarioBase(doc)?.saidas.find((s) => mesmoItem(s, descricao.chave));
  return descricao && saida ? { descricao, saida } : null;
}

/** Balanço de incerteza em ordem do que mais pesa (empate: a ordem do modelo). */
export function balancoOrdenado(cenario: ResultadoCenario): LinhaBalanco[] {
  return cenario.balanco.map((l, i) => ({ l, i })).sort((a, b) => b.l.fracao - a.l.fracao || a.i - b.i).map((x) => x.l);
}

/** Avisos do resultado e problemas do documento, na ordem em que vieram. */
export function avisosDe(doc: CalculoDoc): Aviso[] {
  return [...(doc.problemas ?? []), ...(doc.resultado?.avisos ?? [])];
}

export const temCiencia = (doc: CalculoDoc, codigo: string) => (doc.ciencias ?? []).some((c) => c.codigo === codigo);

/** Códigos de aviso pericial sem ciência (um por código). */
export function periciaisPendentes(doc: CalculoDoc): string[] {
  const codigos = (doc.resultado?.avisos ?? []).filter((a) => a.nivel === "pericial").map((a) => a.codigo);
  return [...new Set(codigos)].filter((c) => !temCiencia(doc, c));
}

/** Relatório e "Copiar conclusão" só com resultado e sem aviso pericial pendente. */
export const podeEmitir = (doc: CalculoDoc) => doc.estado === "calculado" && doc.resultado != null && periciaisPendentes(doc).length === 0;

/** Entradas que o modelo pede e o documento ainda não tem. */
export function entradasQueFaltam(modelo: DescricaoModelo, doc: CalculoDoc): DescricaoEntrada[] {
  return modelo.entradas.filter((e) => !e.grupo && !entradaDe(doc, e.chave));
}

/** O pedido de gravação do documento como está, com as mudanças por cima. */
export function pedidoSalvar(
  doc: CalculoDoc,
  mudancas: { titulo?: string; entradas?: EntradaVinculada[]; config?: ConfigCalculo; ciencias?: Ciencia[] } = {},
): PedidoSalvar {
  return {
    id: doc.id,
    revisao: doc.revisao,
    titulo: mudancas.titulo ?? doc.titulo,
    entradas: mudancas.entradas ?? doc.entradas,
    cenarios: doc.cenarios ?? [],
    config: mudancas.config ?? doc.config,
    ciencias: mudancas.ciencias ?? doc.ciencias ?? [],
  };
}

/** As entradas com `entrada` no lugar da de mesma chave e item (ou acrescentada), na ordem do modelo. */
export function comEntrada(modelo: DescricaoModelo, entradas: readonly EntradaVinculada[], entrada: EntradaVinculada): EntradaVinculada[] {
  const outras = entradas.filter((e) => !mesmoItem(e, entrada.chave, entrada.item ?? 0));
  const ordem = (e: EntradaVinculada) => modelo.entradas.findIndex((d) => d.chave === e.chave);
  return [...outras, entrada].sort((a, b) => ordem(a) - ordem(b) || (a.item ?? 0) - (b.item ?? 0));
}

/** As entradas sem a de `chave`/`item`; com padrão no modelo, ela volta ao padrão. */
export function semEntrada(modelo: DescricaoModelo, entradas: readonly EntradaVinculada[], chave: string, item = 0): EntradaVinculada[] {
  const padrao = descricaoDaEntrada(modelo, chave)?.padrao;
  const resto = entradas.filter((e) => !mesmoItem(e, chave, item));
  if (!padrao) return resto;
  return comEntrada(modelo, resto, { chave, item, unidade: padrao.unidade, distribuicao: padrao.distribuicao, procedencia: { tipo: "padrao" } });
}
