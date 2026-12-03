#!/usr/bin/env node
/**
 * Pranchas do croqui de Medicina Veterinária: lê as pastas de arte (`<especie>-<vista>.webp` + `.svg` com
 * `data-regiao`/`data-nome`, e CREDITOS.txt) e grava em src/modules/croqui/veterinaria/arte/:
 *   - <especie>-<vista>.webp (a prancha de fundo);
 *   - catalogo.json (vistas por espécie, regiões com nome, centro e contorno simplificado, créditos).
 * Pastas posteriores substituem as anteriores; "pasta:bovino-cabeca-frontal,…" usa só essas vistas da pasta.
 * Vista nova = arquivo novo, sem código. --creditos <arquivo> troca os CREDITOS.txt das pastas por um texto só.
 *   node scripts/veterinaria-arte.mjs --creditos scripts/veterinaria-creditos.txt r4 r5:bovino-cabeca-frontal
 */

import { copyFileSync, existsSync, mkdirSync, readdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import path from "node:path";

const DESTINO = path.resolve(import.meta.dirname, "../src/modules/croqui/veterinaria/arte");
const ESPECIES = ["cao", "gato", "equino", "bovino"];
/** Ordem e nome das vistas conhecidas; vista nova entra no fim com o nome tirado do id. */
const VISTAS = [
  ["lateral-esquerda", "Lateral esquerda"],
  ["lateral-direita", "Lateral direita"],
  ["dorsal", "Dorsal"],
  ["ventral", "Ventral"],
  ["cabeca-frontal", "Cabeça"],
];
const TOLERANCIA = 0.9;

/**
 * Nome técnico (NAV em português) + nome popular entre parênteses, pedido da perita (03/12/2026).
 * Chave = id da região sem o lado; {o}/{a} = esquerdo/esquerda ou direito/direita. Sem entrada, fica o nome do SVG.
 */
const GRANDES = ["equino", "bovino"];
const NOMES = {
  frontal: () => "Região frontal (testa)",
  nasal: (e) => (GRANDES.includes(e) ? "Região nasal (chanfro)" : "Região nasal (focinho)"),
  orbitaria: () => "Região orbitária {a} (olho)",
  auricular: () => "Região auricular {a} (orelha)",
  maxilar: () => "Região maxilar {a} (face)",
  mandibular: () => "Região mandibular e bucal (queixo e boca)",
  chifre: () => "Região cornual {a} (chifre)",
  cervical_dorsal: () => "Região cervical dorsal (pescoço)",
  cervical_lateral: () => "Região cervical lateral {a} (pescoço)",
  cervical_ventral: () => "Região cervical ventral (pescoço)",
  barbela: () => "Barbela (papada)",
  escapular: () => "Região escapular {a} (paleta)",
  axilar: () => "Região axilar {a} (sovaco)",
  cernelha: () => "Região interescapular (cernelha)",
  giba: () => "Região interescapular (giba ou cupim)",
  torax_lateral: () => "Tórax lateral {o} (costelas)",
  torax_ventral: () => "Região esternal (peito)",
  dorso: () => "Dorso (costas)",
  lombar: () => "Região lombar (lombo)",
  abdome_lateral: () => "Abdome lateral {o} (flanco)",
  abdome_ventral: () => "Abdome ventral (barriga)",
  inguinal: () => "Região inguinal {a} (virilha)",
  ubere: () => "Glândula mamária (úbere)",
  garupa: () => "Região sacral e glútea (garupa)",
  perineal: () => "Região perineal e anal",
  genitalia: () => "Genitália externa",
  cauda: () => "Cauda (rabo)",
};
const SEGMENTOS = {
  braco: () => "braço",
  antebraco: () => "antebraço",
  carpo: (e) => (GRANDES.includes(e) ? "carpo (joelho)" : "carpo (pulso)"),
  metacarpo: (e) => (GRANDES.includes(e) ? "metacarpo (canela)" : "metacarpo"),
  coxa: () => "coxa",
  perna: () => "perna",
  tarso: () => "tarso (jarrete)",
  metatarso: (e) => (GRANDES.includes(e) ? "metatarso (canela)" : "metatarso"),
  boleto: (_, mt) => `articulação ${mt ? "metacarpofalângica" : "metatarsofalângica"} e falange proximal (boleto e quartela)`,
  casco: () => "úngula (casco)",
  cascos: () => "úngulas (cascos)",
  digitos: () => "dígitos (dedos)",
};

function nomeDaRegiao(especie, id, original) {
  const membro = id.match(/^(mt|mp)_([de])_(\w+)$/);
  if (membro) {
    const seg = SEGMENTOS[membro[3]];
    if (!seg) return original;
    const lado = membro[2] === "e" ? "esquerdo" : "direito";
    return `Membro ${membro[1] === "mt" ? "torácico" : "pélvico"} ${lado} – ${seg(especie, membro[1] === "mt")}`;
  }
  const m = id.match(/^(.*?)(?:_([de]))?$/);
  const f = NOMES[m[1]];
  if (!f) return original;
  const e = m[2] === "e";
  return f(especie).replace("{o}", e ? "esquerdo" : "direito").replace("{a}", e ? "esquerda" : "direita");
}

const args = process.argv.slice(2);
const iCred = args.indexOf("--creditos");
const arqCreditos = iCred >= 0 ? path.resolve(args.splice(iCred, 2)[1]) : null;
const pastas = args.map((a) => {
  const [p, so] = a.split(":");
  return { pasta: path.resolve(p), so: so ? so.split(",") : null };
});
if (!pastas.length) {
  console.error("uso: node scripts/veterinaria-arte.mjs <pasta-da-arte> [outras…]");
  process.exit(1);
}

const decodificar = (s) => s.replace(/&quot;/g, '"').replace(/&lt;/g, "<").replace(/&gt;/g, ">").replace(/&#39;/g, "'").replace(/&amp;/g, "&");

function nomeDaVista(id) {
  const v = VISTAS.find((x) => x[0] === id);
  if (v) return v[1];
  const t = id.replace(/-/g, " ");
  return t.charAt(0).toUpperCase() + t.slice(1);
}

/** "M x y L x y … Z M …" → anéis de pontos. */
function aneis(d) {
  const out = [];
  let atual = null;
  for (const m of d.matchAll(/([MLZ])\s*([-\d.]+)?[\s,]*([-\d.]+)?/g)) {
    if (m[1] === "M") {
      atual = [[+m[2], +m[3]]];
      out.push(atual);
    } else if (m[1] === "L" && atual) atual.push([+m[2], +m[3]]);
  }
  return out.map((a) => a.filter((p, i) => i === 0 || p[0] !== a[i - 1][0] || p[1] !== a[i - 1][1])).filter((a) => a.length >= 3);
}

function distSeg(p, a, b) {
  const dx = b[0] - a[0];
  const dy = b[1] - a[1];
  const l2 = dx * dx + dy * dy;
  let t = l2 ? ((p[0] - a[0]) * dx + (p[1] - a[1]) * dy) / l2 : 0;
  t = Math.max(0, Math.min(1, t));
  return Math.hypot(p[0] - a[0] - t * dx, p[1] - a[1] - t * dy);
}

/** Douglas-Peucker. */
function simplificar(pts, tol) {
  if (pts.length < 4) return pts;
  const manter = new Uint8Array(pts.length);
  manter[0] = manter[pts.length - 1] = 1;
  const pilha = [[0, pts.length - 1]];
  while (pilha.length) {
    const [i, j] = pilha.pop();
    let max = 0;
    let k = -1;
    for (let x = i + 1; x < j; x++) {
      const d = distSeg(pts[x], pts[i], pts[j]);
      if (d > max) [max, k] = [d, x];
    }
    if (k >= 0 && max > tol) {
      manter[k] = 1;
      pilha.push([i, k], [k, j]);
    }
  }
  return pts.filter((_, i) => manter[i]);
}

const r1 = (n) => Math.round(n * 10) / 10;

function dentro(p, anel) {
  let s = false;
  for (let i = 0, j = anel.length - 1; i < anel.length; j = i++) {
    const [xi, yi] = anel[i];
    const [xj, yj] = anel[j];
    if (yi > p[1] !== yj > p[1] && p[0] < ((xj - xi) * (p[1] - yi)) / (yj - yi) + xi) s = !s;
  }
  return s;
}
const naRegiao = (p, as) => as.reduce((s, a) => s !== dentro(p, a), false);

function distBorda(p, as) {
  let m = Infinity;
  for (const a of as) for (let i = 0, j = a.length - 1; i < a.length; j = i++) m = Math.min(m, distSeg(p, a[j], a[i]));
  return m;
}

/** Ponto bem dentro da região (o mais longe da borda numa grade), para a marca sem coordenada. */
function centro(as) {
  const xs = as.flat().map((p) => p[0]);
  const ys = as.flat().map((p) => p[1]);
  const [x0, x1, y0, y1] = [Math.min(...xs), Math.max(...xs), Math.min(...ys), Math.max(...ys)];
  let melhor = null;
  let md = -1;
  const passo = Math.max((x1 - x0) / 40, (y1 - y0) / 40, 0.5);
  for (let y = y0 + passo / 2; y < y1; y += passo)
    for (let x = x0 + passo / 2; x < x1; x += passo) {
      const p = [x, y];
      if (!naRegiao(p, as)) continue;
      const d = distBorda(p, as);
      if (d > md) [md, melhor] = [d, p];
    }
  return melhor ? [r1(melhor[0]), r1(melhor[1])] : [r1((x0 + x1) / 2), r1((y0 + y1) / 2)];
}

// Último arquivo de cada vista ganha (pasta posterior por cima).
const achados = new Map();
const creditos = [];
for (const { pasta, so } of pastas) {
  for (const arq of readdirSync(pasta)) {
    const m = arq.match(/^([a-z]+)-([a-z0-9-]+)\.svg$/);
    if (!m || !ESPECIES.includes(m[1]) || (so && !so.includes(`${m[1]}-${m[2]}`))) continue;
    if (!existsSync(path.join(pasta, `${m[1]}-${m[2]}.webp`))) {
      console.warn(`sem .webp: ${arq}`);
      continue;
    }
    achados.set(`${m[1]}-${m[2]}`, { pasta, especie: m[1], vista: m[2] });
  }
  const c = path.join(pasta, "CREDITOS.txt");
  if (existsSync(c)) creditos.push(readFileSync(c, "utf8").trim());
}

rmSync(DESTINO, { recursive: true, force: true });
mkdirSync(DESTINO, { recursive: true });
const catalogo = { especies: Object.fromEntries(ESPECIES.map((e) => [e, []])), creditos: arqCreditos ? readFileSync(arqCreditos, "utf8").trim() : creditos.join("\n\n") };
const ordem = (v) => {
  const i = VISTAS.findIndex((x) => x[0] === v);
  return i < 0 ? 99 : i;
};
let pontos = [0, 0];
for (const { pasta, especie, vista } of [...achados.values()].sort((a, b) => ordem(a.vista) - ordem(b.vista) || a.vista.localeCompare(b.vista))) {
  const svg = readFileSync(path.join(pasta, `${especie}-${vista}.svg`), "utf8");
  const vb = svg.match(/viewBox="([^"]+)"/)[1].split(/[\s,]+/).map(Number);
  const regioes = [];
  for (const m of svg.matchAll(/<path\b([^>]*)\/?>/g)) {
    const at = (k) => m[1].match(new RegExp(`\\b${k}="([^"]*)"`))?.[1];
    const id = at("data-regiao");
    const nome = at("data-nome");
    const d = at("d");
    if (!id || !nome || !d) continue;
    const as = aneis(d);
    if (!as.length) continue;
    const simples = as.map((a) => simplificar([...a, a[0]], TOLERANCIA).slice(0, -1)).filter((a) => a.length >= 3);
    pontos[0] += as.reduce((s, a) => s + a.length, 0);
    pontos[1] += simples.reduce((s, a) => s + a.length, 0);
    regioes.push({
      id,
      nome: nomeDaRegiao(especie, id, decodificar(nome)),
      centro: centro(as),
      d: simples.map((a) => `M${a.map((p) => `${r1(p[0])} ${r1(p[1])}`).join("L")}Z`).join(""),
    });
  }
  copyFileSync(path.join(pasta, `${especie}-${vista}.webp`), path.join(DESTINO, `${especie}-${vista}.webp`));
  catalogo.especies[especie].push({ id: vista, nome: nomeDaVista(vista), imagem: `${especie}-${vista}.webp`, largura: vb[2], altura: vb[3], regioes });
}
writeFileSync(path.join(DESTINO, "catalogo.json"), JSON.stringify(catalogo));
const tam = readFileSync(path.join(DESTINO, "catalogo.json")).length;
console.log(`${achados.size} vistas; pontos ${pontos[0]} → ${pontos[1]}; catalogo.json ${(tam / 1024).toFixed(0)} KB`);
