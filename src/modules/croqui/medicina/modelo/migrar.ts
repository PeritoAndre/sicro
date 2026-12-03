/**
 * Croqui corporal antigo (schema 0.1: `template_id`, `markers` com x/y na folha inteira e número do POP) para o
 * formato 1.0. Cada marca vai para a vista que contém o ponto (pelo recorte), na geometria da arte anterior do
 * local de crime; a região sai do ponto, senão do número do POP, senão a mais próxima; depois a marca é
 * reprojetada na arte atual. O tipo antigo vira o mais próximo e nada do texto livre se perde (vai para a
 * observação). O porte em Rust (LUPA) repete passo a passo.
 */

import { ARTE_EXTERNO, LEGADO, naRegiao, pranchaPadrao, regiao as regiaoDoCatalogo, tipoLesao, vistaAntiga, type VistaAntiga } from "./catalogo";
import { regioesDasPontas } from "./geometria";
import { paraDentro, reprojetarMarca } from "./reprojetar";
import { padrao, type Valor } from "./parametros";
import type { MarcaML, SicroMedicinaDoc } from "./schema";

/** Tipo antigo → novo. */
export const TIPO_ANTIGO: Record<string, string> = {
  faf_entrada: "faf_entrada",
  faf_saida: "faf_saida",
  arma_branca: "perfurocortante",
  contusao: "equimose",
  queimadura: "queimadura",
  asfixia: "sulco",
  mordida: "mordedura",
  defesa: "defesa",
  balistico: "outro",
  outro: "outro",
};
const OBS_BALISTICO = "achado balístico (projétil, estojo ou fragmento)";

export function ehLegado(raw: unknown): boolean {
  if (!raw || typeof raw !== "object") return false;
  const o = raw as Record<string, unknown>;
  return !Array.isArray(o.marcas) && (Array.isArray(o.markers) || typeof o.template_id === "string");
}

const str = (v: unknown): string | undefined => (typeof v === "string" ? v : undefined);
const num = (v: unknown, p: number): number => (typeof v === "number" && Number.isFinite(v) ? v : p);
const txt = (v: unknown): string => (typeof v === "string" ? v.trim() : "");

/** Distância do ponto ao retângulo (0 dentro). */
function distRet(x: number, y: number, [x0, y0, x1, y1]: [number, number, number, number]): number {
  const dx = Math.max(x0 - x, 0, x - x1);
  const dy = Math.max(y0 - y, 0, y - y1);
  return Math.hypot(dx, dy);
}

/** Números da medida em texto ("2,0 x 0,8 cm" → [2, 0.8]). */
export function numerosDaMedida(t: string): number[] {
  return [...t.matchAll(/\d+(?:[.,]\d+)?/g)].map((m) => Number(m[0].replace(",", ".")));
}

type RegiaoAntiga = VistaAntiga["regioes"][number];
type VistaDaFolha = VistaAntiga & { id: string };

function maisProxima(rs: RegiaoAntiga[], x: number, y: number): RegiaoAntiga | null {
  let melhor: RegiaoAntiga | null = null;
  let md = Infinity;
  for (const r of rs) {
    const d = Math.hypot(r.centro[0] - x, r.centro[1] - y);
    if (d < md) [md, melhor] = [d, r];
  }
  return melhor;
}

const popDe = (id: string): [string, number] | null => {
  const m = id.match(/^pop_(frente|costas)_(\d+)$/);
  return m ? [m[1]!, Number(m[2])] : null;
};
const temPop = (r: RegiaoAntiga, lado: string, n: number) => !!r.pop && r.pop.startsWith(`${lado} ${n} ·`);
const regiaoEm = (v: VistaDaFolha, x: number, y: number) => v.regioes.find((r) => naRegiao(r, x, y)) ?? null;

interface MarcadorAntigo {
  x: number;
  y: number;
  template: string;
  tipo: string;
  regiao: string;
  instrumento: string;
  dimensoes: string;
  observacao: string;
}

/** Uma marca antiga na vista nova (já na arte atual). */
export function migrarMarcador(m: MarcadorAntigo, i: number): MarcaML | null {
  const tpl = LEGADO.templates[m.template];
  if (!tpl) return null;
  const ax = m.x + tpl.dx;
  const ay = m.y + tpl.dy;
  const vs = tpl.vistas.flatMap((id) => {
    const a = vistaAntiga(id);
    return a ? [{ ...a, id }] : [];
  });
  if (!vs.length) return null;
  let v = vs[0]!;
  let dm = Infinity;
  for (const c of vs) {
    const d = distRet(ax, ay, c.recorte);
    if (d < dm) [dm, v] = [d, c];
  }
  let x = Math.min(Math.max(ax - v.recorte[0], 0), v.largura);
  let y = Math.min(Math.max(ay - v.recorte[1], 0), v.altura);

  let reg = regiaoEm(v, x, y);
  if (!reg) {
    const pop = popDe(m.regiao);
    if (pop) {
      let cands = v.regioes.filter((r) => temPop(r, pop[0], pop[1]));
      if (!cands.length) {
        // O número do POP é da outra vista da folha (frente/costas): a marca vai para lá.
        for (const o of vs) {
          const c = o.regioes.filter((r) => temPop(r, pop[0], pop[1]));
          if (c.length) {
            v = o;
            cands = c;
            x = Math.min(Math.max(ax - o.recorte[0], 0), o.largura);
            y = Math.min(Math.max(ay - o.recorte[1], 0), o.altura);
            break;
          }
        }
      }
      reg = maisProxima(cands, x, y);
    }
    reg ??= maisProxima(v.regioes, x, y);
    if (reg) [x, y] = paraDentro(reg, x, y);
  }

  const tipo = Object.hasOwn(TIPO_ANTIGO, m.tipo) ? TIPO_ANTIGO[m.tipo]! : "outro";
  const t = tipoLesao(tipo)!;
  const p: Record<string, Valor> = padrao(tipo, v.id);
  const med: { a?: number; b?: number } = {};
  const obs: string[] = [];
  if (m.tipo === "balistico") obs.push(OBS_BALISTICO);
  if (m.dimensoes) {
    const ns = numerosDaMedida(m.dimensoes);
    if (ns.length >= 1 && ns.length <= t.med.length) {
      const k = v.escala_px_cm ?? 5;
      t.med.forEach(([chave, , param, fator], j) => {
        const val = ns[j];
        if (val === undefined) return;
        med[chave as "a" | "b"] = val;
        if (param) p[param] = Math.max(val * (fator ?? 1) * k, t.min[param] ?? 0);
      });
      if (tipo === "faf_entrada") p.raio_tat = (p.d as number) * 3.4;
    } else obs.push(`medidas: ${m.dimensoes}`);
  }
  if (m.instrumento) obs.push(`instrumento: ${m.instrumento}`);
  if (m.observacao) obs.push(m.observacao);

  const antiga: MarcaML = { vista: v.id, tipo, x, y, rot: t.rot, p, med, regiao: reg?.id ?? null, seed: 1000 + 37 * (i + 1) };
  if (obs.length) antiga.obs = obs.join("; ").slice(0, 500);
  const nova = reprojetarMarca(antiga);
  if (tipo === "incisa" || tipo === "sulco") [nova.reg_ini, nova.reg_fim] = regioesDasPontas(nova);
  return nova;
}

/** Documento 0.1 inteiro. */
export function migrarLegado(o: Record<string, unknown>, padraoDoc: Partial<SicroMedicinaDoc>): SicroMedicinaDoc {
  const tplRaw = str(o.template_id) ?? "";
  const template = LEGADO.templates[tplRaw] ? tplRaw : (LEGADO.apelidos[tplRaw] ?? "corpo_masc");
  const tpl = LEGADO.templates[template]!;
  // Folha antiga de outro tamanho (1ª geração): reescala as marcas sem prancha própria.
  const cv = (o.canvas && typeof o.canvas === "object" ? o.canvas : {}) as Record<string, unknown>;
  const cw = num(cv.width_px, tpl.largura);
  const ch = num(cv.height_px, tpl.altura);
  const reescala = cw > 0 && ch > 0 && (cw !== tpl.largura || ch !== tpl.altura);
  const sx = reescala ? tpl.largura / cw : 1;
  const sy = reescala ? tpl.altura / ch : 1;

  const brutos = (Array.isArray(o.markers) ? o.markers : []).flatMap((m, i) => (m && typeof m === "object" ? [{ m: m as Record<string, unknown>, i }] : []));
  // Na ordem do número antigo (empate: ordem da lista).
  brutos.sort((a, b) => num(a.m.number, a.i + 1) - num(b.m.number, b.i + 1) || a.i - b.i);
  const marcas: MarcaML[] = [];
  for (const { m } of brutos) {
    const propria = str(m.template);
    const temPropria = !!propria && !!LEGADO.templates[propria];
    const nova = migrarMarcador(
      {
        x: num(m.x, 0) * (temPropria ? 1 : sx),
        y: num(m.y, 0) * (temPropria ? 1 : sy),
        template: temPropria ? propria! : template,
        tipo: str(m.tipo) ?? "outro",
        regiao: str(m.regiao) ?? "",
        instrumento: txt(m.instrumento),
        dimensoes: txt(m.dimensoes_cm),
        observacao: txt(m.observacao),
      },
      marcas.length,
    );
    if (nova) marcas.push(nova);
  }
  const agora = str(o.updated_at) ?? str(o.created_at) ?? new Date().toISOString();
  return {
    schema_version: "1.0.0",
    arte_externo: ARTE_EXTERNO,
    corpo_id: str(o.corpo_id) ?? padraoDoc.corpo_id ?? "",
    occurrence_id: str(o.occurrence_id) ?? padraoDoc.occurrence_id ?? "",
    title: str(o.title) ?? padraoDoc.title ?? "Medicina Legal",
    created_at: str(o.created_at) ?? agora,
    updated_at: agora,
    modo: "externo",
    pranchas: { externo: template, necropsia: pranchaPadrao("necropsia") },
    marcas: marcas.slice(0, 300),
    exportar: "marcadas",
  };
}

/** Nome da região antiga para o relatório (só os testes usam). */
export const nomeDaRegiao = (vistaId: string, id: string | null): string => regiaoDoCatalogo(vistaId, id)?.nome ?? "—";
