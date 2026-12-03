#!/usr/bin/env node
/**
 * Pranchas do croqui de Medicina Legal, nas duas famílias:
 *   - "externo" (local de crime): pranchas de atlas (Richer, Sobotta) recortadas por vista (<vista>.webp + <vista>.svg,
 *     regioes.json e CREDITOS.txt); a geometria da arte anterior (pasta-ml) fica em legado.externo_v1 para a reprojeção;
 *   - "necropsia" (corpo aberto): as pranchas de atlas (<vista>.webp + <vista>.svg, regioes.json e CREDITOS.txt).
 * Grava em src/modules/croqui/medicina/arte/: <vista>.webp (fundo) e catalogo.json (famílias, pranchas, vistas,
 * regiões com nome, lado, ordem, frase de localização, centro e contorno; geometria das pranchas antigas para a
 * migração). Vista nova é dado: entra pelo regioes.json da pasta, sem código.
 *   node scripts/medicina-legal-arte.mjs ~/.cache/lupa-dev/ml-ext-atlas/pub ~/.cache/lupa-dev/ml-atlas ~/.cache/lupa-dev/ml
 * Pede o `magick` (ImageMagick) só se alguma prancha vier em PNG.
 */

import { execFileSync } from "node:child_process";
import { copyFileSync, existsSync, mkdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import path from "node:path";

const DESTINO = path.resolve(import.meta.dirname, "../src/modules/croqui/medicina/arte");
const [pastaExt, pastaAtlas, pastaAntiga] = process.argv.slice(2).map((p) => path.resolve(p));
if (!pastaExt || !pastaAtlas || !pastaAntiga) {
  console.error("uso: node scripts/medicina-legal-arte.mjs <pasta-ml-ext-atlas> <pasta-ml-atlas> <pasta-ml-antiga>");
  process.exit(1);
}

// Necropsia: grupos e nomes das pranchas (vista nova sem nome entra no fim, com o id).
const GRUPOS_ATLAS = [
  ["Esqueleto", ["esqueleto_anterior", "esqueleto_posterior"]],
  ["Crânio", ["cranio_frontal", "cranio_lateral", "cranio_vertex", "cranio_base_interna"]],
  ["Encéfalo", ["encefalo_superior", "encefalo_lateral"]],
  ["Pescoço", ["pescoco_laringe", "pescoco_vasos", "pescoco_lateral_direito", "pescoco_lateral_esquerdo"]],
  ["Músculos", ["musculos_anterior", "musculos_posterior"]],
  ["Cavidades", ["torax_aberto", "abdome_aberto"]],
  ["Órgãos", ["coracao_anterior", "coracao_posterior", "pulmoes", "figado_anterior", "figado_visceral", "baco", "rins"]],
];
const NOMES_ATLAS = {
  esqueleto_anterior: "Anterior",
  esqueleto_posterior: "Posterior",
  cranio_frontal: "Norma frontal",
  cranio_lateral: "Norma lateral",
  cranio_vertex: "Vértex",
  cranio_base_interna: "Base interna",
  encefalo_superior: "Face superior",
  encefalo_lateral: "Face lateral",
  pescoco_laringe: "Hioide e laringe",
  pescoco_vasos: "Vasos e vísceras",
  pescoco_lateral_direito: "Lateral direita",
  pescoco_lateral_esquerdo: "Lateral esquerda",
  musculos_anterior: "Anterior",
  musculos_posterior: "Posterior",
  torax_aberto: "Tórax aberto",
  abdome_aberto: "Abdome aberto",
  coracao_anterior: "Coração anterior",
  coracao_posterior: "Coração posterior",
  pulmoes: "Pulmões",
  figado_anterior: "Fígado, face diafragmática",
  figado_visceral: "Fígado, face visceral",
  baco: "Baço",
  rins: "Rins",
};
/** Primeira palavra feminina do nome da estrutura (o resto é masculino); plural pelo "s" final. */
const FEMININAS = new Set(
  "abertura alças aorta artéria aurícula bexiga cabeça cartilagem coxa clavícula coluna costelas escápula falanges fissura fossa fíbula glândula mandíbula maxila membrana parede patela região sela traqueia tíbia ulna veia veias vesícula órbita".split(" "),
);

const CREDITO_EXTERNO_REGIOES =
  "Nômina dos corpos inteiros: POP Local de Crime, SENASP/MJSP 2024, Anexo 1; mãos, pernas, cabeça e orelhas: " +
  "nomenclatura anatômica de medicina legal. Regiões e lesões: desenho próprio.\n\n" +
  "Lesões: França, G. V. Medicina Legal, 11ª ed. Guanabara Koogan, 2017 (feridas incisas, perfuroincisas e contusas; " +
  "orifícios de entrada e saída; câmara de mina de Hoffmann; sinal de Puppe-Werkgaertner; sulcos; queimaduras; espectro " +
  "equimótico de Legrand du Saulle). Croce, D.; Croce Jr., D. Manual de Medicina Legal, 8ª ed. Saraiva, 2012. " +
  "MJSP/SENASP. POPs Perícia Criminal, Vol. 7 – Medicina Legal (POP 7.02), 2024.";
const CREDITO_EXTERNO_CURTO = "Ilustrações: P. Richer (1890); J. Fau (1845); J. Sobotta (1920) – domínio público. Regiões: POP Local de Crime (SENASP 2024).";
const CREDITO_ATLAS_CURTO = "Ilustrações: Bourgery & Jacob (1831–1854), digit. BIU Santé; J. Sobotta (1906, 1920), digit. Wellcome Library e Internet Archive; P. Richer (1890) – domínio público.";

/** Pranchas antigas do croqui corporal (até a 6.5): dimensões, recorte e vistas por ordem na folha. */
const LEGADO = {
  templates: {
    corpo_masc: { largura: 1536, altura: 1024, dx: 0, dy: 0, vistas: ["corpo-masc-frente", "corpo-masc-costas"] },
    corpo_fem: { largura: 1536, altura: 1024, dx: 0, dy: 0, vistas: ["corpo-fem-frente", "corpo-fem-costas"] },
    corpo_lateral_masc: { largura: 330, altura: 1272, dx: 139, dy: 120, vistas: ["corpo-masc-perfil"] },
    corpo_lateral_fem: { largura: 309, altura: 1257, dx: 586, dy: 134, vistas: ["corpo-fem-perfil"] },
    cabeca_frontal_dorsal: { largura: 1536, altura: 1024, dx: 0, dy: 0, vistas: ["cabeca-frontal", "cabeca-dorsal"] },
    cabeca_lateral: { largura: 1536, altura: 1024, dx: 0, dy: 0, vistas: ["cabeca-perfil-esquerdo", "cabeca-perfil-direito"] },
    mao_direita: { largura: 1024, altura: 1536, dx: 0, dy: 0, vistas: ["mao-direita-palma", "mao-direita-dorso"] },
    mao_esquerda: { largura: 1014, altura: 806, dx: 0, dy: 0, vistas: ["mao-esquerda-palma", "mao-esquerda-dorso"] },
    perna_direita: { largura: 1024, altura: 1536, dx: 0, dy: 0, vistas: ["perna-direita-anterior", "perna-direita-posterior"] },
    perna_esquerda: { largura: 1024, altura: 1536, dx: 0, dy: 0, vistas: ["perna-esquerda-posterior", "perna-esquerda-anterior"] },
    // A figura da esquerda é a orelha direita (anatomia); o SICRO antigo a chamava de esquerda.
    orelhas: { largura: 1024, altura: 1536, dx: 0, dy: 0, vistas: ["orelha-direita", "orelha-esquerda"] },
  },
  /** Pranchas SVG da 1ª geração → prancha nova (o coerce antigo reescalava pelo canvas salvo). */
  apelidos: { corpo_completo: "corpo_masc", anterior: "corpo_masc", posterior: "corpo_masc", cabeca_frontal: "cabeca_frontal_dorsal", corpo_lateral: "corpo_lateral_masc" },
};

const decodificar = (s) => s.replace(/&quot;/g, '"').replace(/&lt;/g, "<").replace(/&gt;/g, ">").replace(/&#39;/g, "'").replace(/&amp;/g, "&");
const r1 = (n) => Math.round(n * 10) / 10;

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

/** Ponto bem dentro da região (o mais longe da borda numa grade): onde a marca sem coordenada vai. */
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

/** Regiões do SVG da vista: id → { nome, lado, d (simplificado), centro }. */
function regioesDoSvg(arq, tol) {
  const svg = readFileSync(arq, "utf8");
  const vb = svg.match(/viewBox="([^"]+)"/)[1].split(/[\s,]+/).map(Number);
  const out = new Map();
  for (const m of svg.matchAll(/<path\b([^>]*)\/?>/g)) {
    const at = (k) => m[1].match(new RegExp(`\\b${k}="([^"]*)"`))?.[1];
    const id = at("data-regiao");
    const d = at("d");
    if (!id || !d) continue;
    const as = aneis(d);
    if (!as.length) continue;
    const simples = as.map((a) => simplificar([...a, a[0]], tol).slice(0, -1)).filter((a) => a.length >= 3);
    out.set(id, {
      nome: decodificar(at("data-nome") ?? id),
      lado: at("data-lado") ?? "",
      centro: centro(as),
      d: simples.map((a) => `M${a.map((p) => `${r1(p[0])} ${r1(p[1])}`).join("L")}Z`).join(""),
    });
  }
  return { largura: vb[2], altura: vb[3], regioes: out };
}

const lado = (l) => (l === "D" || l === "direito" ? "D" : l === "E" || l === "esquerdo" ? "E" : "");

function locDoAtlas(nome) {
  const t = nome.replace(/ – /g, ", ");
  const p = (t.split(" ")[0] ?? "").toLowerCase().replace(/[,;:]$/, "");
  const fem = FEMININAS.has(p);
  const plural = p.endsWith("s");
  const art = fem ? (plural ? "nas" : "na") : plural ? "nos" : "no";
  return `${art} ${t.charAt(0).toLowerCase()}${t.slice(1)}`;
}

function webp(origem, destino) {
  if (origem.endsWith(".webp")) copyFileSync(origem, destino);
  else execFileSync("magick", [origem, "-define", "webp:lossless=true", "-define", "webp:method=6", destino]);
}

rmSync(DESTINO, { recursive: true, force: true });
mkdirSync(DESTINO, { recursive: true });

const catalogo = {
  familias: [
    {
      id: "externo",
      nome: "Local de crime",
      creditos: `${readFileSync(path.join(pastaExt, "CREDITOS.txt"), "utf8").trim()}\n\n${CREDITO_EXTERNO_REGIOES}`,
      credito_curto: CREDITO_EXTERNO_CURTO,
    },
    { id: "necropsia", nome: "Necropsia", creditos: readFileSync(path.join(pastaAtlas, "CREDITOS.txt"), "utf8").trim(), credito_curto: CREDITO_ATLAS_CURTO },
  ],
  pranchas: [],
  vistas: [],
  /** Versão da arte do local de crime: marca gravada com outra versão é reprojetada ao abrir. */
  arte_externo: 2,
  legado: LEGADO,
};

// ---------- externo
const ext = JSON.parse(readFileSync(path.join(pastaExt, "regioes.json"), "utf8"));
for (const pr of ext.pranchas) {
  catalogo.pranchas.push({ id: pr.id, familia: "externo", grupo: pr.grupo, nome: pr.nome, vistas: pr.vistas });
  for (const vid of pr.vistas) {
    const v = ext.vistas[vid];
    const svg = regioesDoSvg(path.join(pastaExt, `${vid}.svg`), 0.4);
    const regioes = v.regioes.flatMap((r) => {
      const g = svg.regioes.get(r.id);
      if (!g) return [];
      const o = { id: r.id, nome: r.nome, lado: lado(r.lado), ordem: r.ordem, loc: r.loc, centro: g.centro, d: g.d };
      if (r.pop) o.pop = r.pop;
      return [o];
    });
    const img = path.join(pastaExt, `${vid}.webp`);
    webp(existsSync(img) ? img : path.join(pastaExt, `${vid}.png`), path.join(DESTINO, `${vid}.webp`));
    const rec = v.recorte_da_folha;
    catalogo.vistas.push({
      id: vid,
      familia: "externo",
      prancha: pr.id,
      titulo: v.titulo,
      imagem: `${vid}.webp`,
      largura: v.largura,
      altura: v.altura,
      eixo_x: v.eixo_x,
      eixo_y: v.eixo_y,
      escala_px_cm: v.escala_px_cm,
      recorte: [rec[1], rec[2], rec[3], rec[4]],
      regioes,
    });
  }
}

// ---------- arte anterior do local de crime (geometria para a reprojeção e a migração do formato 0.1)
const antiga = JSON.parse(readFileSync(path.join(pastaAntiga, "regioes.json"), "utf8"));
LEGADO.externo_v1 = {};
for (const [vid, v] of Object.entries(antiga.vistas)) {
  // Vista que ficou com a arte anterior: mesma geometria do catálogo e reprojeção identidade.
  const igual = !!ext.vistas[vid]?.arte_antiga;
  const svg = regioesDoSvg(path.join(pastaAntiga, `${vid}.svg`), igual ? 0.4 : 0.8);
  const rec = v.recorte_da_folha;
  LEGADO.externo_v1[vid] = {
    ...(igual ? { igual: true } : {}),
    largura: v.largura,
    altura: v.altura,
    escala_px_cm: v.escala_px_cm,
    recorte: [rec[1], rec[2], rec[3], rec[4]],
    regioes: v.regioes.flatMap((r) => {
      const g = svg.regioes.get(r.id);
      if (!g) return [];
      const o = { id: r.id, centro: g.centro, d: g.d };
      if (r.pop) o.pop = r.pop;
      return [o];
    }),
  };
}

// ---------- necropsia
const atlas = JSON.parse(readFileSync(path.join(pastaAtlas, "regioes.json"), "utf8"));
const conhecidas = GRUPOS_ATLAS.flatMap((g) => g[1]);
const grupos = [...GRUPOS_ATLAS.map(([g, vs]) => [g, vs.filter((v) => atlas[v])]), ["Outras", Object.keys(atlas).filter((v) => !conhecidas.includes(v))]];
let base = 1000;
for (const [grupo, vs] of grupos) {
  for (const vid of vs) {
    base += 100;
    const svg = regioesDoSvg(path.join(pastaAtlas, `${vid}.svg`), 0.9);
    const nome = NOMES_ATLAS[vid] ?? vid.replace(/_/g, " ");
    catalogo.pranchas.push({ id: vid, familia: "necropsia", grupo, nome, vistas: [vid] });
    const regioes = atlas[vid].flatMap((r, i) => {
      const g = svg.regioes.get(r.id);
      if (!g) return [];
      return [{ id: r.id, nome: r.nome, lado: lado(r.lado), ordem: base + i, loc: locDoAtlas(r.nome), centro: g.centro, d: g.d }];
    });
    webp(path.join(pastaAtlas, `${vid}.webp`), path.join(DESTINO, `${vid}.webp`));
    catalogo.vistas.push({
      id: vid,
      familia: "necropsia",
      prancha: vid,
      titulo: nome,
      imagem: `${vid}.webp`,
      largura: svg.largura,
      altura: svg.altura,
      eixo_x: null,
      eixo_y: null,
      escala_px_cm: null,
      recorte: null,
      regioes,
    });
  }
}

writeFileSync(path.join(DESTINO, "catalogo.json"), JSON.stringify(catalogo));
const tam = readFileSync(path.join(DESTINO, "catalogo.json")).length;
const nReg = catalogo.vistas.reduce((s, v) => s + v.regioes.length, 0);
console.log(`${catalogo.vistas.length} vistas, ${catalogo.pranchas.length} pranchas, ${nReg} regiões; catalogo.json ${(tam / 1024).toFixed(0)} KB`);
