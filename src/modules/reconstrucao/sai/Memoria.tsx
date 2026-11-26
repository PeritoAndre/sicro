/**
 * Diálogo "Memória de cálculo": a fórmula do modelo e os passos do caso central (expressão, valores substituídos,
 * resultado), como vieram do Rust. Esc ou "Fechar" fecham. Dono: T3.
 */

import { Button } from "@components/Button/Button";
import { Dialog } from "@components/Dialog/Dialog";
import type { DescricaoModelo, PassoMemoria } from "@domain/reconstrucao";
import { ACOES } from "../rotulos";
import styles from "./Sai.module.css";

export interface MemoriaProps {
  modelo: DescricaoModelo;
  passos: readonly PassoMemoria[];
  onFechar(): void;
}

export function Memoria({ modelo, passos, onFechar }: MemoriaProps) {
  return (
    <Dialog open title={ACOES.memoria} onClose={onFechar} footer={<Button onClick={onFechar}>{ACOES.fechar}</Button>}>
      <div data-testid="memoria">
        <p className={styles.formula}>{modelo.formula}</p>
        <ol className={styles.passos}>
          {passos.map((p, i) => (
            <li key={i} className={styles.passo} data-passo={i}>
              <span className={styles.passoDescricao}>{p.descricao}</span>{" "}
              <span className={styles.passoConta}>{p.expressao}</span>{" "}
              <span className={styles.passoConta}>
                <span>{p.substituido}</span> = <span>{p.resultado}</span>
              </span>
            </li>
          ))}
        </ol>
      </div>
    </Dialog>
  );
}
