// @vitest-environment happy-dom
/**
 * F1, T4 (contrato-f1.md, (i) e (k) T4): trechos em "O que entra". Blocos e ordem; "Subir", "Descer", "Tirar trecho"
 * e quando desligam; menu de tipos e teto; confirmações (com perda) e ação direta (sem perda); cada ação grava pela
 * `definirItens` com a mudança exata de `documento.ts`; editor, avisos e "Ler de novo" pela chave com o item; foco
 * pelo teclado; só rótulos dos contratos. E as pendências da entrada de (h): faixa da biblioteca e o título do
 * cálculo de origem no "Ler de novo" recusado.
 */

import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { Aviso, CalculoAberto, CalculoDoc, DescricaoModelo, EntradaLida, EntradaVinculada, PedidoLeitura, ProcCalculo } from "@domain/reconstrucao";

const cmd = vi.hoisted(() => ({ listCroquis: vi.fn(), readCroqui: vi.fn(), reconstrucaoResumosBiblioteca: vi.fn() }));
vi.mock("@core/commands", () => ({ commands: cmd }));

import { botao, clicar, desmontarTudo, digitar, entradaDe, esperar, montar, tecla, textosVisiveis } from "@modules/edicao/inspetor/testeTela";
import { comItemNovo, comTipoDoItem, contagemDeItens, modeloDe, semItem, trocarItens, type MudancaDeItens } from "../documento";
import * as ROTULOS from "../rotulos";
import { ENTRA, mensagemDe, TRECHOS } from "../rotulos";
import { ESTADO_INICIAL, useReconstrucaoStore } from "../store/reconstrucaoStore";
import { fixtures } from "../testeFixtures";
import { SEM_UNIDADE } from "./CampoDistribuicao";
import { PainelEntradas } from "./PainelEntradas";
import { SeletorBiblioteca } from "./Seletores";

const WS = "/caso";
const G = "trecho";
const modelo = (): DescricaoModelo => modeloDe(fixtures.modelos(), fixtures.trechos())!;
const comMudanca = (doc: CalculoDoc, m: MudancaDeItens): CalculoDoc => ({ ...doc, ...m });
type Mudar = (m: DescricaoModelo, d: CalculoDoc) => MudancaDeItens;

/** O documento da fixture com ciências e condições em itens dos dois trechos (renumerar tem de levá-las). */
function docComItens(): CalculoDoc {
  const doc = fixtures.trechos();
  return {
    ...doc,
    ciencias: [
      { codigo: "sem_incerteza", chave: "d", item: 0, n: null, ciente_em: "2026-11-26T10:00:00Z" },
      { codigo: "nao_conferida", chave: "fa", item: 1, n: null, ciente_em: "2026-11-26T10:00:00Z" },
    ],
    config: {
      ...doc.config,
      condicoes: [...(doc.config.condicoes ?? []), { chave: "limite_t2", saida: "v_t", item: 1, operador: "maior", valor: 40, unidade: "km_h" }],
    },
  };
}

/** n trechos: a fixture e, por cima, trechos novos do tipo `tipo`. */
function docCom(n: number, tipo = 0, base = docComItens()): CalculoDoc {
  let doc = base;
  // laço com teto próprio (o trecho novo não tem `d`: conta pelos itens)
  for (let i = 0; i < 6 && contagemDeItens(modelo(), doc.entradas, G) < n; i++) doc = comMudanca(doc, comItemNovo(modelo(), doc, G, tipo));
  return doc;
}

/** Store com o documento; `definirItens` grava de verdade no `aberto` (aplica a mudança), como o Rust devolveria. */
function preparar(doc: CalculoDoc, extra: Partial<CalculoAberto> = {}, lerOrigem: (p: PedidoLeitura) => Promise<EntradaLida> = async () => fixtures.lidas()[4]!) {
  const mudancas: Mudar[] = [];
  const definirItens = vi.fn(async (_ws: string, mudar: Mudar) => {
    mudancas.push(mudar);
    const atual = useReconstrucaoStore.getState().aberto!;
    useReconstrucaoStore.setState({ aberto: { ...atual, doc: comMudanca(atual.doc, mudar(modelo(), atual.doc)) } });
  });
  const definir = vi.fn(async (_e: EntradaVinculada) => {});
  const ler = vi.fn(lerOrigem);
  useReconstrucaoStore.setState({
    aberto: { doc, origens: [], avisos: [], ...extra },
    modelos: fixtures.modelos(),
    medidas: fixtures.medidas(),
    biblioteca: fixtures.biblioteca(),
    definirItens,
    definirEntrada: (_ws: string, e: EntradaVinculada) => definir(e),
    lerOrigem: (_ws: string, p: PedidoLeitura) => ler(p),
  });
  return { definirItens, mudancas, definir, ler };
}

const trechos = (raiz: HTMLElement) => [...raiz.querySelectorAll<HTMLElement>("[data-item-grupo]")];
const trecho = (raiz: HTMLElement, k: number) => raiz.querySelector<HTMLElement>(`[data-item-grupo="${k}"]`)!;
const cabecalho = (raiz: HTMLElement, k: number) => trecho(raiz, k).firstElementChild as HTMLElement;
const acao = (raiz: HTMLElement, k: number, rotulo: string) => cabecalho(raiz, k).querySelector<HTMLButtonElement>(`button[aria-label="${rotulo}"]`)!;
const tipoApertado = (raiz: HTMLElement, k: number) =>
  [...cabecalho(raiz, k).querySelectorAll(`[aria-label="${TRECHOS.tipo}"] button[aria-pressed="true"]`)].map((b) => b.textContent);
const linhaDe = (raiz: HTMLElement, chave: string, item?: number) =>
  raiz.querySelector<HTMLElement>(item == null ? `[data-chave="${chave}"]:not([data-item])` : `[data-chave="${chave}"][data-item="${item}"]`)!;
const dialogo = () => document.body.querySelector<HTMLElement>('[role="dialog"]');

describe("trechos: blocos, ordem e botões", () => {
  beforeEach(() => cmd.listCroquis.mockResolvedValue([]));
  afterEach(() => {
    desmontarTudo();
    useReconstrucaoStore.setState(ESTADO_INICIAL);
  });

  it("o bloco do grupo no lugar da primeira entrada; cada trecho com as entradas do tipo dele; depois v_f e g", async () => {
    preparar(docComItens());
    const { raiz } = await montar(<PainelEntradas workspacePath={WS} />);
    const ordem = [...raiz.querySelectorAll<HTMLElement>("[data-grupo], [data-chave]")].map((e) =>
      e.hasAttribute("data-grupo") ? `grupo` : `${e.getAttribute("data-chave")}${e.getAttribute("data-item") ?? ""}`,
    );
    expect(ordem).toEqual(["grupo", "d0", "mu0", "eta0", "theta0", "d1", "fa1", "theta1", "v_f", "g"]);
    expect(trechos(raiz).map((t) => t.querySelector("h4")!.textContent)).toEqual(["Trecho 1", "Trecho 2"]);
    expect([tipoApertado(raiz, 0), tipoApertado(raiz, 1)]).toEqual([["Frenagem"], ["Arrasto"]]);
    // os rótulos da linha são os do modelo; o valor e a faixa, os do Rust para aquele item
    const dados = (chave: string, item: number) => [...linhaDe(raiz, chave, item).querySelectorAll("[data-dado]")].map((e) => e.textContent);
    expect(linhaDe(raiz, "fa", 1).querySelector("span")!.textContent).toBe("Fator de arrasto");
    expect(dados("d", 1)).toEqual(["15,00 m", "trena", "u = 0,30"]);
    expect(dados("fa", 1)).toEqual(["0,450", "Motocicleta deitada · asfalto de pista · esportiva com protetor", "u = 0,090"]);
    expect(dados("theta", 1)).toEqual(["−2,00 %", "nível", "−3 a −1"]);
    expect(dados("d", 0)).toEqual(["20,00 m", "trena", "u = 0,30"]);
  });

  it("Subir desligado no 1º, Descer no último; Tirar trecho com um trecho só; o clique desligado não grava", async () => {
    const { definirItens } = preparar(docComItens());
    const { raiz } = await montar(<PainelEntradas workspacePath={WS} />);
    const estado = () => trechos(raiz).map((_, k) => [TRECHOS.subir, TRECHOS.descer, TRECHOS.tirar].map((r) => acao(raiz, k, r).disabled));
    expect(estado()).toEqual([
      [true, false, false],
      [false, true, false],
    ]);
    desmontarTudo();
    preparar(docCom(4));
    const t4 = await montar(<PainelEntradas workspacePath={WS} />);
    expect(trechos(t4.raiz).map((_, k) => [TRECHOS.subir, TRECHOS.descer, TRECHOS.tirar].map((r) => acao(t4.raiz, k, r).disabled))).toEqual([
      [true, false, false],
      [false, false, false],
      [false, false, false],
      [false, true, false],
    ]);
    desmontarTudo();
    const um = comMudanca(docComItens(), semItem(modelo(), docComItens(), G, 0));
    preparar(um);
    const t1 = await montar(<PainelEntradas workspacePath={WS} />);
    expect([TRECHOS.subir, TRECHOS.descer, TRECHOS.tirar].map((r) => acao(t1.raiz, 0, r).disabled)).toEqual([true, true, true]);
    for (const r of [TRECHOS.subir, TRECHOS.descer, TRECHOS.tirar]) await clicar(acao(t1.raiz, 0, r));
    expect(definirItens).not.toHaveBeenCalled();
    expect(useReconstrucaoStore.getState().definirItens).not.toHaveBeenCalled();
    expect(dialogo()).toBeNull();
  });

  it("subir e descer gravam a troca exata de documento.ts, com ciências e condições junto", async () => {
    const doc = docCom(3);
    const { mudancas } = preparar(doc);
    const { raiz } = await montar(<PainelEntradas workspacePath={WS} />);
    await clicar(acao(raiz, 1, TRECHOS.subir));
    await esperar();
    expect(mudancas).toHaveLength(1);
    const m = mudancas[0]!(modelo(), doc);
    expect(m).toEqual(trocarItens(modelo(), doc, G, 1, 0));
    // a ciência do fa (item 1) e a condição de v_t·1 vão para o item 0
    expect(m.ciencias.map((c) => `${c.chave}${c.item}`)).toEqual(["d1", "fa0"]);
    expect(m.config.condicoes?.find((c) => c.chave === "limite_t2")?.item).toBe(0);
    const depois = useReconstrucaoStore.getState().aberto!.doc;
    await clicar(acao(raiz, 1, TRECHOS.descer));
    await esperar();
    expect(mudancas[1]!(modelo(), depois)).toEqual(trocarItens(modelo(), depois, G, 1, 2));
    expect(tipoApertado(raiz, 0)).toEqual(["Arrasto"]);
  });

  it("acrescentar: menu com os tipos do modelo, teclado, e a mudança exata; no teto o botão desliga e nada abre", async () => {
    const doc = docComItens();
    const { mudancas } = preparar(doc);
    const { raiz } = await montar(<PainelEntradas workspacePath={WS} />);
    const mais = botao(raiz, TRECHOS.acrescentar);
    expect([mais.disabled, mais.getAttribute("aria-expanded"), raiz.querySelector('[role="menu"]')]).toEqual([false, "false", null]);
    await clicar(mais);
    const itens = [...raiz.querySelectorAll<HTMLElement>('[role="menuitem"]')];
    expect(itens.map((i) => i.textContent)).toEqual(["Frenagem", "Arrasto"]);
    expect(document.activeElement).toBe(itens[0]);
    await tecla(itens[0]!, "ArrowDown");
    expect(document.activeElement).toBe(itens[1]);
    await tecla(itens[1]!, "Escape");
    expect([raiz.querySelector('[role="menu"]'), document.activeElement]).toEqual([null, mais]);
    await clicar(mais);
    await clicar(botao(raiz.querySelector('[role="menu"]')!, "Arrasto"));
    await esperar();
    expect(mudancas).toHaveLength(1);
    expect(mudancas[0]!(modelo(), doc)).toEqual(comItemNovo(modelo(), doc, G, 1));
    expect(raiz.querySelector('[role="menu"]')).toBeNull();
    // o trecho novo aparece com o tipo pedido, e o foco vai para o título dele
    expect(tipoApertado(raiz, 2)).toEqual(["Arrasto"]);
    expect(document.activeElement).toBe(trecho(raiz, 2).querySelector("h4"));

    desmontarTudo();
    const cheio = docCom(6);
    preparar(cheio);
    const t6 = await montar(<PainelEntradas workspacePath={WS} />);
    const mais6 = botao(t6.raiz, TRECHOS.acrescentar);
    expect([trechos(t6.raiz).length, mais6.disabled]).toEqual([6, true]);
    await clicar(mais6);
    expect(t6.raiz.querySelector('[role="menu"]')).toBeNull();
    // com o máximo, todo trecho tem os três botões e o tipo, e "Acrescentar trecho" segue na tela
    for (let k = 0; k < 6; k++) {
      expect([TRECHOS.subir, TRECHOS.descer, TRECHOS.tirar].map((r) => acao(t6.raiz, k, r) != null)).toEqual([true, true, true]);
      expect(cabecalho(t6.raiz, k).querySelectorAll(`[aria-label="${TRECHOS.tipo}"] button`)).toHaveLength(2);
    }
    desmontarTudo();
    preparar(docCom(5));
    const t5 = await montar(<PainelEntradas workspacePath={WS} />);
    expect(botao(t5.raiz, TRECHOS.acrescentar).disabled).toBe(false);
  });

  it("tirar trecho com valor: confirmação \"Tirar trecho?\"; Cancelar não grava, Tirar grava semItem; trecho só com padrões sai direto", async () => {
    const doc = docCom(3, 1);
    const { mudancas } = preparar(doc);
    const { raiz } = await montar(<PainelEntradas workspacePath={WS} />);
    await clicar(acao(raiz, 0, TRECHOS.tirar));
    expect(dialogo()?.getAttribute("aria-label")).toBe(TRECHOS.tirarTitulo);
    expect(textosVisiveis(dialogo()!)).toEqual([TRECHOS.tirarTitulo, "Trecho 1", TRECHOS.cancelar, TRECHOS.tirarConfirma]);
    await clicar(botao(dialogo()!, TRECHOS.cancelar));
    expect([dialogo(), mudancas.length]).toEqual([null, 0]);
    await clicar(acao(raiz, 0, TRECHOS.tirar));
    await clicar(botao(dialogo()!, TRECHOS.tirarConfirma));
    await esperar();
    expect(mudancas).toHaveLength(1);
    const m = mudancas[0]!(modelo(), doc);
    expect(m).toEqual(semItem(modelo(), doc, G, 0));
    // a ciência do item tirado sai; a do fa (item 1) e a condição de v_t·1 descem para o item 0
    expect(m.ciencias.map((c) => `${c.chave}${c.item}`)).toEqual(["fa0"]);
    expect(m.config.condicoes?.find((c) => c.chave === "limite_t2")?.item).toBe(0);
    // agora o trecho 2 é o novo, só com θ no padrão: sai sem pergunta
    const agora = useReconstrucaoStore.getState().aberto!.doc;
    expect(trechos(raiz)).toHaveLength(2);
    await clicar(acao(raiz, 1, TRECHOS.tirar));
    await esperar();
    expect(dialogo()).toBeNull();
    expect(mudancas[1]!(modelo(), agora)).toEqual(semItem(modelo(), agora, G, 1));
    expect(trechos(raiz)).toHaveLength(1);
  });

  it("trocar o tipo com valor que se perde: \"Trocar o tipo do trecho?\"; sem perda troca direto; o tipo atual não faz nada", async () => {
    const doc = docCom(3, 1);
    const { mudancas } = preparar(doc);
    const { raiz } = await montar(<PainelEntradas workspacePath={WS} />);
    const tipo = (k: number, r: string) => botao(cabecalho(raiz, k).querySelector(`[aria-label="${TRECHOS.tipo}"]`)!, r);
    await clicar(tipo(1, "Arrasto"));
    expect([dialogo(), mudancas.length]).toEqual([null, 0]);
    // trecho 2: f_a da biblioteca se perde
    await clicar(tipo(1, "Frenagem"));
    expect(textosVisiveis(dialogo()!)).toEqual([TRECHOS.trocarTitulo, "Trecho 2", TRECHOS.cancelar, TRECHOS.trocarConfirma]);
    await clicar(botao(dialogo()!, TRECHOS.cancelar));
    expect(mudancas).toHaveLength(0);
    await clicar(tipo(1, "Frenagem"));
    await clicar(botao(dialogo()!, TRECHOS.trocarConfirma));
    await esperar();
    expect(mudancas[0]!(modelo(), doc)).toEqual(comTipoDoItem(modelo(), doc, G, 1, 0));
    expect(tipoApertado(raiz, 1)).toEqual(["Frenagem"]);
    // trecho 3 (novo, de arrasto): só θ no padrão, nada se perde
    const agora = useReconstrucaoStore.getState().aberto!.doc;
    await clicar(tipo(2, "Frenagem"));
    await esperar();
    expect(dialogo()).toBeNull();
    expect(mudancas[1]!(modelo(), agora)).toEqual(comTipoDoItem(modelo(), agora, G, 2, 0));
    // frenagem com μ informado → arrasto: μ se perde (η no padrão não conta)
    await clicar(tipo(0, "Arrasto"));
    expect(dialogo()?.getAttribute("aria-label")).toBe(TRECHOS.trocarTitulo);
    await clicar(botao(dialogo()!, TRECHOS.cancelar));
  });

  it("foco pelo teclado: depois de subir, o foco fica no botão do trecho no lugar novo; no 1º, no título", async () => {
    preparar(docCom(3));
    const { raiz } = await montar(<PainelEntradas workspacePath={WS} />);
    await clicar(acao(raiz, 2, TRECHOS.subir));
    await esperar();
    expect(document.activeElement).toBe(acao(raiz, 1, TRECHOS.subir));
    await clicar(acao(raiz, 1, TRECHOS.subir));
    await esperar();
    expect(document.activeElement).toBe(trecho(raiz, 0).querySelector("h4"));
    await clicar(acao(raiz, 0, TRECHOS.descer));
    await esperar();
    expect(document.activeElement).toBe(acao(raiz, 1, TRECHOS.descer));
  });
});

describe("trechos: editor, avisos e \"Ler de novo\" pela chave com o item", () => {
  beforeEach(() => cmd.listCroquis.mockResolvedValue([]));
  afterEach(() => {
    desmontarTudo();
    useReconstrucaoStore.setState(ESTADO_INICIAL);
  });

  it("abre só o editor da linha do item; Aplicar grava no item; entrada que falta no trecho novo grava no item dele", async () => {
    const doc = docCom(3);
    const { definir } = preparar(doc);
    const { raiz } = await montar(<PainelEntradas workspacePath={WS} />);
    const abrir = (c: string, k: number) => linhaDe(raiz, c, k).querySelector("button")!;
    await clicar(abrir("d", 1));
    await esperar();
    expect([0, 1, 2].map((k) => abrir("d", k).getAttribute("aria-expanded"))).toEqual(["false", "true", "false"]);
    await clicar(botao(raiz, ENTRA.origem.informado));
    const v = entradaDe(raiz, ENTRA.campo.valor) as HTMLInputElement;
    await digitar(v, "16");
    await tecla(v, "Enter");
    await clicar(botao(raiz, ENTRA.aplicar));
    await esperar();
    // o editor reabre a entrada gravada do trecho 2 (± com a fonte "trena"), não a do trecho 1
    expect(definir).toHaveBeenLastCalledWith({ chave: "d", item: 1, unidade: "m", distribuicao: { tipo: "normal", media: 16, desvio: 0.3, min: null, max: null }, procedencia: { tipo: "informado", fonte: "trena" } });
    // trecho 3 (novo): μ falta, "Escolher", e grava no item 2
    expect(linhaDe(raiz, "mu", 2).textContent).toContain(ENTRA.escolher);
    await clicar(abrir("mu", 2));
    await esperar();
    await clicar(botao(raiz, ENTRA.origem.informado));
    const mu = entradaDe(raiz, ENTRA.campo.valor) as HTMLInputElement;
    await digitar(mu, "0,7");
    await tecla(mu, "Enter");
    await clicar(botao(raiz, ENTRA.aplicar));
    await esperar();
    expect(definir).toHaveBeenLastCalledWith({ chave: "mu", item: 2, unidade: "adim", distribuicao: { tipo: "fixo", valor: 0.7 }, procedencia: { tipo: "informado", fonte: "" } });
  });

  it("mudar os trechos fecha o editor aberto num trecho (o item muda de número)", async () => {
    preparar(docCom(2));
    const { raiz } = await montar(<PainelEntradas workspacePath={WS} />);
    await clicar(linhaDe(raiz, "d", 1).querySelector("button")!);
    await esperar();
    expect(botao(raiz, ENTRA.aplicar)).toBeTruthy();
    await clicar(acao(raiz, 1, TRECHOS.subir));
    await esperar();
    expect([...raiz.querySelectorAll("button")].some((b) => b.textContent === ENTRA.aplicar)).toBe(false);
  });

  it("avisos de estado e origem pelo item; \"Ler de novo\" relê e grava no item", async () => {
    const lidas = fixtures.lidas();
    const { valor_texto: _, ...video } = lidas[4]!;
    const base = docComItens();
    const doc: CalculoDoc = { ...base, entradas: base.entradas.map((e) => (e.chave === "d" && e.item === 1 ? { ...e, ...video, item: 1 } : e)) };
    const aviso: Aviso = { codigo: "origem_desatualizada", nivel: "pericial", mensagem: mensagemDe("origem_desatualizada"), chave: "d", item: 1 };
    const { ler, definir } = preparar(doc, { origens: [{ chave: "d", item: 1, situacao: "desatualizada", valor_texto: "25,00" }], avisos: [aviso] });
    const { raiz } = await montar(<PainelEntradas workspacePath={WS} />);
    const icones = (c: string, k: number) => [...linhaDe(raiz, c, k).querySelectorAll('[role="img"]')].map((i) => i.getAttribute("aria-label"));
    expect(icones("d", 0)).toEqual([]);
    expect(icones("d", 1)).toEqual([`${ROTULOS.NIVEL.pericial}: ${aviso.mensagem}`, ROTULOS.ORIGEM.desatualizada]);
    expect(linhaDe(raiz, "d", 0).querySelector(`button[aria-label="${ENTRA.lerDeNovo}"]`)).toBeNull();
    await clicar(linhaDe(raiz, "d", 1).querySelector<HTMLElement>(`button[aria-label="${ENTRA.lerDeNovo}"]`)!);
    await esperar();
    expect(ler).toHaveBeenCalledWith({ tipo: "video_distancia", id: video.procedencia.tipo === "video" ? video.procedencia.id : "" });
    expect(definir).toHaveBeenCalledWith({ chave: "d", item: 1, ...video });
  });
});

describe("pendências da entrada (F0): título da origem no \"Ler de novo\" recusado e faixa da biblioteca", () => {
  beforeEach(() => cmd.listCroquis.mockResolvedValue([]));
  afterEach(() => {
    desmontarTudo();
    useReconstrucaoStore.setState(ESTADO_INICIAL);
  });

  it("recusa da leitura de outro cálculo: \"<mensagem> · <título do cálculo de origem>\"; erro da gravação, só a mensagem", async () => {
    const aberto = fixtures.aberto();
    const vf = aberto.doc.entradas.find((e) => e.chave === "v_f")!.procedencia as { tipo: "calculo" } & ProcCalculo;
    preparar(aberto.doc, { origens: aberto.origens }, async () => {
      throw new Error("ciencia: origem_desatualizada");
    });
    const { raiz } = await montar(<PainelEntradas workspacePath={WS} />);
    const lerVf = () => clicar(linhaDe(raiz, "v_f").querySelector<HTMLElement>(`button[aria-label="${ENTRA.lerDeNovo}"]`)!);
    const icones = () => [...linhaDe(raiz, "v_f").querySelectorAll('[role="img"]')].map((i) => i.getAttribute("aria-label"));
    await lerVf();
    await esperar();
    expect(icones()).toContain(`${mensagemDe("ciencia")} · ${vf.titulo}`);
    // a leitura passa e a gravação é recusada: o erro não é da origem
    await esperar(() =>
      useReconstrucaoStore.setState({
        lerOrigem: async () => fixtures.lidas()[5]!,
        definirEntrada: async () => {
          throw new Error("revisao: 4");
        },
      }),
    );
    await lerVf();
    await esperar();
    expect(icones()).toContain(mensagemDe("revisao"));
    expect(icones().some((t) => t?.includes(vf.titulo))).toBe(false);
  });

  it("biblioteca: o resumo do Rust ao lado do rótulo, lido uma vez por montagem; falha = sem o texto, sem mensagem", async () => {
    const b = fixtures.biblioteca();
    const conferida = { ...b.entradas[0]!, id: "asfalto_seco", rotulo: "Asfalto seco", conferencia: "primaria_aberta" as const };
    const bib = { ...b, entradas: [conferida, b.entradas[1]!] };
    cmd.reconstrucaoResumosBiblioteca.mockReset().mockResolvedValue([
      { id: "asfalto_seco", texto: "0,70 – 0,85" },
      { id: "fixture_gravidade", texto: "9,81 m/s²" },
    ]);
    const { raiz } = await montar(<SeletorBiblioteca biblioteca={bib} grandezas={["atrito_pneu_pavimento", "gravidade"]} onEscolher={vi.fn()} />);
    await esperar();
    const linhas = () => [...raiz.querySelectorAll("button")].map((x) => [...x.firstElementChild!.children].map((c) => c.textContent));
    expect(linhas()).toEqual([
      ["Asfalto seco", "0,70 – 0,85"],
      ["Fixture · gravidade", "9,81 m/s²"],
    ]);
    // o texto é dado (não rótulo) e o clique não lê de novo
    expect(textosVisiveis(raiz)).toEqual([]);
    await clicar(raiz.querySelector("button")!);
    await esperar();
    expect(cmd.reconstrucaoResumosBiblioteca).toHaveBeenCalledTimes(1);
    expect(cmd.reconstrucaoResumosBiblioteca).toHaveBeenCalledWith();
    desmontarTudo();
    cmd.reconstrucaoResumosBiblioteca.mockReset().mockRejectedValue(new Error("falhou"));
    const t2 = await montar(<SeletorBiblioteca biblioteca={bib} grandezas={["atrito_pneu_pavimento", "gravidade"]} onEscolher={vi.fn()} />);
    await esperar();
    expect([...t2.raiz.querySelectorAll("button")].map((x) => x.textContent)).toEqual([`Asfalto seco${conferida.fonte.autores}, ${conferida.fonte.ano}`, "Fixture · gravidadeFixture, 2026"]);
  });
});

describe("trechos: só rótulos dos contratos; o modelo sem grupo fica como na F0", () => {
  beforeEach(() => cmd.listCroquis.mockResolvedValue([]));
  afterEach(() => {
    desmontarTudo();
    useReconstrucaoStore.setState(ESTADO_INICIAL);
  });

  it("todo texto visível é rótulo dos contratos, do modelo (com o número do trecho) ou dado; nenhum campo com texto de exemplo", async () => {
    preparar(docCom(6));
    const { raiz } = await montar(<PainelEntradas workspacePath={WS} />);
    await clicar(linhaDe(raiz, "eta", 0).querySelector("button")!);
    await esperar();
    await clicar(botao(raiz, ENTRA.origem.informado));
    const permitidos = new Set<string>();
    const juntar = (v: unknown) => {
      if (typeof v === "string") permitidos.add(v);
      else if (v && typeof v === "object") Object.values(v).forEach(juntar);
    };
    juntar(ROTULOS);
    const m = modelo();
    for (const e of m.entradas) permitidos.add(e.rotulo);
    for (const t of m.grupos[0]!.tipos ?? []) permitidos.add(t.rotulo);
    for (let k = 1; k <= 6; k++) permitidos.add(`${m.grupos[0]!.rotulo} ${k}`);
    permitidos.add(SEM_UNIDADE);
    expect(textosVisiveis(raiz).filter((t) => !permitidos.has(t))).toEqual([]);
    expect(raiz.querySelector("[placeholder]")).toBeNull();
    // o cabeçalho de cada trecho: só o título e os dois tipos (os ícones não têm texto)
    expect(trechos(raiz).map((_, k) => cabecalho(raiz, k).textContent)).toEqual([1, 2, 3, 4, 5, 6].map((k) => `Trecho ${k}FrenagemArrasto`));
  });

  it("modelo sem grupo: nenhum bloco, nenhum botão de trecho, nenhuma linha com item", async () => {
    preparar(fixtures.calculo());
    const { raiz } = await montar(<PainelEntradas workspacePath={WS} />);
    expect(raiz.querySelector("[data-grupo], [data-item], [data-item-grupo]")).toBeNull();
    expect(Object.values(TRECHOS).some((r) => raiz.querySelector(`[aria-label="${r}"]`) || textosVisiveis(raiz).includes(r))).toBe(false);
  });

  it.skip("fecho F1: fumaça (L5: 3 trechos, subir/descer/tirar/trocar e medida real a 1366×768 em broadwayd)", () => {});
});
