/**
 * F3: "O que sai" do momentum em 2D (contrato-f3, (j)): a velocidade de cada veículo no impacto (destaque e
 * histograma de cada uma, lado a lado quando a coluna passa de ~640 px, empilhadas abaixo), a tabela por veículo com
 * ΔV e PDOF e a energia depois / antes, a figura de direções e o que mais pesa de cada velocidade. Sem "Limite" e sem
 * pontos de virada. Nenhum número formatado aqui: todo texto vem do Rust. Dono: T7.
 *
 * F5 (T12): o ΔV de dois veículos (conclusão `delta_v`) usa o mesmo painel, só com os pares e os pesos.
 */

import type { ReactNode } from "react";
import type { CalculoDoc, DescricaoModelo } from "@domain/reconstrucao";
import { cenarioBase, ehMomentum, resultadosPrincipais, rotuloDaSaida } from "../documento";
import { Destaque } from "./Destaque";
import { Direcoes } from "./Direcoes";
import { Histograma } from "./Histograma";
import { OQueMaisPesa } from "./OQueMaisPesa";
import { PorVeiculo } from "./PorVeiculo";
import styles from "./Momentum.module.css";

export interface MomentumProps {
  modelo: DescricaoModelo;
  doc: CalculoDoc;
  /** F5 (T12): marca junto de cada número (`Destaque.marca`). */
  marca?: ReactNode;
}

export function Momentum({ modelo, doc, marca }: MomentumProps) {
  const base = cenarioBase(doc);
  const principais = resultadosPrincipais(modelo, doc);
  if (!base || principais.length === 0) return null;
  // rótulo com o veículo ("Velocidade no impacto · Veículo 1"): nenhuma das duas é "o" resultado
  const comRotulo = principais.map((p) => ({ ...p, item: p.saida.item ?? 0, rotulo: rotuloDaSaida(modelo, p.descricao.chave, p.saida.item ?? 0) }));
  return (
    <>
      <div className={styles.pares} data-testid="principais">
        {comRotulo.map((p) => (
          <div key={p.item} className={styles.par} data-testid="principal" data-item={p.item}>
            <Destaque descricao={{ ...p.descricao, rotulo: p.rotulo }} saida={p.saida} marca={marca} />
            <Histograma saida={p.saida} limite={null} />
          </div>
        ))}
      </div>
      {/* F5 (T12): o ΔV da energia usa só as duas principais e os pesos; tabela e direções são do momentum */}
      {ehMomentum(modelo) && <PorVeiculo modelo={modelo} base={base} />}
      {ehMomentum(modelo) && <Direcoes base={base} />}
      <div className={styles.pares} data-testid="pesos">
        {comRotulo.map((p) => (
          <div key={p.item} className={styles.par} data-item={p.item}>
            <OQueMaisPesa modelo={modelo} balanco={p.saida.balanco} subtitulo={p.rotulo} />
          </div>
        ))}
      </div>
    </>
  );
}
