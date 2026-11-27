/**
 * Leitor do croqui: o que um croqui viário com escala tem de medida de comprimento, como geometria para o Rust
 * (contrato-f0.md, (c) regra do croqui e (d) D-C). Usa o Croqui Engine (`engine/`); a distância que vale é a que
 * o Rust calcula dos pontos. Dono: T2.
 *
 * - cota (`measurement`): os dois pontos `p1`, `p2`;
 * - vestígio (`trace` de frenagem, derrapagem, arrasto, sulcagem ou ranhura): os pontos de `traceGeom(p0, p1, bend)`;
 * - linha (`line`): os vértices de `points`.
 * Objeto oculto entra; sem escala (`doc.scale == null`) a lista vem vazia.
 *
 * `pontos` é sempre o traçado inteiro: o leitor nunca encurta a geometria (o desconto do entre-eixos é feito no
 * Rust, uma vez). `marcas` = o parâmetro `rodas` do vestígio de frenagem (1, 2 ou 4); `null` em todo outro objeto.
 * `medidasDoCroqui` devolve cada leitura com `medida: { tipo: "tracado" }`; quem troca para "descontado" é o seletor.
 * F4 (contrato-f4, (e); T10): com a medida pedida da guinada (`documento.medidaPedida`: corda ou flecha), só o
 * vestígio de derrapagem com curva, com essa medida e o texto "D1 · Corda" / "D1 · Flecha".
 */

import { commands } from "@core/commands";
import type { Croqui } from "@domain/croqui";
import { PONTOS_CROQUI_MAX, type LeituraCroqui, type MedidaCroqui, type PontoPx, type TipoObjetoCroqui } from "@domain/reconstrucao";
import { coerceCroquiDoc, formatMeasurement, TRACE_SPECS, traceGeom, tn, type SicroCroquiDoc, type SicroObject, type SicroTraceObject, type TraceSubtype } from "@modules/croqui/engine";
import { ENTRA, OBJETO_CROQUI } from "../rotulos";

/** Medida oferecida: a leitura para o Rust e o texto da lista (rótulo do objeto e o comprimento como o croqui mostra). */
export interface MedidaDoCroqui {
  leitura: LeituraCroqui;
  /** "F1 · 27,5 m": rótulo e `formatMeasurement` do croqui (o comprimento do traçado). */
  resumo: string;
}

/** F4: a medida que a corda e a flecha da guinada pedem (`documento.medidaPedida`). */
export type MedidaPedida = Extract<MedidaCroqui, { tipo: "corda" | "flecha" }>;

/** Croqui viário do caso com as medidas que oferece. */
export interface CroquiLido {
  croqui: Croqui;
  medidas: MedidaDoCroqui[];
}

const VESTIGIOS: ReadonlySet<TraceSubtype> = new Set<TraceSubtype>(["frenagem", "derrapagem", "arrasto", "sulcagem", "ranhura"]);

interface Geometria {
  tipo: TipoObjetoCroqui;
  pontos: PontoPx[];
  /** Comprimento em px, só para o texto da lista (o que vale é o do Rust). */
  px: number;
}

const ponto = (p: { x: number; y: number }): PontoPx => ({ x: p.x, y: p.y });

function somaPx(pontos: readonly PontoPx[]): number {
  let s = 0;
  for (let i = 1; i < pontos.length; i++) s += Math.hypot(pontos[i]!.x - pontos[i - 1]!.x, pontos[i]!.y - pontos[i - 1]!.y);
  return s;
}

/**
 * Pontos da corda e da flecha: os de `traceGeom` em px. CONTRATO: com n ímpar (corda abaixo de 99,75 px) o meio da
 * curva (`mid`, a `bend` da corda, na mediatriz) entra entre os dois pontos do meio; sem ele a flecha do Rust fica
 * bend/n² abaixo da "Flecha (M)" do Croqui. Com n par (toda corda de 100 px ou mais) os pontos são os de `traceGeom`.
 */
function pontosDaCurva(o: SicroTraceObject): PontoPx[] {
  const g = traceGeom(o.p0, o.p1, o.bend ?? 0);
  const pontos = g.pts.map(ponto);
  if (pontos.length % 2 === 0) pontos.splice(pontos.length / 2, 0, ponto(g.mid));
  return pontos;
}

function geometria(o: SicroObject, pedida: MedidaPedida | null): Geometria | null {
  let tipo: TipoObjetoCroqui;
  let pontos: PontoPx[];
  if (pedida) {
    // F4: corda e flecha só do vestígio de derrapagem com curva (reta não tem flecha) e pontas distintas (sem corda
    // o laço com `bend` tem comprimento, e o Rust recusaria a corda depois do clique)
    if (o.kind !== "trace" || o.subtype !== "derrapagem" || !(Math.abs(o.bend ?? 0) > 0)) return null;
    if (o.p0.x === o.p1.x && o.p0.y === o.p1.y) return null;
    tipo = "vestigio";
    pontos = pontosDaCurva(o);
  } else if (o.kind === "measurement") {
    tipo = "cota";
    pontos = [ponto(o.p1), ponto(o.p2)];
  } else if (o.kind === "trace" && VESTIGIOS.has(o.subtype)) {
    tipo = "vestigio";
    pontos = traceGeom(o.p0, o.p1, o.bend ?? 0).pts.map(ponto);
  } else if (o.kind === "line" && Array.isArray(o.points)) {
    tipo = "linha";
    pontos = [];
    for (let i = 0; i + 1 < o.points.length; i += 2) pontos.push({ x: o.points[i]!, y: o.points[i + 1]! });
  } else return null;
  if (pontos.length < 2 || pontos.length > PONTOS_CROQUI_MAX) return null;
  if (!pontos.every((p) => Number.isFinite(p.x) && Number.isFinite(p.y))) return null;
  const px = somaPx(pontos);
  return px > 0 ? { tipo, pontos, px } : null;
}

/** Marcas do vestígio de frenagem (1, 2 ou 4); nulo nos demais objetos. */
function marcasDe(o: SicroObject): number | null {
  if (o.kind !== "trace" || o.subtype !== "frenagem") return null;
  const r = tn(o, "rodas");
  return r === 1 || r === 2 || r === 4 ? r : null;
}

/** Rótulo do objeto no croqui; sem rótulo, a sigla do vestígio ou o tipo, com a ordem no croqui ("F1", "Cota 2"). */
function rotuloDe(o: SicroObject, doc: SicroCroquiDoc, tipo: TipoObjetoCroqui): string {
  const proprio = ((o.kind === "measurement" ? o.label_override : null) ?? "").trim() || (o.label ?? "").trim();
  if (proprio) return proprio;
  const mesmos = doc.objects.filter((x) => x.kind === o.kind && (o.kind !== "trace" || (x.kind === "trace" && x.subtype === o.subtype)));
  const n = mesmos.indexOf(o) + 1;
  return o.kind === "trace" ? `${TRACE_SPECS[o.subtype].sigla}${n}` : `${OBJETO_CROQUI[tipo]} ${n}`;
}

function escalaDe(doc: SicroCroquiDoc): number | null {
  const s = doc.scale?.px_per_m;
  return s != null && Number.isFinite(s) && s > 0 ? s : null;
}

const ehPedida = (m: MedidaCroqui): m is MedidaPedida => m.tipo === "corda" || m.tipo === "flecha";

function medidaDe(croquiId: string, doc: SicroCroquiDoc, o: SicroObject, pxPorM: number, medida: MedidaCroqui): MedidaDoCroqui | null {
  const pedida = ehPedida(medida) ? medida : null;
  const g = geometria(o, pedida);
  if (!g) return null;
  const rotulo = rotuloDe(o, doc, g.tipo);
  return {
    leitura: {
      croqui_id: croquiId,
      objeto_id: o.id,
      objeto_rotulo: rotulo,
      objeto_tipo: g.tipo,
      pontos: g.pontos,
      px_por_m: pxPorM,
      marcas: marcasDe(o),
      medida,
    },
    resumo: pedida ? `${rotulo} · ${ENTRA.medidaCroqui[pedida.tipo]}` : `${rotulo} · ${formatMeasurement(g.px, pxPorM).replace(".", ",")}`,
  };
}

/** As medidas do croqui; com `pedida` (F4), só as de derrapagem, com a corda ou a flecha. */
export function medidasDoCroqui(croquiId: string, doc: SicroCroquiDoc, pedida: MedidaPedida | null = null): MedidaDoCroqui[] {
  const s = escalaDe(doc);
  if (s == null) return [];
  // objeto malformado (sem ponta, por exemplo) fica fora sem tirar o croqui inteiro da lista
  return doc.objects.flatMap((o) => {
    try {
      return medidaDe(croquiId, doc, o, s, pedida ?? { tipo: "tracado" }) ?? [];
    } catch {
      return [];
    }
  });
}

/**
 * "Ler de novo": a leitura do mesmo objeto no croqui como está agora, com a mesma `medida` (a escolha e o
 * entre-eixos gravados na cópia). `null` se o objeto não existe mais no croqui (a linha mostra "Origem não
 * encontrada" e a entrada fica como está).
 */
export function releituraDoCroqui(croquiId: string, doc: SicroCroquiDoc, objetoId: string, medida: MedidaCroqui): LeituraCroqui | null {
  const r = releituraOuMotivo(croquiId, doc, objetoId, medida);
  return typeof r === "string" ? null : r;
}

/** A releitura, ou o motivo de não haver: o objeto sumiu (`ausente`) ou ele está lá e não se mede (`invalida`: croqui sem escala, vestígio que não dá a medida gravada). */
export function releituraOuMotivo(croquiId: string, doc: SicroCroquiDoc, objetoId: string, medida: MedidaCroqui): LeituraCroqui | "ausente" | "invalida" {
  const o = doc.objects.find((x) => x.id === objetoId);
  if (!o) return "ausente";
  const s = escalaDe(doc);
  if (s == null) return "invalida";
  try {
    return medidaDe(croquiId, doc, o, s, medida)?.leitura ?? "invalida";
  } catch {
    return "invalida";
  }
}

/** O documento do croqui pelo id (o envelope passa pelo `coerceCroquiDoc`). */
export async function lerCroqui(workspacePath: string, croquiId: string): Promise<SicroCroquiDoc> {
  const p = await commands.readCroqui(workspacePath, croquiId);
  return coerceCroquiDoc(p.doc);
}

/** Croquis viários do caso com escala e alguma medida (corporal e planta ficam fora; croqui ilegível é pulado). */
export async function croquisComMedidas(workspacePath: string, pedida: MedidaPedida | null = null): Promise<CroquiLido[]> {
  const lista = (await commands.listCroquis(workspacePath)) ?? [];
  const lidos = await Promise.all(
    lista
      .filter((c) => (c.kind ?? "viario") === "viario")
      .map(async (croqui): Promise<CroquiLido | null> => {
        try {
          const medidas = medidasDoCroqui(croqui.id, await lerCroqui(workspacePath, croqui.id), pedida);
          return medidas.length ? { croqui, medidas } : null;
        } catch {
          return null;
        }
      }),
  );
  return lidos.filter((c): c is CroquiLido => c != null);
}
