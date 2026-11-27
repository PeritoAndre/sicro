/**
 * Destaque do resultado: o rótulo da saída principal, o valor central com a unidade, o intervalo de abrangência
 * de 95 % (percentis 2,5 e 97,5) e a incerteza-padrão. Sem incerteza (desvio 0), só o valor. Dono: T3.
 */

import type { ReactNode } from "react";
import type { DescricaoSaida, ResultadoSaida, Unidade } from "@domain/reconstrucao";
import { SAI, UNIDADE } from "../rotulos";
import styles from "./Sai.module.css";

export interface DestaqueProps {
  descricao: DescricaoSaida;
  saida: ResultadoSaida;
  /** F5 (T12): marca junto do número (o aviso pericial da rigidez sem incerteza); sem ela, o HTML da F0. */
  marca?: ReactNode;
}

/** Separador da faixa, como `formato::faixa_curta` do Rust: travessão; com valor negativo, " a ". */
export const separadorDaFaixa = (a: string, b: string) => (a.startsWith("−") || b.startsWith("−") ? " a " : "–");

/** Valor e unidade em peças separadas; o texto inteiro é o de `rotulos.comUnidade` ("113,2 km/h", "2,5°"). */
export function ComUnidade({ texto, unidade, classe }: { texto: string; unidade: Unidade; classe?: string }) {
  const u = UNIDADE[unidade];
  return (
    <span className={classe}>
      <span>{texto}</span>
      {u === "°" ? <span>{u}</span> : u !== "" && <> <span className={styles.unidade}>{u}</span></>}
    </span>
  );
}

export function Destaque({ descricao, saida, marca }: DestaqueProps) {
  const { p2_5, p97_5 } = saida.percentis;
  const comIncerteza = saida.desvio.v > 0;
  return (
    <section className={styles.destaque} data-testid="destaque">
      <span className={styles.rotuloSaida}>{descricao.rotulo}</span>{" "}
      <ComUnidade texto={saida.central.t} unidade={saida.unidade} classe={styles.central} />
      {comIncerteza && (
        <>
          <div className={styles.linha} data-campo={SAI.intervalo}>
            <span>{SAI.intervalo}</span>{" "}
            <span className={styles.numero}>
              <span>{p2_5.t}</span>
              <span>{separadorDaFaixa(p2_5.t, p97_5.t)}</span>
              <ComUnidade texto={p97_5.t} unidade={saida.unidade} />
            </span>
          </div>
          <div className={styles.linha} data-campo={SAI.incerteza}>
            <span>{SAI.incerteza}</span>{" "}
            <ComUnidade texto={saida.desvio.t} unidade={saida.unidade} classe={styles.numero} />
          </div>
        </>
      )}
      {marca}
    </section>
  );
}
