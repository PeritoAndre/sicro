/**
 * Saída de grupo (no modelo de trechos, "Velocidade no início do trecho"): uma linha por item, com o valor central
 * e o intervalo de 95 % como vieram do Rust. Só com dois itens ou mais (com um, é o número do destaque). Fica
 * depois do limite: não empurra o destaque nem o histograma. Dono: T5 (F1).
 */

import type { DescricaoGrupo, DescricaoModelo, DescricaoSaida, ResultadoCenario, ResultadoSaida } from "@domain/reconstrucao";
import { grupoDe } from "../documento";
import { SAI } from "../rotulos";
import { ComUnidade, separadorDaFaixa } from "./Destaque";
import styles from "./Sai.module.css";

export interface SaidaPorItem {
  descricao: DescricaoSaida;
  grupo: DescricaoGrupo;
  /** Na ordem dos itens. */
  linhas: ResultadoSaida[];
}

/** As saídas de grupo do cenário, uma por descrição, com dois itens ou mais. */
export function saidasPorItem(modelo: DescricaoModelo, cenario: ResultadoCenario | null): SaidaPorItem[] {
  if (!cenario) return [];
  return modelo.saidas.flatMap((descricao) => {
    const grupo = descricao.grupo ? grupoDe(modelo, descricao.grupo) : null;
    if (!grupo) return [];
    const linhas = cenario.saidas.filter((s) => s.chave === descricao.chave).sort((a, b) => (a.item ?? 0) - (b.item ?? 0));
    return linhas.length >= 2 ? [{ descricao, grupo, linhas }] : [];
  });
}

export function PorTrecho({ saida }: { saida: SaidaPorItem }) {
  const { descricao, grupo, linhas } = saida;
  const comIncerteza = linhas.some((s) => s.desvio.v > 0);
  return (
    <section className={styles.cartao} data-testid="por-item" data-saida={descricao.chave}>
      <h4 className={styles.cabecalho}>{descricao.rotulo}</h4>
      <table className={styles.porItem}>
        {comIncerteza && (
          <thead>
            <tr>
              <td />
              <td />
              <th scope="col" className={styles.porItemIntervalo}>
                {SAI.intervalo}
              </th>
            </tr>
          </thead>
        )}
        <tbody>
          {linhas.map((s) => (
            <tr key={s.item ?? 0} data-item={s.item ?? 0}>
              <th scope="row">{`${grupo.rotulo} ${(s.item ?? 0) + 1}`}</th>
              <td>
                <ComUnidade texto={s.central.t} unidade={s.unidade} classe={styles.numero} />
              </td>
              {comIncerteza && (
                <td className={styles.porItemIntervalo}>
                  {s.desvio.v > 0 && (
                    <span className={styles.numero}>
                      <span>{s.percentis.p2_5.t}</span>
                      <span>{separadorDaFaixa(s.percentis.p2_5.t, s.percentis.p97_5.t)}</span>
                      <ComUnidade texto={s.percentis.p97_5.t} unidade={s.unidade} />
                    </span>
                  )}
                </td>
              )}
            </tr>
          ))}
        </tbody>
      </table>
    </section>
  );
}
