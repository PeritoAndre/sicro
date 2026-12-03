// Documentos gravados pelo conector do LUPA (porte em Rust: nucleo/src/croqui_viario e croqui_planta):
// o SICRO abre sem perder nada e as contas dele batem com o que o LUPA descreveu.
// Para regravar: no LUPA, GERAR_DOC=<esta pasta>/__fixtures__ cargo test -p nucleo documento_para_o_sicro.

import { readFileSync } from "node:fs";
import path from "node:path";
import { describe, expect, it } from "vitest";
import { isParityRoad, isParityRoundabout } from "./road-parity/guards";
import type { SicroObject } from "./schema";
import { coerceCroquiDoc, serializeCroquiDoc } from "./serializer";
import { traceReadouts } from "./traces";
import { fixtureReadouts } from "./fixtures";
import { personReadouts } from "./people";
import { getVehicleRealDims } from "./vehicleArt";
import { coercePlanta } from "../planta/model/schema";
import { roomGeometry, builtArea } from "../planta/model/rooms";
import { evidenceMeasures, measureText } from "../planta/model/evidence";
import { wallGeometry } from "../planta/model/walls";

const ler = (nome: string) => JSON.parse(readFileSync(path.join(__dirname, "__fixtures__", nome), "utf8")) as Record<string, unknown>;

describe("documento do LUPA (trânsito)", () => {
  const raw = ler("lupa_transito.json");
  const doc = coerceCroquiDoc(raw);

  it("abre e volta igual", () => {
    const { updated_at: _a, ...ida } = serializeCroquiDoc(doc) as unknown as Record<string, unknown>;
    const { updated_at: _b, ...volta } = raw;
    expect(ida).toEqual(volta);
    expect(doc.objects.length).toBe((raw.objects as unknown[]).length);
  });

  it("os objetos são os do editor", () => {
    const ppm = doc.scale!.px_per_m;
    const tipos = new Set(doc.objects.map((o) => o.kind));
    for (const k of ["road_parity", "vehicle", "person", "trace", "fixture", "line", "measurement", "text"]) expect(tipos.has(k as SicroObject["kind"])).toBe(true);
    for (const o of doc.objects) {
      expect(o.id).toBeTruthy();
      expect(o.layer_id).toBe("layer_objects");
      if (o.kind === "road_parity") expect(isParityRoad(o)).toBe(true);
      if (o.kind === "roundabout_parity") expect(isParityRoundabout(o)).toBe(true);
      if (o.kind === "vehicle") {
        const dims = getVehicleRealDims(o.body_type!)!;
        expect(o.width).toBeCloseTo(dims.lengthM * ppm, 9);
        expect(o.height).toBeCloseTo(dims.widthM * ppm, 9);
      }
      if (o.kind === "trace") for (const [, v] of traceReadouts(o, ppm).rows) expect(v).not.toMatch(/NaN/);
      if (o.kind === "fixture") for (const [, v] of fixtureReadouts(o, ppm).rows) expect(v).not.toMatch(/NaN/);
      if (o.kind === "person") for (const [, v] of personReadouts(o)) expect(v).not.toMatch(/NaN/);
    }
    const frenagem = doc.objects.find((o) => o.kind === "trace" && o.subtype === "frenagem")!;
    expect(traceReadouts(frenagem as never, ppm).rows[0]).toEqual(["Comprimento das marcas", "7,5 m"]);
  });
});

describe("documento do LUPA (planta)", () => {
  const raw = ler("lupa_planta.json");
  const meta = { planta_id: String(raw.planta_id), occurrence_id: String(raw.occurrence_id), title: String(raw.title) };
  const doc = coercePlanta(raw, meta);

  it("abre e volta igual", () => {
    expect(doc).toEqual(raw);
  });

  it("cômodos, paredes e medidas", () => {
    const g = roomGeometry(doc);
    expect(g.map((r) => [r.room.name, Number(r.area.toFixed(6))])).toEqual([
      ["Sala", 15.75],
      ["Quarto", 11.2],
    ]);
    expect(doc.walls.length).toBe(7);
    expect(wallGeometry(doc).size).toBe(7);
    expect(builtArea(doc)).toBeGreaterThan(26.95);
    for (const e of doc.evidences) expect(measureText(evidenceMeasures(doc, e))).toMatch(/m da (parede|canto)/);
    for (const o of doc.openings) expect(doc.walls.some((w) => w.id === o.wall)).toBe(true);
  });
});
