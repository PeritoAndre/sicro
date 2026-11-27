// Testes da abertura da F3 (contrato-f3): a fixture do momentum tipa e tem a forma do modelo; as saídas
// principais (duas) na ordem do resultado; os modelos da F0 à F2 continuam com uma só. Dono: abertura da F3.
import { describe, expect, it } from "vitest";
import { ehEvitabilidade, ehMomentum, modeloDe, resultadoPrincipal, resultadosPrincipais } from "./documento";
import { MENSAGEM, MOMENTUM } from "./rotulos";
import { fixtures } from "./testeFixtures";

describe("F3: momentum", () => {
  const modelos = fixtures.modelos();
  const doc = fixtures.momentum();
  const modelo = modeloDe(modelos, doc)!;

  it("a fixture abre com o modelo novo e a forma dele", () => {
    expect(modelo.id).toBe("momentum_plano");
    expect(ehMomentum(modelo) && !ehEvitabilidade(modelo)).toBe(true);
    expect(modelo.grupos[0]).toMatchObject({ chave: "veiculo", min: 2, max: 2 });
    const base = doc.resultado!.cenarios[0]!;
    expect(base.saidas.map((s) => `${s.chave}${s.item}`)).toEqual(["ec0", "v0", "dv0", "pdof0", "v1", "dv1", "pdof1"]);
    expect(doc.entradas.map((e) => `${e.chave}${e.item}`)).toEqual(["theta_20", "m0", "phi0", "v_s0", "m1", "phi1", "v_s1"]);
  });

  it("duas saídas principais, na ordem dos veículos; a primeira é a de antes", () => {
    const p = resultadosPrincipais(modelo, doc);
    expect(p.map((x) => [x.saida.chave, x.saida.item])).toEqual([["v", 0], ["v", 1]]);
    expect(p.every((x) => x.saida.gum && x.saida.histograma && x.saida.balanco.length > 0)).toBe(true);
    expect(resultadoPrincipal(modelo, doc)?.saida.item).toBe(0);
  });

  it("os modelos da F0 à F2 têm uma saída principal", () => {
    for (const d of [fixtures.gravadoF0(), fixtures.trechos(), fixtures.evitabilidade()]) {
      expect(resultadosPrincipais(modeloDe(modelos, d)!, d)).toHaveLength(1);
    }
  });

  it("rótulos novos: curtos e no catálogo", () => {
    for (const t of Object.values(MOMENTUM)) expect(t.length).toBeLessThanOrEqual(34);
    for (const c of ["aproximacao_quase_colinear", "energia_cresce", "mesma_grandeza_nas_origens", "momentum_sem_forcas_externas", "velocidade_no_impacto", "pdof_pela_aproximacao", "intervalos_dependentes", "saida_no_sentido_do_veiculo_um"]) {
      expect(MENSAGEM[c]).toBeTruthy();
    }
  });
});
