// @vitest-environment happy-dom
/**
 * Tela do T1: lista agrupada por pergunta com o estado por ícone, "Novo cálculo", cabeçalho do cálculo (título
 * editável, Duplicar, Excluir, Fechar), erro da store, só rótulos do contrato e larguras do CSS. Ações da store
 * de mentira (`setState`); os painéis do T2 e do T3 ficam fora (cada um testa o seu).
 */

import { readFileSync } from "node:fs";
import { join } from "node:path";
import { act, createElement } from "react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { Occurrence } from "@domain/occurrence";
import type { ResumoCalculo } from "@domain/reconstrucao";

vi.mock("@core/commands", () => ({ commands: {} }));
vi.mock("../entra/PainelEntradas", () => ({ PainelEntradas: () => null }));
vi.mock("../sai/PainelResultado", () => ({ PainelResultado: () => null }));

import { botao, clicar, desmontarTudo, digitar, esperar, montar, sair, tecla, textosVisiveis } from "@modules/edicao/inspetor/testeTela";
import { useWorkspaceStore } from "@stores/workspaceStore";
import { Calculo } from "../Calculo";
import { ReconstrucaoModule } from "../ReconstrucaoModule";
import { ACOES, ENTRA, LISTA, MENSAGEM, MODULO, NIVEL, ORIGEM, PERGUNTA, PROCEDENCIA, SAI, VIRADA } from "../rotulos";
import { ESTADO_INICIAL, useReconstrucaoStore, type ReconstrucaoState } from "../store/reconstrucaoStore";
import { fixtures } from "../testeFixtures";
import { estadoDaLinha, grupos, ListaCalculos } from "./ListaCalculos";

const WS = "/caso";
const original = useReconstrucaoStore.getState();
const doc = fixtures.calculo();

/** Lista da fixture mais uma linha inválida (o estado que a fixture não traz). */
function lista(): ResumoCalculo[] {
  const r = fixtures.resumos();
  return [...r, { ...r[0]!, id: "3e3e3e3e-0000-4000-8000-000000000003", titulo: "Velocidade — Veículo 4", estado: "invalido", destaque: null }];
}

/** Ações da store trocadas por espiões que resolvem. */
function espioes() {
  const nomes = ["carregar", "criar", "abrir", "renomear", "excluir", "duplicar"] as const;
  const e = Object.fromEntries(nomes.map((n) => [n, vi.fn().mockResolvedValue(undefined)])) as Record<(typeof nomes)[number], ReturnType<typeof vi.fn>>;
  useReconstrucaoStore.setState(e as Partial<ReconstrucaoState>);
  return e;
}

const linhas = (raiz: ParentNode) => [...raiz.querySelectorAll<HTMLButtonElement>("button[data-id]")];
const iconeDa = (b: HTMLElement) => b.querySelector('[role="img"]')!.getAttribute("aria-label");

beforeEach(() => {
  useReconstrucaoStore.setState({ ...ESTADO_INICIAL, modelos: fixtures.modelos(), lista: lista() });
});
afterEach(() => {
  desmontarTudo();
  useReconstrucaoStore.setState(original, true);
  useWorkspaceStore.setState({ activeOccurrence: null, activeWorkspacePath: null });
});

describe("lista de cálculos", () => {
  it("agrupa por pergunta, só grupo com cálculo; pergunta desconhecida vai ao fim sem título", async () => {
    expect(grupos([])).toEqual([]);
    expect(grupos(lista()).map((g) => [g.pergunta, g.linhas.length])).toEqual([
      ["velocidade", 5],
      [null, 1],
    ]);
    const tela = await montar(createElement(ListaCalculos, { workspacePath: WS }));
    const titulos = [...tela.raiz.querySelectorAll("h3")].map((h) => h.textContent);
    expect(titulos).toEqual([PERGUNTA.velocidade]);
    expect(tela.raiz.querySelectorAll("section")).toHaveLength(2);
    // a ordem do Rust (mais recente primeiro) fica
    expect(linhas(tela.raiz).map((b) => b.dataset.id)).toEqual(lista().filter((r) => r.pergunta === "velocidade").map((r) => r.id).concat(lista()[4]!.id));
    await esperar(() => useReconstrucaoStore.setState({ lista: [] }));
    expect(tela.raiz.querySelectorAll("section, h3")).toHaveLength(0);
  });

  it("um ícone por estado, com o nome do contrato; título e destaque na linha", async () => {
    const tela = await montar(createElement(ListaCalculos, { workspacePath: WS }));
    const porId = new Map(linhas(tela.raiz).map((b) => [b.dataset.id, b]));
    const esperado: [string, keyof typeof LISTA.estado][] = [
      ["0b6a4a52-7d0e-4f61-8c1b-3a5d9e2f1c01", "calculado"],
      ["1c7b5b63-8e1f-4a72-9d2c-4b6e0f3a2d02", "calculado"],
      ["7cd1b1c9-e475-4ad8-bd82-a1c46f9a8d08", "pendente"],
      ["5abf9fa7-c253-4eb6-9b60-8fa24d7e6b06", "incompleto"],
      ["6bc0a0b8-d364-4fc7-ac71-90b35e8f7c07", "ilegivel"],
      ["3e3e3e3e-0000-4000-8000-000000000003", "invalido"],
    ];
    for (const [id, estado] of esperado) {
      const b = porId.get(id)!;
      expect([b.dataset.estado, iconeDa(b)], id).toEqual([estado, LISTA.estado[estado]]);
      // ícones diferentes por estado (o desenho, não só o nome)
    }
    const desenhos = new Set(esperado.map(([id]) => porId.get(id)!.querySelector("svg")!.getAttribute("class")));
    expect(desenhos.size).toBe(5);
    const v1 = porId.get("0b6a4a52-7d0e-4f61-8c1b-3a5d9e2f1c01")!;
    expect(v1.textContent).toBe("Velocidade — Veículo 1" + "91,0 km/h · 84,9–97,1");
    expect(porId.get("5abf9fa7-c253-4eb6-9b60-8fa24d7e6b06")!.textContent).toBe("Velocidade — Veículo 2");
    // ilegível vence pendência; pendência vence o estado
    expect(estadoDaLinha({ ...lista()[2]!, legivel: false })).toBe("ilegivel");
    expect(estadoDaLinha({ ...lista()[2]!, pendentes: 0 })).toBe("calculado");
  });

  it("linha abre o cálculo; a ilegível não abre; a aberta fica marcada", async () => {
    const e = espioes();
    useReconstrucaoStore.setState({ aberto: fixtures.aberto() });
    const tela = await montar(createElement(ListaCalculos, { workspacePath: WS }));
    const [v1, v2] = linhas(tela.raiz);
    expect(v1!.getAttribute("aria-current")).toBe("true");
    expect(v2!.getAttribute("aria-current")).toBeNull();
    await clicar(v2!);
    expect(e.abrir.mock.calls).toEqual([[WS, "1c7b5b63-8e1f-4a72-9d2c-4b6e0f3a2d02"]]);
    const ilegivel = linhas(tela.raiz).find((b) => b.dataset.estado === "ilegivel")!;
    expect(ilegivel.disabled).toBe(true);
    await clicar(ilegivel);
    expect(e.abrir).toHaveBeenCalledTimes(1);
  });

  it("Novo cálculo oferece os modelos por pergunta e cria o escolhido", async () => {
    const e = espioes();
    const tela = await montar(createElement(ListaCalculos, { workspacePath: WS }));
    await clicar(botao(tela.raiz, LISTA.novo));
    const dialogo = document.querySelector<HTMLElement>('[role="dialog"]')!;
    expect(dialogo.getAttribute("aria-label")).toBe(LISTA.novo);
    // CONTRATO: M-F2-6, a pergunta da evitabilidade entra no "Novo cálculo"; M-F5-12: e a da severidade
    expect([...dialogo.querySelectorAll("h3")].map((h) => h.textContent)).toEqual([PERGUNTA.velocidade, PERGUNTA.evitavel, PERGUNTA.severidade]);
    await clicar(botao(dialogo, "Frenagem · trecho único"));
    expect(e.criar.mock.calls).toEqual([[WS, "frenagem_trecho_unico"]]);
    expect(document.querySelector('[role="dialog"]')).toBeNull();
    // registro com duas versões do mesmo modelo: um botão só, o da mais nova
    const v1 = fixtures.modelos()[0]!;
    await esperar(() => useReconstrucaoStore.setState({ modelos: [v1, { ...v1, versao: 2, titulo: "Frenagem v2" }] }));
    await clicar(botao(tela.raiz, LISTA.novo));
    const botoes = [...document.querySelectorAll<HTMLElement>('[role="dialog"] section button')].map((b) => b.textContent);
    expect(botoes).toEqual(["Frenagem v2"]);
    await clicar(botao(document.querySelector<HTMLElement>('[role="dialog"]')!, "Frenagem v2"));
    expect(e.criar.mock.calls.at(-1)).toEqual([WS, v1.id]);
    // sem modelos carregados (ou com comando em curso) não há o que escolher
    await esperar(() => useReconstrucaoStore.setState({ modelos: [] }));
    expect(botao(tela.raiz, LISTA.novo).disabled).toBe(true);
  });
});

describe("cabeçalho do cálculo", () => {
  beforeEach(() => useReconstrucaoStore.setState({ aberto: fixtures.aberto() }));

  it("mostra a pergunta, o título e o modelo; sem cálculo, nada", async () => {
    const tela = await montar(createElement(Calculo, { workspacePath: WS }));
    const cab = tela.raiz.querySelector("header")!;
    expect(textosVisiveis(cab)).toEqual([PERGUNTA.velocidade, doc.titulo, "Frenagem · trecho único"]);
    expect(cab.querySelector("h2")!.textContent).toBe(doc.titulo);
    expect([...tela.raiz.querySelectorAll("[data-coluna]")].map((c) => c.getAttribute("data-coluna"))).toEqual(["entra", "sai"]);
    await esperar(() => useReconstrucaoStore.setState({ aberto: null }));
    expect(tela.raiz.innerHTML).toBe("");
  });

  it("renomear: Enter grava uma vez, sair do campo grava, Esc desiste, igual ou vazio não grava", async () => {
    const e = espioes();
    const tela = await montar(createElement(Calculo, { workspacePath: WS }));
    const campoTitulo = async () => {
      await clicar(botao(tela.raiz.querySelector("header")!, LISTA.renomear));
      return tela.raiz.querySelector<HTMLInputElement>(`input[aria-label="${LISTA.renomear}"]`)!;
    };
    let c = await campoTitulo();
    expect(c.value).toBe(doc.titulo);
    await digitar(c, "  Veículo 1 · marca F1 ", { aos: 30 });
    await tecla(c, "Enter");
    await sair(c);
    expect(e.renomear.mock.calls).toEqual([[WS, "Veículo 1 · marca F1"]]);
    expect(tela.raiz.querySelector("input")).toBeNull();

    // Enter e a saída do campo antes de a tela redesenhar (o navegador tira o foco do campo que some)
    c = await campoTitulo();
    await digitar(c, "Uma vez só", { aos: 30 });
    await act(async () => {
      c.dispatchEvent(new KeyboardEvent("keydown", { key: "Enter", bubbles: true }));
      c.dispatchEvent(new FocusEvent("focusout", { bubbles: true }));
    });
    expect(e.renomear.mock.calls.slice(1)).toEqual([[WS, "Uma vez só"]]);
    e.renomear.mockClear();
    e.renomear.mockResolvedValue(undefined);

    c = await campoTitulo();
    await digitar(c, "Pela saída do campo", { aos: 30 });
    await sair(c);
    expect(e.renomear.mock.calls.at(-1)).toEqual([WS, "Pela saída do campo"]);

    c = await campoTitulo();
    await digitar(c, "Desisti", { aos: 30 });
    await tecla(c, "Escape");
    await sair(c);
    // Esc e a saída do campo no mesmo instante (o campo some com o foco nele)
    c = await campoTitulo();
    await digitar(c, "Desisti de novo", { aos: 30 });
    await act(async () => {
      c.dispatchEvent(new KeyboardEvent("keydown", { key: "Escape", bubbles: true }));
      c.dispatchEvent(new FocusEvent("focusout", { bubbles: true }));
    });
    c = await campoTitulo();
    await digitar(c, "   ", { aos: 30 });
    await tecla(c, "Enter");
    c = await campoTitulo();
    await tecla(c, "Enter");
    expect(e.renomear).toHaveBeenCalledTimes(1);
  });

  it("Duplicar, Excluir (com confirmação) e Fechar", async () => {
    const e = espioes();
    const tela = await montar(createElement(Calculo, { workspacePath: WS }));
    const cab = tela.raiz.querySelector("header")!;
    await clicar(botao(cab, LISTA.duplicar));
    expect(e.duplicar.mock.calls).toEqual([[WS, doc.id]]);

    await clicar(botao(cab, LISTA.excluir));
    let dialogo = document.querySelector<HTMLElement>('[role="dialog"]')!;
    expect(dialogo.getAttribute("aria-label")).toBe(LISTA.excluirTitulo);
    expect(dialogo.textContent).toContain(doc.titulo);
    await clicar(botao(dialogo, LISTA.cancelar));
    expect(e.excluir).not.toHaveBeenCalled();
    await clicar(botao(cab, LISTA.excluir));
    dialogo = document.querySelector<HTMLElement>('[role="dialog"]')!;
    const confirmar = [...dialogo.querySelectorAll("footer button")].find((b) => b.textContent === LISTA.excluir) as HTMLElement;
    await clicar(confirmar);
    expect(e.excluir.mock.calls).toEqual([[WS, doc.id]]);

    await clicar(botao(cab, ACOES.fechar));
    expect(useReconstrucaoStore.getState().aberto).toBeNull();
  });

  it("com comando em curso os botões que gravam ficam desligados", async () => {
    useReconstrucaoStore.setState({ ocupado: true });
    const tela = await montar(createElement(Calculo, { workspacePath: WS }));
    const cab = tela.raiz.querySelector("header")!;
    expect([LISTA.renomear, LISTA.duplicar, LISTA.excluir].map((r) => botao(cab, r).disabled)).toEqual([true, true, true]);
  });
});

describe("módulo", () => {
  const abrirCaso = (id: string) => useWorkspaceStore.setState({ activeOccurrence: { id } as Occurrence, activeWorkspacePath: WS });

  it("carrega o caso ao montar e fecha o cálculo de outro caso", async () => {
    const e = espioes();
    abrirCaso("outro-caso");
    useReconstrucaoStore.setState({ aberto: fixtures.aberto() });
    await montar(createElement(ReconstrucaoModule));
    expect(e.carregar.mock.calls).toEqual([[WS]]);
    expect(useReconstrucaoStore.getState().aberto).toBeNull();
    desmontarTudo();
    // o mesmo caso: fica aberto
    abrirCaso(doc.occurrence_id);
    useReconstrucaoStore.setState({ aberto: fixtures.aberto() });
    const tela = await montar(createElement(ReconstrucaoModule));
    expect(useReconstrucaoStore.getState().aberto).not.toBeNull();
    expect(tela.raiz.querySelector('[data-testid="reconstrucao-calculo"]')).not.toBeNull();
  });

  it("voltar ao módulo com um cálculo aberto reabre o cálculo: o estado das origens e as medidas são os de agora", async () => {
    const e = espioes();
    abrirCaso(doc.occurrence_id);
    useReconstrucaoStore.setState({ aberto: fixtures.aberto() });
    await montar(createElement(ReconstrucaoModule));
    await esperar();
    expect(e.carregar.mock.calls).toEqual([[WS]]);
    expect(e.abrir.mock.calls).toEqual([[WS, doc.id]]);
    desmontarTudo();
    // sem cálculo aberto, só a lista
    e.abrir.mockClear();
    useReconstrucaoStore.setState({ aberto: null });
    await montar(createElement(ReconstrucaoModule));
    await esperar();
    expect(e.abrir).not.toHaveBeenCalled();
  });

  it("troca de caso com comando em curso: carrega o caso novo quando o comando termina e fecha o que ele trouxer do anterior", async () => {
    // o carregar de mentira recusa com `ocupado`, como o de verdade
    const aceitos: string[] = [];
    const carregar = vi.fn((ws: string) => {
      if (useReconstrucaoStore.getState().ocupado) return Promise.reject(new Error("ocupado"));
      aceitos.push(ws);
      return Promise.resolve();
    });
    useReconstrucaoStore.setState({ carregar });
    abrirCaso(doc.occurrence_id);
    useReconstrucaoStore.setState({ aberto: fixtures.aberto() });
    await montar(createElement(ReconstrucaoModule));
    expect(aceitos).toEqual([WS]);
    // um comando do caso anterior está em curso quando o perito abre outro caso
    await esperar(() => useReconstrucaoStore.setState({ ocupado: true }));
    await esperar(() => useWorkspaceStore.setState({ activeOccurrence: { id: "caso-b" } as Occurrence, activeWorkspacePath: "/caso-b" }));
    expect(useReconstrucaoStore.getState().aberto).toBeNull();
    // a resposta do comando traz o cálculo do caso anterior e solta a vez
    await esperar(() => useReconstrucaoStore.setState({ aberto: fixtures.aberto(), ocupado: false }));
    expect(aceitos).toEqual([WS, "/caso-b"]);
    expect(useReconstrucaoStore.getState().aberto).toBeNull();
    // e não carrega de novo a cada comando
    await esperar(() => useReconstrucaoStore.setState({ ocupado: true }));
    await esperar(() => useReconstrucaoStore.setState({ ocupado: false }));
    expect(aceitos).toEqual([WS, "/caso-b"]);
  });

  it("erro da store: mensagem do catálogo; fora do catálogo, o texto do sistema; fechar limpa", async () => {
    espioes();
    abrirCaso(doc.occurrence_id);
    useReconstrucaoStore.setState({ erro: { codigo: "valor_alterado", detalhe: "d" } });
    const tela = await montar(createElement(ReconstrucaoModule));
    const alerta = () => tela.raiz.querySelector<HTMLElement>('[role="alert"]');
    expect(alerta()!.textContent).toBe(MENSAGEM.valor_alterado);
    await esperar(() => useReconstrucaoStore.setState({ erro: { codigo: "erro", detalhe: "database error: disco cheio" } }));
    expect(alerta()!.textContent).toBe("database error: disco cheio");
    await clicar(botao(alerta()!, ACOES.fechar));
    expect([useReconstrucaoStore.getState().erro, alerta()]).toEqual([null, null]);
  });

  it("só rótulos do contrato e dados na tela; nenhum texto de exemplo em campo", async () => {
    espioes();
    abrirCaso(doc.occurrence_id);
    useReconstrucaoStore.setState({ aberto: fixtures.aberto(), erro: { codigo: "revisao", detalhe: "" } });
    const tela = await montar(createElement(ReconstrucaoModule));
    await clicar(botao(tela.raiz, LISTA.novo));
    await clicar(botao(tela.raiz.querySelector("header")!, LISTA.renomear));
    const textos = (o: unknown): string[] => (typeof o === "string" ? [o] : o && typeof o === "object" ? Object.values(o).flatMap(textos) : []);
    const rotulos = new Set([MODULO, ...textos([PERGUNTA, LISTA, ENTRA, PROCEDENCIA, SAI, ACOES, NIVEL, ORIGEM, VIRADA, MENSAGEM])]);
    const dados = new Set([...lista().flatMap((r) => [r.titulo, r.destaque ?? ""]), ...fixtures.modelos().map((m) => m.titulo), doc.titulo]);
    const vistos = textosVisiveis(document.body);
    expect(vistos.length).toBeGreaterThan(8);
    for (const t of vistos) expect(rotulos.has(t) || dados.has(t), t).toBe(true);
    for (const t of vistos) expect(t.toLowerCase()).not.toMatch(/em breve|clique|selecione|aqui|exemplo/);
    // nome acessível também só do contrato
    for (const el of document.body.querySelectorAll("[aria-label], [title]")) {
      for (const a of ["aria-label", "title"]) {
        const v = el.getAttribute(a);
        if (v != null) expect(rotulos.has(v) || dados.has(v), v).toBe(true);
      }
    }
    expect(document.body.querySelectorAll("[placeholder]")).toHaveLength(0);
  });
});

describe("larguras (CSS)", () => {
  const pasta = join(process.cwd(), "src/modules/reconstrucao");
  const css = (f: string) => readFileSync(join(pasta, f), "utf8").replace(/\/\*[\s\S]*?\*\//g, "");
  const arquivos = ["ReconstrucaoModule.module.css", "Calculo.module.css", "lista/ListaCalculos.module.css"];

  it("lista com 244 px e colunas que encolhem", () => {
    expect(css("ReconstrucaoModule.module.css")).toMatch(/grid-template-columns:\s*244px minmax\(0, 1fr\);/);
    const calculo = css("Calculo.module.css");
    expect(calculo).toMatch(/\.colunas\s*\{[^}]*grid-template-columns:\s*minmax\(0, 1fr\) minmax\(0, 1fr\);/);
    // toda trilha de grade do T1 é fixa de 244 px ou encolhe
    for (const f of arquivos)
      for (const m of css(f).matchAll(/grid-template-columns:\s*([^;]+);/g)) expect(m[1]!.replace(/244px|minmax\(0, 1fr\)/g, "").trim(), f).toBe("");
  });

  it("nenhum min-width fixo nem largura fixa maior que a coluna", () => {
    for (const f of arquivos) {
      const texto = css(f);
      for (const m of texto.matchAll(/min-width:\s*([^;]+);/g)) expect(m[1], f).toBe("0");
      for (const m of texto.matchAll(/(?:^|[\s;{])width:\s*(\d+(?:\.\d+)?)px/g)) expect(Number(m[1]), f).toBeLessThanOrEqual(244);
    }
  });
});
