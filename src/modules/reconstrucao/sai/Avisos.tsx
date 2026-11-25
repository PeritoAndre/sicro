/**
 * Avisos do cálculo (`documento.avisosDe(doc, aberto.avisos)`: problemas, avisos do resultado e avisos de estado):
 * erros, avisos periciais, avisos e ressalvas, cada um com o ícone do nível e a mensagem do catálogo (vem pronta em
 * `Aviso.mensagem`). "Ciente" em cada aviso pericial sem ciência (`documento.ciente`): um por aviso, isto é, por
 * código e por entrada. Aviso que veio de um cálculo de origem (`origem`) mostra o título dele e não tem "Ciente".
 * Dono: T3. Peça vazia da abertura.
 */

import type { Aviso, Ciencia } from "@domain/reconstrucao";

export interface AvisosProps {
  avisos: readonly Aviso[];
  ciencias: readonly Ciencia[];
  onCiente(aviso: Aviso): void;
}

export function Avisos(_props: AvisosProps) {
  return null;
}
