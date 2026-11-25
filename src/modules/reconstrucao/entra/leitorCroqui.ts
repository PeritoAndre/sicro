/**
 * Leitor do croqui: o que um croqui viário com escala tem de medida de comprimento, como geometria para o Rust
 * (contrato-f0.md, (c) regra do croqui e (d) D-C). Usa o Croqui Engine (`engine/`); a distância que vale é a que
 * o Rust calcula dos pontos. Dono: T2. Funções vazias da abertura.
 *
 * - cota (`measurement`): os dois pontos `p1`, `p2`;
 * - vestígio (`trace` de frenagem, derrapagem, arrasto, sulcagem ou ranhura): os pontos de `traceGeom(p0, p1, bend)`;
 * - linha (`line`): os vértices de `points`.
 * Objeto oculto entra; sem escala (`doc.scale == null`) a lista vem vazia.
 *
 * `pontos` é sempre o traçado inteiro: o leitor nunca encurta a geometria (o desconto do entre-eixos é feito no
 * Rust, uma vez). `marcas` = o parâmetro `rodas` do vestígio de frenagem (1, 2 ou 4); `null` em todo outro objeto.
 * `medidasDoCroqui` devolve cada leitura com `medida: { tipo: "tracado" }`; quem troca para "descontado" é o seletor.
 */

import type { LeituraCroqui, MedidaCroqui } from "@domain/reconstrucao";
import type { SicroCroquiDoc } from "@modules/croqui/engine";

/** Medida oferecida: a leitura para o Rust e o texto da lista (rótulo do objeto e o comprimento como o croqui mostra). */
export interface MedidaDoCroqui {
  leitura: LeituraCroqui;
  /** "F1 · 27,5 m": rótulo e `formatMeasurement` do croqui (o comprimento do traçado). */
  resumo: string;
}

export function medidasDoCroqui(_croquiId: string, _doc: SicroCroquiDoc): MedidaDoCroqui[] {
  throw new Error("nao_implementado: leitorCroqui.medidasDoCroqui");
}

/**
 * "Ler de novo": a leitura do mesmo objeto no croqui como está agora, com a mesma `medida` (a escolha e o
 * entre-eixos gravados na cópia). `null` se o objeto não existe mais no croqui (a linha mostra "Origem não
 * encontrada" e a entrada fica como está).
 */
export function releituraDoCroqui(_croquiId: string, _doc: SicroCroquiDoc, _objetoId: string, _medida: MedidaCroqui): LeituraCroqui | null {
  throw new Error("nao_implementado: leitorCroqui.releituraDoCroqui");
}
