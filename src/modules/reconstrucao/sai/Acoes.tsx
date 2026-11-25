/**
 * Ações do resultado: "Relatório (PDF)", "Copiar conclusão", "Memória de cálculo", "Refazer" (com o resultado
 * "Igual", "Diferente" ou "Não comparável"). Relatório e conclusão só com `documento.podeEmitir`. Dono: T3.
 * Peça vazia da abertura.
 */

import type { Comparacao } from "@domain/reconstrucao";

export interface AcoesProps {
  podeEmitir: boolean;
  ocupado: boolean;
  refeito: Comparacao | null;
  onRelatorio(): void;
  onCopiar(): void;
  onMemoria(): void;
  onRefazer(): void;
}

export function Acoes(_props: AcoesProps) {
  return null;
}
