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
  DescricaoGrupo,
  DescricaoModelo,
  DescricaoSaida,
  EntradaResumo,
  EntradaVinculada,
  EstadoOrigem,
  LinhaBalanco,
  MedidaCroqui,
  PedidoSalvar,
  PontoDeVirada,
  ResultadoCondicao,
  ResultadoCenario,
  ResultadoSaida,
  SituacaoOrigem,
} from "@domain/reconstrucao";

/** Chave da condição do campo "Limite". */
export const CONDICAO_LIMITE = "limite";
/** Chave do cenário que é o cálculo como está. */
export const CENARIO_BASE = "base";
/** F2: chave da condição de evitabilidade que o Rust acrescenta (`calculo::CONDICAO_EVITAVEL`). */
export const CONDICAO_EVITAVEL = "evitavel";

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

/** F3: momentum em 2D (conclusão `momentum`): duas saídas principais, a velocidade de cada veículo no impacto. */
export const ehMomentum = (modelo: DescricaoModelo): boolean => modelo.conclusao === "momentum";

/** F3: todas as saídas principais do cenário base, de todos os itens, na ordem do resultado (a canônica), com a
 *  descrição: o espelho de `calculo::saidas_principais`. Na F0 à F2, uma só (a de `resultadoPrincipal`). */
export function resultadosPrincipais(modelo: DescricaoModelo, doc: CalculoDoc): { descricao: DescricaoSaida; saida: ResultadoSaida }[] {
  const base = cenarioBase(doc);
  if (!base) return [];
  const lista: { descricao: DescricaoSaida; saida: ResultadoSaida }[] = [];
  for (const saida of base.saidas) {
    const descricao = modelo.saidas.find((d) => d.chave === saida.chave && d.papel === "principal");
    if (descricao) lista.push({ descricao, saida });
  }
  return lista;
}

/** F4: id do modelo da guinada (`reconstrucao::modelos::guinada::ID`). */
export const MODELO_GUINADA = "velocidade_guinada";

/** F4 (contrato-f4, (e)): a medida do croqui que a entrada pede, espelho de `modelos::medida_aceita`: "corda" e
 *  "flecha" nas entradas `c` e `m` da guinada; `null` = comprimento (traçado, ou descontado na marca de 4 rodas). */
export function medidaPedida(modeloId: string, chave: string): Extract<MedidaCroqui, { tipo: "corda" | "flecha" }> | null {
  if (modeloId !== MODELO_GUINADA) return null;
  return chave === "c" ? { tipo: "corda" } : chave === "m" ? { tipo: "flecha" } : null;
}

/** F5: ids dos modelos da energia de deformação e do ΔV (`reconstrucao::modelos::{energia, delta_v}`). */
export const MODELO_ENERGIA = "energia_deformacao";
export const MODELO_ENERGIA_ENSAIO = "energia_deformacao_ensaio";
export const MODELO_DELTA_V = "delta_v_energia";
/** Fecho F5 (pendência 1): os modelos de duas principais cujo destaque na lista vem do Rust como "Veículo 1 … ·
 *  Veículo 2 …" (`calculo::destaque_na_lista`): o momentum em ângulo (`modelos::momentum_plano::ID`) e o ΔV. */
export const MODELO_MOMENTUM_PLANO = "momentum_plano";
export const DESTAQUE_POR_VEICULO: readonly string[] = [MODELO_MOMENTUM_PLANO, MODELO_DELTA_V];
/** F5: grupo das estações do perfil de esmagamento (`energia::GRUPO`; não é o `estacao` da guinada). */
export const GRUPO_ESTACAO_DANO = "estacao_dano";

/** F2: o modelo responde "Seria evitável na velocidade regulamentar?" (conclusão `evitabilidade`). */
export const ehEvitabilidade = (modelo: DescricaoModelo): boolean => modelo.conclusao === "evitabilidade";

/** F2: a probabilidade do critério de evitabilidade no cenário base (`null` fora desse modelo ou sem resultado). */
export function probabilidadeEvitavel(doc: CalculoDoc): ResultadoCondicao | null {
  return cenarioBase(doc)?.probabilidades.find((p) => p.chave === CONDICAO_EVITAVEL) ?? null;
}

/** F2: os pontos de virada do critério de evitabilidade, na ordem do resultado. */
export function viradasEvitavel(doc: CalculoDoc): PontoDeVirada[] {
  return cenarioBase(doc)?.viradas.filter((v) => v.condicao === CONDICAO_EVITAVEL) ?? [];
}

/**
 * F2: de que lado do valor central da entrada fica o ponto de virada (só compara dois números vindos do Rust, na
 * mesma unidade: `valor.v` da virada e `central.v` do resumo da entrada). `null` sem valor, sem a entrada ou igual.
 */
export function ladoDaVirada(v: PontoDeVirada, entradas: readonly EntradaResumo[]): "acima" | "abaixo" | null {
  const e = entradas.find((x) => x.chave === v.chave && (x.item ?? 0) === (v.item ?? 0));
  if (!v.valor || !e || v.valor.v === e.central.v) return null;
  return v.valor.v > e.central.v ? "acima" : "abaixo";
}

/**
 * F2 (crítica): o lado da resposta, a mesma regra de `calculo::lado_da_resposta` (inteiros vindos do Rust):
 * "para" com k/M ≥ 97,5 %, "nao_para" com k/M ≤ 2,5 %, "indefinido" entre os dois ou sem iteração válida.
 * Fecho (Q-F2-10): com a `margem` sem incerteza, o sinal estrito do central (exatamente 0 → "indefinido").
 */
export function ladoDaResposta(p: ResultadoCondicao, margem?: Pick<ResultadoSaida, "central" | "desvio">): "para" | "nao_para" | "indefinido" {
  if (margem && margem.desvio.v === 0) return margem.central.v > 0 ? "para" : margem.central.v < 0 ? "nao_para" : "indefinido";
  const { favoraveis: k, validas: m } = p;
  if (m === 0) return "indefinido";
  return 40 * k >= 39 * m ? "para" : 40 * k <= m ? "nao_para" : "indefinido";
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

// ---------------------------------------------------------------------------
// F1: grupos repetíveis com tipos de item (trechos). A regra do tipo é a de `reconstrucao::modelo::tipo_do_item`;
// renumerar itens leva junto as ciências e as condições que citam o item. Dono: abertura da F1.

/** O que uma operação de item muda no documento (vai para `pedidoSalvar`). */
export interface MudancaDeItens {
  entradas: EntradaVinculada[];
  ciencias: Ciencia[];
  config: ConfigCalculo;
}

export function grupoDe(modelo: DescricaoModelo, chave: string): DescricaoGrupo | null {
  return modelo.grupos.find((g) => g.chave === chave) ?? null;
}

const doGrupo = (modelo: DescricaoModelo, grupo: string, chave: string) => modelo.entradas.some((d) => d.chave === chave && d.grupo === grupo);
const saidaDoGrupo = (modelo: DescricaoModelo, grupo: string, chave: string) => modelo.saidas.some((s) => s.chave === chave && s.grupo === grupo);

/** Itens do grupo no documento: o maior item citado + 1, no mínimo o `min` (como `calculo::forma_de`). */
export function contagemDeItens(modelo: DescricaoModelo, entradas: readonly EntradaVinculada[], grupo: string): number {
  const g = grupoDe(modelo, grupo);
  if (!g) return 0;
  const n = entradas.filter((e) => doGrupo(modelo, grupo, e.chave)).reduce((m, e) => Math.max(m, (e.item ?? 0) + 1), 0);
  return n < g.min || n > g.max ? g.min : n;
}

/** Índice do tipo do item: o primeiro tipo cujas entradas com padrão estão todas no item; nenhum casa → 0. */
export function tipoDoItem(modelo: DescricaoModelo, entradas: readonly EntradaVinculada[], grupo: string, item: number): number {
  const tipos = grupoDe(modelo, grupo)?.tipos ?? [];
  const presentes = new Set(entradas.filter((e) => (e.item ?? 0) === item && doGrupo(modelo, grupo, e.chave)).map((e) => e.chave));
  const comPadrao = (c: string) => descricaoDaEntrada(modelo, c)?.padrao != null;
  const i = tipos.findIndex((t) => t.entradas.filter(comPadrao).every((c) => presentes.has(c)));
  return i < 0 ? 0 : i;
}

/** Descrições das entradas que o item do tipo `tipo` tem, na ordem da descrição (grupo sem tipos: todas). */
export function entradasDoTipo(modelo: DescricaoModelo, grupo: string, tipo: number): DescricaoEntrada[] {
  const t = grupoDe(modelo, grupo)?.tipos?.[tipo];
  return modelo.entradas.filter((d) => d.grupo === grupo && (!t || t.entradas.includes(d.chave)));
}

/** "<rótulo> · <rótulo do grupo> <item + 1>" no grupo; fora dele, o rótulo (`modelo::rotulo_da_entrada`). */
export function rotuloDaEntrada(modelo: DescricaoModelo, chave: string, item = 0): string {
  const d = descricaoDaEntrada(modelo, chave);
  if (!d) return chave;
  const g = d.grupo ? grupoDe(modelo, d.grupo) : null;
  return g ? `${d.rotulo} · ${g.rotulo} ${item + 1}` : d.rotulo;
}

/** O mesmo de `rotuloDaEntrada` para uma saída (`modelo::rotulo_da_saida`). */
export function rotuloDaSaida(modelo: DescricaoModelo, chave: string, item = 0): string {
  const s = modelo.saidas.find((x) => x.chave === chave);
  if (!s) return chave;
  const g = s.grupo ? grupoDe(modelo, s.grupo) : null;
  return g ? `${s.rotulo} · ${g.rotulo} ${item + 1}` : s.rotulo;
}

/** As entradas com padrão do tipo, no item, na procedência `padrao`. */
function padroesDoItem(modelo: DescricaoModelo, grupo: string, tipo: number, item: number): EntradaVinculada[] {
  return entradasDoTipo(modelo, grupo, tipo).flatMap((d) =>
    d.padrao ? [{ chave: d.chave, item, unidade: d.padrao.unidade, distribuicao: d.padrao.distribuicao, procedencia: { tipo: "padrao" as const } }] : [],
  );
}

/** Renumera os itens do grupo por `novo(item)` (`null` = o item sai), nas entradas, nas ciências e nas condições. */
function renumerar(modelo: DescricaoModelo, doc: CalculoDoc, grupo: string, novo: (item: number) => number | null): MudancaDeItens {
  const entradas: EntradaVinculada[] = [];
  for (const e of doc.entradas) {
    if (!doGrupo(modelo, grupo, e.chave)) entradas.push(e);
    else {
      const n = novo(e.item ?? 0);
      if (n != null) entradas.push({ ...e, item: n });
    }
  }
  const ciencias: Ciencia[] = [];
  for (const c of doc.ciencias ?? []) {
    if (c.chave == null || !doGrupo(modelo, grupo, c.chave)) ciencias.push(c);
    else {
      const n = novo(c.item ?? 0);
      if (n != null) ciencias.push({ ...c, item: n });
    }
  }
  const condicoes = [];
  for (const c of doc.config.condicoes ?? []) {
    if (!saidaDoGrupo(modelo, grupo, c.saida)) condicoes.push(c);
    else {
      const n = novo(c.item ?? 0);
      if (n != null) condicoes.push({ ...c, item: n });
    }
  }
  return { entradas: ordenadas(modelo, entradas), ciencias, config: { ...doc.config, condicoes } };
}

/** Ordem canônica: fora de grupo na ordem da descrição; depois por grupo, item e descrição. */
function ordenadas(modelo: DescricaoModelo, entradas: readonly EntradaVinculada[]): EntradaVinculada[] {
  const chave = (e: EntradaVinculada): [number, number, number, number] => {
    const i = modelo.entradas.findIndex((d) => d.chave === e.chave);
    const d = modelo.entradas[i];
    if (!d?.grupo) return [0, i, 0, 0];
    return [1, modelo.grupos.findIndex((g) => g.chave === d.grupo), e.item ?? 0, i];
  };
  return [...entradas].sort((a, b) => {
    const x = chave(a);
    const y = chave(b);
    for (let k = 0; k < 4; k++) if (x[k] !== y[k]) return x[k]! - y[k]!;
    return 0;
  });
}

/** Acrescenta um item do tipo `tipo` no fim do grupo, com os padrões do tipo; no teto (`max`), nada muda. */
export function comItemNovo(modelo: DescricaoModelo, doc: CalculoDoc, grupo: string, tipo: number): MudancaDeItens {
  const g = grupoDe(modelo, grupo);
  const n = contagemDeItens(modelo, doc.entradas, grupo);
  const base = renumerar(modelo, doc, grupo, (i) => i);
  if (!g || n >= g.max) return base;
  return { ...base, entradas: ordenadas(modelo, [...base.entradas, ...padroesDoItem(modelo, grupo, tipo, n)]) };
}

/** Tira o item (as entradas, as ciências e as condições dele) e renumera os seguintes; no `min`, nada muda. */
export function semItem(modelo: DescricaoModelo, doc: CalculoDoc, grupo: string, item: number): MudancaDeItens {
  const g = grupoDe(modelo, grupo);
  const n = contagemDeItens(modelo, doc.entradas, grupo);
  if (!g || n <= g.min || item < 0 || item >= n) return renumerar(modelo, doc, grupo, (i) => i);
  return renumerar(modelo, doc, grupo, (i) => (i === item ? null : i > item ? i - 1 : i));
}

/** Troca dois itens de lugar (subir e descer). */
export function trocarItens(modelo: DescricaoModelo, doc: CalculoDoc, grupo: string, a: number, b: number): MudancaDeItens {
  const n = contagemDeItens(modelo, doc.entradas, grupo);
  if (a < 0 || b < 0 || a >= n || b >= n) return renumerar(modelo, doc, grupo, (i) => i);
  return renumerar(modelo, doc, grupo, (i) => (i === a ? b : i === b ? a : i));
}

/** Entradas do item que a troca para o tipo `tipo` tira (as que o tipo novo não tem); vazio = troca sem perda. */
export function perdidasNaTroca(modelo: DescricaoModelo, doc: CalculoDoc, grupo: string, item: number, tipo: number): EntradaVinculada[] {
  const ficam = new Set(entradasDoTipo(modelo, grupo, tipo).map((d) => d.chave));
  return doc.entradas.filter((e) => (e.item ?? 0) === item && doGrupo(modelo, grupo, e.chave) && !ficam.has(e.chave) && e.procedencia.tipo !== "padrao");
}

/** Troca o tipo do item: ficam as entradas que o tipo novo tem; entram os padrões dele que faltam. As ciências do
 *  item ficam (o Rust tira as que não cobrem mais nenhum aviso). */
export function comTipoDoItem(modelo: DescricaoModelo, doc: CalculoDoc, grupo: string, item: number, tipo: number): MudancaDeItens {
  const ficam = new Set(entradasDoTipo(modelo, grupo, tipo).map((d) => d.chave));
  const base = renumerar(modelo, doc, grupo, (i) => i);
  const entradas = base.entradas.filter((e) => !doGrupo(modelo, grupo, e.chave) || (e.item ?? 0) !== item || ficam.has(e.chave));
  const faltam = padroesDoItem(modelo, grupo, tipo, item).filter((p) => !entradas.some((e) => mesmoItem(e, p.chave, item)));
  return { ...base, entradas: ordenadas(modelo, [...entradas, ...faltam]) };
}
