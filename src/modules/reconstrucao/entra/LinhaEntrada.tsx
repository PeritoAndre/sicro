/**
 * Uma entrada em "O que entra": rótulo, valor central com a unidade, faixa, chip de procedência colorido, o ícone
 * do estado da origem e o ícone de cada aviso de estado da entrada (`CalculoAberto.avisos`). Os textos de valor e
 * faixa vêm prontos do resultado (`EntradaResumo`). Dono: T2. Peça vazia da abertura.
 */

import type { DescricaoEntrada, EntradaResumo, EntradaVinculada, SituacaoOrigem } from "@domain/reconstrucao";

export interface LinhaEntradaProps {
  descricao: DescricaoEntrada;
  /** `null` = entrada ainda não escolhida. */
  entrada: EntradaVinculada | null;
  resumo: EntradaResumo | null;
  origem: SituacaoOrigem | null;
  onEditar(): void;
  onLerDeNovo(): void;
}

export function LinhaEntrada(_props: LinhaEntradaProps) {
  return null;
}
