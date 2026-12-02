/**
 * PNG do odontograma: vista técnica, boca ou as duas, com legenda de cores.
 * "limpo" (figura do laudo) é só desenho + legenda; "tecnico" acrescenta título e os campos da ficha clínica.
 * O SVG é montado com o mesmo componente da tela, serializado e rasterizado em alta resolução.
 */

import type { ReactNode } from "react";
import { flushSync } from "react-dom";
import { createRoot } from "react-dom/client";
import { resumoParaFicha, type SicroOdontoDoc, type VistaExportacao, type VistaOdonto } from "../modelo";
import { itensDaLegenda } from "./cores";
import { legendaEmLinhas } from "./Legenda";
import { calcularLayouts, FONTE, OdontoDesenho, type Layouts } from "./OdontoDesenho";

export const CAIXA = { W: 1000, H: 620 };
/** Caixa da exportação por vista: a boca ganha altura (as arcadas são mais altas que largas). */
const CAIXA_EXPORT: Record<VistaOdonto, { W: number; H: number }> = { tecnica: { W: 1000, H: 620 }, boca: { W: 1000, H: 720 } };

interface Bloco {
  el: ReactNode;
  w: number;
  h: number;
}

/** Recorte de uma vista: o conteúdo do layout com folga para números e rótulos. */
function blocoDaVista(doc: SicroOdontoDoc, vista: VistaOdonto, id: string): Bloco {
  const lay: Layouts = calcularLayouts(doc, CAIXA_EXPORT[vista].W, CAIXA_EXPORT[vista].H);
  const c = vista === "tecnica" ? lay.tec.conteudo : lay.boca.conteudo;
  const fx = vista === "tecnica" ? 30 : 26;
  const fy = 10;
  return {
    w: c.w + 2 * fx,
    h: c.h + 2 * fy,
    el: (
      <g transform={`translate(${(-c.x + fx).toFixed(2)} ${(-c.y + fy).toFixed(2)})`}>
        <OdontoDesenho doc={doc} lay={lay} vista={vista} id={id} estatico />
      </g>
    ),
  };
}

function quebrar(t: string, max: number): string[] {
  const linhas: string[] = [];
  let atual = "";
  for (const p of t.split(" ")) {
    if (atual && (atual + " " + p).length > max) {
      linhas.push(atual);
      atual = p;
    } else atual = atual ? `${atual} ${p}` : p;
  }
  if (atual) linhas.push(atual);
  return linhas;
}

/** Campos da ficha clínica odontolegal (ausências, dentição mista, elementos de interesse). */
function blocoDaFicha(doc: SicroOdontoDoc, largura: number): Bloco {
  const r = resumoParaFicha(doc);
  const fs = 13;
  const lh = 19;
  const els: ReactNode[] = [];
  let y = 0;
  const linha = (rot: string, val: string) => {
    els.push(
      <text key={`l${y}`} x={0} y={y + fs} fontFamily={FONTE} fontSize={fs} fill="#1e293b">
        <tspan fontWeight={700}>{rot}</tspan> {val}
      </text>,
    );
    y += lh;
  };
  linha("Ausências dentárias:", r.ausencias.length ? r.ausencias.join(", ") : "nenhuma");
  linha("Dentição mista:", r.denticaoMista ? "sim" : "não");
  if (r.semElementosDeInteresse) linha("Elementos de interesse:", "sem elementos de interesse");
  else {
    linha("Elementos de interesse:", "");
    const max = Math.max(30, Math.floor((largura - 60) / (fs * 0.55)));
    for (const e of r.elementosDeInteresse) {
      const ls = quebrar(e.descricao, max);
      const h = ls.length * lh + 6;
      els.push(
        <g key={`e${e.dente}`} transform={`translate(0 ${y})`}>
          <rect x={0} y={0} width={largura} height={h} fill={els.length % 2 ? "#f4f7fb" : "#ffffff"} stroke="#d5dde8" />
          <line x1={46} x2={46} y1={0} y2={h} stroke="#d5dde8" />
          <text x={23} y={3 + fs} textAnchor="middle" fontFamily={FONTE} fontSize={fs} fontWeight={700} fill="#1e293b">
            {e.dente}
          </text>
          {ls.map((l, i) => (
            <text key={i} x={56} y={3 + fs + i * lh} fontFamily={FONTE} fontSize={fs} fill="#1e293b">
              {l}
            </text>
          ))}
        </g>,
      );
      y += h;
    }
  }
  return { el: <g>{els}</g>, w: largura, h: y };
}

export interface OpcoesDeExportacao {
  vista: VistaExportacao;
  variante: "tecnico" | "limpo";
  titulo?: string;
  /** Linha pequena no rodapé do técnico (ex.: data). */
  rodape?: string;
}

/** Monta o SVG completo (string). */
export function svgDoOdontograma(doc: SicroOdontoDoc, o: OpcoesDeExportacao): { svg: string; w: number; h: number } {
  const vistas: VistaOdonto[] = o.vista === "ambas" ? ["tecnica", "boca"] : [o.vista];
  const blocos = vistas.map((v, i) => blocoDaVista(doc, v, `ex${i}`));
  const M = 28;
  const largura = Math.max(...blocos.map((b) => b.w), 640);
  const partes: ReactNode[] = [];
  let y = M;
  if (o.variante === "tecnico" && o.titulo) {
    partes.push(
      <text key="t" x={M} y={y + 18} fontFamily={FONTE} fontSize={20} fontWeight={700} fill="#0f172a">
        {o.titulo}
      </text>,
    );
    y += 34;
  }
  blocos.forEach((b, i) => {
    if (i > 0) {
      partes.push(<line key={`s${i}`} x1={M + 40} x2={M + largura - 40} y1={y + 8} y2={y + 8} stroke="#e2e8f0" />);
      y += 18;
    }
    partes.push(
      <g key={`b${i}`} transform={`translate(${(M + (largura - b.w) / 2).toFixed(2)} ${y})`}>
        {b.el}
      </g>,
    );
    y += b.h;
  });
  const leg = legendaEmLinhas(itensDaLegenda(doc), largura - 20, 14);
  if (leg.altura) {
    y += 14;
    partes.push(
      <g key="leg" transform={`translate(${M + 10} ${y})`}>
        {leg.el}
      </g>,
    );
    y += leg.altura;
  }
  if (o.variante === "tecnico") {
    y += 22;
    const f = blocoDaFicha(doc, largura - 20);
    partes.push(
      <g key="ficha" transform={`translate(${M + 10} ${y})`}>
        {f.el}
      </g>,
    );
    y += f.h;
    if (o.rodape) {
      y += 16;
      partes.push(
        <text key="r" x={M + largura} y={y + 10} textAnchor="end" fontFamily={FONTE} fontSize={11} fill="#64748b">
          {o.rodape}
        </text>,
      );
      y += 14;
    }
  }
  const W = Math.ceil(largura + 2 * M);
  const H = Math.ceil(y + M);
  const host = document.createElement("div");
  const root = createRoot(host);
  flushSync(() =>
    root.render(
      <svg xmlns="http://www.w3.org/2000/svg" width={W} height={H} viewBox={`0 0 ${W} ${H}`}>
        <rect width={W} height={H} fill="#ffffff" />
        {partes}
      </svg>,
    ),
  );
  const svg = host.innerHTML;
  root.unmount();
  return { svg, w: W, h: H };
}

function carregar(src: string): Promise<HTMLImageElement> {
  return new Promise((ok, erro) => {
    const im = new Image();
    im.onload = () => ok(im);
    im.onerror = () => erro(new Error("não foi possível rasterizar o odontograma"));
    im.src = src;
  });
}

/** Data URL PNG. `escala` 3 ≈ 3200 px de largura. */
export async function pngDoOdontograma(doc: SicroOdontoDoc, o: OpcoesDeExportacao, escala = 3): Promise<string> {
  const { svg, w, h } = svgDoOdontograma(doc, o);
  const im = await carregar(`data:image/svg+xml;charset=utf-8,${encodeURIComponent(svg)}`);
  const c = document.createElement("canvas");
  c.width = Math.round(w * escala);
  c.height = Math.round(h * escala);
  const cx = c.getContext("2d");
  if (!cx) throw new Error("canvas indisponível");
  cx.fillStyle = "#ffffff";
  cx.fillRect(0, 0, c.width, c.height);
  cx.drawImage(im, 0, 0, c.width, c.height);
  return c.toDataURL("image/png");
}

