/**
 * Número do quadro exibido (contado de 1, na ordem do `ffmpeg -fps_mode passthrough`) e o pts dele, pela tabela de
 * quadros da Edição (espelho de `video/quadro_real.rs`). Só a tabela do decodificador dá número exato; sem ela, a
 * estimativa pela taxa, marcada "≈".
 *
 * Dois tempos: o do player (`currentTime` do WebKitGTK) vai por `quadroNaTela`, em ns sem folga; o de um quadro já
 * extraído (pts·tb com 6 casas) vai por `quadroExibido`, com meio tick de folga. A navegação (passo, "ir para",
 * clique no storyboard) mira o meio do quadro: no pts exato o WebKit às vezes mostra o anterior.
 */

import type { TabelaQuadros } from "@domain/edicao";
import type { VideoStoryboardFrame } from "@domain/video";
import { exibido, nQuadros, passoDe, ptsDaTabela, tempoDoQuadro } from "@modules/edicao/modelo/tempo";

export interface QuadroMostrado {
  numero: number;
  /** Na base da tabela; null na estimativa. */
  pts: number | null;
  /** Tempo do quadro (s); na estimativa, o próprio instante. */
  pts_s: number;
  exato: boolean;
}

export const tabelaExata = (tab: TabelaQuadros) => tab.origem === "decodificador";

const mostrado = (tab: TabelaQuadros, j: number): QuadroMostrado => ({
  numero: j + 1,
  pts: ptsDaTabela(tab)[j] as number,
  pts_s: tempoDoQuadro(tab, j),
  exato: tabelaExata(tab),
});

/** Quadro de um tempo de quadro extraído (maior pts ≤ t, com meio tick de folga). Antes do 1º, o 1º. */
export function quadroExibido(tab: TabelaQuadros, t: number): QuadroMostrado | null {
  if (!Number.isFinite(t)) return null;
  return mostrado(tab, exibido(tab, t));
}

const NS = BigInt(1e9);
/** pts em ns, pelo chão (como o GStreamer converte). */
function ptsEmNs(p: number, tab: TabelaQuadros): bigint {
  const a = BigInt(p) * BigInt(tab.tb.num) * NS;
  const b = BigInt(tab.tb.den);
  const q = a / b;
  return a % b !== BigInt(0) && a < BigInt(0) ? q - BigInt(1) : q;
}

/** Índice do quadro na tela do player em `t` (currentTime): maior pts em ns ≤ t em ns. Antes do 1º, o 1º. */
function indiceNaTela(tab: TabelaQuadros, t: number): number {
  const v = ptsDaTabela(tab);
  const alvo = BigInt(Math.round(t * 1e9));
  let [lo, hi] = [0, v.length];
  while (lo < hi) {
    const m = (lo + hi) >>> 1;
    if (ptsEmNs(v[m] as number, tab) <= alvo) lo = m + 1;
    else hi = m;
  }
  return Math.max(0, lo - 1);
}

/** Quadro na tela do player no `currentTime` `t`. */
export function quadroNaTela(tab: TabelaQuadros, t: number): QuadroMostrado | null {
  if (!Number.isFinite(t)) return null;
  return mostrado(tab, indiceNaTela(tab, t));
}

/** Quadro de número `n` (de 1); null fora de 1..n. */
export function quadroPeloNumero(tab: TabelaQuadros, n: number): QuadroMostrado | null {
  if (!Number.isInteger(n) || n < 1 || n > nQuadros(tab)) return null;
  return mostrado(tab, n - 1);
}

/** Meio do quadro j (s). */
const meioDoQuadro = (tab: TabelaQuadros, j: number) => tempoDoQuadro(tab, j) + (passoDe(tab, j) * tab.tb.num) / tab.tb.den / 2;

/** Folga (em quadros) para o instante que cai no pts por erro de ponto flutuante. */
const FOLGA = 1e-3;

/** Estimativa em taxa constante a partir do 1º quadro em `inicio`: chão((t − inicio)·fps) + 1, no mínimo 1. */
export function estimarQuadro(t: number, fps: number | null | undefined, inicio = 0): number | null {
  if (!fps || !Number.isFinite(fps) || fps <= 0 || !Number.isFinite(t)) return null;
  return Math.max(1, Math.floor((t - inicio) * fps + FOLGA) + 1);
}

/** Inverso de `estimarQuadro`: início do quadro `n` em taxa constante. */
export function tempoEstimado(n: number, fps: number | null | undefined, inicio = 0): number | null {
  if (!fps || !Number.isFinite(fps) || fps <= 0 || !Number.isInteger(n) || n < 1) return null;
  return inicio + (n - 1) / fps;
}

/** A menos disso (s) do início de um quadro, a tela pode mostrar o vizinho (MKV no pts exato: o anterior). */
const BORDA = 1e-3;

/** O que a tela do player mostra no `currentTime` `t`: pela tabela, se houver, com "≈" perto da borda de dois
 *  quadros; senão a estimativa. */
export function quadroNoInstante(tab: TabelaQuadros | null, t: number, fps: number | null | undefined, inicio = 0): QuadroMostrado | null {
  if (tab) {
    const q = quadroNaTela(tab, t);
    if (!q) return null;
    const perto = (j: number) => j > 0 && j < nQuadros(tab) && Math.abs(t - tempoDoQuadro(tab, j)) < BORDA;
    return perto(q.numero - 1) || perto(q.numero) ? { ...q, exato: false } : q;
  }
  const n = estimarQuadro(t, fps, inicio);
  return n == null ? null : { numero: n, pts: null, pts_s: t, exato: false };
}

/** Onde o player vai para mostrar o quadro `n` ("ir para"): o meio dele. */
export function instanteDoQuadro(tab: TabelaQuadros | null, n: number, fps: number | null | undefined, inicio = 0): number | null {
  if (tab) return quadroPeloNumero(tab, n) ? meioDoQuadro(tab, n - 1) : null;
  const t = tempoEstimado(n, fps, inicio);
  return t == null || !fps ? null : t + 0.5 / fps;
}

/** Passo de um quadro (`dir` = ±1) a partir do que está na tela em `t`: o meio do vizinho, preso às pontas. */
export function instanteVizinho(tab: TabelaQuadros | null, t: number, dir: 1 | -1, fps: number | null | undefined, inicio = 0): number | null {
  if (!Number.isFinite(t)) return null;
  if (tab) return meioDoQuadro(tab, Math.min(nQuadros(tab) - 1, Math.max(0, indiceNaTela(tab, t) + dir)));
  const n = estimarQuadro(t, fps, inicio);
  return n == null ? null : instanteDoQuadro(null, Math.max(1, n + dir), fps, inicio);
}

/**
 * Quadro de um registro do storyboard. A tabela do decodificador manda (vale também para os antigos, gravados com
 * a estimativa): o número é o do quadro extraído, e leva "≈" quando a tela, no instante pedido, mostrava outro;
 * sem ela, o número real gravado na coleta; senão a tabela de pacotes ou a estimativa, com "≈".
 * Registro sem número gravado (realce) continua sem número.
 */
export function quadroDoRegistro(f: VideoStoryboardFrame, tab: TabelaQuadros | null, fps: number | null | undefined, inicio = 0): QuadroMostrado | null {
  if (f.observed_frame_index == null) return null;
  const t = f.actual_timestamp_s ?? f.requested_timestamp_s;
  if (tab && tabelaExata(tab)) {
    // sem o tempo do extraído, o pedido é tempo do player
    if (f.actual_timestamp_s == null) return quadroNaTela(tab, f.requested_timestamp_s);
    const q = quadroExibido(tab, t);
    return q && indiceNaTela(tab, f.requested_timestamp_s) + 1 !== q.numero ? { ...q, exato: false } : q;
  }
  if (!f.frame_index_is_estimated) return { numero: f.observed_frame_index, pts: f.pts, pts_s: t, exato: true };
  return quadroNoInstante(tab, t, fps, inicio);
}

/** Onde o player vai para mostrar o quadro de um registro: o meio dele, pela tabela; sem ela, o tempo gravado. */
export function instanteDoRegistro(f: VideoStoryboardFrame, tab: TabelaQuadros | null): number {
  const t = f.actual_timestamp_s ?? f.requested_timestamp_s;
  return tab ? meioDoQuadro(tab, exibido(tab, t)) : t;
}

/**
 * O `currentTime` do WebKitGTK é o pts do ffmpeg, salvo em MPEG-TS/PS (o GStreamer começa perto do 0: medido 0,7 s
 * num TS que começa em 1,4 s e noutro em 3602,8 s). Neles, nenhum número de quadro.
 */
export function tempoDoPlayerConfiavel(rawProbeJson: string | null | undefined): boolean {
  try {
    const nome = (JSON.parse(rawProbeJson ?? "{}") as { format?: { format_name?: unknown } })?.format?.format_name;
    return !(typeof nome === "string" && nome.split(",").some((n) => n === "mpegts" || n === "mpeg" || n === "mpegvideo"));
  } catch {
    return true;
  }
}

/** "563" ou "≈ 579". */
export const textoDoNumero = (q: QuadroMostrado) => (q.exato ? String(q.numero) : `≈ ${q.numero}`);
