/**
 * Listas de onde uma entrada pode vir: objetos medidos de um croqui com escala, medidas do vídeo, entradas da
 * biblioteca (as `nao_conferida` não aparecem) e saídas de outros cálculos. Cada escolha devolve o
 * `PedidoLeitura`; quem lê é o Rust (`store.lerOrigem`). Dono: T2. Peças vazias da abertura.
 */

import type { Biblioteca, Grandeza, MedidasDisponiveis, PedidoLeitura } from "@domain/reconstrucao";

export interface SeletorProps {
  onEscolher(pedido: PedidoLeitura): void;
}

export interface SeletorCroquiProps extends SeletorProps {
  workspacePath: string;
}

export function SeletorCroqui(_props: SeletorCroquiProps) {
  return null;
}

export interface SeletorVideoProps extends SeletorProps {
  medidas: MedidasDisponiveis | null;
  /** `velocidade` lista as velocidades; `comprimento`, as distâncias. */
  grandeza: Grandeza;
}

export function SeletorVideo(_props: SeletorVideoProps) {
  return null;
}

export interface SeletorBibliotecaProps extends SeletorProps {
  biblioteca: Biblioteca | null;
  /** Grandeza da biblioteca que abastece a entrada (`DescricaoEntrada.biblioteca`). */
  grandeza: string;
}

export function SeletorBiblioteca(_props: SeletorBibliotecaProps) {
  return null;
}

export interface SeletorCalculoProps extends SeletorProps {
  medidas: MedidasDisponiveis | null;
  grandeza: Grandeza;
}

export function SeletorCalculo(_props: SeletorCalculoProps) {
  return null;
}
