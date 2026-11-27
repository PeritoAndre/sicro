// @vitest-environment happy-dom
/**
 * Verificação final da F3 (defeito VF3-1): as duas velocidades no impacto de um momentum como origem dizem de qual
 * veículo são, com o rótulo da saída por item ("Velocidade no impacto · Veículo 2", `documento.rotuloDaSaida`), no
 * seletor "Outro cálculo" (lista do Rust, `f3-saidas-encadeaveis.json`) e na linha de "O que entra" depois de escolhida.
 * Saída fora de grupo (a frenagem da F0): só o título, como antes.
 */

import { readFileSync } from "node:fs";
import { join } from "node:path";
import { afterEach, describe, expect, it, vi } from "vitest";
import type { CalculoAberto, CalculoDoc, EntradaVinculada, MedidasDisponiveis, ProcCalculo, SaidaDeCalculo } from "@domain/reconstrucao";

const cmd = vi.hoisted(() => ({ listCroquis: vi.fn(async () => []), readCroqui: vi.fn() }));
vi.mock("@core/commands", () => ({ commands: cmd }));

import { desmontarTudo, montar } from "@modules/edicao/inspetor/testeTela";
import { ESTADO_INICIAL, useReconstrucaoStore } from "../store/reconstrucaoStore";
import { fixtures, lerFixture } from "../testeFixtures";
import { saidaDaOrigem } from "./entrada";
import { PainelEntradas } from "./PainelEntradas";
import { SeletorCalculo } from "./Seletores";

afterEach(() => {
  desmontarTudo();
  useReconstrucaoStore.setState(ESTADO_INICIAL);
});

/** Procedência "outro cálculo" com a saída e o item dados, do modelo dado. */
function proc(modelo_id: string, saida: string, item: number): ProcCalculo {
  return {
    calculo_id: "3c9d6f20-7b1e-4a52-9e0b-5d4c2a1f8e33",
    titulo: "Primeira colisão",
    saida,
    item,
    revisao: 1,
    modelo_id,
    modelo_versao: 1,
    semente: 1,
    entradas: [],
    resumo: [],
    avisos: [],
    ciencias: [],
    lido_em: "2026-11-27T06:00:00Z",
  };
}

const lida = (chave: string, item: number, p: ProcCalculo): EntradaVinculada => ({ chave, item, unidade: "m_s", distribuicao: { tipo: "encadeada" }, procedencia: { tipo: "calculo", ...p } });

describe("velocidade de um momentum como origem", () => {
  it("no seletor, cada velocidade no impacto diz o veículo", async () => {
    const calculos = lerFixture<SaidaDeCalculo[]>("f3-saidas-encadeaveis.json");
    const medidas: MedidasDisponiveis = { video: [], calculos };
    const { raiz } = await montar(<SeletorCalculo medidas={medidas} grandeza="velocidade" onEscolher={vi.fn()} />);
    const opcoes = [...raiz.querySelectorAll("button")].map((b) => b.querySelector("span")?.textContent ?? "");
    expect(opcoes).toEqual(["Cruzamento: momentum · Velocidade no impacto · Veículo 1", "Cruzamento: momentum · Velocidade no impacto · Veículo 2"]);
  });

  it("o rótulo da saída de grupo da origem e o item; fora de grupo, vazios", () => {
    const modelos = fixtures.modelos();
    const vazio = { rotulo: "", item: "" };
    expect(saidaDaOrigem(modelos, lida("v_s", 1, proc("momentum_plano", "v", 1)))).toEqual({ rotulo: "Velocidade no impacto · Veículo 2", item: "Veículo 2" });
    expect(saidaDaOrigem(modelos, lida("v_s", 0, proc("momentum_plano", "v", 0)))).toEqual({ rotulo: "Velocidade no impacto · Veículo 1", item: "Veículo 1" });
    expect(saidaDaOrigem(modelos, lida("v_f", 0, proc("velocidade_trechos", "v_t", 1)))).toEqual({ rotulo: "Velocidade no início do trecho · Trecho 2", item: "Trecho 2" });
    expect(saidaDaOrigem(modelos, lida("v_s", 0, proc("momentum_colinear", "v_1", 0)))).toEqual(vazio);
    expect(saidaDaOrigem(modelos, lida("v_f", 0, proc("frenagem_trecho_unico", "v", 0)))).toEqual(vazio);
    expect(saidaDaOrigem(modelos, null)).toEqual(vazio);
  });

  it("em \"O que entra\", a linha da velocidade de saída lida diz de qual veículo da origem ela é, à vista", async () => {
    const doc: CalculoDoc = fixtures.momentum();
    doc.entradas = doc.entradas.map((e) => (e.chave === "v_s" ? lida("v_s", e.item ?? 0, proc("momentum_plano", "v", 1 - (e.item ?? 0))) : e));
    const aberto: CalculoAberto = { doc, origens: [], avisos: [] };
    useReconstrucaoStore.setState({ aberto, modelos: fixtures.modelos(), medidas: fixtures.medidas(), biblioteca: fixtures.biblioteca() });
    const { raiz } = await montar(<PainelEntradas workspacePath="/caso" />);
    const linha = (item: number) => [...raiz.querySelectorAll<HTMLElement>('[data-chave="v_s"]')].find((l) => l.getAttribute("data-item") === String(item))!;
    // o título (pode sair com reticências) e o item, que fica à vista; o rótulo inteiro no `title`
    expect([0, 1].map((i) => [linha(i).querySelector("[title]")?.textContent, linha(i).querySelector("[data-item-origem]")?.textContent])).toEqual([
      ["Primeira colisão", "· Veículo 2"],
      ["Primeira colisão", "· Veículo 1"],
    ]);
    expect(linha(0).querySelector("[title]")?.getAttribute("title")).toBe("Primeira colisão · Velocidade no impacto · Veículo 2");
    // o item não encolhe (o título é que sai com reticências)
    const css = readFileSync(join(process.cwd(), "src/modules/reconstrucao/entra/Entra.module.css"), "utf8");
    expect(css).toMatch(/\.itemOrigem\s*\{[^}]*flex:\s*none;[^}]*white-space:\s*nowrap/);
  });
});
