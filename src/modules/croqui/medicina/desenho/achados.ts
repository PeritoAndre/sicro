/* eslint-disable @typescript-eslint/no-explicit-any */
/**
 * Achados da necropsia: desenho paramétrico (SVG puro) no padrão das lesões do local de crime (lesoes.ts).
 * Osso (esqueleto, crânio) em tons de osso; órgão em tons de sangue. Unidades em px da vista; `esp` é o
 * fator do traço fino (pranchas do atlas são maiores), `osso` vem da prancha.
 * Convenção do bisel: visível (cratera na face mostrada) ou oculto (contorno tracejado na face oposta).
 */

import { PALETA as C, abre, bolha, caixa, contornoArea, dentro, estrela, num2 as f, poli, rng, suave } from "./lesoes";

type Pt = [number, number];
type LP = Record<string, any>;

const O = { linha: "#22150c", lasca: "#fbf3e0", sombra: "#6b5638", fundo: "#3a2716", face: "#b79c72" };
const S = { escuro: "#3d0606", coag: "#2a0404", sangue: "#7d1414", vivo: "#9e1d1d", borda: "#5a0c0c", capsula: "#d7a497" };

/** Linha quebrada ao longo de x (−L/2…L/2), amplitude `amp`; pontas fixas no eixo. */
function zigue(L: number, n: number, amp: number, R: () => number): Pt[] {
  const pts: Pt[] = [];
  let y = 0;
  for (let i = 0; i <= n; i++) {
    const t = i / n;
    if (i > 0 && i < n) y = y * 0.35 + (R() * 2 - 1) * amp;
    else y = 0;
    pts.push([-L / 2 + L * t + (i > 0 && i < n ? (R() - 0.5) * (L / n) * 0.5 : 0), y]);
  }
  return pts;
}

/** Faixa em volta da linha, mais fina nas pontas. */
function faixa(eixo: Pt[], w: number, R: () => number, aspereza = 0.25): [Pt[], Pt[]] {
  const sup: Pt[] = [];
  const inf: Pt[] = [];
  const n = eixo.length - 1;
  for (let i = 0; i <= n; i++) {
    const a = eixo[Math.max(0, i - 1)]!;
    const b = eixo[Math.min(n, i + 1)]!;
    const ang = Math.atan2(b[1] - a[1], b[0] - a[0]);
    const nx = -Math.sin(ang);
    const ny = Math.cos(ang);
    const h = (w / 2) * Math.pow(Math.sin((Math.PI * i) / n), 0.6) * (1 + (R() - 0.5) * aspereza * 2);
    const [x, y] = eixo[i]!;
    sup.push([x + nx * h, y + ny * h]);
    inf.push([x - nx * h, y - ny * h]);
  }
  return [sup, inf];
}

const linha = (pts: Pt[]): string => "M" + pts.map((q) => f(q[0]) + " " + f(q[1])).join(" L");

// ---------- Fratura: traço irregular (arrastado do início ao fim), lascas claras na borda, ramos curtos;
// com desvio, a face exposta do fragmento deslocado.
function fratura(p: LP): string {
  const R = rng(p.seed || 31), u = p.uid || "a";
  const L = p.comp, w = Math.max(p.larg ?? L * 0.04, 0.8), ir = p.irreg ?? 0.5, e = p.esp || 1;
  const n = Math.min(22, Math.max(7, Math.round(L / Math.max(4, w * 4.5))));
  const eixo = zigue(L, n, (w * 0.45 + L * 0.018) * (0.3 + ir * 1.3), R);
  const [sup, inf] = faixa(eixo, w, R, 0.4);
  const fenda = poli(sup.concat(inf.slice().reverse()));
  let s = abre(p) + `<defs><filter id="${u}-bl" x="-20%" y="-60%" width="140%" height="220%"><feGaussianBlur stdDeviation="${f(Math.max(0.5, w * 0.7))}"/></filter></defs>`;
  s += `<path d="${linha(eixo)}" fill="none" stroke="${O.sombra}" stroke-width="${f(w * 3.2)}" stroke-linecap="round" opacity=".28" filter="url(#${u}-bl)"/>`;
  if (p.desvio) {
    // face de fratura exposta: faixa entre o traço e a cópia deslocada
    const dx = w * 0.6, dy = w * 1.9;
    const outro = sup.map(([x, y]): Pt => [x + dx, y + dy]);
    s += `<path d="${poli(sup.concat(outro.slice().reverse()))}" fill="${O.face}" opacity=".85"/>`;
    s += `<path d="${linha(outro)}" fill="none" stroke="${O.linha}" stroke-width="${f(Math.max(0.5, w * 0.35))}" stroke-linejoin="round" opacity=".9"/>`;
  }
  s += `<path d="${linha(sup)}" fill="none" stroke="${O.lasca}" stroke-width="${f(Math.max(0.6, w * 0.7))}" stroke-linejoin="round" opacity=".85"/>`;
  s += `<path d="${fenda}" fill="${O.linha}" stroke="${O.linha}" stroke-width="${f(Math.max(0.4, w * 0.25))}" stroke-linejoin="round"/>`;
  // ramos curtos (traços secundários)
  s += `<g fill="none" stroke="${O.linha}" stroke-linecap="round" stroke-linejoin="round">`;
  const nr = 1 + Math.round(ir * 3);
  for (let k = 0; k < nr; k++) {
    const i = 1 + Math.floor(R() * (n - 1));
    const [x, y] = eixo[i]!;
    const lado = R() < 0.5 ? -1 : 1;
    const ang = lado * (0.5 + R() * 0.7) + (R() - 0.5) * 0.4;
    const c = L * (0.06 + R() * 0.08) * (0.5 + ir);
    const m: Pt = [x + Math.cos(ang) * c * 0.5 + (R() - 0.5) * w, y + Math.sin(ang) * c * 0.5];
    const z: Pt = [x + Math.cos(ang) * c, y + Math.sin(ang) * c];
    s += `<path d="M${f(x)} ${f(y)} L${f(m[0])} ${f(m[1])} L${f(z[0])} ${f(z[1])}" stroke-width="${f(Math.max(0.35 * e, w * 0.32))}"/>`;
  }
  return s + "</g></g>";
}

// ---------- Fratura cominutiva: fragmentos entre traços radiados e um anel irregular, centro afundado
function fratura_cominutiva(p: LP): string {
  const R = rng(p.seed || 37), u = p.uid || "a";
  const d = p.d, r = d / 2, nf = p.frag || 5;
  const w = Math.max(0.45, d * 0.014);
  const contorno = bolha(r, r * 0.92, 12, 0.16, R);
  let s = abre(p) + `<defs><radialGradient id="${u}-g" cx=".52" cy=".55"><stop offset="0" stop-color="${O.sombra}" stop-opacity=".7"/><stop offset=".6" stop-color="${O.face}" stop-opacity=".45"/><stop offset="1" stop-color="${O.face}" stop-opacity="0"/></radialGradient></defs>`;
  s += `<path d="${suave(contorno)}" fill="url(#${u}-g)"/>`;
  const angs: number[] = [];
  let a0 = R() * Math.PI * 2;
  for (let i = 0; i < nf; i++) {
    angs.push(a0);
    a0 += ((Math.PI * 2) / nf) * (0.7 + R() * 0.6);
  }
  // fragmentos alternando luz e sombra
  const ri = r * (0.32 + R() * 0.1);
  for (let i = 0; i < nf; i++) {
    const a = angs[i]!, b = angs[(i + 1) % nf]! + (i === nf - 1 ? Math.PI * 2 : 0);
    const pts: Pt[] = [];
    for (let k = 0; k <= 4; k++) {
      const t = a + ((b - a) * k) / 4;
      pts.push([Math.cos(t) * ri * (0.9 + R() * 0.2), Math.sin(t) * ri * (0.9 + R() * 0.2)]);
    }
    for (let k = 4; k >= 0; k--) {
      const t = a + ((b - a) * k) / 4;
      const rr = r * (0.82 + R() * 0.22);
      pts.push([Math.cos(t) * rr, Math.sin(t) * rr]);
    }
    s += `<path d="${poli(pts)}" fill="${i % 2 ? "#efe4ca" : "#c4a97c"}" opacity=".7"/>`;
  }
  s += `<g fill="none" stroke="${O.linha}" stroke-linecap="round" stroke-linejoin="round">`;
  for (const a of angs) {
    const fim = r * (0.95 + R() * 0.3);
    const pts: Pt[] = [[Math.cos(a) * ri * 0.3, Math.sin(a) * ri * 0.3]];
    for (let k = 1; k <= 7; k++) {
      const rr = (fim * k) / 7;
      const t = a + (R() - 0.5) * 0.22;
      pts.push([Math.cos(t) * rr, Math.sin(t) * rr]);
    }
    s += `<path d="${linha(pts)}" stroke="${O.lasca}" stroke-width="${f(w * 2.6)}" opacity=".55" transform="translate(${f(-w)} ${f(-w)})"/>`;
    s += `<path d="${linha(pts)}" stroke-width="${f(w * 1.5)}"/>`;
  }
  s += `<path d="${poli(bolha(ri, ri * 0.95, 9, 0.2, R))}" stroke-width="${f(w * 1.2)}"/>`;
  s += "</g>";
  // lascas no centro
  s += `<g fill="${O.fundo}">`;
  for (let i = 0; i < 4; i++) s += `<path d="${suave(bolha(d * 0.04, d * 0.03, 5, 0.3, R, (R() - 0.5) * ri, (R() - 0.5) * ri))}"/>`;
  return s + "</g></g>";
}

// ---------- Afundamento: área deprimida (escura no centro), anel de fratura, segundo anel tracejado e traços radiados
function afundamento(p: LP): string {
  const R = rng(p.seed || 41), u = p.uid || "a";
  const rx = p.rx, ry = p.ry, m = Math.min(rx, ry), w = Math.max(0.5, m * 0.05);
  const borda = bolha(rx, ry, 14, 0.07, R);
  let s = abre(p) + `<defs><radialGradient id="${u}-g" cx=".58" cy=".6" r=".6"><stop offset="0" stop-color="${O.fundo}" stop-opacity=".75"/><stop offset=".55" stop-color="${O.sombra}" stop-opacity=".5"/><stop offset="1" stop-color="${O.face}" stop-opacity=".2"/></radialGradient>` +
    `<filter id="${u}-bl" x="-30%" y="-30%" width="160%" height="160%"><feGaussianBlur stdDeviation="${f(Math.max(0.5, m * 0.06))}"/></filter></defs>`;
  s += `<path d="${suave(borda)}" fill="url(#${u}-g)"/>`;
  // borda iluminada de um lado, sombra do outro (profundidade)
  s += `<path d="${suave(borda)}" fill="none" stroke="${O.lasca}" stroke-width="${f(w * 2.2)}" stroke-dasharray="${f((rx + ry) * 1.6)} ${f((rx + ry) * 2)}" opacity=".7" filter="url(#${u}-bl)"/>`;
  s += `<path d="${suave(borda)}" fill="none" stroke="${O.linha}" stroke-width="${f(w * 0.8)}" stroke-linejoin="round" opacity=".85"/>`;
  s += `<path d="${suave(bolha(rx * 0.55, ry * 0.55, 10, 0.12, R), true, 0.7)}" fill="none" stroke="${O.linha}" stroke-width="${f(w)}" stroke-dasharray="${f(m * 0.22)} ${f(m * 0.12)}" opacity=".8"/>`;
  s += `<g fill="none" stroke="${O.linha}" stroke-linecap="round" stroke-width="${f(w * 0.6)}" opacity=".85">`;
  const nr = 4 + Math.floor(R() * 3);
  for (let i = 0; i < nr; i++) {
    const a = (i / nr) * Math.PI * 2 + R() * 0.5;
    const x0 = Math.cos(a) * rx, y0 = Math.sin(a) * ry, c = m * (0.12 + R() * 0.18);
    s += `<path d="M${f(x0 * 0.98)} ${f(y0 * 0.98)} l${f(Math.cos(a + (R() - 0.5) * 0.5) * c)} ${f(Math.sin(a + (R() - 0.5) * 0.5) * c)}"/>`;
  }
  return s + "</g></g>";
}

/** Bisel: "externo"/"interno" no osso = cratera visível; o oposto vai tracejado. A face mostrada é a externa. */
function bisel(p: LP, r: number, R: () => number, u: string, irregular: boolean): string {
  const b = p.bisel;
  if (!p.osso || (b !== "interno" && b !== "externo")) return "";
  const rr = r * 1.75;
  const forma = irregular ? estrela(rr, 3 + Math.floor(R() * 2), [0.9, 1.25], R, 0.8, 0.3) : bolha(rr, rr * 0.95, 12, 0.08, R);
  if (b === "externo")
    return `<defs><radialGradient id="${u}-bz"><stop offset=".45" stop-color="${O.fundo}" stop-opacity=".85"/><stop offset="1" stop-color="${O.face}" stop-opacity=".55"/></radialGradient></defs>` +
      `<path d="${suave(forma, true, 0.8)}" fill="url(#${u}-bz)" stroke="${O.sombra}" stroke-width="${f(Math.max(0.4, r * 0.08))}"/>`;
  return `<path d="${suave(forma, true, 0.8)}" fill="none" stroke="${O.linha}" stroke-width="${f(Math.max(0.4, r * 0.1))}" stroke-dasharray="${f(r * 0.35)} ${f(r * 0.25)}" opacity=".85"/>`;
}

function halo(u: string, r: number, op = 0.45): string {
  return `<defs><filter id="${u}-hb" x="-80%" y="-80%" width="260%" height="260%"><feGaussianBlur stdDeviation="${f(Math.max(0.6, r * 0.45))}"/></filter></defs>` +
    `<circle r="${f(r * 2.1)}" fill="${S.sangue}" opacity="${op}" filter="url(#${u}-hb)"/>`;
}

const gradFuro = (u: string, cx = ".45", cy = ".42") =>
  `<defs><radialGradient id="${u}-fd" cx="${cx}" cy="${cy}"><stop offset="0" stop-color="#0d0503"/><stop offset=".75" stop-color="#2a170d"/><stop offset="1" stop-color="#4a3220"/></radialGradient></defs>`;

// ---------- Orifício de entrada: no osso, furo de borda nítida com o bisel; no órgão, furo com halo hemorrágico
function orificio_entrada(p: LP): string {
  const R = rng(p.seed || 43), u = p.uid || "a", r = p.d / 2;
  let s = abre(p);
  if (p.osso) {
    s += gradFuro(u) + bisel(p, r, R, u, false);
    s += `<path d="${suave(bolha(r * 1.12, r * 1.08, 10, 0.06, R))}" fill="${O.lasca}" opacity=".8"/>`;
    s += `<path d="${suave(bolha(r, r * 0.97, 11, 0.05, R))}" fill="url(#${u}-fd)" stroke="${O.linha}" stroke-width="${f(Math.max(0.4, r * 0.1))}"/>`;
    return s + "</g>";
  }
  s += halo(u, r) + gradFuro(u);
  s += `<circle r="${f(r * 1.3)}" fill="${S.borda}" opacity=".85"/>`;
  s += `<path d="${suave(bolha(r, r * 0.96, 11, 0.06, R))}" fill="url(#${u}-fd)"/>`;
  return s + "</g>";
}

// ---------- Orifício de saída: irregular (estrelado); no osso com bisel e traços curtos; no órgão, bordas evertidas e halo
function orificio_saida(p: LP): string {
  const R = rng(p.seed || 47), u = p.uid || "a", r = p.d / 2, ir = p.irreg ?? 0.6;
  const pts = estrela(r * 0.9, 3 + Math.floor(R() * 2), [0.7, 0.75 + ir * 0.7], R);
  let s = abre(p);
  if (p.osso) {
    s += gradFuro(u, ".5", ".5") + bisel(p, r, R, u, true);
    s += `<path d="${suave(pts.map(([x, y]) => [x * 1.14, y * 1.14] as Pt), true, 0.8)}" fill="${O.lasca}" opacity=".75"/>`;
    s += `<path d="${suave(pts, true, 0.8)}" fill="url(#${u}-fd)" stroke="${O.linha}" stroke-width="${f(Math.max(0.4, r * 0.08))}" stroke-linejoin="round"/>`;
    if (ir > 0.4) {
      s += `<g fill="none" stroke="${O.linha}" stroke-linecap="round" stroke-width="${f(Math.max(0.35, r * 0.07))}">`;
      for (let i = 0; i < 2 + Math.round(ir * 2); i++) {
        const a = R() * Math.PI * 2, c0 = r * 0.95, c1 = r * (1.4 + R() * ir * 1.4);
        s += `<path d="M${f(Math.cos(a) * c0)} ${f(Math.sin(a) * c0)} L${f(Math.cos(a + 0.12) * (c0 + c1) / 2)} ${f(Math.sin(a + 0.12) * (c0 + c1) / 2)} L${f(Math.cos(a - 0.05) * c1)} ${f(Math.sin(a - 0.05) * c1)}"/>`;
      }
      s += "</g>";
    }
    return s + "</g>";
  }
  s += halo(u, r * 1.1) + `<defs><radialGradient id="${u}-fd"><stop offset="0" stop-color="#120403"/><stop offset=".7" stop-color="${C.ferida}"/><stop offset="1" stop-color="#6d2219"/></radialGradient></defs>`;
  s += `<path d="${suave(pts.map(([x, y]) => [x * 1.35, y * 1.35] as Pt), true, 0.8)}" fill="${S.capsula}" opacity=".75"/>`;
  s += `<path d="${suave(pts, true, 0.8)}" fill="url(#${u}-fd)" stroke="${S.borda}" stroke-width="${f(Math.max(0.35, r * 0.08))}" stroke-linejoin="round"/>`;
  return s + "</g>";
}

// ---------- Trajeto de projétil: tracejado com seta no fim, sobre fundo claro (lê no osso e no órgão)
function trajeto(p: LP): string {
  const L = p.comp, e = p.esp || 1;
  const w = 2.2 * e, cab = Math.min(L * 0.35, 11 * e), a = -L / 2, b = L / 2 - cab * 0.6;
  let s = abre(p);
  s += `<path d="M${f(a)} 0 L${f(b)} 0" stroke="#fff" stroke-width="${f(w * 2.4)}" stroke-linecap="round" opacity=".7"/>`;
  s += `<circle cx="${f(a)}" r="${f(w * 1.6)}" fill="#fff" opacity=".8"/>`;
  s += `<path d="M${f(a)} 0 L${f(b)} 0" stroke="${S.vivo}" stroke-width="${f(w)}" stroke-dasharray="${f(w * 4)} ${f(w * 2.4)}" stroke-linecap="round"/>`;
  s += `<circle cx="${f(a)}" r="${f(w * 1.1)}" fill="${S.vivo}"/>`;
  const ponta = `M${f(L / 2)} 0 L${f(L / 2 - cab)} ${f(-cab * 0.48)} L${f(L / 2 - cab * 0.72)} 0 L${f(L / 2 - cab)} ${f(cab * 0.48)} Z`;
  s += `<path d="${ponta}" fill="${S.vivo}" stroke="#fff" stroke-width="${f(w * 0.6)}" stroke-linejoin="round"/>`;
  return s + "</g>";
}

// ---------- Laceração: fenda estreita de bordas serrilhadas, margem hemorrágica, pequenos rasgos nas pontas
function laceracao(p: LP): string {
  const R = rng(p.seed || 53), u = p.uid || "a";
  const L = p.comp, w = (p.larg ?? L * 0.1) / 2, n = 16;
  const sup: Pt[] = [], inf: Pt[] = [];
  for (let i = 0; i <= n; i++) {
    const t = i / n, x = -L / 2 + L * t;
    const perf = Math.pow(Math.sin(Math.PI * t), 0.7) + 0.05;
    const yc = (R() - 0.5) * w * 0.5;
    sup.push([x + (R() - 0.5) * L * 0.025, yc - w * perf * (0.55 + R() * 0.75)]);
    inf.push([x + (R() - 0.5) * L * 0.025, yc + w * perf * (0.55 + R() * 0.75)]);
  }
  const fenda = sup.concat(inf.slice().reverse());
  let s = abre(p) + `<defs><filter id="${u}-bl" x="-30%" y="-100%" width="160%" height="300%"><feGaussianBlur stdDeviation="${f(Math.max(0.5, w * 0.8))}"/></filter>` +
    `<linearGradient id="${u}-gl" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="${S.sangue}"/><stop offset=".5" stop-color="${S.coag}"/><stop offset="1" stop-color="${S.sangue}"/></linearGradient></defs>`;
  s += `<ellipse rx="${f(L * 0.56)}" ry="${f(w * 2.6)}" fill="${S.vivo}" opacity=".32" filter="url(#${u}-bl)"/>`;
  s += `<path d="${suave(fenda, true, 0.45)}" fill="url(#${u}-gl)" stroke="${S.escuro}" stroke-width="${f(Math.max(0.35, w * 0.18))}" stroke-linejoin="round"/>`;
  s += `<g fill="none" stroke="${S.escuro}" stroke-linecap="round" stroke-width="${f(Math.max(0.3, w * 0.22))}">`;
  for (const lado of [-1, 1]) {
    const x = (lado * L) / 2, c = L * (0.05 + R() * 0.05), a = (R() - 0.5) * 1.2;
    s += `<path d="M${f(x)} 0 l${f(lado * Math.cos(a) * c)} ${f(Math.sin(a) * c)}"/>`;
  }
  return s + "</g></g>";
}

// ---------- Ruptura: solução de continuidade larga, bordas esfarrapadas, coágulo no fundo e retalhos de cápsula
function ruptura(p: LP): string {
  const R = rng(p.seed || 59), u = p.uid || "a";
  const L = p.comp, w = (p.larg ?? L * 0.2) / 2, n = 14;
  const sup: Pt[] = [], inf: Pt[] = [];
  for (let i = 0; i <= n; i++) {
    const t = i / n, x = -L / 2 + L * t;
    const perf = Math.pow(Math.sin(Math.PI * t), 0.55) + 0.04;
    sup.push([x + (R() - 0.5) * L * 0.04, -w * perf * (0.55 + R() * 0.75)]);
    inf.push([x + (R() - 0.5) * L * 0.04, w * perf * (0.55 + R() * 0.75)]);
  }
  const fenda = sup.concat(inf.slice().reverse());
  const margem = fenda.map(([x, y]): Pt => [x * 1.06, y * 1.5 + Math.sign(y) * w * 0.3]);
  let s = abre(p) + `<defs><filter id="${u}-bl" x="-30%" y="-80%" width="160%" height="260%"><feGaussianBlur stdDeviation="${f(Math.max(0.5, w * 0.5))}"/></filter>` +
    `<radialGradient id="${u}-gr" cx=".5" cy=".5" r=".6"><stop offset="0" stop-color="${S.coag}"/><stop offset=".7" stop-color="${S.escuro}"/><stop offset="1" stop-color="${S.sangue}"/></radialGradient></defs>`;
  s += `<path d="${suave(margem, true, 0.5)}" fill="${S.vivo}" opacity=".4" filter="url(#${u}-bl)"/>`;
  s += `<path d="${suave(fenda, true, 0.35)}" fill="url(#${u}-gr)" stroke="${S.borda}" stroke-width="${f(Math.max(0.4, w * 0.12))}" stroke-linejoin="round"/>`;
  // coágulo com brilho
  s += `<path d="${suave(bolha(L * 0.18, w * 0.45, 8, 0.25, R, (R() - 0.5) * L * 0.2, 0))}" fill="${S.coag}" opacity=".9"/>`;
  s += `<ellipse cx="${f(-L * 0.05)}" cy="${f(-w * 0.2)}" rx="${f(L * 0.07)}" ry="${f(w * 0.12)}" fill="#fff" opacity=".12"/>`;
  // cápsula descolada na margem, em trechos
  const fora = (q: Pt[], k: number) => q.map(([x, y]): Pt => [x, y + Math.sign(y || 1) * w * k]);
  s += `<g fill="none" stroke="${S.capsula}" stroke-linecap="round" stroke-width="${f(Math.max(0.4, w * 0.16))}" opacity=".75">`;
  s += `<path d="${linha(fora(sup, 0.22).slice(2, n - 1))}" stroke-dasharray="${f(L * 0.12)} ${f(L * 0.07)}"/>`;
  s += `<path d="${linha(fora(inf, 0.22).slice(1, n - 2))}" stroke-dasharray="${f(L * 0.09)} ${f(L * 0.1)}"/>`;
  return s + "</g></g>";
}

/** Área hemorrágica: contorno (mão livre ou elipse irregular), gradiente, manchas e borda pelo estilo. */
function areaSangue(p: LP, k: "contusao" | "hematoma" | "hemorragia" | "infiltracao"): string {
  const R = rng(p.seed || 61), u = p.uid || "a";
  const pts = k === "hemorragia" && !(p.pts && p.pts.length > 3) ? bolha(p.rx, p.ry, 16, 0.2, R) : contornoArea(p, R);
  const [x0, y0, x1, y1] = caixa(pts);
  const tam = Math.max(4, Math.min(x1 - x0, y1 - y0));
  const cx = (x0 + x1) / 2, cy = (y0 + y1) / 2;
  const d = suave(pts, true, 0.9);
  const cor = ({ contusao: ["#5a1a2c", "#8c2f44"], hematoma: [S.coag, S.sangue], hemorragia: [S.escuro, S.vivo], infiltracao: ["#6b1418", "#a3343a"] } as Record<string, [string, string]>)[k]!;
  const op = ({ contusao: [0.85, 0.35], hematoma: [0.92, 0.72], hemorragia: [0.9, 0.62], infiltracao: [0.7, 0.18] } as Record<string, [number, number]>)[k]!;
  const blur = { contusao: 0.1, hematoma: 0.02, hemorragia: 0.05, infiltracao: 0.12 }[k];
  let s = abre(p) + `<defs><clipPath id="${u}-cl"><path d="${d}"/></clipPath>` +
    `<filter id="${u}-bl" x="-40%" y="-40%" width="180%" height="180%"><feGaussianBlur stdDeviation="${f(Math.max(0.4, tam * blur))}"/></filter>` +
    `<radialGradient id="${u}-g" gradientUnits="userSpaceOnUse" cx="${f(cx)}" cy="${f(cy)}" r="${f(Math.max(x1 - x0, y1 - y0) * 0.6)}">` +
    `<stop offset="0" stop-color="${cor[0]}" stop-opacity="${op[0]}"/><stop offset=".6" stop-color="${cor[1]}" stop-opacity="${(op[0] + op[1]) / 2}"/><stop offset="1" stop-color="${cor[1]}" stop-opacity="${op[1]}"/></radialGradient></defs>`;
  s += `<path d="${d}" fill="url(#${u}-g)"${blur > 0.04 ? ` filter="url(#${u}-bl)"` : ""}/>`;
  if (k === "contusao") {
    // pontilhado (petéquias) dentro da área
    s += `<g clip-path="url(#${u}-cl)" fill="${S.escuro}">`;
    for (let i = 0; i < 40; i++) {
      const x = x0 + (x1 - x0) * R(), y = y0 + (y1 - y0) * R();
      s += `<circle cx="${f(x)}" cy="${f(y)}" r="${f(tam * (0.012 + R() * 0.025))}" opacity="${f(0.35 + R() * 0.45)}"/>`;
    }
    s += "</g>";
  } else if (k === "infiltracao") {
    // estrias de sangue entre as fibras, no eixo da marca
    s += `<g clip-path="url(#${u}-cl)" stroke="${S.sangue}" stroke-linecap="round" fill="none">`;
    const sp = Math.max(1, tam / 14), Rb = Math.hypot(x1 - x0, y1 - y0) / 2;
    for (let t = -Rb; t <= Rb; t += sp) {
      const yy = cy + t + (R() - 0.5) * sp * 0.4;
      s += `<path d="M${f(cx - Rb)} ${f(yy)} Q${f(cx)} ${f(yy + (R() - 0.5) * sp)} ${f(cx + Rb)} ${f(yy)}" stroke-width="${f(sp * (0.22 + R() * 0.25))}" stroke-dasharray="${f(sp * (3 + R() * 6))} ${f(sp * (0.8 + R() * 2.5))}" stroke-dashoffset="${f(R() * sp * 6)}" opacity="${f(0.3 + R() * 0.3)}"/>`;
    }
    s += "</g>";
  } else if (k === "hematoma") {
    s += `<path d="${d}" fill="none" stroke="${S.coag}" stroke-width="${f(Math.max(0.4, tam * 0.014))}" opacity=".6"/>`;
    s += `<ellipse cx="${f(cx - (x1 - x0) * 0.16)}" cy="${f(cy - (y1 - y0) * 0.18)}" rx="${f((x1 - x0) * 0.16)}" ry="${f((y1 - y0) * 0.09)}" fill="#fff" opacity=".14" filter="url(#${u}-bl)"/>`;
  } else {
    if (p.coagulos) {
      s += `<defs><filter id="${u}-cb" x="-30%" y="-30%" width="160%" height="160%"><feGaussianBlur stdDeviation="${f(Math.max(0.3, tam * 0.008))}"/></filter></defs><g clip-path="url(#${u}-cl)">`;
      // coágulos: grumos escuros de borda mole
      for (let i = 0, feitos = 0; i < 60 && feitos < 9; i++) {
        const x = x0 + (x1 - x0) * R(), y = y0 + (y1 - y0) * R();
        if (!dentro(pts, x, y)) continue;
        feitos++;
        const rr = tam * (0.04 + R() * 0.06);
        s += `<path d="${suave(bolha(rr, rr * (0.6 + R() * 0.3), 8, 0.3, R, x, y))}" fill="${S.coag}" opacity="${f(0.55 + R() * 0.3)}" filter="url(#${u}-cb)"/>`;
      }
      s += "</g>";
    }
    s += `<path d="${d}" fill="none" stroke="${S.borda}" stroke-width="${f(Math.max(0.3, tam * 0.015))}" stroke-dasharray="${f(tam * 0.05)} ${f(tam * 0.03)}" opacity=".55"/>`;
  }
  if (k === "contusao" || k === "infiltracao")
    s += `<path d="${d}" fill="none" stroke="${S.borda}" stroke-width="${f(Math.max(0.3, tam * 0.012))}" stroke-dasharray="${f(tam * 0.04)} ${f(tam * 0.05)}" opacity=".4"/>`;
  return s + "</g>";
}

// ---------- Perfuração: orifício pequeno de borda elevada, halo discreto
function perfuracao(p: LP): string {
  const R = rng(p.seed || 67), u = p.uid || "a", r = p.d / 2;
  let s = abre(p) + halo(u, r, 0.3) + gradFuro(u);
  s += `<path d="${suave(bolha(r * 1.55, r * 1.45, 10, 0.08, R))}" fill="${p.osso ? O.lasca : S.capsula}" stroke="${p.osso ? O.sombra : S.borda}" stroke-width="${f(Math.max(0.3, r * 0.12))}" opacity=".9"/>`;
  s += `<path d="${suave(bolha(r, r * 0.95, 10, 0.07, R))}" fill="url(#${u}-fd)"/>`;
  return s + "</g>";
}

// ---------- Corpo estranho / projétil alojado: ogiva no sentido da marca (ponta em +x), jaqueta de cobre;
// deformado: ponta achatada em cogumelo, chumbo exposto
function corpo_estranho(p: LP): string {
  const R = rng(p.seed || 71), u = p.uid || "a";
  const L = p.comp, D = L * 0.42, h = D / 2, a = -L / 2, b = L / 2, o = b - L * 0.42;
  let s = abre(p) + `<defs><linearGradient id="${u}-gj" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#7a4a1f"/><stop offset=".3" stop-color="#e7b07a"/><stop offset=".55" stop-color="#b87333"/><stop offset="1" stop-color="#5a3414"/></linearGradient>` +
    `<linearGradient id="${u}-gc" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#4b4b4f"/><stop offset=".35" stop-color="#b9b9bd"/><stop offset="1" stop-color="#3a3a3e"/></linearGradient>` +
    `<filter id="${u}-bl" x="-30%" y="-60%" width="160%" height="220%"><feGaussianBlur stdDeviation="${f(Math.max(0.4, D * 0.12))}"/></filter></defs>`;
  s += `<ellipse cx="${f(D * 0.12)}" cy="${f(h * 0.45)}" rx="${f(L * 0.52)}" ry="${f(h * 0.9)}" fill="#000" opacity=".3" filter="url(#${u}-bl)"/>`;
  const traco = `stroke="#2e1d0e" stroke-width="${f(Math.max(0.3, D * 0.05))}" stroke-linejoin="round"`;
  if (p.deformado) {
    const cog = bolha(L * 0.2, h * 1.55, 9, 0.3, R, b - L * 0.2, 0);
    s += `<path d="M${f(a)} ${f(-h)} L${f(o)} ${f(-h)} L${f(o)} ${f(h)} L${f(a)} ${f(h)} Z" fill="url(#${u}-gj)" ${traco}/>`;
    s += `<path d="${suave(cog, true, 0.8)}" fill="url(#${u}-gc)" ${traco}/>`;
    s += `<path d="M${f(o - L * 0.04)} ${f(-h * 0.9)} L${f(o + L * 0.06)} ${f(-h * 1.25)} M${f(o - L * 0.02)} ${f(h * 0.9)} L${f(o + L * 0.07)} ${f(h * 1.3)}" stroke="#5a3414" stroke-width="${f(Math.max(0.3, D * 0.06))}" fill="none"/>`;
  } else {
    s += `<path d="M${f(a)} ${f(-h)} L${f(o)} ${f(-h)} C${f(o + L * 0.24)} ${f(-h)} ${f(b - L * 0.04)} ${f(-h * 0.35)} ${f(b)} 0 C${f(b - L * 0.04)} ${f(h * 0.35)} ${f(o + L * 0.24)} ${f(h)} ${f(o)} ${f(h)} L${f(a)} ${f(h)} Z" fill="url(#${u}-gj)" ${traco}/>`;
  }
  // base (culote) e canelura
  s += `<rect x="${f(a)}" y="${f(-h)}" width="${f(L * 0.06)}" height="${f(D)}" fill="#5a3414" opacity=".7"/>`;
  s += `<path d="M${f(a + L * 0.22)} ${f(-h)} L${f(a + L * 0.22)} ${f(h)}" stroke="#5a3414" stroke-width="${f(Math.max(0.3, D * 0.06))}" opacity=".7"/>`;
  return s + "</g>";
}

// ---------- Outro achado: anel com ponto (como o do local de crime)
function outro(p: LP): string {
  const r = (p.d || 10) / 2;
  return abre(p) + `<circle r="${f(r)}" fill="#fff" fill-opacity=".55" stroke="${S.borda}" stroke-width="${f(Math.max(0.6, r * 0.18))}"/><circle r="${f(r * 0.28)}" fill="${S.borda}"/></g>`;
}

const FN: Record<string, (p: LP) => string> = {
  fratura,
  fratura_cominutiva,
  afundamento,
  orificio_entrada,
  orificio_saida,
  trajeto,
  laceracao,
  contusao: (p) => areaSangue(p, "contusao"),
  hematoma: (p) => areaSangue(p, "hematoma"),
  hemorragia: (p) => areaSangue(p, "hemorragia"),
  infiltracao: (p) => areaSangue(p, "infiltracao"),
  ruptura,
  perfuracao,
  corpo_estranho,
  outro,
};

/** SVG (texto) do achado. */
export function desenharAchado(tipo: string, p: LP): string {
  const fn = FN[tipo];
  return fn ? fn(p) : "";
}
