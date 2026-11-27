/**
 * F3 (crítica, M-F3-9): figura de direções do momentum em ângulo (contrato-f3, (j)). Só as direções informadas
 * (centrais de `theta_2`, `phi`·0 e `phi`·1 do cenário base), vista de cima, a partir da aproximação do veículo 1:
 * quatro setas do mesmo comprimento, sem número e sem escala. Aproximação tracejada entrando no ponto de impacto;
 * saída cheia partindo dele. Anti-horário positivo na tela (y cresce para baixo: `y = cy − r·sen a`). Seno e
 * cosseno só para desenhar. Dono: T7.
 */

import type { EntradaResumo, ResultadoCenario } from "@domain/reconstrucao";
import { mesmoItem } from "../documento";
import { MOMENTUM } from "../rotulos";
import sai from "./Sai.module.css";
import styles from "./Momentum.module.css";

/** Lado do desenho (unidades do `viewBox`), centro e comprimento de toda seta (0,8 do meio-lado). */
export const LADO = 160;
export const CENTRO = LADO / 2;
export const RAIO = 0.8 * CENTRO;
/** Raio dos rótulos "1"/"2", na ponta de fora de cada seta. */
const RAIO_ROTULO = RAIO + 9;
/** Separação mínima entre dois rótulos (rad): com direções próximas, os rótulos se afastam e não se cobrem. */
const SEPARACAO = (18 * Math.PI) / 180;
const PONTA = 8;
const MEIA_PONTA = 4;

export type QualSeta = "aproximacao-1" | "aproximacao-2" | "saida-1" | "saida-2";

export interface Seta {
  seta: QualSeta;
  veiculo: 1 | 2;
  tracejada: boolean;
  x1: number;
  y1: number;
  /** A ponta. */
  x2: number;
  y2: number;
  /** Rótulo "1"/"2" na ponta de fora. */
  rx: number;
  ry: number;
}

/** Ponto a `r` do centro na direção `a` (rad, anti-horário a partir da direita, como visto). */
export const ponto = (a: number, r: number): [number, number] => [CENTRO + r * Math.cos(a), CENTRO - r * Math.sin(a)];

/** Diferença angular em (−π, π]. */
const dif = (a: number, b: number) => {
  let d = (a - b) % (2 * Math.PI);
  if (d <= -Math.PI) d += 2 * Math.PI;
  if (d > Math.PI) d -= 2 * Math.PI;
  return d;
};

// CONTRATO: (j) põe "1"/"2" na ponta de fora; com duas direções próximas (G1: 4,6°) os rótulos se cobririam, então se
// afastam até 18° entre si (só o texto; a seta não muda).
/** Afasta os ângulos dos rótulos que ficariam a menos de `SEPARACAO` (só posição de texto, não a seta). */
function afastar(angulos: number[]): number[] {
  const a = [...angulos];
  for (let volta = 0; volta < 24; volta++) {
    let mexeu = false;
    for (let i = 0; i < a.length; i++) {
      for (let j = i + 1; j < a.length; j++) {
        const d = dif(a[j]!, a[i]!);
        if (Math.abs(d) >= SEPARACAO - 1e-9) continue;
        const passo = (SEPARACAO - Math.abs(d)) / 2;
        const s = d >= 0 ? 1 : -1;
        a[i] = a[i]! - s * passo;
        a[j] = a[j]! + s * passo;
        mexeu = true;
      }
    }
    if (!mexeu) break;
  }
  return a;
}

/** As quatro setas a partir de θ₂, φ₁ e φ₂ em rad (θ₁ ≡ 0). */
export function setasDasDirecoes(theta2: number, phi1: number, phi2: number): Seta[] {
  // ângulo (visto do centro) da ponta de fora de cada seta: a cauda na aproximação, a ponta na saída
  const fora = [Math.PI, theta2 + Math.PI, phi1, phi2];
  const rot = afastar(fora).map((a) => ponto(a, RAIO_ROTULO));
  const aprox = (seta: QualSeta, veiculo: 1 | 2, a: number, i: number): Seta => {
    const [x1, y1] = ponto(a + Math.PI, RAIO);
    return { seta, veiculo, tracejada: true, x1, y1, x2: CENTRO, y2: CENTRO, rx: rot[i]![0], ry: rot[i]![1] };
  };
  const saida = (seta: QualSeta, veiculo: 1 | 2, a: number, i: number): Seta => {
    const [x2, y2] = ponto(a, RAIO);
    return { seta, veiculo, tracejada: false, x1: CENTRO, y1: CENTRO, x2, y2, rx: rot[i]![0], ry: rot[i]![1] };
  };
  return [aprox("aproximacao-1", 1, 0, 0), aprox("aproximacao-2", 2, theta2, 1), saida("saida-1", 1, phi1, 2), saida("saida-2", 2, phi2, 3)];
}

/** Triângulo da ponta da seta. */
function pontaDaSeta(s: Seta): string {
  const dx = s.x2 - s.x1;
  const dy = s.y2 - s.y1;
  const l = Math.hypot(dx, dy) || 1;
  const ux = dx / l;
  const uy = dy / l;
  const bx = s.x2 - PONTA * ux;
  const by = s.y2 - PONTA * uy;
  return [
    [s.x2, s.y2],
    [bx - MEIA_PONTA * uy, by + MEIA_PONTA * ux],
    [bx + MEIA_PONTA * uy, by - MEIA_PONTA * ux],
  ]
    .map(([x, y]) => `${x},${y}`)
    .join(" ");
}

/** Ângulo central de uma entrada do cenário em rad (`grau` ou `rad`); `null` sem ela ou sem número. */
export function anguloEmRad(entradas: readonly EntradaResumo[], chave: string, item = 0): number | null {
  const e = entradas.find((x) => mesmoItem(x, chave, item));
  if (!e || !Number.isFinite(e.central.v)) return null;
  return e.unidade === "rad" ? e.central.v : (e.central.v * Math.PI) / 180;
}

export function Direcoes({ base }: { base: ResultadoCenario }) {
  const t = anguloEmRad(base.entradas, "theta_2");
  const p1 = anguloEmRad(base.entradas, "phi", 0);
  const p2 = anguloEmRad(base.entradas, "phi", 1);
  if (t == null || p1 == null || p2 == null) return null;
  const setas = setasDasDirecoes(t, p1, p2);
  return (
    <section className={sai.cartao} data-testid="direcoes">
      <h4 className={sai.cabecalho}>{MOMENTUM.direcoes}</h4>
      <svg className={styles.direcoes} viewBox={`0 0 ${LADO} ${LADO}`} role="img" aria-label={MOMENTUM.direcoes}>
        {setas.map((s) => (
          <g key={s.seta} data-seta={s.seta} className={s.veiculo === 1 ? styles.veiculo1 : styles.veiculo2}>
            <line x1={s.x1} y1={s.y1} x2={s.x2} y2={s.y2} className={s.tracejada ? styles.tracejada : styles.cheia} />
            <polygon points={pontaDaSeta(s)} className={styles.ponta} />
          </g>
        ))}
        {setas.map((s) => (
          <text key={s.seta} data-rotulo-seta={s.seta} x={s.rx} y={s.ry} className={styles.rotuloSeta} textAnchor="middle" dominantBaseline="central">
            {s.veiculo}
          </text>
        ))}
      </svg>
    </section>
  );
}
