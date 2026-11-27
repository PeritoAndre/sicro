/**
 * Lista de cálculos do caso, agrupada por pergunta, com "Novo cálculo" no topo. Estado de cada linha por ícone.
 * Dono: T1.
 */

import { useState, type ReactNode } from "react";
import { CircleCheck, CircleDashed, CircleX, Lock, Plus, TriangleAlert } from "lucide-react";
import type { ResumoCalculo } from "@domain/reconstrucao";
import { DESTAQUE_POR_VEICULO } from "../documento";
import { LISTA, ORDEM_DAS_PERGUNTAS, PERGUNTA } from "../rotulos";
import { useReconstrucaoStore } from "../store/reconstrucaoStore";
import { NovoCalculo } from "./NovoCalculo";
import styles from "./ListaCalculos.module.css";

export interface ListaCalculosProps {
  workspacePath: string;
}

export type EstadoDaLinha = keyof typeof LISTA.estado;

/** Ilegível (versão mais nova) vence; depois, aviso pericial sem ciência; senão o estado gravado. */
export function estadoDaLinha(r: ResumoCalculo): EstadoDaLinha {
  if (!r.legivel) return "ilegivel";
  if (r.pendentes > 0) return "pendente";
  return r.estado;
}

const ICONE: Record<EstadoDaLinha, ReactNode> = {
  calculado: <CircleCheck size={16} strokeWidth={1.8} />,
  incompleto: <CircleDashed size={16} strokeWidth={1.8} />,
  invalido: <CircleX size={16} strokeWidth={1.8} />,
  pendente: <TriangleAlert size={16} strokeWidth={1.8} />,
  ilegivel: <Lock size={16} strokeWidth={1.8} />,
};

/** Grupos na ordem das perguntas, só os que têm cálculo; pergunta que este programa não conhece vai ao fim, sem título. */
export function grupos(lista: readonly ResumoCalculo[]): { pergunta: string | null; linhas: ResumoCalculo[] }[] {
  const conhecidas: readonly string[] = ORDEM_DAS_PERGUNTAS;
  const r = conhecidas.map((p) => ({ pergunta: p as string | null, linhas: lista.filter((l) => l.pergunta === p) }));
  r.push({ pergunta: null, linhas: lista.filter((l) => !conhecidas.includes(l.pergunta)) });
  return r.filter((g) => g.linhas.length > 0);
}

/** Fecho F5 (pendência 1): com dois veículos, cada um inteiro numa caixa sem quebra; a linha só parte entre os dois
 *  (texto do Rust, sem conta; o texto da linha fica o mesmo). Nos outros modelos, o destaque como veio. */
function destaqueDaLinha(modeloId: string, destaque: string): ReactNode {
  const partes = destaque.split(" · ");
  if (!DESTAQUE_POR_VEICULO.includes(modeloId) || partes.length !== 2) return destaque;
  return (
    <>
      <span className={styles.veiculo}>{partes[0]}</span> · <span className={styles.veiculo}>{partes[1]}</span>
    </>
  );
}

export function ListaCalculos({ workspacePath }: ListaCalculosProps) {
  const lista = useReconstrucaoStore((s) => s.lista);
  const modelos = useReconstrucaoStore((s) => s.modelos);
  const ocupado = useReconstrucaoStore((s) => s.ocupado);
  const abertoId = useReconstrucaoStore((s) => s.aberto?.doc.id ?? null);
  const [escolhendo, setEscolhendo] = useState(false);

  const abrir = (id: string) => void useReconstrucaoStore.getState().abrir(workspacePath, id).catch(() => undefined);
  const criar = (modeloId: string) => {
    setEscolhendo(false);
    void useReconstrucaoStore.getState().criar(workspacePath, modeloId).catch(() => undefined);
  };

  return (
    <nav className={styles.lista}>
      <button type="button" className={styles.novo} disabled={ocupado || modelos.length === 0} onClick={() => setEscolhendo(true)}>
        <Plus size={15} strokeWidth={2} aria-hidden="true" />
        {LISTA.novo}
      </button>
      {grupos(lista).map((g) => (
        <section key={g.pergunta ?? ""} className={styles.grupo}>
          {g.pergunta && <h3 className={styles.titulo}>{PERGUNTA[g.pergunta]}</h3>}
          <ul className={styles.linhas}>
            {g.linhas.map((r) => {
              const estado = estadoDaLinha(r);
              return (
                <li key={r.id}>
                  <button
                    type="button"
                    className={styles.linha}
                    data-estado={estado}
                    data-id={r.id}
                    aria-current={r.id === abertoId ? "true" : undefined}
                    disabled={!r.legivel}
                    onClick={() => abrir(r.id)}
                  >
                    <span className={styles.icone} role="img" aria-label={LISTA.estado[estado]} title={LISTA.estado[estado]}>
                      {ICONE[estado]}
                    </span>
                    <span className={styles.texto}>
                      <span className={styles.nome}>{r.titulo}</span>
                      {r.destaque && <span className={styles.destaque}>{destaqueDaLinha(r.modelo_id, r.destaque)}</span>}
                    </span>
                  </button>
                </li>
              );
            })}
          </ul>
        </section>
      ))}
      {escolhendo && <NovoCalculo modelos={modelos} onEscolher={criar} onFechar={() => setEscolhendo(false)} />}
    </nav>
  );
}
