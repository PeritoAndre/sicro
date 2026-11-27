// @vitest-environment happy-dom
/**
 * Fecho da F1 (pendencias-do-fecho.md): na tela, a condição e a observação da biblioteca no seletor (item 1).
 */

import { afterEach, describe, expect, it, vi } from "vitest";

const cmd = vi.hoisted(() => ({ reconstrucaoResumosBiblioteca: vi.fn(async () => []) }));
vi.mock("@core/commands", () => ({ commands: cmd }));

import { clicar, desmontarTudo, esperar, montar } from "@modules/edicao/inspetor/testeTela";
import { ESTADO_INICIAL, useReconstrucaoStore } from "../store/reconstrucaoStore";
import { fixtures } from "../testeFixtures";
import { SeletorBiblioteca } from "./Seletores";

afterEach(() => {
  desmontarTudo();
  useReconstrucaoStore.setState(ESTADO_INICIAL);
});

describe("item 1: condição e observação da biblioteca no seletor", () => {
  it("a condição na segunda linha de cada item; a observação inteira do escolhido abaixo da lista; sem condição, sem linha", async () => {
    const b = fixtures.biblioteca();
    const atrito = { ...b.entradas[0]!, id: "asfalto_seco", rotulo: "Asfalto seco", conferencia: "primaria_aberta" as const, observacao: "Média de 12 ensaios; pista nova." };
    const gravidade = b.entradas[1]!;
    const bib = { ...b, entradas: [atrito, gravidade] };
    const { raiz } = await montar(<SeletorBiblioteca biblioteca={bib} grandezas={["atrito_pneu_pavimento", "gravidade"]} onEscolher={vi.fn()} />);
    await esperar();
    const condicoes = () => [...raiz.querySelectorAll("li")].map((x) => x.querySelector("[data-condicao]")?.textContent ?? null);
    expect(condicoes()).toEqual(["asfalto; seco", null]);
    // a linha logo abaixo do botão do item; o nome do botão fica o da F0
    expect(raiz.querySelector("li")!.children[1]!.textContent).toBe("asfalto; seco");
    expect(raiz.querySelector("button")!.textContent).toBe("Asfalto secoFixture, 2026");
    const observacao = () => raiz.querySelector("[data-observacao]")?.textContent ?? null;
    expect(observacao()).toBeNull();
    await clicar(raiz.querySelectorAll("button")[0]!);
    expect(observacao()).toBe("Média de 12 ensaios; pista nova.");
    await clicar(raiz.querySelectorAll("button")[1]!);
    expect(observacao()).toBe(gravidade.observacao);
    desmontarTudo();
    // a entrada gravada reabre com a observação dela
    const t = await montar(<SeletorBiblioteca biblioteca={bib} grandezas={["atrito_pneu_pavimento"]} atual="asfalto_seco" onEscolher={vi.fn()} />);
    expect(t.raiz.querySelector("[data-observacao]")?.textContent).toBe("Média de 12 ensaios; pista nova.");
  });
});
