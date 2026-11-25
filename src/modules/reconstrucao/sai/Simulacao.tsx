/**
 * Barra da simulação: iterações (editável, de N_MIN a N_MAX), semente (só leitura) e simulações fora do domínio
 * quando houver. Dono: T3. Peça vazia da abertura.
 */

import type { ContagemFalha } from "@domain/reconstrucao";

export interface SimulacaoProps {
  n: number;
  semente: number;
  validas: number | null;
  falhas: readonly ContagemFalha[];
  onIteracoes(n: number): void;
}

export function Simulacao(_props: SimulacaoProps) {
  return null;
}
