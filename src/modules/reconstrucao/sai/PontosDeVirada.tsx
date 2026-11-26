/**
 * "Ponto de virada" da condição do limite: por entrada, "vira em <valor>" (com ícone de alerta quando o valor está
 * dentro da faixa da entrada) ou "não vira". Só aparece com limite. Entrada de trecho leva o trecho
 * (`rotuloDaEntrada`). Dono: T3; F1: T5.
 */

import { ArrowRightLeft, CircleSlash, TriangleAlert } from "lucide-react";
import type { DescricaoModelo, PontoDeVirada } from "@domain/reconstrucao";
import { rotuloDaEntrada } from "../documento";
import { SAI, VIRADA } from "../rotulos";
import { ComUnidade } from "./Destaque";
import styles from "./Sai.module.css";

export interface PontosDeViradaProps {
  modelo: DescricaoModelo;
  viradas: readonly PontoDeVirada[];
}

function Icone({ v }: { v: PontoDeVirada }) {
  const p = { size: 14, role: "img", "aria-label": VIRADA[v.estado], "data-estado": v.estado };
  if (v.estado === "na_faixa") return <TriangleAlert {...p} className={styles.alerta} />;
  if (v.estado === "fora_da_faixa") return <ArrowRightLeft {...p} className={styles.itemDado} />;
  return <CircleSlash {...p} className={styles.itemDado} />;
}

export function PontosDeVirada({ modelo, viradas }: PontosDeViradaProps) {
  if (viradas.length === 0) return null;
  return (
    <section className={styles.cartao} data-testid="pontos-de-virada">
      <h4 className={styles.cabecalho}>{SAI.pontoDeVirada}</h4>
      <ul className={styles.lista}>
        {viradas.map((v) => (
          <li key={`${v.condicao}:${v.chave}:${v.item ?? 0}`} className={styles.item} data-chave={v.chave}>
            <Icone v={v} />
            <span className={styles.itemTexto}>
              <span>{rotuloDaEntrada(modelo, v.chave, v.item ?? 0)}</span>{" "}
              {v.estado !== "nao_vira" && v.valor ? (
                <>
                  <span className={styles.itemDado}>{SAI.viraEm}</span>{" "}
                  <ComUnidade texto={v.valor.t} unidade={v.unidade} classe={styles.numero} />
                </>
              ) : (
                <span className={styles.itemDado}>{SAI.naoVira}</span>
              )}
            </span>
          </li>
        ))}
      </ul>
    </section>
  );
}
