/**
 * Editor do croqui de Medicina Legal: modo (local de crime | necropsia), prancha, tipo da lesão ou achado,
 * a folha justa ao desenho e a ficha à direita (marca selecionada, lista, texto do laudo). Grava o
 * `.sicrocorpo` pelo hospedeiro; o formato antigo migra ao abrir.
 */

import { useCallback, useEffect, useLayoutEffect, useMemo, useRef, useState } from "react";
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
import { pdfDeJpeg } from "../../web/pdf";
import {
  ACHADOS_NECROPSIA,
  FAMILIAS,
  TIPOS_LESAO,
  abrirPrancha,
  adicionarMarca,
  apagarMarca,
  arrasta,
  contorna,
  coerceMedicinaDoc,
  gruposDe,
  infoFamilia,
  limparMarcas,
  nomeFamilia,
  prancha as pranchaDoCatalogo,
  pranchasDe,
  reavaliarRegiao,
  serializeMedicinaDoc,
  trocarMarca,
  trocarModo,
  vista as vistaDoCatalogo,
  type ExportacaoML,
  type Familia,
  type MarcaML,
  type SicroMedicinaDoc,
  type Vista,
} from "../modelo";
import { VistaML } from "../desenho/VistaML";
import { desenharLesao } from "../desenho/lesoes";
import { desenharAchado } from "../desenho/achados";
import { pngDaMedicinaLegal } from "../desenho/exportar";
import { Painel, type AcoesDoPainel } from "./Painel";
import pal from "../../editor/palette/Palette.module.css";
import styles from "./medicina.module.css";

const EXPORTACAO: { id: ExportacaoML; rotulo: string }[] = [
  { id: "marcadas", rotulo: "Pranchas marcadas" },
  { id: "atual", rotulo: "Prancha aberta" },
];

const digitando = (e: KeyboardEvent) => {
  const t = e.target as HTMLElement | null;
  return !!t && (t.tagName === "INPUT" || t.tagName === "TEXTAREA" || t.tagName === "SELECT" || t.isContentEditable);
};

/** Ícone do chip: a própria lesão em miniatura. */
function icone(tipo: string): string {
  const base: Record<string, unknown> = { x: 9, y: 9, rot: tipo === "incisa" || tipo === "defesa" ? -30 : tipo === "perfurocortante" ? -35 : 0, uid: `ic${tipo}`, seed: 4 };
  const p: Record<string, unknown> = { d: 7, comp: 15, larg: tipo === "sulco" ? 3.4 : 2.2, rx: 7, ry: 5, alt: 7, espac: 4, raio_tat: 9 };
  if (tipo === "mordedura") p.larg = 14;
  if (tipo === "perfurocortante") Object.assign(p, { comp: 11, larg: 4 });
  if (tipo === "contusa") p.larg = 4;
  if (tipo === "defesa") Object.assign(p, { comp: 9, larg: 1.6 });
  if (tipo === "faf_saida") p.d = 8;
  if (tipo === "outro") p.d = 11;
  const extra: Record<string, Record<string, unknown>> = {
    escoriacao: { estrias: 30 },
    equimose: { cor: "violacea" },
    hematoma: { cor: "violacea" },
    queimadura: { grau: 2 },
    sulco: { tipo: "estrangulamento", curv: 0.06 },
    defesa: { n: 3 },
    incisa: { cauda: true },
  };
  return `<svg width="18" height="18" viewBox="0 0 18 18" aria-hidden="true">${desenharLesao(tipo, { ...p, ...(extra[tipo] ?? {}), ...base })}</svg>`;
}
const ICONES = Object.fromEntries(TIPOS_LESAO.map((t) => [t.id, icone(t.id)]));

/** Ícone do achado da necropsia (o próprio desenho em miniatura). */
function iconeAchado(tipo: string): string {
  const lin = ["fratura", "trajeto", "laceracao", "ruptura", "corpo_estranho"].includes(tipo);
  const p: Record<string, unknown> = { x: 9, y: 9, rot: lin && tipo !== "trajeto" ? -35 : 0, uid: `ia${tipo}`, seed: 6, esp: 0.4, osso: ["fratura", "fratura_cominutiva", "afundamento", "orificio_entrada", "orificio_saida"].includes(tipo) };
  Object.assign(p, { d: 8, comp: 15, larg: 1.4, rx: 7, ry: 5, frag: 5, irreg: 0.6, bisel: "externo" });
  if (tipo === "laceracao") p.larg = 2.4;
  if (tipo === "ruptura") p.larg = 4.5;
  if (tipo === "corpo_estranho") p.comp = 14;
  if (tipo === "fratura_cominutiva") p.d = 15;
  if (tipo === "orificio_entrada" || tipo === "orificio_saida") p.d = 5.5;
  if (tipo === "perfuracao") p.d = 6;
  if (tipo === "outro") p.d = 11;
  return `<svg width="18" height="18" viewBox="0 0 18 18" aria-hidden="true">${desenharAchado(tipo, p)}</svg>`;
}
const ICONES_NEC = Object.fromEntries(ACHADOS_NECROPSIA.map((t) => [t.id, iconeAchado(t.id)]));

interface Historico {
  doc: SicroMedicinaDoc;
  passado: SicroMedicinaDoc[];
  futuro: SicroMedicinaDoc[];
  chave: string | null;
}

/** Tamanho das vistas na folha: cabe na área (altura e largura), lado a lado. */
function encaixe(vs: Vista[], W: number, H: number): number {
  if (!vs.length || W <= 0 || H <= 0) return 0;
  const gap = 18 * (vs.length - 1);
  const alt = Math.max(...vs.map((v) => v.altura));
  const larg = vs.reduce((s, v) => s + v.largura, 0);
  return Math.max(0.05, Math.min((H - 26) / alt, (W - gap) / larg));
}

export function MedicinaLegalEditor() {
  useImmersive();
  const workspacePath = useWorkspaceStore(selectActiveWorkspacePath);
  const activeCroqui = useCroquiStore((s) => s.activeCroqui);
  const clearCurrent = useCroquiStore((s) => s.clearCurrent);
  const loadList = useCroquiStore((s) => s.loadList);
  const web = hospedeiro().tipo === "web";

  const [h, setH] = useState<Historico | null>(null);
  const [salvoJson, setSalvoJson] = useState<string | null>(null);
  const [tipos, setTipos] = useState<Record<Familia, string>>({ externo: "perfurocortante", necropsia: "fratura" });
  const [sel, setSel] = useState<number | null>(null);
  const [dica, setDica] = useState<string | null>(null);
  const [creditos, setCreditos] = useState(false);
  const [ocupado, setOcupado] = useState(false);
  const [aviso, setAviso] = useState<string | null>(null);
  const [erro, setErro] = useState<string | null>(null);
  const [area, setArea] = useState({ w: 0, h: 0 });
  const palcoRef = useRef<HTMLDivElement | null>(null);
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
        const d = coerceMedicinaDoc(p.doc, { corpo_id: activeCroqui.id, occurrence_id: activeCroqui.occurrence_id, title: activeCroqui.title });
        setH({ doc: d, passado: [], futuro: [], chave: null });
        // Documento antigo migrado conta como mudança: grava no formato novo.
        const original = JSON.stringify(p.doc);
        const novo = JSON.stringify(serializeMedicinaDoc(d));
        setSalvoJson(original === novo || (p.doc as { schema_version?: string } | null)?.schema_version === "1.0.0" ? novo : original);
      })
      .catch((e) => vivo && setErro(toSicroError(e).message));
    return () => {
      vivo = false;
    };
  }, [workspacePath, activeCroqui]);

  const sujo = useMemo(() => !!doc && salvoJson != null && JSON.stringify(serializeMedicinaDoc(doc)) !== salvoJson, [doc, salvoJson]);

  /** Mudança com desfazer; a mesma `chave` seguida (um controle arrastado) vira um passo só. */
  const aplicar = useCallback(
    (fn: (d: SicroMedicinaDoc) => SicroMedicinaDoc, chave?: string) => {
      setH((s) => {
        if (!s) return s;
        let novo: SicroMedicinaDoc;
        try {
          novo = fn(s.doc);
        } catch (e) {
          queueMicrotask(() => avisar(e instanceof Error ? e.message : String(e)));
          return s;
        }
        if (novo === s.doc) return s;
        if (chave && chave === s.chave) return { ...s, doc: novo };
        return { doc: novo, passado: [...s.passado.slice(-99), s.doc], futuro: [], chave: chave ?? null };
      });
    },
    [avisar],
  );
  /** Preferência da tela (modo, prancha, exportação): grava, sem entrar no desfazer. */
  const ajustar = useCallback((fn: (d: SicroMedicinaDoc) => SicroMedicinaDoc) => setH((s) => (s ? { ...s, doc: fn(s.doc) } : s)), []);
  const desfazer = useCallback(() => setH((s) => (s && s.passado.length ? { doc: s.passado[s.passado.length - 1]!, passado: s.passado.slice(0, -1), futuro: [s.doc, ...s.futuro], chave: null } : s)), []);
  const refazer = useCallback(() => setH((s) => (s && s.futuro.length ? { doc: s.futuro[0]!, passado: [...s.passado, s.doc], futuro: s.futuro.slice(1), chave: null } : s)), []);

  // ---------- salvar ----------
  const docRef = useRef(doc);
  docRef.current = doc;
  const salvar = useCallback(
    async (silencioso = false): Promise<boolean> => {
      const d = docRef.current;
      if (!workspacePath || !activeCroqui || !d) return false;
      setOcupado(true);
      try {
        const gravado = serializeMedicinaDoc({ ...d, title: activeCroqui.title, updated_at: new Date().toISOString() });
        await hospedeiro().saveCroqui(workspacePath, activeCroqui.id, gravado);
        setSalvoJson(JSON.stringify(gravado));
        setH((s) => (s ? { ...s, doc: { ...s.doc, title: activeCroqui.title, updated_at: gravado.updated_at } } : s));
        await loadList(workspacePath);
        salvarMiniatura(workspacePath, activeCroqui.id, () => pngDaMedicinaLegal(gravado, { variante: "limpo" }, 0.5));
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
    async (variante: VarianteDoPng, exportar?: ExportacaoML): Promise<string> => {
      const d = docRef.current;
      if (!d) throw new Error("croqui indisponível");
      return pngDaMedicinaLegal(exportar ? { ...d, exportar } : d, {
        variante,
        titulo: activeCroqui?.title ?? d.title,
        rodape: `SICRO · ${new Date().toLocaleString("pt-BR")}`,
      });
    },
    [activeCroqui],
  );

  const exportar = useCallback(
    async (qual: ExportacaoML, formato: "png" | "pdf") => {
      if (!workspacePath || !activeCroqui) return;
      if (sujo && !(await salvar(true))) return;
      setOcupado(true);
      try {
        const png = await gerarPng("tecnico", qual);
        if (formato === "png") {
          const rel = await hospedeiro().exportCroquiPng(workspacePath, activeCroqui.id, { png_base64: png.split(",")[1] ?? png });
          hospedeiro().revelarExportado(workspacePath, String(rel));
        } else {
          const im = new Image();
          await new Promise<void>((ok, falha) => {
            im.onload = () => ok();
            im.onerror = () => falha(new Error("imagem"));
            im.src = png;
          });
          const c = document.createElement("canvas");
          c.width = im.width;
          c.height = im.height;
          const cx = c.getContext("2d")!;
          cx.fillStyle = "#fff";
          cx.fillRect(0, 0, c.width, c.height);
          cx.drawImage(im, 0, 0);
          const jpeg = await new Promise<Blob>((ok, falha) => c.toBlob((b) => (b ? ok(b) : falha(new Error("jpeg"))), "image/jpeg", 0.92));
          const pdf = pdfDeJpeg(new Uint8Array(await jpeg.arrayBuffer()), c.width, c.height);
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
    [workspacePath, activeCroqui, sujo, salvar, gerarPng, loadList, avisar],
  );

  usePonteDoEditor({
    salvar: () => salvar(true),
    gerarPng: (v) => gerarPng(v),
    desfazer,
    refazer,
    escolherExportacao: (id) => ajustar((d) => ({ ...d, exportar: id as ExportacaoML })),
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

  useEffect(() => {
    if (doc && sel != null && sel > doc.marcas.length) setSel(null);
  }, [doc, sel]);

  // ---------- área da folha ----------
  useLayoutEffect(() => {
    const el = palcoRef.current;
    if (!el) return;
    const medir = () => setArea({ w: el.clientWidth - 48, h: el.clientHeight - 64 });
    const ro = new ResizeObserver(medir);
    ro.observe(el);
    medir();
    return () => ro.disconnect();
  }, [doc !== null]);

  const acoesPainel: AcoesDoPainel = useMemo(
    () => ({
      selecionar: (n) => {
        setSel(n);
        const m = n != null ? docRef.current?.marcas[n - 1] : null;
        const pid = m ? vistaDoCatalogo(m.vista)?.prancha : null;
        if (pid) ajustar((x) => (x.pranchas[pranchaDoCatalogo(pid)!.familia] === pid && x.modo === pranchaDoCatalogo(pid)!.familia ? x : abrirPrancha(x, pid)));
      },
      apagar: (n) => {
        aplicar((x) => apagarMarca(x, n));
        setSel(null);
      },
      limpar: () => {
        aplicar(limparMarcas);
        setSel(null);
      },
      mudar: (n, fn, chave) => aplicar((x) => trocarMarca(x, n, reavaliarRegiao(fn(x.marcas[n - 1]!))), chave),
    }),
    [aplicar, ajustar],
  );

  const voltar = useCallback(async () => {
    if (sujo) await salvar(true);
    clearCurrent();
  }, [sujo, salvar, clearCurrent]);

  if (erro) return <div className={styles.msg}>{erro}</div>;
  if (!doc) return <div className={styles.msg}>Abrindo o croqui…</div>;

  const modo = doc.modo;
  const pr = pranchaDoCatalogo(doc.pranchas[modo]) ?? pranchasDe(modo)[0]!;
  const vistas = pr.vistas.map((id) => vistaDoCatalogo(id)).filter((v): v is Vista => !!v);
  const s = encaixe(vistas, area.w, area.h);
  const tipo = tipos[modo];
  const porPrancha = new Map<string, number>();
  for (const m of doc.marcas) {
    const p = vistaDoCatalogo(m.vista)?.prancha;
    if (p) porPrancha.set(p, (porPrancha.get(p) ?? 0) + 1);
  }
  const porModo = (f: Familia) => doc.marcas.filter((m) => vistaDoCatalogo(m.vista)?.familia === f).length;
  const conta = (n: number | undefined) => (n ? <span className={styles.conta}>{n}</span> : null);
  const grupoAtual = pr.grupo;
  const vistaAberta = vistas[0]?.id ?? "";
  const ajuda = arrasta(vistaAberta, tipo) ? "Arraste do início ao fim." : contorna(vistaAberta, tipo) ? "Arraste contornando a área, ou clique." : "";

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
                  EXPORTACAO.flatMap((x) => [
                    { label: `PNG · ${x.rotulo.toLowerCase()}`, icon: <ImageDown size={13} />, onSelect: () => void exportar(x.id, "png") },
                    { label: `PDF · ${x.rotulo.toLowerCase()}`, icon: <FileDown size={13} />, onSelect: () => void exportar(x.id, "pdf") },
                  ]),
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
          <div className={styles.linha}>
            <div className={styles.segmento} role="group" aria-label="Modo">
              {FAMILIAS.map((f) => (
                <button
                  key={f}
                  type="button"
                  aria-pressed={modo === f}
                  onClick={() => {
                    setSel(null);
                    ajustar((d) => trocarModo(d, f));
                  }}
                >
                  {nomeFamilia(f)}
                  {conta(porModo(f))}
                </button>
              ))}
            </div>
            {modo === "necropsia" && (
              <div className={styles.segmento} role="group" aria-label="Grupo">
                {gruposDe("necropsia").map((g) => (
                  <button key={g} type="button" aria-pressed={grupoAtual === g} onClick={() => ajustar((d) => abrirPrancha(d, pranchasDe("necropsia").find((p) => p.grupo === g)!.id))}>
                    {g}
                  </button>
                ))}
              </div>
            )}
          </div>
          <div className={styles.fila} role="group" aria-label="Prancha">
            {pranchasDe(modo)
              .filter((p) => modo === "externo" || p.grupo === grupoAtual)
              .map((p) => (
                <button key={p.id} type="button" className={styles.chip} aria-pressed={p.id === pr.id} onClick={() => ajustar((d) => abrirPrancha(d, p.id))}>
                  {p.nome}
                  {conta(porPrancha.get(p.id))}
                </button>
              ))}
          </div>
          {modo === "externo" ? (
            <div className={styles.fila} role="group" aria-label="Lesão">
              {TIPOS_LESAO.map((t) => (
                <button key={t.id} type="button" className={styles.chip} aria-pressed={tipo === t.id} onClick={() => setTipos((x) => ({ ...x, externo: t.id }))}>
                  <span className={styles.icone} dangerouslySetInnerHTML={{ __html: ICONES[t.id]! }} />
                  {t.nome}
                </button>
              ))}
            </div>
          ) : (
            <div className={styles.fila} role="group" aria-label="Achado">
              {ACHADOS_NECROPSIA.map((t) => (
                <button key={t.id} type="button" className={styles.chip} aria-pressed={tipo === t.id} onClick={() => setTipos((x) => ({ ...x, necropsia: t.id }))}>
                  <span className={styles.icone} dangerouslySetInnerHTML={{ __html: ICONES_NEC[t.id]! }} />
                  {t.nome}
                </button>
              ))}
            </div>
          )}
        </div>
        <div className={styles.palco} ref={palcoRef}>
          <div className={styles.folha} data-ml-folha="">
            {vistas.map((v) => (
              <figure key={v.id} className={styles.vista}>
                <VistaML
                  vista={v}
                  marcas={doc.marcas}
                  sel={sel}
                  tipo={tipo}
                  largura={Math.round(v.largura * s)}
                  altura={Math.round(v.altura * s)}
                  aoCriar={(m: MarcaML) => {
                    const n = doc.marcas.length + 1;
                    aplicar((d) => adicionarMarca(d, m));
                    setSel(n);
                  }}
                  aoTrocar={(n, m) => aplicar((d) => trocarMarca(d, n, m))}
                  aoSelecionar={setSel}
                  aoDica={setDica}
                />
                {(vistas.length > 1 || modo === "externo") && <figcaption>{v.titulo}</figcaption>}
              </figure>
            ))}
            {dica && <div className={styles.dica}>{dica}</div>}
          </div>
          <div className={styles.rodape}>
            <span>{ajuda}</span>
            <span>Desenho fora de escala; as medidas vêm dos campos.</span>
            <button type="button" className={styles.creditosBotao} onClick={() => setCreditos((c) => !c)} aria-expanded={creditos}>
              Créditos das pranchas
            </button>
          </div>
          {creditos && (
            <pre className={styles.creditos} onClick={() => setCreditos(false)}>
              {infoFamilia(modo).creditos}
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
