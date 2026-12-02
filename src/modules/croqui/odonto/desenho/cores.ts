/** Cores do odontograma (fixas: o desenho fica numa folha branca nos dois temas) e itens da legenda. */

import {
  dentesNaBoca,
  NOME_MATERIAL_PROTESE,
  NOME_MATERIAL_RESTAURACAO,
  type MaterialProtese,
  type MaterialRestauracao,
  type SicroOdontoDoc,
} from "../modelo";

export const COR = {
  esmalte: "#fbf8f1",
  esmalteMeio: "#fffdf8",
  esmalteBorda: "#ece2cd",
  contorno: "#6f6552",
  raiz: "#f1e4c8",
  raizBorda: "#dccaa6",
  raizFundo: "#e6d6b4",
  sulco: "#b8ab8f",
  gengiva: "#f2c4be",
  gengivaBorda: "#d99a92",
  palato: "#fbe9e6",
  guia: "#c6d1e0",
  numero: "#334155",
  numeroFantasma: "#a3afc0",
  ausente: "#c0392b",
  carie: "#d63031",
  canal: "#0e7c7b",
  fratura: "#e8590c",
  implante: "#8b96a5",
  implanteEscuro: "#4b5563",
  semInfo: "#94a3b8",
  naoIrrompido: "#7c6fa8",
  proteseBase: "#e895a1",
  proteseBaseBorda: "#c56676",
  proteseDente: "#f8f5ee",
  selecao: "#1f96de",
} as const;

export const COR_RESTAURACAO: Record<MaterialRestauracao, string> = {
  amalgama: "#5f6b7a",
  resina: "#2f74d0",
  ionomero: "#12a28a",
  ouro: "#d9a520",
  outro: "#8b5cf6",
};

export interface CorProtese {
  claro: string;
  escuro: string;
  borda: string;
}

/** Coroa sem material marcada sai dourada. */
export function corProtese(m: MaterialProtese | undefined): CorProtese {
  switch (m) {
    case "metaloceramica":
      return { claro: "#f6f8fb", escuro: "#dde3ea", borda: "#6b7686" };
    case "ceramica":
      return { claro: "#fbf9ff", escuro: "#e7e1f3", borda: "#8a7bb8" };
    case "metalica":
      return { claro: "#d3d9e0", escuro: "#9aa5b2", borda: "#566170" };
    case "resina":
      return { claro: "#f6e7c9", escuro: "#e7cf9f", borda: "#ad8646" };
    case "outro":
      return { claro: "#f1e4fb", escuro: "#dcc4f0", borda: "#8e5cc4" };
    default:
      return { claro: "#f7d77c", escuro: "#d9a52c", borda: "#9a7212" };
  }
}

export type Simbolo =
  | { tipo: "face"; cor: string }
  | { tipo: "carie" }
  | { tipo: "coroa"; material?: MaterialProtese }
  | { tipo: "pontico"; material?: MaterialProtese }
  | { tipo: "implante" }
  | { tipo: "endodontia" }
  | { tipo: "fratura" }
  | { tipo: "ausente_am" }
  | { tipo: "ausente_pm" }
  | { tipo: "nao_irrompido" }
  | { tipo: "sem_informacao" }
  | { tipo: "protese_removivel" };

export interface ItemLegenda {
  chave: string;
  rotulo: string;
  simbolo: Simbolo;
}

/** Só o que aparece no odontograma, na ordem do texto do laudo. */
export function itensDaLegenda(doc: SicroOdontoDoc): ItemLegenda[] {
  const boca = dentesNaBoca(doc);
  const regs = boca.map((n) => doc.dentes[String(n)]).filter((r) => !!r);
  const tem = (e: string) => regs.some((r) => r.estados.includes(e as never));
  const itens: ItemLegenda[] = [];
  if (tem("ausente_am")) itens.push({ chave: "am", rotulo: "Ausente ante mortem", simbolo: { tipo: "ausente_am" } });
  if (tem("ausente_pm")) itens.push({ chave: "pm", rotulo: "Ausente post mortem", simbolo: { tipo: "ausente_pm" } });
  if (tem("nao_irrompido")) itens.push({ chave: "ni", rotulo: "Não irrompido", simbolo: { tipo: "nao_irrompido" } });
  if (tem("protese_removivel")) itens.push({ chave: "pr", rotulo: "Prótese removível", simbolo: { tipo: "protese_removivel" } });
  for (const e of ["pontico", "coroa"] as const) {
    const mats = new Set(regs.filter((r) => r.estados.includes(e)).map((r) => r.material));
    for (const m of mats) {
      const nome = e === "coroa" ? "Coroa" : "Pôntico";
      itens.push({ chave: `${e}-${m ?? ""}`, rotulo: m ? `${nome} · ${NOME_MATERIAL_PROTESE[m]}` : nome, simbolo: { tipo: e, material: m } });
    }
  }
  if (tem("implante")) itens.push({ chave: "impl", rotulo: "Implante", simbolo: { tipo: "implante" } });
  if (tem("endodontia")) itens.push({ chave: "endo", rotulo: "Tratamento endodôntico", simbolo: { tipo: "endodontia" } });
  if (tem("fratura")) itens.push({ chave: "frat", rotulo: "Fratura", simbolo: { tipo: "fratura" } });
  const mats = new Set<MaterialRestauracao>();
  let carie = false;
  for (const r of regs) {
    for (const m of Object.values(r.faces)) {
      if (m?.restauracao) mats.add(m.restauracao);
      if (m?.carie) carie = true;
    }
  }
  for (const m of ["amalgama", "resina", "ionomero", "ouro", "outro"] as const) {
    if (mats.has(m)) itens.push({ chave: `rest-${m}`, rotulo: `Restauração · ${NOME_MATERIAL_RESTAURACAO[m]}`, simbolo: { tipo: "face", cor: COR_RESTAURACAO[m] } });
  }
  if (carie) itens.push({ chave: "carie", rotulo: "Cárie", simbolo: { tipo: "carie" } });
  if (tem("sem_informacao")) itens.push({ chave: "si", rotulo: "Sem informação", simbolo: { tipo: "sem_informacao" } });
  return itens;
}
