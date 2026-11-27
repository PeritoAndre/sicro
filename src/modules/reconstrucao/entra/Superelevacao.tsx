/**
 * F4 (contrato-f4, (j)): o lado da superelevação junto do campo "Superelevação" da guinada e da curva. Pelo sinal do
 * centro informado (valor, média ou mais provável): > 0 → ícone com nome `GUINADA.paraDentro` e o texto
 * `GUINADA.dentro`; < 0 → `GUINADA.paraFora` / `GUINADA.fora`; 0 ou vazio → nada. Sem conta: só o sinal do que o
 * perito digitou. Esqueleto da abertura; dono: T9.
 */

import type { Distribuicao } from "@domain/reconstrucao";

export interface SuperelevacaoProps {
  distribuicao: Distribuicao | null;
}

export function Superelevacao(_props: SuperelevacaoProps) {
  return null;
}
