/**
 * Editor do croqui de Medicina Veterinária: prancha da vista no centro (clicar marca o achado escolhido) e a
 * ficha à direita (achados, escore corporal, PPBEA, texto do laudo). Grava o `.sicrovet` pelo hospedeiro.
 */

import { useCallback, useEffect, useMemo, useRef, useState } from "react";
import { ArrowLeft, ChevronDown, ImageDown, Redo2, Save, Undo2 } from "lucide-react";
import { useContextMenu } from "@components/ContextMenu/ContextMenu";
import { toSicroError } from "@core/errors";
import { useImmersive } from "@stores/immersiveStore";
import { selectActiveWorkspacePath, useWorkspaceStore } from "@stores/workspaceStore";
import { hospedeiro } from "../../hospedeiro";
import { usePonteDoEditor, type VarianteDoPng } from "../../ponte";
import { useCroquiStore } from "../../store/croquiStore";
import { salvarMiniatura } from "../../thumb";
import { useSalvamentoAutomatico } from "../../editor/useSalvamentoAutomatico";
import {
  CREDITOS,
  ESPECIES,
  NOME_ESPECIE,
  TIPOS_ACHADO,
  apagarMarca,
  coerceVetDoc,
  definirAgressao,
  definirEcc,
  definirPpbea,
  editarMarca,
  marcar,
  serializeVetDoc,
  trocarEspecie,
  vista as vistaDoCatalogo,
  vistasDe,
  type ExportacaoVet,
  type SicroVetDoc,
  type TipoAchado,
} from "../modelo";
import { VistaAnimal } from "../desenho/VistaAnimal";
import { pngDoVeterinario } from "../desenho/exportar";
import { Painel, type AcoesDoPainel } from "./Painel";
import pal from "../../editor/palette/Palette.module.css";
import styles from "./veterinaria.module.css";

const EXPORTACAO: { id: ExportacaoVet; rotulo: string }[] = [
  { id: "marcadas", rotulo: "Vistas marcadas" },
  { id: "atual", rotulo: "Vista aberta" },
];

const digitando = (e: KeyboardEvent) => {
  const t = e.target as HTMLElement | null;
  return !!t && (t.tagName === "INPUT" || t.tagName === "TEXTAREA" || t.tagName === "SELECT" || t.isContentEditable);
};

interface Historico {
  doc: SicroVetDoc;
  passado: SicroVetDoc[];
  futuro: SicroVetDoc[];
}

export function VeterinariaEditor() {
  useImmersive();
  const workspacePath = useWorkspaceStore(selectActiveWorkspacePath);
  const activeCroqui = useCroquiStore((s) => s.activeCroqui);
  const clearCurrent = useCroquiStore((s) => s.clearCurrent);
  const loadList = useCroquiStore((s) => s.loadList);
  const web = hospedeiro().tipo === "web";

  const [h, setH] = useState<Historico | null>(null);
  const [salvoJson, setSalvoJson] = useState<string | null>(null);
  const [tipo, setTipo] = useState<TipoAchado>("escoriacao");
  const [sel, setSel] = useState<number | null>(null);
  const [creditos, setCreditos] = useState(false);
  const [ocupado, setOcupado] = useState(false);
  const [aviso, setAviso] = useState<string | null>(null);
  const [erro, setErro] = useState<string | null>(null);
  const exportMenu = useContextMenu();
  const doc = h?.doc ?? null;

  const avisar = useCallback((m: string) => {
    setAviso(m);
    window.setTimeout(() => setAviso((a) => (a === m ? null : a)), 3500);
  }, []);

  // ---------- abrir ----------
  useEffect(() => {
    if (!workspacePath || !activeCroqui) return;
    let vivo = true;
    void hospedeiro()
      .readCroqui(workspacePath, activeCroqui.id)
      .then((p) => {
        if (!vivo) return;
        const d = coerceVetDoc(p.doc, { vet_id: activeCroqui.id, occurrence_id: activeCroqui.occurrence_id, title: activeCroqui.title });
        setH({ doc: d, passado: [], futuro: [] });
        setSalvoJson(JSON.stringify(serializeVetDoc(d)));
      })
      .catch((e) => vivo && setErro(toSicroError(e).message));
    return () => {
      vivo = false;
    };
  }, [workspacePath, activeCroqui]);

  const sujo = useMemo(() => !!doc && salvoJson != null && JSON.stringify(serializeVetDoc(doc)) !== salvoJson, [doc, salvoJson]);

  /** Mudança com desfazer; erro do modelo vira aviso. */
  const aplicar = useCallback(
    (fn: (d: SicroVetDoc) => SicroVetDoc) => {
      setH((s) => {
        if (!s) return s;
        let novo: SicroVetDoc;
        try {
          novo = fn(s.doc);
        } catch (e) {
          queueMicrotask(() => avisar(e instanceof Error ? e.message : String(e)));
          return s;
        }
        if (novo === s.doc) return s;
        return { doc: novo, passado: [...s.passado.slice(-99), s.doc], futuro: [] };
      });
    },
    [avisar],
  );
  /** Preferência da tela (vista, exportação): grava, sem entrar no desfazer. */
  const ajustar = useCallback((fn: (d: SicroVetDoc) => SicroVetDoc) => setH((s) => (s ? { ...s, doc: fn(s.doc) } : s)), []);
  const desfazer = useCallback(() => setH((s) => (s && s.passado.length ? { doc: s.passado[s.passado.length - 1]!, passado: s.passado.slice(0, -1), futuro: [s.doc, ...s.futuro] } : s)), []);
  const refazer = useCallback(() => setH((s) => (s && s.futuro.length ? { doc: s.futuro[0]!, passado: [...s.passado, s.doc], futuro: s.futuro.slice(1) } : s)), []);

  // ---------- salvar ----------
  const docRef = useRef(doc);
  docRef.current = doc;
  const salvar = useCallback(
    async (silencioso = false): Promise<boolean> => {
      const d = docRef.current;
      if (!workspacePath || !activeCroqui || !d) return false;
      setOcupado(true);
      try {
        const gravado = serializeVetDoc({ ...d, title: activeCroqui.title, updated_at: new Date().toISOString() });
        await hospedeiro().saveCroqui(workspacePath, activeCroqui.id, gravado);
        setSalvoJson(JSON.stringify(gravado));
        setH((s) => (s ? { ...s, doc: { ...s.doc, title: activeCroqui.title, updated_at: gravado.updated_at } } : s));
        await loadList(workspacePath);
        salvarMiniatura(workspacePath, activeCroqui.id, () => pngDoVeterinario(gravado, { variante: "limpo" }, 0.5));
        if (!silencioso) avisar("Salvo.");
        return true;
      } catch (e) {
        avisar(`Falha ao salvar: ${toSicroError(e).message}`);
        return false;
      } finally {
        setOcupado(false);
      }
    },
    [workspacePath, activeCroqui, loadList, avisar],
  );
  useSalvamentoAutomatico(sujo, () => salvar(true), !ocupado);

  // ---------- exportar ----------
  const gerarPng = useCallback(
    async (variante: VarianteDoPng, exportar?: ExportacaoVet): Promise<string> => {
      const d = docRef.current;
      if (!d) throw new Error("croqui indisponível");
      return pngDoVeterinario(exportar ? { ...d, exportar } : d, {
        variante,
        titulo: activeCroqui?.title ?? d.title,
        rodape: `SICRO · ${new Date().toLocaleString("pt-BR")}`,
      });
    },
    [activeCroqui],
  );

  const exportarPng = useCallback(
    async (exportar: ExportacaoVet) => {
      if (!workspacePath || !activeCroqui) return;
      if (sujo && !(await salvar(true))) return;
      setOcupado(true);
      try {
        const png = await gerarPng("tecnico", exportar);
        const rel = await hospedeiro().exportCroquiPng(workspacePath, activeCroqui.id, { png_base64: png.split(",")[1] ?? png });
        hospedeiro().revelarExportado(workspacePath, String(rel));
        await loadList(workspacePath);
        avisar("PNG exportado.");
      } catch (e) {
        avisar(`Falha ao exportar: ${toSicroError(e).message}`);
      } finally {
        setOcupado(false);
      }
    },
    [workspacePath, activeCroqui, sujo, salvar, gerarPng, loadList, avisar],
  );

  usePonteDoEditor({
    salvar: () => salvar(true),
    gerarPng: (v) => gerarPng(v),
    desfazer,
    refazer,
    escolherExportacao: (id) => ajustar((d) => ({ ...d, exportar: id as ExportacaoVet })),
    exportacao: doc ? { opcoes: EXPORTACAO, atual: doc.exportar } : null,
    sujo,
    salvando: ocupado,
    podeDesfazer: !!h?.passado.length,
    podeRefazer: !!h?.futuro.length,
  });

  // ---------- teclado ----------
  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      if (digitando(e)) return;
      const mod = e.ctrlKey || e.metaKey;
      const k = e.key.toLowerCase();
      if (mod && k === "s") {
        e.preventDefault();
        void salvar();
      } else if (mod && k === "z" && !e.shiftKey) {
        e.preventDefault();
        desfazer();
      } else if (mod && (k === "y" || (k === "z" && e.shiftKey))) {
        e.preventDefault();
        refazer();
      } else if (sel != null && (e.key === "Delete" || e.key === "Backspace")) {
        e.preventDefault();
        aplicar((x) => apagarMarca(x, sel));
        setSel(null);
      } else if (e.key === "Escape") {
        setSel(null);
      }
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, [salvar, desfazer, refazer, aplicar, sel]);

  // Marca apagada pelo desfazer: a seleção não aponta para o nada.
  useEffect(() => {
    if (doc && sel != null && sel > doc.marcas.length) setSel(null);
  }, [doc, sel]);

  const acoesPainel: AcoesDoPainel = useMemo(
    () => ({
      selecionar: (n) => {
        setSel(n);
        const m = n != null ? docRef.current?.marcas[n - 1] : null;
        if (m && m.vista !== docRef.current?.vista) ajustar((x) => ({ ...x, vista: m.vista }));
      },
      apagar: (n) => {
        aplicar((x) => apagarMarca(x, n));
        setSel(null);
      },
      editar: (n, c) => aplicar((x) => editarMarca(x, n, c)),
      ecc: (escala, valor) => aplicar((x) => definirEcc(x, escala, valor)),
      ppbea: (g, n) => aplicar((x) => definirPpbea(x, g, n)),
      agressao: (sim) => aplicar((x) => definirAgressao(x, sim)),
    }),
    [aplicar, ajustar],
  );

  const voltar = useCallback(async () => {
    if (sujo) await salvar(true);
    clearCurrent();
  }, [sujo, salvar, clearCurrent]);

  if (erro) return <div className={styles.msg}>{erro}</div>;
  if (!doc) return <div className={styles.msg}>Abrindo o croqui…</div>;

  const vistas = vistasDe(doc.especie);
  const v = vistaDoCatalogo(doc.especie, doc.vista) ?? vistas[0] ?? null;
  const porVista = new Map<string, number>();
  for (const m of doc.marcas) if (m.especie === doc.especie) porVista.set(m.vista, (porVista.get(m.vista) ?? 0) + 1);

  return (
    <div className={styles.wrap}>
      <nav className={`${pal.rail} ${styles.trilho}`} aria-label="Ações">
        <button type="button" className={pal.back} onClick={() => void voltar()} title="Voltar para a lista">
          <ArrowLeft size={13} aria-hidden /> Croquis
        </button>
        <div className={pal.spacer} />
        {!web && (
          <>
            <button type="button" className={pal.bottomBtn} disabled={!h?.passado.length} onClick={desfazer} title="Desfazer (Ctrl+Z)">
              <Undo2 size={13} aria-hidden />
            </button>
            <button type="button" className={pal.bottomBtn} disabled={!h?.futuro.length} onClick={refazer} title="Refazer (Ctrl+Y)">
              <Redo2 size={13} aria-hidden />
            </button>
            <button type="button" className={pal.bottomBtn} disabled={ocupado} onClick={() => void salvar()} title="Salvar (Ctrl+S)">
              <Save size={13} aria-hidden /> Salvar
            </button>
            <button
              type="button"
              className={`${pal.bottomBtn} ${pal.bottomPrimary}`}
              disabled={ocupado}
              aria-haspopup="menu"
              onClick={(e) => {
                const r = e.currentTarget.getBoundingClientRect();
                exportMenu.open(
                  { clientX: r.right + 4, clientY: r.top, preventDefault: () => undefined, stopPropagation: () => undefined },
                  EXPORTACAO.map((x) => ({ label: `PNG · ${x.rotulo.toLowerCase()}`, icon: <ImageDown size={13} />, onSelect: () => void exportarPng(x.id) })),
                );
              }}
            >
              Exportar <ChevronDown size={12} aria-hidden />
            </button>
            {exportMenu.element}
          </>
        )}
      </nav>

      <div className={styles.centro}>
        <div className={styles.barra}>
          <div className={styles.segmento} role="group" aria-label="Espécie">
            {ESPECIES.map((e) => (
              <button
                key={e}
                type="button"
                aria-pressed={doc.especie === e}
                disabled={doc.marcas.length > 0 && doc.especie !== e}
                onClick={() => aplicar((x) => trocarEspecie(x, e))}
              >
                {NOME_ESPECIE[e]}
              </button>
            ))}
          </div>
          <div className={styles.segmento} role="group" aria-label="Vista">
            {vistas.map((x) => (
              <button key={x.id} type="button" aria-pressed={v?.id === x.id} onClick={() => ajustar((d) => ({ ...d, vista: x.id }))}>
                {x.nome}
                {porVista.get(x.id) ? <span className={styles.conta}>{porVista.get(x.id)}</span> : null}
              </button>
            ))}
          </div>
          <label className={styles.achado}>
            <span>Achado</span>
            <select value={tipo} onChange={(e) => setTipo(e.target.value as TipoAchado)} aria-label="Achado ao clicar">
              {TIPOS_ACHADO.map((t) => (
                <option key={t.id} value={t.id}>
                  {t.nome}
                </option>
              ))}
            </select>
          </label>
        </div>
        <div className={styles.palco}>
          <div className={styles.folha}>
            {v && (
              <VistaAnimal
                className={styles.prancha}
                especie={doc.especie}
                vista={v}
                marcas={doc.marcas}
                selecionada={sel}
                aoMarcar={(regiao, x, y) => {
                  const n = doc.marcas.length + 1;
                  aplicar((d) => marcar(d, { vista: v.id, regiao, tipo, x, y }));
                  setSel(n);
                }}
                aoSelecionar={setSel}
              />
            )}
          </div>
          <div className={styles.rodape}>
            <button type="button" className={styles.creditosBotao} onClick={() => setCreditos((c) => !c)} aria-expanded={creditos}>
              Créditos das pranchas
            </button>
          </div>
          {creditos && (
            <pre className={styles.creditos} onClick={() => setCreditos(false)}>
              {CREDITOS}
            </pre>
          )}
          {aviso && (
            <div className={styles.aviso} role="status">
              {aviso}
            </div>
          )}
        </div>
      </div>

      <Painel doc={doc} sel={sel} acoes={acoesPainel} />
    </div>
  );
}
