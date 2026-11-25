/**
 * "Ponto de virada" da condição do limite: por entrada, "vira em <valor>" (com ícone de alerta quando o valor está
 * dentro da faixa da entrada) ou "não vira". Só aparece com limite. Dono: T3. Peça vazia da abertura.
 */

import type { DescricaoModelo, PontoDeVirada } from "@domain/reconstrucao";

export interface PontosDeViradaProps {
  modelo: DescricaoModelo;
  viradas: readonly PontoDeVirada[];
}

export function PontosDeVirada(_props: PontosDeViradaProps) {
  return null;
}
