/**
 * Histograma da saída principal (SVG): as classes de `Histograma.contagens`, as marcas dos percentis 2,5, 50 e
 * 97,5 e, quando há, a linha do limite. Só desenha: posições saem de `min`, `max` e dos valores `Numero.v`; os
 * textos do eixo são `minimo.t` e `maximo.t`. Dono: T3.
 */

import type { ResultadoSaida } from "@domain/reconstrucao";
import { SAI } from "../rotulos";
import styles from "./Sai.module.css";

export interface HistogramaProps {
  saida: ResultadoSaida;
  /** Valor do limite na unidade de exibição da saída, se houver. */
  limite: number | null;
  /** F2: nome da linha do limite; `null` sem nome (a marca no 0 da margem). */
  tituloDoLimite?: string | null;
}

/** Largura e alturas do desenho (unidades do `viewBox`; a coluna tem cerca de 400 px em 1366×768). */
export const LARGURA = 400;
const TOPO = 16;
const ALTURA_BARRAS = 92;

/** Posição (0 a 1) de `v` no eixo do histograma; fora do eixo fica presa na borda. */
export function posicaoNoEixo(v: number, min: number, max: number): number {
  if (!(max > min) || Number.isNaN(v)) return 0;
  return Math.min(1, Math.max(0, (v - min) / (max - min)));
}

const MARCAS = ["p2_5", "p50", "p97_5"] as const;

/** Largura de um caractere do rótulo das marcas (letra mono de 10 unidades: 0,6 em). */
export const LARGURA_DO_CARACTERE = 6;

/**
 * Onde escrever o rótulo da marca `i` (0, 1, 2 = à esquerda, centrado, à direita da linha) sem sair do desenho:
 * com a marca perto da borda (faixa dominada por uma uniforme), o rótulo encosta na borda em vez de ser cortado.
 */
export function xDoRotulo(px: number, i: number, rotulo: string): number {
  const w = rotulo.length * LARGURA_DO_CARACTERE;
  if (i === 0) return Math.max(px - 3, w);
  if (i === 2) return Math.min(px + 3, LARGURA - w);
  return Math.min(Math.max(px, w / 2), LARGURA - w / 2);
}

export function Histograma({ saida, limite, tituloDoLimite = SAI.limite }: HistogramaProps) {
  const h = saida.histograma;
  // sem incerteza (mín = máx) não há distribuição a desenhar: só o destaque
  if (!h || h.contagens.length === 0 || !(h.max > h.min)) return null;
  const maior = Math.max(...h.contagens, 1);
  const largura = LARGURA / h.contagens.length;
  const x = (v: number) => posicaoNoEixo(v, h.min, h.max) * LARGURA;
  const base = TOPO + ALTURA_BARRAS;
  return (
    <figure className={styles.cartao} style={{ margin: 0 }} data-testid="histograma">
      <svg className={styles.histograma} viewBox={`0 0 ${LARGURA} ${base}`} role="img" aria-label={SAI.intervalo}>
        {h.contagens.map((c, i) => {
          const alt = (c / maior) * ALTURA_BARRAS;
          return <rect key={i} className={styles.barra} data-classe={i} x={i * largura} y={base - alt} width={largura} height={alt} />;
        })}
        {MARCAS.map((m, i) => {
          const px = x(saida.percentis[m].v);
          const ancora = i === 0 ? "end" : i === 2 ? "start" : "middle";
          return (
            <g key={m}>
              <line className={styles.marca} data-marca={m} x1={px} x2={px} y1={TOPO} y2={base} />
              <text className={styles.marcaTexto} data-rotulo={m} x={xDoRotulo(px, i, SAI.percentis[m])} y={TOPO - 4} textAnchor={ancora}>
                {SAI.percentis[m]}
              </text>
            </g>
          );
        })}
        {limite != null && Number.isFinite(limite) && (
          <line className={styles.limiteLinha} data-marca="limite" x1={x(limite)} x2={x(limite)} y1={0} y2={base}>
            {tituloDoLimite != null && <title>{tituloDoLimite}</title>}
          </line>
        )}
      </svg>
      <div className={styles.eixo}>
        <span>{saida.minimo.t}</span>{" "}
        <span>{saida.maximo.t}</span>
      </div>
    </figure>
  );
}
