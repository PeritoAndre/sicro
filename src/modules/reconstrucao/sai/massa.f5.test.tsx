// @vitest-environment happy-dom
/**
 * Fecho F5 (pendência 3): o aviso pericial `massa_difere_da_origem` na tela do ΔV, com o rótulo do catálogo, a
 * entrada citada ("Massa · Veículo k") e o "Ciente" dos periciais.
 */

import { createElement } from "react";
import { afterEach, describe, expect, it, vi } from "vitest";
import type { Aviso } from "@domain/reconstrucao";

vi.mock("@core/commands", () => ({ commands: {} }));

import { desmontarTudo, montar } from "@modules/edicao/inspetor/testeTela";
import { modeloDe } from "../documento";
import { MENSAGEM, SAI } from "../rotulos";
import { fixtures } from "../testeFixtures";
import { Avisos } from "./Avisos";

afterEach(() => desmontarTudo());

describe("fecho F5: massa diferente da do cálculo de energia", () => {
  it("rótulo do catálogo, a massa do veículo citada e o Ciente", async () => {
    const modelo = modeloDe(fixtures.modelos(), fixtures.deltaV())!;
    const aviso: Aviso = { nivel: "pericial", codigo: "massa_difere_da_origem", mensagem: MENSAGEM.massa_difere_da_origem!, chave: "m", item: 1, n: null, origem: null };
    const onCiente = vi.fn();
    const tela = await montar(createElement(Avisos, { avisos: [aviso], ciencias: [], onCiente, modelo }));
    const li = tela.raiz.querySelector<HTMLElement>('[data-codigo="massa_difere_da_origem"]')!;
    expect(MENSAGEM.massa_difere_da_origem).toBe("Massa diferente da do cálculo de energia");
    expect(li.dataset.nivel).toBe("pericial");
    expect(li.textContent).toContain("Massa diferente da do cálculo de energia");
    expect(li.textContent).toContain("Veículo 2");
    expect([...li.querySelectorAll("button")].map((b) => b.textContent)).toContain(SAI.ciente);
  });
});
