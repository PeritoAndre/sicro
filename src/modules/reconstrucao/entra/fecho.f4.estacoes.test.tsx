// @vitest-environment happy-dom
/**
 * Fecho da F4 (leve 9, T9-revisão D2 e D3): o total de estações na tela é o maior visto do documento aberto. Uma
 * estação que perde a última entrada por fora do bloco (o "Tirar" do editor) fica, vazia; tirar uma estação gravada
 * com a gravação falhando não leva junto a vazia do fim.
 */

import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { CalculoDoc, DescricaoModelo, EntradaVinculada } from "@domain/reconstrucao";

const cmd = vi.hoisted(() => ({ listCroquis: vi.fn(), readCroqui: vi.fn(), reconstrucaoResumosBiblioteca: vi.fn() }));
vi.mock("@core/commands", () => ({ commands: cmd }));

import { botao, clicar, desmontarTudo, esperar, montar } from "@modules/edicao/inspetor/testeTela";
import { modeloDe, type MudancaDeItens } from "../documento";
import { ESTACOES } from "../rotulos";
import { ESTADO_INICIAL, useReconstrucaoStore } from "../store/reconstrucaoStore";
import { fixtures } from "../testeFixtures";
import { PainelEntradas } from "./PainelEntradas";

const WS = "/caso";
type Mudar = (m: DescricaoModelo, d: CalculoDoc) => MudancaDeItens;

const informado = (chave: string, item: number, valor: number): EntradaVinculada => ({
  chave,
  item,
  unidade: "m",
  distribuicao: { tipo: "fixo", valor },
  procedencia: { tipo: "informado", fonte: "trena" },
});

/** A guinada da fixture sem resultado, com as estações dadas (corda e flecha em m). */
function guinadaCom(estacoes: [number, number][]): CalculoDoc {
  const doc = fixtures.guinada();
  const fora = doc.entradas.filter((x) => x.chave !== "c" && x.chave !== "m");
  return { ...doc, estado: "incompleto", resultado: null, problemas: [], entradas: [...fora, ...estacoes.flatMap(([c, m], k) => [informado("c", k, c), informado("m", k, m)])] };
}

function preparar(doc: CalculoDoc, falha = false) {
  const definirItens = vi.fn(async (_ws: string, mudar: Mudar) => {
    if (falha) throw new Error("gravação recusada");
    const atual = useReconstrucaoStore.getState().aberto!;
    const m = modeloDe(fixtures.modelos(), atual.doc)!;
    useReconstrucaoStore.setState({ aberto: { ...atual, doc: { ...atual.doc, ...mudar(m, atual.doc) } } });
  });
  useReconstrucaoStore.setState({
    aberto: { doc, origens: [], avisos: [] },
    modelos: fixtures.modelos(),
    medidas: fixtures.medidas(),
    biblioteca: fixtures.biblioteca(),
    definirItens,
    definirEntrada: vi.fn(async () => {}),
    lerOrigem: vi.fn(async () => fixtures.lidas()[0]!),
  });
  return definirItens;
}

const titulos = (raiz: HTMLElement) => [...raiz.querySelectorAll<HTMLElement>("[data-item-grupo]")].map((t) => t.querySelector("h4")!.textContent);
const tirar = (raiz: HTMLElement, k: number) =>
  (raiz.querySelector<HTMLElement>(`[data-item-grupo="${k}"]`)!.firstElementChild as HTMLElement).querySelector<HTMLButtonElement>(`button[aria-label="${ESTACOES.tirar}"]`)!;
const DUAS = [`Estação 1 · ${ESTACOES.inicio}`, "Estação 2"];

beforeEach(() => cmd.listCroquis.mockReset().mockResolvedValue([]));
afterEach(() => {
  desmontarTudo();
  useReconstrucaoStore.setState(ESTADO_INICIAL);
});

describe("fecho F4: o total de estações na tela", () => {
  it("D3: documento reaberto, a estação 2 perde as duas entradas pelo editor: o bloco fica, vazio", async () => {
    const doc = guinadaCom([
      [30, 1.2],
      [20, 0.6],
    ]);
    preparar(doc);
    const { raiz } = await montar(<PainelEntradas workspacePath={WS} />);
    expect(titulos(raiz)).toEqual(DUAS);
    const atual = useReconstrucaoStore.getState().aberto!;
    const sem2 = atual.doc.entradas.filter((e) => (e.item ?? 0) !== 1 || (e.chave !== "c" && e.chave !== "m"));
    useReconstrucaoStore.setState({ aberto: { ...atual, doc: { ...atual.doc, entradas: sem2 } } });
    await esperar();
    expect(titulos(raiz)).toEqual(DUAS);
    expect(raiz.querySelector('[data-item-grupo="1"] [data-chave="c"]')).not.toBeNull();
  });

  it("D2: com uma vazia no fim, tirar a estação 1 com a gravação falhando deixa as três na tela", async () => {
    preparar(
      guinadaCom([
        [30, 1.2],
        [20, 0.6],
      ]),
      true,
    );
    const { raiz } = await montar(<PainelEntradas workspacePath={WS} />);
    await clicar(botao(raiz, ESTACOES.acrescentar));
    await esperar();
    expect(titulos(raiz)).toEqual([...DUAS, "Estação 3"]);
    await clicar(tirar(raiz, 0));
    await clicar(botao(document.body.querySelector<HTMLElement>('[role="dialog"]')!, ESTACOES.tirarConfirma));
    await esperar();
    expect(titulos(raiz)).toEqual([...DUAS, "Estação 3"]);
  });
});
