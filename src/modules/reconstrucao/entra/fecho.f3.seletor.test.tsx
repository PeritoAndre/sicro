// @vitest-environment happy-dom
/**
 * Fecho F3 (pendência 5): "Outro cálculo" numa entrada de velocidade não oferece o ΔV de um momentum (não é
 * velocidade de veículo); oferece as duas velocidades no impacto. A lista é a que o Rust dá para a fixture do
 * momentum (`ponte::saidas_de`, gravada em `f3-saidas-encadeaveis.json` pelo teste `f3_testes::delta_v_nao_e_origem`).
 */

import { afterEach, describe, expect, it, vi } from "vitest";
import type { MedidasDisponiveis, SaidaDeCalculo } from "@domain/reconstrucao";
import { desmontarTudo, montar } from "@modules/edicao/inspetor/testeTela";
import { lerFixture } from "../testeFixtures";
import { SeletorCalculo } from "./Seletores";

afterEach(desmontarTudo);

describe("outro cálculo com um momentum no caso", () => {
  it("a entrada de velocidade vê as duas velocidades no impacto e nenhum ΔV", async () => {
    const calculos = lerFixture<SaidaDeCalculo[]>("f3-saidas-encadeaveis.json");
    const medidas: MedidasDisponiveis = { video: [], calculos };
    const { raiz } = await montar(<SeletorCalculo medidas={medidas} grandeza="velocidade" onEscolher={vi.fn()} />);
    const opcoes = [...raiz.querySelectorAll("button")].map((b) => b.querySelector("span")?.textContent ?? "");
    expect(opcoes).toEqual(["Cruzamento: momentum · Velocidade no impacto · Veículo 1", "Cruzamento: momentum · Velocidade no impacto · Veículo 2"]);
    expect(raiz.textContent).not.toContain("ΔV");
    expect(calculos.some((c) => c.saida === "dv")).toBe(false);
  });
});
