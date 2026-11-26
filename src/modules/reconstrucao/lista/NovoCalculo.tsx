/**
 * "Novo cálculo": os modelos disponíveis, agrupados por pergunta (só aparece o que existe). Dono: T1.
 */

import type { DescricaoModelo } from "@domain/reconstrucao";
import { Dialog } from "@components/Dialog/Dialog";
import { LISTA, ORDEM_DAS_PERGUNTAS, PERGUNTA } from "../rotulos";
import styles from "./ListaCalculos.module.css";

export interface NovoCalculoProps {
  modelos: readonly DescricaoModelo[];
  onEscolher(modeloId: string): void;
  onFechar(): void;
}

export function NovoCalculo({ modelos, onEscolher, onFechar }: NovoCalculoProps) {
  // o registro guarda as versões antigas (para abrir cálculo antigo); o Rust cria na mais nova: uma por id
  const atuais = modelos.filter((m) => !modelos.some((o) => o.id === m.id && o.versao > m.versao));
  // modelo de pergunta que a tela não conhece não aparece: não teria título de grupo
  const grupos = ORDEM_DAS_PERGUNTAS.map((p) => ({ pergunta: p, modelos: atuais.filter((m) => m.pergunta === p) })).filter((g) => g.modelos.length > 0);
  return (
    <Dialog open title={LISTA.novo} onClose={onFechar}>
      <div className={styles.modelos}>
        {grupos.map((g) => (
          <section key={g.pergunta}>
            <h3 className={styles.titulo}>{PERGUNTA[g.pergunta]}</h3>
            {g.modelos.map((m) => (
              <button key={`${m.id}:${m.versao}`} type="button" className={styles.modelo} onClick={() => onEscolher(m.id)}>
                {m.titulo}
              </button>
            ))}
          </section>
        ))}
      </div>
    </Dialog>
  );
}
