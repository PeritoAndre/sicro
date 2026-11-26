/**
 * Ações do resultado: "Relatório (PDF)", "Copiar conclusão", "Memória de cálculo", "Refazer" (com o resultado
 * "Igual", "Diferente" ou "Não comparável"; no "Diferente", a lista das diferenças como veio: `campo`, `gravado` e
 * `refeito`, em letra de largura fixa). Relatório e conclusão só com `documento.podeEmitir`. "Abrir pasta" (no
 * aviso de "Relatório gerado") é do `PainelResultado`. Cópia da conclusão que falhou: ícone de alerta no botão até a
 * próxima tentativa (D9). Dono: T3; F1: T5.
 */

import { CircleCheck, CircleSlash, ClipboardX, Copy, FileText, RefreshCw, Sigma, TriangleAlert } from "lucide-react";
import { Button } from "@components/Button/Button";
import type { Comparacao } from "@domain/reconstrucao";
import { ACOES, mensagemDe } from "../rotulos";
import styles from "./Sai.module.css";

export interface AcoesProps {
  podeEmitir: boolean;
  ocupado: boolean;
  refeito: Comparacao | null;
  /** A última cópia da conclusão falhou. */
  copiaFalhou?: boolean;
  onRelatorio(): void;
  onCopiar(): void;
  onMemoria(): void;
  onRefazer(): void;
}

function Refeito({ c }: { c: Comparacao }) {
  if (c.tipo === "igual")
    return (
      <div className={styles.item} data-refeito="igual">
        <CircleCheck size={14} className={styles.ok} aria-hidden="true" />
        <span>{ACOES.igual}</span>
      </div>
    );
  if (c.tipo === "nao_comparavel")
    return (
      <div className={styles.item} data-refeito="nao_comparavel">
        <CircleSlash size={14} className={styles.itemDado} aria-hidden="true" />
        <span className={styles.itemTexto}>
          <span>{ACOES.naoComparavel}</span>{" "}
          <span className={styles.itemDado}>{mensagemDe(c.motivo)}</span>
        </span>
      </div>
    );
  return (
    <div className={styles.refeito} data-refeito="diferente">
      <div className={styles.item}>
        <TriangleAlert size={14} className={styles.alerta} aria-hidden="true" />
        <span>{ACOES.diferente}</span>
      </div>
      <ul className={styles.diferencas}>
        {c.diferencas.map((d, i) => (
          <li key={i} className={styles.diferenca} data-diferenca={i}>
            <span>{d.campo}</span>{" "}
            <span className={styles.itemDado}>{d.gravado}</span>{" "}
            <span aria-hidden="true">→</span>{" "}
            <span>{d.refeito}</span>
          </li>
        ))}
      </ul>
    </div>
  );
}

export function Acoes({ podeEmitir, ocupado, refeito, copiaFalhou, onRelatorio, onCopiar, onMemoria, onRefazer }: AcoesProps) {
  const emitir = podeEmitir && !ocupado;
  return (
    <section data-testid="acoes">
      <div className={styles.acoes}>
        <Button variant="primary" leftIcon={<FileText size={15} />} disabled={!emitir} onClick={onRelatorio}>
          {ACOES.relatorio}
        </Button>
        <Button
          leftIcon={copiaFalhou ? <ClipboardX size={15} role="img" aria-label={ACOES.naoCopiado} data-copia="erro" className={styles.erro} /> : <Copy size={15} />}
          disabled={!emitir}
          onClick={onCopiar}
        >
          {ACOES.copiar}
        </Button>
        <Button variant="ghost" leftIcon={<Sigma size={15} />} onClick={onMemoria}>
          {ACOES.memoria}
        </Button>
        <Button variant="ghost" leftIcon={<RefreshCw size={15} />} disabled={ocupado} onClick={onRefazer}>
          {ACOES.refazer}
        </Button>
      </div>
      {refeito && <Refeito c={refeito} />}
    </section>
  );
}
