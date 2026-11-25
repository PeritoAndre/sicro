/**
 * Destaque do resultado: o rótulo da saída principal, o valor central com a unidade, o intervalo de abrangência
 * de 95 % (percentis 2,5 e 97,5) e a incerteza-padrão. Dono: T3. Peça vazia da abertura.
 */

import type { DescricaoSaida, ResultadoSaida } from "@domain/reconstrucao";

export interface DestaqueProps {
  descricao: DescricaoSaida;
  saida: ResultadoSaida;
}

export function Destaque(_props: DestaqueProps) {
  return null;
}
