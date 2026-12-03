/** "Novo croqui de Medicina Veterinária": nome, espécie e vista inicial, com a prancha da vista. */

import { useState } from "react";
import { Plus } from "lucide-react";
import { hospedeiro } from "../hospedeiro";
import { toSicroError } from "@core/errors";
import { selectActiveOccurrence, selectActiveWorkspacePath, useWorkspaceStore } from "@stores/workspaceStore";
import { useCroquiStore } from "../store/croquiStore";
import { ESPECIES, NOME_ESPECIE, makeVetDoc, serializeVetDoc, vistaPadrao, vistasDe, type Especie } from "../veterinaria/modelo";
import { VistaAnimal } from "../veterinaria/desenho/VistaAnimal";
import styles from "./NovoCorporalView.module.css";

function nomePadrao(existentes: string[]): string {
  let n = 1;
  while (existentes.includes(`Medicina Veterinária ${n}`)) n++;
  return `Medicina Veterinária ${n}`;
}

export function NovoVeterinariaView() {
  const workspacePath = useWorkspaceStore(selectActiveWorkspacePath);
  const occurrence = useWorkspaceStore(selectActiveOccurrence);
  const list = useCroquiStore((s) => s.list);
  const createCroqui = useCroquiStore((s) => s.createCroqui);
  const loadList = useCroquiStore((s) => s.loadList);
  const openCorpo = useCroquiStore((s) => s.openCorpo);
  const fechar = useCroquiStore((s) => s.fecharNovoVeterinaria);

  const [nome, setNome] = useState(() => nomePadrao(list.map((c) => c.title)));
  const [especie, setEspecie] = useState<Especie>("cao");
  const [vista, setVista] = useState(() => vistaPadrao("cao"));
  const [busy, setBusy] = useState(false);
  const [erro, setErro] = useState<string | null>(null);

  const vistas = vistasDe(especie);
  const v = vistas.find((x) => x.id === vista) ?? vistas[0] ?? null;

  const escolherEspecie = (e: Especie) => {
    setEspecie(e);
    if (!vistasDe(e).some((x) => x.id === vista)) setVista(vistaPadrao(e));
  };

  const criar = async () => {
    if (!workspacePath || busy) return;
    setBusy(true);
    setErro(null);
    try {
      const titulo = nome.trim() || nomePadrao(list.map((c) => c.title));
      const created = await createCroqui(workspacePath, titulo, "veterinaria");
      const doc = makeVetDoc(created.id, created.occurrence_id, { title: titulo, especie, vista: v?.id });
      await hospedeiro().saveCroqui(workspacePath, created.id, serializeVetDoc(doc));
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
        <span className={styles.crumbAtual}>Novo croqui de Medicina Veterinária</span>
        {occurrence?.titulo && <span className={styles.caso}>{occurrence.titulo}</span>}
      </header>
      <div className={styles.body}>
        <section className={styles.col} aria-label="Configuração do croqui">
          <label className={styles.campo}>
            <span className={styles.rotulo}>NOME</span>
            <input className={styles.input} value={nome} onChange={(e) => setNome(e.target.value)} disabled={busy} />
          </label>
          <div className={styles.bloco}>
            <span className={styles.rotulo}>ESPÉCIE</span>
            <div className={styles.chips} role="group" aria-label="Espécie">
              {ESPECIES.map((e) => (
                <button key={e} type="button" aria-pressed={especie === e} className={`${styles.chip} ${especie === e ? styles.chipAtivo : ""}`} onClick={() => escolherEspecie(e)} disabled={busy}>
                  {NOME_ESPECIE[e]}
                </button>
              ))}
            </div>
          </div>
          <div className={styles.bloco}>
            <span className={styles.rotulo}>VISTA</span>
            <div className={styles.chips} role="group" aria-label="Vista">
              {vistas.map((x) => (
                <button key={x.id} type="button" aria-pressed={v?.id === x.id} className={`${styles.chip} ${v?.id === x.id ? styles.chipAtivo : ""}`} onClick={() => setVista(x.id)} disabled={busy}>
                  {x.nome}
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
            <span className={styles.dica}>
              {NOME_ESPECIE[especie]} · {v?.nome}
            </span>
          </div>
          <div className={styles.previaCaixa} style={{ background: "#fff" }}>
            {v && <VistaAnimal especie={especie} vista={v} marcas={[]} contornos className={styles.previaSvg} />}
          </div>
        </section>
      </div>
    </div>
  );
}
