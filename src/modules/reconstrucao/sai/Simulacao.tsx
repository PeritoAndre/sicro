/**
 * Barra da simulação: iterações (editável, de N_MIN a N_MAX), semente (editável, inteiro de 0 a SEMENTE_MAX: quem
 * refaz um cálculo a partir do PDF informa a dele) e iterações fora do domínio quando houver. Os dois campos
 * gravam no Enter e ao sair. Dono: T3. Peça vazia da abertura.
 */

import type { ContagemFalha } from "@domain/reconstrucao";

export interface SimulacaoProps {
  n: number;
  semente: number;
  validas: number | null;
  falhas: readonly ContagemFalha[];
  onIteracoes(n: number): void;
  onSemente(semente: number): void;
}

export function Simulacao(_props: SimulacaoProps) {
  return null;
}
