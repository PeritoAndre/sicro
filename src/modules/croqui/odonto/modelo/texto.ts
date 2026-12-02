/** Texto do odontograma para o laudo, em português pericial. */

import { FACES, nomeFace, type Face } from "./fdi";
import {
  dentesNaBoca,
  type Denticao,
  type EstadoDente,
  type MaterialProtese,
  type MaterialRestauracao,
  type SicroOdontoDoc,
} from "./schema";

export const NOME_MATERIAL_RESTAURACAO: Record<MaterialRestauracao, string> = {
  amalgama: "amálgama",
  resina: "resina composta",
  ionomero: "ionômero de vidro",
  ouro: "ouro",
  outro: "outro material",
};

export const NOME_MATERIAL_PROTESE: Record<MaterialProtese, string> = {
  ouro: "ouro",
  metaloceramica: "metalocerâmica",
  ceramica: "cerâmica",
  metalica: "metal",
  resina: "resina",
  outro: "outro material",
};

const NOME_DENTICAO: Record<Denticao, string> = { permanente: "permanente", mista: "mista", decidua: "decídua" };

/** "18, 28 e 38" */
export function listar(itens: readonly string[]): string {
  if (itens.length <= 1) return itens.join("");
  return `${itens.slice(0, -1).join(", ")} e ${itens[itens.length - 1]}`;
}

/** "do elemento 21" / "dos elementos 18 e 28" (prep "de"); "no elemento" / "nos elementos" (prep "em"). */
function elementos(itens: readonly string[], prep: "de" | "em"): string {
  const um = itens.length === 1;
  const p = prep === "de" ? (um ? "do" : "dos") : um ? "no" : "nos";
  return `${p} ${um ? "elemento" : "elementos"} ${listar(itens)}`;
}

const facesDe = (fdi: number, faces: Face[]) => `${faces.length === 1 ? "face" : "faces"} ${listar(faces.map((f) => nomeFace(fdi, f)))}`;

/**
 * Texto do achado odontolegal para o laudo. Só descreve os dentes que estão na boca
 * (o decíduo trocado pelo permanente não entra). Grupos na ordem do formulário PM da
 * INTERPOL; os demais elementos hígidos vêm no fim.
 */
export function descreverOdontograma(doc: SicroOdontoDoc): string {
  const boca = dentesNaBoca(doc);
  const reg = (n: number) => doc.dentes[String(n)];
  const com = (e: EstadoDente) => boca.filter((n) => reg(n)?.estados.includes(e)).sort((a, b) => a - b);
  const nums = (l: number[]) => l.map(String);
  const itens: string[] = [];

  const simples: [EstadoDente, (l: string[]) => string][] = [
    ["ausente_am", (l) => `ausência ante mortem ${elementos(l, "de")}`],
    ["ausente_pm", (l) => `ausência post mortem ${elementos(l, "de")}`],
    ["nao_irrompido", (l) => `${l.length === 1 ? "elemento" : "elementos"} ${listar(l)} não ${l.length === 1 ? "irrompido" : "irrompidos"}`],
    ["protese_removivel", (l) => `prótese removível repondo ${l.length === 1 ? "o elemento" : "os elementos"} ${listar(l)}`],
  ];
  for (const [e, frase] of simples) {
    const l = com(e);
    if (l.length) itens.push(frase(nums(l)));
  }

  // Pôntico e coroa: agrupados por material.
  for (const [e, rotulo] of [
    ["pontico", "pôntico"],
    ["implante", "implante"],
    ["coroa", "coroa protética"],
  ] as const) {
    const l = com(e);
    if (!l.length) continue;
    if (e === "implante") {
      itens.push(`implante ${elementos(nums(l), "em")}`);
      continue;
    }
    const porMaterial = new Map<MaterialProtese | "", number[]>();
    for (const n of l) {
      const m = reg(n)?.material ?? "";
      porMaterial.set(m, [...(porMaterial.get(m) ?? []), n]);
    }
    const partes = [...porMaterial.entries()].map(([m, ns]) => `${m ? `em ${NOME_MATERIAL_PROTESE[m]} ` : ""}${elementos(nums(ns), "em")}`);
    itens.push(`${rotulo} ${listar(partes)}`);
  }

  for (const [e, rotulo] of [
    ["endodontia", "tratamento endodôntico"],
    ["fratura", "fratura"],
  ] as const) {
    const l = com(e);
    if (l.length) itens.push(`${rotulo} ${elementos(nums(l), "em")}`);
  }

  // Restaurações por material, com as faces de cada dente.
  const porMaterial = new Map<MaterialRestauracao, string[]>();
  const caries: string[] = [];
  for (const n of [...boca].sort((a, b) => a - b)) {
    const r = reg(n);
    if (!r) continue;
    const mats = new Map<MaterialRestauracao, Face[]>();
    const car: Face[] = [];
    for (const f of FACES) {
      const m = r.faces[f];
      if (m?.restauracao) mats.set(m.restauracao, [...(mats.get(m.restauracao) ?? []), f]);
      if (m?.carie) car.push(f);
    }
    for (const [m, fs] of mats) porMaterial.set(m, [...(porMaterial.get(m) ?? []), `${n} (${facesDe(n, fs)})`]);
    if (car.length) caries.push(`${n} (${facesDe(n, car)})`);
  }
  if (porMaterial.size) {
    const partes = [...porMaterial.entries()].map(([m, l]) => `em ${NOME_MATERIAL_RESTAURACAO[m]} ${elementos(l, "em")}`);
    itens.push(`restauração ${listar(partes)}`);
  }
  if (caries.length) itens.push(`lesão de cárie ${elementos(caries, "em")}`);

  const semInfo = com("sem_informacao");
  const marcados = boca.filter((n) => {
    const r = reg(n);
    return !!r && (r.estados.length > 0 || Object.keys(r.faces).length > 0);
  });
  const higidos = boca.length - marcados.length;
  const dent = `dentição ${NOME_DENTICAO[doc.denticao]}`;

  let texto: string;
  if (!itens.length && !semInfo.length) {
    texto = `Ao exame odontolegal, segundo a notação FDI, observou-se ${dent}, com os ${boca.length} elementos hígidos.`;
  } else {
    texto = `Ao exame odontolegal, segundo a notação FDI, observou-se: ${dent}${itens.length ? `; ${itens.join("; ")}` : ""}.`;
    if (semInfo.length) texto += ` Sem informação quanto ${semInfo.length === 1 ? "ao elemento" : "aos elementos"} ${listar(nums(semInfo))}.`;
    if (higidos > 0) {
      texto +=
        higidos === 1
          ? " O elemento restante apresentava-se hígido."
          : ` Os demais elementos (${higidos}) apresentavam-se hígidos.`;
    }
  }

  const obs = [...boca]
    .sort((a, b) => a - b)
    .filter((n) => reg(n)?.obs?.trim())
    .map((n) => `elemento ${n}: ${reg(n)!.obs!.trim().replace(/[.;]+$/, "")}`);
  if (obs.length) texto += ` Observações: ${obs.join("; ")}.`;
  return texto;
}

/** Contagem por condição, para a legenda e a IA. */
export function contarAchados(doc: SicroOdontoDoc): Record<EstadoDente | "restauracao" | "carie" | "higido", number> {
  const boca = dentesNaBoca(doc);
  const c = {
    ausente_am: 0,
    ausente_pm: 0,
    nao_irrompido: 0,
    sem_informacao: 0,
    coroa: 0,
    pontico: 0,
    implante: 0,
    endodontia: 0,
    fratura: 0,
    protese_removivel: 0,
    restauracao: 0,
    carie: 0,
    higido: 0,
  };
  for (const n of boca) {
    const r = doc.dentes[String(n)];
    if (!r || (r.estados.length === 0 && Object.keys(r.faces).length === 0)) {
      c.higido++;
      continue;
    }
    for (const e of r.estados) c[e]++;
    const fs = Object.values(r.faces);
    if (fs.some((m) => m?.restauracao)) c.restauracao++;
    if (fs.some((m) => m?.carie)) c.carie++;
  }
  return c;
}
