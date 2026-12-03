/** Pontas das lesões com eixo e as regiões onde caem. */

import { regiaoEm } from "./catalogo";

/** Início e fim do traço (centro ± metade do comprimento no ângulo). */
export function pontas(m: { x: number; y: number; rot: number; p: Record<string, unknown> }): [[number, number], [number, number]] {
  const a = (m.rot * Math.PI) / 180;
  const h = (typeof m.p.comp === "number" ? m.p.comp : 0) / 2;
  return [
    [m.x - Math.cos(a) * h, m.y - Math.sin(a) * h],
    [m.x + Math.cos(a) * h, m.y + Math.sin(a) * h],
  ];
}

/** Regiões do início e do fim (null fora do corpo). */
export function regioesDasPontas(m: { vista: string; x: number; y: number; rot: number; p: Record<string, unknown> }): [string | null, string | null] {
  const [a, b] = pontas(m);
  return [regiaoEm(m.vista, a[0], a[1])?.id ?? null, regiaoEm(m.vista, b[0], b[1])?.id ?? null];
}
