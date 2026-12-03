/** Mudanças no documento: funções puras, que devolvem um documento novo. Erros em português. */

import {
  achadoNecropsia,
  arrasta,
  contorna,
  escalaDaVista,
  familiaDaVista,
  fatorDoMinimo,
  prancha as pranchaDoCatalogo,
  regiao as regiaoDoCatalogo,
  regiaoEm,
  tipoNaVista,
  tiposDa,
  todasAsVistas,
  vista as vistaDoCatalogo,
  type Familia,
} from "./catalogo";
import { regioesDasPontas } from "./geometria";
import { opcoesDe, padrao, type Valor } from "./parametros";
import { MARCAS_MAX, MEDIDA_MAX, OBS_MAX, type MarcaML, type SicroMedicinaDoc } from "./schema";

/** Parâmetros de tamanho: vêm das medidas (cm), não das opções. */
export const TAMANHOS = new Set(["d", "comp", "larg", "rx", "ry", "alt", "espac", "raio_tat"]);
export const ORIENTACOES: Record<string, number> = { transversal: 0, longitudinal: 90, obliqua: 45 };

export interface NovaMarca {
  regiao: string;
  tipo: string;
  /** Sem vista: a da prancha aberta da família, senão a primeira do catálogo que tem a região. */
  vista?: string;
  /** Sem coordenada, o centro da região. */
  x?: number;
  y?: number;
  /** Graus (0 = eixo x da imagem) ou transversal, longitudinal, obliqua. */
  orientacao?: number | string;
  /** cm: vão para o texto e dimensionam o desenho. */
  medidas?: { a?: number | null; b?: number | null };
  /** cm do traço quando a medida é outra (sulco: a medida é a largura). */
  comprimento?: number;
  /** tatuagem, esfumacamento, encostado, cauda, pontes, crosta, gumes, grau, n, cor, mecanismo, obliq, irreg, curv, estrias;
   *  necropsia: desvio, frag, bisel, coagulos, deformado, irreg. */
  opcoes?: Record<string, Valor>;
  /** Necropsia: medida em texto (livre, além das medidas). */
  medida?: string;
  obs?: string;
}

const limpo = (t: string | undefined, max: number) => (t ?? "").trim().slice(0, max);

function familiaDoTipo(tipo: string, modo: Familia): Familia {
  const ext = tiposDa("externo").includes(tipo);
  const nec = tiposDa("necropsia").includes(tipo);
  if (ext && !nec) return "externo";
  if (nec && !ext) return "necropsia";
  return modo;
}

/** A vista pedida ou, na família do tipo, a da prancha aberta que tem a região e depois o catálogo. */
export function vistaDaRegiao(doc: SicroMedicinaDoc, regiaoId: string, tipo: string, pedida?: string): string {
  if (pedida) {
    if (!vistaDoCatalogo(pedida)) throw new Error(`Vista "${pedida}" não existe (guia_croqui_medicina_legal lista as vistas).`);
    return pedida;
  }
  const f = familiaDoTipo(tipo, doc.modo);
  const abertas = pranchaDoCatalogo(doc.pranchas[f])?.vistas ?? [];
  const ordem = [...abertas, ...todasAsVistas().filter((v) => v.familia === f).map((v) => v.id)];
  const v = ordem.find((id) => regiaoDoCatalogo(id, regiaoId));
  if (!v) throw new Error(`Região "${regiaoId}" não existe nas pranchas de ${f === "externo" ? "local de crime" : "necropsia"} (guia_croqui_medicina_legal lista as regiões).`);
  return v;
}

function rotacao(o: number | string | undefined, padraoRot: number): number {
  if (o === undefined || o === null) return padraoRot;
  if (typeof o === "number") {
    if (!Number.isFinite(o)) throw new Error("orientacao: número de graus ou transversal, longitudinal, obliqua.");
    return o;
  }
  const r = ORIENTACOES[o];
  if (r === undefined) throw new Error(`orientacao "${o}": graus ou transversal, longitudinal, obliqua.`);
  return r;
}

function validarOpcoes(tipo: string, vistaId: string, op: Record<string, Valor> | undefined): Record<string, Valor> {
  const out: Record<string, Valor> = {};
  if (!op) return out;
  const base = padrao(tipo, vistaId);
  for (const [k, v] of Object.entries(op)) {
    if (TAMANHOS.has(k) || !(k in base)) {
      const aceitas = Object.keys(base).filter((x) => !TAMANHOS.has(x));
      throw new Error(`Opção "${k}" não vale para ${tipo}${aceitas.length ? ` (aceita: ${aceitas.join(", ")})` : " (sem opções)"}.`);
    }
    const ops = opcoesDe(tipo, k, vistaId);
    if (ops) {
      if (!ops.includes(v)) throw new Error(`Opção ${k}: ${ops.join(", ")}.`);
    } else if (typeof v !== typeof base[k] || (typeof v === "number" && !Number.isFinite(v))) {
      throw new Error(`Opção ${k}: ${typeof base[k] === "boolean" ? "true ou false" : "número"}.`);
    }
    out[k] = v;
  }
  return out;
}

/** Medida em cm → parâmetro do desenho (com o mínimo legível). */
function dimensionar(m: MarcaML): void {
  const t = tipoNaVista(m.vista, m.tipo);
  if (!t) return;
  const k = escalaDaVista(m.vista);
  const km = fatorDoMinimo(m.vista);
  let mudou = false;
  for (const [chave, , param, fator] of t.med) {
    const val = m.med[chave as "a" | "b"];
    if (val === undefined || !param) continue;
    m.p[param] = Math.max(val * (fator ?? 1) * k, (t.min[param] ?? 0) * km);
    mudou = true;
  }
  if (mudou && m.pts) delete m.pts;
  if (m.tipo === "faf_entrada") m.p.raio_tat = (m.p.d as number) * 3.4;
}

function medidas(m: MarcaML, md: { a?: number | null; b?: number | null } | undefined): void {
  if (!md) return;
  for (const k of ["a", "b"] as const) {
    const v = md[k];
    if (v === undefined) continue;
    if (v === null) delete m.med[k];
    else if (typeof v !== "number" || !Number.isFinite(v) || v < 0) throw new Error(`medidas.${k}: número em cm (≥ 0).`);
    else m.med[k] = v;
  }
}

/** Região do ponto (fica a anterior se o ponto sair do corpo) e as das pontas nas arrastadas. */
export function reavaliarRegiao(m: MarcaML): MarcaML {
  const r = regiaoEm(m.vista, m.x, m.y);
  const n: MarcaML = { ...m, regiao: r ? r.id : m.regiao };
  if (arrasta(m.vista, m.tipo)) [n.reg_ini, n.reg_fim] = regioesDasPontas(n);
  else {
    delete n.reg_ini;
    delete n.reg_fim;
  }
  return n;
}

/** Acrescenta uma marca (a nova ganha o número seguinte). */
export function marcar(doc: SicroMedicinaDoc, nm: NovaMarca): SicroMedicinaDoc {
  const vid = vistaDaRegiao(doc, nm.regiao, nm.tipo, nm.vista);
  const v = vistaDoCatalogo(vid)!;
  const r = regiaoDoCatalogo(vid, nm.regiao);
  if (!r) throw new Error(`Região "${nm.regiao}" não existe na vista ${vid}.`);
  const f = v.familia;
  if (!tiposDa(f).includes(nm.tipo)) {
    throw new Error(`Tipo "${nm.tipo}" não existe em ${f === "externo" ? "local de crime" : "necropsia"}. Tipos: ${tiposDa(f).join(", ")}.`);
  }
  if (doc.marcas.length >= MARCAS_MAX) throw new Error(`Limite de ${MARCAS_MAX} marcas.`);
  const comPonto = typeof nm.x === "number" && typeof nm.y === "number" && Number.isFinite(nm.x) && Number.isFinite(nm.y);
  if (comPonto && (nm.x! < 0 || nm.y! < 0 || nm.x! > v.largura || nm.y! > v.altura)) throw new Error(`Ponto fora da vista ${vid} (${v.largura} × ${v.altura}).`);
  const m: MarcaML = {
    vista: vid,
    tipo: nm.tipo,
    x: comPonto ? nm.x! : r.centro[0],
    y: comPonto ? nm.y! : r.centro[1],
    rot: 0,
    p: {},
    med: {},
    regiao: r.id,
    seed: 1000 + 37 * (doc.marcas.length + 1),
  };
  const t = tipoNaVista(vid, nm.tipo)!;
  m.rot = rotacao(nm.orientacao, t.rot);
  m.p = { ...padrao(nm.tipo, vid), ...validarOpcoes(nm.tipo, vid, nm.opcoes) };
  medidas(m, nm.medidas);
  dimensionar(m);
  if (nm.comprimento !== undefined) {
    if (!("comp" in m.p)) throw new Error(`comprimento não vale para ${nm.tipo}.`);
    if (typeof nm.comprimento !== "number" || !Number.isFinite(nm.comprimento) || nm.comprimento <= 0) throw new Error("comprimento: número em cm.");
    m.p.comp = Math.max(nm.comprimento * escalaDaVista(vid), (t.min.comp ?? 0) * fatorDoMinimo(vid));
  }
  if (arrasta(vid, nm.tipo)) [m.reg_ini, m.reg_fim] = regioesDasPontas(m);
  if (f === "necropsia") {
    const md = limpo(nm.medida, MEDIDA_MAX);
    if (md) m.medida = md;
  }
  const obs = limpo(nm.obs, OBS_MAX);
  if (obs) m.obs = obs;
  return { ...doc, marcas: [...doc.marcas, m] };
}

/** Marca pronta (o editor desenha e já traz x, y, p…); valida a vista e o tipo. */
export function adicionarMarca(doc: SicroMedicinaDoc, m: MarcaML): SicroMedicinaDoc {
  const f = familiaDaVista(m.vista);
  if (!f) throw new Error(`Vista "${m.vista}" não existe.`);
  if (!tiposDa(f).includes(m.tipo)) throw new Error(`Tipo "${m.tipo}" não existe nesta prancha.`);
  if (doc.marcas.length >= MARCAS_MAX) throw new Error(`Limite de ${MARCAS_MAX} marcas.`);
  return { ...doc, marcas: [...doc.marcas, m] };
}

function indice(doc: SicroMedicinaDoc, n: number): number {
  const i = n - 1;
  if (!Number.isInteger(n) || i < 0 || i >= doc.marcas.length) throw new Error(`Não há marca ${n} (o croqui tem ${doc.marcas.length}).`);
  return i;
}

/** Apaga a marca n (1…); as seguintes descem um número. */
export function apagarMarca(doc: SicroMedicinaDoc, n: number): SicroMedicinaDoc {
  const i = indice(doc, n);
  return { ...doc, marcas: doc.marcas.filter((_, j) => j !== i) };
}

/** Troca a marca n inteira (o editor, ao soltar um arraste). */
export function trocarMarca(doc: SicroMedicinaDoc, n: number, m: MarcaML): SicroMedicinaDoc {
  const i = indice(doc, n);
  return { ...doc, marcas: doc.marcas.map((x, j) => (j === i ? m : x)) };
}

export interface MudancaDaMarca {
  tipo?: string;
  medidas?: { a?: number | null; b?: number | null };
  orientacao?: number | string;
  opcoes?: Record<string, Valor>;
  medida?: string;
  obs?: string;
}

/** Outro tipo na mesma marca: desenho e giro do padrão do tipo novo; medidas e textos ficam. */
export function comOutroTipo(m: MarcaML, tipo: string): MarcaML {
  const t = tipoNaVista(m.vista, tipo);
  if (!t) return m;
  const n: MarcaML = { ...m, tipo, p: padrao(tipo, m.vista), rot: t.rot, med: { ...m.med } };
  delete n.pts;
  dimensionar(n);
  return reavaliarRegiao(n);
}

/** Troca tipo, medidas (o desenho acompanha), orientação, opções, medida ou observação da marca n. */
export function editarMarca(doc: SicroMedicinaDoc, n: number, c: MudancaDaMarca): SicroMedicinaDoc {
  const i = indice(doc, n);
  const m: MarcaML = { ...doc.marcas[i]!, p: { ...doc.marcas[i]!.p }, med: { ...doc.marcas[i]!.med } };
  const f = familiaDaVista(m.vista)!;
  if (c.tipo !== undefined && c.tipo !== m.tipo) {
    if (!tiposDa(f).includes(c.tipo)) throw new Error(`Tipo "${c.tipo}" não existe em ${f === "externo" ? "local de crime" : "necropsia"}.`);
    m.tipo = c.tipo;
    m.p = padrao(c.tipo, m.vista);
    m.rot = tipoNaVista(m.vista, c.tipo)!.rot;
    delete m.pts;
  }
  if (c.orientacao !== undefined) m.rot = rotacao(c.orientacao, m.rot);
  if (c.opcoes) Object.assign(m.p, validarOpcoes(m.tipo, m.vista, c.opcoes));
  medidas(m, c.medidas);
  if (c.medidas || c.tipo !== undefined) dimensionar(m);
  if (!contorna(m.vista, m.tipo)) delete m.pts;
  if (f === "necropsia" && c.medida !== undefined) {
    const t = limpo(c.medida, MEDIDA_MAX);
    if (t) m.medida = t;
    else delete m.medida;
  }
  if (c.obs !== undefined) {
    const t = limpo(c.obs, OBS_MAX);
    if (t) m.obs = t;
    else delete m.obs;
  }
  return { ...doc, marcas: doc.marcas.map((x, j) => (j === i ? reavaliarRegiao(m) : x)) };
}

/** Leva a marca n para o ponto (a região acompanha). */
export function moverMarca(doc: SicroMedicinaDoc, n: number, x: number, y: number): SicroMedicinaDoc {
  const i = indice(doc, n);
  return { ...doc, marcas: doc.marcas.map((m, j) => (j === i ? reavaliarRegiao({ ...m, x, y }) : m)) };
}

export function limparMarcas(doc: SicroMedicinaDoc): SicroMedicinaDoc {
  return doc.marcas.length ? { ...doc, marcas: [] } : doc;
}

/** Local de crime ↔ necropsia: as marcas ficam (cada uma é da sua prancha). */
export function trocarModo(doc: SicroMedicinaDoc, f: Familia): SicroMedicinaDoc {
  return f === doc.modo ? doc : { ...doc, modo: f };
}

/** Abre a prancha (e o modo dela). */
export function abrirPrancha(doc: SicroMedicinaDoc, id: string): SicroMedicinaDoc {
  const p = pranchaDoCatalogo(id);
  if (!p) throw new Error(`Prancha "${id}" não existe.`);
  return { ...doc, modo: p.familia, pranchas: { ...doc.pranchas, [p.familia]: p.id } };
}

export const nomeDoAchado = (id: string): string => achadoNecropsia(id)?.nome ?? "Outro achado";
