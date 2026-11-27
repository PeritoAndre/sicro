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
import { CONDICAO_EVITAVEL, CONDICAO_LIMITE } from "../documento";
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

describe("O2: a condição da evitabilidade (F2) não passa pelo campo", () => {
  // revisão do P3: o Rust acrescenta "evitavel" pelo critério; nem o campo a mostra, nem limpar o campo a apaga
  const evitavel: Condicao = { chave: CONDICAO_EVITAVEL, saida: "margem", item: 0, operador: "maior_igual", valor: 0, unidade: "m" };

  it("não vai ao campo, nem com a probabilidade dela no resultado", async () => {
    const modelo = fixtures.modelos().find((m) => m.id === "evitabilidade_parada")!;
    const margem = modelo.saidas.find((x) => x.papel === "principal")!;
    expect(margem.chave).toBe("margem");
    expect(limiteDaPrincipal([evitavel], margem)).toBeNull();
    const aberto = fixtures.abertoEvitabilidade();
    aberto.doc.config = { ...aberto.doc.config, condicoes: [evitavel] };
    useReconstrucaoStore.setState({ ...ESTADO_INICIAL, aberto, modelos: fixtures.modelos() });
    const { raiz } = await montar(createElement(PainelResultado, { workspacePath: "/caso" }));
    // o T6 tira o "Limite" deste modelo; enquanto houver, fica vazio e sem a probabilidade "evitavel"
    const sec = raiz.querySelector('[data-testid="limite"]');
    if (sec) {
      expect((entradaDe(raiz, SAI.limite) as HTMLInputElement).value).toBe("");
      for (const op of OPERADORES) expect(sec.querySelector(`[data-campo="${LIMITE_OPERADOR[op]}"]`), op).toBeNull();
    }
  });

  it("limpar o Limite apaga só a condição \"limite\"", async () => {
    const aberto = fixtures.abertoTrechos();
    aberto.doc.config = { ...aberto.doc.config, condicoes: [evitavel, cond("maior", { valor: 60 })] };
    useReconstrucaoStore.setState({ ...ESTADO_INICIAL, aberto, modelos: fixtures.modelos() });
    tauri.invoke.mockImplementation(async (cmd: string, args: { pedido?: { config: { condicoes: Condicao[] } } }) =>
      cmd === "reconstrucao_salvar" ? { ...aberto, doc: { ...aberto.doc, config: args.pedido!.config } } : [],
    );
    const { raiz } = await montar(createElement(PainelResultado, { workspacePath: "/caso" }));
    const campo = entradaDe(raiz, SAI.limite) as HTMLInputElement;
    expect(campo.value).toBe("60");
    await digitar(campo, "");
    await tecla(campo, "Enter");
    const salvar = tauri.invoke.mock.calls.filter((c) => c[0] === "reconstrucao_salvar");
    expect(salvar).toHaveLength(1);
    expect((salvar[0]![1] as { pedido: { config: { condicoes: Condicao[] } } }).pedido.config.condicoes).toEqual([evitavel]);
    tauri.invoke.mockReset();
  });
});
