/**
 * Campo "Limite" (na unidade de exibição da saída principal) e a probabilidade de estar acima dele. Vazio = sem
 * condição. Grava a condição de chave `CONDICAO_LIMITE` (`saida` = a principal, `operador` "maior") no Enter e ao
 * sair do campo, nunca a cada tecla. Dono: T3. Peça vazia da abertura.
 */

import type { Condicao, DescricaoSaida, ResultadoCondicao } from "@domain/reconstrucao";

export interface LimiteProps {
  descricao: DescricaoSaida;
  condicao: Condicao | null;
  resultado: ResultadoCondicao | null;
  onMudar(condicao: Condicao | null): void;
}

export function Limite(_props: LimiteProps) {
  return null;
}
