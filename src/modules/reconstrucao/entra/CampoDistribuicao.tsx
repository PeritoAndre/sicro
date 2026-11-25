/**
 * Campos de uma distribuição na unidade escolhida: "Fixo" (valor), "Faixa" (mínimo, máximo), "±" (valor,
 * incerteza-padrão e, opcionais, mínimo e máximo: o truncamento), "Mais provável" (mínimo, mais provável, máximo).
 * `travado` = o centro veio de uma medida e não se edita (croqui, vídeo, valor fixo da biblioteca). Números em
 * pt-BR pelo `CampoValor` (grava o que foi digitado, sem arredondar). Dono: T2. Peça vazia da abertura.
 */

import type { Distribuicao, Unidade } from "@domain/reconstrucao";

export interface CampoDistribuicaoProps {
  valor: Distribuicao;
  unidade: Unidade;
  unidades: readonly Unidade[];
  /** Valor central lido da evidência, quando há. */
  travado: number | null;
  onMudar(valor: Distribuicao, unidade: Unidade): void;
}

export function CampoDistribuicao(_props: CampoDistribuicaoProps) {
  return null;
}
