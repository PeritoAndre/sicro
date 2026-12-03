// Casos para o porte em Rust do LUPA (nucleo/src/croqui_planta): paredes, cômodos, aberturas, vestígios e medidas
// têm de sair iguais. GERAR_CASOS=1 regrava; sem ela, o teste confere que os arquivos ainda batem com este código.
// Ids são aleatórios: saem renumerados na ordem das listas (n0, w0, o0…).

import { existsSync, readFileSync, writeFileSync } from "node:fs";
import path from "node:path";
import { describe, expect, it } from "vitest";
import { fitSheetToContent } from "../../editor/actions";
import { autoDims } from "../dims";
import { evidenceMeasures, measureText, nextEvidenceLabel, relabelAll } from "../evidence";
import { clampT0, newOpening, openingDrawing } from "../openings";
import { builtArea, createRoomAt, nextRoomName, roomGeometry } from "../rooms";
import { EVIDENCE_TIPOS, emptyPlanta, OPENING_DEFAULTS, sheetSize, type EvidenceTipo, type OpeningKind, type SicroPlantaDoc } from "../schema";
import { PERSON_PRIMS, PERSON_SIZE, SYMBOLS } from "../symbols";
import { addWall, deleteWalls, wallGeometry, wallGeometryFull } from "../walls";

const TOL = 0.05;

/** Ids renumerados por lista, e as referências junto. */
export function canon(d: SicroPlantaDoc): SicroPlantaDoc {
  const m = new Map<string, string>();
  const ren = (l: { id: string }[], p: string) => l.forEach((x, i) => m.set(x.id, `${p}${i}`));
  ren(d.nodes, "n");
  ren(d.walls, "w");
  ren(d.openings, "o");
  ren(d.rooms, "r");
  ren(d.items, "i");
  ren(d.evidences, "e");
  ren(d.people, "p");
  ren(d.trajectories, "t");
  ren(d.texts, "x");
  ren(d.dims, "d");
  const r = (id: string) => m.get(id) ?? id;
  const id = <T extends { id: string }>(x: T): T => ({ ...x, id: r(x.id) });
  return {
    ...d,
    nodes: d.nodes.map(id),
    walls: d.walls.map((w) => ({ ...id(w), a: r(w.a), b: r(w.b) })),
    openings: d.openings.map((o) => ({ ...id(o), wall: r(o.wall) })),
    rooms: d.rooms.map(id),
    items: d.items.map(id),
    evidences: d.evidences.map((e) => ({ ...id(e), points: e.points.map(r) })),
    people: d.people.map(id),
    trajectories: d.trajectories.map(id),
    texts: d.texts.map(id),
    dims: d.dims.map(id),
  };
}

type Op =
  | ["comodo", number, number, number, number, number]
  | ["parede", number, number, number, number, number, string]
  | ["abertura", number, string, number, number]
  | ["apagar", number[]]
  | ["vestigio", number, number, string, string]
  | ["rotulos", "letra" | "numero"]
  | ["enquadrar"];

function aplicar(d: SicroPlantaDoc, op: Op): SicroPlantaDoc {
  switch (op[0]) {
    case "comodo": {
      const [, x0, y0, x1, y1, t] = op;
      const pts = [{ x: x0, y: y0 }, { x: x1, y: y0 }, { x: x1, y: y1 }, { x: x0, y: y1 }];
      for (let i = 0; i < 4; i++) d = addWall(d, pts[i]!, pts[(i + 1) % 4]!, { thickness: t, kind: "parede" }, TOL).doc;
      return createRoomAt(d, { x: (x0 + x1) / 2, y: (y0 + y1) / 2 }, nextRoomName(d)).doc;
    }
    case "parede":
      return addWall(d, { x: op[1], y: op[2] }, { x: op[3], y: op[4] }, { thickness: op[5], kind: op[6] as "parede" }, TOL).doc;
    case "abertura": {
      const w = d.walls[op[1] % d.walls.length];
      if (!w) return d;
      const g = wallGeometry(d).get(w.id);
      if (!g) return d;
      const kind = op[2] as OpeningKind;
      const width = OPENING_DEFAULTS[kind].width;
      const along = op[3] * g.frame.L;
      const t0 = clampT0(g, Math.round((along - width / 2) / 0.05) * 0.05, width);
      return { ...d, openings: [...d.openings, newOpening(kind, w.id, t0, op[4] as 1 | -1)] };
    }
    case "apagar":
      return deleteWalls(d, op[1].map((i) => d.walls[i % Math.max(1, d.walls.length)]?.id ?? ""));
    case "vestigio":
      return { ...d, evidences: [...d.evidences, { id: `e${d.evidences.length}x`, label: nextEvidenceLabel(d), tipo: op[3] as EvidenceTipo, descricao: "", x: op[1], y: op[2], measure: op[4] as "paredes", show_measure: false, points: [] }] };
    case "rotulos":
      return relabelAll(d, op[1]);
    case "enquadrar":
      return fitSheetToContent(d);
  }
}

function gerarCasos() {
  let semente = 20261204;
  const rnd = () => ((semente = (semente * 1103515245 + 12345) % 2147483648) / 2147483648);
  const num = (a: number, b: number) => Math.round((a + rnd() * (b - a)) * 100) / 100;
  const um = <T,>(l: readonly T[]): T => l[Math.floor(rnd() * l.length)]!;
  const KINDS = Object.keys(OPENING_DEFAULTS);
  const TIPOS = Object.keys(EVIDENCE_TIPOS);
  const casos = [];
  for (let c = 0; c < 40; c++) {
    let d = emptyPlanta({ planta_id: "p", occurrence_id: "41", title: "Planta 1", created_at: "C", updated_at: "U" });
    const ops: Op[] = [];
    const t = um([0.1, 0.15, 0.2, 0.25]);
    // Grade de cômodos encostados (paredes divididas), às vezes com folga.
    const xs = [num(0, 2)];
    for (let i = 0; i < 1 + Math.floor(rnd() * 3); i++) xs.push(xs[xs.length - 1]! + num(2, 5));
    const ys = [num(0, 2)];
    for (let i = 0; i < 1 + Math.floor(rnd() * 2); i++) ys.push(ys[ys.length - 1]! + num(2, 5));
    for (let i = 0; i + 1 < xs.length; i++)
      for (let j = 0; j + 1 < ys.length; j++) if (rnd() < 0.85) ops.push(["comodo", xs[i]!, ys[j]!, xs[i + 1]!, ys[j + 1]!, t]);
    const x1 = xs[xs.length - 1]!;
    const y1 = ys[ys.length - 1]!;
    if (rnd() < 0.5) ops.push(["parede", num(-1, x1 + 1), num(0, y1), num(-1, x1 + 1), num(0, y1), um([0.1, 0.15]), um(["parede", "muro", "grade"])]);
    for (let k = 0; k < 2 + Math.floor(rnd() * 5); k++) ops.push(["abertura", Math.floor(rnd() * 40), um(KINDS), num(0, 1), rnd() < 0.5 ? 1 : -1]);
    if (rnd() < 0.3) ops.push(["apagar", [Math.floor(rnd() * 40)]]);
    for (let k = 0; k < Math.floor(rnd() * 5); k++) ops.push(["vestigio", num(xs[0]!, x1), num(ys[0]!, y1), um(TIPOS), um(["paredes", "pontos"])]);
    if (rnd() < 0.2) ops.push(["rotulos", "numero"]);
    if (rnd() < 0.5) ops.push(["enquadrar"]);
    for (const op of ops) d = aplicar(d, op);
    const geo = wallGeometryFull(d);
    const wg = wallGeometry(d);
    casos.push({
      ops,
      doc: canon(d),
      comodos: roomGeometry(d).map((r) => ({ nome: r.room.name, area: r.area, inner: r.inner })),
      construida: builtArea(d),
      medidas: d.evidences.map((e) => measureText(evidenceMeasures(d, e))),
      cotas: autoDims(d),
      paredes: d.walls.map((w) => {
        const g = wg.get(w.id);
        return g ? { poly: g.poly, faceLeft: g.faceLeft, faceRight: g.faceRight, marginA: g.marginA, marginB: g.marginB } : null;
      }),
      miolos: geo.hubs.map((h) => h.poly),
      aberturas: d.openings.map((o) => {
        const w = d.walls.find((x) => x.id === o.wall);
        const g = wg.get(o.wall);
        return w && g ? openingDrawing(g, o, w.thickness) : null;
      }),
    });
  }
  const novos = (["A4", "A3"] as const).flatMap((paper) =>
    (["paisagem", "retrato"] as const).flatMap((orientation) =>
      [50, 100, 200].map((scale) => {
        const base = emptyPlanta({ planta_id: "k3v9q2m8x1za", occurrence_id: "41", title: "Planta 1", created_at: "C", updated_at: "U" });
        const { w, h } = sheetSize(paper, orientation, scale);
        return { paper, orientation, scale, doc: { ...base, sheet: { ...base.sheet, paper, orientation, scale, w, h } } };
      }),
    ),
  );
  return { casos, novos };
}

describe("casos do LUPA (planta)", () => {
  it("os arquivos batem com o código", () => {
    const dir = path.join(__dirname, "..");
    const casos = JSON.parse(JSON.stringify(gerarCasos()));
    const simbolos = JSON.parse(JSON.stringify({ simbolos: SYMBOLS, pessoas: PERSON_PRIMS, tamanho_pessoa: PERSON_SIZE }));
    const arq = path.join(dir, "casos_lupa_planta.json");
    const arqS = path.join(dir, "simbolos_lupa.json");
    if (process.env.GERAR_CASOS === "1" || !existsSync(arq)) {
      writeFileSync(arq, JSON.stringify(casos));
      writeFileSync(arqS, JSON.stringify(simbolos));
    }
    expect(JSON.parse(readFileSync(arq, "utf8"))).toEqual(casos);
    expect(JSON.parse(readFileSync(arqS, "utf8"))).toEqual(simbolos);
  });
});
