/**
 * "O que mais pesa": o balanço de incerteza da saída principal em barras, da entrada que mais contribui para a
 * que menos (`documento.balancoOrdenado(saida)`), com o rótulo da entrada e a fração pronta ("62 %"). Entrada sem
 * incerteza (incerteza-padrão 0) não entra no balanço e não aparece. Entrada de trecho leva o trecho
 * (`rotuloDaEntrada`). Dono: T3; F1: T5.
 */

import type { DescricaoModelo, LinhaBalanco, ResultadoSaida } from "@domain/reconstrucao";
import { balancoOrdenado, rotuloDaEntrada } from "../documento";
import { SAI } from "../rotulos";
import styles from "./Sai.module.css";
import momentum from "./Momentum.module.css";

export interface OQueMaisPesaProps {
  modelo: DescricaoModelo;
  balanco: readonly LinhaBalanco[];
  /** F3: o rótulo da saída quando há mais de uma principal (momentum); sem ele, o HTML da F0. */
  subtitulo?: string;
}

/** As linhas que a tela mostra, na ordem do que mais pesa. */
export function linhasQuePesam(balanco: readonly LinhaBalanco[]): LinhaBalanco[] {
  // `balancoOrdenado` só lê `balanco` da saída
  return balancoOrdenado({ balanco: [...balanco] } as Pick<ResultadoSaida, "balanco"> as ResultadoSaida).filter((l) => l.incerteza_padrao.v > 0);
}

export function OQueMaisPesa({ modelo, balanco, subtitulo }: OQueMaisPesaProps) {
  const linhas = linhasQuePesam(balanco);
  if (linhas.length === 0) return null;
  return (
    <section className={styles.cartao} data-testid="o-que-mais-pesa">
      <h4 className={styles.cabecalho}>{SAI.oQueMaisPesa}</h4>
      {subtitulo != null && <p className={momentum.subtitulo}>{subtitulo}</p>}
      <ul className={styles.pesos}>
        {linhas.map((l) => (
          <li key={`${l.chave}:${l.item ?? 0}`} className={styles.peso} data-chave={l.chave}>
            <span className={styles.pesoRotulo}>{rotuloDaEntrada(modelo, l.chave, l.item ?? 0)}</span>{" "}
            <span className={styles.numero}>{l.fracao_texto}</span>
            <span className={styles.pesoTrilho} aria-hidden="true">
              <span className={styles.pesoBarra} style={{ display: "block", width: `${Math.min(1, Math.max(0, l.fracao)) * 100}%` }} />
            </span>
          </li>
        ))}
      </ul>
    </section>
  );
}
