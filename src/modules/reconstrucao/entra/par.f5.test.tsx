// @vitest-environment happy-dom
/**
 * F5, T11 (contrato-f5, (j) e (n) T11): o par A/B da biblioteca. Uma escolha (na A ou na B) lê as duas entradas
 * do mesmo conjunto e grava as duas numa gravação; o par íntegro tem o ícone "Par A/B da biblioteca" nas duas
 * linhas; trocar uma à mão (informado, ou de outro conjunto) desfaz o par à vista ("Par A/B desfeito" nas duas);
 * A e B só com "Valor" (o nome do ícone diz por quê); a lista mostra a condição e os dois resumos. Biblioteca de
 * teste própria (a do B4 corre em paralelo).
 */

import { readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { Biblioteca, CalculoDoc, DescricaoModelo, EntradaBiblioteca, EntradaLida, EntradaVinculada, PedidoLeitura } from "@domain/reconstrucao";

const cmd = vi.hoisted(() => ({ listCroquis: vi.fn(), readCroqui: vi.fn(), reconstrucaoResumosBiblioteca: vi.fn() }));
vi.mock("@core/commands", () => ({ commands: cmd }));

import { botao, clicar, desmontarTudo, digitar, entradaDe, esperar, montar, sair } from "@modules/edicao/inspetor/testeTela";
import { comEntrada, MODELO_ENERGIA, MODELO_ENERGIA_ENSAIO, modeloDe, type MudancaDeItens } from "../documento";
import { ENTRA, MENSAGEM, RIGIDEZ } from "../rotulos";
import { ESTADO_INICIAL, useReconstrucaoStore } from "../store/reconstrucaoStore";
import { fixtures } from "../testeFixtures";
import { estadoDoPar, membrosDoPar, parceiraNaBiblioteca, SEM_INCERTEZA } from "./entrada";
import { PainelEntradas } from "./PainelEntradas";

const WS = "/caso";
type Mudar = (m: DescricaoModelo, d: CalculoDoc) => MudancaDeItens;
const modeloDo = (d: CalculoDoc): DescricaoModelo => modeloDe(fixtures.modelos(), d)!;

/** Biblioteca de teste: dois conjuntos de rigidez (Hicks 1993, Tab. 1, frente, classes 2 e 3) e um atrito. */
function bibliotecaDeTeste(): Biblioteca {
  const base = fixtures.biblioteca();
  const modelo = { ...base.entradas[0]!, conferencia: "secundaria_aberta" as const, conferido_em: "Hicks 1993, p. 57, Tab. 1", observacao: "b₀ não informado na fonte" };
  const rig = (classe: number, eixos: string, k: "a" | "b", v: number): EntradaBiblioteca => ({
    ...modelo,
    id: `teste_t1_frente_c${classe}_${k}`,
    grandeza: k === "a" ? "rigidez_a" : "rigidez_b",
    rotulo: `Tab. 1 · frente · classe ${classe}`,
    condicao: [
      { chave: "tabela", valor: "Tab. 1" },
      { chave: "setor", valor: "frente" },
      { chave: "classe", valor: `${classe} · ${eixos}` },
    ],
    unidade: k === "a" ? "lb_in" : "lb_in2",
    distribuicao: { tipo: "fixo", valor: v },
    conjunto: `teste_t1_frente_c${classe}`,
  });
  return {
    ...base,
    entradas: [
      ...base.entradas,
      rig(2, "94,8–101,6 in (2408–2581 mm)", "a", 259.4),
      rig(2, "94,8–101,6 in (2408–2581 mm)", "b", 43.2),
      rig(3, "101,6–110,4 in (2581–2804 mm)", "a", 317.4),
      rig(3, "101,6–110,4 in (2581–2804 mm)", "b", 55.9),
    ],
  };
}
const RESUMO: Record<string, string> = {
  teste_t1_frente_c2_a: "259,4 lb/in",
  teste_t1_frente_c2_b: "43,2 lb/in²",
  teste_t1_frente_c3_a: "317,4 lb/in",
  teste_t1_frente_c3_b: "55,9 lb/in²",
};

const lida = (e: EntradaBiblioteca): EntradaLida => ({ unidade: e.unidade, distribuicao: e.distribuicao, procedencia: { tipo: "biblioteca", versao: "teste", entrada: e } });
const daBiblioteca = (chave: string, id: string): EntradaVinculada => {
  const e = bibliotecaDeTeste().entradas.find((x) => x.id === id)!;
  return { chave, item: 0, ...lida(e) };
};
const informado = (chave: string, valor: number): EntradaVinculada => ({
  chave,
  item: 0,
  unidade: chave === "a" ? "kn_m" : "kn_m2",
  distribuicao: { tipo: "fixo", valor },
  procedencia: { tipo: "informado", fonte: "fabricante" },
});

function energiaCom(...es: EntradaVinculada[]): CalculoDoc {
  const d = fixtures.energia();
  let entradas = d.entradas.filter((e) => e.chave !== "a" && e.chave !== "b");
  for (const e of es) entradas = comEntrada(modeloDo(d), entradas, e);
  return { ...d, estado: "incompleto", resultado: null, problemas: [], entradas };
}

function preparar(doc: CalculoDoc) {
  const mudancas: Mudar[] = [];
  const definirItens = vi.fn(async (_ws: string, mudar: Mudar) => {
    mudancas.push(mudar);
    const atual = useReconstrucaoStore.getState().aberto!;
    useReconstrucaoStore.setState({ aberto: { ...atual, doc: { ...atual.doc, ...mudar(modeloDo(atual.doc), atual.doc) } } });
  });
  const definirEntrada = vi.fn(async (_ws: string, e: EntradaVinculada) => {
    const atual = useReconstrucaoStore.getState().aberto!;
    useReconstrucaoStore.setState({ aberto: { ...atual, doc: { ...atual.doc, entradas: comEntrada(modeloDo(atual.doc), atual.doc.entradas, e) } } });
  });
  const bib = bibliotecaDeTeste();
  // como a store: uma leitura por vez (a segunda, com a primeira em curso, é recusada com "ocupado")
  let ocupado = false;
  const lerOrigem = vi.fn(async (_ws: string, p: PedidoLeitura) => {
    if (ocupado) throw new Error("ocupado");
    ocupado = true;
    try {
      await Promise.resolve();
      if (p.tipo !== "biblioteca") throw new Error("origem_invalida");
      return lida(bib.entradas.find((e) => e.id === p.id)!);
    } finally {
      ocupado = false;
    }
  });
  useReconstrucaoStore.setState({
    aberto: { doc, origens: [], avisos: [] },
    modelos: fixtures.modelos(),
    medidas: fixtures.medidas(),
    biblioteca: bib,
    definirItens,
    definirEntrada,
    lerOrigem,
  });
  return { definirItens, definirEntrada, lerOrigem, mudancas };
}

const linha = (raiz: ParentNode, chave: string) => raiz.querySelector<HTMLElement>(`[data-chave="${chave}"]:not([data-item])`)!;
const parDa = (raiz: ParentNode, chave: string) => {
  const i = linha(raiz, chave).querySelector<HTMLElement>("[data-par]");
  return i ? [i.getAttribute("role"), i.getAttribute("aria-label")] : null;
};
const gravada = (chave: string) => useReconstrucaoStore.getState().aberto!.doc.entradas.find((e) => e.chave === chave && (e.item ?? 0) === 0)!;
const idDa = (chave: string) => {
  const p = gravada(chave).procedencia;
  return p.tipo === "biblioteca" ? p.entrada.id : p.tipo;
};
const PAR = ["img", RIGIDEZ.par];
const DESFEITO = ["img", RIGIDEZ.parDesfeito];

beforeEach(() => {
  cmd.listCroquis.mockReset().mockResolvedValue([]);
  cmd.reconstrucaoResumosBiblioteca.mockReset().mockResolvedValue(Object.entries(RESUMO).map(([id, texto]) => ({ id, texto })));
});
afterEach(() => {
  desmontarTudo();
  useReconstrucaoStore.setState(ESTADO_INICIAL);
});

async function abrirBiblioteca(raiz: HTMLElement, chave: string) {
  await clicar(linha(raiz, chave).querySelector("button")!);
  await esperar();
  await clicar(botao(raiz, ENTRA.origem.biblioteca));
  await esperar();
}
const itemDaLista = (raiz: HTMLElement, classe: number) => [...raiz.querySelectorAll<HTMLButtonElement>("button[aria-pressed]")].find((b) => b.textContent!.includes(`classe ${classe}`))!;

describe("a aba Biblioteca da rigidez", () => {
  it("um item por conjunto, com a condição (tabela, setor, classe, entre-eixos em in e mm) e os dois resumos, A antes de B", async () => {
    preparar(energiaCom());
    const { raiz } = await montar(<PainelEntradas workspacePath={WS} />);
    for (const chave of ["a", "b"]) {
      await abrirBiblioteca(raiz, chave);
      const itens = [...raiz.querySelectorAll<HTMLElement>("li")].filter((li) => li.querySelector(":scope > [data-condicao]"));
      expect(itens.map((li) => [li.querySelector("[data-par]")!.textContent, li.querySelector("[data-condicao]")!.textContent])).toEqual([
        ["A 259,4 lb/in · B 43,2 lb/in²", "Tab. 1; frente; 2 · 94,8–101,6 in (2408–2581 mm)"],
        ["A 317,4 lb/in · B 55,9 lb/in²", "Tab. 1; frente; 3 · 101,6–110,4 in (2581–2804 mm)"],
      ]);
      await clicar(linha(raiz, chave).querySelector("button")!);
    }
  });
});

describe("escolher o par grava A e B numa gravação", () => {
  for (const chave of ["a", "b"]) {
    it(`pela linha ${chave.toUpperCase()}: lê as duas do conjunto, uma gravação (definirItens), "Par A/B da biblioteca" nas duas linhas`, async () => {
      const doc = energiaCom(informado("a", 50), informado("b", 500));
      const { definirItens, definirEntrada, lerOrigem, mudancas } = preparar(doc);
      const { raiz } = await montar(<PainelEntradas workspacePath={WS} />);
      expect([parDa(raiz, "a"), parDa(raiz, "b")]).toEqual([null, null]);
      await abrirBiblioteca(raiz, chave);
      await clicar(itemDaLista(raiz, 3));
      await esperar();
      expect(lerOrigem.mock.calls.map((c) => (c[1].tipo === "biblioteca" ? c[1].id : "")).sort()).toEqual(["teste_t1_frente_c3_a", "teste_t1_frente_c3_b"]);
      await clicar(botao(raiz, ENTRA.aplicar));
      await esperar();
      expect(definirItens).toHaveBeenCalledTimes(1);
      expect(definirEntrada).not.toHaveBeenCalled();
      const depois = mudancas[0]!(modeloDo(doc), doc);
      const ids = depois.entradas.filter((e) => e.chave === "a" || e.chave === "b").map((e) => [e.chave, e.procedencia.tipo === "biblioteca" ? e.procedencia.entrada.id : "", e.unidade]);
      expect(ids).toEqual([
        ["a", "teste_t1_frente_c3_a", "lb_in"],
        ["b", "teste_t1_frente_c3_b", "lb_in2"],
      ]);
      // as outras entradas ficam como estavam
      expect(depois.entradas.filter((e) => e.chave !== "a" && e.chave !== "b")).toEqual(doc.entradas.filter((e) => e.chave !== "a" && e.chave !== "b"));
      expect([parDa(raiz, "a"), parDa(raiz, "b")]).toEqual([PAR, PAR]);
    });
  }

  it("trocar o par por outro conjunto troca os dois (o par segue íntegro)", async () => {
    preparar(energiaCom(daBiblioteca("a", "teste_t1_frente_c2_a"), daBiblioteca("b", "teste_t1_frente_c2_b")));
    const { raiz } = await montar(<PainelEntradas workspacePath={WS} />);
    expect([parDa(raiz, "a"), parDa(raiz, "b")]).toEqual([PAR, PAR]);
    await abrirBiblioteca(raiz, "b");
    await clicar(itemDaLista(raiz, 3));
    await esperar();
    await clicar(botao(raiz, ENTRA.aplicar));
    await esperar();
    expect([idDa("a"), idDa("b")]).toEqual(["teste_t1_frente_c3_a", "teste_t1_frente_c3_b"]);
    expect([parDa(raiz, "a"), parDa(raiz, "b")]).toEqual([PAR, PAR]);
  });
});

describe("trocar um à mão desfaz o par à vista", () => {
  it("B informado à mão: 'Par A/B desfeito' nas duas linhas; A informado de volta: nenhum ícone", async () => {
    preparar(energiaCom(daBiblioteca("a", "teste_t1_frente_c2_a"), daBiblioteca("b", "teste_t1_frente_c2_b")));
    const { raiz } = await montar(<PainelEntradas workspacePath={WS} />);
    await clicar(linha(raiz, "b").querySelector("button")!);
    await esperar();
    await clicar(botao(raiz, ENTRA.origem.informado));
    const v = entradaDe(raiz, ENTRA.campo.valor) as HTMLInputElement;
    await digitar(v, "600");
    await sair(v);
    await clicar(botao(raiz, ENTRA.aplicar));
    await esperar();
    expect([idDa("a"), idDa("b")]).toEqual(["teste_t1_frente_c2_a", "informado"]);
    expect([parDa(raiz, "a"), parDa(raiz, "b")]).toEqual([DESFEITO, DESFEITO]);
    // os dois informados: não há par a mostrar
    useReconstrucaoStore.setState({ aberto: { doc: energiaCom(informado("a", 50), informado("b", 600)), origens: [], avisos: [] } });
    await esperar();
    expect([parDa(raiz, "a"), parDa(raiz, "b")]).toEqual([null, null]);
  });

  it("A de uma classe e B de outra (documento gravado assim) não ficam em silêncio: 'Par A/B desfeito' nas duas", async () => {
    preparar(energiaCom(daBiblioteca("a", "teste_t1_frente_c2_a"), daBiblioteca("b", "teste_t1_frente_c3_b")));
    const { raiz } = await montar(<PainelEntradas workspacePath={WS} />);
    expect([parDa(raiz, "a"), parDa(raiz, "b")]).toEqual([DESFEITO, DESFEITO]);
  });

  it("B que falta (tirada) com A da biblioteca: desfeito, também na linha 'Escolher'", async () => {
    preparar(energiaCom(daBiblioteca("a", "teste_t1_frente_c2_a")));
    const { raiz } = await montar(<PainelEntradas workspacePath={WS} />);
    expect(linha(raiz, "b").textContent).toContain(ENTRA.escolher);
    expect([parDa(raiz, "a"), parDa(raiz, "b")]).toEqual([DESFEITO, DESFEITO]);
  });

  it("estadoDoPar e parceiraNaBiblioteca: só a rigidez forma par; frenagem sem par", () => {
    const bib = bibliotecaDeTeste();
    const m = modeloDo(fixtures.energia());
    expect(parceiraNaBiblioteca(bib, m, "a", "teste_t1_frente_c2_a")?.entrada.id).toBe("teste_t1_frente_c2_b");
    expect(parceiraNaBiblioteca(bib, m, "b", "teste_t1_frente_c3_b")?.descricao.chave).toBe("a");
    expect(parceiraNaBiblioteca(bib, m, "a", bib.entradas[0]!.id)).toBeNull();
    const f = fixtures.calculo();
    expect(estadoDoPar(modeloDo(f), bib, f)).toBeNull();
  });
});

describe("A e B só com 'Valor'", () => {
  it("informado: sem as formas da incerteza; ícone 'Rigidez sem incerteza' junto do valor; unidade à escolha", async () => {
    preparar(energiaCom(informado("a", 50), informado("b", 500)));
    const { raiz } = await montar(<PainelEntradas workspacePath={WS} />);
    for (const chave of ["a", "b"]) {
      await clicar(linha(raiz, chave).querySelector("button")!);
      await esperar();
      const formas = [...raiz.querySelectorAll<HTMLButtonElement>("button[aria-pressed]")].map((b) => b.textContent);
      expect(formas).toEqual([ENTRA.origem.biblioteca, ENTRA.origem.informado]);
      const icone = entradaDe(raiz, ENTRA.campo.valor).parentElement!.querySelector("[data-so-valor]")!;
      expect([icone.getAttribute("role"), icone.getAttribute("aria-label")]).toEqual(["img", MENSAGEM.rigidez_sem_incerteza]);
      expect(raiz.querySelector("select")).not.toBeNull();
      await clicar(linha(raiz, chave).querySelector("button")!);
    }
  });

  it("da biblioteca: o valor travado, sem as formas da incerteza; α segue com as formas", async () => {
    preparar(energiaCom(daBiblioteca("a", "teste_t1_frente_c2_a"), daBiblioteca("b", "teste_t1_frente_c2_b")));
    const { raiz } = await montar(<PainelEntradas workspacePath={WS} />);
    await clicar(linha(raiz, "a").querySelector("button")!);
    await esperar();
    const formas = [...raiz.querySelectorAll<HTMLButtonElement>("button[aria-pressed]")].map((b) => b.textContent);
    for (const f of Object.values(ENTRA.distribuicao)) expect(formas).not.toContain(f);
    expect((entradaDe(raiz, ENTRA.campo.valor) as HTMLInputElement).readOnly).toBe(true);
    expect(raiz.querySelector("[data-so-valor]")).not.toBeNull();
    await clicar(linha(raiz, "a").querySelector("button")!);
    await clicar(linha(raiz, "alfa").querySelector("button")!);
    await esperar();
    const formasAlfa = [...raiz.querySelectorAll<HTMLButtonElement>("button[aria-pressed]")].map((b) => b.textContent);
    expect(formasAlfa).toEqual(expect.arrayContaining(Object.values(ENTRA.distribuicao)));
    expect(raiz.querySelector("[data-so-valor]")).toBeNull();
  });

  it("teclado: Tab chega ao item da biblioteca, Enter escolhe, Tab chega a 'Aplicar', Enter grava o par", async () => {
    const { definirItens } = preparar(energiaCom(informado("a", 50), informado("b", 500)));
    const { raiz } = await montar(<PainelEntradas workspacePath={WS} />);
    await abrirBiblioteca(raiz, "a");
    // os itens e Aplicar são botões nativos (Enter e espaço disparam o clique): a ordem de foco é a do DOM
    const focaveis = [...raiz.querySelectorAll<HTMLElement>("button:not(:disabled), input, select, [tabindex='0']")].filter((e) => raiz.querySelector("[class*=editor]")!.contains(e));
    const iItem = focaveis.indexOf(itemDaLista(raiz, 2));
    expect(iItem).toBeGreaterThan(-1);
    itemDaLista(raiz, 2).focus();
    await clicar(itemDaLista(raiz, 2));
    await esperar();
    const aplicar = botao(raiz, ENTRA.aplicar);
    const depois = [...raiz.querySelectorAll<HTMLElement>("button:not(:disabled), input, select, [tabindex='0']")];
    expect(depois.indexOf(aplicar)).toBeGreaterThan(depois.indexOf(itemDaLista(raiz, 2)));
    await clicar(aplicar);
    await esperar();
    expect(definirItens).toHaveBeenCalledTimes(1);
  });
});

// ---------------------------------------------------------------------------
// Revisão T11

describe("revisão T11: SEM_INCERTEZA é o espelho de `entradas_sem_incerteza` do Rust", () => {
  it("os mesmos modelos e as mesmas chaves, lidos do fonte do Rust (muda um lado sem o outro, cai)", () => {
    const pasta = join(process.cwd(), "src-tauri/src/reconstrucao/modelos");
    const rust: Record<string, string[]> = {};
    for (const f of readdirSync(pasta).filter((x) => x.endsWith(".rs"))) {
      const fonte = readFileSync(join(pasta, f), "utf8");
      const ids = Object.fromEntries([...fonte.matchAll(/pub const (\w+): &str = "([^"]+)";/g)].map((m) => [m[1]!, m[2]!]));
      for (const bloco of fonte.split(/\nimpl Modelo for /).slice(1)) {
        const lista = /fn entradas_sem_incerteza\(&self\)[^{]*\{\s*&\[([^\]]*)\]/.exec(bloco);
        if (!lista) continue;
        const id = ids[/\bid: (\w+)\.into\(\)/.exec(bloco)?.[1] ?? ""];
        expect(id, `${f}: id do modelo com o gancho`).toBeTruthy();
        rust[id!] = [...lista[1]!.matchAll(/"([^"]+)"/g)].map((m) => m[1]!);
      }
    }
    // CONTRATO: VF5-1 (verificação final): os dados do ensaio também só fixos
    expect(rust).toEqual({ [MODELO_ENERGIA]: ["a", "b"], [MODELO_ENERGIA_ENSAIO]: ["v_t", "m_t", "c_t", "l_t"] });
    expect(Object.fromEntries(Object.entries(SEM_INCERTEZA).map(([k, v]) => [k, [...v]]))).toEqual(rust);
  });
});

/** A biblioteca de verdade (a do B4; `BIBLIOTECA_F5` aponta outro arquivo, para conferir antes da integração). */
function bibliotecaReal(): Biblioteca {
  const arquivo = process.env.BIBLIOTECA_F5 ?? join(process.cwd(), "src-tauri/src/reconstrucao/biblioteca.json");
  const lida = JSON.parse(readFileSync(arquivo, "utf8")) as Biblioteca;
  const base = fixtures.biblioteca();
  return { ...base, entradas: [...base.entradas, ...lida.entradas] };
}
const REAL = bibliotecaReal();
const PARES = [...new Set(REAL.entradas.filter((e) => e.conjunto && e.conferencia !== "nao_conferida").map((e) => e.conjunto!))];
const membro = (conjunto: string, g: "rigidez_a" | "rigidez_b") => REAL.entradas.find((e) => e.conjunto === conjunto && e.grandeza === g)!;
const comReal = (e: EntradaBiblioteca, chave: string): EntradaVinculada => ({ chave, item: 0, ...lida(e) });

(PARES.length > 0 ? describe : describe.skip)(`revisão T11 com a biblioteca de verdade (${PARES.length} pares; fecho F5: B4)`, () => {
  it("cada conjunto tem uma A e uma B; parceiraNaBiblioteca leva de uma à outra, na chave certa", () => {
    expect(PARES.length).toBe(34);
    const m = modeloDo(fixtures.energia());
    for (const c of PARES) {
      const a = membro(c, "rigidez_a");
      const b = membro(c, "rigidez_b");
      expect([a.unidade, b.unidade]).toEqual(["lb_in", "lb_in2"]);
      expect(parceiraNaBiblioteca(REAL, m, "a", a.id)).toMatchObject({ descricao: { chave: "b" }, entrada: { id: b.id } });
      expect(parceiraNaBiblioteca(REAL, m, "b", b.id)).toMatchObject({ descricao: { chave: "a" }, entrada: { id: a.id } });
    }
  });

  it("toda combinação de A e B: 'par' só com o mesmo conjunto; qualquer mistura, informado ou falta é 'desfeito'", () => {
    const d = fixtures.energia();
    const m = modeloDo(d);
    const doc = (...es: EntradaVinculada[]) => {
      let entradas = d.entradas.filter((e) => e.chave !== "a" && e.chave !== "b");
      for (const e of es) entradas = comEntrada(m, entradas, e);
      return { ...d, entradas };
    };
    let pares = 0;
    for (const ca of PARES) {
      const a = comReal(membro(ca, "rigidez_a"), "a");
      expect(estadoDoPar(m, REAL, doc(a))).toBe("desfeito");
      expect(estadoDoPar(m, REAL, doc(a, informado("b", 500)))).toBe("desfeito");
      expect(estadoDoPar(m, REAL, doc(informado("a", 50), comReal(membro(ca, "rigidez_b"), "b")))).toBe("desfeito");
      for (const cb of PARES) {
        const e = estadoDoPar(m, REAL, doc(a, comReal(membro(cb, "rigidez_b"), "b")));
        expect(e, `${ca} × ${cb}`).toBe(ca === cb ? "par" : "desfeito");
        if (e === "par") pares++;
      }
    }
    expect(pares).toBe(PARES.length);
    expect(estadoDoPar(m, REAL, doc(informado("a", 50), informado("b", 500)))).toBeNull();
    // os modelos da F0 à F4 não têm par com a biblioteca de verdade
    for (const f of [fixtures.calculo(), fixtures.trechos(), fixtures.evitabilidade(), fixtures.momentum(), fixtures.guinada()]) {
      expect(membrosDoPar(modeloDo(f), REAL, f)).toEqual([]);
      expect(estadoDoPar(modeloDo(f), REAL, f)).toBeNull();
    }
  });

  it("pela tela, um conjunto depois do outro (alternando a linha A e a B): cada escolha grava A e B do mesmo conjunto numa gravação, e o par segue íntegro", async () => {
    const { definirItens, definirEntrada, lerOrigem } = preparar(energiaCom(informado("a", 50), informado("b", 500)));
    useReconstrucaoStore.setState({ biblioteca: REAL });
    lerOrigem.mockImplementation(async (_ws: string, p: PedidoLeitura) => {
      if (p.tipo !== "biblioteca") throw new Error("origem_invalida");
      return lida(REAL.entradas.find((e) => e.id === p.id)!);
    });
    cmd.reconstrucaoResumosBiblioteca.mockResolvedValue(REAL.entradas.map((e) => ({ id: e.id, texto: String(e.distribuicao.tipo === "fixo" ? e.distribuicao.valor : "") })));
    const { raiz } = await montar(<PainelEntradas workspacePath={WS} />);
    for (const [k, c] of PARES.entries()) {
      const chave = k % 2 ? "b" : "a";
      const alvo = membro(c, chave === "a" ? "rigidez_a" : "rigidez_b");
      await abrirBiblioteca(raiz, chave);
      // sem seletor de unidade com a leitura da biblioteca: a unidade é a da fonte, não se reinterpreta
      const item = [...raiz.querySelectorAll<HTMLButtonElement>("button[aria-pressed]")].find((b) => b.textContent!.startsWith(alvo.rotulo))!;
      expect(item, alvo.rotulo).toBeTruthy();
      await clicar(item);
      await esperar();
      expect(raiz.querySelector("select")).toBeNull();
      await clicar(botao(raiz, ENTRA.aplicar));
      await esperar();
      expect(definirItens).toHaveBeenCalledTimes(k + 1);
      const a = gravada("a");
      const b = gravada("b");
      expect([a.procedencia.tipo === "biblioteca" && a.procedencia.entrada.id, a.unidade, b.procedencia.tipo === "biblioteca" && b.procedencia.entrada.id, b.unidade]).toEqual([
        membro(c, "rigidez_a").id,
        "lb_in",
        membro(c, "rigidez_b").id,
        "lb_in2",
      ]);
      expect([a.distribuicao, b.distribuicao]).toEqual([membro(c, "rigidez_a").distribuicao, membro(c, "rigidez_b").distribuicao]);
      expect([parDa(raiz, "a"), parDa(raiz, "b")]).toEqual([PAR, PAR]);
    }
    expect(definirEntrada).not.toHaveBeenCalled();
  });
});

describe("revisão T11: o par lido pela metade não se aplica nem se grava", () => {
  it("com a B ainda em leitura, 'Aplicar' fica desligado; fechar o editor no meio não grava nada", async () => {
    const { definirItens, definirEntrada, lerOrigem } = preparar(energiaCom(informado("a", 50), informado("b", 500)));
    let soltar: (() => void) | null = null;
    const bib = bibliotecaDeTeste();
    lerOrigem.mockImplementation(async (_ws: string, p: PedidoLeitura) => {
      if (p.tipo !== "biblioteca") throw new Error("origem_invalida");
      // a B (a segunda leitura) espera
      if (p.id.endsWith("_b")) await new Promise<void>((r) => (soltar = r));
      return lida(bib.entradas.find((e) => e.id === p.id)!);
    });
    const { raiz } = await montar(<PainelEntradas workspacePath={WS} />);
    await abrirBiblioteca(raiz, "a");
    await clicar(itemDaLista(raiz, 3));
    await esperar();
    expect(lerOrigem).toHaveBeenCalledTimes(2);
    expect(soltar).not.toBeNull();
    expect(botao(raiz, ENTRA.aplicar).disabled).toBe(true);
    await clicar(botao(raiz, ENTRA.aplicar));
    await clicar(botao(raiz, ENTRA.cancelar));
    await esperar();
    soltar!();
    await esperar();
    expect(definirItens).not.toHaveBeenCalled();
    expect(definirEntrada).not.toHaveBeenCalled();
    expect([idDa("a"), idDa("b")]).toEqual(["informado", "informado"]);
  });

  it("a B que falha na leitura: o erro à vista e nada a aplicar (a A sozinha não se grava)", async () => {
    const { definirItens, definirEntrada, lerOrigem } = preparar(energiaCom(informado("a", 50), informado("b", 500)));
    const bib = bibliotecaDeTeste();
    lerOrigem.mockImplementation(async (_ws: string, p: PedidoLeitura) => {
      if (p.tipo !== "biblioteca" || p.id.endsWith("_b")) throw new Error("origem_ausente");
      return lida(bib.entradas.find((e) => e.id === p.id)!);
    });
    const { raiz } = await montar(<PainelEntradas workspacePath={WS} />);
    await abrirBiblioteca(raiz, "a");
    await clicar(itemDaLista(raiz, 3));
    await esperar();
    expect(raiz.querySelector(`[role="img"][aria-label="${MENSAGEM.origem_ausente}"]`)).not.toBeNull();
    expect(botao(raiz, ENTRA.aplicar).disabled).toBe(true);
    expect(definirItens).not.toHaveBeenCalled();
    expect(definirEntrada).not.toHaveBeenCalled();
  });
});

describe("revisão T11: unidade da rigidez", () => {
  it("o par da biblioteca não leva o número para o 'Informar': a aba abre vazia em kN/m (nada reinterpretado)", async () => {
    preparar(energiaCom(daBiblioteca("a", "teste_t1_frente_c2_a"), daBiblioteca("b", "teste_t1_frente_c2_b")));
    const { raiz } = await montar(<PainelEntradas workspacePath={WS} />);
    await clicar(linha(raiz, "a").querySelector("button")!);
    await esperar();
    expect(raiz.querySelector("select")).toBeNull();
    await clicar(botao(raiz, ENTRA.origem.informado));
    expect((entradaDe(raiz, ENTRA.campo.valor) as HTMLInputElement).value).toBe("");
    expect(raiz.querySelector<HTMLSelectElement>("select")!.value).toBe("kn_m");
    expect(botao(raiz, ENTRA.aplicar).disabled).toBe(true);
  });
});
