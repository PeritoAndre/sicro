/**
 * F2: as duas distâncias numa régua comum (contrato-f2, (h)): DR e DNE, cada uma com o caso central e o intervalo de
 * 95 % (percentis 2,5 e 97,5 das saídas `dr` e `dne`). Posição = regra de três sobre `v`; texto = `t`. A DNE leva a
 * cor do lado da resposta. Dono: T6.
 */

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
 * A régua vai de min(p2_5) a max(p97_5) das duas (com os centrais dentro). O 0 m entra quando cabe: quando a
 * régua a partir do 0 fica no máximo com o dobro do comprimento (as faixas ocupam pelo menos metade da largura).
 */
// CONTRATO: "com 0 m se couber" sem regra; a menor escolha que mantém as faixas legíveis.
export function reguaDrDne(dr: ResultadoSaida, dne: ResultadoSaida): Regua {
  const todos = [...limites(dr), ...limites(dne)].filter(Number.isFinite);
  let min = Math.min(...todos);
  const max = Math.max(...todos);
  if (min > 0 && min <= max - min) min = 0;
  const f = (v: number) => (max > min ? Math.min(1, Math.max(0, (v - min) / (max - min))) : 0.5);
  const faixa = (s: ResultadoSaida): FaixaNaRegua => ({ ini: f(s.percentis.p2_5.v), fim: f(s.percentis.p97_5.v), central: f(s.central.v) });
  return { min, max, dr: faixa(dr), dne: faixa(dne) };
}

const pct = (x: number) => `${x * 100}%`;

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
        <span className={`${styles.faixa} ${classe}`} data-faixa={chave} style={{ left: pct(faixa.ini), width: pct(Math.max(0, faixa.fim - faixa.ini)) }} />
        <span className={`${styles.centralMarca} ${classe}`} data-central={chave} style={{ left: pct(faixa.central) }} />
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
