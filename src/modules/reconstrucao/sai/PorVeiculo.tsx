/**
 * F3: "Por veículo" do momentum (contrato-f3, (j) itens 2 e 3): uma linha por veículo com ΔV e, no momentum em
 * ângulo, a PDOF ("central · p2,5–p97,5", textos do Rust), e abaixo a energia cinética depois / antes. O mesmo
 * componente serve ao momentum alinhado (só ΔV). Dono: T7.
 */

import type { DescricaoGrupo, DescricaoModelo, ResultadoCenario, ResultadoSaida } from "@domain/reconstrucao";
import { grupoDe, mesmoItem, rotuloDaSaida } from "../documento";
import { MOMENTUM, UNIDADE } from "../rotulos";
import { separadorDaFaixa } from "./Destaque";
import sai from "./Sai.module.css";
import styles from "./Momentum.module.css";

/** Saídas que este bloco mostra (chaves das descrições dos dois modelos de momentum). */
export const SAIDA_DV = "dv";
const SAIDA_PDOF = "pdof";
const SAIDA_EC = "ec";

/** O grupo dos veículos, se o modelo tem ΔV por veículo (só os dois de momentum). */
export function grupoPorVeiculo(modelo: DescricaoModelo): DescricaoGrupo | null {
  const dv = modelo.saidas.find((s) => s.chave === SAIDA_DV);
  return dv?.grupo ? grupoDe(modelo, dv.grupo) : null;
}

/** "central · p2,5–p97,5 unidade"; sem incerteza, só o central. */
export function ValorComFaixa({ saida }: { saida: ResultadoSaida }) {
  const { p2_5, p97_5 } = saida.percentis;
  const u = UNIDADE[saida.unidade];
  // a unidade fica junto do último número: a linha só quebra no " · "
  const unidade = u === "°" ? <span className={styles.unidade}>{u}</span> : u !== "" && <> <span className={styles.unidade}>{u}</span></>;
  return (
    <span className={styles.valor}>
      <span className={styles.semQuebra}>
        <span>{saida.central.t}</span>
        {saida.desvio.v > 0 ? <> <span className={styles.ponto}>·</span></> : unidade}
      </span>
      {saida.desvio.v > 0 && (
        <>
          {" "}
          <span className={styles.semQuebra}>
            <span>{p2_5.t}</span>
            <span>{separadorDaFaixa(p2_5.t, p97_5.t)}</span>
            <span>{p97_5.t}</span>
            {unidade}
          </span>
        </>
      )}
    </span>
  );
}

// CONTRATO: (j) lista a energia como item (3); ela fica no mesmo cartão, abaixo da tabela ("o mesmo componente").
export function PorVeiculo({ modelo, base }: { modelo: DescricaoModelo; base: ResultadoCenario }) {
  const grupo = grupoPorVeiculo(modelo);
  if (!grupo) return null;
  const itens = base.saidas
    .filter((s) => s.chave === SAIDA_DV)
    .map((s) => s.item ?? 0)
    .sort((a, b) => a - b);
  const temPdof = modelo.saidas.some((s) => s.chave === SAIDA_PDOF);
  const de = (chave: string, item = 0) => base.saidas.find((s) => mesmoItem(s, chave, item)) ?? null;
  const ec = de(SAIDA_EC);
  return (
    <section className={sai.cartao} data-testid="por-veiculo">
      <h4 className={sai.cabecalho}>{MOMENTUM.porVeiculo}</h4>
      <table className={styles.tabela}>
        <thead>
          <tr>
            <td />
            <th scope="col">{MOMENTUM.dv}</th>
            {temPdof && <th scope="col">{MOMENTUM.pdof}</th>}
          </tr>
        </thead>
        <tbody>
          {itens.map((item) => {
            const dv = de(SAIDA_DV, item);
            const pdof = temPdof ? de(SAIDA_PDOF, item) : null;
            return (
              <tr key={item} data-item={item}>
                <th scope="row">
                  <span className={styles.semQuebra}>{`${grupo.rotulo} ${item + 1}`}</span>
                </th>
                <td data-saida={SAIDA_DV}>{dv && <ValorComFaixa saida={dv} />}</td>
                {temPdof && <td data-saida={SAIDA_PDOF}>{pdof && <ValorComFaixa saida={pdof} />}</td>}
              </tr>
            );
          })}
        </tbody>
      </table>
      {ec && (
        <div className={styles.energia} data-testid="energia">
          <span className={styles.energiaRotulo}>{rotuloDaSaida(modelo, SAIDA_EC)}</span>{" "}
          <ValorComFaixa saida={ec} />
        </div>
      )}
    </section>
  );
}
