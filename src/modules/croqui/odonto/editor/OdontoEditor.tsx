/**
 * Editor do croqui de Odontologia Legal: pincéis à esquerda, odontograma (vista técnica ou boca)
 * no centro e o painel do dente + texto do laudo à direita. Grava o `.sicroodonto` pelo hospedeiro.
 */

import { useCallback, useEffect, useMemo, useRef, useState } from "react";
import { ArrowLeft, ChevronDown, FileDown, ImageDown, Redo2, Save, Undo2 } from "lucide-react";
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
  alternarDeciduo,
  alternarDente,
  alternarFace,
  anotarDente,
  arcadas,
  coerceOdontoDoc,
  definirMaterialProtese,
  desmarcarDente,
  estaNaBoca,
  marcarDente,
  marcarFace,
  NOME_MATERIAL_PROTESE,
  NOME_MATERIAL_RESTAURACAO,
  MATERIAIS_PROTESE,
  MATERIAIS_RESTAURACAO,
  serializeOdontoDoc,
  trocarDenticao,
  vizinhoNaTela,
  type Denticao,
  type Face,
  type MaterialProtese,
  type MaterialRestauracao,
  type SicroOdontoDoc,
  type VistaExportacao,
  type VistaOdonto,
} from "../modelo";
import { COR_RESTAURACAO, corProtese } from "../desenho/cores";
import { calcularLayouts, OdontoDesenho } from "../desenho/OdontoDesenho";
import { CAIXA, pngDoOdontograma } from "../desenho/exportar";
import { pdfDeJpeg } from "../../web/pdf";
import { FERRAMENTAS, POR_TECLA, type Pincel } from "./ferramentas";
import { Painel, type AcoesDoPainel } from "./Painel";
import pal from "../../editor/palette/Palette.module.css";
import styles from "./odonto.module.css";

const VISTAS_EXPORTACAO: { id: VistaExportacao; rotulo: string }[] = [
  { id: "tecnica", rotulo: "Técnica" },
  { id: "boca", rotulo: "Boca" },
  { id: "ambas", rotulo: "As duas" },
];

const digitando = (e: KeyboardEvent) => {
  const t = e.target as HTMLElement | null;
  return !!t && (t.tagName === "INPUT" || t.tagName === "TEXTAREA" || t.tagName === "SELECT" || t.isContentEditable);
};

interface Historico {
  doc: SicroOdontoDoc;
  passado: SicroOdontoDoc[];
  futuro: SicroOdontoDoc[];
}

async function jpegDe(png: string): Promise<{ bytes: Uint8Array; w: number; h: number }> {
  const im = new Image();
  im.src = png;
  await im.decode();
  const c = document.createElement("canvas");
  c.width = im.naturalWidth;
  c.height = im.naturalHeight;
  const cx = c.getContext("2d")!;
  cx.fillStyle = "#fff";
  cx.fillRect(0, 0, c.width, c.height);
  cx.drawImage(im, 0, 0);
  const b = await new Promise<Blob>((ok, falha) => c.toBlob((x) => (x ? ok(x) : falha(new Error("falha no JPEG"))), "image/jpeg", 0.92));
  return { bytes: new Uint8Array(await b.arrayBuffer()), w: c.width, h: c.height };
}

export function OdontoEditor() {
  useImmersive();
  const workspacePath = useWorkspaceStore(selectActiveWorkspacePath);
  const activeCroqui = useCroquiStore((s) => s.activeCroqui);
  const clearCurrent = useCroquiStore((s) => s.clearCurrent);
  const loadList = useCroquiStore((s) => s.loadList);
  const web = hospedeiro().tipo === "web";

  const [h, setH] = useState<Historico | null>(null);
  const [salvoJson, setSalvoJson] = useState<string | null>(null);
  const [pincel, setPincel] = useState<Pincel>("restauracao");
  const [matRest, setMatRest] = useState<MaterialRestauracao>("amalgama");
  const [matProt, setMatProt] = useState<MaterialProtese>("ouro");
  const [sel, setSel] = useState<number | null>(null);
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
        const d = coerceOdontoDoc(p.doc, { odonto_id: activeCroqui.id, occurrence_id: activeCroqui.occurrence_id, title: activeCroqui.title });
        setH({ doc: d, passado: [], futuro: [] });
        setSalvoJson(JSON.stringify(serializeOdontoDoc(d)));
      })
      .catch((e) => vivo && setErro(toSicroError(e).message));
    return () => {
      vivo = false;
    };
  }, [workspacePath, activeCroqui]);

  const sujo = useMemo(() => !!doc && salvoJson != null && JSON.stringify(serializeOdontoDoc(doc)) !== salvoJson, [doc, salvoJson]);

  /** Mudança com desfazer. */
  const aplicar = useCallback((fn: (d: SicroOdontoDoc) => SicroOdontoDoc) => {
    setH((s) => {
      if (!s) return s;
      let novo: SicroOdontoDoc;
      try {
        novo = fn(s.doc);
      } catch {
        return s;
      }
      if (novo === s.doc) return s;
      return { doc: novo, passado: [...s.passado.slice(-99), s.doc], futuro: [] };
    });
  }, []);
  /** Preferência da tela (vista, exportação): grava, sem entrar no desfazer. */
  const ajustar = useCallback((fn: (d: SicroOdontoDoc) => SicroOdontoDoc) => setH((s) => (s ? { ...s, doc: fn(s.doc) } : s)), []);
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
        const gravado = serializeOdontoDoc({ ...d, title: activeCroqui.title, updated_at: new Date().toISOString() });
        await hospedeiro().saveCroqui(workspacePath, activeCroqui.id, gravado);
        setSalvoJson(JSON.stringify(serializeOdontoDoc({ ...d, title: activeCroqui.title, updated_at: gravado.updated_at })));
        setH((s) => (s ? { ...s, doc: { ...s.doc, title: activeCroqui.title, updated_at: gravado.updated_at } } : s));
        await loadList(workspacePath);
        salvarMiniatura(workspacePath, activeCroqui.id, () => pngDoOdontograma(gravado, { vista: "boca", variante: "limpo" }, 1));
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
    async (variante: VarianteDoPng, vista?: VistaExportacao): Promise<string> => {
      const d = docRef.current;
      if (!d) throw new Error("odontograma indisponível");
      return pngDoOdontograma(d, {
        vista: vista ?? d.exportar,
        variante,
        titulo: activeCroqui?.title ?? d.title,
        rodape: `SICRO · ${new Date().toLocaleString("pt-BR")}`,
      });
    },
    [activeCroqui],
  );

  const exportar = useCallback(
    async (vista: VistaExportacao, formato: "png" | "pdf") => {
      if (!workspacePath || !activeCroqui) return;
      if (sujo && !(await salvar(true))) return;
      setOcupado(true);
      try {
        const png = await gerarPng("tecnico", vista);
        if (formato === "png") {
          const rel = await hospedeiro().exportCroquiPng(workspacePath, activeCroqui.id, { png_base64: png.split(",")[1] ?? png });
          hospedeiro().revelarExportado(workspacePath, String(rel));
        } else {
          const j = await jpegDe(png);
          const pdf = pdfDeJpeg(j.bytes, j.w, j.h);
          const b64 = await new Promise<string>((ok) => {
            const r = new FileReader();
            r.onload = () => ok(String(r.result).split(",")[1] ?? "");
            r.readAsDataURL(pdf);
          });
          const rel = await hospedeiro().exportCroquiPdf(workspacePath, activeCroqui.id, b64);
          hospedeiro().revelarExportado(workspacePath, String(rel));
        }
        await loadList(workspacePath);
        avisar(formato === "png" ? "PNG exportado." : "PDF exportado.");
      } catch (e) {
        avisar(`Falha ao exportar: ${toSicroError(e).message}`);
      } finally {
        setOcupado(false);
      }
    },
    [workspacePath, activeCroqui, sujo, salvar, gerarPng, avisar],
  );

  usePonteDoEditor({
    salvar: () => salvar(true),
    gerarPng: (v) => gerarPng(v),
    desfazer,
    refazer,
    escolherExportacao: (id) => ajustar((d) => ({ ...d, exportar: id as VistaExportacao })),
    exportacao: doc ? { opcoes: VISTAS_EXPORTACAO, atual: doc.exportar } : null,
    sujo,
    salvando: ocupado,
    podeDesfazer: !!h?.passado.length,
    podeRefazer: !!h?.futuro.length,
  });

  // ---------- clique no dente ----------
  const clicar = useCallback(
    (fdi: number, face: Face | null, numero: boolean) => {
      setSel(fdi);
      const d = docRef.current;
      if (!d) return;
      if (numero && d.denticao === "mista") {
        aplicar((x) => alternarDeciduo(x, fdi));
        return;
      }
      if (pincel === "selecionar") return;
      if (pincel === "restauracao") aplicar((x) => alternarFace(x, fdi, face ?? "O", { tipo: "restauracao", material: matRest }));
      else if (pincel === "carie") aplicar((x) => alternarFace(x, fdi, face ?? "O", { tipo: "carie" }));
      else if (pincel === "higido") aplicar((x) => marcarDente(x, fdi, "higido"));
      else aplicar((x) => alternarDente(x, fdi, pincel, pincel === "coroa" || pincel === "pontico" ? { material: matProt } : {}));
    },
    [pincel, matRest, matProt, aplicar],
  );

  const onClickSvg = useCallback(
    (e: React.MouseEvent<SVGSVGElement>) => {
      const alvo = e.target as Element;
      const g = alvo.closest("[data-fdi]");
      if (!g) {
        setSel(null);
        return;
      }
      const fdi = Number(g.getAttribute("data-fdi"));
      const face = (alvo.closest("[data-face]")?.getAttribute("data-face") ?? null) as Face | null;
      clicar(fdi, face, !!alvo.closest("[data-numero]"));
    },
    [clicar],
  );

  // ---------- teclado ----------
  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      if (digitando(e)) return;
      const mod = e.ctrlKey || e.metaKey;
      const k = e.key.toLowerCase();
      const d = docRef.current;
      if (!d) return;
      if (mod && k === "s") {
        e.preventDefault();
        void salvar();
      } else if (mod && k === "z" && !e.shiftKey) {
        e.preventDefault();
        desfazer();
      } else if (mod && (k === "y" || (k === "z" && e.shiftKey))) {
        e.preventDefault();
        refazer();
      } else if (mod || e.altKey) {
        return;
      } else if (k === "t" || k === "b") {
        ajustar((x) => ({ ...x, vista: k === "t" ? "tecnica" : "boca" }));
      } else if (/^[1-6]$/.test(k)) {
        const i = Number(k) - 1;
        if (pincel === "restauracao" && MATERIAIS_RESTAURACAO[i]) setMatRest(MATERIAIS_RESTAURACAO[i]!);
        if ((pincel === "coroa" || pincel === "pontico") && MATERIAIS_PROTESE[i]) setMatProt(MATERIAIS_PROTESE[i]!);
      } else if (POR_TECLA.has(k)) {
        setPincel(POR_TECLA.get(k)!);
      } else if (sel != null && (e.key === "ArrowLeft" || e.key === "ArrowRight" || e.key === "ArrowUp" || e.key === "ArrowDown")) {
        e.preventDefault();
        const a = arcadas(d);
        const fila = a.superior.includes(sel) ? a.superior : a.inferior.includes(sel) ? a.inferior : null;
        if (!fila) return;
        if (e.key === "ArrowLeft" || e.key === "ArrowRight") {
          const v = vizinhoNaTela(fila, sel, e.key === "ArrowLeft" ? -1 : 1);
          if (v != null) setSel(v);
        } else {
          const outra = fila === a.superior ? a.inferior : a.superior;
          const i = fila.indexOf(sel);
          const v = outra[Math.min(i, outra.length - 1)];
          if (v != null) setSel(v);
        }
      } else if (sel != null && (e.key === "Enter" || e.key === " ")) {
        e.preventDefault();
        clicar(sel, null, false);
      } else if (sel != null && (e.key === "Delete" || e.key === "Backspace")) {
        e.preventDefault();
        aplicar((x) => marcarDente(x, sel, "higido"));
      } else if (e.key === "Escape") {
        setSel(null);
      }
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, [salvar, desfazer, refazer, ajustar, aplicar, clicar, pincel, sel]);

  // A caixa acompanha a proporção da folha (no celular a boca fica em pé).
  const folhaRef = useRef<HTMLDivElement | null>(null);
  const [altCaixa, setAltCaixa] = useState(CAIXA.H);
  useEffect(() => {
    const el = folhaRef.current;
    if (!el) return;
    const medir = () => {
      const { width, height } = el.getBoundingClientRect();
      if (width > 0 && height > 0) setAltCaixa(Math.round(Math.min(1500, Math.max(560, (CAIXA.W * height) / width)) / 10) * 10);
    };
    const ro = new ResizeObserver(medir);
    ro.observe(el);
    medir();
    return () => ro.disconnect();
  }, [doc != null]);
  const lay = useMemo(() => (doc ? calcularLayouts(doc, CAIXA.W, altCaixa) : null), [doc, altCaixa]);

  const acoesPainel: AcoesDoPainel = useMemo(
    () => ({
      alternarEstado: (n, e) =>
        aplicar((x) => (estaNaBoca(x, n) && x.dentes[String(n)]?.estados.includes(e) ? desmarcarDente(x, n, e) : marcarDente(x, n, e, e === "coroa" || e === "pontico" ? { material: matProt } : {}))),
      higido: (n) => aplicar((x) => marcarDente(x, n, "higido")),
      material: (n, m) => aplicar((x) => definirMaterialProtese(x, n, m)),
      restauracao: (n, f, m) => aplicar((x) => marcarFace(x, n, f, m ? { tipo: "restauracao", material: m } : { tipo: "sem_restauracao" })),
      carie: (n, f, sim) => aplicar((x) => marcarFace(x, n, f, { tipo: sim ? "carie" : "sem_carie" })),
      obs: (n, t) => aplicar((x) => anotarDente(x, n, t)),
      trocarDeciduo: (n) => {
        aplicar((x) => alternarDeciduo(x, n));
      },
    }),
    [aplicar, matProt],
  );

  const voltar = useCallback(async () => {
    if (sujo) await salvar(true);
    clearCurrent();
  }, [sujo, salvar, clearCurrent]);

  if (erro) return <div className={styles.msg}>{erro}</div>;
  if (!doc || !lay) return <div className={styles.msg}>Abrindo o odontograma…</div>;

  const denticao = (d: Denticao) => aplicar((x) => trocarDenticao(x, d));
  const vista = (v: VistaOdonto) => ajustar((x) => ({ ...x, vista: v }));
  const comMaterialRest = pincel === "restauracao";
  const comMaterialProt = pincel === "coroa" || pincel === "pontico";

  return (
    <div className={styles.wrap}>
      <nav className={`${pal.rail} ${styles.trilho}`} aria-label="Pincéis">
        <button type="button" className={pal.back} onClick={() => void voltar()} title="Voltar para a lista">
          <ArrowLeft size={13} aria-hidden /> Croquis
        </button>
        {FERRAMENTAS.map((f, i) => {
          if (f === "sep") return <div key={`s${i}`} className={pal.sep} />;
          const Ic = f.icone;
          return (
            <button
              key={f.id}
              type="button"
              className={`${pal.entry} ${pincel === f.id ? pal.entryActive : ""}`}
              onClick={() => setPincel(f.id)}
              title={`${f.nome} (${f.tecla})`}
              aria-pressed={pincel === f.id}
            >
              <Ic size={18} aria-hidden style={{ color: f.cor }} />
              <span>{f.rotulo}</span>
            </button>
          );
        })}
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
                exportMenu.open({ clientX: r.right + 4, clientY: r.top, preventDefault: () => undefined, stopPropagation: () => undefined }, [
                  ...VISTAS_EXPORTACAO.map((v) => ({ label: `PNG · ${v.rotulo.toLowerCase()}`, icon: <ImageDown size={13} />, onSelect: () => void exportar(v.id, "png") })),
                  "separator" as const,
                  ...VISTAS_EXPORTACAO.map((v) => ({ label: `PDF · ${v.rotulo.toLowerCase()}`, icon: <FileDown size={13} />, onSelect: () => void exportar(v.id, "pdf") })),
                ]);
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
          <div className={styles.segmento} role="group" aria-label="Vista">
            {(["tecnica", "boca"] as const).map((v) => (
              <button key={v} type="button" aria-pressed={doc.vista === v} onClick={() => vista(v)} title={v === "tecnica" ? "Vista técnica (T)" : "Vista boca (B)"}>
                {v === "tecnica" ? "Técnica" : "Boca"}
              </button>
            ))}
          </div>
          <div className={styles.segmento} role="group" aria-label="Dentição">
            {(["permanente", "mista", "decidua"] as const).map((d) => (
              <button key={d} type="button" aria-pressed={doc.denticao === d} onClick={() => denticao(d)}>
                {d === "permanente" ? "Permanente" : d === "mista" ? "Mista" : "Decídua"}
              </button>
            ))}
          </div>
          {comMaterialRest && (
            <div className={styles.materiais} role="group" aria-label="Material da restauração">
              {MATERIAIS_RESTAURACAO.map((m, i) => (
                <button key={m} type="button" aria-pressed={matRest === m} onClick={() => setMatRest(m)} title={`${NOME_MATERIAL_RESTAURACAO[m]} (${i + 1})`}>
                  <span className={styles.bolinha} style={{ background: COR_RESTAURACAO[m] }} />
                  {NOME_MATERIAL_RESTAURACAO[m].replace(" composta", "").replace(" de vidro", "")}
                </button>
              ))}
            </div>
          )}
          {comMaterialProt && (
            <div className={styles.materiais} role="group" aria-label="Material da prótese">
              {MATERIAIS_PROTESE.map((m, i) => (
                <button key={m} type="button" aria-pressed={matProt === m} onClick={() => setMatProt(m)} title={`${NOME_MATERIAL_PROTESE[m]} (${i + 1})`}>
                  <span className={styles.bolinha} style={{ background: corProtese(m).escuro, borderColor: corProtese(m).borda }} />
                  {NOME_MATERIAL_PROTESE[m]}
                </button>
              ))}
            </div>
          )}
        </div>
        <div className={styles.palco} data-vista={doc.vista}>
          <div className={styles.folha} ref={folhaRef}>
            <svg
              className={styles.svg}
              viewBox={`0 0 ${CAIXA.W} ${altCaixa}`}
              preserveAspectRatio="xMidYMid meet"
              role="img"
              aria-label={`Odontograma, vista ${doc.vista === "tecnica" ? "técnica" : "boca"}`}
              onClick={onClickSvg}
              data-pincel={pincel}
            >
              <OdontoDesenho doc={doc} lay={lay} vista={doc.vista} id="od" selecionado={sel} />
            </svg>
          </div>
          {aviso && (
            <div className={styles.aviso} role="status">
              {aviso}
            </div>
          )}
        </div>
      </div>

      <Painel doc={doc} fdi={sel} acoes={acoesPainel} />
    </div>
  );
}
