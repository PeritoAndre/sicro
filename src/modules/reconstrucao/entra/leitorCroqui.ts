/**
 * Leitor do croqui: o que um croqui viário com escala tem de medida de comprimento, como geometria para o Rust
 * (contrato-f0.md, (c) regra do croqui). Usa o Croqui Engine (`engine/`); o comprimento que vale é o que o Rust
 * calcula dos pontos. Dono: T2. Função vazia da abertura.
 *
 * - cota (`measurement`): os dois pontos `p1`, `p2`;
 * - vestígio (`trace` de frenagem, derrapagem, arrasto, sulcagem ou ranhura): os pontos de `traceGeom(p0, p1, bend)`;
 * - linha (`line`): os vértices de `points`.
 * Objeto oculto entra; sem escala (`doc.scale == null`) a lista vem vazia.
 */

import type { LeituraCroqui } from "@domain/reconstrucao";
import type { SicroCroquiDoc } from "@modules/croqui/engine";

/** Medida oferecida: a leitura para o Rust e o texto da lista (rótulo do objeto e o comprimento como o croqui mostra). */
export interface MedidaDoCroqui {
  leitura: LeituraCroqui;
  /** "F1 · 27,5 m": rótulo e `formatMeasurement` do croqui. */
  resumo: string;
}

export function medidasDoCroqui(_croquiId: string, _doc: SicroCroquiDoc): MedidaDoCroqui[] {
  throw new Error("nao_implementado: leitorCroqui.medidasDoCroqui");
}
