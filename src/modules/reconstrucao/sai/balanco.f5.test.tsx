// @vitest-environment happy-dom
/**
 * Fecho F5 (pendência 7d): em "O que mais pesa", A e B dados (o modelo manda entrar sem incerteza) aparecem com "—" e
 * sem barra: a contribuição deles não foi avaliada, não é zero. Nos outros modelos, a entrada sem incerteza segue fora.
 */

import { createElement } from "react";
import { afterEach, describe, expect, it, vi } from "vitest";
import type { LinhaBalanco } from "@domain/reconstrucao";

vi.mock("@core/commands", () => ({ commands: {} }));

import { desmontarTudo, montar } from "@modules/edicao/inspetor/testeTela";
import { modeloDe } from "../documento";
import { fixtures } from "../testeFixtures";
import { linhasQuePesam, OQueMaisPesa } from "./OQueMaisPesa";

afterEach(() => desmontarTudo());

const n = (v: number, t: string) => ({ v, t });
const linha = (chave: string, u: number, fracao: number, texto: string, item = 0): LinhaBalanco => ({
  chave, item, incerteza_padrao: n(u, String(u)), sensibilidade: u > 0 ? 1 : null, sensibilidade_texto: null, contribuicao: n(fracao, String(fracao)), fracao, fracao_texto: texto,
});

describe("fecho F5: A e B dados no que mais pesa", () => {
  it("energia: A e B com — e sem barra; as outras com a fração", async () => {
    const modelo = modeloDe(fixtures.modelos(), fixtures.energia())!;
    const balanco = [linha("c", 1, 0.62, "62 %", 2), linha("l", 0.02, 0.3, "30 %"), linha("m", 20, 0.08, "8 %"), linha("a", 0, 0, "0 %"), linha("b", 0, 0, "0 %")];
    const tela = await montar(createElement(OQueMaisPesa, { modelo, balanco }));
    const li = (c: string) => tela.raiz.querySelector<HTMLElement>(`[data-chave="${c}"]`)!;
    for (const c of ["a", "b"]) {
      expect(li(c).textContent).toContain("—");
      expect(li(c).textContent).not.toContain("0 %");
      expect(li(c).querySelectorAll("[style]")).toHaveLength(0);
    }
    expect(li("l").textContent).toContain("30 %");
    expect(li("l").querySelectorAll("[style]")).toHaveLength(1);
  });

  it("frenagem: a entrada sem incerteza segue fora (a regra da F0)", () => {
    const balanco = [linha("mu", 0.05, 0.9, "90 %"), linha("d", 0, 0, "0 %")];
    expect(linhasQuePesam(balanco, "frenagem_trecho_unico").map((l) => l.chave)).toEqual(["mu"]);
    expect(linhasQuePesam(balanco).map((l) => l.chave)).toEqual(["mu"]);
  });
});
