/**
 * Listas de onde uma entrada pode vir: objetos medidos de um croqui com escala, medidas do vídeo, entradas da
 * biblioteca (as `nao_conferida` não aparecem) e saídas de outros cálculos. Cada escolha devolve o
 * `PedidoLeitura`; quem lê é o Rust (`store.lerOrigem`). Dono: T2. Peças vazias da abertura.
 */

import type { Biblioteca, Grandeza, MedidasDisponiveis, PedidoLeitura } from "@domain/reconstrucao";

export interface SeletorProps {
  onEscolher(pedido: PedidoLeitura): void;
}

/**
 * Lista as medidas de `medidasDoCroqui`. Marca de 4 rodas (`marcas === 4`): oferece "Traçado" e "Descontado o
 * entre-eixos" (`ENTRA.medidaCroqui`), com o campo "Entre-eixos" (`ENTRA.entreEixos`, em metros, nascendo em
 * `ENTRE_EIXOS_PADRAO_M` com `padrao: true`; editado vira `padrao: false`). Nas demais medidas, só o traçado.
 * O pedido leva sempre o traçado inteiro em `pontos` e a escolha em `medida`.
 */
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
  /** Grandezas da biblioteca que abastecem a entrada (`DescricaoEntrada.biblioteca`). */
  grandezas: readonly string[];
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
