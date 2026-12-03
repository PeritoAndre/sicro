/**
 * Figura do croqui veterinário (PNG): as vistas com as marcas numeradas e a legenda dos achados.
 * "limpo" (figura do laudo) é desenho + legenda; "tecnico" acrescenta título, escore, PPBEA e rodapé.
 * Desenhada direto no canvas, com a prancha decodificada de um blob.
 */

import {
  NOME_ESPECIE,
  NOME_GRAU,
  fraseDoGrau,
  grauPpbea,
  linhaDaLegenda,
  nomeEcc,
  vista as vistaDoCatalogo,
  vistasDaFigura,
  type SicroVetDoc,
  type Vista,
} from "../modelo";
import { imagemDaPrancha } from "./arte";
import { COR_MARCA, raioDaMarca } from "./VistaAnimal";

const FONTE = "Inter, 'Segoe UI', Arial, Helvetica, sans-serif";
/** Largura da folha em px na escala 1. */
export const LARGURA = 1600;
const M = 40;
const ALTURA_MAX = 1000;

export interface BlocoDaFigura {
  vista: Vista;
  /** Posição e tamanho da prancha na folha (escala 1). */
  x: number;
  y: number;
  w: number;
  h: number;
  /** Marcas desta vista: número e ponto na folha. */
  marcas: { n: number; x: number; y: number }[];
  r: number;
}

/** Pranchas uma embaixo da outra, cada uma com o nome da vista em cima. Devolve a altura usada. */
export function blocosDaFigura(doc: SicroVetDoc, y0 = 0): { blocos: BlocoDaFigura[]; fim: number } {
  const util = LARGURA - 2 * M;
  const blocos: BlocoDaFigura[] = [];
  let y = y0;
  for (const id of vistasDaFigura(doc)) {
    const v = vistaDoCatalogo(doc.especie, id);
    if (!v) continue;
    y += 34;
    const s = Math.min(util / v.largura, ALTURA_MAX / v.altura);
    const w = v.largura * s;
    const h = v.altura * s;
    const x = M + (util - w) / 2;
    const marcas = doc.marcas.flatMap((m, i) => (m.especie === doc.especie && m.vista === id ? [{ n: i + 1, x: x + m.x * s, y: y + m.y * s }] : []));
    blocos.push({ vista: v, x, y, w, h, marcas, r: Math.max(13, raioDaMarca(v) * s) });
    y += h + 18;
  }
  return { blocos, fim: y };
}

function quebrar(cx: CanvasRenderingContext2D, t: string, max: number): string[] {
  const linhas: string[] = [];
  let atual = "";
  for (const p of t.split(" ")) {
    const tent = atual ? `${atual} ${p}` : p;
    if (atual && cx.measureText(tent).width > max) {
      linhas.push(atual);
      atual = p;
    } else atual = tent;
  }
  if (atual) linhas.push(atual);
  return linhas;
}

export interface OpcoesDeExportacao {
  variante: "tecnico" | "limpo";
  titulo?: string;
  rodape?: string;
}

/** Data URL PNG. `escala` 2 ≈ 3200 px de largura. */
export async function pngDoVeterinario(doc: SicroVetDoc, o: OpcoesDeExportacao, escala = 2): Promise<string> {
  const medir = document.createElement("canvas").getContext("2d");
  if (!medir) throw new Error("canvas indisponível");
  const util = LARGURA - 2 * M;
  let y = M;
  const tituloY = y;
  if (o.variante === "tecnico" && o.titulo) y += 40;
  const { blocos, fim } = blocosDaFigura(doc, y);
  y = fim;
  // Legenda: só as marcas das vistas da figura, em ordem de número.
  const nas = new Set(blocos.flatMap((b) => b.marcas.map((m) => m.n)));
  medir.font = `22px ${FONTE}`;
  const legenda = doc.marcas.flatMap((m, i) => (nas.has(i + 1) ? quebrar(medir, linhaDaLegenda(m, i + 1), util) : []));
  const legendaY = y + 6;
  y = legendaY + legenda.length * 32;
  const ficha: string[] = [];
  if (o.variante === "tecnico") {
    const ecc = nomeEcc(doc);
    const g = grauPpbea(doc);
    ficha.push(`Espécie: ${NOME_ESPECIE[doc.especie]}`);
    ficha.push(`Escore de condição corporal: ${ecc ? `${doc.ecc.valor}/${doc.ecc.escala} (${ecc})` : "não avaliado"}`);
    ficha.push(`PPBEA: ${g ? `${NOME_GRAU[g]} – ${fraseDoGrau(g)}` : "não avaliado"}${doc.ppbea.agressao ? " (agressão física intencional evidente)" : ""}`);
  }
  const fichaY = y + (ficha.length ? 18 : 0);
  y = fichaY + ficha.length * 32;
  if (o.variante === "tecnico" && o.rodape) y += 30;
  const H = Math.ceil(y + M);

  const imgs = await Promise.all(blocos.map((b) => imagemDaPrancha(b.vista.imagem)));
  const c = document.createElement("canvas");
  c.width = Math.round(LARGURA * escala);
  c.height = Math.round(H * escala);
  const cx = c.getContext("2d");
  if (!cx) throw new Error("canvas indisponível");
  cx.scale(escala, escala);
  cx.fillStyle = "#ffffff";
  cx.fillRect(0, 0, LARGURA, H);
  cx.textBaseline = "alphabetic";
  if (o.variante === "tecnico" && o.titulo) {
    cx.fillStyle = "#0f172a";
    cx.font = `700 30px ${FONTE}`;
    cx.fillText(o.titulo, M, tituloY + 28);
  }
  blocos.forEach((b, i) => {
    cx.fillStyle = "#334155";
    cx.font = `600 22px ${FONTE}`;
    cx.fillText(b.vista.nome, M, b.y - 10);
    cx.imageSmoothingQuality = "high";
    cx.drawImage(imgs[i]!, b.x, b.y, b.w, b.h);
    for (const m of b.marcas) {
      cx.beginPath();
      cx.arc(m.x, m.y, b.r, 0, Math.PI * 2);
      cx.fillStyle = COR_MARCA;
      cx.fill();
      cx.lineWidth = b.r * 0.19;
      cx.strokeStyle = "#ffffff";
      cx.stroke();
      cx.fillStyle = "#ffffff";
      cx.font = `700 ${Math.round(b.r * (m.n > 99 ? 0.8 : 1.05))}px ${FONTE}`;
      cx.textAlign = "center";
      cx.textBaseline = "middle";
      cx.fillText(String(m.n), m.x, m.y + b.r * 0.05);
      cx.textAlign = "left";
      cx.textBaseline = "alphabetic";
    }
  });
  cx.fillStyle = "#1e293b";
  cx.font = `22px ${FONTE}`;
  legenda.forEach((l, i) => cx.fillText(l, M, legendaY + 24 + i * 32));
  ficha.forEach((l, i) => cx.fillText(l, M, fichaY + 24 + i * 32));
  if (o.variante === "tecnico" && o.rodape) {
    cx.fillStyle = "#64748b";
    cx.font = `16px ${FONTE}`;
    cx.textAlign = "right";
    cx.fillText(o.rodape, LARGURA - M, H - M + 6);
  }
  return c.toDataURL("image/png");
}
