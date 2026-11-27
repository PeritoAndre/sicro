/**
 * Uma entrada em "O que entra": rótulo, valor central com a unidade, faixa, chip de procedência colorido, o ícone
 * do estado da origem e o ícone de cada aviso de estado da entrada (`CalculoAberto.avisos`). Os textos de valor e
 * faixa vêm prontos do resultado (`EntradaResumo`); sem resultado (cálculo incompleto ou inválido), o valor
 * digitado como foi digitado (`textoDoValor`), só no valor fixo e na média, e o valor lido do croqui ou do vídeo
 * como o Rust formatou (`EstadoOrigem.valor_texto`); nunca uma conta. F4: na superelevação, o lado (`Superelevacao`)
 * ao lado do valor. F5: o estado do par A/B da biblioteca (ícone com nome). Dono: T2; F4: T9; F5: T11.
 */

import type { ReactNode } from "react";
import { BookOpen, Calculator, CircleAlert, CircleCheck, CircleOff, Info, Link2, MapPin, PenLine, RefreshCw, SlidersHorizontal, TriangleAlert, Unlink2, Video } from "lucide-react";
import type { Aviso, DescricaoEntrada, EntradaResumo, EntradaVinculada, SituacaoOrigem, TipoProcedencia } from "@domain/reconstrucao";
import { comUnidade, ENTRA, NIVEL, ORIGEM, PROCEDENCIA, RIGIDEZ } from "../rotulos";
import { textoDoValor } from "./CampoValor";
import { ehSuperelevacao, Superelevacao } from "./Superelevacao";
import sup from "./Superelevacao.module.css";
import styles from "./Entra.module.css";

export interface LinhaEntradaProps {
  descricao: DescricaoEntrada;
  /** `null` = entrada ainda não escolhida. */
  entrada: EntradaVinculada | null;
  resumo: EntradaResumo | null;
  origem: SituacaoOrigem | null;
  /** O valor lido da entrada (croqui, vídeo) como o Rust formatou; mostrado quando ainda não há resultado. */
  textoLido?: string;
  onEditar(): void;
  onLerDeNovo(): void;
  // CONTRATO: quatro campos opcionais a mais (o cabeçalho pede o ícone dos avisos de estado e "o erro aparece" no "Ler de novo").
  /** Avisos de estado desta entrada. */
  avisos?: readonly Aviso[];
  /** Mensagem do erro da última ação desta linha (ícone). */
  erro?: string | null;
  /** O editor desta entrada está aberto. */
  aberta?: boolean;
  /** Ação em curso nesta linha ("Ler de novo" desligado). */
  ocupada?: boolean;
  // CONTRATO: F1, opcional a mais: o item da entrada em grupo (vai em `data-item`; fora de grupo, ausente).
  item?: number;
  // CONTRATO: F3, opcional a mais: a saída de grupo do cálculo de origem (`rotulo` no `title`, `item` à vista).
  saidaDaOrigem?: { rotulo: string; item: string };
  // CONTRATO: F5 (T11), opcional a mais: o estado do par A/B da biblioteca (ausente: nenhum ícone).
  par?: "par" | "desfeito";
}

const ICONE: Record<TipoProcedencia, ReactNode> = {
  croqui: <MapPin size={13} aria-hidden />,
  video: <Video size={13} aria-hidden />,
  biblioteca: <BookOpen size={13} aria-hidden />,
  calculo: <Calculator size={13} aria-hidden />,
  informado: <PenLine size={13} aria-hidden />,
  padrao: <SlidersHorizontal size={13} aria-hidden />,
};

const ICONE_ORIGEM: Record<SituacaoOrigem, ReactNode> = {
  atual: <CircleCheck size={15} aria-hidden />,
  desatualizada: <TriangleAlert size={15} aria-hidden />,
  ausente: <CircleOff size={15} aria-hidden />,
};

/** Origens que se leem de novo (o croqui, o vídeo e o outro cálculo mudam fora do documento). */
export const RELEITURA: ReadonlySet<TipoProcedencia> = new Set<TipoProcedencia>(["croqui", "video", "calculo"]);

/** Detalhe da procedência, como dado: o objeto do croqui, a entrada da biblioteca, o cálculo, a fonte do perito. */
function detalhe(e: EntradaVinculada): string {
  const p = e.procedencia;
  switch (p.tipo) {
    case "croqui":
      return p.objeto_rotulo;
    case "biblioteca":
      return p.entrada.rotulo;
    case "calculo":
      return p.titulo;
    case "informado":
      return p.fonte.trim();
    default:
      return "";
  }
}

/** Sem resultado: o número como o perito digitou (só procedência digitada, valor fixo ou média). */
function digitado(e: EntradaVinculada): { valor: string; faixa: string } | null {
  if (e.procedencia.tipo !== "padrao" && e.procedencia.tipo !== "informado" && e.procedencia.tipo !== "biblioteca") return null;
  const d = e.distribuicao;
  if (d.tipo === "fixo") return { valor: comUnidade(textoDoValor(d.valor), e.unidade), faixa: ENTRA.fixo };
  if (d.tipo === "normal") return { valor: comUnidade(textoDoValor(d.media), e.unidade), faixa: "" };
  return null;
}

/** Sem resultado: o valor lido do croqui ou do vídeo, no texto do Rust. */
function lido(e: EntradaVinculada, texto: string): { valor: string; faixa: string } | null {
  if (!texto || (e.procedencia.tipo !== "croqui" && e.procedencia.tipo !== "video")) return null;
  return { valor: comUnidade(texto, e.unidade), faixa: e.distribuicao.tipo === "fixo" ? ENTRA.fixo : "" };
}

function Icone({ classe, rotulo, children }: { classe: string; rotulo: string; children: ReactNode }) {
  return (
    <span className={`${styles.icone} ${classe}`} role="img" aria-label={rotulo} title={rotulo}>
      {children}
    </span>
  );
}

export function LinhaEntrada({ descricao, entrada, resumo, origem, textoLido = "", onEditar, onLerDeNovo, avisos = [], erro = null, aberta = false, ocupada = false, item, saidaDaOrigem, par }: LinhaEntradaProps) {
  const tipo = entrada?.procedencia.tipo ?? null;
  const texto = resumo ? { valor: comUnidade(resumo.central.t, resumo.unidade), faixa: resumo.faixa } : entrada ? (digitado(entrada) ?? lido(entrada, textoLido)) : null;
  const det = entrada ? detalhe(entrada) : "";
  // a saída de grupo da origem: inteira no `title`; o item fica à vista depois do título (que pode sair com reticências)
  const itemOrigem = entrada?.procedencia.tipo === "calculo" ? (saidaDaOrigem?.item ?? "") : "";
  const temIcones = (tipo && RELEITURA.has(tipo)) || avisos.length > 0 || erro || par;

  return (
    <div className={styles.linha} data-chave={descricao.chave} data-item={item}>
      <button type="button" className={styles.abrir} aria-expanded={aberta} onClick={onEditar} onKeyDown={(e) => e.key === "Escape" && aberta && onEditar()}>
        <span className={styles.rotulo}>{descricao.rotulo}</span>
        {entrada ? (
          <>
            {ehSuperelevacao(descricao) ? (
              <span className={sup.celula}>
                <Superelevacao distribuicao={entrada.distribuicao} central={resumo?.central.v} />
                <span className={styles.valor} data-dado>
                  {texto?.valor ?? ""}
                </span>
              </span>
            ) : (
              <span className={styles.valor} data-dado>
                {texto?.valor ?? ""}
              </span>
            )}
            <span className={styles.procedencia}>
              <span className={`${styles.chip} ${styles[`c_${tipo}`]}`} data-procedencia={tipo}>
                {ICONE[tipo!]}
                {PROCEDENCIA[tipo!]}
              </span>
              {det ? (
                <span className={styles.detalhe} data-dado title={itemOrigem ? `${det} · ${saidaDaOrigem?.rotulo}` : det}>
                  {det}
                </span>
              ) : null}
              {det && itemOrigem ? (
                <span className={styles.itemOrigem} data-dado data-item-origem>
                  {`· ${itemOrigem}`}
                </span>
              ) : null}
            </span>
            <span className={styles.faixa} data-dado>
              {texto?.faixa ?? ""}
            </span>
          </>
        ) : (
          <span className={styles.escolher}>{ENTRA.escolher}</span>
        )}
      </button>
      {temIcones ? (
        <span className={styles.icones}>
          {erro ? (
            <Icone classe={styles.i_erro!} rotulo={erro}>
              <CircleAlert size={15} aria-hidden />
            </Icone>
          ) : null}
          {par ? (
            <span
              className={`${styles.icone} ${par === "desfeito" ? styles.i_desatualizada : ""}`}
              role="img"
              aria-label={par === "par" ? RIGIDEZ.par : RIGIDEZ.parDesfeito}
              title={par === "par" ? RIGIDEZ.par : RIGIDEZ.parDesfeito}
              data-par={par}
            >
              {par === "par" ? <Link2 size={15} aria-hidden /> : <Unlink2 size={15} aria-hidden />}
            </span>
          ) : null}
          {avisos.map((a, i) => (
            <Icone key={`${a.codigo}-${i}`} classe={styles[`i_${a.nivel}`] ?? ""} rotulo={`${NIVEL[a.nivel]}: ${a.mensagem}`}>
              {a.nivel === "pericial" ? <TriangleAlert size={15} aria-hidden /> : <Info size={15} aria-hidden />}
            </Icone>
          ))}
          {tipo && RELEITURA.has(tipo) ? (
            <>
              {origem ? (
                <Icone classe={styles[`i_${origem}`] ?? ""} rotulo={ORIGEM[origem]}>
                  {ICONE_ORIGEM[origem]}
                </Icone>
              ) : null}
              <button type="button" className={styles.botaoIcone} aria-label={ENTRA.lerDeNovo} title={ENTRA.lerDeNovo} disabled={ocupada} onClick={onLerDeNovo}>
                <RefreshCw size={13} aria-hidden />
              </button>
            </>
          ) : null}
        </span>
      ) : null}
    </div>
  );
}
