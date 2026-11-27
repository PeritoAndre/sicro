// @vitest-environment happy-dom
/**
 * Pendência O2 da F1 (contrato-f2, (i)): o "Limite" com condição gravada de qualquer operador, e só a da saída
 * principal no item 0. Dono: P3.
 */

import { createElement } from "react";
import { afterEach, describe, expect, it, vi } from "vitest";
import type { CalculoAberto, Condicao, Operador, ResultadoCondicao } from "@domain/reconstrucao";

const tauri = vi.hoisted(() => ({ invoke: vi.fn() }));
vi.mock("@tauri-apps/api/core", () => ({ invoke: tauri.invoke, convertFileSrc: (p: string) => p }));

import { desmontarTudo, digitar, entradaDe, montar, tecla } from "@modules/edicao/inspetor/testeTela";
import { CONDICAO_LIMITE } from "../documento";
import { LIMITE_OPERADOR, SAI, UNIDADE } from "../rotulos";
import { ESTADO_INICIAL, useReconstrucaoStore } from "../store/reconstrucaoStore";
import { fixtures } from "../testeFixtures";
import { Limite, limiteDaPrincipal } from "./Limite";
import { PainelResultado } from "./PainelResultado";

afterEach(() => {
  desmontarTudo();
  useReconstrucaoStore.setState(ESTADO_INICIAL);
});

const principal = () => fixtures.modelos()[0]!.saidas[0]!;
const cond = (operador: Operador, extra: Partial<Condicao> = {}): Condicao => ({ chave: CONDICAO_LIMITE, saida: "v", item: 0, operador, valor: 79.5, unidade: "km_h", ...extra });
const resultado: ResultadoCondicao = { chave: CONDICAO_LIMITE, favoraveis: 79, validas: 100, p: 0.79, erro_padrao: 0.04, texto: "79 %", erro_padrao_texto: "4 %" };
const texto = (e: Element | null) => (e?.textContent ?? "").replace(/\s+/g, " ").trim();
const OPERADORES: Operador[] = ["maior", "maior_igual", "menor", "menor_igual"];

describe("O2: todo operador tem rótulo", () => {
  it("o campo mostra o valor gravado e a probabilidade sai com o rótulo do operador, nos quatro", async () => {
    expect(principal().chave).toBe("v");
    const rotulos = new Set<string>();
    for (const op of OPERADORES) {
      const { raiz } = await montar(createElement(Limite, { descricao: principal(), condicao: cond(op), resultado, onMudar: vi.fn() }));
      expect((entradaDe(raiz, SAI.limite) as HTMLInputElement).value, op).toBe("79,5");
      const p = raiz.querySelector(`[data-campo="${LIMITE_OPERADOR[op]}"]`);
      expect(texto(p), op).toBe(`${LIMITE_OPERADOR[op]} 79 %`);
      expect(texto(raiz), op).toContain(UNIDADE.km_h);
      rotulos.add(LIMITE_OPERADOR[op]);
      desmontarTudo();
    }
    expect(rotulos.size).toBe(4);
    // "maior" é o rótulo da F0
    expect(LIMITE_OPERADOR.maior).toBe(SAI.acimaDoLimite);
  });

  it("editar o valor mantém o operador gravado; sem condição, grava \"maior\"", async () => {
    for (const op of OPERADORES) {
      const onMudar = vi.fn();
      const { raiz } = await montar(createElement(Limite, { descricao: principal(), condicao: cond(op), resultado, onMudar }));
      const campo = entradaDe(raiz, SAI.limite) as HTMLInputElement;
      await digitar(campo, "70");
      await tecla(campo, "Enter");
      expect(onMudar.mock.calls, op).toEqual([[cond(op, { valor: 70 })]]);
      desmontarTudo();
    }
    const onMudar = vi.fn();
    const { raiz } = await montar(createElement(Limite, { descricao: principal(), condicao: null, resultado: null, onMudar }));
    const campo = entradaDe(raiz, SAI.limite) as HTMLInputElement;
    expect(campo.value).toBe("");
    await digitar(campo, "70");
    await tecla(campo, "Enter");
    expect(onMudar.mock.calls).toEqual([[cond("maior", { valor: 70 })]]);
  });
});

describe("O2: só a condição da saída principal, item 0, vai ao campo", () => {
  it("limiteDaPrincipal", () => {
    const p = principal();
    const na = cond("menor_igual");
    expect(limiteDaPrincipal([na], p)).toBe(na);
    const semItem: Condicao = { chave: CONDICAO_LIMITE, saida: "v", operador: "maior", valor: 1, unidade: "km_h" };
    expect(limiteDaPrincipal([semItem], p)).toBe(semItem);
    expect(limiteDaPrincipal([cond("maior", { saida: "v_t" })], p)).toBeNull();
    expect(limiteDaPrincipal([cond("maior", { item: 1 })], p)).toBeNull();
    expect(limiteDaPrincipal([cond("maior", { chave: "outra" })], p)).toBeNull();
    expect(limiteDaPrincipal([cond("maior", { saida: "v_t" }), na], p)).toBe(na);
    expect(limiteDaPrincipal(undefined, p)).toBeNull();
  });

  it("no painel: condição \"limite\" em v_t não vai ao campo; menor_igual na principal vai, com o rótulo dele", async () => {
    const abrir = async (condicoes: Condicao[]) => {
      const doc = fixtures.trechos();
      const aberto: CalculoAberto = { doc: { ...doc, config: { ...doc.config, condicoes } }, origens: [], avisos: [] };
      useReconstrucaoStore.setState({ ...ESTADO_INICIAL, aberto, modelos: fixtures.modelos() });
      return (await montar(createElement(PainelResultado, { workspacePath: "/caso" }))).raiz;
    };
    let raiz = await abrir([cond("maior", { saida: "v_t", valor: 50 })]);
    expect((entradaDe(raiz, SAI.limite) as HTMLInputElement).value).toBe("");
    for (const op of OPERADORES) expect(raiz.querySelector(`[data-campo="${LIMITE_OPERADOR[op]}"]`), op).toBeNull();
    desmontarTudo();
    raiz = await abrir([cond("menor_igual", { valor: 60 })]);
    expect((entradaDe(raiz, SAI.limite) as HTMLInputElement).value).toBe("60");
    expect(raiz.querySelector(`[data-campo="${LIMITE_OPERADOR.menor_igual}"]`)).not.toBeNull();
  });
});
