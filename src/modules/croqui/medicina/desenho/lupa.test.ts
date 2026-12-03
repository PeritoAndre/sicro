// Casos para o porte em Rust do LUPA (nucleo/src/medicina_legal): documento novo, desenho das lesões e dos
// achados (SVG), número, legenda e figura têm de sair iguais. GERAR_CASOS=1 regrava.
import { existsSync, readFileSync, writeFileSync } from "node:fs";
import path from "node:path";
import { describe, expect, it } from "vitest";
import {
  ACHADOS_NECROPSIA,
  FAMILIAS,
  TIPOS_LESAO,
  abrirPrancha,
  coerceMedicinaDoc,
  linhaDaLegenda,
  makeMedicinaDoc,
  marcar,
  pranchaPadrao,
  pranchasDaFigura,
  pranchasDe,
  serializeMedicinaDoc,
  type MarcaML,
  type SicroMedicinaDoc,
  type Valor,
} from "../modelo";
import { blocosDaFigura } from "./exportar";
import { corDoNumero, lugarDoNumero, raio, recortaNaSilhueta, svgDaLesao } from "./marcas";

const AGORA = "2026-12-03T00:00:00.000Z";

/** Como o NovoCorporalView grava: modo e a prancha escolhida no modo. */
function novos() {
  const out: unknown[] = [];
  for (const f of FAMILIAS) {
    for (const p of [null, ...pranchasDe(f)]) {
      const pr = { externo: pranchaPadrao("externo"), necropsia: pranchaPadrao("necropsia") };
      if (p) pr[f] = p.id;
      const doc = makeMedicinaDoc("cid", "41", { title: "Medicina Legal 1", modo: f, now: AGORA });
      doc.pranchas = { ...pr };
      out.push({ modo: f, prancha: p?.id ?? null, doc: serializeMedicinaDoc(doc) });
    }
  }
  return out;
}

/** Contorno à mão (relativo ao centro). */
const contorno = (rx: number, ry: number, n = 9): [number, number][] =>
  Array.from({ length: n }, (_, i) => {
    const a = (i / n) * Math.PI * 2;
    const k = i % 2 ? 0.8 : 1.1;
    return [Math.cos(a) * rx * k, Math.sin(a) * ry * k] as [number, number];
  });

function extras(): SicroMedicinaDoc[] {
  const docs: SicroMedicinaDoc[] = [];
  const ext: [string, Record<string, Valor>?, number?][] = [
    ["faf_entrada"],
    ["faf_entrada", { tatuagem: true, esfumacamento: true, obliq: 0.35 }],
    ["faf_entrada", { encostado: true }],
    ["faf_saida", { irreg: 0.9 }],
    ["incisa", { cauda: false }],
    ["incisa"],
    ["perfurocortante", { gumes: 2, cauda: true }],
    ["perfurocortante"],
    ["perfurocontusa"],
    ["contusa", { pontes: false }],
    ["contusa"],
    ["escoriacao", { crosta: true, estrias: 30 }],
    ["escoriacao"],
    ["equimose", { cor: "vermelha" }],
    ["equimose", { cor: "amarelada" }],
    ["hematoma", { cor: "azulada" }],
    ["queimadura", { grau: 1 }],
    ["queimadura", { grau: 2 }],
    ["queimadura", { grau: 3 }],
    ["queimadura", { grau: 4 }],
    ["mordedura"],
    ["sulco", { mecanismo: "enforcamento" }],
    ["sulco", { mecanismo: "estrangulamento", curv: 0.2 }],
    ["defesa", { n: 4 }],
    ["outro"],
  ];
  let d = makeMedicinaDoc("x", "o", { now: AGORA });
  for (const [i, [tipo, opcoes]] of ext.entries()) {
    const reg = ["toracica_e", "mesogastrica", "frontal", "braco_d", "cervical_anterior"][i % 5]!;
    d = marcar(d, { regiao: reg, tipo, opcoes, orientacao: (i * 37) % 180 });
  }
  // contornos à mão
  const pts = d.marcas.map((m) => m);
  for (const m of pts) if (m.tipo === "escoriacao" || m.tipo === "queimadura") m.pts = contorno(30, 18);
  docs.push(d);
  for (const [vista, reg] of [["cranio_lateral", "parietal_d"], ["figado_anterior", "figado_lobo_direito"], ["esqueleto_anterior", "femur_d"]] as const) {
    let n = abrirPrancha(makeMedicinaDoc("x", "o", { now: AGORA }), vista);
    for (const t of ACHADOS_NECROPSIA) {
      const op: Record<string, Record<string, Valor>> = {
        orificio_entrada: { bisel: "interno" },
        orificio_saida: { bisel: "externo", irreg: 0.8 },
        fratura: { desvio: true, irreg: 0.9 },
        fratura_cominutiva: { frag: 6 },
        hemorragia: { coagulos: true },
        corpo_estranho: { deformado: true },
      };
      n = marcar(n, { regiao: reg, vista, tipo: t.id, opcoes: op[t.id], orientacao: 25 });
      n = marcar(n, { regiao: reg, vista, tipo: t.id });
    }
    for (const m of n.marcas) if (["contusao", "hematoma", "infiltracao"].includes(m.tipo) && m.seed % 2) m.pts = contorno(40, 25, 11);
    docs.push(n);
  }
  return docs;
}

function desenhos() {
  const casos = JSON.parse(readFileSync(path.join(__dirname, "../modelo/casos_lupa.json"), "utf8")) as { modo?: string; marcas: MarcaML[] }[];
  const docs: SicroMedicinaDoc[] = casos.filter((_, i) => i % 3 === 0).map((c) => coerceMedicinaDoc({ modo: c.modo ?? "externo", marcas: c.marcas }));
  docs.push(...extras());
  // Pelo JSON gravado (os contornos à mão arredondam como no arquivo).
  return docs.map((d0) => {
    const d = serializeMedicinaDoc(d0);
    const doc = coerceMedicinaDoc(d);
    const { blocos, fim } = blocosDaFigura(doc, 40);
    return {
      doc: { modo: d.modo, pranchas: d.pranchas, marcas: d.marcas, arte_externo: d.arte_externo },
      marcas: doc.marcas.map((m, i) => {
        const uid = `f${i + 1}`;
        return { uid, svg: svgDaLesao(m, uid), raio: raio(m), numero: lugarDoNumero(m, 1.3 / 0.75), recorta: recortaNaSilhueta(m), cor: corDoNumero(m), legenda: linhaDaLegenda(m, i + 1) };
      }),
      pranchas: pranchasDaFigura(doc),
      blocos: blocos.map((b) => ({ prancha: b.prancha, titulo: b.titulo, y: b.y, vistas: b.vistas.map((v) => ({ vista: v.vista.id, x: v.x, y: v.y, w: v.w, h: v.h, s: v.s, marcas: v.marcas.map((m) => m.n) })) })),
      fim,
    };
  });
}

describe("casos do desenho para o LUPA", () => {
  it("documento novo, desenhos, números, legenda e figura", () => {
    const arq = path.join(__dirname, "lupa_casos.json");
    const dados = { novos: novos(), desenhos: desenhos(), tipos: { externo: TIPOS_LESAO.length, necropsia: ACHADOS_NECROPSIA.length } };
    if (process.env.GERAR_CASOS === "1" || !existsSync(arq)) writeFileSync(arq, JSON.stringify(dados));
    expect(JSON.parse(readFileSync(arq, "utf8"))).toEqual(JSON.parse(JSON.stringify(dados)));
  });
});
