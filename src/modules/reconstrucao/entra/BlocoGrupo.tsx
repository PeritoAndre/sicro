/**
 * F1: o bloco de um grupo repetível em "O que entra" (os trechos). Cada item: uma linha de cabeçalho ("Trecho k",
 * o tipo em botões segmentados, "Subir", "Descer", "Tirar trecho") e as linhas das entradas do tipo dele. No fim,
 * "Acrescentar trecho" com o menu dos tipos. Toda mudança é uma gravação só, por `store.definirItens` com as funções
 * de `documento.ts` (calculadas sobre o documento aberto na hora de gravar). Perda de valor pede confirmação.
 * F3: grupo com `min == max` (os veículos) = blocos fixos, cada um com a marca do número e a cor dele.
 * F4: o grupo `estacao` (guinada) com os rótulos de `ESTACOES`, sem tipo; a estação 1 diz "início da marca".
 * F5: o grupo `estacao_dano` (perfil de esmagamento) com `ESTACOES_DANO`: abre com as `min` estações à vista
 * (`contagemDeItens` já conta `min` sem entrada; vazias só na tela) e "Tirar" some no mínimo; os veículos do ΔV sem a referência das direções (não há ângulo).
 * Dono: T4; F3: T8; F4: T9; F5: T11.
 */

import { useEffect, useRef, useState, type FocusEvent, type KeyboardEvent, type ReactNode } from "react";
import { ArrowDown, ArrowRight, ArrowUp, Plus, Trash2 } from "lucide-react";
import { ConfirmDialog } from "@components/Dialog/ConfirmDialog";
import type { CalculoDoc, DescricaoEntrada, DescricaoGrupo, DescricaoModelo } from "@domain/reconstrucao";
import { comItemNovo, comTipoDoItem, contagemDeItens, entradasDoTipo, GRUPO_ESTACAO_DANO, perdidasNaTroca, semItem, tipoDoItem, trocarItens, type MudancaDeItens } from "../documento";
import { ESTACOES, ESTACOES_DANO, MOMENTUM, TRECHOS } from "../rotulos";
import { useReconstrucaoStore } from "../store/reconstrucaoStore";
import styles from "./Entra.module.css";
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

/** Rótulos das ações pelo grupo: `estacao` → `ESTACOES`; `estacao_dano` → `ESTACOES_DANO`; o resto (os trechos) → `TRECHOS`. */
type RotulosDoGrupo = Record<"acrescentar" | "tirar" | "tirarTitulo" | "tirarConfirma" | "subir" | "descer" | "cancelar", string>;
export function rotulosDoGrupo(grupo: string): RotulosDoGrupo {
  return grupo === "estacao" ? ESTACOES : grupo === GRUPO_ESTACAO_DANO ? ESTACOES_DANO : TRECHOS;
}

/** Título do item: "Trecho 2", "Estação 1 · início da marca" (a estação 1 é a do início da marca, a principal). */
export function tituloDoItem(grupo: DescricaoGrupo, item: number): string {
  const t = `${grupo.rotulo} ${item + 1}`;
  return grupo.chave === "estacao" && item === 0 ? `${t} · ${ESTACOES.inicio}` : t;
}

/** Marca das entradas postas no lugar dos itens vazios do fim (`comVazios`); saem antes da gravação. */
const VAZIO = Symbol("vazio");
type Mudar = (m: DescricaoModelo, d: CalculoDoc) => MudancaDeItens;

/**
 * CONTRATO: F4. Item novo de grupo sem padrão (a estação: corda e flecha não têm) não tem entrada para gravar, e o
 * documento conta os itens pela maior entrada (`contagemDeItens`, `calculo::forma_de`): o item vazio do fim vive
 * só na tela até ganhar uma entrada. Para mover e tirar com ele, a mudança de `documento.ts` roda sobre o documento
 * com uma entrada marcada em cada item vazio do fim (contagem = `total`) e as marcadas saem do resultado. Vazio no
 * meio (depois de subir um vazio) é um item sem entradas, que o documento já representa.
 */
export function comVazios(grupo: string, total: number, f: Mudar): Mudar {
  return (m, d) => {
    const n = contagemDeItens(m, d.entradas, grupo);
    const chave = m.entradas.find((x) => x.grupo === grupo)?.chave;
    if (!chave || n >= total) return f(m, d);
    const marcadas = Array.from({ length: total - n }, (_, k) => ({
      chave,
      item: n + k,
      unidade: "m" as const,
      distribuicao: { tipo: "fixo" as const, valor: 0 },
      procedencia: { tipo: "padrao" as const },
      [VAZIO]: true,
    }));
    const r = f(m, { ...d, entradas: [...d.entradas, ...marcadas] });
    return { ...r, entradas: r.entradas.filter((e) => !(VAZIO in e)) };
  };
}

/** O item tem entrada fora do padrão (tirar perde o que o perito escolheu). */
function temValor(modelo: DescricaoModelo, doc: CalculoDoc, grupo: string, item: number): boolean {
  const doGrupo = (chave: string) => modelo.entradas.some((d) => d.chave === chave && d.grupo === grupo);
  return doc.entradas.some((e) => (e.item ?? 0) === item && doGrupo(e.chave) && e.procedencia.tipo !== "padrao");
}

export function BlocoGrupo({ workspacePath, modelo, doc, grupo, linha, onMudar }: BlocoGrupoProps) {
  const definirItens = useReconstrucaoStore((s) => s.definirItens);
  const [menu, setMenu] = useState(false);
  const [confirmacao, setConfirmacao] = useState<Confirmacao | null>(null);
  // itens vazios do fim (só na tela): o total pedido, para o documento aberto
  const [alvo, setAlvo] = useState<{ id: string; total: number } | null>(null);
  const foco = useRef<Foco | null>(null);
  const raiz = useRef<HTMLDivElement>(null);
  const botaoMenu = useRef<HTMLButtonElement>(null);
  const g = grupo.chave;
  const n = contagemDeItens(modelo, doc.entradas, g);
  const N = Math.min(grupo.max, Math.max(n, alvo?.id === doc.id ? alvo.total : 0));
  // F5: no perfil de esmagamento "Tirar" some no mínimo (nos outros grupos, desligado como antes)
  const semTirar = g === GRUPO_ESTACAO_DANO && N <= grupo.min;
  // fecho F4 (leve 9, T9-revisão D3): o número de itens visto do documento aberto. Se cai por fora do bloco (o
  // "Tirar" do editor leva a última entrada do último item), o item fica na tela, vazio, em vez de sumir.
  const visto = useRef<{ id: string; n: number } | null>(null);
  const emCurso = useRef(false);
  useEffect(() => {
    const v = visto.current;
    if (v && v.id === doc.id && n < v.n && !emCurso.current) {
      const total = v.n;
      setAlvo((a) => ({ id: doc.id, total: Math.max(total, a?.id === doc.id ? a.total : 0) }));
    }
    visto.current = { id: doc.id, n };
  }, [doc.id, n]);
  const tipos = grupo.tipos ?? [];
  const R = rotulosDoGrupo(g);
  const titulo = (item: number) => tituloDoItem(grupo, item);

  // depois da gravação, o foco segue o item; botão desligado no lugar novo (1º, último) passa ao título
  useEffect(() => {
    const f = foco.current;
    if (!f || !raiz.current) return;
    foco.current = null;
    const item = raiz.current.querySelector<HTMLElement>(`[data-item-grupo="${Math.min(f.item, N - 1)}"]`);
    const rotulo = f.alvo === "subir" ? R.subir : f.alvo === "descer" ? R.descer : null;
    const botao = rotulo ? item?.querySelector<HTMLButtonElement>(`button[aria-label="${rotulo}"]:not(:disabled)`) : null;
    (botao ?? item?.querySelector<HTMLElement>("h4"))?.focus();
  }, [doc, N]);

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

  const mudar = (f0: Mudar, depois: Foco | null, naoGravou?: () => void) => {
    if (ocupado()) return;
    const f = comVazios(g, N, f0);
    const antes = useReconstrucaoStore.getState().aberto?.doc;
    foco.current = depois;
    emCurso.current = true;
    // o estado das linhas do grupo só sai se o documento mudou; erro de gravação vai para `store.erro`
    const fim = () => {
      emCurso.current = false;
      const agora = useReconstrucaoStore.getState().aberto?.doc;
      if (agora === antes) {
        naoGravou?.();
        return;
      }
      // a mudança é do bloco: o número novo é o visto (D3 não a desfaz)
      if (agora) visto.current = { id: agora.id, n: contagemDeItens(modelo, agora.entradas, g) };
      onMudar();
    };
    definirItens(workspacePath, f).then(fim, () => {
      if (foco.current === depois) foco.current = null;
      fim();
    });
  };

  const acrescentar = (tipo: number) => {
    if (ocupado()) return;
    setMenu(false);
    // sem padrão no tipo, nada a gravar: o item vazio aparece só na tela
    if (entradasDoTipo(modelo, g, tipo).every((d) => d.padrao == null)) {
      foco.current = { item: N, alvo: "titulo" };
      setAlvo({ id: doc.id, total: N + 1 });
      return;
    }
    mudar((m, d) => comItemNovo(m, d, g, tipo), { item: N, alvo: "titulo" });
  };
  const tirar = (item: number) => {
    if (ocupado()) return;
    // com total pedido na tela (vazias, ou um vazio no meio que já foi do fim), ele cai junto
    const pedido = alvo?.id === doc.id ? alvo : null;
    if (pedido) setAlvo({ id: doc.id, total: N - 1 });
    // vazio do fim: só na tela
    if (item >= n) {
      foco.current = { item, alvo: "titulo" };
      onMudar();
      return;
    }
    // fecho F4 (leve 9, T9-revisão D2): se a gravação não muda o documento, o total pedido volta (as vazias ficam)
    mudar((m, d) => semItem(m, d, g, item), { item, alvo: "titulo" }, () => setAlvo(pedido));
  };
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
    const comAngulo = modelo.entradas.some((d) => d.grupo === g && d.grandeza === "angulo");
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
                {/* o 1 é a referência das direções (0°, a seta para a direita da figura); F5: só com ângulo no grupo */}
                {item === 0 && comAngulo ? (
                  <span className={fixos.referencia} data-referencia="">
                    <ArrowRight size={14} aria-hidden />
                    {MOMENTUM.referencia}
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
        {Array.from({ length: N }, (_, item) => {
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
                    aria-label={R.subir}
                    title={R.subir}
                    disabled={item === 0}
                    onClick={() => mudar((m, d) => trocarItens(m, d, g, item, item - 1), { item: item - 1, alvo: "subir" })}
                  >
                    <ArrowUp size={13} aria-hidden />
                  </button>
                  <button
                    type="button"
                    className={styles.botaoIcone}
                    aria-label={R.descer}
                    title={R.descer}
                    disabled={item === N - 1}
                    onClick={() => mudar((m, d) => trocarItens(m, d, g, item, item + 1), { item: item + 1, alvo: "descer" })}
                  >
                    <ArrowDown size={13} aria-hidden />
                  </button>
                  {semTirar ? null : (
                    <button type="button" className={styles.botaoIcone} aria-label={R.tirar} title={R.tirar} disabled={N <= grupo.min} onClick={() => pedirTirar(item)}>
                      <Trash2 size={13} aria-hidden />
                    </button>
                  )}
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
          aria-haspopup={tipos.length > 1 ? "menu" : undefined}
          aria-expanded={tipos.length > 1 ? menu : undefined}
          disabled={N >= grupo.max}
          onClick={() => (tipos.length > 1 ? setMenu(!menu) : acrescentar(0))}
        >
          <Plus size={13} aria-hidden />
          {R.acrescentar}
        </button>
        {menu && N < grupo.max ? (
          <div className={styles.menuTipos} role="menu" aria-label={R.acrescentar} onKeyDown={teclaMenu}>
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
        title={confirmacao?.acao === "trocar" ? TRECHOS.trocarTitulo : R.tirarTitulo}
        message={confirmacao ? titulo(confirmacao.item) : ""}
        confirmLabel={confirmacao?.acao === "trocar" ? TRECHOS.trocarConfirma : R.tirarConfirma}
        cancelLabel={R.cancelar}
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
