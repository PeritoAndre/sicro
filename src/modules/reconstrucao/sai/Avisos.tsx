/**
 * Avisos do cálculo: erros, avisos periciais (com "Ciente", um por código), avisos e ressalvas, cada um com o
 * ícone do nível e a mensagem do catálogo (vem pronta em `Aviso.mensagem`). Dono: T3. Peça vazia da abertura.
 */

import type { Aviso, Ciencia } from "@domain/reconstrucao";

export interface AvisosProps {
  avisos: readonly Aviso[];
  ciencias: readonly Ciencia[];
  onCiente(codigo: string): void;
}

export function Avisos(_props: AvisosProps) {
  return null;
}
