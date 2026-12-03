/** "Novo croqui de Medicina Legal" (tipo interno "corporal"): nome, modo (local de crime ou necropsia) e prancha, com a prévia. */

import { useEffect, useRef, useState } from "react";
import { Plus } from "lucide-react";
import { hospedeiro } from "../hospedeiro";
import { toSicroError } from "@core/errors";
import { selectActiveOccurrence, selectActiveWorkspacePath, useWorkspaceStore } from "@stores/workspaceStore";
import { useCroquiStore } from "../store/croquiStore";
import { FAMILIAS, makeMedicinaDoc, nomeDaPrancha, nomeFamilia, pranchaPadrao, pranchasDe, prancha as pranchaDoCatalogo, serializeMedicinaDoc, vista as vistaDoCatalogo, type Familia } from "../medicina/modelo";
import { urlDaPrancha } from "../medicina/desenho/arte";
import styles from "./NovoCorporalView.module.css";

function nomePadrao(existentes: string[]): string {
  let n = 1;
  while (existentes.includes(`Medicina Legal ${n}`)) n++;
  return `Medicina Legal ${n}`;
}

/** As vistas da prancha lado a lado, cabendo na caixa. */
function Previa({ id }: { id: string }) {
  const ref = useRef<HTMLDivElement>(null);
  const [t, setT] = useState({ w: 0, h: 0 });
  useEffect(() => {
    const el = ref.current;
    if (!el) return;
    const ro = new ResizeObserver(() => setT({ w: el.clientWidth, h: el.clientHeight }));
    ro.observe(el);
    setT({ w: el.clientWidth, h: el.clientHeight });
    return () => ro.disconnect();
  }, []);
  const vs = (pranchaDoCatalogo(id)?.vistas ?? []).map((v) => vistaDoCatalogo(v)!).filter(Boolean);
  const alt = Math.max(1, ...vs.map((v) => v.altura));
  const larg = vs.reduce((s, v) => s + v.largura, 0) || 1;
  const s = Math.max(0.01, Math.min((t.h - 8) / alt, (t.w - 16 - 16 * (vs.length - 1)) / larg));
  return (
    <div ref={ref} style={{ width: "100%", height: "100%", display: "flex", alignItems: "flex-end", justifyContent: "center", gap: 16 }}>
      {vs.map((v) => (
        <img key={v.id} src={urlDaPrancha(v.imagem) ?? ""} alt={v.titulo} width={Math.round(v.largura * s)} height={Math.round(v.altura * s)} style={{ display: "block" }} />
      ))}
    </div>
  );
}

export function NovoCorporalView() {
  const workspacePath = useWorkspaceStore(selectActiveWorkspacePath);
  const occurrence = useWorkspaceStore(selectActiveOccurrence);
  const list = useCroquiStore((s) => s.list);
  const createCroqui = useCroquiStore((s) => s.createCroqui);
  const loadList = useCroquiStore((s) => s.loadList);
  const openCorpo = useCroquiStore((s) => s.openCorpo);
  const fechar = useCroquiStore((s) => s.fecharNovoCorporal);

  const [nome, setNome] = useState(() => nomePadrao(list.map((c) => c.title)));
  const [modo, setModo] = useState<Familia>("externo");
  const [prancha, setPrancha] = useState<Record<Familia, string>>({ externo: pranchaPadrao("externo"), necropsia: pranchaPadrao("necropsia") });
  const [busy, setBusy] = useState(false);
  const [erro, setErro] = useState<string | null>(null);
  const atual = prancha[modo];

  const criar = async () => {
    if (!workspacePath || busy) return;
    setBusy(true);
    setErro(null);
    try {
      const titulo = nome.trim() || nomePadrao(list.map((c) => c.title));
      const created = await createCroqui(workspacePath, titulo, "corporal");
      const doc = makeMedicinaDoc(created.id, created.occurrence_id, { title: titulo, modo });
      doc.pranchas = { ...prancha };
      await hospedeiro().saveCroqui(workspacePath, created.id, serializeMedicinaDoc(doc));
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
        <span className={styles.crumbAtual}>Novo croqui de Medicina Legal</span>
        {occurrence?.titulo && <span className={styles.caso}>{occurrence.titulo}</span>}
      </header>
      <div className={styles.body}>
        <section className={styles.col} aria-label="Configuração do croqui">
          <label className={styles.campo}>
            <span className={styles.rotulo}>NOME</span>
            <input className={styles.input} value={nome} onChange={(e) => setNome(e.target.value)} disabled={busy} />
          </label>
          <div className={styles.bloco}>
            <span className={styles.rotulo}>MODO</span>
            <div className={styles.chips} role="group" aria-label="Modo">
              {FAMILIAS.map((f) => (
                <button key={f} type="button" aria-pressed={modo === f} className={`${styles.chip} ${modo === f ? styles.chipAtivo : ""}`} onClick={() => setModo(f)} disabled={busy}>
                  {nomeFamilia(f)}
                </button>
              ))}
            </div>
          </div>
          <div className={styles.bloco}>
            <span className={styles.rotulo}>PRANCHA</span>
            <div className={styles.chips} role="group" aria-label="Prancha">
              {pranchasDe(modo).map((p) => (
                <button
                  key={p.id}
                  type="button"
                  aria-pressed={atual === p.id}
                  className={`${styles.chip} ${atual === p.id ? styles.chipAtivo : ""}`}
                  onClick={() => setPrancha((x) => ({ ...x, [modo]: p.id }))}
                  disabled={busy}
                >
                  {modo === "necropsia" ? nomeDaPrancha(p.id) : p.nome}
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
              {nomeFamilia(modo)} · {nomeDaPrancha(atual)}
            </span>
          </div>
          <div className={styles.previaCaixa} style={{ background: "#fff" }}>
            <Previa key={atual} id={atual} />
          </div>
        </section>
      </div>
    </div>
  );
}
