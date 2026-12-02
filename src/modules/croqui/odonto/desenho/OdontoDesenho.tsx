/**
 * Desenho do odontograma em SVG: as duas vistas no mesmo grupo, cada dente com pose própria em cada uma.
 * Trocar de vista só muda transform/opacidade (o CSS anima). `estatico` gera atributos puros, para exportar.
 */

import { memo, type ReactNode } from "react";
import {
  arcadas,
  dentesNaBoca,
  deciduoDa,
  ehDeciduo,
  ORDEM_INFERIOR_POS,
  ORDEM_SUPERIOR_POS,
  posicaoDe,
  type Face,
  type MarcaDeFace,
  type RegistroDente,
  type SicroOdontoDoc,
  type VistaOdonto,
} from "../modelo";
import { frontal, oclusal, type Frontal, type Oclusal } from "./anatomia";
import { COR, COR_RESTAURACAO, corProtese } from "./cores";
import { layoutBoca, layoutTecnica, type LayoutBoca, type LayoutTecnica, type Pose } from "./layout";
import { medidas } from "./medidas";

export const FONTE = "Inter, 'Segoe UI', Arial, Helvetica, sans-serif";

export interface Layouts {
  W: number;
  H: number;
  tec: LayoutTecnica;
  boca: LayoutBoca;
}

const DEC_SUP = [55, 54, 53, 52, 51, 61, 62, 63, 64, 65];
const DEC_INF = [85, 84, 83, 82, 81, 71, 72, 73, 74, 75];

/** Layouts das duas vistas na caixa W×H. */
export function calcularLayouts(doc: SicroOdontoDoc, W: number, H: number): Layouts {
  const a = arcadas(doc);
  const tec = layoutTecnica(
    { sup: ORDEM_SUPERIOR_POS, inf: ORDEM_INFERIOR_POS },
    doc.denticao === "permanente" ? null : { sup: DEC_SUP, inf: DEC_INF },
    W,
    H,
  );
  const boca = layoutBoca(a.superior, a.inferior, W, H, tec.k);
  return { W, H, tec, boca };
}

// ---- transform / opacidade: CSS (anima) ou atributo (exportação) ----

interface Tf {
  x: number;
  y: number;
  r?: number;
  sx?: number;
  sy?: number;
}

function props(estatico: boolean, t?: Tf, o?: number): Record<string, unknown> {
  const n = (v: number) => +v.toFixed(3);
  if (estatico) {
    const p: Record<string, unknown> = {};
    if (t) p.transform = `translate(${n(t.x)} ${n(t.y)}) rotate(${n(t.r ?? 0)}) scale(${n(t.sx ?? 1)} ${n(t.sy ?? 1)})`;
    if (o != null && o < 1) p.opacity = n(o);
    return p;
  }
  const style: Record<string, string | number> = {};
  if (t) style.transform = `translate(${n(t.x)}px, ${n(t.y)}px) rotate(${n(t.r ?? 0)}deg) scale(${n(t.sx ?? 1)}, ${n(t.sy ?? 1)})`;
  if (o != null) style.opacity = n(o);
  // Escondido não pega clique.
  if (o === 0) style.pointerEvents = "none";
  return { style };
}

const cache = new Map<string, { F: Frontal; O: Oclusal }>();
function geo(n: number, k: number) {
  const ch = `${n}@${k.toFixed(4)}`;
  let g = cache.get(ch);
  if (!g) {
    if (cache.size > 400) cache.clear();
    g = { F: frontal(n, k), O: oclusal(n, k) };
    cache.set(ch, g);
  }
  return g;
}

function corDaFace(m: MarcaDeFace | undefined, id: string): { fill: string; hatch: boolean } {
  if (!m) return { fill: "transparent", hatch: false };
  if (m.restauracao) return { fill: COR_RESTAURACAO[m.restauracao], hatch: !!m.carie };
  if (m.carie) return { fill: COR.carie, hatch: false };
  return { fill: `url(#${id}-x)`, hatch: false };
}

// ---- defs ----

function Defs({ id }: { id: string }) {
  const prot = (["padrao", "ouro", "metaloceramica", "ceramica", "metalica", "resina", "outro"] as const).map((m) => {
    const c = corProtese(m === "padrao" ? undefined : m);
    return (
      <linearGradient key={m} id={`${id}-pr-${m}`} x1="0" y1="0" x2="1" y2="0">
        <stop offset="0" stopColor={c.escuro} />
        <stop offset="0.42" stopColor={c.claro} />
        <stop offset="1" stopColor={c.escuro} />
      </linearGradient>
    );
  });
  return (
    <defs>
      <linearGradient id={`${id}-esm`} x1="0" y1="0" x2="1" y2="0">
        <stop offset="0" stopColor={COR.esmalteBorda} />
        <stop offset="0.45" stopColor={COR.esmalteMeio} />
        <stop offset="1" stopColor={COR.esmalteBorda} />
      </linearGradient>
      <radialGradient id={`${id}-esmO`} cx="0.45" cy="0.42" r="0.65">
        <stop offset="0" stopColor={COR.esmalteMeio} />
        <stop offset="1" stopColor={COR.esmalteBorda} />
      </radialGradient>
      <linearGradient id={`${id}-raiz`} x1="0" y1="0" x2="1" y2="0">
        <stop offset="0" stopColor={COR.raizBorda} />
        <stop offset="0.5" stopColor={COR.raiz} />
        <stop offset="1" stopColor={COR.raizBorda} />
      </linearGradient>
      <linearGradient id={`${id}-tit`} x1="0" y1="0" x2="1" y2="0">
        <stop offset="0" stopColor="#6b7684" />
        <stop offset="0.45" stopColor="#c9d0d8" />
        <stop offset="1" stopColor="#6b7684" />
      </linearGradient>
      {prot}
      <pattern id={`${id}-hc`} width="4" height="4" patternUnits="userSpaceOnUse" patternTransform="rotate(45)">
        <rect width="4" height="4" fill="transparent" />
        <rect width="1.6" height="4" fill={COR.carie} />
      </pattern>
      <pattern id={`${id}-x`} width="5" height="5" patternUnits="userSpaceOnUse" patternTransform="rotate(45)">
        <rect width="5" height="5" fill="#f1f4f8" />
        <rect width="1.2" height="5" fill={COR.semInfo} />
      </pattern>
    </defs>
  );
}

// ---- um dente ----

interface DenteProps {
  n: number;
  reg: RegistroDente | undefined;
  k: number;
  id: string;
  vista: VistaOdonto;
  tec: Pose;
  boca: Pose;
  fantasma: boolean;
  /** Tem lugar na técnica (o decíduo some dela na dentição permanente). */
  naTecnica: boolean;
  selecionado: boolean;
  estatico: boolean;
}

const Dente = memo(function Dente({ n, reg, k, id, vista, tec, boca, fantasma, naTecnica, selecionado, estatico }: DenteProps) {
  const { F, O } = geo(n, k);
  const est = new Set(reg?.estados ?? []);
  const am = est.has("ausente_am");
  const pm = est.has("ausente_pm");
  const ni = est.has("nao_irrompido");
  const si = est.has("sem_informacao");
  const impl = est.has("implante");
  const pont = est.has("pontico");
  const pr = est.has("protese_removivel");
  const coroa = est.has("coroa");
  const endo = est.has("endodontia");
  const frat = est.has("fratura");
  const tracejado = pm || ni || si;
  const faces = reg?.faces ?? {};
  const prot = coroa || pont ? corProtese(reg?.material) : null;
  const protId = `url(#${id}-pr-${reg?.material ?? "padrao"})`;
  const sw = Math.max(0.7, Math.min(1.5, k * 0.2));
  const tecOn = vista === "tecnica";
  const fant = tecOn ? (naTecnica ? (fantasma ? 0.26 : 1) : 0) : fantasma ? 0 : 1;

  const fillCoroa = pm ? "#ffffff" : si ? `url(#${id}-x)` : prot ? protId : pr ? COR.proteseDente : `url(#${id}-esm)`;
  const strokeCoroa = prot ? prot.borda : tracejado ? COR.semInfo : COR.contorno;
  const dash = tracejado ? `${(sw * 3).toFixed(1)} ${(sw * 2.2).toFixed(1)}` : undefined;

  // Vista frontal, no referencial canônico (coroa para +y).
  const p = tec;
  const frontalEl = (
    <g {...props(estatico, tecOn ? { x: p.fx, y: p.fy, sx: p.sx, sy: p.sy } : { x: boca.ox, y: boca.oy, r: boca.rot, sx: p.sx * 0.25, sy: p.sy * 0.25 }, tecOn ? fant : 0)}>
      <g opacity={am ? 0.2 : 1} transform={ni ? `translate(0 ${(-F.ch * 0.9).toFixed(2)})` : undefined}>
        {!pont && !pr && !impl && F.raizFundo && (
          <path d={F.raizFundo} fill={pm ? "#fff" : COR.raizFundo} stroke={pm || si || ni ? COR.semInfo : COR.contorno} strokeWidth={sw * 0.85} strokeDasharray={dash} />
        )}
        {impl ? (
          <Implante F={F} sw={sw} id={id} k={k} />
        ) : pr ? (
          <path
            d={`M${-F.w * 0.62},${F.ch * 0.08}Q${-F.w * 0.66},${-F.rl * 0.32} ${-F.w * 0.3},${-F.rl * 0.36}L${F.w * 0.3},${-F.rl * 0.36}Q${F.w * 0.66},${-F.rl * 0.32} ${F.w * 0.62},${F.ch * 0.08}Z`}
            fill={COR.proteseBase}
            stroke={COR.proteseBaseBorda}
            strokeWidth={sw}
          />
        ) : pont ? null : (
          <path d={F.raizes} fill={pm ? "#fff" : si ? `url(#${id}-x)` : `url(#${id}-raiz)`} stroke={tracejado ? COR.semInfo : COR.contorno} strokeWidth={sw} strokeDasharray={dash} strokeLinejoin="round" />
        )}
        {endo && !impl && !pont && !pr && (
          <g className="odonto-surge">
            <path d={F.camara} fill={COR.canal} opacity={0.85} />
            <path d={F.canais} fill="none" stroke={COR.canal} strokeWidth={Math.max(1.4, k * 0.45)} strokeLinecap="round" />
          </g>
        )}
        {impl && !coroa ? (
          <path d={`M${-F.c * 0.7},0L${F.c * 0.7},0L${F.c * 0.55},${F.ch * 0.22}Q0,${F.ch * 0.3} ${-F.c * 0.55},${F.ch * 0.22}Z`} fill={`url(#${id}-tit)`} stroke={COR.implanteEscuro} strokeWidth={sw * 0.8} />
        ) : (
          <>
            <path d={F.coroa} fill={fillCoroa} stroke={strokeCoroa} strokeWidth={prot ? sw * 1.3 : sw} strokeDasharray={dash} strokeLinejoin="round" />
            {prot && reg?.material === "metaloceramica" && (
              <path d={`M${-F.c},0Q0,${-F.ch * 0.1} ${F.c},0`} fill="none" stroke="#7d8796" strokeWidth={Math.max(1.6, k * 0.35)} />
            )}
            {!prot && !tracejado && !pr && <path d={F.detalhe} fill="none" stroke={COR.sulco} strokeWidth={sw * 0.6} opacity={0.45} />}
            <clipPath id={`${id}-cc${n}`}>
              <path d={F.coroa} />
            </clipPath>
            <g clipPath={`url(#${id}-cc${n})`}>
              {(["V", "M", "D", "O"] as const).map((f) => {
                const c = corDaFace(faces[f], id);
                return (
                  <g key={f}>
                    <path d={F.zonas[f]} data-face={f} className={c.fill === "transparent" ? "odonto-zona odonto-vazia" : "odonto-zona odonto-surge"} fill={c.fill} opacity={c.fill === "transparent" ? 1 : 0.92} />
                    {c.hatch && <path d={F.zonas[f]} fill={`url(#${id}-hc)`} pointerEvents="none" />}
                  </g>
                );
              })}
            </g>
          </>
        )}
        {frat && !pm && (
          <path
            className="odonto-surge"
            d={`M${-F.w * 0.3},${F.ch * 0.3}L${-F.w * 0.04},${F.ch * 0.52}L${-F.w * 0.14},${F.ch * 0.66}L${F.w * 0.22},${F.ch * 0.97}`}
            fill="none"
            stroke={COR.fratura}
            strokeWidth={Math.max(1.6, k * 0.42)}
            strokeLinecap="round"
            strokeLinejoin="round"
          />
        )}
      </g>
      {am && (
        <path
          className="odonto-surge"
          d={`M${-F.w * 0.46},${-F.rl * 0.62}L${F.w * 0.46},${F.ch * 1.02}M${F.w * 0.46},${-F.rl * 0.62}L${-F.w * 0.46},${F.ch * 1.02}`}
          stroke={COR.ausente}
          strokeWidth={Math.max(2, k * 0.5)}
          strokeLinecap="round"
        />
      )}
    </g>
  );

  // Vista oclusal (vestibular em −y, mesial em +x).
  const po = tecOn ? tec : boca;
  const baseO = am || pm ? "#ffffff" : si ? `url(#${id}-x)` : prot ? protId : pr ? COR.proteseDente : impl && !coroa ? "#ffffff" : `url(#${id}-esmO)`;
  const facesOn = !am && !pm && !ni && !si && !impl && !pont && !pr;
  const oclusalEl = (
    <g {...props(estatico, { x: po.ox, y: po.oy, r: po.rot, sx: po.sx * po.esc, sy: po.sy * po.esc }, fant)}>
      {selecionado && !estatico && (
        <rect x={-O.a - 4} y={-O.b - 4} width={2 * O.a + 8} height={2 * O.b + 8} rx={Math.min(O.a, O.b) * 0.7 + 4} fill="none" stroke={COR.selecao} strokeWidth={2.2 / po.esc} className="odonto-sel" />
      )}
      <g opacity={am ? 0.35 : ni ? 0.6 : 1}>
        <path d={O.contorno} fill={baseO} stroke="none" />
        <clipPath id={`${id}-oc${n}`}>
          <path d={O.contorno} />
        </clipPath>
        <g clipPath={`url(#${id}-oc${n})`}>
          {(["V", "L", "M", "D", "O"] as Face[]).map((f) => {
            const c = facesOn || Object.keys(faces).length ? corDaFace(faces[f], id) : { fill: "transparent", hatch: false };
            return (
              <g key={f}>
                <path
                  d={O.faces[f]}
                  data-face={f}
                  className={c.fill === "transparent" ? "odonto-zona odonto-vazia" : "odonto-zona odonto-surge"}
                  fill={c.fill}
                  stroke={facesOn || c.fill !== "transparent" ? COR.sulco : "none"}
                  strokeWidth={sw * 0.55}
                  strokeOpacity={0.75}
                />
                {c.hatch && <path d={O.faces[f]} fill={`url(#${id}-hc)`} pointerEvents="none" />}
              </g>
            );
          })}
          {facesOn && !faces.O && !coroa && O.sulcos && <path d={O.sulcos} fill="none" stroke={COR.sulco} strokeWidth={sw * 0.7} strokeLinecap="round" pointerEvents="none" />}
        </g>
        {pr && <path d={O.contorno} fill="none" stroke={COR.proteseBase} strokeWidth={Math.max(2, k * 0.55)} pointerEvents="none" />}
        {impl && !coroa && (
          <g pointerEvents="none" className="odonto-surge">
            <circle r={Math.min(O.a, O.b) * 0.55} fill={`url(#${id}-tit)`} stroke={COR.implanteEscuro} strokeWidth={sw * 0.8} />
            <path
              d={hexagono(Math.min(O.a, O.b) * 0.26)}
              fill={COR.implanteEscuro}
              opacity={0.85}
            />
          </g>
        )}
        {impl && coroa && <circle r={Math.max(1.6, k * 0.45)} fill={COR.implanteEscuro} opacity={0.8} pointerEvents="none" />}
        {endo && !coroa && <circle className="odonto-surge" r={Math.max(1.6, k * 0.42)} fill={COR.canal} pointerEvents="none" />}
        {endo && coroa && <circle className="odonto-surge" r={Math.max(1.6, k * 0.42)} fill="none" stroke={COR.canal} strokeWidth={Math.max(1.2, k * 0.3)} pointerEvents="none" />}
        {frat && (
          <path
            className="odonto-surge"
            d={`M${-O.a * 0.75},${-O.b * 0.55}L${-O.a * 0.1},${-O.b * 0.05}L${-O.a * 0.25},${O.b * 0.2}L${O.a * 0.6},${O.b * 0.7}`}
            fill="none"
            stroke={COR.fratura}
            strokeWidth={Math.max(1.5, k * 0.4)}
            strokeLinecap="round"
            strokeLinejoin="round"
            pointerEvents="none"
          />
        )}
        <path
          d={O.contorno}
          fill="none"
          stroke={prot ? prot.borda : tracejado || am ? COR.semInfo : pr ? COR.proteseBaseBorda : COR.contorno}
          strokeWidth={prot ? sw * 1.3 : sw}
          strokeDasharray={tracejado || am ? dash ?? `${sw * 3} ${sw * 2.2}` : undefined}
          pointerEvents="none"
        />
      </g>
      {am && (
        <path
          className="odonto-surge"
          d={`M${-O.a * 0.7},${-O.b * 0.7}L${O.a * 0.7},${O.b * 0.7}M${O.a * 0.7},${-O.b * 0.7}L${-O.a * 0.7},${O.b * 0.7}`}
          stroke={COR.ausente}
          strokeWidth={Math.max(2, k * 0.5) / Math.max(0.6, po.esc)}
          strokeLinecap="round"
          pointerEvents="none"
        />
      )}
    </g>
  );

  // Rótulos não espelham: ficam num grupo só com translação.
  const fs = Math.max(8.5, Math.min(14, k * 2.25));
  const sigla = pm ? "PM" : ni ? "NI" : si ? "?" : null;
  const rotuloEl = sigla && (
    <g {...props(estatico, { x: po.ox, y: po.oy, sx: po.esc, sy: po.esc }, fant)} pointerEvents="none">
      <text textAnchor="middle" dominantBaseline="central" fontFamily={FONTE} fontSize={fs * 0.95} fontWeight={700} fill={pm ? COR.ausente : si ? "#475569" : COR.naoIrrompido}>
        {sigla}
      </text>
    </g>
  );
  const pn = tecOn ? tec : boca;
  const numeroEl = (
    <g {...props(estatico, { x: pn.nx, y: pn.ny, sx: tecOn ? 1 : boca.esc, sy: tecOn ? 1 : boca.esc }, tecOn ? (naTecnica ? (fantasma ? 0.55 : 1) : 0) : fantasma ? 0 : 1)} data-numero="1">
      <text
        textAnchor="middle"
        dominantBaseline="central"
        fontFamily={FONTE}
        fontSize={fs}
        fontWeight={selecionado ? 800 : 600}
        fill={selecionado && !estatico ? COR.selecao : fantasma ? COR.numeroFantasma : COR.numero}
        style={{ fontVariantNumeric: "tabular-nums" }}
      >
        {n}
      </text>
    </g>
  );

  // Destaque da coluna na técnica.
  const md = medidas(n);
  const topo = tec.sup ? tec.fy - md.rl * k - 4 : tec.ny - fs;
  const fim = tec.sup ? tec.ny + fs : tec.fy + md.rl * k + 4;
  const coluna = selecionado && !estatico && (
    <rect x={tec.x0 + 1} y={topo} width={tec.x1 - tec.x0 - 2} height={fim - topo} rx={6} fill={COR.selecao} {...props(false, undefined, tecOn ? 0.1 : 0)} pointerEvents="none" />
  );

  return (
    <g className="odonto-dente" data-fdi={n} data-fantasma={fantasma ? "1" : undefined}>
      {coluna}
      {frontalEl}
      {oclusalEl}
      {rotuloEl}
      {numeroEl}
    </g>
  );
});

function hexagono(r: number): string {
  let d = "";
  for (let i = 0; i < 6; i++) {
    const a = (Math.PI / 3) * i + Math.PI / 6;
    d += `${i ? "L" : "M"}${(Math.cos(a) * r).toFixed(2)},${(Math.sin(a) * r).toFixed(2)}`;
  }
  return d + "Z";
}

function Implante({ F, sw, id, k }: { F: Frontal; sw: number; id: string; k: number }) {
  const topo = -0.6 * k;
  const fim = -F.rl * 0.86;
  const w0 = Math.max(F.c * 1.25, 3.6 * k) / 2;
  const w1 = w0 * 0.68;
  const passo = 1.15 * k;
  const roscas: ReactNode[] = [];
  for (let y = topo - passo * 0.6, i = 0; y > fim + passo * 0.4; y -= passo, i++) {
    const t = (topo - y) / (topo - fim);
    const w = w0 + (w1 - w0) * t;
    roscas.push(<path key={i} d={`M${-w - 1.4},${y + passo * 0.25}L${w + 1.4},${y - passo * 0.25}`} stroke={COR.implanteEscuro} strokeWidth={sw * 0.9} strokeLinecap="round" />);
  }
  return (
    <g className="odonto-surge">
      <path d={`M${-w0},${topo}L${w0},${topo}L${w1},${fim}Q0,${fim - w1 * 0.9} ${-w1},${fim}Z`} fill={`url(#${id}-tit)`} stroke={COR.implanteEscuro} strokeWidth={sw} strokeLinejoin="round" />
      {roscas}
      <path d={`M${-F.c * 0.55},0L${F.c * 0.55},0L${w0 * 0.8},${topo}L${-w0 * 0.8},${topo}Z`} fill="#b8c0ca" stroke={COR.implanteEscuro} strokeWidth={sw * 0.8} />
    </g>
  );
}

// ---- conectores do pôntico ----

function Conectores({ doc, lay, vista, estatico, k }: { doc: SicroOdontoDoc; lay: Layouts; vista: VistaOdonto; estatico: boolean; k: number }) {
  const a = arcadas(doc);
  const els: ReactNode[] = [];
  for (const fila of [a.superior, a.inferior]) {
    fila.forEach((n, i) => {
      const r = doc.dentes[String(n)];
      if (!r?.estados.includes("pontico")) return;
      const c = corProtese(r.material);
      for (const j of [i - 1, i + 1]) {
        const v = fila[j];
        if (v == null) continue;
        // Mesma ponte de um lado e do outro: desenha uma vez só.
        if (j < i && doc.dentes[String(v)]?.estados.includes("pontico")) continue;
        const pt = lay.tec.poses.get(n);
        const vt = lay.tec.poses.get(v);
        const pb = lay.boca.poses.get(n);
        const vb = lay.boca.poses.get(v);
        if (!pt || !vt || !pb || !vb) continue;
        const ch = Math.min(medidas(n).ch, medidas(v).ch) * k;
        const y = pt.fy + pt.sy * ch * 0.45;
        const h = Math.max(3, ch * 0.24);
        els.push(
          <g key={`${n}-${v}`} className="odonto-surge">
            <g {...props(estatico, undefined, vista === "tecnica" ? 1 : 0)}>
              <rect x={Math.min(pt.fx, vt.fx)} y={y - h / 2} width={Math.abs(vt.fx - pt.fx)} height={h} rx={h / 2} fill={c.escuro} stroke={c.borda} strokeWidth={1} />
              <line x1={pt.ox} y1={pt.oy} x2={vt.ox} y2={vt.oy} stroke={c.borda} strokeWidth={Math.max(2.4, k * 0.6)} strokeLinecap="round" />
            </g>
            <g {...props(estatico, undefined, vista === "boca" ? 1 : 0)}>
              <line x1={pb.ox} y1={pb.oy} x2={vb.ox} y2={vb.oy} stroke={c.borda} strokeWidth={Math.max(3, k * pb.esc * 0.9)} strokeLinecap="round" />
            </g>
          </g>,
        );
      }
    });
  }
  return <g pointerEvents="none">{els}</g>;
}

// ---- fundos ----

function FundoTecnica({ lay, o, estatico, k }: { lay: Layouts; o: number; estatico: boolean; k: number }) {
  const fs = Math.max(9, Math.min(13, k * 2.1));
  return (
    <g {...props(estatico, undefined, o)} pointerEvents="none">
      {lay.tec.faixas.map((f, i) => (
        <g key={i} stroke={COR.guia} strokeWidth={1}>
          <line x1={f.x0 - 6} x2={f.x1 + 6} y1={f.ySep} y2={f.ySep} />
          <line x1={lay.tec.meio} x2={lay.tec.meio} y1={f.y0} y2={f.y1} strokeDasharray="3 4" />
          <text x={f.x0 - 10} y={f.ySep} textAnchor="end" dominantBaseline="central" fontFamily={FONTE} fontSize={fs} fontWeight={700} fill="#94a3b8" stroke="none">
            D
          </text>
          <text x={f.x1 + 10} y={f.ySep} textAnchor="start" dominantBaseline="central" fontFamily={FONTE} fontSize={fs} fontWeight={700} fill="#94a3b8" stroke="none">
            E
          </text>
        </g>
      ))}
    </g>
  );
}

function FundoBoca({ lay, o, estatico, k }: { lay: Layouts; o: number; estatico: boolean; k: number }) {
  const b = lay.boca;
  const fs = Math.max(9, Math.min(13, k * 2.1));
  const meioY = (b.ySup + b.yInf) / 2;
  return (
    <g {...props(estatico, undefined, o)} pointerEvents="none">
      {/* Assoalho da boca entre as arcadas: sem ele sobra uma faixa branca entre os molares. */}
      <rect
        x={b.conteudo.x + b.conteudo.w * 0.12}
        y={b.ySup + 12}
        width={b.conteudo.w * 0.76}
        height={Math.max(0, b.yInf - b.ySup - 24)}
        rx={b.conteudo.w * 0.3}
        fill={COR.palato}
      />
      {[
        [b.gengivaSup, b.larguraGengiva.sup],
        [b.gengivaInf, b.larguraGengiva.inf],
      ].map(([d, w], i) => (
        <g key={i}>
          <path d={`${d}Z`} fill={COR.palato} />
          <path d={d as string} fill="none" stroke={COR.gengivaBorda} strokeWidth={(w as number) + 3} strokeLinecap="round" strokeLinejoin="round" />
          <path d={d as string} fill="none" stroke={COR.gengiva} strokeWidth={w as number} strokeLinecap="round" strokeLinejoin="round" />
        </g>
      ))}
      <text x={b.conteudo.x - 4} y={meioY} textAnchor="end" dominantBaseline="central" fontFamily={FONTE} fontSize={fs} fontWeight={700} fill="#94a3b8">
        D
      </text>
      <text x={b.conteudo.x + b.conteudo.w + 4} y={meioY} textAnchor="start" dominantBaseline="central" fontFamily={FONTE} fontSize={fs} fontWeight={700} fill="#94a3b8">
        E
      </text>
    </g>
  );
}

// ---- o desenho ----

export interface DesenhoProps {
  doc: SicroOdontoDoc;
  lay: Layouts;
  vista: VistaOdonto;
  /** Prefixo dos ids (gradientes e recortes). */
  id: string;
  selecionado?: number | null;
  estatico?: boolean;
}

export function OdontoDesenho({ doc, lay, vista, id, selecionado = null, estatico = false }: DesenhoProps) {
  const k = lay.tec.k;
  const boca = new Set(dentesNaBoca(doc));
  const todos = new Set<number>([...lay.tec.poses.keys(), ...lay.boca.poses.keys()]);
  const dentes = [...todos].sort((a, b) => Number(boca.has(a)) - Number(boca.has(b)) || a - b);
  return (
    <g>
      <Defs id={id} />
      <FundoTecnica lay={lay} o={vista === "tecnica" ? 1 : 0} estatico={estatico} k={k} />
      <FundoBoca lay={lay} o={vista === "boca" ? 1 : 0} estatico={estatico} k={k} />
      <Conectores doc={doc} lay={lay} vista={vista} estatico={estatico} k={k} />
      {dentes.map((n) => {
        const par = ehDeciduo(n) ? posicaoDe(n) : deciduoDa(n);
        const tec = lay.tec.poses.get(n) ?? (par != null ? lay.tec.poses.get(par) : undefined);
        const bc = lay.boca.poses.get(n) ?? (par != null ? lay.boca.poses.get(par) : undefined) ?? tec;
        if (!tec || !bc) return null;
        // Fora da técnica na permanente: o decíduo só existe escondido.
        if (estatico && vista === "tecnica" && !lay.tec.poses.has(n)) return null;
        if (estatico && vista === "boca" && !boca.has(n)) return null;
        return (
          <Dente
            key={n}
            n={n}
            reg={doc.dentes[String(n)]}
            k={k}
            id={id}
            vista={vista}
            tec={tec}
            boca={bc}
            fantasma={!boca.has(n)}
            naTecnica={lay.tec.poses.has(n)}
            selecionado={selecionado === n}
            estatico={estatico}
          />
        );
      })}
    </g>
  );
}
