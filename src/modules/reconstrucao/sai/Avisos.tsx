/**
 * Avisos do cálculo (`documento.avisosDe(doc, aberto.avisos)`: problemas, avisos do resultado e avisos de estado):
 * erros, avisos periciais, avisos e ressalvas, cada um com o ícone do nível e a mensagem do catálogo (vem pronta em
 * `Aviso.mensagem`). "Ciente" em cada aviso pericial sem ciência (`documento.ciente`): um por aviso, isto é, por
 * código e por entrada. Aviso que veio de um cálculo de origem (`origem`) mostra o título dele e não tem "Ciente".
 * Entrada de trecho com o trecho (`rotuloDaEntrada`: "Distância · Trecho 2"). Aviso de origem: a entrada é da origem,
 * rotulada pelo modelo dela (como `relatorio::avisos_do_pdf`); origem fora da árvore, o rótulo sem trecho. Dono: T3;
 * F1: T5.
 */

import { BadgeCheck, Info, MessageSquareWarning, OctagonX, ShieldAlert } from "lucide-react";
import type { Aviso, CalculoDoc, Ciencia, DescricaoModelo, EntradaVinculada, Nivel, ProcCalculo } from "@domain/reconstrucao";
import { ciente, descricaoDaEntrada, modeloDe, rotuloDaEntrada } from "../documento";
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
  /** Para rotular a entrada de um aviso de origem pelo modelo da origem: as entradas do cálculo e os modelos. */
  entradas?: readonly EntradaVinculada[];
  modelos?: readonly DescricaoModelo[];
}

/** O primeiro cálculo de origem com esse título na árvore das entradas, por nível (como `relatorio::origens_da_arvore`). */
export function origemNaArvore(entradas: readonly EntradaVinculada[], titulo: string): ProcCalculo | null {
  const fila: ProcCalculo[] = [];
  const de = (es: readonly EntradaVinculada[]) => es.flatMap((e) => (e.procedencia.tipo === "calculo" ? [e.procedencia] : []));
  fila.push(...de(entradas));
  // teto contra documento malformado (o Rust limita a árvore na leitura)
  for (let i = 0; i < fila.length && i < 1000; i++) {
    const p = fila[i]!;
    if (p.titulo === titulo) return p;
    fila.push(...de(p.entradas));
  }
  return null;
}

function rotuloDoAviso(a: Aviso, modelo: DescricaoModelo | null | undefined, entradas?: readonly EntradaVinculada[], modelos?: readonly DescricaoModelo[]): string | null {
  if (!a.chave) return null;
  if (a.origem == null) return modelo ? rotuloDaEntrada(modelo, a.chave, a.item ?? 0) : a.chave;
  const p = entradas ? origemNaArvore(entradas, a.origem) : null;
  if (p) {
    const m = modelos ? modeloDe(modelos, p) : null;
    return m ? rotuloDaEntrada(m, a.chave, a.item ?? 0) : a.chave;
  }
  // origem fora da árvore: o item não é deste cálculo, então sem o trecho (a regra da F0)
  return (modelo ? descricaoDaEntrada(modelo, a.chave)?.rotulo : null) ?? a.chave;
}

const ICONE: Record<Nivel, typeof Info> = { erro: OctagonX, pericial: ShieldAlert, aviso: MessageSquareWarning, ressalva: Info };

/** O aviso pede "Ciente" na tela: pericial, do próprio cálculo e sem ciência que o cubra. */
export function pedeCiente(a: Aviso, ciencias: readonly Ciencia[]): boolean {
  // `ciente` só lê as ciências do documento
  return a.nivel === "pericial" && !ciente({ ciencias: [...ciencias] } as Pick<CalculoDoc, "ciencias"> as CalculoDoc, a);
}

export function Avisos({ avisos, ciencias, onCiente, modelo, ocupado, entradas, modelos }: AvisosProps) {
  if (avisos.length === 0) return null;
  return (
    <section className={styles.cartao} data-testid="avisos">
      <h4 className={styles.cabecalho}>{SAI.avisos}</h4>
      <ul className={styles.lista}>
        {avisos.map((a, i) => {
          const Icone = ICONE[a.nivel];
          const rotulo = rotuloDoAviso(a, modelo, entradas, modelos);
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
