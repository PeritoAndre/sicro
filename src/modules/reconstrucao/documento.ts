/**
 * Leituras puras do documento do cálculo, usadas pelas três partes da tela (lista, "o que entra", "o que sai").
 * Só procura e monta pedidos: nenhuma conta. Dono: abertura.
 */

import type { SicroError } from "@core/errors";
import type {
  Aviso,
  CalculoAberto,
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
  return cenarioBase(doc)?.entradas.find((e) => mesmoItem(e, chave, item)) ?? null;
}

export function situacaoDaOrigem(origens: readonly EstadoOrigem[], chave: string, item = 0): SituacaoOrigem | null {
  return origens.find((o) => mesmoItem(o, chave, item))?.situacao ?? null;
}

/** O valor lido da entrada (croqui, vídeo) como o Rust formatou; vazio se não há um valor só. */
export function textoLidoDaOrigem(origens: readonly EstadoOrigem[], chave: string, item = 0): string {
  return origens.find((o) => mesmoItem(o, chave, item))?.valor_texto ?? "";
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

/** Balanço de incerteza da saída (a principal) em ordem do que mais pesa (empate: a ordem do modelo). */
export function balancoOrdenado(saida: ResultadoSaida): LinhaBalanco[] {
  return saida.balanco.map((l, i) => ({ l, i })).sort((a, b) => b.l.fracao - a.l.fracao || a.i - b.i).map((x) => x.l);
}

/**
 * Problemas do documento, avisos do resultado e avisos de estado (`CalculoAberto.avisos`: origem alterada ou
 * ausente, valor fora das faixas da biblioteca), na ordem em que vieram.
 */
export function avisosDe(doc: CalculoDoc, deEstado: readonly Aviso[] = []): Aviso[] {
  return [...(doc.problemas ?? []), ...(doc.resultado?.avisos ?? []), ...deEstado];
}

const nulo = <T>(v: T | null | undefined): T | null => v ?? null;

/**
 * A ciência cobre o aviso: mesmo código, mesma entrada (chave e item) e, se o aviso conta alguma coisa (`n`), a
 * contagem não passa da que o perito viu. A mesma regra de `reconstrucao::calculo::ciente`.
 */
export function cobre(c: Ciencia, a: Aviso): boolean {
  if (c.codigo !== a.codigo || nulo(c.chave) !== nulo(a.chave) || nulo(c.item) !== nulo(a.item)) return false;
  return a.n == null || (c.n != null && c.n >= a.n);
}

/** O aviso tem ciência. Aviso que veio de um cálculo de origem (`origem`) não pede ciência aqui. */
export const ciente = (doc: CalculoDoc, a: Aviso) => a.origem != null || (doc.ciencias ?? []).some((c) => cobre(c, a));

/** A ciência do aviso, como o pedido de gravação leva (o `ciente_em` é carimbado no Rust). */
export const cienciaDe = (a: Aviso): Ciencia => ({ codigo: a.codigo, chave: nulo(a.chave), item: nulo(a.item), n: nulo(a.n), ciente_em: "" });

/** Avisos periciais sem ciência, do resultado e de estado (um por aviso: por código e por entrada). */
export function periciaisPendentes(doc: CalculoDoc, deEstado: readonly Aviso[] = []): Aviso[] {
  return [...(doc.resultado?.avisos ?? []), ...deEstado].filter((a) => a.nivel === "pericial" && a.origem == null && !ciente(doc, a));
}

/** Relatório e "Copiar conclusão" só com resultado e sem aviso pericial pendente (do resultado ou de estado). */
export const podeEmitir = (aberto: Pick<CalculoAberto, "doc" | "avisos">) =>
  aberto.doc.estado === "calculado" && aberto.doc.resultado != null && periciaisPendentes(aberto.doc, aberto.avisos).length === 0;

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
