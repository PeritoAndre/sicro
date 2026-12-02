/** Símbolos da legenda (também usados na barra de pincéis) e a legenda em linhas. */

import type { ReactNode } from "react";
import { COR, corProtese, type ItemLegenda, type Simbolo } from "./cores";
import { FONTE } from "./OdontoDesenho";

/** Símbolo num quadrado `s`×`s`, a partir de (0,0). */
export function SimboloSvg({ simbolo, s = 18 }: { simbolo: Simbolo; s?: number }): ReactNode {
  const m = s / 2;
  const q = (fill: string, stroke = "#475569", extra?: ReactNode) => (
    <>
      <rect x={1} y={1} width={s - 2} height={s - 2} rx={s * 0.18} fill={fill} stroke={stroke} strokeWidth={1} />
      {extra}
    </>
  );
  switch (simbolo.tipo) {
    case "face":
      return q(simbolo.cor, "#334155");
    case "carie":
      return q(COR.carie, "#8f1d1d");
    case "coroa":
    case "pontico": {
      const c = corProtese(simbolo.material);
      const coroa = `M${s * 0.2},${s * 0.82}L${s * 0.14},${s * 0.38}Q${s * 0.16},${s * 0.16} ${m},${s * 0.16}Q${s * 0.84},${s * 0.16} ${s * 0.86},${s * 0.38}L${s * 0.8},${s * 0.82}Z`;
      return simbolo.tipo === "coroa" ? (
        <path d={coroa} fill={c.escuro} stroke={c.borda} strokeWidth={1.3} />
      ) : (
        <>
          <rect x={1} y={m - s * 0.1} width={s - 2} height={s * 0.2} rx={s * 0.1} fill={c.escuro} stroke={c.borda} strokeWidth={1} />
          <circle cx={m} cy={m} r={s * 0.3} fill={c.claro} stroke={c.borda} strokeWidth={1.3} />
        </>
      );
    }
    case "implante":
      return (
        <>
          <path d={`M${s * 0.3},${s * 0.12}L${s * 0.7},${s * 0.12}L${s * 0.6},${s * 0.88}L${s * 0.4},${s * 0.88}Z`} fill="#aeb6c0" stroke={COR.implanteEscuro} strokeWidth={1} />
          {[0.3, 0.48, 0.66].map((y) => (
            <line key={y} x1={s * 0.24} x2={s * 0.76} y1={s * (y + 0.05)} y2={s * (y - 0.05)} stroke={COR.implanteEscuro} strokeWidth={1.1} />
          ))}
        </>
      );
    case "endodontia":
      return (
        <>
          <path d={`M${s * 0.25},${s * 0.1}Q${m},${s * 0.02} ${s * 0.75},${s * 0.1}L${s * 0.62},${s * 0.92}L${s * 0.38},${s * 0.92}Z`} fill={COR.raiz} stroke={COR.contorno} strokeWidth={1} />
          <line x1={m} x2={m} y1={s * 0.18} y2={s * 0.84} stroke={COR.canal} strokeWidth={2.4} strokeLinecap="round" />
        </>
      );
    case "fratura":
      return <path d={`M${s * 0.15},${s * 0.15}L${s * 0.5},${s * 0.45}L${s * 0.36},${s * 0.58}L${s * 0.85},${s * 0.88}`} fill="none" stroke={COR.fratura} strokeWidth={2.2} strokeLinecap="round" strokeLinejoin="round" />;
    case "ausente_am":
      return <path d={`M${s * 0.18},${s * 0.18}L${s * 0.82},${s * 0.82}M${s * 0.82},${s * 0.18}L${s * 0.18},${s * 0.82}`} stroke={COR.ausente} strokeWidth={2.4} strokeLinecap="round" />;
    case "ausente_pm":
      return (
        <>
          <rect x={1} y={1} width={s - 2} height={s - 2} rx={s * 0.25} fill="#fff" stroke={COR.semInfo} strokeDasharray="3 2" />
          <text x={m} y={m + 0.5} textAnchor="middle" dominantBaseline="central" fontFamily={FONTE} fontSize={s * 0.42} fontWeight={700} fill={COR.ausente}>
            PM
          </text>
        </>
      );
    case "nao_irrompido":
      return (
        <>
          <rect x={1} y={1} width={s - 2} height={s - 2} rx={s * 0.25} fill="#fff" stroke={COR.semInfo} strokeDasharray="3 2" />
          <text x={m} y={m + 0.5} textAnchor="middle" dominantBaseline="central" fontFamily={FONTE} fontSize={s * 0.42} fontWeight={700} fill={COR.naoIrrompido}>
            NI
          </text>
        </>
      );
    case "sem_informacao":
      return (
        <>
          <rect x={1} y={1} width={s - 2} height={s - 2} rx={s * 0.25} fill="#eef1f5" stroke={COR.semInfo} strokeDasharray="3 2" />
          <text x={m} y={m + 0.5} textAnchor="middle" dominantBaseline="central" fontFamily={FONTE} fontSize={s * 0.55} fontWeight={700} fill="#475569">
            ?
          </text>
        </>
      );
    case "protese_removivel":
      return (
        <>
          <path d={`M1,${s * 0.55}Q1,${s * 0.95} ${m},${s * 0.95}Q${s - 1},${s * 0.95} ${s - 1},${s * 0.55}Z`} fill={COR.proteseBase} stroke={COR.proteseBaseBorda} strokeWidth={1} />
          <rect x={s * 0.25} y={s * 0.12} width={s * 0.5} height={s * 0.5} rx={s * 0.14} fill={COR.proteseDente} stroke={COR.contorno} strokeWidth={1} />
        </>
      );
  }
}

/** Largura estimada de um texto (sem DOM: serve na exportação). */
export const larguraTexto = (t: string, fs: number) => t.length * fs * 0.55;

/** Legenda em linhas que quebram em `largura`. */
export function legendaEmLinhas(itens: ItemLegenda[], largura: number, fs = 13): { el: ReactNode; altura: number } {
  const s = fs * 1.35;
  const passoY = s + 10;
  let x = 0;
  let y = 0;
  const pos: { it: ItemLegenda; x: number; y: number }[] = [];
  for (const it of itens) {
    const w = s + 8 + larguraTexto(it.rotulo, fs) + 22;
    if (x > 0 && x + w > largura) {
      x = 0;
      y += passoY;
    }
    pos.push({ it, x, y });
    x += w;
  }
  const altura = itens.length ? y + s : 0;
  const el = (
    <g>
      {pos.map(({ it, x: px, y: py }) => (
        <g key={it.chave} transform={`translate(${px.toFixed(1)} ${py.toFixed(1)})`}>
          <SimboloSvg simbolo={it.simbolo} s={s} />
          <text x={s + 7} y={s / 2} dominantBaseline="central" fontFamily={FONTE} fontSize={fs} fill="#1e293b">
            {it.rotulo}
          </text>
        </g>
      ))}
    </g>
  );
  return { el, altura };
}
