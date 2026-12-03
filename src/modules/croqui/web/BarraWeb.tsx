/** Barra superior do croqui no LUPA (maquete aprovada): voltar, nome, estado da gravação, desfazer/refazer e Exportar. */

import { useEffect, useRef, useState } from "react";
import { ArrowLeft, Check, ChevronDown, FileImage, FileText, Lock, Pencil, Redo2, AlertTriangle, Undo2, Upload } from "lucide-react";
import { toSicroError } from "@core/errors";
import type { CroquiKind } from "@domain/croqui";
import { useWorkspaceStore } from "@stores/workspaceStore";
import { useCroquiStore } from "../store/croquiStore";
import { acoesDoEditor, usePonte } from "../ponte";
import { baixarArquivo, nomeDeArquivo, type HospedeiroWeb } from "../hospedeiro/web";
import { useEstadoWeb } from "./estado";
import { pdfDeJpeg } from "./pdf";
import type { InfoParaOLaudo, OpcoesDeMontagem } from "./tipos";
import styles from "./BarraWeb.module.css";

const TIPO: Record<CroquiKind, string> = {
  viario: "Croqui de trânsito",
  corporal: "Croqui de Medicina Legal",
  planta: "Croqui de planta",
  odonto: "Croqui de Odontologia Legal",
  veterinaria: "Croqui de Medicina Veterinária",
};

function hora(d: Date): string {
  return d.toLocaleTimeString("pt-BR", { hour: "2-digit", minute: "2-digit" });
}

function carregar(src: string): Promise<HTMLImageElement> {
  return new Promise((ok, erro) => {
    const im = new Image();
    im.onload = () => ok(im);
    im.onerror = () => erro(new Error("imagem exportada ilegível"));
    im.src = src;
  });
}

async function blobDeDataUrl(url: string): Promise<Blob> {
  return (await fetch(url)).blob();
}

export function BarraWeb({ opcoes, hosp, aoRecarregar }: { opcoes: OpcoesDeMontagem; hosp: HospedeiroWeb; aoRecarregar: () => void }) {
  const croqui = useCroquiStore((s) => s.activeCroqui);
  const ponte = usePonte();
  const { salvoEm, conflito, erro } = useEstadoWeb();
  const [editandoNome, setEditandoNome] = useState(false);
  const [menu, setMenu] = useState(false);
  const [ocupado, setOcupado] = useState<string | null>(null);
  const [aviso, setAviso] = useState<string | null>(null);
  const menuRef = useRef<HTMLDivElement | null>(null);
  const editor = ponte.ativo && croqui;
  // Assina a lista: recarregada depois de "Levar para o laudo", traz a figura ligada.
  const lista = useCroquiStore((s) => s.list);
  const figura = croqui && lista ? (hosp.figuraDe(croqui.id) ?? opcoes.figuraNoLaudo ?? null) : null;

  // Sair da página com alteração pendente avisa (o salvamento automático leva 3 s).
  useEffect(() => {
    const h = (e: BeforeUnloadEvent) => {
      if (usePonte.getState().sujo) e.preventDefault();
    };
    window.addEventListener("beforeunload", h);
    return () => window.removeEventListener("beforeunload", h);
  }, []);

  useEffect(() => {
    if (!menu) return;
    const fora = (e: PointerEvent) => {
      if (!menuRef.current?.contains(e.target as Node)) setMenu(false);
    };
    const esc = (e: KeyboardEvent) => e.key === "Escape" && setMenu(false);
    window.addEventListener("pointerdown", fora, true);
    window.addEventListener("keydown", esc);
    return () => {
      window.removeEventListener("pointerdown", fora, true);
      window.removeEventListener("keydown", esc);
    };
  }, [menu]);

  const avisar = (m: string) => {
    setAviso(m);
    window.setTimeout(() => setAviso((a) => (a === m ? null : a)), 4000);
  };

  async function salvarSePreciso(): Promise<boolean> {
    const a = acoesDoEditor();
    if (!a || !usePonte.getState().sujo || opcoes.somenteLeitura) return true;
    return a.salvar();
  }

  async function voltar() {
    await salvarSePreciso().catch(() => false);
    opcoes.aoVoltar?.();
  }

  async function executar(rotulo: string, f: () => Promise<void>) {
    setMenu(false);
    setOcupado(rotulo);
    try {
      await f();
    } catch (e) {
      avisar(toSicroError(e).message);
    } finally {
      setOcupado(null);
    }
  }

  const levarParaOLaudo = () =>
    executar("Levando para o laudo…", async () => {
      const a = acoesDoEditor();
      if (!a || !croqui) return;
      if (!(await salvarSePreciso())) throw new Error("não foi possível salvar antes de exportar");
      const url = await a.gerarPng("limpo");
      const im = await carregar(url);
      const pngHash = await hosp.gravarPngDoLaudo(croqui.id, await blobDeDataUrl(url));
      const info: InfoParaOLaudo = { croqui: croqui.id, nome: croqui.title, pngHash, largura: im.naturalWidth, altura: im.naturalHeight };
      opcoes.aoLevarParaLaudo?.(info);
      avisar(figura ? `Figura ${figura} atualizada.` : "Figura enviada ao laudo.");
      // A lista traz a figura ligada (o item vira "Atualizar Figura N").
      await useCroquiStore.getState().loadList(useWorkspaceStore.getState().activeWorkspacePath ?? "");
    });

  const baixarPng = () =>
    executar("Gerando PNG…", async () => {
      const a = acoesDoEditor();
      if (!a || !croqui) return;
      baixarArquivo(await blobDeDataUrl(await a.gerarPng("tecnico")), `${nomeDeArquivo(croqui.title)}.png`);
    });

  const baixarPdf = () =>
    executar("Gerando PDF…", async () => {
      const a = acoesDoEditor();
      if (!a || !croqui) return;
      const im = await carregar(await a.gerarPng("tecnico"));
      const c = document.createElement("canvas");
      c.width = im.naturalWidth;
      c.height = im.naturalHeight;
      const cx = c.getContext("2d")!;
      cx.fillStyle = "#ffffff";
      cx.fillRect(0, 0, c.width, c.height);
      cx.drawImage(im, 0, 0);
      const jpeg = await new Promise<Blob>((ok, falha) => c.toBlob((b) => (b ? ok(b) : falha(new Error("falha no JPEG"))), "image/jpeg", 0.92));
      const pdf = pdfDeJpeg(new Uint8Array(await jpeg.arrayBuffer()), c.width, c.height);
      baixarArquivo(pdf, `${nomeDeArquivo(croqui.title)}.pdf`);
    });

  function renomear(nome: string) {
    setEditandoNome(false);
    const n = nome.trim();
    if (!croqui || !n || n === croqui.title) return;
    hosp.renomear(croqui.id, n);
    useCroquiStore.setState((s) => ({
      activeCroqui: s.activeCroqui ? { ...s.activeCroqui, title: n } : s.activeCroqui,
      list: s.list.map((c) => (c.id === croqui.id ? { ...c, title: n } : c)),
    }));
    void acoesDoEditor()?.salvar();
  }

  async function ficarComOMeu() {
    if (!conflito) return;
    try {
      await hosp.adotarVersaoDoServidor(conflito.croqui);
      await acoesDoEditor()?.salvar();
    } catch (e) {
      avisar(toSicroError(e).message);
    }
  }

  const estado = opcoes.somenteLeitura ? (
    <span className={styles.estado}>
      <Lock size={15} aria-hidden /> Somente leitura
    </span>
  ) : conflito ? (
    <span className={`${styles.estado} ${styles.estadoRuim}`}>
      <AlertTriangle size={15} aria-hidden /> Conflito
    </span>
  ) : ponte.salvando ? (
    <span className={styles.estado}>Salvando…</span>
  ) : ponte.sujo ? (
    <span className={styles.estado}>Alterado</span>
  ) : salvoEm ? (
    <span className={`${styles.estado} ${styles.estadoBom}`}>
      <Check size={15} strokeWidth={2.4} aria-hidden /> <span className={styles.rotuloLongo}>Salvo&nbsp;</span>
      {hora(salvoEm)}
    </span>
  ) : null;

  return (
    <>
      <header className={styles.barra}>
        <button type="button" className={styles.voltar} onClick={() => void voltar()} aria-label="Voltar ao laudo">
          <ArrowLeft size={19} aria-hidden />
          <span className={styles.rotuloLongo}>Voltar ao laudo</span>
        </button>
        <div className={styles.titulo}>
          <span className={styles.sub}>{croqui ? TIPO[croqui.kind] : `Perícia ${opcoes.pericia}`}</span>
          {croqui && editandoNome ? (
            <input
              className={styles.nomeInput}
              defaultValue={croqui.title}
              autoFocus
              aria-label="Nome do croqui"
              onBlur={(e) => renomear(e.target.value)}
              onKeyDown={(e) => {
                if (e.key === "Enter") renomear(e.currentTarget.value);
                if (e.key === "Escape") setEditandoNome(false);
              }}
            />
          ) : (
            <button
              type="button"
              className={styles.nome}
              disabled={!croqui || opcoes.somenteLeitura}
              onClick={() => setEditandoNome(true)}
              title={croqui ? "Renomear" : undefined}
            >
              <span className={styles.nomeTexto}>{croqui ? croqui.title : "Croquis"}</span>
              {croqui && !opcoes.somenteLeitura && <Pencil size={14} aria-hidden className={styles.lapis} />}
            </button>
          )}
        </div>
        {editor && (
          <div className={styles.direita}>
            {ocupado ? <span className={styles.estado}>{ocupado}</span> : estado}
            <button type="button" className={styles.icone} aria-label="Desfazer" title="Desfazer" disabled={!ponte.podeDesfazer} onClick={() => acoesDoEditor()?.desfazer?.()}>
              <Undo2 size={18} aria-hidden />
            </button>
            <button type="button" className={styles.icone} aria-label="Refazer" title="Refazer" disabled={!ponte.podeRefazer} onClick={() => acoesDoEditor()?.refazer?.()}>
              <Redo2 size={18} aria-hidden />
            </button>
            <div className={styles.menuWrap} ref={menuRef}>
              <button type="button" className={styles.exportar} aria-haspopup="menu" aria-expanded={menu} disabled={!!ocupado} onClick={() => setMenu((m) => !m)}>
                <Upload size={18} aria-hidden />
                <span className={styles.rotuloLongo}>Exportar</span>
                <ChevronDown size={14} aria-hidden />
              </button>
              {menu && (
                <div className={styles.menu} role="menu">
                  {ponte.exportacao && (
                    <>
                      <div className={styles.opcoes} role="group" aria-label="Conteúdo">
                        {ponte.exportacao.opcoes.map((o) => (
                          <button
                            key={o.id}
                            type="button"
                            aria-pressed={ponte.exportacao?.atual === o.id}
                            onClick={() => acoesDoEditor()?.escolherExportacao?.(o.id)}
                          >
                            {o.rotulo}
                          </button>
                        ))}
                      </div>
                      <div className={styles.separador} />
                    </>
                  )}
                  <button type="button" role="menuitem" className={`${styles.item} ${styles.itemLaudo}`} disabled={opcoes.somenteLeitura} onClick={() => void levarParaOLaudo()}>
                    <FileText size={22} aria-hidden />
                    <span className={styles.itemTexto}>
                      <span className={styles.itemTitulo}>{figura ? `Atualizar Figura ${figura}` : "Levar para o laudo"}</span>
                    </span>
                  </button>
                  <div className={styles.separador} />
                  <button type="button" role="menuitem" className={styles.item} onClick={() => void baixarPng()}>
                    <FileImage size={20} aria-hidden />
                    <span className={styles.itemTitulo}>Imagem PNG</span>
                  </button>
                  <button type="button" role="menuitem" className={styles.item} onClick={() => void baixarPdf()}>
                    <FileText size={20} aria-hidden />
                    <span className={styles.itemTitulo}>PDF</span>
                  </button>
                </div>
              )}
            </div>
          </div>
        )}
      </header>
      {conflito && (
        <div className={styles.faixa} role="alert">
          <span>Este croqui foi alterado em outro lugar.</span>
          <button type="button" onClick={aoRecarregar}>
            Abrir a versão do servidor
          </button>
          <button type="button" onClick={() => void ficarComOMeu()}>
            Manter a minha
          </button>
        </div>
      )}
      {!conflito && erro && (
        <div className={styles.faixa} role="alert">
          <span>{erro}</span>
        </div>
      )}
      {aviso && (
        <div className={styles.aviso} role="status">
          {aviso}
        </div>
      )}
    </>
  );
}
