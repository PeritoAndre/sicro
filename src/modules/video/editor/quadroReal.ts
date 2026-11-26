/**
 * Número do quadro exibido (contado de 1, na ordem do `ffmpeg -fps_mode passthrough`) e o pts dele, pela tabela de
 * quadros da Edição (espelho de `video/quadro_real.rs`). Só a tabela do decodificador dá número exato; sem ela, a
 * estimativa pela taxa, marcada "≈".
 */

import type { TabelaQuadros } from "@domain/edicao";
import type { VideoStoryboardFrame } from "@domain/video";
import { exibido, nQuadros, ptsDaTabela, tempoDoQuadro } from "@modules/edicao/modelo/tempo";

export interface QuadroMostrado {
  numero: number;
  /** Na base da tabela; null na estimativa. */
  pts: number | null;
  /** Tempo do quadro (s); na estimativa, o próprio instante. */
  pts_s: number;
  exato: boolean;
}

export const tabelaExata = (tab: TabelaQuadros) => tab.origem === "decodificador";

/** Quadro exibido em `t` (maior pts ≤ t, com meio tick de folga). Antes do 1º, o 1º; depois do último, o último. */
export function quadroExibido(tab: TabelaQuadros, t: number): QuadroMostrado | null {
  if (!Number.isFinite(t)) return null;
  const j = exibido(tab, t);
  return { numero: j + 1, pts: ptsDaTabela(tab)[j] as number, pts_s: tempoDoQuadro(tab, j), exato: tabelaExata(tab) };
}

/** Quadro de número `n` (de 1); null fora de 1..n. */
export function quadroPeloNumero(tab: TabelaQuadros, n: number): QuadroMostrado | null {
  if (!Number.isInteger(n) || n < 1 || n > nQuadros(tab)) return null;
  return { numero: n, pts: ptsDaTabela(tab)[n - 1] as number, pts_s: tempoDoQuadro(tab, n - 1), exato: tabelaExata(tab) };
}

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

/** O que a tela mostra no instante `t`: pela tabela, se houver; senão a estimativa. */
export function quadroNoInstante(tab: TabelaQuadros | null, t: number, fps: number | null | undefined, inicio = 0): QuadroMostrado | null {
  if (tab) return quadroExibido(tab, t);
  const n = estimarQuadro(t, fps, inicio);
  return n == null ? null : { numero: n, pts: null, pts_s: t, exato: false };
}

/** Instante do quadro `n` para "ir para": pela tabela, se houver; senão a estimativa. */
export function instanteDoQuadro(tab: TabelaQuadros | null, n: number, fps: number | null | undefined, inicio = 0): number | null {
  return tab ? (quadroPeloNumero(tab, n)?.pts_s ?? null) : tempoEstimado(n, fps, inicio);
}

/**
 * Quadro de um registro do storyboard. A tabela do decodificador manda (vale também para os antigos, gravados com
 * a estimativa); sem ela, o número real gravado na coleta; senão a tabela de pacotes ou a estimativa, com "≈".
 * Registro sem número gravado (realce) continua sem número.
 */
export function quadroDoRegistro(f: VideoStoryboardFrame, tab: TabelaQuadros | null, fps: number | null | undefined, inicio = 0): QuadroMostrado | null {
  if (f.observed_frame_index == null) return null;
  const t = f.actual_timestamp_s ?? f.requested_timestamp_s;
  if (tab && tabelaExata(tab)) return quadroExibido(tab, t);
  if (!f.frame_index_is_estimated) return { numero: f.observed_frame_index, pts: f.pts, pts_s: t, exato: true };
  return quadroNoInstante(tab, t, fps, inicio);
}

/** "563" ou "≈ 579". */
export const textoDoNumero = (q: QuadroMostrado) => (q.exato ? String(q.numero) : `≈ ${q.numero}`);
