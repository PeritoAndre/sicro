/**
 * F1: o bloco de um grupo repetível em "O que entra" (os trechos). Cada item: uma linha de cabeçalho ("Trecho k",
 * o tipo em botões segmentados, "Subir", "Descer", "Tirar trecho") e as linhas das entradas do tipo dele. No fim,
 * "Acrescentar trecho" com o menu dos tipos. Toda mudança é uma gravação só, por `store.definirItens` com as funções
 * de `documento.ts` (calculadas sobre o documento aberto na hora de gravar). Perda de valor pede confirmação.
 * F3: grupo com `min == max` (os veículos) = blocos fixos, cada um com a marca do número e a cor dele.
 * Dono: T4; F3: T8.
 */

import { useEffect, useRef, useState, type FocusEvent, type KeyboardEvent, type ReactNode } from "react";
import { ArrowDown, ArrowRight, ArrowUp, Plus, Trash2 } from "lucide-react";
import { ConfirmDialog } from "@components/Dialog/ConfirmDialog";
import type { CalculoDoc, DescricaoEntrada, DescricaoGrupo, DescricaoModelo } from "@domain/reconstrucao";
import { comItemNovo, comTipoDoItem, contagemDeItens, entradasDoTipo, perdidasNaTroca, semItem, tipoDoItem, trocarItens, type MudancaDeItens } from "../documento";
import { TRECHOS } from "../rotulos";
import { useReconstrucaoStore } from "../store/reconstrucaoStore";
import styles from "./Entra.module.css";
import { SENTIDO } from "./entrada";
import fixos from "./Veiculos.module.css";

export interface BlocoGrupoProps {
  workspacePath: string;
  modelo: DescricaoModelo;
  doc: CalculoDoc;
  grupo: DescricaoGrupo;
  /** A linha (e o editor) de uma entrada do item. */
  linha(d: DescricaoEntrada, item: number): ReactNode;
  /** Os itens mudaram de número: o estado das linhas do grupo (editor aberto, erros) deixa de valer. */
  onMudar(): void;
}

type Confirmacao = { acao: "tirar"; item: number } | { acao: "trocar"; item: number; tipo: number };
/** Onde o foco vai depois da gravação (o botão que o perito apertou, no lugar novo do item). */
type Foco = { item: number; alvo: "subir" | "descer" | "titulo" };

/** O item tem entrada fora do padrão (tirar perde o que o perito escolheu). */
function temValor(modelo: DescricaoModelo, doc: CalculoDoc, grupo: string, item: number): boolean {
  const doGrupo = (chave: string) => modelo.entradas.some((d) => d.chave === chave && d.grupo === grupo);
  return doc.entradas.some((e) => (e.item ?? 0) === item && doGrupo(e.chave) && e.procedencia.tipo !== "padrao");
}

export function BlocoGrupo({ workspacePath, modelo, doc, grupo, linha, onMudar }: BlocoGrupoProps) {
  const definirItens = useReconstrucaoStore((s) => s.definirItens);
  const [menu, setMenu] = useState(false);
  const [confirmacao, setConfirmacao] = useState<Confirmacao | null>(null);
  const foco = useRef<Foco | null>(null);
  const raiz = useRef<HTMLDivElement>(null);
  const botaoMenu = useRef<HTMLButtonElement>(null);
  const g = grupo.chave;
  const n = contagemDeItens(modelo, doc.entradas, g);
  const tipos = grupo.tipos ?? [];
  const titulo = (item: number) => `${grupo.rotulo} ${item + 1}`;

  // depois da gravação, o foco segue o item; botão desligado no lugar novo (1º, último) passa ao título
  useEffect(() => {
    const f = foco.current;
    if (!f || !raiz.current) return;
    foco.current = null;
    const item = raiz.current.querySelector<HTMLElement>(`[data-item-grupo="${Math.min(f.item, n - 1)}"]`);
    const rotulo = f.alvo === "subir" ? TRECHOS.subir : f.alvo === "descer" ? TRECHOS.descer : null;
    const botao = rotulo ? item?.querySelector<HTMLButtonElement>(`button[aria-label="${rotulo}"]:not(:disabled)`) : null;
    (botao ?? item?.querySelector<HTMLElement>("h4"))?.focus();
  }, [doc, n]);

  useEffect(() => {
    if (menu) raiz.current?.querySelector<HTMLElement>('[role="menuitem"]')?.focus();
  }, [menu]);

  // o menu fecha com clique fora do botão e do menu
  const acrescentarRef = useRef<HTMLDivElement>(null);
  useEffect(() => {
    if (!menu) return;
    const fora = (e: PointerEvent) => {
      if (!acrescentarRef.current?.contains(e.target as Node)) setMenu(false);
    };
    document.addEventListener("pointerdown", fora, true);
    return () => document.removeEventListener("pointerdown", fora, true);
  }, [menu]);
  // e quando o foco sai do botão e do menu
  const sairDoMenu = (e: FocusEvent<HTMLDivElement>) => {
    if (menu && !e.currentTarget.contains(e.relatedTarget as Node | null)) setMenu(false);
  };

  // a confirmação vale para o documento em que foi pedida: documento novo (os itens podem ter outro número), fecha
  useEffect(() => setConfirmacao(null), [doc]);

  // com gravação em curso o clique não faz nada: a tela ainda mostra o documento de antes
  const ocupado = () => useReconstrucaoStore.getState().ocupado;

  const mudar = (f: (m: DescricaoModelo, d: CalculoDoc) => MudancaDeItens, depois: Foco | null) => {
    if (ocupado()) return;
    const antes = useReconstrucaoStore.getState().aberto?.doc;
    foco.current = depois;
    // o estado das linhas do grupo só sai se o documento mudou; erro de gravação vai para `store.erro`
    const fim = () => {
      if (useReconstrucaoStore.getState().aberto?.doc !== antes) onMudar();
    };
    definirItens(workspacePath, f).then(fim, () => {
      if (foco.current === depois) foco.current = null;
      fim();
    });
  };

  const acrescentar = (tipo: number) => {
    if (ocupado()) return;
    setMenu(false);
    mudar((m, d) => comItemNovo(m, d, g, tipo), { item: n, alvo: "titulo" });
  };
  const tirar = (item: number) => mudar((m, d) => semItem(m, d, g, item), { item, alvo: "titulo" });
  const trocarTipo = (item: number, tipo: number) => mudar((m, d) => comTipoDoItem(m, d, g, item, tipo), null);

  const pedirTirar = (item: number) => {
    if (ocupado()) return;
    if (temValor(modelo, doc, g, item)) setConfirmacao({ acao: "tirar", item });
    else tirar(item);
  };
  const pedirTipo = (item: number, tipo: number) => {
    if (ocupado()) return;
    if (tipo === tipoDoItem(modelo, doc.entradas, g, item)) return;
    if (perdidasNaTroca(modelo, doc, g, item, tipo).length > 0) setConfirmacao({ acao: "trocar", item, tipo });
    else trocarTipo(item, tipo);
  };

  const teclaMenu = (e: KeyboardEvent<HTMLDivElement>) => {
    const itens = [...e.currentTarget.querySelectorAll<HTMLElement>('[role="menuitem"]')];
    const i = itens.indexOf(document.activeElement as HTMLElement);
    if (e.key === "Escape") {
      e.stopPropagation();
      setMenu(false);
      botaoMenu.current?.focus();
    } else if (e.key === "ArrowDown" || e.key === "ArrowUp") {
      e.preventDefault();
      const passo = e.key === "ArrowDown" ? 1 : -1;
      itens[(i + passo + itens.length) % itens.length]?.focus();
    }
  };

  // F3: grupo de itens fixos (min = max: os dois veículos): sem acrescentar, tirar nem mudar a ordem
  if (grupo.min === grupo.max) {
    return (
      <div className={styles.grupoItens} ref={raiz} data-grupo={g} data-fixo="">
        <ol className={styles.lista}>
          {Array.from({ length: n }, (_, item) => (
            <li key={item} className={`${styles.trecho} ${fixos.bloco} ${fixos[`v${item}`] ?? ""}`} data-item-grupo={item}>
              <div className={`${styles.trechoCabecalho} ${fixos.cabecalho}`}>
                <span className={fixos.marca} aria-hidden data-marca={item + 1}>
                  {item + 1}
                </span>
                <h4 className={styles.trechoTitulo} tabIndex={-1}>
                  {titulo(item)}
                </h4>
                {/* o 1 é a referência das direções (0°, a seta para a direita da figura) */}
                {item === 0 ? (
                  <span className={fixos.referencia} data-referencia="">
                    <ArrowRight size={14} aria-hidden />
                    {SENTIDO.referencia}
                  </span>
                ) : null}
              </div>
              <ul className={styles.lista}>{entradasDoTipo(modelo, g, tipoDoItem(modelo, doc.entradas, g, item)).map((d) => linha(d, item))}</ul>
            </li>
          ))}
        </ol>
      </div>
    );
  }

  return (
    <div className={styles.grupoItens} ref={raiz} data-grupo={g}>
      <ol className={styles.lista}>
        {Array.from({ length: n }, (_, item) => {
          const tipo = tipoDoItem(modelo, doc.entradas, g, item);
          return (
            <li key={item} className={styles.trecho} data-item-grupo={item}>
              <div className={styles.trechoCabecalho}>
                <h4 className={styles.trechoTitulo} tabIndex={-1}>
                  {titulo(item)}
                </h4>
                {tipos.length > 1 ? (
                  <div className={styles.segmentos} role="group" aria-label={TRECHOS.tipo}>
                    {tipos.map((t, j) => (
                      <button key={t.chave} type="button" className={styles.segmento} aria-pressed={j === tipo} onClick={() => pedirTipo(item, j)}>
                        {t.rotulo}
                      </button>
                    ))}
                  </div>
                ) : null}
                <span className={styles.trechoAcoes}>
                  <button
                    type="button"
                    className={styles.botaoIcone}
                    aria-label={TRECHOS.subir}
                    title={TRECHOS.subir}
                    disabled={item === 0}
                    onClick={() => mudar((m, d) => trocarItens(m, d, g, item, item - 1), { item: item - 1, alvo: "subir" })}
                  >
                    <ArrowUp size={13} aria-hidden />
                  </button>
                  <button
                    type="button"
                    className={styles.botaoIcone}
                    aria-label={TRECHOS.descer}
                    title={TRECHOS.descer}
                    disabled={item === n - 1}
                    onClick={() => mudar((m, d) => trocarItens(m, d, g, item, item + 1), { item: item + 1, alvo: "descer" })}
                  >
                    <ArrowDown size={13} aria-hidden />
                  </button>
                  <button type="button" className={styles.botaoIcone} aria-label={TRECHOS.tirar} title={TRECHOS.tirar} disabled={n <= grupo.min} onClick={() => pedirTirar(item)}>
                    <Trash2 size={13} aria-hidden />
                  </button>
                </span>
              </div>
              <ul className={styles.lista}>{entradasDoTipo(modelo, g, tipo).map((d) => linha(d, item))}</ul>
            </li>
          );
        })}
      </ol>
      <div className={styles.acrescentar} ref={acrescentarRef} onBlur={sairDoMenu}>
        <button
          ref={botaoMenu}
          type="button"
          className={styles.botaoAcrescentar}
          aria-haspopup="menu"
          aria-expanded={menu}
          disabled={n >= grupo.max}
          onClick={() => (tipos.length > 1 ? setMenu(!menu) : acrescentar(0))}
        >
          <Plus size={13} aria-hidden />
          {TRECHOS.acrescentar}
        </button>
        {menu && n < grupo.max ? (
          <div className={styles.menuTipos} role="menu" aria-label={TRECHOS.acrescentar} onKeyDown={teclaMenu}>
            {tipos.map((t, j) => (
              <button key={t.chave} type="button" role="menuitem" className={styles.segmento} onClick={() => acrescentar(j)}>
                {t.rotulo}
              </button>
            ))}
          </div>
        ) : null}
      </div>
      <ConfirmDialog
        open={confirmacao != null}
        title={confirmacao?.acao === "trocar" ? TRECHOS.trocarTitulo : TRECHOS.tirarTitulo}
        message={confirmacao ? titulo(confirmacao.item) : ""}
        confirmLabel={confirmacao?.acao === "trocar" ? TRECHOS.trocarConfirma : TRECHOS.tirarConfirma}
        cancelLabel={TRECHOS.cancelar}
        destructive
        onCancel={() => setConfirmacao(null)}
        onConfirm={() => {
          const c = confirmacao;
          setConfirmacao(null);
          if (c?.acao === "tirar") tirar(c.item);
          else if (c?.acao === "trocar") trocarTipo(c.item, c.tipo);
        }}
      />
    </div>
  );
}
