/**
 * O cálculo aberto: cabeçalho (pergunta, título editável, modelo; Renomear, Duplicar, Excluir, Fechar) e as duas
 * colunas, "O que entra" e "O que sai". Dono: T1.
 */

import { useRef, useState } from "react";
import { Copy, Pencil, Trash2, X } from "lucide-react";
import { ConfirmDialog } from "@components/Dialog/ConfirmDialog";
import { modeloDe } from "./documento";
import { PainelEntradas } from "./entra/PainelEntradas";
import { ACOES, LISTA, PERGUNTA } from "./rotulos";
import { PainelResultado } from "./sai/PainelResultado";
import { useReconstrucaoStore } from "./store/reconstrucaoStore";
import styles from "./Calculo.module.css";

export interface CalculoProps {
  workspacePath: string;
}

const engolir = () => undefined;

export function Calculo({ workspacePath }: CalculoProps) {
  const aberto = useReconstrucaoStore((s) => s.aberto);
  const modelos = useReconstrucaoStore((s) => s.modelos);
  const ocupado = useReconstrucaoStore((s) => s.ocupado);
  const [editando, setEditando] = useState<string | null>(null);
  const [excluindo, setExcluindo] = useState(false);
  // Enter e a saída do campo terminam a mesma edição: grava uma vez só
  const terminou = useRef(false);
  if (!aberto) return null;

  const doc = aberto.doc;
  const modelo = modeloDe(modelos, doc);
  const store = () => useReconstrucaoStore.getState();

  const editar = () => {
    terminou.current = false;
    setEditando(doc.titulo);
  };
  const cancelar = () => {
    terminou.current = true;
    setEditando(null);
  };
  const gravarTitulo = () => {
    if (editando === null || terminou.current) return;
    terminou.current = true;
    const titulo = editando.trim();
    setEditando(null);
    if (titulo && titulo !== doc.titulo) void store().renomear(workspacePath, titulo).catch(engolir);
  };

  return (
    <div className={styles.calculo} data-testid="reconstrucao-calculo">
      <header className={styles.cabecalho}>
        <div className={styles.identidade}>
          {modelo && <div className={styles.pergunta}>{PERGUNTA[modelo.pergunta] ?? ""}</div>}
          {editando === null ? (
            <h2 className={styles.titulo}>{doc.titulo}</h2>
          ) : (
            <input
              className={styles.campoTitulo}
              aria-label={LISTA.renomear}
              value={editando}
              autoFocus
              onChange={(e) => setEditando(e.target.value)}
              onBlur={gravarTitulo}
              onKeyDown={(e) => {
                if (e.key === "Enter") gravarTitulo();
                else if (e.key === "Escape") cancelar();
              }}
            />
          )}
          {modelo && <div className={styles.modelo}>{modelo.titulo}</div>}
        </div>
        <div className={styles.acoes}>
          <button type="button" className={styles.icone} aria-label={LISTA.renomear} title={LISTA.renomear} disabled={ocupado} onClick={editar}>
            <Pencil size={15} strokeWidth={1.8} />
          </button>
          <button
            type="button"
            className={styles.icone}
            aria-label={LISTA.duplicar}
            title={LISTA.duplicar}
            disabled={ocupado}
            onClick={() => void store().duplicar(workspacePath, doc.id).catch(engolir)}
          >
            <Copy size={15} strokeWidth={1.8} />
          </button>
          <button type="button" className={styles.icone} aria-label={LISTA.excluir} title={LISTA.excluir} disabled={ocupado} onClick={() => setExcluindo(true)}>
            <Trash2 size={15} strokeWidth={1.8} />
          </button>
          <button type="button" className={styles.icone} aria-label={ACOES.fechar} title={ACOES.fechar} onClick={() => store().fechar()}>
            <X size={15} strokeWidth={1.8} />
          </button>
        </div>
      </header>
      <div className={styles.colunas}>
        <section className={styles.coluna} data-coluna="entra">
          <PainelEntradas workspacePath={workspacePath} />
        </section>
        <section className={styles.coluna} data-coluna="sai">
          <PainelResultado workspacePath={workspacePath} />
        </section>
      </div>
      <ConfirmDialog
        open={excluindo}
        title={LISTA.excluirTitulo}
        message={doc.titulo}
        confirmLabel={LISTA.excluir}
        cancelLabel={LISTA.cancelar}
        destructive
        onCancel={() => setExcluindo(false)}
        onConfirm={() => {
          setExcluindo(false);
          void store().excluir(workspacePath, doc.id).catch(engolir);
        }}
      />
    </div>
  );
}
