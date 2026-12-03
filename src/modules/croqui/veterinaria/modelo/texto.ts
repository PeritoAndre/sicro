/** Texto do laudo, grau do PPBEA e legenda da figura. O LUPA tem o porte em Rust: mudança aqui vai para lá. */

import { NOME_ESPECIE_LAUDO, vistasDe, type Especie } from "./catalogo";
import { ECC5, ECC9, GRUPOS_PPBEA, nomeTipo, type MarcaVet, type SicroVetDoc } from "./schema";

export type Grau = "muito_baixo" | "baixo" | "regular" | "alto" | "muito_alto";
export const NOME_GRAU: Record<Grau, string> = { muito_baixo: "Muito baixo", baixo: "Baixo", regular: "Regular", alto: "Alto", muito_alto: "Muito alto" };

/** Muito baixo e baixo: compatível com sofrimento (POP 1.02, item 6.11). */
export const comSofrimento = (g: Grau): boolean => g === "muito_baixo" || g === "baixo";

/**
 * Regra de Hammerschmidt & Molento (2014): agressão ou 3+ grupos inadequados = muito baixo; 1+ inadequado =
 * baixo; 2+ regulares = regular; 1 regular = alto; todos adequados = muito alto. Sem os quatro grupos, null.
 */
export function grauPpbea(doc: SicroVetDoc): Grau | null {
  if (doc.ppbea.agressao) return "muito_baixo";
  const v = GRUPOS_PPBEA.map((g) => doc.ppbea[g.id]);
  if (v.some((x) => x === null)) return null;
  const i = v.filter((x) => x === "inadequado").length;
  const r = v.filter((x) => x === "regular").length;
  if (i >= 3) return "muito_baixo";
  if (i >= 1) return "baixo";
  if (r >= 2) return "regular";
  if (r === 1) return "alto";
  return "muito_alto";
}

export function fraseDoGrau(g: Grau): string {
  return comSofrimento(g) ? "compatível com sofrimento animal" : "não indica sofrimento por este protocolo";
}

export function nomeEcc(doc: SicroVetDoc): string | null {
  const v = doc.ecc.valor;
  if (v == null) return null;
  return (doc.ecc.escala === 9 ? ECC9 : ECC5)[v - 1] ?? null;
}

function fonteEcc(e: Especie, escala: 5 | 9): string {
  if (escala === 5) return "escala do POP 1.02, Anexo 3 (1–5)";
  if (e === "equino") return "escala de Henneke (1–9)";
  if (e === "bovino") return "escala de 1 a 9";
  return "escala WSAVA (1–9)";
}

/** Palavras femininas que abrem nome de região (o resto: "a" final é feminino). */
const FEMININAS = ["região", "cernelha", "genitália", "cauda", "giba", "barbela", "garupa", "orelha", "face", "narina", "pálpebra", "unha", "mama", "glândula", "coxa", "perna", "mão"];
const MASCULINAS = ["dia", "sistema"];

export function artigo(nome: string): "no" | "na" {
  const p = (nome.split(" ")[0] ?? "").toLowerCase();
  if (MASCULINAS.includes(p)) return "no";
  return FEMININAS.includes(p) || p.endsWith("a") ? "na" : "no";
}

export const minuscula = (n: string): string => n.charAt(0).toLowerCase() + n.slice(1);

/** Ordem topográfica: cabeça, pescoço, tórax, dorso, abdome, garupa, cauda, membros torácicos e pélvicos. */
const ORDEM: readonly [RegExp, number][] = [
  [/frontal|nasal|orbit|auricular|maxilar|mandib|chifre|cornual|bucal|labi|narin|olho|nuca|temporal|zigom|mentual|focinho|cabeça/, 0],
  [/cervical|barbela/, 1],
  [/escapular|axilar|tórax|esternal|cernelha|giba/, 2],
  [/dorso|lombar/, 3],
  [/abdome|inguinal|úbere|prepúcio|umbilical/, 4],
  [/garupa|sacral|perineal|genit|anal/, 5],
  [/cauda/, 6],
  [/torácico/, 7],
  [/pélvico/, 8],
];

export function ordemTopografica(nome: string): number {
  const s = nome.toLowerCase();
  for (const [re, i] of ORDEM) if (re.test(s)) return i;
  return 9;
}

/** Marcas com o número (1…) em ordem topográfica; empate fica pela ordem de marcação. */
export function emOrdem(doc: SicroVetDoc): (MarcaVet & { n: number })[] {
  return doc.marcas.map((m, i) => ({ ...m, n: i + 1 })).sort((a, b) => ordemTopografica(a.nome) - ordemTopografica(b.nome) || a.n - b.n);
}

/** "escoriação na região cervical lateral esquerda, medindo 3 cm, com crostas (marca 1)". */
export function descreverMarca(m: MarcaVet, n: number): string {
  let t = `${minuscula(nomeTipo(m.tipo))} ${artigo(m.nome)} ${minuscula(m.nome)}`;
  if (m.medida) t += `, medindo ${m.medida}`;
  if (m.obs) t += `, ${m.obs}`;
  return `${t} (marca ${n})`;
}

/** Texto do exame para o laudo, em parágrafos. */
export function paragrafos(doc: SicroVetDoc): string[] {
  const par: string[] = [];
  const e = doc.especie;
  const ecc = nomeEcc(doc);
  par.push(
    ecc
      ? `Ao exame, tratava-se de um ${NOME_ESPECIE_LAUDO[e]}, com escore de condição corporal ${doc.ecc.valor}/${doc.ecc.escala} (${ecc}), segundo a ${fonteEcc(e, doc.ecc.escala)}.`
      : `Ao exame, tratava-se de um ${NOME_ESPECIE_LAUDO[e]}.`,
  );
  if (doc.marcas.length) {
    const itens = emOrdem(doc).map((m) => descreverMarca(m, m.n));
    par.push(`Ao exame externo, em ordem topográfica, observaram-se: ${itens.join("; ")}, conforme croqui em anexo.`);
  } else par.push("Ao exame externo, não foram observadas lesões.");
  const g = grauPpbea(doc);
  if (g) {
    const agr = doc.ppbea.agressao ? ", em razão de agressão física intencional evidente," : ",";
    par.push(
      `Pela aplicação do Protocolo Pericial de Bem-Estar Animal (PPBEA), o grau de bem-estar foi classificado como ${NOME_GRAU[g].toLowerCase()}${agr} ${
        comSofrimento(g) ? "compatível com sofrimento animal" : "não compatível com sofrimento animal por este protocolo"
      } (POP 1.02, item 6.11).`,
    );
  }
  return par;
}

export function descreverVeterinario(doc: SicroVetDoc): string {
  return paragrafos(doc).join("\n\n");
}

/** Linha da legenda da figura: "1. Escoriação – Tórax lateral esquerdo (3 cm)". */
export function linhaDaLegenda(m: MarcaVet, n: number): string {
  const extra = [m.medida, m.obs].filter(Boolean).join("; ");
  return `${n}. ${nomeTipo(m.tipo)} – ${m.nome}${extra ? ` (${extra})` : ""}`;
}

/** Vistas que vão na figura, na ordem do catálogo. */
export function vistasDaFigura(doc: SicroVetDoc): string[] {
  if (doc.exportar === "atual") return [doc.vista];
  const com = new Set(doc.marcas.filter((m) => m.especie === doc.especie).map((m) => m.vista));
  const ids = vistasDe(doc.especie).map((v) => v.id).filter((v) => com.has(v));
  return ids.length ? ids : [doc.vista];
}
