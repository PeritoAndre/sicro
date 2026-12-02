/**
 * Marcações do odontograma: funções puras (doc entra, doc novo sai).
 * Regra única de conflito: a marcação nova vence e apaga as incompatíveis.
 */

import { deciduoDa, ehDeciduo, exigirFdi, posicaoDe, unidade, FACES, type Face } from "./fdi";
import {
  ESTADOS,
  MATERIAIS_PROTESE,
  MATERIAIS_RESTAURACAO,
  MISTA_PADRAO,
  estaNaBoca,
  registroVazio,
  type Denticao,
  type EstadoDente,
  type MarcaDeFace,
  type MaterialProtese,
  type MaterialRestauracao,
  type RegistroDente,
  type SicroOdontoDoc,
} from "./schema";

/** O dente não existe na boca: apaga todo o resto, inclusive as faces. */
const EXCLUSIVOS: readonly EstadoDente[] = ["ausente_am", "ausente_pm", "nao_irrompido", "sem_informacao"];
/** Algo artificial no lugar do dente: um por vez, sem faces nem canal. */
const SUBSTITUTOS: readonly EstadoDente[] = ["pontico", "implante", "protese_removivel"];

/** Pode conviver no mesmo dente? (simétrica) */
export function compativeis(a: EstadoDente, b: EstadoDente): boolean {
  if (a === b) return true;
  if (EXCLUSIVOS.includes(a) || EXCLUSIVOS.includes(b)) return false;
  const sa = SUBSTITUTOS.includes(a);
  const sb = SUBSTITUTOS.includes(b);
  if (sa && sb) return false;
  if (!sa && !sb) return true; // coroa, endodontia e fratura convivem
  const sub = sa ? a : b;
  const outro = sa ? b : a;
  if (outro === "fratura") return true;
  if (outro === "coroa") return sub === "implante"; // coroa sobre implante
  return false; // endodontia não cabe em dente artificial
}

/** Estados que deixam marcar restauração e cárie nas faces. */
export const aceitaFaces = (estados: readonly EstadoDente[]): boolean =>
  !estados.some((e) => EXCLUSIVOS.includes(e) || SUBSTITUTOS.includes(e));

const temMaterial = (estados: readonly EstadoDente[]) => estados.includes("coroa") || estados.includes("pontico");

function registro(doc: SicroOdontoDoc, fdi: number): RegistroDente {
  const r = doc.dentes[String(fdi)];
  return r ? { ...r, estados: [...r.estados], faces: { ...r.faces } } : { estados: [], faces: {} };
}

function gravar(doc: SicroOdontoDoc, fdi: number, r: RegistroDente): SicroOdontoDoc {
  const dentes = { ...doc.dentes };
  if (!temMaterial(r.estados)) delete r.material;
  if (registroVazio(r)) delete dentes[String(fdi)];
  else dentes[String(fdi)] = r;
  return { ...doc, dentes };
}

/**
 * Põe o dente na boca: decíduo numa dentição permanente vira mista (e o contrário);
 * na mista, troca só aquela posição.
 */
export function colocarNaBoca(doc: SicroOdontoDoc, fdi: number): SicroOdontoDoc {
  const n = exigirFdi(fdi);
  if (estaNaBoca(doc, n)) return doc;
  const pos = posicaoDe(n);
  let deciduos: number[];
  if (doc.denticao === "decidua") {
    // Todos decíduos menos esta posição (permanente nascido antes do tempo, ou molar 6–8).
    deciduos = [11, 12, 13, 14, 15, 21, 22, 23, 24, 25, 31, 32, 33, 34, 35, 41, 42, 43, 44, 45].filter((p) => p !== pos);
  } else {
    const base = doc.denticao === "mista" ? doc.deciduos : [];
    deciduos = ehDeciduo(n) ? [...base, pos] : base.filter((p) => p !== pos);
  }
  return { ...doc, denticao: "mista", deciduos: [...new Set(deciduos)].sort((a, b) => a - b) };
}

/** Alterna permanente ↔ decíduo na posição (só x1–x5). */
export function alternarDeciduo(doc: SicroOdontoDoc, fdiOuPosicao: number): SicroOdontoDoc {
  const pos = posicaoDe(exigirFdi(fdiOuPosicao));
  const dec = deciduoDa(pos);
  if (dec == null) return doc;
  return colocarNaBoca(doc, estaNaBoca(doc, dec) ? pos : dec);
}

/** Troca a dentição inteira; a mista começa no padrão de ~8 anos. Os registros ficam guardados. */
export function trocarDenticao(doc: SicroOdontoDoc, d: Denticao): SicroOdontoDoc {
  if (doc.denticao === d) return doc;
  return { ...doc, denticao: d, deciduos: d === "mista" ? [...MISTA_PADRAO] : [] };
}

/**
 * Marca o estado geral do dente (idempotente). "higido" limpa estados e faces, mantendo a observação.
 * Estados incompatíveis saem (ausente apaga o resto). Põe o dente na boca se preciso.
 * `material` vale para coroa e pôntico.
 */
export function marcarDente(
  doc: SicroOdontoDoc,
  fdi: number,
  estado: EstadoDente | "higido",
  opcoes: { material?: MaterialProtese } = {},
): SicroOdontoDoc {
  const n = exigirFdi(fdi);
  if (estado !== "higido" && !ESTADOS.includes(estado)) throw new Error(`Estado desconhecido: ${String(estado)}.`);
  if (opcoes.material != null && !MATERIAIS_PROTESE.includes(opcoes.material)) throw new Error(`Material de prótese desconhecido: ${String(opcoes.material)}.`);
  const d = colocarNaBoca(doc, n);
  const r = registro(d, n);
  if (estado === "higido") return gravar(d, n, { estados: [], faces: {}, obs: r.obs });
  r.estados = [...r.estados.filter((e) => compativeis(e, estado)), estado].filter((e, i, a) => a.indexOf(e) === i);
  r.estados.sort((a, b) => ESTADOS.indexOf(a) - ESTADOS.indexOf(b));
  if (!aceitaFaces(r.estados)) r.faces = {};
  if ((estado === "coroa" || estado === "pontico") && opcoes.material) r.material = opcoes.material;
  return gravar(d, n, r);
}

/** Tira um estado do dente. */
export function desmarcarDente(doc: SicroOdontoDoc, fdi: number, estado: EstadoDente): SicroOdontoDoc {
  const n = exigirFdi(fdi);
  const r = registro(doc, n);
  if (!r.estados.includes(estado)) return doc;
  r.estados = r.estados.filter((e) => e !== estado);
  return gravar(doc, n, r);
}

/** Clique do pincel: marca, ou desmarca se já estava (com o mesmo material). */
export function alternarDente(
  doc: SicroOdontoDoc,
  fdi: number,
  estado: EstadoDente | "higido",
  opcoes: { material?: MaterialProtese } = {},
): SicroOdontoDoc {
  const r = doc.dentes[String(fdi)];
  if (estado !== "higido" && estaNaBoca(doc, fdi) && r?.estados.includes(estado)) {
    const mesmoMaterial = !opcoes.material || !temMaterial([estado]) || r.material === opcoes.material;
    if (mesmoMaterial) return desmarcarDente(doc, fdi, estado);
  }
  return marcarDente(doc, fdi, estado, opcoes);
}

export type MarcaFace =
  | { tipo: "restauracao"; material?: MaterialRestauracao }
  | { tipo: "carie" }
  | { tipo: "sem_carie" }
  | { tipo: "sem_restauracao" }
  | { tipo: "higida" };

/**
 * Marca uma face (idempotente). Restauração e cárie convivem (cárie secundária).
 * Material padrão da restauração: amálgama. Se o dente estava ausente ou artificial, esse estado sai.
 */
export function marcarFace(doc: SicroOdontoDoc, fdi: number, face: Face, marca: MarcaFace): SicroOdontoDoc {
  const n = exigirFdi(fdi);
  if (!FACES.includes(face)) throw new Error(`Face desconhecida: ${String(face)} (use O, M, D, V ou L).`);
  if (marca.tipo === "restauracao" && marca.material != null && !MATERIAIS_RESTAURACAO.includes(marca.material)) {
    throw new Error(`Material de restauração desconhecido: ${String(marca.material)}.`);
  }
  const d = colocarNaBoca(doc, n);
  const r = registro(d, n);
  const atual: MarcaDeFace = { ...(r.faces[face] ?? {}) };
  switch (marca.tipo) {
    case "restauracao":
      atual.restauracao = marca.material ?? "amalgama";
      break;
    case "carie":
      atual.carie = true;
      break;
    case "sem_carie":
      delete atual.carie;
      break;
    case "sem_restauracao":
      delete atual.restauracao;
      break;
    case "higida":
      delete atual.carie;
      delete atual.restauracao;
      break;
    default:
      throw new Error(`Marca de face desconhecida: ${String((marca as { tipo: unknown }).tipo)}.`);
  }
  const marcando = marca.tipo === "restauracao" || marca.tipo === "carie";
  if (marcando && !aceitaFaces(r.estados)) r.estados = r.estados.filter((e) => !EXCLUSIVOS.includes(e) && !SUBSTITUTOS.includes(e));
  if (atual.restauracao || atual.carie) r.faces[face] = atual;
  else delete r.faces[face];
  return gravar(d, n, r);
}

/** Clique do pincel na face: marca, ou tira se já estava igual. */
export function alternarFace(
  doc: SicroOdontoDoc,
  fdi: number,
  face: Face,
  marca: { tipo: "restauracao"; material: MaterialRestauracao } | { tipo: "carie" },
): SicroOdontoDoc {
  const atual = estaNaBoca(doc, fdi) ? doc.dentes[String(fdi)]?.faces[face] : undefined;
  if (marca.tipo === "carie" && atual?.carie) return marcarFace(doc, fdi, face, { tipo: "sem_carie" });
  if (marca.tipo === "restauracao" && atual?.restauracao === marca.material) return marcarFace(doc, fdi, face, { tipo: "sem_restauracao" });
  return marcarFace(doc, fdi, face, marca);
}

/** Observação livre do dente ("" apaga). */
export function anotarDente(doc: SicroOdontoDoc, fdi: number, obs: string): SicroOdontoDoc {
  const n = exigirFdi(fdi);
  const r = registro(doc, n);
  if (obs.trim()) r.obs = obs;
  else delete r.obs;
  return gravar(doc, n, r);
}

/** Material da coroa ou do pôntico já marcado. */
export function definirMaterialProtese(doc: SicroOdontoDoc, fdi: number, material: MaterialProtese | null): SicroOdontoDoc {
  const n = exigirFdi(fdi);
  const r = registro(doc, n);
  if (!temMaterial(r.estados)) return doc;
  if (material) r.material = material;
  else delete r.material;
  return gravar(doc, n, r);
}

/** Dente que fica ao lado na arcada (para as setas do teclado); null nas pontas. */
export function vizinhoNaTela(ordem: readonly number[], fdi: number, passo: -1 | 1): number | null {
  const i = ordem.indexOf(fdi);
  if (i < 0) return null;
  const j = i + passo;
  return j >= 0 && j < ordem.length ? ordem[j] : null;
}

/** Unidade 1–5 da posição tem decíduo correspondente. */
export const temDeciduo = (fdi: number): boolean => unidade(posicaoDe(fdi)) <= 5;
