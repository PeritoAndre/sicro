/**
 * F2: as duas distâncias numa régua comum (contrato-f2, (h)): DR e DNE, cada uma com o caso central e o intervalo de
 * 95 % (percentis 2,5 e 97,5 das saídas `dr` e `dne`). Posição = regra de três sobre `v`; texto = `t`. Dono: T6.
 */

import type { ResultadoSaida } from "@domain/reconstrucao";

export interface DrDneProps {
  dr: ResultadoSaida;
  dne: ResultadoSaida;
}

export function DrDne(_props: DrDneProps) {
  return null;
}
