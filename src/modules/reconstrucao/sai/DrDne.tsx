/**
 * F2: as duas distâncias numa régua comum (contrato-f2, (h)): DR e DNE, cada uma com o caso central e o intervalo de
 * 95 % (percentis 2,5 e 97,5 das saídas `dr` e `dne`). Posição = regra de três sobre `v`; texto = `t`. A DNE leva a
 * cor do lado da resposta. Dono: T6.
 */

import type { CSSProperties } from "react";
import type { DescricaoModelo, ResultadoSaida } from "@domain/reconstrucao";
import { ladoDaResposta, rotuloDaSaida } from "../documento";
import { EVITABILIDADE, UNIDADE } from "../rotulos";
import { separadorDaFaixa } from "./Destaque";
import styles from "./Evitabilidade.module.css";
import sai from "./Sai.module.css";

// CONTRATO: o esqueleto tinha só {dr, dne}; `modelo` dá o rótulo das saídas e `lado` a cor da DNE, que (h) pede.
export interface DrDneProps {
  modelo: DescricaoModelo;
  dr: ResultadoSaida;
  dne: ResultadoSaida;
  lado?: ReturnType<typeof ladoDaResposta>;
}

/** Trecho de uma linha na régua, em frações (0 a 1) da largura. */
export interface FaixaNaRegua {
  ini: number;
  fim: number;
  central: number;
}

export interface Regua {
  min: number;
  max: number;
  dr: FaixaNaRegua;
  dne: FaixaNaRegua;
}

const limites = (s: ResultadoSaida) => [s.percentis.p2_5.v, s.percentis.p97_5.v, s.central.v];

/**
 * A régua vai sempre do 0 m a max(p97_5) das duas (com os centrais dentro): sem texto de eixo, origem cortada
 * aumentaria a folga entre DR e DNE para quem olha de relance.
 */
// CONTRATO: T6-2 (revisão): origem sempre no 0, no lugar de "com 0 m se couber".
export function reguaDrDne(dr: ResultadoSaida, dne: ResultadoSaida): Regua {
  const todos = [...limites(dr), ...limites(dne)].filter(Number.isFinite);
  const min = Math.min(0, ...todos);
  const max = Math.max(...todos);
  const f = (v: number) => (max > min ? Math.min(1, Math.max(0, (v - min) / (max - min))) : 0.5);
  const faixa = (s: ResultadoSaida): FaixaNaRegua => ({ ini: f(s.percentis.p2_5.v), fim: f(s.percentis.p97_5.v), central: f(s.central.v) });
  return { min, max, dr: faixa(dr), dne: faixa(dne) };
}

const pct = (x: number) => `${x * 100}%`;

/** Largura mínima da faixa (px), a mesma do `min-width` de `.faixa`: um valor fixo vira uma faixa de 2 px. */
export const FAIXA_MINIMA_PX = 2;

/**
 * Posição e largura da faixa no trilho. F3 (pendência P-3 da F2): o `left` efetivo fica preso em `100% − largura
 * mínima`, senão a faixa de um valor fixo no máximo da régua começa em 100% e o trilho (`overflow: hidden`) a corta.
 * O recuo vai na margem (`--recuo`, percentual da mesma largura do `left`): `left` fica com a posição da régua.
 */
// CONTRATO: (m) P-3 diz "`left` preso em 100% − largura mínima"; o `left` fica com a posição (o teste da F2 o lê) e o
// recuo vai em `--recuo` (margem): a posição efetiva é a pedida.
export function estiloDaFaixa(f: FaixaNaRegua): { left: string; width: string; "--recuo": string } {
  return {
    left: pct(f.ini),
    width: pct(Math.max(0, f.fim - f.ini)),
    "--recuo": `min(0px, calc(${pct(1 - f.ini)} - ${FAIXA_MINIMA_PX}px))`,
  };
}

/** Largura da marca do valor central no trilho (`.centralMarca`). */
export const MARCA_CENTRAL_PX = 2;

/**
 * Fecho F3 (leve 6, o remédio da P-3): a marca do central fica centrada na posição (recuo de meia largura) e, perto
 * do máximo, presa em `100% − largura`, senão o trilho corta 1 px dela.
 */
export function estiloDaMarca(central: number): { left: string; "--recuo": string } {
  return { left: pct(central), "--recuo": `min(-${MARCA_CENTRAL_PX / 2}px, calc(${pct(1 - central)} - ${MARCA_CENTRAL_PX}px))` };
}

function Linha({ rotulo, saida, faixa, classe, chave }: { rotulo: string; saida: ResultadoSaida; faixa: FaixaNaRegua; classe: string; chave: string }) {
  const { p2_5, p97_5 } = saida.percentis;
  const comIncerteza = saida.desvio.v > 0;
  return (
    <li className={styles.reguaLinha} data-chave={chave}>
      <span className={styles.reguaRotulo}>{rotulo}</span>{" "}
      <span className={styles.reguaTexto}>
        <span>{saida.central.t}</span>
        {comIncerteza && (
          <>
            {" "}
            <span className={styles.reguaPonto}>·</span> <span>{p2_5.t}</span>
            <span>{separadorDaFaixa(p2_5.t, p97_5.t)}</span>
            <span>{p97_5.t}</span>
          </>
        )}{" "}
        <span className={styles.reguaUnidade}>{UNIDADE[saida.unidade]}</span>
      </span>
      <span className={styles.trilho} aria-hidden="true">
        <span className={`${styles.faixa} ${classe}`} data-faixa={chave} style={estiloDaFaixa(faixa) as CSSProperties} />
        <span className={`${styles.centralMarca} ${classe}`} data-central={chave} style={estiloDaMarca(faixa.central) as CSSProperties} />
      </span>
    </li>
  );
}

export function DrDne({ modelo, dr, dne, lado = "indefinido" }: DrDneProps) {
  const r = reguaDrDne(dr, dne);
  return (
    <section className={sai.cartao} data-testid="dr-dne" data-lado={lado}>
      <h4 className={sai.cabecalho}>{EVITABILIDADE.distancias}</h4>
      <ul className={styles.regua}>
        <Linha rotulo={rotuloDaSaida(modelo, "dr")} saida={dr} faixa={r.dr} classe={styles.dr!} chave="dr" />
        <Linha rotulo={rotuloDaSaida(modelo, "dne")} saida={dne} faixa={r.dne} classe={styles.dne!} chave="dne" />
      </ul>
    </section>
  );
}
