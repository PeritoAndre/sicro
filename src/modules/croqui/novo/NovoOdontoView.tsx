/** "Novo croqui de Odontologia Legal": nome, dentição e vista, com a prévia do odontograma. */

import { useMemo, useState } from "react";
import { Plus } from "lucide-react";
import { hospedeiro } from "../hospedeiro";
import { toSicroError } from "@core/errors";
import { selectActiveOccurrence, selectActiveWorkspacePath, useWorkspaceStore } from "@stores/workspaceStore";
import { useCroquiStore } from "../store/croquiStore";
import { makeOdontoDoc, serializeOdontoDoc, type Denticao, type VistaOdonto } from "../odonto/modelo";
import { calcularLayouts, OdontoDesenho } from "../odonto/desenho/OdontoDesenho";
import { CAIXA } from "../odonto/desenho/exportar";
import styles from "./NovoCorporalView.module.css";

const DENTICOES: { id: Denticao; nome: string }[] = [
  { id: "permanente", nome: "Permanente" },
  { id: "mista", nome: "Mista" },
  { id: "decidua", nome: "Decídua" },
];

function nomePadrao(existentes: string[]): string {
  let n = 1;
  while (existentes.includes(`Odontologia Legal ${n}`)) n++;
  return `Odontologia Legal ${n}`;
}

export function NovoOdontoView() {
  const workspacePath = useWorkspaceStore(selectActiveWorkspacePath);
  const occurrence = useWorkspaceStore(selectActiveOccurrence);
  const list = useCroquiStore((s) => s.list);
  const createCroqui = useCroquiStore((s) => s.createCroqui);
  const loadList = useCroquiStore((s) => s.loadList);
  const openCorpo = useCroquiStore((s) => s.openCorpo);
  const fechar = useCroquiStore((s) => s.fecharNovoOdonto);

  const [nome, setNome] = useState(() => nomePadrao(list.map((c) => c.title)));
  const [denticao, setDenticao] = useState<Denticao>("permanente");
  const [vista, setVista] = useState<VistaOdonto>("tecnica");
  const [busy, setBusy] = useState(false);
  const [erro, setErro] = useState<string | null>(null);

  const previa = useMemo(() => {
    const d = makeOdontoDoc("previa", "", { denticao });
    return { doc: d, lay: calcularLayouts(d, CAIXA.W, CAIXA.H) };
  }, [denticao]);

  const criar = async () => {
    if (!workspacePath || busy) return;
    setBusy(true);
    setErro(null);
    try {
      const titulo = nome.trim() || nomePadrao(list.map((c) => c.title));
      const created = await createCroqui(workspacePath, titulo, "odonto");
      const doc = { ...makeOdontoDoc(created.id, created.occurrence_id, { title: titulo, denticao }), vista };
      await hospedeiro().saveCroqui(workspacePath, created.id, serializeOdontoDoc(doc));
      await loadList(workspacePath);
      openCorpo(created.id);
      fechar();
    } catch (err) {
      setErro(toSicroError(err).message);
    } finally {
      setBusy(false);
    }
  };

  return (
    <div className={styles.wrap}>
      <header className={styles.header}>
        <button type="button" className={styles.crumb} onClick={fechar}>
          Croquis
        </button>
        <span className={styles.crumbSep}>›</span>
        <span className={styles.crumbAtual}>Novo croqui de Odontologia Legal</span>
        {occurrence?.titulo && <span className={styles.caso}>{occurrence.titulo}</span>}
      </header>
      <div className={styles.body}>
        <section className={styles.col} aria-label="Configuração do croqui">
          <label className={styles.campo}>
            <span className={styles.rotulo}>NOME</span>
            <input className={styles.input} value={nome} onChange={(e) => setNome(e.target.value)} disabled={busy} />
          </label>
          <div className={styles.bloco}>
            <span className={styles.rotulo}>DENTIÇÃO</span>
            <div className={styles.chips} role="group" aria-label="Dentição">
              {DENTICOES.map((d) => (
                <button key={d.id} type="button" aria-pressed={denticao === d.id} className={`${styles.chip} ${denticao === d.id ? styles.chipAtivo : ""}`} onClick={() => setDenticao(d.id)} disabled={busy}>
                  {d.nome}
                </button>
              ))}
            </div>
          </div>
          <div className={styles.bloco}>
            <span className={styles.rotulo}>VISTA</span>
            <div className={styles.chips} role="group" aria-label="Vista">
              {(["tecnica", "boca"] as const).map((v) => (
                <button key={v} type="button" aria-pressed={vista === v} className={`${styles.chip} ${vista === v ? styles.chipAtivo : ""}`} onClick={() => setVista(v)} disabled={busy}>
                  {v === "tecnica" ? "Técnica" : "Boca"}
                </button>
              ))}
            </div>
          </div>
          <div className={styles.espaco} />
          {erro && <p className={styles.erro}>{erro}</p>}
          <div className={styles.rodape}>
            <button type="button" className={styles.btn} onClick={fechar} disabled={busy}>
              Cancelar
            </button>
            <button type="button" className={styles.btnPrimario} onClick={() => void criar()} disabled={busy || !workspacePath}>
              <Plus size={16} /> Criar croqui
            </button>
          </div>
        </section>
        <section className={styles.previa} aria-label="Prévia">
          <div className={styles.previaTopo}>
            <span className={styles.rotulo}>PRÉVIA</span>
            <span className={styles.dica}>FDI · {DENTICOES.find((d) => d.id === denticao)?.nome}</span>
          </div>
          <div className={styles.previaCaixa}>
            <svg className={styles.previaSvg} viewBox={`0 0 ${CAIXA.W} ${CAIXA.H}`} style={{ background: "#fff", borderRadius: 8 }} role="img" aria-label="Prévia do odontograma">
              <OdontoDesenho doc={previa.doc} lay={previa.lay} vista={vista} id="np" estatico />
            </svg>
          </div>
        </section>
      </div>
    </div>
  );
}
