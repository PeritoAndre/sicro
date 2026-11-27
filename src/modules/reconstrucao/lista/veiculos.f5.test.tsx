// @vitest-environment happy-dom
/**
 * Fecho F5 (pendência 1, ordem do dono de 27/11): na lista, o momentum em ângulo e o ΔV com "Veículo 1" e "Veículo 2"
 * por extenso (o texto vem do Rust, `calculo::destaque_na_lista`); cada veículo numa caixa sem quebra, para a linha só
 * partir entre os dois. Os outros modelos ficam com o destaque como veio, sem caixa.
 */

import { createElement } from "react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { ResumoCalculo } from "@domain/reconstrucao";

vi.mock("@core/commands", () => ({ commands: {} }));

import { desmontarTudo, montar } from "@modules/edicao/inspetor/testeTela";
import { MODELO_DELTA_V, MODELO_MOMENTUM_PLANO } from "../documento";
import { ESTADO_INICIAL, useReconstrucaoStore } from "../store/reconstrucaoStore";
import { fixtures } from "../testeFixtures";
import { ListaCalculos } from "./ListaCalculos";
import styles from "./ListaCalculos.module.css";

const original = useReconstrucaoStore.getState();
const linha = (id: string, modelo_id: string, pergunta: string, destaque: string): ResumoCalculo => ({
  id, titulo: "Cálculo", modelo_id, modelo_versao: 1, pergunta, estado: "calculado", destaque, pendentes: 0, esquema: 1, legivel: true, atualizado_em: "2026-11-27T10:00:00Z",
});
const LINHAS = [
  linha("a0000000-0000-4000-8000-000000000001", MODELO_MOMENTUM_PLANO, "velocidade", "Veículo 1 108,7 km/h · Veículo 2 65,64 km/h"),
  linha("a0000000-0000-4000-8000-000000000002", MODELO_DELTA_V, "severidade", "ΔV Veículo 1 36,2 km/h · Veículo 2 34,9 km/h"),
  linha("a0000000-0000-4000-8000-000000000003", "momentum_colinear", "velocidade", "99,26 km/h"),
  linha("a0000000-0000-4000-8000-000000000004", "frenagem_trecho_unico", "velocidade", "91,0 km/h · 84,9–97,1"),
];

beforeEach(() => useReconstrucaoStore.setState({ ...ESTADO_INICIAL, modelos: fixtures.modelos(), lista: LINHAS }));
afterEach(() => {
  desmontarTudo();
  useReconstrucaoStore.setState(original, true);
});

describe("fecho F5: Veículo 1 e Veículo 2 na lista", () => {
  it("cada veículo inteiro numa caixa sem quebra; o texto da linha é o do Rust", async () => {
    const tela = await montar(createElement(ListaCalculos, { workspacePath: "/caso" }));
    const botao = (id: string) => tela.raiz.querySelector<HTMLButtonElement>(`button[data-id="${id}"]`)!;
    for (const [k, partes] of [
      [0, ["Veículo 1 108,7 km/h", "Veículo 2 65,64 km/h"]],
      [1, ["ΔV Veículo 1 36,2 km/h", "Veículo 2 34,9 km/h"]],
    ] as const) {
      const b = botao(LINHAS[k]!.id);
      expect(b.textContent).toBe("Cálculo" + LINHAS[k]!.destaque);
      expect([...b.querySelectorAll(`.${styles.veiculo}`)].map((s) => s.textContent)).toEqual(partes);
      expect(b.textContent).not.toMatch(/V[12]\b|…/);
    }
    for (const k of [2, 3]) {
      const b = botao(LINHAS[k]!.id);
      expect(b.textContent).toBe("Cálculo" + LINHAS[k]!.destaque);
      expect(b.querySelectorAll(`.${styles.veiculo}`)).toHaveLength(0);
    }
  });
});
