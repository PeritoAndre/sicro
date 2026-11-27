import { describe, expect, it } from "vitest";
import { ESQUEMA } from "@domain/reconstrucao";
import { cenarioBase, medidaPedida, MODELO_GUINADA, modeloDe, rotuloDaSaida } from "./documento";
import { CASAS, comUnidade, ENTRA, ESTACOES, GUINADA, mensagemDe, UNIDADE } from "./rotulos";
import { fixtures } from "./testeFixtures";

describe("F4: guinada (abertura)", () => {
  it("a fixture da guinada: esquema 2, duas estações, corda e flecha do mesmo vestígio", () => {
    const doc = fixtures.guinada();
    // CONTRATO: M-F5-12 (literal do esquema: a F5 lê até 3)
    expect([doc.esquema, doc.modelo_id, ESQUEMA >= 2]).toEqual([2, MODELO_GUINADA, true]);
    const croqui = doc.entradas.flatMap((e) => (e.procedencia.tipo === "croqui" ? [[e.chave, e.item, e.procedencia.medida.tipo, e.procedencia.objeto_rotulo]] : []));
    expect(croqui).toEqual([
      ["c", 0, "corda", "D1"],
      ["m", 0, "flecha", "D1"],
    ]);
    const base = cenarioBase(doc)!;
    expect(base.saidas.map((s) => `${s.chave}${s.item}`)).toEqual(["v0", "r0", "v_e0", "r1", "v_e1"]);
  });

  it("o modelo da fixture está em modelos.json, com o grupo Estação e os rótulos com item", () => {
    const modelo = modeloDe(fixtures.modelos(), fixtures.guinada())!;
    expect(modelo.grupos.map((g) => [g.chave, g.rotulo, g.min, g.max])).toEqual([["estacao", "Estação", 1, 6]]);
    expect(rotuloDaSaida(modelo, "r", 1)).toBe("Raio da trajetória · Estação 2");
    expect(fixtures.modelos().some((m) => m.id === "velocidade_critica_curva")).toBe(true);
  });

  it("a medida pedida pela entrada espelha a regra do Rust", () => {
    expect(medidaPedida(MODELO_GUINADA, "c")).toEqual({ tipo: "corda" });
    expect(medidaPedida(MODELO_GUINADA, "m")).toEqual({ tipo: "flecha" });
    expect(medidaPedida(MODELO_GUINADA, "mu")).toBeNull();
    expect(medidaPedida("frenagem_trecho_unico", "c")).toBeNull();
  });

  it("rótulos novos prontos", () => {
    expect([ENTRA.medidaCroqui.corda, ENTRA.medidaCroqui.flecha]).toEqual(["Corda", "Flecha"]);
    expect(ESTACOES.acrescentar).toBe("Acrescentar estação");
    expect([GUINADA.dentro, GUINADA.fora]).toEqual(["para dentro", "para fora"]);
    for (const c of ["flecha_pequena", "raios_nao_decrescem", "corda_curta", "premissas_da_guinada", "raio_da_marca", "atrito_transversal", "uma_estacao", "curva_sem_tombamento"])
      expect(mensagemDe(c)).not.toBe(c);
  });

  it("crítica: a flecha em cm (primeira unidade), com símbolo e casas; o rótulo da estação 1", () => {
    const modelo = modeloDe(fixtures.modelos(), fixtures.guinada())!;
    expect(modelo.entradas.find((e) => e.chave === "m")!.unidades).toEqual(["cm", "m"]);
    expect(modelo.entradas.find((e) => e.chave === "c")!.unidades).toEqual(["m"]);
    expect([UNIDADE.cm, CASAS.cm, comUnidade("35,0", "cm")]).toEqual(["cm", 1, "35,0 cm"]);
    expect(ESTACOES.inicio).toBe("início da marca");
  });
});
