/**
 * Figura do croqui de Medicina Legal (PNG): as pranchas com as lesões desenhadas, os números e a legenda.
 * "limpo" (figura do laudo) é desenho + legenda + créditos; "tecnico" acrescenta título e rodapé.
 * Fundo pelo bitmap da prancha; lesões por um SVG só vetorial por cima; números no canvas.
 */

import {
  familiaDaVista,
  infoFamilia,
  linhaDaLegenda,
  nomeDaPrancha,
  prancha as pranchaDoCatalogo,
  pranchasDaFigura,
  vista as vistaDoCatalogo,
  type Familia,
  type MarcaML,
  type SicroMedicinaDoc,
  type Vista,
} from "../modelo";
import { imagemDaPrancha } from "./arte";
import { COR_ACHADO, COR_NUMERO, clipDaSilhueta, lugarDoNumero, raioDoAchado, svgDaLesao } from "./marcas";

const FONTE = "Inter, 'Segoe UI', Arial, Helvetica, sans-serif";
/** Largura da folha em px na escala 1. */
export const LARGURA = 1600;
const M = 40;
const ALTURA_MAX = 980;
const VAO = 36;

export interface VistaNaFigura {
  vista: Vista;
  x: number;
  y: number;
  w: number;
  h: number;
  /** px da vista → px da folha. */
  s: number;
  marcas: { n: number; m: MarcaML }[];
}

export interface BlocoDaFigura {
  prancha: string;
  titulo: string;
  y: number;
  vistas: VistaNaFigura[];
}

/** Pranchas uma embaixo da outra, vistas lado a lado com o nome embaixo. */
export function blocosDaFigura(doc: SicroMedicinaDoc, y0 = 0): { blocos: BlocoDaFigura[]; fim: number } {
  const util = LARGURA - 2 * M;
  const blocos: BlocoDaFigura[] = [];
  let y = y0;
  for (const pid of pranchasDaFigura(doc)) {
    const pr = pranchaDoCatalogo(pid);
    if (!pr) continue;
    const vs = pr.vistas.map((id) => vistaDoCatalogo(id)).filter((v): v is Vista => !!v);
    if (!vs.length) continue;
    y += 34;
    const H = Math.max(...vs.map((v) => v.altura));
    const somaW = vs.reduce((s, v) => s + v.largura, 0);
    // Atlas: o órgão não toma a folha inteira.
    const nec = pr.familia === "necropsia";
    const s = Math.min((nec ? 720 : ALTURA_MAX) / H, ((nec ? util * 0.8 : util) - VAO * (vs.length - 1)) / somaW, 2.4);
    const total = somaW * s + VAO * (vs.length - 1);
    let x = M + (util - total) / 2;
    const vistas: VistaNaFigura[] = vs.map((v) => {
      const w = v.largura * s;
      const h = v.altura * s;
      const marcas = doc.marcas.flatMap((m, i) => (m.vista === v.id ? [{ n: i + 1, m }] : []));
      const o = { vista: v, x, y: y + (H * s - h), w, h, s, marcas };
      x += w + VAO;
      return o;
    });
    blocos.push({ prancha: pid, titulo: nomeDaPrancha(pid), y, vistas });
    y += H * s + (vs.length > 1 || pr.familia === "externo" ? 30 : 0) + 18;
  }
  return { blocos, fim: y };
}

/** SVG só das lesões da vista (o fundo vai pelo bitmap). */
export function svgDasLesoes(v: VistaNaFigura, px: number): string {
  const corpo = v.marcas.map(({ n, m }) => svgDaLesao(m, `f${n}`)).join("");
  return (
    `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 ${v.vista.largura} ${v.vista.altura}" width="${Math.round(v.w * px)}" height="${Math.round(v.h * px)}">` +
    `<defs>${clipDaSilhueta(v.vista, "s")}</defs><g clip-path="url(#s)">${corpo}</g></svg>`
  );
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

function carregarSvg(svg: string): Promise<HTMLImageElement> {
  return new Promise((ok, erro) => {
    const im = new Image();
    im.onload = () => ok(im);
    im.onerror = () => erro(new Error("desenho das lesões"));
    im.src = `data:image/svg+xml;charset=utf-8,${encodeURIComponent(svg)}`;
  });
}

export interface OpcoesDeExportacao {
  variante: "tecnico" | "limpo";
  titulo?: string;
  rodape?: string;
}

/** Data URL PNG. `escala` 2 ≈ 3200 px de largura. */
export async function pngDaMedicinaLegal(doc: SicroMedicinaDoc, o: OpcoesDeExportacao, escala = 2): Promise<string> {
  const medir = document.createElement("canvas").getContext("2d");
  if (!medir) throw new Error("canvas indisponível");
  const util = LARGURA - 2 * M;
  let y = M;
  const tituloY = y;
  if (o.variante === "tecnico" && o.titulo) y += 40;
  const { blocos, fim } = blocosDaFigura(doc, y);
  y = fim;
  const nas = new Set(blocos.flatMap((b) => b.vistas.flatMap((v) => v.marcas.map((m) => m.n))));
  medir.font = `22px ${FONTE}`;
  const legenda = doc.marcas.flatMap((m, i) => (nas.has(i + 1) ? quebrar(medir, linhaDaLegenda(m, i + 1), util) : []));
  const legendaY = y + 6;
  y = legendaY + legenda.length * 32;
  const familias = new Set<Familia>(blocos.map((b) => pranchaDoCatalogo(b.prancha)!.familia));
  medir.font = `15px ${FONTE}`;
  const notas: string[] = [];
  if (familias.has("externo")) notas.push("Desenho fora de escala; as medidas estão no texto.");
  for (const f of ["externo", "necropsia"] as const) if (familias.has(f)) notas.push(infoFamilia(f).credito_curto);
  const notasL = notas.flatMap((t) => quebrar(medir, t, util));
  const notasY = y + 14;
  y = notasY + notasL.length * 22;
  if (o.variante === "tecnico" && o.rodape) y += 30;
  const H = Math.ceil(y + M);

  const todas = blocos.flatMap((b) => b.vistas);
  const fundos = await Promise.all(todas.map((v) => imagemDaPrancha(v.vista.imagem)));
  const lesoes = await Promise.all(todas.map((v) => (familiaDaVista(v.vista.id) === "externo" && v.marcas.length ? carregarSvg(svgDasLesoes(v, escala)) : Promise.resolve(null))));

  const c = document.createElement("canvas");
  c.width = Math.round(LARGURA * escala);
  c.height = Math.round(H * escala);
  const cx = c.getContext("2d");
  if (!cx) throw new Error("canvas indisponível");
  cx.scale(escala, escala);
  cx.fillStyle = "#ffffff";
  cx.fillRect(0, 0, LARGURA, H);
  if (o.variante === "tecnico" && o.titulo) {
    cx.fillStyle = "#0f172a";
    cx.font = `700 30px ${FONTE}`;
    cx.fillText(o.titulo, M, tituloY + 28);
  }
  for (const b of blocos) {
    cx.fillStyle = "#334155";
    cx.font = `600 22px ${FONTE}`;
    cx.textAlign = "left";
    cx.fillText(b.titulo, M, b.y - 10);
    const varias = b.vistas.length > 1 || pranchaDoCatalogo(b.prancha)?.familia === "externo";
    for (const v of b.vistas) {
      const i = todas.indexOf(v);
      cx.imageSmoothingQuality = "high";
      cx.drawImage(fundos[i]!, v.x, v.y, v.w, v.h);
      const les = lesoes[i];
      if (les) cx.drawImage(les, v.x, v.y, v.w, v.h);
      // números: 1 px de tela ≈ 1,3 px da folha
      const u = 1.3 / v.s;
      cx.save();
      cx.translate(v.x, v.y);
      cx.scale(v.s, v.s);
      for (const { n, m } of v.marcas) {
        if (familiaDaVista(m.vista) === "externo") {
          const q = lugarDoNumero(m, u);
          cx.globalAlpha = 0.7;
          cx.strokeStyle = COR_NUMERO;
          cx.lineWidth = 0.9 * u;
          cx.beginPath();
          cx.moveTo(q.ox, q.oy);
          cx.lineTo(q.ex, q.ey);
          cx.stroke();
          cx.globalAlpha = 1;
          circulo(cx, q.tx, q.ty, q.r, COR_NUMERO, 1.5 * u, n, (n > 99 ? 9 : 11) * u);
        } else {
          const r = Math.max(raioDoAchado(v.vista), 12 / v.s);
          circulo(cx, m.x, m.y, r, COR_ACHADO, r * 0.19, n, r * (n > 99 ? 0.8 : 1.05));
        }
      }
      cx.restore();
      if (varias) {
        cx.fillStyle = "#5a6880";
        cx.font = `600 15px ${FONTE}`;
        cx.textAlign = "center";
        cx.fillText(v.vista.titulo.toUpperCase(), v.x + v.w / 2, v.y + v.h + 22);
        cx.textAlign = "left";
      }
    }
  }
  cx.fillStyle = "#1e293b";
  cx.font = `22px ${FONTE}`;
  legenda.forEach((l, i) => cx.fillText(l, M, legendaY + 24 + i * 32));
  cx.fillStyle = "#64748b";
  cx.font = `15px ${FONTE}`;
  notasL.forEach((l, i) => cx.fillText(l, M, notasY + 16 + i * 22));
  if (o.variante === "tecnico" && o.rodape) {
    cx.textAlign = "right";
    cx.font = `16px ${FONTE}`;
    cx.fillText(o.rodape, LARGURA - M, H - M + 6);
  }
  return c.toDataURL("image/png");
}

function circulo(cx: CanvasRenderingContext2D, x: number, y: number, r: number, cor: string, borda: number, n: number, fonte: number): void {
  cx.beginPath();
  cx.arc(x, y, r, 0, Math.PI * 2);
  cx.fillStyle = cor;
  cx.fill();
  cx.lineWidth = borda;
  cx.strokeStyle = "#ffffff";
  cx.stroke();
  cx.fillStyle = "#ffffff";
  cx.font = `700 ${fonte}px ${FONTE}`;
  cx.textAlign = "center";
  cx.textBaseline = "middle";
  cx.fillText(String(n), x, y + r * 0.06);
  cx.textAlign = "left";
  cx.textBaseline = "alphabetic";
}
