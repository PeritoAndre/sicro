/**
 * F4 (contrato-f4, (j)): o lado da superelevação junto do valor da linha "Superelevação" da guinada e da curva, pelo
 * sinal do central da linha: com resultado, o do Rust (`EntradaResumo.central`, o mesmo número da linha e do PDF);
 * sem resultado, o do digitado. > 0 → ícone com nome `GUINADA.paraDentro` e o texto `GUINADA.dentro`; < 0 →
 * `GUINADA.paraFora` / `GUINADA.fora`; 0 ou vazio → nada (e = tan φ, positiva com a pista caída para o centro da
 * curva; o sinal é o mesmo em % e em grau). Dono: T9.
 */

import type { DescricaoEntrada, Distribuicao } from "@domain/reconstrucao";
import { GUINADA } from "../rotulos";
import styles from "./Superelevacao.module.css";

export interface SuperelevacaoProps {
  distribuicao: Distribuicao | null;
  /** CONTRATO: F4 (revisão do T9). O central do resumo da entrada (`EntradaResumo.central.v`); manda sobre a distribuição. */
  central?: number | null;
}

/** A entrada que leva o sentido: a superelevação (`e`, inclinação) da guinada e da curva. */
export function ehSuperelevacao(d: DescricaoEntrada): boolean {
  return d.chave === "e" && d.grandeza === "inclinacao";
}

const sinal = (v: number | null | undefined): -1 | 0 | 1 => (v != null && Number.isFinite(v) ? (v > 0 ? 1 : v < 0 ? -1 : 0) : 0);

/**
 * Sinal do central da distribuição, o mesmo lado do central que o Rust imprime (`distribuicao::media`): fixo, média,
 * e na faixa e na triangular o da soma dos parâmetros (o meio da faixa; (mín + moda + máx)/3). CONTRATO: a moda e os
 * limites da faixa dariam lado diferente do número da linha e do PDF (triangular −5/0,5/1: −1,2 %).
 */
export function sinalDaSuperelevacao(d: Distribuicao | null): -1 | 0 | 1 {
  if (!d) return 0;
  switch (d.tipo) {
    case "fixo":
      return sinal(d.valor);
    case "normal":
      return sinal(d.media);
    case "triangular":
      return sinal(d.min + d.moda + d.max);
    case "uniforme":
      return sinal(d.min + d.max);
    default:
      return 0;
  }
}

/** O desenho: o centro da curva (⊙) à esquerda e a pista inclinada, baixa do lado dele (para dentro) ou alta (para fora). */
function Desenho({ dentro }: { dentro: boolean }) {
  const perto = dentro ? 11 : 4;
  const longe = dentro ? 4 : 11;
  return (
    <svg width="22" height="14" viewBox="0 0 22 14" fill="none" stroke="currentColor" strokeWidth="1.6" strokeLinecap="round" aria-hidden data-desenho="">
      <path d={`M8 ${perto} L20 ${longe}`} />
      <circle cx="3.5" cy={perto} r="2.2" />
      <circle cx="3.5" cy={perto} r="0.5" fill="currentColor" />
    </svg>
  );
}

export function Superelevacao({ distribuicao, central }: SuperelevacaoProps) {
  const lado = central != null && Number.isFinite(central) ? sinal(central) : sinalDaSuperelevacao(distribuicao);
  if (lado === 0) return null;
  const dentro = lado > 0;
  const nome = dentro ? GUINADA.paraDentro : GUINADA.paraFora;
  return (
    <span className={styles.sentido} data-superelevacao={dentro ? "dentro" : "fora"}>
      <span className={styles.icone} role="img" aria-label={nome} title={nome}>
        <Desenho dentro={dentro} />
      </span>
      <span className={styles.texto}>{dentro ? GUINADA.dentro : GUINADA.fora}</span>
    </span>
  );
}
