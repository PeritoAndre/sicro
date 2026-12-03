/**
 * Uma vista da prancha: arte de fundo, regiões (dica e clique), lesões desenhadas recortadas pela silhueta,
 * números e as alças da selecionada (pontas, tamanho, giro). Local de crime: incisa e sulco se arrastam do
 * início ao fim; escoriação e queimadura se contornam. Necropsia: o achado é um número no ponto.
 */

import { useMemo, useRef, useState } from "react";
import { ARRASTO, AREA, LINEAR, padrao, pontas, reavaliarRegiao, tipoLesao, type MarcaML, type Vista } from "../modelo";
import { urlDaPrancha } from "./arte";
import { COR_ACHADO, COR_NUMERO, COR_SELECAO, DEFESA_RE, lugarDoNumero, raio, raioDoAchado, svgDaLesao } from "./marcas";

interface Props {
  vista: Vista;
  /** Todas as marcas do documento (número = posição + 1); só as desta vista aparecem. */
  marcas: MarcaML[];
  sel: number | null;
  /** Tipo do clique (null: só leitura). */
  tipo: string | null;
  /** Tamanho na tela (px). */
  largura: number;
  altura: number;
  aoCriar?: (m: MarcaML) => void;
  aoTrocar?: (n: number, m: MarcaML) => void;
  aoSelecionar?: (n: number | null) => void;
  aoDica?: (t: string | null) => void;
}

type Arrasto =
  | { k: "mover"; n: number | null; m: MarcaML; dx: number; dy: number; x0: number; y0: number }
  | { k: "novoLin"; n: null; m: MarcaML; x0: number; y0: number }
  | { k: "novaArea"; n: null; m: MarcaML; pts: [number, number][] }
  | { k: "alca"; n: number; m: MarcaML; h: string; ini: MarcaML };

const clonar = (m: MarcaML): MarcaML => ({ ...m, p: { ...m.p }, med: { ...m.med }, pts: m.pts?.map((q) => [q[0], q[1]] as [number, number]) });
const REDONDAS = new Set(["faf_entrada", "faf_saida", "perfurocontusa", "outro"]);

function definirArea(m: MarcaML, pts: [number, number][]): void {
  let cx = 0;
  let cy = 0;
  for (const [x, y] of pts) {
    cx += x;
    cy += y;
  }
  cx /= pts.length;
  cy /= pts.length;
  m.x = cx;
  m.y = cy;
  m.rot = 0;
  m.pts = pts.map(([x, y]) => [x - cx, y - cy]);
  let mx = 0;
  let my = 0;
  for (const [x, y] of m.pts) {
    mx = Math.max(mx, Math.abs(x));
    my = Math.max(my, Math.abs(y));
  }
  m.p.rx = mx;
  m.p.ry = my;
}

function moverAlca(a: Extract<Arrasto, { k: "alca" }>, x: number, y: number): void {
  const m = a.m;
  const ini = a.ini;
  const p = m.p as Record<string, number>;
  const ip = ini.p as Record<string, number>;
  const ang = (ini.rot * Math.PI) / 180;
  const lx = (x - ini.x) * Math.cos(ang) + (y - ini.y) * Math.sin(ang);
  const ly = -(x - ini.x) * Math.sin(ang) + (y - ini.y) * Math.cos(ang);
  if (a.h === "p1" || a.h === "p2") {
    const [q1, q2] = pontas(ini);
    const fixo = a.h === "p1" ? q2 : q1;
    const [s, e] = a.h === "p1" ? [[x, y] as const, fixo] : [fixo, [x, y] as const];
    m.x = (s[0] + e[0]) / 2;
    m.y = (s[1] + e[1]) / 2;
    p.comp = Math.max(3, Math.hypot(e[0] - s[0], e[1] - s[1]));
    m.rot = (Math.atan2(e[1] - s[1], e[0] - s[0]) * 180) / Math.PI;
  } else if (a.h === "rot") {
    m.rot = (Math.atan2(y - ini.y, x - ini.x) * 180) / Math.PI + 90;
  } else if (a.h === "tam") {
    p.d = Math.max(2, (Math.abs(lx) * 2) / (m.tipo === "faf_entrada" || m.tipo === "outro" ? 1 : 1.6));
    if (m.tipo === "faf_entrada" && ip.raio_tat) p.raio_tat = (ip.raio_tat * p.d) / ip.d!;
  } else if (a.h === "rx") {
    if (ini.pts) {
      const k = Math.max(0.15, Math.abs(lx) / ip.rx!);
      m.pts = ini.pts.map(([px, py]) => [px * k, py]);
      p.rx = ip.rx! * k;
    } else if (m.tipo === "mordedura") p.larg = Math.max(4, Math.abs(lx) * 2);
    else p.rx = Math.max(2, Math.abs(lx));
  } else if (a.h === "ry") {
    if (ini.pts) {
      const k = Math.max(0.15, Math.abs(ly) / ip.ry!);
      m.pts = ini.pts.map(([px, py]) => [px, py * k]);
      p.ry = ip.ry! * k;
    } else if (m.tipo === "mordedura") p.alt = Math.max(2, (Math.abs(ly) - p.larg! * 0.14) * 2);
    else p.ry = Math.max(2, Math.abs(ly));
  }
}

function Alcas({ m, u }: { m: MarcaML; u: number }) {
  const p = m.p as Record<string, number>;
  const a = (m.rot * Math.PI) / 180;
  const ca = Math.cos(a);
  const sa = Math.sin(a);
  const P = (lx: number, ly: number): [number, number] => [m.x + lx * ca - ly * sa, m.y + lx * sa + ly * ca];
  const bola = (h: string, [x, y]: [number, number], tit: string) => (
    <circle key={h} data-alca={h} cx={x} cy={y} r={5.5 * u} fill="#fff" stroke={COR_SELECAO} strokeWidth={1.8 * u} style={{ cursor: h === "rot" ? "grab" : "pointer" }}>
      <title>{tit}</title>
    </circle>
  );
  const tra = { stroke: COR_SELECAO, strokeWidth: u, strokeDasharray: `${4 * u} ${3 * u}`, fill: "none" };
  const r = raio(m);
  const pad = 5 * u;
  if (LINEAR.has(m.tipo)) {
    const [q1, q2] = pontas(m);
    return (
      <g>
        <line x1={q1[0]} y1={q1[1]} x2={q2[0]} y2={q2[1]} {...tra} opacity={0.8} />
        {bola("p1", q1, m.tipo === "incisa" ? "Início" : "Extremidade")}
        {bola("p2", q2, m.tipo === "incisa" ? "Fim (cauda)" : "Extremidade")}
      </g>
    );
  }
  if (REDONDAS.has(m.tipo)) {
    const top0 = P(0, -r - pad);
    const top1 = P(0, -r - 18 * u);
    return (
      <g>
        <circle cx={m.x} cy={m.y} r={r + pad} {...tra} />
        {bola("tam", P(m.tipo === "faf_entrada" || m.tipo === "outro" ? p.d! / 2 + pad : p.d! * 0.8 + pad, 0), "Tamanho")}
        <line x1={top0[0]} y1={top0[1]} x2={top1[0]} y2={top1[1]} stroke={COR_SELECAO} strokeWidth={u} />
        {bola("rot", top1, "Girar")}
      </g>
    );
  }
  const rx = m.tipo === "mordedura" ? p.larg! / 2 : (p.rx ?? r);
  const ry = m.tipo === "mordedura" ? p.alt! / 2 + p.larg! * 0.14 : (p.ry ?? r);
  const t0 = P(0, -ry - pad);
  const t1 = P(0, -ry - 20 * u);
  return (
    <g>
      <ellipse cx={m.x} cy={m.y} rx={rx + pad} ry={ry + pad} transform={`rotate(${m.rot} ${m.x} ${m.y})`} {...tra} />
      {bola("rx", P(rx + pad, 0), "Largura")}
      {bola("ry", P(0, ry + pad), "Altura")}
      <line x1={t0[0]} y1={t0[1]} x2={t1[0]} y2={t1[1]} stroke={COR_SELECAO} strokeWidth={u} />
      {bola("rot", t1, "Girar")}
    </g>
  );
}

export function VistaML({ vista, marcas, sel, tipo, largura, altura, aoCriar, aoTrocar, aoSelecionar, aoDica }: Props) {
  const svgRef = useRef<SVGSVGElement | null>(null);
  const arr = useRef<Arrasto | null>(null);
  const [rasc, setRasc] = useState<{ n: number | null; m: MarcaML } | null>(null);
  const u = vista.largura / Math.max(1, largura);
  const ext = vista.familia === "externo";
  const url = urlDaPrancha(vista.imagem);
  const cp = `sil-${vista.id}`;

  const lista = useMemo(() => {
    const out: { n: number; m: MarcaML }[] = [];
    marcas.forEach((m, i) => {
      if (m.vista !== vista.id) return;
      out.push({ n: i + 1, m: rasc && rasc.n === i + 1 ? rasc.m : m });
    });
    if (rasc && rasc.n === null) out.push({ n: marcas.length + 1, m: rasc.m });
    return out;
  }, [marcas, vista.id, rasc]);

  const marcadas = useMemo(() => new Set(lista.map((x) => x.m.regiao)), [lista]);

  const pt = (e: React.PointerEvent): [number, number] => {
    const ctm = svgRef.current?.getScreenCTM();
    if (!ctm) return [0, 0];
    const q = new DOMPoint(e.clientX, e.clientY).matrixTransform(ctm.inverse());
    return [q.x, q.y];
  };

  const onDown = (e: React.PointerEvent<SVGSVGElement>) => {
    if (e.button !== 0) return;
    const [x, y] = pt(e);
    const alvo = e.target as Element;
    const alca = alvo.closest("[data-alca]");
    const les = alvo.closest("[data-n]");
    const reg = alvo.closest("[data-regiao]");
    let a: Arrasto | null = null;
    if (alca && sel != null && marcas[sel - 1] && aoTrocar) {
      const m = clonar(marcas[sel - 1]!);
      a = { k: "alca", n: sel, m, h: alca.getAttribute("data-alca")!, ini: clonar(m) };
    } else if (les) {
      const n = Number(les.getAttribute("data-n"));
      const m0 = marcas[n - 1];
      aoSelecionar?.(n);
      if (!m0 || !aoTrocar) return;
      a = { k: "mover", n, m: clonar(m0), dx: m0.x - x, dy: m0.y - y, x0: x, y0: y };
    } else if (reg && tipo && aoCriar) {
      const regiao = reg.getAttribute("data-regiao");
      const t = ext ? tipoLesao(tipo) : null;
      const m: MarcaML = { vista: vista.id, tipo, x, y, rot: t?.rot ?? 0, p: ext ? padrao(tipo, vista.id) : {}, med: {}, regiao, seed: Math.floor(Math.random() * 1e6) };
      if (ext && ARRASTO.has(tipo)) a = { k: "novoLin", n: null, m, x0: x, y0: y };
      else if (ext && AREA.has(tipo)) a = { k: "novaArea", n: null, m, pts: [[x, y]] };
      else a = { k: "mover", n: null, m, dx: 0, dy: 0, x0: x, y0: y };
    } else {
      aoSelecionar?.(null);
      return;
    }
    arr.current = a;
    setRasc({ n: a.n, m: a.m });
    svgRef.current?.setPointerCapture(e.pointerId);
    e.preventDefault();
  };

  const onMove = (e: React.PointerEvent<SVGSVGElement>) => {
    const a = arr.current;
    if (!a) {
      const r = (e.target as Element).closest("[data-regiao]");
      aoDica?.(r ? r.getAttribute("data-nome") : null);
      return;
    }
    const [x, y] = pt(e);
    const m = a.m;
    if (a.k === "mover") {
      m.x = x + a.dx;
      m.y = y + a.dy;
    } else if (a.k === "novoLin") {
      const d = Math.hypot(x - a.x0, y - a.y0);
      if (d / u > 6) {
        m.x = (x + a.x0) / 2;
        m.y = (y + a.y0) / 2;
        m.p.comp = d;
        m.rot = (Math.atan2(y - a.y0, x - a.x0) * 180) / Math.PI;
      }
    } else if (a.k === "novaArea") {
      const ult = a.pts[a.pts.length - 1]!;
      if (Math.hypot(x - ult[0], y - ult[1]) / u > 4) a.pts.push([x, y]);
      if (a.pts.length > 4) definirArea(m, a.pts);
    } else moverAlca(a, x, y);
    setRasc({ n: a.n, m: { ...m } });
  };

  const onUp = () => {
    const a = arr.current;
    if (!a) return;
    arr.current = null;
    setRasc(null);
    const m = a.m;
    if (a.k === "novaArea" && a.pts.length <= 4) delete m.pts;
    if (a.k === "mover" && a.n !== null && m.x === marcas[a.n - 1]?.x && m.y === marcas[a.n - 1]?.y) return;
    const final = reavaliarRegiao(m);
    if (a.n === null) aoCriar?.(final);
    else aoTrocar?.(a.n, final);
  };

  const kAchado = Math.max(raioDoAchado(vista) / 13, (11 / 13) * u);

  return (
    <svg
      ref={svgRef}
      viewBox={`0 0 ${vista.largura} ${vista.altura}`}
      width={largura}
      height={altura}
      role="img"
      aria-label={vista.titulo}
      style={{ display: "block", userSelect: "none", WebkitUserSelect: "none", touchAction: "none" }}
      onPointerDown={onDown}
      onPointerMove={onMove}
      onPointerUp={onUp}
      onPointerCancel={onUp}
      onPointerLeave={() => !arr.current && aoDica?.(null)}
    >
      <defs>
        <clipPath id={cp}>
          {vista.regioes.map((r) => (
            <path key={r.id} d={r.d} />
          ))}
        </clipPath>
      </defs>
      {url && <image href={url} x={0} y={0} width={vista.largura} height={vista.altura} pointerEvents="none" />}
      <g data-ml-regioes="">
        {vista.regioes.map((r) => (
          <path
            key={r.id}
            d={r.d}
            data-regiao={r.id}
            data-nome={r.nome}
            className={`ml-regiao${(tipo === "defesa" && DEFESA_RE.test(r.nome)) || (!ext && marcadas.has(r.id)) ? " ml-regiao-ativa" : ""}`}
            fill="transparent"
            style={{ cursor: tipo ? "crosshair" : undefined }}
          />
        ))}
      </g>
      {ext ? (
        <>
          <g clipPath={`url(#${cp})`}>
            {lista.map(({ n, m }) => {
              const r = raio(m);
              let hit: React.ReactNode;
              if (LINEAR.has(m.tipo)) {
                const p = m.p as Record<string, number>;
                const hh = Math.max(m.tipo === "defesa" ? ((p.n! - 1) * p.espac!) / 2 + 3 * u : (p.larg ?? 4) / 2, 7 * u);
                hit = <rect x={-p.comp! / 2 - 4 * u} y={-hh} width={p.comp! + 8 * u} height={hh * 2} transform={`translate(${m.x} ${m.y}) rotate(${m.rot})`} fill="transparent" />;
              } else hit = <circle cx={m.x} cy={m.y} r={Math.max(r, 7 * u)} fill="transparent" />;
              return (
                <g key={n} data-n={n} style={{ cursor: aoTrocar ? "move" : "pointer" }}>
                  {hit}
                  <g dangerouslySetInnerHTML={{ __html: svgDaLesao(m, `ml${n}-${vista.id}`) }} />
                </g>
              );
            })}
          </g>
          <g pointerEvents="none">
            {lista.map(({ n, m }) => {
              const q = lugarDoNumero(m, u);
              return (
                <g key={n}>
                  <line x1={q.ox} y1={q.oy} x2={q.ex} y2={q.ey} stroke={COR_NUMERO} strokeWidth={0.9 * u} opacity={0.7} />
                  <circle cx={q.tx} cy={q.ty} r={q.r} fill={n === sel ? COR_SELECAO : COR_NUMERO} stroke="#fff" strokeWidth={1.5 * u} />
                  <text x={q.tx} y={q.ty + 3.9 * u} textAnchor="middle" fontFamily="Inter, 'Segoe UI', Arial, sans-serif" fontWeight={600} fontSize={(n > 99 ? 9 : 11) * u} fill="#fff">
                    {n}
                  </text>
                </g>
              );
            })}
          </g>
          {sel != null && aoTrocar && lista.some((x) => x.n === sel) && <Alcas m={lista.find((x) => x.n === sel)!.m} u={u} />}
        </>
      ) : (
        <g>
          {lista.map(({ n, m }) => (
            <g key={n} data-n={n} transform={`translate(${m.x} ${m.y}) scale(${kAchado})`} style={{ cursor: aoTrocar ? "move" : "pointer" }}>
              {n === sel && <circle r={19} fill="none" stroke={COR_SELECAO} strokeWidth={3} />}
              <circle r={13} fill={COR_ACHADO} stroke="#fff" strokeWidth={2.5} />
              <text y={4.6} textAnchor="middle" fontFamily="Inter, 'Segoe UI', Arial, sans-serif" fontSize={n > 99 ? 10 : 13} fontWeight={700} fill="#fff">
                {n}
              </text>
            </g>
          ))}
        </g>
      )}
    </svg>
  );
}
