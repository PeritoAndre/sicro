/**
 * Medidas médias dos dentes em mm (Wheeler; decíduos de Black): mesiodistal da coroa,
 * vestibulolingual, altura da coroa, comprimento da raiz e raízes vistas por vestibular.
 */

import { ehDeciduo, ehSuperior, unidade } from "../modelo/fdi";

export interface Medidas {
  md: number;
  vl: number;
  ch: number;
  rl: number;
  /** 1 = única; 2 = duas (inferiores, ou bífida no 14/24); 3 = duas vestibulares + palatina. */
  raizes: 1 | 2 | 3;
  /** Primeiro pré-molar superior: raiz bifurcada perto do ápice. */
  bifida?: boolean;
}

const m = (md: number, vl: number, ch: number, rl: number, raizes: 1 | 2 | 3 = 1, bifida = false): Medidas => ({ md, vl, ch, rl, raizes, bifida });

const SUP: Medidas[] = [
  m(0, 0, 0, 0),
  m(8.5, 7, 10.5, 13),
  m(6.5, 6, 9, 13),
  m(7.5, 8, 10, 17),
  m(7, 9, 8.5, 14, 1, true),
  m(7, 9, 8.5, 14),
  m(10, 11, 7.5, 12.5, 3),
  m(9, 11, 7, 12, 3),
  m(8.5, 10, 6.5, 11, 3),
];
const INF: Medidas[] = [
  m(0, 0, 0, 0),
  m(5, 6, 9, 12.5),
  m(5.5, 6.5, 9.5, 14),
  m(7, 7.5, 11, 16),
  m(7, 7.5, 8.5, 14),
  m(7, 8, 8, 14.5),
  m(11, 10.5, 7.5, 14, 2),
  m(10.5, 10, 7, 13, 2),
  m(10, 9.5, 7, 11, 2),
];
const SUP_DEC: Medidas[] = [m(0, 0, 0, 0), m(6.5, 5, 6, 10), m(5.1, 4, 5.6, 11.4), m(7, 7, 6.5, 13.5), m(7.3, 8.5, 5.1, 10, 3), m(8.2, 10, 5.7, 11.7, 3)];
const INF_DEC: Medidas[] = [m(0, 0, 0, 0), m(4.2, 4, 5, 9), m(4.1, 4.5, 5.2, 10), m(5, 5, 6, 11.5), m(7.7, 7, 6, 9.8, 2), m(9.9, 8.7, 5.5, 10, 2)];

export function medidas(n: number): Medidas {
  const u = unidade(n);
  const tab = ehDeciduo(n) ? (ehSuperior(n) ? SUP_DEC : INF_DEC) : ehSuperior(n) ? SUP : INF;
  return tab[u] ?? tab[1]!;
}
