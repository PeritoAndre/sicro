// Casos para o porte em Rust do LUPA (nucleo/src/croqui_viario): objetos novos, rótulos, leituras e a folha
// nova têm de sair iguais. GERAR_CASOS=1 regrava; sem ela, o teste confere que o arquivo ainda bate com este código.
// Ids e sementes são aleatórios: saem como "ID" e 0.

import { existsSync, readFileSync, writeFileSync } from "node:fs";
import path from "node:path";
import { describe, expect, it } from "vitest";
import { makeArea, makeLine, makeMarker, makeMeasurement, makeText, makeVehicle, MARKER_STYLES } from "./factories";
import { makeFixture, FIXTURE_SPECS, FIXTURE_SUBTYPES, fixtureReadouts } from "./fixtures";
import { folhaEmBranco, folhaEmPx } from "./novoCroqui";
import { makePerson, personApplyPose, personReadouts, PERSON_POSES, PERSON_POSICOES } from "./people";
import { makeParityRoad, makeParityRoundabout } from "./road-parity/factories";
import { nextRoundaboutLabel, nextVehicleLabel, roadToolToParityPreset } from "./rotulosEPresets";
import type { LineSubtype, SicroObject, SicroPoint, SicroTraceObject, VehicleBodyType } from "./schema";
import { coerceCroquiDoc, serializeCroquiDoc } from "./serializer";
import { fatorDaFolha } from "./tamanhos";
import { ARMA_MODELOS, makeTrace, SANGUE_TIPOS, TRACE_FLUIDOS, TRACE_SPECS, TRACE_SUBTYPES, traceReadouts } from "./traces";
import { PESSOA_ART, VEHICLE_ART } from "./vehicleArt";
import { envelopeVazio } from "../hospedeiro/web";

const sem = <T extends object>(o: T): T => {
  const c = { ...o } as Record<string, unknown>;
  if ("id" in c) c.id = "ID";
  if ("seed" in c) c.seed = 0;
  return c as T;
};

const P = (x: number, y: number): SicroPoint => ({ x, y });
const LINHAS: LineSubtype[] = ["road", "r1", "r2", "lane", "freehand", "arrow", "sidewalk", "lane_separator", "canteiro", "acostamento", "trajetoria", "callout"];
const FERRAMENTAS_DE_VIA = ["road_urban", "road_avenue", "road_highway", "road_dirt", "road_parking", "road_x"];

function gerarCasos() {
  let semente = 20261203;
  const rnd = () => ((semente = (semente * 1103515245 + 12345) % 2147483648) / 2147483648);
  const num = (a: number, b: number) => Math.round((a + rnd() * (b - a)) * 1000) / 1000;
  const corpos = [...Object.keys(VEHICLE_ART), "other"] as VehicleBodyType[];

  const veiculos = corpos.flatMap((b) => [null, 87, 116.9].map((ppm) => ({ body: b, ppm, x: num(0, 3000), y: num(0, 3000), label: `V${1 + Math.floor(rnd() * 9)}`, obj: sem(makeVehicle(P(0, 0), "V", b, ppm)) })));
  for (const v of veiculos) v.obj = sem(makeVehicle(P(v.x, v.y), v.label, v.body, v.ppm));
  const dims = Object.fromEntries(Object.entries(VEHICLE_ART).map(([k, v]) => [k, { widthM: v!.widthM, lengthM: v!.lengthM, recolorable: v!.recolorable }]));

  const linhas = LINHAS.map((s) => {
    const a = P(num(0, 900), num(0, 900));
    const b = P(num(0, 900), num(0, 900));
    return { subtype: s, a, b, obj: sem(makeLine(a, b, s)) };
  });
  const textos = [0, 1, 2].map(() => {
    const p = P(num(0, 900), num(0, 900));
    return { p, text: `Nota ${num(0, 9)}`, obj: sem(makeText(p, `Nota ${num(0, 9)}`)) };
  });
  for (const t of textos) t.obj = sem(makeText(t.p, t.text));
  const cotas = [0, 1].map(() => {
    const a = P(num(0, 900), num(0, 900));
    const b = P(num(0, 900), num(0, 900));
    return { a, b, obj: sem(makeMeasurement(a, b)) };
  });
  const areas = [{ pts: [P(0, 0), P(10, 0), P(10, 8)], label: "Área A", obj: sem(makeArea([P(0, 0), P(10, 0), P(10, 8)], "Área A")) }];
  const marcadores = (["collision_x", "body", "pedestre_m_dorsal", "poste", "debris"] as const).map((s) => ({ subtype: s, ppm: 50, obj: sem(makeMarker(P(10, 20), s, undefined, 50)) }));

  const vias = FERRAMENTAS_DE_VIA.flatMap((t) => {
    const preset = roadToolToParityPreset(t);
    const a = P(num(0, 60), num(0, 60));
    const b = P(num(0, 60), num(0, 60));
    const casos = [{ tool: t, a, b, opts: preset ?? {}, obj: sem(makeParityRoad(a.x, a.y, b.x, b.y, preset ?? {})) }];
    const opts = { ...(preset ?? {}), cx1: num(0, 60), cy1: num(0, 60), cx2: num(0, 60), cy2: num(0, 60), largura_m: num(-5, 40), label: "Rua A" };
    casos.push({ tool: t, a, b, opts, obj: sem(makeParityRoad(a.x, a.y, b.x, b.y, opts)) });
    return casos;
  });
  const presets = Object.fromEntries(FERRAMENTAS_DE_VIA.map((t) => [t, roadToolToParityPreset(t)]));
  const rotatorias = [
    [10, 12, 15, 7],
    [3, 4, 1, 7],
    [3, 4, 200, 20],
    [3, 4, 6, 9],
    [3, 4, 9, undefined],
  ].map(([cx, cy, r, l]) => {
    const opts = l === undefined ? {} : { largura_m: l, label: "Rotatória 1" };
    return { cx, cy, r, opts, obj: sem(makeParityRoundabout(cx!, cy!, r!, opts)) };
  });

  const vestigios = TRACE_SUBTYPES.flatMap((s) =>
    [42, 117.3].map((ppm) => {
      const p0 = P(num(0, 2000), num(0, 2000));
      const p1 = P(num(0, 2000), num(0, 2000));
      return { subtype: s, p0, p1, ppm, obj: sem(makeTrace(s, p0, p1, ppm)) };
    }),
  );
  // Leituras do Inspector com parâmetros variados (o conector mostra as mesmas).
  const leituras = TRACE_SUBTYPES.flatMap((s) =>
    [0, 1, 2].map(() => {
      const ppm = num(20, 120);
      const o: SicroTraceObject = makeTrace(s, P(num(0, 2000), num(0, 2000)), P(num(0, 2000), num(0, 2000)), ppm);
      o.bend = num(-3, 3) * ppm;
      const spec = TRACE_SPECS[s];
      for (const p of spec.params) {
        if (p.k === "bend") continue;
        if (p.t === "range") o.params[p.k] = Math.round(num(p.min, p.max) / p.step) * p.step;
        else if (p.t === "seg") o.params[p.k] = p.opts[Math.floor(rnd() * p.opts.length)]![0];
        else if (p.t === "chk") o.params[p.k] = rnd() < 0.5;
      }
      return { obj: sem(o), ppm, rows: traceReadouts(o, ppm) };
    }),
  );

  const elementos = FIXTURE_SUBTYPES.flatMap((s) =>
    [true, false].map((comP1) => {
      const ppm = num(20, 120);
      const p0 = P(num(0, 2000), num(0, 2000));
      const p1 = comP1 ? P(num(0, 2000), num(0, 2000)) : null;
      const o = makeFixture(s, p0, p1, ppm);
      return { subtype: s, p0, p1, ppm, obj: sem(o), rows: fixtureReadouts(o, ppm) };
    }),
  );

  const pessoas = PERSON_POSICOES.map(([pos]) => {
    const p = P(num(0, 2000), num(0, 2000));
    const o = makePerson(pos, p);
    return { posicao: pos, p, obj: sem(o), rows: personReadouts(o) };
  });
  const poses = PERSON_POSICOES.flatMap(([pos]) =>
    Object.keys(PERSON_POSES).map((k) => {
      const o = makePerson(pos, P(0, 0));
      o.perfil = rnd() < 0.5 ? "M" : "F";
      o.comp = (["magro", "medio", "robusto"] as const)[Math.floor(rnd() * 3)]!;
      o.altura_m = num(1.4, 1.95);
      o.rotation = num(0, 359);
      return { posicao: pos, pose: k, perfil: o.perfil, comp: o.comp, altura_m: o.altura_m, rotation: o.rotation, saida: personApplyPose(o, k), rows: personReadouts({ ...o, ...personApplyPose(o, k) }) };
    }),
  );

  const rotulos = [[], ["V1"], ["V1", "V2", "V4"], ["V2", "X", "V10"], ["V01", "V1"]].map((labels) => {
    const objs = labels.map((l) => ({ ...makeVehicle(P(0, 0), l, "car", null) })) as SicroObject[];
    const rot = labels.map((l) => makeParityRoundabout(0, 0, 10, { label: l.replace("V", "Rotatória ") })) as SicroObject[];
    return { labels, veiculo: nextVehicleLabel(objs), rotatoria: nextRoundaboutLabel(rot) };
  });
  const folhas = [
    [30, 40],
    [20, 20],
    [100, 100],
    [5, 2000],
    [7, 13],
    [60, 100],
  ].map(([w, h]) => ({ w, h, folha: folhaEmPx(w!, h!), fator: fatorDaFolha({ width_px: folhaEmPx(w!, h!).width_px, height_px: folhaEmPx(w!, h!).height_px }) }));
  const fatores = [
    [800, 600],
    [3508, 2631],
    [20000, 100],
    [0, 0],
  ].map(([w, h]) => ({ w, h, fator: fatorDaFolha({ width_px: w!, height_px: h! }) }));

  // Folha em branco como o LUPA cria: envelope do hospedeiro web, coerção, folha e carimbo.
  const novos = folhas.map(({ w, h }) => {
    const c = { id: "k3v9q2m8x1za", occurrence_id: "41", title: "Croqui viário 1", relative_path: "", status: "draft" as const, schema_version: "", last_export_relative_path: null, kind: "viario" as const, created_at: "2026-12-03T10:00:00.000Z", updated_at: "2026-12-03T10:00:00.000Z" };
    const doc = serializeCroquiDoc(folhaEmBranco(coerceCroquiDoc(envelopeVazio(c)), w!, h!));
    return { w, h, doc: { ...doc, updated_at: "AGORA" } };
  });

  return { veiculos, dims, linhas, textos, cotas, areas, marcadores, vias, presets, rotatorias, vestigios, leituras, elementos, pessoas, poses, rotulos, folhas, fatores, novos };
}

/** Catálogo que o conector do LUPA usa em produção (parâmetros, padrões, medidas da arte). */
function catalogo() {
  return {
    vestigios: Object.fromEntries(TRACE_SUBTYPES.map((s) => [s, TRACE_SPECS[s]])),
    elementos: Object.fromEntries(FIXTURE_SUBTYPES.map((s) => [s, FIXTURE_SPECS[s]])),
    arte: Object.fromEntries(Object.entries(VEHICLE_ART).map(([k, v]) => [k, { widthM: v!.widthM, lengthM: v!.lengthM, recolorable: v!.recolorable }])),
    pessoas_arte: Object.fromEntries(Object.entries(PESSOA_ART).map(([k, v]) => [k, { widthM: v.widthM, lengthM: v.lengthM }])),
    armas: ARMA_MODELOS,
    fluidos: TRACE_FLUIDOS,
    sangue: SANGUE_TIPOS,
    presets: Object.fromEntries(FERRAMENTAS_DE_VIA.slice(0, 5).map((t) => [t, roadToolToParityPreset(t)])),
    poses: Object.fromEntries(Object.entries(PERSON_POSES).map(([k, v]) => [k, v.nome])),
    marcadores: MARKER_STYLES,
  };
}

describe("casos do LUPA (trânsito)", () => {
  it("os arquivos batem com o código", () => {
    const arq = path.join(__dirname, "casos_lupa_transito.json");
    const arqC = path.join(__dirname, "catalogo_lupa_transito.json");
    const casos = JSON.parse(JSON.stringify(gerarCasos()));
    const cat = JSON.parse(JSON.stringify(catalogo()));
    if (process.env.GERAR_CASOS === "1" || !existsSync(arq)) {
      writeFileSync(arq, JSON.stringify(casos));
      writeFileSync(arqC, JSON.stringify(cat));
    }
    expect(JSON.parse(readFileSync(arq, "utf8"))).toEqual(casos);
    expect(JSON.parse(readFileSync(arqC, "utf8"))).toEqual(cat);
  });
});
