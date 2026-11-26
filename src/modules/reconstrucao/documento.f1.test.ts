// Abertura da F1: as leituras e mudanças de itens de grupo em `documento.ts` (trechos com tipo).
import { describe, expect, it, vi } from "vitest";
import { commands } from "@core/commands";
import type { CalculoDoc, DescricaoModelo } from "@domain/reconstrucao";
import {
  comItemNovo,
  comTipoDoItem,
  contagemDeItens,
  entradasDoTipo,
  modeloDe,
  pedidoSalvar,
  perdidasNaTroca,
  rotuloDaEntrada,
  rotuloDaSaida,
  semItem,
  tipoDoItem,
  trocarItens,
} from "./documento";
import { useReconstrucaoStore } from "./store/reconstrucaoStore";
import { fixtures } from "./testeFixtures";

const tauri = vi.hoisted(() => ({ invoke: vi.fn() }));
vi.mock("@tauri-apps/api/core", () => ({ invoke: tauri.invoke, convertFileSrc: (p: string) => p }));

const G = "trecho";
const modelo = (): DescricaoModelo => modeloDe(fixtures.modelos(), fixtures.trechos())!;
const nomes = (doc: Pick<CalculoDoc, "entradas">) => doc.entradas.map((e) => `${e.chave}${e.item ?? 0}`);
const comDoc = (doc: CalculoDoc, m: { entradas: CalculoDoc["entradas"]; ciencias: CalculoDoc["ciencias"]; config: CalculoDoc["config"] }): CalculoDoc => ({ ...doc, ...m });

describe("trechos (F1)", () => {
  it("o modelo de trechos está nas fixtures, com os dois tipos", () => {
    const m = modelo();
    expect(m.id).toBe("velocidade_trechos");
    expect(m.grupos[0]?.tipos?.map((t) => t.rotulo)).toEqual(["Frenagem", "Arrasto"]);
    expect(entradasDoTipo(m, G, 1).map((d) => d.chave)).toEqual(["d", "fa", "theta"]);
  });

  it("contagem e tipo de cada item", () => {
    const m = modelo();
    const doc = fixtures.trechos();
    expect(contagemDeItens(m, doc.entradas, G)).toBe(2);
    expect([tipoDoItem(m, doc.entradas, G, 0), tipoDoItem(m, doc.entradas, G, 1)]).toEqual([0, 1]);
    expect(tipoDoItem(m, [], G, 0)).toBe(0);
  });

  it("rótulos com o trecho", () => {
    const m = modelo();
    expect(rotuloDaEntrada(m, "fa", 1)).toBe("Fator de arrasto · Trecho 2");
    expect(rotuloDaEntrada(m, "g")).toBe("Gravidade");
    expect(rotuloDaSaida(m, "v_t", 0)).toBe("Velocidade no início do trecho · Trecho 1");
  });

  it("acrescentar: padrões do tipo no item novo; no teto nada muda", () => {
    const m = modelo();
    let doc = fixtures.trechos();
    doc = comDoc(doc, comItemNovo(m, doc, G, 1));
    expect(nomes(doc).filter((n) => n.endsWith("2"))).toEqual(["theta2"]);
    expect(tipoDoItem(m, doc.entradas, G, 2)).toBe(1);
    doc = comDoc(doc, comItemNovo(m, doc, G, 0));
    expect(nomes(doc).filter((n) => n.endsWith("3"))).toEqual(["eta3", "theta3"]);
    for (let i = 0; i < 5; i++) doc = comDoc(doc, comItemNovo(m, doc, G, 0));
    expect(contagemDeItens(m, doc.entradas, G)).toBe(6);
  });

  it("tirar renumera entradas, ciências e condições; no mínimo nada muda", () => {
    const m = modelo();
    const doc: CalculoDoc = {
      ...fixtures.trechos(),
      ciencias: [
        { codigo: "sem_incerteza", chave: "d", item: 0, n: null, ciente_em: "" },
        { codigo: "nao_conferida", chave: "fa", item: 1, n: null, ciente_em: "" },
        { codigo: "sem_incerteza", chave: "v_f", item: 0, n: null, ciente_em: "" },
      ],
    };
    const r = semItem(m, doc, G, 0);
    expect(nomes(r)).toEqual(["v_f0", "g0", "d0", "fa0", "theta0"]);
    expect(r.ciencias.map((c) => `${c.chave}${c.item}`)).toEqual(["fa0", "v_f0"]);
    expect(r.config.condicoes).toEqual(doc.config.condicoes);
    const um = comDoc(doc, r);
    expect(nomes(semItem(m, um, G, 0))).toEqual(nomes(um));
  });

  it("subir e descer trocam os itens", () => {
    const m = modelo();
    const doc = fixtures.trechos();
    const r = comDoc(doc, trocarItens(m, doc, G, 0, 1));
    expect([tipoDoItem(m, r.entradas, G, 0), tipoDoItem(m, r.entradas, G, 1)]).toEqual([1, 0]);
    expect(nomes(r)).toEqual(["v_f0", "g0", "d0", "fa0", "theta0", "d1", "mu1", "eta1", "theta1"]);
  });

  it("trocar o tipo: ficam d e θ, sai o que o tipo novo não tem, entram os padrões", () => {
    const m = modelo();
    const doc = fixtures.trechos();
    expect(perdidasNaTroca(m, doc, G, 1, 0).map((e) => e.chave)).toEqual(["fa"]);
    const r = comDoc(doc, comTipoDoItem(m, doc, G, 1, 0));
    expect(nomes(r)).toEqual(["v_f0", "g0", "d0", "mu0", "eta0", "theta0", "d1", "eta1", "theta1"]);
    expect(tipoDoItem(m, r.entradas, G, 1)).toBe(0);
    // η no padrão não conta como perda
    expect(perdidasNaTroca(m, doc, G, 0, 1).map((e) => e.chave)).toEqual(["mu"]);
    const p = pedidoSalvar(r, { entradas: r.entradas, ciencias: r.ciencias, config: r.config });
    expect(p.entradas).toBe(r.entradas);
  });
});

describe("comando novo da F1", () => {
  it("reconstrucaoResumosBiblioteca chama reconstrucao_resumos_biblioteca sem argumentos", async () => {
    tauri.invoke.mockReset().mockResolvedValue([]);
    await commands.reconstrucaoResumosBiblioteca();
    expect(tauri.invoke.mock.calls).toEqual([["reconstrucao_resumos_biblioteca", {}]]);
  });
});

describe("store: definirItens (F1)", () => {
  it("calcula a mudança sobre o documento aberto na hora de gravar e manda entradas, ciências e config", async () => {
    const aberto = fixtures.abertoTrechos();
    useReconstrucaoStore.setState({ modelos: fixtures.modelos(), aberto, ocupado: false });
    tauri.invoke.mockReset().mockImplementation(async (cmd: string) => (cmd === "reconstrucao_salvar" ? aberto : cmd === "reconstrucao_listar" ? [] : null));
    const vistos: string[] = [];
    await useReconstrucaoStore.getState().definirItens("/caso", (m, doc) => {
      vistos.push(`${m.id}:${doc.id}`);
      return semItem(m, doc, G, 0);
    });
    expect(vistos).toEqual([`velocidade_trechos:${aberto.doc.id}`]);
    const salvar = tauri.invoke.mock.calls.find((c) => c[0] === "reconstrucao_salvar")!;
    expect(nomes(salvar[1].pedido)).toEqual(["v_f0", "g0", "d0", "fa0", "theta0"]);
  });
});
