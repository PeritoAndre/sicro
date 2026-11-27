/**
 * F4 (contrato-f4, (j)): o lado da superelevação junto do valor da linha "Superelevação" da guinada e da curva. Pelo
 * sinal do centro informado (valor, média ou mais provável): > 0 → ícone com nome `GUINADA.paraDentro` e o texto
 * `GUINADA.dentro`; < 0 → `GUINADA.paraFora` / `GUINADA.fora`; 0 ou vazio → nada. Sem conta: só o sinal do que o
 * perito digitou (e = tan φ, positiva com a pista caída para o centro da curva; o sinal é o mesmo em % e em grau).
 * Dono: T9.
 */

import type { DescricaoEntrada, Distribuicao } from "@domain/reconstrucao";
import { GUINADA } from "../rotulos";
import styles from "./Superelevacao.module.css";

export interface SuperelevacaoProps {
  distribuicao: Distribuicao | null;
}

/** A entrada que leva o sentido: a superelevação (`e`, inclinação) da guinada e da curva. */
export function ehSuperelevacao(d: DescricaoEntrada): boolean {
  return d.chave === "e" && d.grandeza === "inclinacao";
}

/**
 * Sinal do centro: valor, média, mais provável. CONTRATO: a faixa (uniforme) não tem centro digitado; com os dois
 * limites do mesmo lado de zero o lado é certo e sai o sinal deles; com a faixa cruzando zero, nada (o lado não é
 * um só).
 */
export function sinalDaSuperelevacao(d: Distribuicao | null): -1 | 0 | 1 {
  if (!d) return 0;
  const s = (v: number) => (Number.isFinite(v) ? (v > 0 ? 1 : v < 0 ? -1 : 0) : 0);
  switch (d.tipo) {
    case "fixo":
      return s(d.valor);
    case "normal":
      return s(d.media);
    case "triangular":
      return s(d.moda);
    case "uniforme":
      return s(d.min) === s(d.max) ? s(d.min) : 0;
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

export function Superelevacao({ distribuicao }: SuperelevacaoProps) {
  const sinal = sinalDaSuperelevacao(distribuicao);
  if (sinal === 0) return null;
  const dentro = sinal > 0;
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
