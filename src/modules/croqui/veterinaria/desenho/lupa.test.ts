// Casos para o porte em Rust do LUPA (nucleo/src/veterinaria): documento novo, legenda e figura têm de sair iguais.
// GERAR_CASOS=1 regrava.
import { existsSync, readFileSync, writeFileSync } from "node:fs";
import path from "node:path";
import { describe, expect, it } from "vitest";
import { ESPECIES, coerceVetDoc, linhaDaLegenda, makeVetDoc, serializeVetDoc, vistasDaFigura, vistasDe, type MarcaVet } from "../modelo";
import { blocosDaFigura } from "./exportar";

const AGORA = "2026-12-03T00:00:00.000Z";

/** Como o NovoVeterinariaView grava: espécie e a vista escolhida. */
function novos() {
  const out: unknown[] = [];
  for (const especie of ESPECIES) {
    for (const v of [null, ...vistasDe(especie)]) {
      const doc = makeVetDoc("cid", "41", { title: "Medicina Veterinária 1", especie, vista: v?.id });
      doc.created_at = doc.updated_at = AGORA;
      out.push({ especie, vista: v?.id ?? null, doc: serializeVetDoc(doc) });
    }
  }
  return out;
}

function figuras() {
  const casos = JSON.parse(readFileSync(path.join(__dirname, "../modelo/casos_lupa.json"), "utf8")) as { especie: string; marcas: MarcaVet[] }[];
  return casos.map((c, i) => {
    const doc = coerceVetDoc({ especie: c.especie, marcas: c.marcas, exportar: i % 7 === 3 ? "atual" : "marcadas" });
    const { blocos, fim } = blocosDaFigura(doc, 40);
    return {
      doc: { especie: doc.especie, vista: doc.vista, exportar: doc.exportar, marcas: serializeVetDoc(doc).marcas },
      vistas: vistasDaFigura(doc),
      legenda: doc.marcas.map((m, k) => linhaDaLegenda(m, k + 1)),
      blocos: blocos.map((b) => ({ vista: b.vista.id, x: b.x, y: b.y, w: b.w, h: b.h, r: b.r, marcas: b.marcas })),
      fim,
    };
  });
}

describe("casos da figura para o LUPA", () => {
  it("documento novo, legenda e figura", () => {
    const arq = path.join(__dirname, "lupa_casos.json");
    const dados = { novos: novos(), figuras: figuras() };
    if (process.env.GERAR_CASOS === "1" || !existsSync(arq)) writeFileSync(arq, JSON.stringify(dados));
    expect(JSON.parse(readFileSync(arq, "utf8"))).toEqual(JSON.parse(JSON.stringify(dados)));
  });
});
