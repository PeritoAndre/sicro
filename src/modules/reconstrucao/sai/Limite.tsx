/**
 * Campo "Limite" (na unidade de exibição da saída principal) e a probabilidade de estar acima dele. Vazio = sem
 * condição. Grava a condição de chave `CONDICAO_LIMITE` (`saida` = a principal, `operador` "maior") no Enter e ao
 * sair do campo, nunca a cada tecla. Texto que não é número volta ao gravado. Dono: T3.
 * F2 (O2, P3): condição gravada com outro operador (só por comando) mostra o valor e o rótulo do operador
 * (`LIMITE_OPERADOR`); editar o valor mantém operador, unidade, saída e item gravados.
 */

import { useEffect, useRef, useState } from "react";
import type { Condicao, DescricaoSaida, ResultadoCondicao } from "@domain/reconstrucao";
import { CONDICAO_LIMITE } from "../documento";
import { textoDoValor, valorDoTexto } from "../entra/CampoValor";
import { LIMITE_OPERADOR, SAI, UNIDADE } from "../rotulos";
import styles from "./Sai.module.css";

export interface LimiteProps {
  descricao: DescricaoSaida;
  condicao: Condicao | null;
  resultado: ResultadoCondicao | null;
  /** Se devolver promessa rejeitada (gravação recusada), o campo volta ao gravado. */
  onMudar(condicao: Condicao | null): void | Promise<unknown>;
}

/**
 * F2 (O2, P3): a condição do campo "Limite" gravada no documento para a saída principal (`chave` "limite", saída
 * principal, item 0); outra fica fora do campo (o PDF a mostra). `PainelResultado` chama esta função.
 */
export function limiteDaPrincipal(condicoes: readonly Condicao[] | undefined, principal: DescricaoSaida): Condicao | null {
  return condicoes?.find((c) => c.chave === CONDICAO_LIMITE && c.saida === principal.chave && (c.item ?? 0) === 0) ?? null;
}

/** A condição do campo "Limite" sobre a saída. */
export const condicaoDoLimite = (saida: DescricaoSaida, valor: number): Condicao => ({
  chave: CONDICAO_LIMITE,
  saida: saida.chave,
  item: 0,
  operador: "maior",
  valor,
  unidade: saida.unidade,
});

export function Limite({ descricao, condicao, resultado, onMudar }: LimiteProps) {
  const gravado = textoDoValor(condicao?.valor ?? null);
  const [texto, setTexto] = useState(gravado);
  // o último texto confirmado: Enter seguido de saída do campo não grava duas vezes
  const confirmado = useRef(gravado);
  useEffect(() => {
    setTexto(gravado);
    confirmado.current = gravado;
  }, [gravado]);

  const confirmar = () => {
    if (texto === confirmado.current) return;
    const v = valorDoTexto(texto);
    if (v != null && !Number.isFinite(v)) {
      setTexto(confirmado.current);
      return;
    }
    if (v === (condicao?.valor ?? null)) {
      confirmado.current = texto;
      return;
    }
    confirmado.current = texto;
    const r = onMudar(v == null ? null : condicao ? { ...condicao, valor: v } : condicaoDoLimite(descricao, v));
    if (r instanceof Promise)
      r.catch(() => {
        confirmado.current = gravado;
        setTexto(gravado);
      });
  };

  // a unidade da condição gravada (o valor do campo é o dela); sem condição, a da saída
  const u = UNIDADE[condicao?.unidade ?? descricao.unidade];
  const rotulo = condicao ? LIMITE_OPERADOR[condicao.operador] : SAI.acimaDoLimite;
  return (
    <section className={`${styles.cartao} ${styles.limite}`} data-testid="limite">
      <label className={styles.campo}>
        <span>{SAI.limite}</span>{" "}
        <input
          type="text"
          inputMode="decimal"
          value={texto}
          onChange={(e) => setTexto(e.target.value)}
          onBlur={confirmar}
          onKeyDown={(e) => {
            if (e.key === "Enter") confirmar();
            if (e.key === "Escape") setTexto(confirmado.current);
          }}
        />
        {u !== "" && <span>{u}</span>}
      </label>
      {condicao && resultado && (
        <span className={styles.probabilidade} data-campo={rotulo}>
          <span>{rotulo}</span>{" "}
          <span className={styles.probabilidadeValor}>{resultado.texto}</span>
        </span>
      )}
    </section>
  );
}
