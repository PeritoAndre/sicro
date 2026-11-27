import { describe, expect, it } from "vitest";
import { ESQUEMA } from "@domain/reconstrucao";
import { GRUPO_ESTACAO_DANO, MODELO_DELTA_V, MODELO_ENERGIA, MODELO_ENERGIA_ENSAIO, modeloDe, rotuloDaSaida } from "./documento";
import { CASAS, ESTACOES_DANO, mensagemDe, ORDEM_DAS_PERGUNTAS, PERGUNTA, RIGIDEZ, UNIDADE } from "./rotulos";
import { fixtures } from "./testeFixtures";

describe("F5: energia de deformação e ΔV (abertura)", () => {
  it("as três fixtures: esquema 3, os modelos de modelos.json, sob a pergunta nova", () => {
    expect(ESQUEMA).toBe(3);
    const casos = [
      [fixtures.energia(), MODELO_ENERGIA],
      [fixtures.energiaEnsaio(), MODELO_ENERGIA_ENSAIO],
      [fixtures.deltaV(), MODELO_DELTA_V],
    ] as const;
    for (const [doc, id] of casos) {
      expect([doc.esquema, doc.modelo_id]).toEqual([3, id]);
      expect(modeloDe(fixtures.modelos(), doc)!.pergunta).toBe("severidade");
    }
    expect(PERGUNTA.severidade).toBe("Qual foi a severidade do impacto?");
    expect(ORDEM_DAS_PERGUNTAS.at(-1)).toBe("severidade");
  });

  it("o perfil é o grupo estacao_dano (2 a 6), com esmagamento em cm primeiro; a EBS diz o que não é", () => {
    const modelo = modeloDe(fixtures.modelos(), fixtures.energia())!;
    expect(modelo.grupos.map((g) => [g.chave, g.rotulo, g.min, g.max])).toEqual([[GRUPO_ESTACAO_DANO, "Estação", 2, 6]]);
    expect(modelo.entradas.find((e) => e.chave === "c")!.unidades).toEqual(["cm", "m"]);
    expect(modelo.entradas.find((e) => e.chave === "a")!.unidades).toEqual(["kn_m", "lb_in", "n_m"]);
    expect(modelo.entradas.find((e) => e.chave === "b")!.unidades).toEqual(["kn_m2", "lb_in2", "n_m2"]);
    expect(rotuloDaSaida(modelo, "ebs", 0)).toBe("Velocidade equivalente de barreira (EBS)");
    expect(modelo.saidas[0]!.frase).toContain("que não é a velocidade de tráfego nem a de impacto");
    const dv = modeloDe(fixtures.modelos(), fixtures.deltaV())!;
    expect([dv.conclusao, dv.grupos[0]!.chave]).toEqual(["delta_v", "veiculo"]);
  });

  it("unidades novas com símbolo e casas (as do Rust) e rótulos prontos", () => {
    expect([UNIDADE.kn_m, UNIDADE.kn_m2, UNIDADE.lb_in, UNIDADE.lb_in2, UNIDADE.kj, UNIDADE.j]).toEqual(["kN/m", "kN/m²", "lb/in", "lb/in²", "kJ", "J"]);
    expect([CASAS.kn_m, CASAS.kn_m2, CASAS.lb_in, CASAS.kj]).toEqual([2, 1, 1, 2]);
    expect([ESTACOES_DANO.acrescentar, RIGIDEZ.par]).toEqual(["Acrescentar estação", "Par A/B da biblioteca"]);
    expect("inicio" in ESTACOES_DANO).toBe(false);
    for (const c of [
      "rigidez_sem_incerteza",
      "massa_difere_da_origem", // fecho F5 (pendência 3)
      "perfil_fora_do_protocolo",
      "premissas_da_energia",
      "ebs_nao_e_velocidade",
      "rigidez_da_frota",
      "rigidez_do_ensaio",
      "forca_obliqua",
      "restituicao_ignorada",
      "colisao_central",
      "dv_nao_e_velocidade",
      "exatidao_do_metodo",
    ])
      expect(mensagemDe(c)).not.toBe(c);
  });
});
