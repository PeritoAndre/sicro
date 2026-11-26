/**
 * Barra da simulação: iterações (editável, de N_MIN a N_MAX), semente (editável, inteiro de 0 a SEMENTE_MAX: quem
 * refaz um cálculo a partir do PDF informa a dele) e iterações fora do domínio quando houver. Os dois campos
 * gravam no Enter e ao sair; texto fora da faixa volta ao gravado. Dono: T3.
 */

import { useEffect, useRef, useState } from "react";
import { TriangleAlert } from "lucide-react";
import type { ContagemFalha } from "@domain/reconstrucao";
import { N_MAX, N_MIN, SEMENTE_MAX } from "@domain/reconstrucao";
import { SAI } from "../rotulos";
import styles from "./Sai.module.css";

export interface SimulacaoProps {
  n: number;
  semente: number;
  validas: number | null;
  falhas: readonly ContagemFalha[];
  /** Promessa rejeitada (gravação recusada) devolve o campo ao gravado. */
  onIteracoes(n: number): void | Promise<unknown>;
  onSemente(semente: number): void | Promise<unknown>;
}

/** Inteiro do texto, só dígitos (pontos e espaços de milhar aceitos); fora de `[min, max]` ou não inteiro → null. */
export function inteiroDoTexto(texto: string, min: number, max: number): number | null {
  const t = texto.replace(/[.\s]/g, "");
  if (!/^\d+$/.test(t)) return null;
  const v = Number(t);
  return Number.isSafeInteger(v) && v >= min && v <= max ? v : null;
}

/** Contagem com ponto de milhar, como `formato::inteiro` do Rust (só agrupa os dígitos). */
export function inteiro(n: number): string {
  return String(n).replace(/\B(?=(\d{3})+(?!\d))/g, ".");
}

function CampoInteiro(props: { rotulo: string; valor: number; min: number; max: number; largo?: boolean; onGravar(v: number): void | Promise<unknown> }) {
  const { rotulo, valor, min, max, largo, onGravar } = props;
  const gravado = String(valor);
  const [texto, setTexto] = useState(gravado);
  const confirmado = useRef(gravado);
  useEffect(() => {
    setTexto(gravado);
    confirmado.current = gravado;
  }, [gravado]);

  const confirmar = () => {
    if (texto === confirmado.current) return;
    const v = inteiroDoTexto(texto, min, max);
    if (v == null || v === valor) {
      confirmado.current = gravado;
      setTexto(gravado);
      return;
    }
    confirmado.current = texto;
    const r = onGravar(v);
    if (r instanceof Promise)
      r.catch(() => {
        confirmado.current = gravado;
        setTexto(gravado);
      });
  };

  return (
    <label className={`${styles.campo} ${largo ? styles.campoLargo : ""}`}>
      <span>{rotulo}</span>
      <input
        type="text"
        inputMode="numeric"
        value={texto}
        onChange={(e) => setTexto(e.target.value)}
        onBlur={confirmar}
        onKeyDown={(e) => {
          if (e.key === "Enter") confirmar();
          if (e.key === "Escape") setTexto(confirmado.current);
        }}
      />
    </label>
  );
}

export function Simulacao({ n, semente, falhas, onIteracoes, onSemente }: SimulacaoProps) {
  const foraDoDominio = falhas.reduce((s, f) => s + f.n, 0);
  return (
    <section className={`${styles.cartao} ${styles.simulacao}`} data-testid="simulacao">
      <CampoInteiro rotulo={SAI.iteracoes} valor={n} min={N_MIN} max={N_MAX} onGravar={onIteracoes} />
      <CampoInteiro rotulo={SAI.semente} valor={semente} min={0} max={SEMENTE_MAX} largo onGravar={onSemente} />
      {foraDoDominio > 0 && (
        <span className={styles.item} data-campo={SAI.falhas}>
          <TriangleAlert size={14} className={styles.alerta} aria-hidden="true" />
          <span>{SAI.falhas}</span>{" "}
          <span className={styles.numero}>{inteiro(foraDoDominio)}</span>
        </span>
      )}
    </section>
  );
}
