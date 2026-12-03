/** Mudanças no documento: funções puras, que devolvem um documento novo. Erros em português. */

import { ladoDoNome, regiao as regiaoDoCatalogo, vista as vistaDoCatalogo, vistasDe, vistaPadrao, NOME_ESPECIE, type Especie } from "./catalogo";
import {
  GRUPOS_PPBEA,
  MARCAS_MAX,
  MEDIDA_MAX,
  OBS_MAX,
  OUTRO_MAX,
  TIPOS,
  type GrupoPpbea,
  type MarcaVet,
  type NivelPpbea,
  type SicroVetDoc,
  type TipoAchado,
} from "./schema";

export interface NovaMarca {
  vista: string;
  regiao: string;
  tipo: TipoAchado;
  /** Nome do achado quando o tipo é "outro". */
  outro?: string;
  /** Sem coordenada, a marca vai para o centro da região. */
  x?: number;
  y?: number;
  obs?: string;
  medida?: string;
}

const limpo = (t: string | undefined, max: number) => (t ?? "").trim().slice(0, max);

/** Acrescenta um achado (a marca ganha o número seguinte). */
export function marcar(doc: SicroVetDoc, m: NovaMarca): SicroVetDoc {
  const v = vistaDoCatalogo(doc.especie, m.vista);
  if (!v) throw new Error(`Vista "${m.vista}" não existe para ${NOME_ESPECIE[doc.especie].toLowerCase()}. Vistas: ${vistasDe(doc.especie).map((x) => x.id).join(", ")}.`);
  const r = regiaoDoCatalogo(doc.especie, m.vista, m.regiao);
  if (!r) throw new Error(`Região "${m.regiao}" não existe na vista ${m.vista}.`);
  if (!TIPOS.includes(m.tipo)) throw new Error(`Tipo de achado "${m.tipo}" desconhecido. Tipos: ${TIPOS.join(", ")}.`);
  if (doc.marcas.length >= MARCAS_MAX) throw new Error(`Limite de ${MARCAS_MAX} marcas.`);
  const comPonto = typeof m.x === "number" && typeof m.y === "number" && Number.isFinite(m.x) && Number.isFinite(m.y);
  const nova: MarcaVet = {
    especie: doc.especie,
    vista: v.id,
    regiao: r.id,
    nome: r.nome,
    lado: ladoDoNome(r.nome),
    tipo: m.tipo,
    x: comPonto ? m.x! : r.centro[0],
    y: comPonto ? m.y! : r.centro[1],
  };
  const outro = m.tipo === "outro" ? limpo(m.outro, OUTRO_MAX) : "";
  const obs = limpo(m.obs, OBS_MAX);
  const medida = limpo(m.medida, MEDIDA_MAX);
  if (outro) nova.outro = outro;
  if (obs) nova.obs = obs;
  if (medida) nova.medida = medida;
  return { ...doc, marcas: [...doc.marcas, nova] };
}

function indice(doc: SicroVetDoc, n: number): number {
  const i = n - 1;
  if (!Number.isInteger(n) || i < 0 || i >= doc.marcas.length) throw new Error(`Não há marca ${n} (o croqui tem ${doc.marcas.length}).`);
  return i;
}

/** Apaga a marca n (1…); as seguintes descem um número. */
export function apagarMarca(doc: SicroVetDoc, n: number): SicroVetDoc {
  const i = indice(doc, n);
  return { ...doc, marcas: doc.marcas.filter((_, j) => j !== i) };
}

/** Troca tipo, nome do outro achado, observação ou medida da marca n (texto vazio apaga o campo). */
export function editarMarca(doc: SicroVetDoc, n: number, c: { tipo?: TipoAchado; outro?: string; obs?: string; medida?: string }): SicroVetDoc {
  const i = indice(doc, n);
  if (c.tipo !== undefined && !TIPOS.includes(c.tipo)) throw new Error(`Tipo de achado "${c.tipo}" desconhecido.`);
  const m: MarcaVet = { ...doc.marcas[i]! };
  if (c.tipo !== undefined) m.tipo = c.tipo;
  for (const [k, max] of [["outro", OUTRO_MAX], ["obs", OBS_MAX], ["medida", MEDIDA_MAX]] as const) {
    if (c[k] === undefined) continue;
    const t = limpo(c[k], max);
    if (t) m[k] = t;
    else delete m[k];
  }
  if (m.tipo !== "outro") delete m.outro;
  return { ...doc, marcas: doc.marcas.map((x, j) => (j === i ? m : x)) };
}

/** Arrasta a marca n para outro ponto da mesma região. */
export function moverMarca(doc: SicroVetDoc, n: number, x: number, y: number): SicroVetDoc {
  const i = indice(doc, n);
  return { ...doc, marcas: doc.marcas.map((m, j) => (j === i ? { ...m, x, y } : m)) };
}

export function limparMarcas(doc: SicroVetDoc): SicroVetDoc {
  return doc.marcas.length ? { ...doc, marcas: [] } : doc;
}

/** Escore 1–5 do POP 1.02, Anexo 3; null = não avaliado. */
export function definirEcc(doc: SicroVetDoc, valor: number | null): SicroVetDoc {
  if (valor !== null && (!Number.isInteger(valor) || valor < 1 || valor > 5)) throw new Error("Escore corporal de 1 a 5 (POP 1.02, Anexo 3).");
  return { ...doc, ecc: { escala: 5, valor } };
}

export function definirPpbea(doc: SicroVetDoc, grupo: GrupoPpbea, n: NivelPpbea | null): SicroVetDoc {
  if (!GRUPOS_PPBEA.some((g) => g.id === grupo)) throw new Error(`Grupo do PPBEA "${grupo}" desconhecido.`);
  return { ...doc, ppbea: { ...doc.ppbea, [grupo]: n } };
}

export function definirAgressao(doc: SicroVetDoc, sim: boolean): SicroVetDoc {
  return { ...doc, ppbea: { ...doc.ppbea, agressao: sim } };
}

/** Só sem marcas (a espécie das marcas não muda depois). */
export function trocarEspecie(doc: SicroVetDoc, e: Especie): SicroVetDoc {
  if (e === doc.especie) return doc;
  if (doc.marcas.length) throw new Error("Apague as marcas antes de trocar a espécie.");
  return { ...doc, especie: e, vista: vistaPadrao(e) };
}
