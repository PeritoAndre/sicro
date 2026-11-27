// @vitest-environment happy-dom
/**
 * F4, T9 (contrato-f4, (j) "O que sai"): o painel da F0/F1 como está, com a fixture da guinada: destaque da
 * principal, histograma e as duas tabelas por estação ("Raio da trajetória", "Velocidade na estação"), números do
 * documento. Nada novo em `sai/`.
 */

import { createElement } from "react";
import { afterEach, describe, expect, it, vi } from "vitest";
import type { CalculoAberto } from "@domain/reconstrucao";

const tauri = vi.hoisted(() => ({ invoke: vi.fn() }));
vi.mock("@tauri-apps/api/core", () => ({ invoke: tauri.invoke, convertFileSrc: (p: string) => p }));
vi.mock("@tauri-apps/plugin-clipboard-manager", () => ({ writeText: vi.fn() }));
vi.mock("@core/reveal", () => ({ revealExported: vi.fn() }));

import { desmontarTudo, montar } from "@modules/edicao/inspetor/testeTela";
import { cenarioBase } from "../documento";
import { UNIDADE } from "../rotulos";
import { ESTADO_INICIAL, useReconstrucaoStore } from "../store/reconstrucaoStore";
import { fixtures } from "../testeFixtures";
import { PainelResultado } from "./PainelResultado";

const texto = (e: Element | null) => (e?.textContent ?? "").replace(/\s+/g, " ").trim();

async function abrir(aberto: CalculoAberto = fixtures.abertoGuinada()) {
  useReconstrucaoStore.setState({
    ...ESTADO_INICIAL,
    aberto,
    modelos: fixtures.modelos(),
    definirCondicao: vi.fn().mockResolvedValue(undefined),
    darCiencia: vi.fn().mockResolvedValue(undefined),
    refazer: vi.fn().mockResolvedValue(undefined),
    relatorio: vi.fn().mockResolvedValue(fixtures.relatorio()),
    definirIteracoes: vi.fn().mockResolvedValue(undefined),
    definirSemente: vi.fn().mockResolvedValue(undefined),
  });
  return (await montar(createElement(PainelResultado, { workspacePath: "/caso" }))).raiz;
}

afterEach(() => {
  desmontarTudo();
  useReconstrucaoStore.setState(ESTADO_INICIAL);
});

describe("O que sai da guinada", () => {
  it("destaque da principal com o rótulo do modelo e os números do documento; histograma", async () => {
    const raiz = await abrir();
    const c = cenarioBase(fixtures.guinada())!;
    const v = c.saidas.find((s) => s.chave === "v")!;
    const d = raiz.querySelector('[data-testid="destaque"]')!;
    expect(texto(d)).toContain("Velocidade no início da marca");
    expect(texto(d)).toContain(v.central.t);
    expect(texto(d)).toContain(`${v.percentis.p2_5.t}`);
    expect(texto(d)).toContain(`${v.percentis.p97_5.t}`);
    expect(raiz.querySelector('[data-testid="histograma"] svg')).not.toBeNull();
    expect(raiz.querySelectorAll('[data-testid="histograma"] rect[data-classe]').length).toBeGreaterThan(0);
  });

  it("as duas tabelas por estação, na ordem do modelo, com 'Estação k' e os números do Rust", async () => {
    const raiz = await abrir();
    const c = cenarioBase(fixtures.guinada())!;
    const tabelas = [...raiz.querySelectorAll<HTMLElement>('[data-testid="por-item"]')];
    expect(tabelas.map((t) => [t.getAttribute("data-saida"), texto(t.querySelector("h4"))])).toEqual([
      ["r", "Raio da trajetória"],
      ["v_e", "Velocidade na estação"],
    ]);
    for (const t of tabelas) {
      const chave = t.getAttribute("data-saida")!;
      const linhas = [...t.querySelectorAll("tbody tr")];
      expect(linhas.map((l) => texto(l.querySelector("th")))).toEqual(["Estação 1", "Estação 2"]);
      linhas.forEach((l, k) => {
        const s = c.saidas.find((x) => x.chave === chave && (x.item ?? 0) === k)!;
        expect(texto(l)).toContain(s.central.t);
        expect(texto(l)).toContain(UNIDADE[s.unidade]);
        if (s.desvio.v > 0) expect(texto(l)).toContain(s.percentis.p97_5.t);
      });
    }
  });

  it("com uma estação só, nenhuma tabela por estação (o número é o do destaque)", async () => {
    const doc = fixtures.guinada();
    const c = cenarioBase(doc)!;
    const saidas = c.saidas.filter((s) => (s.item ?? 0) === 0);
    const um = { ...doc, resultado: { ...doc.resultado!, cenarios: [{ ...c, saidas }] } };
    const raiz = await abrir({ doc: um, origens: [], avisos: [] });
    expect(raiz.querySelector('[data-testid="por-item"]')).toBeNull();
    expect(raiz.querySelector('[data-testid="destaque"]')).not.toBeNull();
  });
});
