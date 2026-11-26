/**
 * Regras puras de "O que entra" (revisão do T2): a leitura que o editor reabre de uma entrada gravada, a origem
 * gravada que fica no editor mesmo sem oferta no caso e o código do erro de uma ação.
 */

import { describe, expect, it } from "vitest";
import type { EntradaVinculada, ProcCroqui } from "@domain/reconstrucao";
import { fixtures } from "../testeFixtures";
import { codigoDe, leituraGravada, origensDisponiveis } from "./entrada";

const doc = fixtures.calculo();
const d = doc.entradas.find((e) => e.chave === "d")!; // croqui descontado, normal 27,5
const copia = d.procedencia as { tipo: "croqui" } & ProcCroqui;
const comD = (e: Partial<EntradaVinculada>): EntradaVinculada => ({ ...d, ...e });
const tracado = { ...copia, medida: { tipo: "tracado" as const } };

describe("leituraGravada", () => {
  it("croqui: o valor lido sai do fixo, da média da normal ou do traçado sem desconto; nunca do traçado descontado", () => {
    expect(leituraGravada(comD({ distribuicao: { tipo: "fixo", valor: 27.5 } }))?.distribuicao).toEqual({ tipo: "fixo", valor: 27.5 });
    expect(leituraGravada(d)?.distribuicao).toEqual({ tipo: "fixo", valor: 27.5 });
    const faixa = { tipo: "uniforme" as const, min: 29, max: 31 };
    expect(leituraGravada(comD({ distribuicao: faixa, procedencia: tracado }))?.distribuicao).toEqual({ tipo: "fixo", valor: copia.tracado_m });
    // descontado: T não é o valor lido (L = T − e) e o front não faz a conta
    expect(leituraGravada(comD({ distribuicao: faixa }))).toBeNull();
    expect(leituraGravada(comD({ distribuicao: { tipo: "triangular", min: 26, moda: 27.5, max: 29 } }))).toBeNull();
  });

  it("vídeo sem intervalo útil: o valor gravado da medida", () => {
    const lida = fixtures.lidas()[3]!; // velocidade sem intervalo, 68 km/h
    const e: EntradaVinculada = { chave: "v_f", item: 0, ...lida, distribuicao: { tipo: "normal", media: 68, desvio: 2, min: null, max: null } };
    expect(leituraGravada(e)?.distribuicao).toEqual({ tipo: "fixo", valor: 68 });
  });
});

describe("origensDisponiveis", () => {
  it("a origem gravada fica no editor mesmo sem nada para escolher no caso", () => {
    const desc = fixtures.modelos()[0]!.entradas.find((e) => e.chave === "d")!;
    const vazio = { croquis: [], medidas: null, biblioteca: null };
    expect(origensDisponiveis(desc, vazio)).toEqual(["informado"]);
    expect(origensDisponiveis(desc, vazio, "croqui")).toEqual(["croqui", "informado"]);
  });
});

describe("codigoDe", () => {
  it("lê o SicroError e o Error(\"<código>: …\"); recusa por ocupado não é erro", () => {
    expect(codigoDe({ kind: "validation", message: "validation error: origem_invalida: marcas" })).toBe("origem_invalida");
    expect(codigoDe(new Error("nao_implementado: reconstrucaoStore.lerOrigem"))).toBe("nao_implementado");
    expect(codigoDe(new Error("ocupado"))).toBeNull();
  });
});
