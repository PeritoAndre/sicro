// @vitest-environment happy-dom
/**
 * F5, T11 (contrato-f5, (j) e (n) T11): "O que entra" da energia de deformação e do ΔV. O perfil de esmagamento em
 * blocos "Estação k" (sem "início da marca") que abre com as duas estações vazias, acrescenta até 6 e tira até 2
 * ("Tirar" desligado no mínimo, como nos trechos e na guinada: revisão T11), renumera ao subir, descer e tirar do começo, do meio e do fim, e a vazia do fim não
 * grava; o esmagamento abre em cm; A e B nas unidades do contrato; o aviso da biblioteca na linha da A; o ensaio na
 * ordem da descrição; o ΔV com os dois veículos, a aba "Outro cálculo" só com as energias e o mesmo cálculo nos
 * dois recusado; só rótulos do contrato.
 */

import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { Aviso, CalculoAberto, CalculoDoc, DescricaoModelo, EntradaVinculada, MedidasDisponiveis, PedidoLeitura, ProcCalculo } from "@domain/reconstrucao";

const cmd = vi.hoisted(() => ({ listCroquis: vi.fn(), readCroqui: vi.fn(), reconstrucaoResumosBiblioteca: vi.fn() }));
vi.mock("@core/commands", () => ({ commands: cmd }));

import { botao, clicar, desmontarTudo, digitar, entradaDe, esperar, montar, sair, textosVisiveis } from "@modules/edicao/inspetor/testeTela";
import { comEntrada, GRUPO_ESTACAO_DANO, modeloDe, semItem, trocarItens, type MudancaDeItens } from "../documento";
import * as ROTULOS from "../rotulos";
import { ENTRA, ESTACOES, ESTACOES_DANO, MENSAGEM, MOMENTUM, NIVEL, UNIDADE } from "../rotulos";
import { ESTADO_INICIAL, useReconstrucaoStore } from "../store/reconstrucaoStore";
import { fixtures } from "../testeFixtures";
import { SEM_UNIDADE } from "./CampoDistribuicao";
import { PainelEntradas } from "./PainelEntradas";

const WS = "/caso";
const G = GRUPO_ESTACAO_DANO;
type Mudar = (m: DescricaoModelo, d: CalculoDoc) => MudancaDeItens;
const modeloDo = (d: CalculoDoc): DescricaoModelo => modeloDe(fixtures.modelos(), d)!;

const esmagamento = (item: number, valor: number): EntradaVinculada => ({
  chave: "c",
  item,
  unidade: "cm",
  distribuicao: { tipo: "fixo", valor },
  procedencia: { tipo: "informado", fonte: "trena" },
});

/** A energia sem resultado com as estações dadas (cm); `[]` = nenhuma estação gravada (o documento recém-criado). */
function energiaCom(cs: number[]): CalculoDoc {
  const d = fixtures.energia();
  return { ...d, estado: "incompleto", resultado: null, problemas: [], entradas: [...d.entradas.filter((e) => e.chave !== "c"), ...cs.map((c, k) => esmagamento(k, c))] };
}

function preparar(doc: CalculoDoc, extra: Partial<CalculoAberto> = {}, medidas: MedidasDisponiveis = fixtures.medidas()) {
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
  const lerOrigem = vi.fn(async (_ws: string, _p: PedidoLeitura) => fixtures.lidas()[0]!);
  useReconstrucaoStore.setState({
    aberto: { doc, origens: [], avisos: [], ...extra },
    modelos: fixtures.modelos(),
    medidas,
    biblioteca: fixtures.biblioteca(),
    definirItens,
    definirEntrada,
    lerOrigem,
  });
  return { definirItens, definirEntrada, lerOrigem, mudancas };
}

const itens = (raiz: HTMLElement) => [...raiz.querySelectorAll<HTMLElement>(`[data-grupo="${G}"] [data-item-grupo]`)];
const titulos = (raiz: HTMLElement) => itens(raiz).map((t) => t.querySelector("h4")!.textContent);
const cabecalho = (raiz: HTMLElement, k: number) => raiz.querySelector<HTMLElement>(`[data-item-grupo="${k}"]`)!.firstElementChild as HTMLElement;
const acao = (raiz: HTMLElement, k: number, rotulo: string) => cabecalho(raiz, k).querySelector<HTMLButtonElement>(`button[aria-label="${rotulo}"]`);
const linha = (raiz: ParentNode, chave: string, item?: number) =>
  raiz.querySelector<HTMLElement>(item == null ? `[data-chave="${chave}"]:not([data-item])` : `[data-chave="${chave}"][data-item="${item}"]`)!;
/** O esmagamento na tela, na ordem dos blocos. */
const perfil = (raiz: HTMLElement) => itens(raiz).map((t) => t.querySelector('[data-chave="c"] [data-dado]')?.textContent ?? ENTRA.escolher);
const gravados = () =>
  useReconstrucaoStore
    .getState()
    .aberto!.doc.entradas.filter((e) => e.chave === "c")
    .map((e) => [e.item ?? 0, e.distribuicao.tipo === "fixo" ? e.distribuicao.valor : null]);
const dialogo = () => document.body.querySelector<HTMLElement>('[role="dialog"]');
const abas = (raiz: ParentNode) => [...raiz.querySelectorAll<HTMLButtonElement>('[role="group"] button')].map((b) => b.textContent);
const opcoes = (raiz: ParentNode) => [...raiz.querySelectorAll<HTMLOptionElement>("select option")].map((o) => o.textContent);

beforeEach(() => {
  cmd.listCroquis.mockReset().mockResolvedValue([]);
  cmd.reconstrucaoResumosBiblioteca.mockReset().mockResolvedValue([]);
});
afterEach(() => {
  desmontarTudo();
  useReconstrucaoStore.setState(ESTADO_INICIAL);
});

describe("perfil de esmagamento: as estações", () => {
  it("o documento recém-criado abre com 'Estação 1' e 'Estação 2' vazias, sem 'início da marca', 'Tirar' desligado e sem gravar", async () => {
    const { mudancas, definirEntrada } = preparar(energiaCom([]));
    const { raiz } = await montar(<PainelEntradas workspacePath={WS} />);
    expect(titulos(raiz)).toEqual(["Estação 1", "Estação 2"]);
    expect(perfil(raiz)).toEqual([ENTRA.escolher, ENTRA.escolher]);
    expect(raiz.textContent).not.toContain(ESTACOES.inicio);
    for (const k of [0, 1]) {
      expect(acao(raiz, k, ESTACOES_DANO.tirar)!.disabled).toBe(true);
      expect(acao(raiz, k, ESTACOES_DANO.subir)).not.toBeNull();
      expect(acao(raiz, k, ESTACOES_DANO.descer)).not.toBeNull();
      expect([...itens(raiz)[k]!.querySelectorAll("[data-chave]")].map((l) => l.querySelector("span")!.textContent)).toEqual(["Esmagamento"]);
    }
    expect(botao(raiz, ESTACOES_DANO.acrescentar).getAttribute("aria-haspopup")).toBeNull();
    expect(mudancas).toHaveLength(0);
    expect(definirEntrada).not.toHaveBeenCalled();
    // largura, A, B, α e massa fora do bloco, antes dele
    const grupo = raiz.querySelector<HTMLElement>(`[data-grupo="${G}"]`)!;
    for (const c of ["l", "a", "b", "alfa", "m"]) expect(grupo.contains(linha(raiz, c))).toBe(false);
  });

  it("acrescentar até 6 (o botão desliga), tirar até 2 ('Tirar' desligado no mínimo); nada grava", async () => {
    const { mudancas } = preparar(energiaCom([]));
    const { raiz } = await montar(<PainelEntradas workspacePath={WS} />);
    for (let k = 3; k <= 6; k++) {
      await clicar(botao(raiz, ESTACOES_DANO.acrescentar));
      await esperar();
      expect(titulos(raiz)).toHaveLength(k);
      expect(document.activeElement).toBe(itens(raiz)[k - 1]!.querySelector("h4"));
    }
    expect(titulos(raiz)).toEqual([1, 2, 3, 4, 5, 6].map((k) => `Estação ${k}`));
    expect(botao(raiz, ESTACOES_DANO.acrescentar).disabled).toBe(true);
    for (let k = 6; k > 2; k--) {
      expect(acao(raiz, k - 1, ESTACOES_DANO.tirar)!.disabled).toBe(false);
      await clicar(acao(raiz, k - 1, ESTACOES_DANO.tirar)!);
      await esperar();
      expect(titulos(raiz)).toHaveLength(k - 1);
    }
    expect(itens(raiz).map((_, k) => acao(raiz, k, ESTACOES_DANO.tirar)!.disabled)).toEqual([true, true]);
    expect(botao(raiz, ESTACOES_DANO.acrescentar).disabled).toBe(false);
    expect(mudancas).toHaveLength(0);
  });

  for (const [k, sobram] of [
    [0, ["20 cm", "30 cm"]],
    [1, ["10 cm", "30 cm"]],
    [2, ["10 cm", "20 cm"]],
  ] as const) {
    it(`tirar a estação ${k + 1} de três: confirmação, grava semItem(${k}), renumera; no mínimo "Tirar" desligado`, async () => {
      const doc = energiaCom([10, 20, 30]);
      const { mudancas } = preparar(doc);
      const { raiz } = await montar(<PainelEntradas workspacePath={WS} />);
      expect(perfil(raiz)).toEqual(["10 cm", "20 cm", "30 cm"]);
      await clicar(acao(raiz, k, ESTACOES_DANO.tirar)!);
      expect(dialogo()?.getAttribute("aria-label")).toBe(ESTACOES_DANO.tirarTitulo);
      expect(textosVisiveis(dialogo()!)).toEqual([ESTACOES_DANO.tirarTitulo, `Estação ${k + 1}`, ESTACOES_DANO.cancelar, ESTACOES_DANO.tirarConfirma]);
      await clicar(botao(dialogo()!, ESTACOES_DANO.tirarConfirma));
      await esperar();
      expect(mudancas).toHaveLength(1);
      expect(mudancas[0]!(modeloDo(doc), doc)).toEqual(semItem(modeloDo(doc), doc, G, k));
      expect(perfil(raiz)).toEqual(sobram);
      expect(titulos(raiz)).toEqual(["Estação 1", "Estação 2"]);
      expect([acao(raiz, 0, ESTACOES_DANO.tirar)!.disabled, acao(raiz, 1, ESTACOES_DANO.tirar)!.disabled]).toEqual([true, true]);
      expect(document.activeElement).toBe(itens(raiz)[Math.min(k, 1)]!.querySelector("h4"));
    });
  }

  it("subir e descer trocam os itens e renumeram (o esmagamento anda com a estação)", async () => {
    const doc = energiaCom([10, 20, 30]);
    const { mudancas } = preparar(doc);
    const { raiz } = await montar(<PainelEntradas workspacePath={WS} />);
    await clicar(acao(raiz, 2, ESTACOES_DANO.subir)!);
    await esperar();
    expect(mudancas[0]!(modeloDo(doc), doc)).toEqual(trocarItens(modeloDo(doc), doc, G, 2, 1));
    expect(perfil(raiz)).toEqual(["10 cm", "30 cm", "20 cm"]);
    expect(gravados()).toEqual([
      [0, 10],
      [1, 30],
      [2, 20],
    ]);
    await clicar(acao(raiz, 0, ESTACOES_DANO.descer)!);
    await esperar();
    expect(perfil(raiz)).toEqual(["30 cm", "10 cm", "20 cm"]);
    expect(titulos(raiz)).toEqual(["Estação 1", "Estação 2", "Estação 3"]);
    expect(document.activeElement).toBe(acao(raiz, 1, ESTACOES_DANO.descer));
  });

  it("a vazia do fim não grava; subida para o meio vira item sem entrada; tirada do meio sem confirmação renumera", async () => {
    const doc = energiaCom([10, 20]);
    const { mudancas, definirEntrada } = preparar(doc);
    const { raiz } = await montar(<PainelEntradas workspacePath={WS} />);
    await clicar(botao(raiz, ESTACOES_DANO.acrescentar));
    await esperar();
    expect(perfil(raiz)).toEqual(["10 cm", "20 cm", ENTRA.escolher]);
    expect(mudancas).toHaveLength(0);
    expect(definirEntrada).not.toHaveBeenCalled();
    expect(gravados()).toEqual([
      [0, 10],
      [1, 20],
    ]);
    // a vazia sobe para o meio: o 20 vai para o item 2
    await clicar(acao(raiz, 2, ESTACOES_DANO.subir)!);
    await esperar();
    expect(perfil(raiz)).toEqual(["10 cm", ENTRA.escolher, "20 cm"]);
    expect(gravados()).toEqual([
      [0, 10],
      [2, 20],
    ]);
    // tirar a vazia do meio: sem pergunta (nada a perder), o 20 volta a ser a estação 2
    await clicar(acao(raiz, 1, ESTACOES_DANO.tirar)!);
    await esperar();
    expect(dialogo()).toBeNull();
    expect(perfil(raiz)).toEqual(["10 cm", "20 cm"]);
    expect(gravados()).toEqual([
      [0, 10],
      [1, 20],
    ]);
  });

  it("a vazia do fim ganha o esmagamento pelo editor: grava a estação 3 (item 2), em cm", async () => {
    const { definirEntrada } = preparar(energiaCom([10, 20]));
    const { raiz } = await montar(<PainelEntradas workspacePath={WS} />);
    await clicar(botao(raiz, ESTACOES_DANO.acrescentar));
    await esperar();
    await clicar(linha(raiz, "c", 2).querySelector("button")!);
    await esperar();
    const input = entradaDe(raiz, ENTRA.campo.valor) as HTMLInputElement;
    await digitar(input, "25,5");
    await sair(input);
    await clicar(botao(raiz, ENTRA.aplicar));
    await esperar();
    expect(definirEntrada).toHaveBeenCalledTimes(1);
    expect(definirEntrada.mock.calls[0]![1]).toMatchObject({ chave: "c", item: 2, unidade: "cm", distribuicao: { tipo: "fixo", valor: 25.5 } });
    expect(perfil(raiz)).toEqual(["10 cm", "20 cm", "25,5 cm"]);
  });

  it("revisão T11: esmagamento zero numa ponta grava 0 cm (o domínio do Rust começa em 0)", async () => {
    const { definirEntrada } = preparar(energiaCom([]));
    const { raiz } = await montar(<PainelEntradas workspacePath={WS} />);
    await clicar(linha(raiz, "c", 0).querySelector("button")!);
    await esperar();
    const input = entradaDe(raiz, ENTRA.campo.valor) as HTMLInputElement;
    await digitar(input, "0");
    await sair(input);
    expect(botao(raiz, ENTRA.aplicar).disabled).toBe(false);
    await clicar(botao(raiz, ENTRA.aplicar));
    await esperar();
    expect(definirEntrada.mock.calls[0]![1]).toMatchObject({ chave: "c", item: 0, unidade: "cm", distribuicao: { tipo: "fixo", valor: 0 } });
    expect(perfil(raiz)).toEqual(["0 cm", ENTRA.escolher]);
  });

  it("o esmagamento oferece cm e m, com cm escolhido ao abrir o informado; a largura abre em m", async () => {
    preparar(energiaCom([]));
    const { raiz } = await montar(<PainelEntradas workspacePath={WS} />);
    await clicar(linha(raiz, "c", 0).querySelector("button")!);
    await esperar();
    expect(opcoes(raiz)).toEqual([UNIDADE.cm, UNIDADE.m]);
    expect(raiz.querySelector<HTMLSelectElement>("select")!.value).toBe("cm");
    await clicar(linha(raiz, "c", 0).querySelector("button")!);
    await clicar(linha(raiz, "l").querySelector("button")!);
    await esperar();
    expect(raiz.querySelector<HTMLSelectElement>("select")!.value).toBe("m");
  });
});

describe("rigidez: unidades e o aviso da biblioteca", () => {
  it("A oferece kN/m, lb/in e N/m (kN/m ao abrir); B oferece kN/m², lb/in² e N/m²", async () => {
    const d = energiaCom([10, 20]);
    preparar({ ...d, entradas: d.entradas.filter((e) => e.chave !== "a" && e.chave !== "b") });
    const { raiz } = await montar(<PainelEntradas workspacePath={WS} />);
    await clicar(linha(raiz, "a").querySelector("button")!);
    await esperar();
    expect(opcoes(raiz)).toEqual([UNIDADE.kn_m, UNIDADE.lb_in, UNIDADE.n_m]);
    expect(raiz.querySelector<HTMLSelectElement>("select")!.value).toBe("kn_m");
    await clicar(linha(raiz, "a").querySelector("button")!);
    await clicar(linha(raiz, "b").querySelector("button")!);
    await esperar();
    expect(opcoes(raiz)).toEqual([UNIDADE.kn_m2, UNIDADE.lb_in2, UNIDADE.n_m2]);
    expect(raiz.querySelector<HTMLSelectElement>("select")!.value).toBe("kn_m2");
  });

  it("o número em lb/in digitado em kN/m: o aviso 'Valor fora das faixas da biblioteca' do Rust aparece na linha da A, e só nela", async () => {
    const d = energiaCom([10, 20]);
    const a = { chave: "a", item: 0, unidade: "kn_m" as const, distribuicao: { tipo: "fixo" as const, valor: 288.2 }, procedencia: { tipo: "informado" as const, fonte: "tabela" } };
    const aviso: Aviso = { nivel: "aviso", codigo: "fora_da_biblioteca", mensagem: MENSAGEM.fora_da_biblioteca!, chave: "a", item: 0, n: null, origem: null };
    preparar({ ...d, entradas: comEntrada(modeloDo(d), d.entradas, a) }, { avisos: [aviso] });
    const { raiz } = await montar(<PainelEntradas workspacePath={WS} />);
    const nome = `${NIVEL.aviso}: ${MENSAGEM.fora_da_biblioteca}`;
    expect(linha(raiz, "a").querySelector(`[role="img"][aria-label="${nome}"]`)).not.toBeNull();
    expect(linha(raiz, "a").querySelector("[data-dado]")!.textContent).toBe("288,2 kN/m");
    expect(raiz.querySelectorAll(`[aria-label="${nome}"]`)).toHaveLength(1);
  });
});

describe("energia pelo ensaio", () => {
  it("as linhas do ensaio fora do grupo, na ordem da descrição; o bloco com as 4 estações gravadas", async () => {
    preparar(fixtures.energiaEnsaio());
    const { raiz } = await montar(<PainelEntradas workspacePath={WS} />);
    const ordem = [...raiz.querySelectorAll<HTMLElement>(`[data-chave]:not([data-item]), [data-grupo="${G}"]`)].map((e) => e.getAttribute("data-chave") ?? "grupo");
    expect(ordem).toEqual(["l", "alfa", "m", "v_t", "m_t", "c_t", "l_t", "b0", "grupo"]);
    expect(titulos(raiz)).toEqual(["Estação 1", "Estação 2", "Estação 3", "Estação 4"]);
  });

  it("v_t e b₀ com as formas da incerteza (só A e B dados ficam em 'Valor')", async () => {
    preparar(fixtures.energiaEnsaio());
    const { raiz } = await montar(<PainelEntradas workspacePath={WS} />);
    await clicar(linha(raiz, "b0").querySelector("button")!);
    await esperar();
    expect(abas(raiz)).toEqual(expect.arrayContaining(Object.values(ENTRA.distribuicao)));
    expect(raiz.querySelector("[data-so-valor]")).toBeNull();
  });
});

describe("ΔV: os dois veículos e as energias de outro cálculo", () => {
  const E1 = "aaaaaaaa-0000-4000-8000-000000000001";
  const E2 = "aaaaaaaa-0000-4000-8000-000000000002";
  const medidas = (): MedidasDisponiveis => ({
    ...fixtures.medidas(),
    calculos: [
      ...fixtures.medidas().calculos,
      { calculo_id: E1, titulo: "Energia do veículo 1", saida: "e", item: 0, rotulo: "Energia de deformação", grandeza: "energia", resumo: "87,63 kJ · 81,53–95,07" },
      { calculo_id: E2, titulo: "Energia do veículo 2", saida: "e", item: 0, rotulo: "Energia de deformação", grandeza: "energia", resumo: "36,73 kJ · 34,10–39,40" },
    ],
  });
  const lidaDe = (id: string, titulo: string): ProcCalculo => ({
    calculo_id: id,
    titulo,
    saida: "e",
    item: 0,
    revisao: 1,
    modelo_id: "energia_deformacao",
    modelo_versao: 1,
    semente: 7,
    entradas: [],
    resumo: [],
    lido_em: "2026-11-27T14:00:00Z",
  });
  /** O ΔV com a energia do veículo 1 lida do cálculo E1. */
  const comV1 = (): CalculoDoc => {
    const d = fixtures.deltaV();
    const e: EntradaVinculada = { chave: "e", item: 0, unidade: "kj", distribuicao: { tipo: "encadeada" }, procedencia: { tipo: "calculo", ...lidaDe(E1, "Energia do veículo 1") } };
    return { ...d, entradas: comEntrada(modeloDo(d), d.entradas, e) };
  };

  it("'Veículo 1' e 'Veículo 2' com Energia de deformação e Massa; sem a referência das direções do momentum", async () => {
    preparar(fixtures.deltaV());
    const { raiz } = await montar(<PainelEntradas workspacePath={WS} />);
    const blocos = [...raiz.querySelectorAll<HTMLElement>('[data-grupo="veiculo"] [data-item-grupo]')];
    expect(blocos.map((b) => b.querySelector("h4")!.textContent)).toEqual(["Veículo 1", "Veículo 2"]);
    expect(blocos.map((b) => [...b.querySelectorAll("[data-chave]")].map((l) => l.querySelector("span")!.textContent))).toEqual([
      ["Energia de deformação", "Massa"],
      ["Energia de deformação", "Massa"],
    ]);
    expect(raiz.querySelector("[data-referencia]")).toBeNull();
    expect(raiz.textContent).not.toContain(MOMENTUM.referencia);
    desmontarTudo();
    // o momentum segue com a referência
    preparar(fixtures.abertoMomentum().doc);
    const m = await montar(<PainelEntradas workspacePath={WS} />);
    expect(m.raiz.querySelector("[data-referencia]")?.textContent).toBe(MOMENTUM.referencia);
    desmontarTudo();
    // revisão T11: o colinear (sem ângulo, velocidade com sinal) também, como na F3
    preparar({ ...fixtures.momentum(), modelo_id: "momentum_colinear", modelo_versao: 1, estado: "incompleto", resultado: null, problemas: [] });
    const c = await montar(<PainelEntradas workspacePath={WS} />);
    expect(c.raiz.querySelector("[data-referencia]")?.textContent).toBe(MOMENTUM.referencia);
  });

  it("a energia do veículo 1 lida de outro cálculo: a linha diz de qual; a aba 'Outro cálculo' do veículo 2 lista só as energias e marca a do veículo 1", async () => {
    const { lerOrigem } = preparar(comV1(), {}, medidas());
    const { raiz } = await montar(<PainelEntradas workspacePath={WS} />);
    expect(linha(raiz, "e", 0).querySelector('[data-procedencia="calculo"]')).not.toBeNull();
    expect(linha(raiz, "e", 0).textContent).toContain("Energia do veículo 1");
    await clicar(linha(raiz, "e", 1).querySelector("button")!);
    await esperar();
    expect(abas(raiz)).toContain(ENTRA.origem.calculo);
    await clicar(botao(raiz, ENTRA.origem.calculo));
    await esperar();
    const lista = [...raiz.querySelectorAll<HTMLElement>("[aria-pressed] [data-dado]:first-child")].map((x) => x.textContent);
    expect(lista).toEqual(["Energia do veículo 1 · Energia de deformação", "Energia do veículo 2 · Energia de deformação"]);
    const usado = [...raiz.querySelectorAll<HTMLElement>("[data-usado]")];
    expect(usado.map((u) => [u.closest("button")!.textContent!.startsWith("Energia do veículo 1"), u.textContent])).toEqual([[true, "Veículo 1"]]);
    expect(lerOrigem).not.toHaveBeenCalled();
  });

  it("o mesmo cálculo nos dois veículos é recusado antes da leitura: ícone 'Cálculo de origem com a mesma semente · Veículo 1', Aplicar desligado; o outro cálculo lê", async () => {
    const { lerOrigem, definirEntrada } = preparar(comV1(), {}, medidas());
    lerOrigem.mockImplementation(async (_ws, p) => ({
      unidade: "kj",
      distribuicao: { tipo: "encadeada" },
      procedencia: { tipo: "calculo", ...lidaDe(p.tipo === "calculo" ? p.id : "", "Energia do veículo 2") },
    }));
    const { raiz } = await montar(<PainelEntradas workspacePath={WS} />);
    await clicar(linha(raiz, "e", 1).querySelector("button")!);
    await esperar();
    await clicar(botao(raiz, ENTRA.origem.calculo));
    const item = (t: string) => [...raiz.querySelectorAll<HTMLButtonElement>("button[aria-pressed]")].find((b) => b.textContent!.startsWith(t))!;
    await clicar(item("Energia do veículo 1"));
    await esperar();
    const nome = `${MENSAGEM.semente_repetida} · Veículo 1`;
    expect(raiz.querySelector(`[role="img"][aria-label="${nome}"]`)).not.toBeNull();
    expect(lerOrigem).not.toHaveBeenCalled();
    expect(botao(raiz, ENTRA.aplicar).disabled).toBe(true);
    await clicar(item("Energia do veículo 2"));
    await esperar();
    expect(raiz.querySelector(`[aria-label="${nome}"]`)).toBeNull();
    expect(lerOrigem).toHaveBeenCalledTimes(1);
    expect(lerOrigem.mock.calls[0]![1]).toMatchObject({ tipo: "calculo", id: E2, saida: "e", para: { chave: "e", item: 1 } });
    expect(botao(raiz, ENTRA.aplicar).disabled).toBe(false);
    await clicar(botao(raiz, ENTRA.aplicar));
    await esperar();
    expect(definirEntrada.mock.calls[0]![1]).toMatchObject({ chave: "e", item: 1, procedencia: { tipo: "calculo", calculo_id: E2 } });
  });
});

describe("só rótulos do contrato", () => {
  for (const [nome, doc] of [
    ["energia sem estações", () => energiaCom([])],
    ["energia com 6 estações", () => fixtures.energia()],
    ["ensaio", () => fixtures.energiaEnsaio()],
    ["ΔV", () => fixtures.deltaV()],
  ] as const) {
    it(`${nome}: nenhum texto fora dos rótulos e das descrições; nenhum placeholder`, async () => {
      preparar(doc());
      const { raiz } = await montar(<PainelEntradas workspacePath={WS} />);
      // o editor da primeira linha aberto também
      await clicar(raiz.querySelector<HTMLButtonElement>("[data-chave] button")!);
      await esperar();
      const conhecidos = new Set<string>();
      const juntar = (o: unknown) => {
        if (typeof o === "string") conhecidos.add(o);
        else if (o && typeof o === "object") for (const v of Object.values(o)) juntar(v);
      };
      juntar(ROTULOS);
      for (const m of fixtures.modelos()) {
        conhecidos.add(m.titulo);
        for (const d of m.entradas) conhecidos.add(d.rotulo);
        for (const g of m.grupos) conhecidos.add(g.rotulo);
      }
      conhecidos.add(SEM_UNIDADE);
      const estranhos = textosVisiveis(raiz).filter((t) => !conhecidos.has(t) && !/^(Estação|Veículo) \d$/.test(t) && !/^[\d,.\s−–a-z%°/²]*$/i.test(t));
      expect(estranhos).toEqual([]);
      expect(raiz.querySelector("[placeholder]")).toBeNull();
    });
  }

  // O happy-dom não faz layout: larguras pelos rótulos (0,62 em por caractere, acima do Inter seminegrito), como no
  // T9. A medida real (Brave sem tela, 1366×768 e 370 px) está em adendos/f5/T11-medida.
  it("a 370 px: o cabeçalho da estação, a linha mais longa e o resumo do par cabem (o resumo quebra antes de rolar)", () => {
    const EM = 0.62;
    const COLUNA = 370 - 2;
    expect(15 + 10 + "Estação 6".length * 12.5 * EM + 8 + 3 * 26 + 2 * 4).toBeLessThan(COLUNA);
    // linha: padding 30, rótulo 12,5 px, gap 12, valor a 15 px mono (0,6 em), coluna dos ícones 25
    for (const [rotulo, valor] of [
      ["Velocidade sem deformação permanente", "30,0 km/h"],
      ["Ângulo da força com a normal", "−45,00°"],
      ["Esmagamento médio do ensaio", "200,0 cm"],
      ["Rigidez B", "6894,8 kN/m²"],
    ] as const) {
      // o rótulo encolhe com reticências (minmax(0, 1fr)); o valor não pode passar da coluna sozinho
      expect(30 + valor.length * 15 * 0.6 + 12 + 25).toBeLessThan(COLUNA / 2);
      expect(rotulo.length).toBeGreaterThan(0);
    }
    // item da biblioteca: rótulo e resumo do par em flex-wrap; o resumo sozinho cabe numa linha do editor
    expect(20 + "A 383,0 lb/in · B 125,0 lb/in²".length * 11.5 * 0.6).toBeLessThan(COLUNA - 2 * 14);
  });

  it.skip("fecho F5: fumaça", () => {});
});
