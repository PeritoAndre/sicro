// Gera cena-grande.json: as vias do cena-macapa (500 m) + veículos, vestígios, cotas e marcas espalhados.
// Uso: node node_modules/.pnpm/vite-node@*/node_modules/vite-node/vite-node.mjs scripts/croqui-web-demo/gerar-cena.ts
import { writeFileSync } from "node:fs";
import path from "node:path";
import cena from "../../src/modules/croqui/assets/cena-macapa.json";
import { coerceCroquiDoc, makeMarker, makeMeasurement, makeVehicle } from "../../src/modules/croqui/engine";
import { makeTrace } from "../../src/modules/croqui/engine/traces";
import type { TraceSubtype, VehicleBodyType } from "../../src/modules/croqui/engine/schema";

const PPM = 12; // px/m → folha de 6000 × 6000 px
const LADO = 500;
const W = LADO * PPM;
let semente = 7;
const acaso = () => ((semente = (semente * 16807) % 2147483647) - 1) / 2147483646;

const dx = LADO / 2 - cena.centro.x;
const dy = LADO / 2 - cena.centro.y;
type Via = Record<string, number | string | boolean | null>;
const vias = (cena.roads as Via[]).map((r) => ({
  ...r,
  ax: (r.ax as number) + dx,
  ay: (r.ay as number) + dy,
  bx: (r.bx as number) + dx,
  by: (r.by as number) + dy,
  cx1: (r.cx1 as number) + dx,
  cy1: (r.cy1 as number) + dy,
  cx2: (r.cx2 as number) + dx,
  cy2: (r.cy2 as number) + dy,
}));

// Pontos sobre as vias (em px), para os objetos caírem na pista.
const naVia = () => {
  const r = vias[Math.floor(acaso() * vias.length)]!;
  const t = acaso();
  const u = 1 - t;
  const x = u * u * u * (r.ax as number) + 3 * u * u * t * (r.cx1 as number) + 3 * u * t * t * (r.cx2 as number) + t * t * t * (r.bx as number);
  const y = u * u * u * (r.ay as number) + 3 * u * u * t * (r.cy1 as number) + 3 * u * t * t * (r.cy2 as number) + t * t * t * (r.by as number);
  return { x: x * PPM, y: y * PPM };
};

const corpos: VehicleBodyType[] = ["sedan", "hatch", "suv", "pickup", "moto", "onibus", "caminhao", "van", "vtr_pm", "bike"];
const tracos: TraceSubtype[] = ["frenagem", "derrapagem", "arrasto", "fluido", "fragmentos", "sangue"];
const objetos: unknown[] = [...vias];
for (let i = 0; i < 60; i++) {
  const p = naVia();
  objetos.push({ ...makeVehicle(p, `V${i + 1}`, corpos[i % corpos.length]!, PPM), rotation: Math.round(acaso() * 360) });
}
for (let i = 0; i < 80; i++) {
  const p = naVia();
  const a = acaso() * Math.PI * 2;
  const l = (4 + acaso() * 18) * PPM;
  objetos.push(makeTrace(tracos[i % tracos.length]!, p, { x: p.x + Math.cos(a) * l, y: p.y + Math.sin(a) * l }, PPM));
}
for (let i = 0; i < 30; i++) {
  const p = naVia();
  objetos.push(makeMeasurement(p, { x: p.x + (acaso() - 0.5) * 40 * PPM, y: p.y + (acaso() - 0.5) * 40 * PPM }));
}
for (let i = 0; i < 20; i++) objetos.push(makeMarker(naVia(), "collision_x", undefined, PPM));

const doc = coerceCroquiDoc({
  schema_version: "1",
  croqui_id: "demo",
  occurrence_id: "263",
  title: "Cena Macapá (grande)",
  canvas: { width_px: W, height_px: W, origin_x: 0, origin_y: 0, background_color: "#ffffff", grid: { enabled: true, size_px: PPM * 10, size_m: 10 }, esmaecer_fora: false },
  scale: { px_per_m: PPM },
  style: { tema: "tecnico", calcada: "nenhuma" },
  objects: objetos,
});
const saida = path.join(path.dirname(new URL(import.meta.url).pathname), "cena-grande.json");
writeFileSync(saida, JSON.stringify(doc));
console.log(`${saida}: ${doc.objects.length} objetos, folha ${W} px`);
