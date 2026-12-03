/** Geometria comum à tela e à figura: raio da lesão, lugar do número, parâmetros do desenho e silhueta da vista. */

import { ehOsso, familiaDaVista, fatorDoMinimo, linear, pontas, type MarcaML, type Vista } from "../modelo";
import { desenharAchado } from "./achados";
import { desenharLesao } from "./lesoes";

export const COR_NUMERO = "#1d2a3d";
export const COR_SELECAO = "#1f497d";
export const COR_ACHADO = "#b3261e";

/** Raio aproximado (px da vista): alças, área de toque e posição do número. */
export function raio(m: MarcaML): number {
  const p = m.p as Record<string, number>;
  if (familiaDaVista(m.vista) === "necropsia") {
    if (linear(m.vista, m.tipo)) return (p.comp ?? 10) / 2;
    if (m.pts) return m.pts.reduce((s, [x, y]) => Math.max(s, Math.hypot(x, y)), 0);
    if (p.rx !== undefined) return Math.max(p.rx, p.ry ?? p.rx);
    return ((p.d ?? 10) / 2) * fatorDoTamanho(m);
  }
  switch (m.tipo) {
    case "faf_entrada":
      return p.d! / 2 + ((m.p.encostado ? p.d! * 1.3 : p.d! * 0.4) as number);
    case "faf_saida":
    case "perfurocontusa":
      return p.d! * 0.8;
    case "outro":
      return p.d! / 2;
    case "mordedura":
      return Math.max(p.larg! / 2, (p.alt ?? 0) / 2 + p.larg! * 0.2);
    case "escoriacao":
    case "queimadura":
    case "equimose":
    case "hematoma":
      if (m.pts) return m.pts.reduce((s, [x, y]) => Math.max(s, Math.hypot(x, y)), 0);
      return Math.max(p.rx!, p.ry!);
    case "defesa":
      return Math.max(p.comp! / 2, ((p.n! - 1) * p.espac!) / 2 + 3);
    default:
      return (p.comp ?? 10) / 2;
  }
}

/** Alça de tamanho das redondas: raio desenhado ÷ (d/2). */
export function fatorDoTamanho(m: MarcaML): number {
  if (m.tipo === "faf_entrada" || m.tipo === "outro" || m.tipo === "orificio_entrada" || m.tipo === "perfuracao") return 1;
  return m.tipo === "fratura_cominutiva" ? 1.15 : 1.6;
}

/** Parâmetros na forma do desenho (o sulco chama o mecanismo de "tipo"; na necropsia, osso e espessura do traço). */
export function parametrosDoDesenho(m: MarcaML, uid: string): Record<string, unknown> {
  const o: Record<string, unknown> = { ...m.p, x: m.x, y: m.y, rot: m.rot, seed: m.seed, uid };
  if (m.pts) o.pts = m.pts;
  if (m.tipo === "sulco") o.tipo = m.p.mecanismo;
  if (familiaDaVista(m.vista) === "necropsia") {
    o.osso = ehOsso(m.vista);
    o.esp = fatorDoMinimo(m.vista);
  }
  return o;
}

export function svgDaLesao(m: MarcaML, uid: string): string {
  const p = parametrosDoDesenho(m, uid);
  return familiaDaVista(m.vista) === "necropsia" ? desenharAchado(m.tipo, p) : desenharLesao(m.tipo, p);
}

/** Recorte pela silhueta: tudo no local de crime; na necropsia, menos o que pode sair do órgão ou do osso
 *  (trajeto, projétil, outro) e a fratura (o contorno dos ossos no atlas é aproximado). */
export const NAO_RECORTA_NEC = new Set(["trajeto", "corpo_estranho", "outro", "fratura"]);
export function recortaNaSilhueta(m: MarcaML): boolean {
  return familiaDaVista(m.vista) !== "necropsia" || !NAO_RECORTA_NEC.has(m.tipo);
}

/** Cor do número: azul no local de crime, vermelho na necropsia (como na lista). */
export const corDoNumero = (m: MarcaML): string => (familiaDaVista(m.vista) === "necropsia" ? COR_ACHADO : COR_NUMERO);

/** Número da marca: ponta do fio (ox, oy), fim do fio (ex, ey) e centro do círculo (tx, ty); `u` = 1 px de tela. */
export function lugarDoNumero(m: MarcaML, u: number): { ox: number; oy: number; ex: number; ey: number; tx: number; ty: number; r: number } {
  const r = raio(m);
  let ox = m.x + r * 0.7;
  let oy = m.y - r * 0.7;
  let tx = m.x + (r + 9 * u) * 0.78;
  let ty = m.y - (r + 9 * u) * 0.78;
  if (linear(m.vista, m.tipo) && m.tipo !== "defesa") {
    const q = pontas(m)[1];
    const ang = Math.atan2(q[1] - m.y, q[0] - m.x);
    ox = q[0];
    oy = q[1];
    tx = q[0] + Math.cos(ang - 0.7) * 15 * u;
    ty = q[1] + Math.sin(ang - 0.7) * 15 * u;
    if (ty > oy) {
      tx = q[0] + Math.cos(ang + 0.7) * 15 * u;
      ty = q[1] + Math.sin(ang + 0.7) * 15 * u;
    }
  }
  const dl = Math.hypot(tx - ox, ty - oy) || 1;
  return { ox, oy, ex: tx - ((tx - ox) / dl) * 8.5 * u, ey: ty - ((ty - oy) / dl) * 8.5 * u, tx, ty, r: 8.5 * u };
}

/** Recorte das lesões pela silhueta: um <path> por região (a união). */
export function clipDaSilhueta(v: Vista, id: string): string {
  return `<clipPath id="${id}">${v.regioes.map((r) => `<path d="${r.d}"/>`).join("")}</clipPath>`;
}

/** Raio da marca da necropsia nas coordenadas da vista (prancha maior, marca maior). */
export const raioDoAchado = (v: { largura: number }) => 13 * (v.largura / 900);

/** Regiões típicas de lesão de defesa (destacadas quando o tipo está ativo). */
export const DEFESA_RE = /palmar|tenar|hipotenar|falange|polegar|dorso da mão|Mão|antebraço|Antebraço/;
