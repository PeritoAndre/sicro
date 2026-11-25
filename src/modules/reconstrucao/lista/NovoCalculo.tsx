/**
 * "Novo cálculo": os modelos disponíveis, agrupados por pergunta (só aparece o que existe). Dono: T1.
 * Peça vazia da abertura.
 */

import type { DescricaoModelo } from "@domain/reconstrucao";

export interface NovoCalculoProps {
  modelos: readonly DescricaoModelo[];
  onEscolher(modeloId: string): void;
  onFechar(): void;
}

export function NovoCalculo(_props: NovoCalculoProps) {
  return null;
}
