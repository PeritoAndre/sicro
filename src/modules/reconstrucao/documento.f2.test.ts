/**
 * Abertura da F2: a fixture da evitabilidade tipa e se lê pelas funções de `documento.ts` (critério, lado da
 * virada e da resposta). Dono: abertura da F2.
 */

import { describe, expect, it } from "vitest";
import type { DescricaoModelo, PontoDeVirada } from "@domain/reconstrucao";
import { cenarioBase, CONDICAO_EVITAVEL, ehEvitabilidade, ladoDaResposta, ladoDaVirada, probabilidadeEvitavel, viradasEvitavel } from "./documento";
import { EVITABILIDADE, LIMITE_OPERADOR, MENSAGEM, ORDEM_DAS_PERGUNTAS, PERGUNTA } from "./rotulos";
import { fixtures, lerFixture } from "./testeFixtures";

const modelos = lerFixture<DescricaoModelo[]>("modelos.json");
const evitab = modelos.find((m) => m.id === "evitabilidade_parada")!;

describe("F2: evitabilidade", () => {
  it("o modelo novo responde a pergunta nova, com rótulo", () => {
    expect(ehEvitabilidade(evitab)).toBe(true);
    expect(modelos.filter(ehEvitabilidade).map((m) => m.id)).toEqual(["evitabilidade_parada"]);
    expect(ORDEM_DAS_PERGUNTAS).toContain(evitab.pergunta);
    expect(PERGUNTA[evitab.pergunta]).toBe("Seria evitável no limite da via?");
  });

  it("a probabilidade e as viradas do critério", () => {
    const doc = fixtures.evitabilidade();
    expect(doc.config.condicoes).toEqual([]);
    expect(probabilidadeEvitavel(doc)?.chave).toBe(CONDICAO_EVITAVEL);
    expect(viradasEvitavel(doc).map((v) => v.chave)).toEqual(["dr", "v_reg", "t_pr", "mu", "eta", "theta", "g"]);
    expect(probabilidadeEvitavel(fixtures.trechos())).toBeNull();
  });

  it("lado da virada pelo valor central da entrada; lado da resposta pela probabilidade", () => {
    const doc = fixtures.evitabilidade();
    const entradas = doc.resultado!.cenarios[0]!.entradas;
    const lado = (chave: string) => ladoDaVirada(viradasEvitavel(doc).find((v) => v.chave === chave)!, entradas);
    expect([lado("t_pr"), lado("v_reg"), lado("mu"), lado("dr"), lado("g")]).toEqual(["acima", "acima", "abaixo", "abaixo", null]);
    const v: PontoDeVirada = { condicao: CONDICAO_EVITAVEL, chave: "t_pr", unidade: "s", estado: "na_faixa", valor: { v: 1, t: "1" } };
    expect(ladoDaVirada(v, entradas)).toBeNull();
    const p = probabilidadeEvitavel(doc)!;
    // a regra dos inteiros (k/M contra 97,5 % e 2,5 %), não o `p`; nas bordas, os dois lados valem
    const km = (favoraveis: number, validas: number) => ladoDaResposta({ ...p, favoraveis, validas });
    expect([ladoDaResposta(p), km(39, 40), km(38, 40), km(20, 40), km(2, 40), km(1, 40), km(0, 40), km(0, 0)]).toEqual([
      "para",
      "para",
      "indefinido",
      "indefinido",
      "indefinido",
      "nao_para",
      "nao_para",
      "indefinido",
    ]);
  });

  it("fecho F2, pendência 1 (Q-F2-10): sem incerteza na margem, o lado pelo sinal estrito; com incerteza, os inteiros", () => {
    const doc = fixtures.evitabilidade();
    const p = probabilidadeEvitavel(doc)!;
    const margem = cenarioBase(doc)!.saidas.find((s) => s.chave === "margem")!;
    const com = (v: number, desvio: number) => ({ ...margem, central: { ...margem.central, v }, desvio: { ...margem.desvio, v: desvio } });
    const km = (favoraveis: number, validas: number) => ({ ...p, favoraveis, validas });
    expect([ladoDaResposta(km(10, 10), com(4.677, 0)), ladoDaResposta(km(10, 10), com(0, 0)), ladoDaResposta(km(0, 10), com(-4.116, 0))]).toEqual([
      "para",
      "indefinido",
      "nao_para",
    ]);
    expect([ladoDaResposta(km(39, 40), com(0, 1)), ladoDaResposta(km(38, 40), com(0, 1)), ladoDaResposta(km(1, 40), com(3, 1))]).toEqual([
      "para",
      "indefinido",
      "nao_para",
    ]);
  });

  it("rótulos novos da lista fechada", () => {
    expect(Object.values(EVITABILIDADE).every((t) => t.length > 0 && !t.endsWith("."))).toBe(true);
    expect(Object.keys(LIMITE_OPERADOR).sort()).toEqual(["maior", "maior_igual", "menor", "menor_igual"]);
    expect(MENSAGEM.percepcao_no_mesmo_ponto && MENSAGEM.so_parada_antes_do_impacto).toBeTruthy();
  });
});
