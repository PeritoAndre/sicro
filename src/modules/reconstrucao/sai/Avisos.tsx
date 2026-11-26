/**
 * Avisos do cálculo (`documento.avisosDe(doc, aberto.avisos)`: problemas, avisos do resultado e avisos de estado):
 * erros, avisos periciais, avisos e ressalvas, cada um com o ícone do nível e a mensagem do catálogo (vem pronta em
 * `Aviso.mensagem`). "Ciente" em cada aviso pericial sem ciência (`documento.ciente`): um por aviso, isto é, por
 * código e por entrada. Aviso que veio de um cálculo de origem (`origem`) mostra o título dele e não tem "Ciente".
 * Entrada de trecho com o trecho (`rotuloDaEntrada`: "Distância · Trecho 2"). Dono: T3; F1: T5.
 */

import { BadgeCheck, Info, MessageSquareWarning, OctagonX, ShieldAlert } from "lucide-react";
import type { Aviso, CalculoDoc, Ciencia, DescricaoModelo, Nivel } from "@domain/reconstrucao";
import { ciente, rotuloDaEntrada } from "../documento";
import { NIVEL, SAI } from "../rotulos";
import styles from "./Sai.module.css";

export interface AvisosProps {
  avisos: readonly Aviso[];
  ciencias: readonly Ciencia[];
  onCiente(aviso: Aviso): void;
  /** Para mostrar o rótulo da entrada citada. */
  modelo?: DescricaoModelo | null;
  /** Desliga os "Ciente" enquanto há comando em curso. */
  ocupado?: boolean;
}

const ICONE: Record<Nivel, typeof Info> = { erro: OctagonX, pericial: ShieldAlert, aviso: MessageSquareWarning, ressalva: Info };

/** O aviso pede "Ciente" na tela: pericial, do próprio cálculo e sem ciência que o cubra. */
export function pedeCiente(a: Aviso, ciencias: readonly Ciencia[]): boolean {
  // `ciente` só lê as ciências do documento
  return a.nivel === "pericial" && !ciente({ ciencias: [...ciencias] } as Pick<CalculoDoc, "ciencias"> as CalculoDoc, a);
}

export function Avisos({ avisos, ciencias, onCiente, modelo, ocupado }: AvisosProps) {
  if (avisos.length === 0) return null;
  return (
    <section className={styles.cartao} data-testid="avisos">
      <h4 className={styles.cabecalho}>{SAI.avisos}</h4>
      <ul className={styles.lista}>
        {avisos.map((a, i) => {
          const Icone = ICONE[a.nivel];
          const rotulo = a.chave ? (modelo ? rotuloDaEntrada(modelo, a.chave, a.item ?? 0) : a.chave) : null;
          const pede = pedeCiente(a, ciencias);
          const jaCiente = a.nivel === "pericial" && a.origem == null && !pede;
          return (
            <li key={i} className={styles.item} data-codigo={a.codigo} data-nivel={a.nivel}>
              <Icone size={14} role="img" aria-label={NIVEL[a.nivel]} className={styles[a.nivel]} />
              <span className={styles.itemTexto}>
                <span>{a.mensagem}</span>{" "}
                {rotulo && <span className={styles.itemDado}>{rotulo}</span>}{" "}
                {a.origem && <span className={styles.itemDado}>{a.origem}</span>}
              </span>
              {pede && (
                <button type="button" className={styles.ciente} disabled={ocupado} onClick={() => onCiente(a)}>
                  {SAI.ciente}
                </button>
              )}
              {jaCiente && <BadgeCheck size={14} role="img" aria-label={SAI.ciente} className={styles.ok} />}
            </li>
          );
        })}
      </ul>
    </section>
  );
}
