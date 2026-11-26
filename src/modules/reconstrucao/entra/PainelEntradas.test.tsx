// @vitest-environment happy-dom
/**
 * "O que entra" (contrato-f0.md, (j) T2): linha de cada procedência com o chip certo, valor e faixa do resumo do
 * Rust, "Escolher" na entrada que falta, ícones de origem e de aviso de estado, "Ler de novo" (croqui com a mesma
 * medida, objeto que sumiu, erro do Rust, vídeo e outro cálculo), editor que aplica pela store, e só rótulos do
 * contrato na tela.
 */

import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { CalculoAberto, CalculoDoc, Distribuicao, EntradaLida, EntradaVinculada, PedidoLeitura, ProcCroqui } from "@domain/reconstrucao";

const cmd = vi.hoisted(() => ({ listCroquis: vi.fn(), readCroqui: vi.fn() }));
vi.mock("@core/commands", () => ({ commands: cmd }));

import { makeTrace } from "@modules/croqui/engine";
import { botao, clicar, desmontarTudo, digitar, entradaDe, esperar, montar, tecla, textosVisiveis } from "@modules/edicao/inspetor/testeTela";
import * as ROTULOS from "../rotulos";
import { ENTRA, ORIGEM, PROCEDENCIA } from "../rotulos";
import { ESTADO_INICIAL, useReconstrucaoStore } from "../store/reconstrucaoStore";
import { fixtures } from "../testeFixtures";
import { SEM_UNIDADE } from "./CampoDistribuicao";
import { PainelEntradas } from "./PainelEntradas";

const WS = "/caso";
const lidas = fixtures.lidas();
/** A entrada vinculada não leva o texto do valor lido. */
const semTexto = ({ valor_texto: _, ...l }: EntradaLida) => l;

function preparar(aberto: CalculoAberto, lerOrigem: (p: PedidoLeitura) => Promise<EntradaLida> = async () => lidas[0]!) {
  const ler = vi.fn(lerOrigem);
  const definir = vi.fn(async (_e: EntradaVinculada) => {});
  useReconstrucaoStore.setState({
    aberto,
    modelos: fixtures.modelos(),
    medidas: fixtures.medidas(),
    biblioteca: fixtures.biblioteca(),
    lerOrigem: (_ws: string, p: PedidoLeitura) => ler(p),
    definirEntrada: (_ws: string, e: EntradaVinculada) => definir(e),
  });
  return { ler, definir };
}

const linha = (raiz: HTMLElement, chave: string) => raiz.querySelector<HTMLElement>(`[data-chave="${chave}"]`)!;
const chip = (raiz: HTMLElement, chave: string) => linha(raiz, chave).querySelector("[data-procedencia]")?.textContent ?? null;
const icones = (raiz: HTMLElement, chave: string) => [...linha(raiz, chave).querySelectorAll('[role="img"]')].map((i) => i.getAttribute("aria-label"));
const textos = (raiz: HTMLElement, chave: string) => [...linha(raiz, chave).querySelectorAll("[data-dado]")].map((e) => e.textContent);

function comEntradaD(doc: CalculoDoc, d: Partial<EntradaVinculada>): CalculoDoc {
  return { ...doc, entradas: doc.entradas.map((e) => (e.chave === "d" ? { ...e, ...d } : e)) };
}

describe("PainelEntradas: linhas", () => {
  beforeEach(() => cmd.listCroquis.mockResolvedValue([]));
  afterEach(() => {
    desmontarTudo();
    useReconstrucaoStore.setState(ESTADO_INICIAL);
  });

  it("uma linha por entrada do modelo, na ordem, com o chip da procedência e o valor e a faixa do Rust", async () => {
    preparar(fixtures.aberto());
    const { raiz } = await montar(<PainelEntradas workspacePath={WS} />);
    expect([...raiz.querySelectorAll("[data-chave]")].map((e) => e.getAttribute("data-chave"))).toEqual(["d", "mu", "eta", "theta", "v_f", "g"]);
    expect(["d", "mu", "eta", "theta", "v_f", "g"].map((c) => chip(raiz, c))).toEqual([
      PROCEDENCIA.croqui,
      PROCEDENCIA.biblioteca,
      PROCEDENCIA.padrao,
      PROCEDENCIA.informado,
      PROCEDENCIA.calculo,
      PROCEDENCIA.padrao,
    ]);
    expect(textos(raiz, "d")).toEqual(["27,50 m", "F1", "u = 0,50"]);
    expect(textos(raiz, "mu")).toEqual(["0,750", "Fixture · asfalto seco", "0,7 – 0,8"]);
    expect(textos(raiz, "theta")).toEqual(["−2,00 %", "Nível digital no local, três leituras", "−3 a −1"]);
    expect(textos(raiz, "v_f")).toEqual(["56,4 km/h", "Arrasto depois do impacto", "53,1 – 59,7"]);
    expect(textos(raiz, "g")).toEqual(["9,81 m/s²", "fixo"]);
  });

  it("vídeo com o chip de vídeo; nenhum número refeito no front (trocar o texto do Rust muda a tela)", async () => {
    const aberto = fixtures.aberto();
    aberto.doc = comEntradaD(aberto.doc, { ...semTexto(lidas[4]!) });
    aberto.doc.resultado!.cenarios[0]!.entradas[0]!.central.t = "25,0X";
    preparar(aberto);
    const { raiz } = await montar(<PainelEntradas workspacePath={WS} />);
    expect(chip(raiz, "d")).toBe(PROCEDENCIA.video);
    expect(textos(raiz, "d")[0]).toBe("25,0X m");
  });

  it("entrada que falta mostra \"Escolher\"; sem resultado, o padrão aparece como digitado", async () => {
    preparar({ doc: fixtures.incompleto(), origens: [], avisos: [] });
    const { raiz } = await montar(<PainelEntradas workspacePath={WS} />);
    for (const c of ["d", "mu"]) {
      expect(linha(raiz, c).textContent).toContain(ENTRA.escolher);
      expect(chip(raiz, c)).toBeNull();
    }
    expect(textos(raiz, "eta")).toEqual(["100 %", "fixo"]);
    expect(linha(raiz, "eta").textContent).not.toContain(ENTRA.escolher);
  });

  it("entrada lida já gravada: sem resultado a linha mostra o valor lido, e o editor reaberto trava no texto do Rust (nada de 17 algarismos)", async () => {
    const L = 27.93542536231921;
    const croqui = lidas[0]!.procedencia;
    const d: EntradaVinculada = { chave: "d", item: 0, unidade: "m", distribuicao: { tipo: "fixo", valor: L }, procedencia: croqui };
    const doc = { ...fixtures.incompleto(), entradas: [...fixtures.incompleto().entradas, d] };
    preparar({ doc, origens: [{ chave: "d", item: 0, situacao: "atual", valor_texto: "27,94" }], avisos: [] });
    const { raiz } = await montar(<PainelEntradas workspacePath={WS} />);
    expect(textos(raiz, "d").slice(0, 1)).toEqual(["27,94 m"]);
    expect(linha(raiz, "d").textContent).not.toContain("27,9354");
    await clicar(linha(raiz, "d").querySelector("button")!);
    await esperar();
    const v = entradaDe(raiz, ENTRA.campo.valor) as HTMLInputElement;
    expect([v.readOnly, v.value]).toEqual([true, "27,94"]);
    // com a incerteza do perito em volta, o centro travado é o mesmo texto
    await clicar(botao(raiz, ENTRA.distribuicao.normal));
    expect((entradaDe(raiz, ENTRA.campo.valor) as HTMLInputElement).value).toBe("27,94");
  });

  it("ícone da origem e dos avisos de estado; \"Ler de novo\" só nas origens que mudam fora do documento", async () => {
    preparar(fixtures.abertoComEstado());
    const { raiz } = await montar(<PainelEntradas workspacePath={WS} />);
    expect(icones(raiz, "d")).toEqual(["Aviso pericial: Origem alterada depois da leitura", ORIGEM.desatualizada]);
    expect(icones(raiz, "mu")).toEqual(["Aviso: Valor fora das faixas da biblioteca"]);
    expect(icones(raiz, "v_f")).toEqual([ORIGEM.atual]);
    expect(icones(raiz, "eta")).toEqual([]);
    const ler = (c: string) => linha(raiz, c).querySelector(`button[aria-label="${ENTRA.lerDeNovo}"]`);
    expect(["d", "mu", "eta", "theta", "v_f", "g"].map((c) => ler(c) != null)).toEqual([true, false, false, false, true, false]);
  });

  it("só rótulos do contrato e dados na tela", async () => {
    preparar(fixtures.abertoComEstado());
    const { raiz } = await montar(<PainelEntradas workspacePath={WS} />);
    await clicar(linha(raiz, "eta").querySelector("button")!);
    await clicar(botao(raiz, ENTRA.origem.informado));
    const permitidos = new Set<string>();
    const juntar = (v: unknown) => {
      if (typeof v === "string") permitidos.add(v);
      else if (v && typeof v === "object") Object.values(v).forEach(juntar);
    };
    juntar(ROTULOS);
    for (const e of fixtures.modelos()[0]!.entradas) permitidos.add(e.rotulo);
    permitidos.add(SEM_UNIDADE); // a opção "adimensional" do seletor de unidade (símbolo vazio em rotulos.UNIDADE)
    const fora = textosVisiveis(raiz).filter((t) => !permitidos.has(t));
    expect(fora).toEqual([]);
    expect(raiz.querySelector("[placeholder]")).toBeNull();
  });
});

describe("PainelEntradas: editar e \"Ler de novo\"", () => {
  const L2 = 29.9;
  const copia = fixtures.calculo().entradas[0]!.procedencia as { tipo: "croqui" } & ProcCroqui;
  const lidaNova: EntradaLida = { unidade: "m", distribuicao: { tipo: "fixo", valor: L2 }, procedencia: { ...copia, tracado_m: 32.5, lido_em: "2026-11-25T20:00:00Z" } };
  const croquiAgora = (objetos: unknown[]) => ({ croqui: { id: copia.croqui_id }, doc: { croqui_id: copia.croqui_id, occurrence_id: "o1", scale: { px_per_m: 20 }, objects: objetos } });
  const marca = () => {
    const t = makeTrace("frenagem", { x: 100, y: 200 }, { x: 750, y: 200 }, 20);
    t.id = copia.objeto_id;
    t.params.rodas = 4;
    return t;
  };

  beforeEach(() => {
    cmd.listCroquis.mockReset().mockResolvedValue([]);
    cmd.readCroqui.mockReset().mockResolvedValue(croquiAgora([marca()]));
  });
  afterEach(() => {
    desmontarTudo();
    useReconstrucaoStore.setState(ESTADO_INICIAL);
  });

  async function lerDNovo(d: Distribuicao) {
    const aberto = fixtures.aberto();
    aberto.doc = comEntradaD(aberto.doc, { distribuicao: d });
    const fns = preparar(aberto, async () => lidaNova);
    const tela = await montar(<PainelEntradas workspacePath={WS} />);
    await clicar(linha(tela.raiz, "d").querySelector<HTMLElement>(`button[aria-label="${ENTRA.lerDeNovo}"]`)!);
    await esperar();
    return { ...fns, raiz: tela.raiz };
  }

  it.each<[string, Distribuicao, Distribuicao]>([
    ["fixo vira o valor novo", { tipo: "fixo", valor: 27.5 }, { tipo: "fixo", valor: L2 }],
    ["± mantém a incerteza em torno do valor novo", { tipo: "normal", media: 27.5, desvio: 0.5, min: null, max: null }, { tipo: "normal", media: L2, desvio: 0.5, min: null, max: null }],
    ["faixa que contém o valor novo fica", { tipo: "uniforme", min: 27, max: 31 }, { tipo: "uniforme", min: 27, max: 31 }],
    ["faixa que não contém volta a fixo", { tipo: "uniforme", min: 27, max: 28 }, { tipo: "fixo", valor: L2 }],
    ["mais provável que contém fica", { tipo: "triangular", min: 26, moda: 27.5, max: 30 }, { tipo: "triangular", min: 26, moda: 27.5, max: 30 }],
    ["mais provável que não contém volta a fixo", { tipo: "triangular", min: 26, moda: 27.5, max: 29.8 }, { tipo: "fixo", valor: L2 }],
    ["± truncado que não contém volta a fixo", { tipo: "normal", media: 27.5, desvio: 0.5, min: 26, max: 29 }, { tipo: "fixo", valor: L2 }],
    // bordas: min ≤ L' ≤ max inclui as pontas
    ["faixa com o valor novo no máximo fica", { tipo: "uniforme", min: 27, max: L2 }, { tipo: "uniforme", min: 27, max: L2 }],
    ["faixa com o valor novo no mínimo fica", { tipo: "uniforme", min: L2, max: 31 }, { tipo: "uniforme", min: L2, max: 31 }],
    ["mais provável com o valor novo no máximo fica", { tipo: "triangular", min: 26, moda: 27.5, max: L2 }, { tipo: "triangular", min: 26, moda: 27.5, max: L2 }],
    ["± truncado com o valor novo no máximo fica", { tipo: "normal", media: 27.5, desvio: 0.5, min: 26, max: L2 }, { tipo: "normal", media: L2, desvio: 0.5, min: 26, max: L2 }],
  ])("croqui: %s, relendo com a mesma medida da cópia", async (_nome, antes, depois) => {
    const { ler, definir } = await lerDNovo(antes);
    expect(cmd.readCroqui).toHaveBeenCalledWith(WS, copia.croqui_id);
    expect(ler).toHaveBeenCalledTimes(1);
    const p = ler.mock.calls[0]![0] as Extract<PedidoLeitura, { tipo: "croqui" }>;
    expect([p.tipo, p.objeto_id, p.marcas, p.medida]).toEqual(["croqui", copia.objeto_id, 4, copia.medida]);
    expect(p.pontos.at(-1)).toEqual({ x: 750, y: 200 });
    expect(definir).toHaveBeenCalledWith({ chave: "d", item: 0, unidade: "m", distribuicao: depois, procedencia: lidaNova.procedencia });
  });

  it("objeto que não existe mais (ou croqui apagado): \"Origem não encontrada\" e a entrada fica", async () => {
    cmd.readCroqui.mockResolvedValue(croquiAgora([]));
    const { ler, definir, raiz } = await lerDNovo({ tipo: "fixo", valor: 27.5 });
    expect(icones(raiz, "d")).toContain(ORIGEM.ausente);
    expect(icones(raiz, "d")).not.toContain(ORIGEM.desatualizada);
    expect([ler.mock.calls.length, definir.mock.calls.length]).toEqual([0, 0]);
    desmontarTudo();
    cmd.readCroqui.mockRejectedValue({ kind: "not_found", message: "not found" });
    const r2 = await lerDNovo({ tipo: "fixo", valor: 27.5 });
    expect(icones(r2.raiz, "d")).toContain(ORIGEM.ausente);
    expect(r2.definir).not.toHaveBeenCalled();
  });

  it("croqui que existe e não se lê ou não se mede: \"Medida de origem inválida\", não \"Origem não encontrada\"", async () => {
    const casos: Array<() => void> = [
      () => cmd.readCroqui.mockRejectedValue({ kind: "workspace", message: "workspace error: could not read croqui at /x: Permission denied" }),
      () => cmd.readCroqui.mockResolvedValue({ ...croquiAgora([marca()]), doc: { ...croquiAgora([marca()]).doc, scale: null } }),
    ];
    for (const preparo of casos) {
      preparo();
      const { ler, definir, raiz } = await lerDNovo({ tipo: "fixo", valor: 27.5 });
      expect(icones(raiz, "d")).toContain("Medida de origem inválida");
      expect(icones(raiz, "d")).not.toContain(ORIGEM.ausente);
      expect([ler.mock.calls.length, definir.mock.calls.length]).toEqual([0, 0]);
      desmontarTudo();
    }
    // a linha do croqui apagada: o Rust diz "not found"
    cmd.readCroqui.mockRejectedValue({ kind: "validation", message: "validation error: croqui 2d8c not found" });
    const r = await lerDNovo({ tipo: "fixo", valor: 27.5 });
    expect(icones(r.raiz, "d")).toContain(ORIGEM.ausente);
  });

  it("erro do Rust (a marca deixou de ter 4 rodas): o erro aparece e a entrada fica", async () => {
    const aberto = fixtures.aberto();
    const { ler, definir } = preparar(aberto, async () => {
      throw { kind: "validation", message: "validation error: origem_invalida: marcas" };
    });
    const { raiz } = await montar(<PainelEntradas workspacePath={WS} />);
    await clicar(linha(raiz, "d").querySelector<HTMLElement>(`button[aria-label="${ENTRA.lerDeNovo}"]`)!);
    await esperar();
    expect(ler).toHaveBeenCalledTimes(1);
    expect(definir).not.toHaveBeenCalled();
    expect(icones(raiz, "d")).toContain("Medida de origem inválida");
    expect(textos(raiz, "d")[0]).toBe("27,50 m");
  });

  it("vídeo e outro cálculo: relê a mesma medida e a mesma saída", async () => {
    const aberto = fixtures.aberto();
    aberto.doc = comEntradaD(aberto.doc, { ...semTexto(lidas[4]!) });
    const lidaCalc = lidas[5]!;
    const { ler, definir } = preparar(aberto, async (p) => (p.tipo === "calculo" ? lidaCalc : lidas[4]!));
    const { raiz } = await montar(<PainelEntradas workspacePath={WS} />);
    await clicar(linha(raiz, "d").querySelector<HTMLElement>(`button[aria-label="${ENTRA.lerDeNovo}"]`)!);
    await esperar();
    expect(ler).toHaveBeenLastCalledWith({ tipo: "video_distancia", id: "3e9d7d85-a031-4c94-bf4e-6d802b5c4f04" });
    expect(definir).toHaveBeenLastCalledWith({ chave: "d", item: 0, ...semTexto(lidas[4]!) });
    await clicar(linha(raiz, "v_f").querySelector<HTMLElement>(`button[aria-label="${ENTRA.lerDeNovo}"]`)!);
    await esperar();
    // quem lê e a entrada que recebe a leitura vão junto (pendência 12 do fecho: o teto de entradas conta como a validação)
    expect(ler).toHaveBeenLastCalledWith({ tipo: "calculo", id: "1c7b5b63-8e1f-4a72-9d2c-4b6e0f3a2d02", saida: "v", item: 0, leitor: aberto.doc.id, para: { chave: "v_f", item: 0 } });
    expect(definir).toHaveBeenLastCalledWith({ chave: "v_f", item: 0, ...semTexto(lidaCalc) });
  });

  it("Esc fecha o editor também com o foco na linha (quem acabou de clicar nela ainda não entrou no editor)", async () => {
    preparar({ doc: fixtures.incompleto(), origens: [], avisos: [] });
    const { raiz } = await montar(<PainelEntradas workspacePath={WS} />);
    const abrir = linha(raiz, "d").querySelector("button")!;
    await tecla(abrir, "Escape");
    expect(abrir.getAttribute("aria-expanded")).toBe("false");
    await clicar(abrir);
    await esperar();
    expect(abrir.getAttribute("aria-expanded")).toBe("true");
    await tecla(abrir, "Escape");
    expect(abrir.getAttribute("aria-expanded")).toBe("false");
    expect([...raiz.querySelectorAll("button")].some((x) => x.textContent === ENTRA.aplicar)).toBe(false);
  });

  it("clicar na linha abre o editor; Aplicar grava pela store e fecha", async () => {
    const { definir } = preparar({ doc: fixtures.incompleto(), origens: [], avisos: [] });
    const { raiz } = await montar(<PainelEntradas workspacePath={WS} />);
    const abrir = linha(raiz, "d").querySelector("button")!;
    expect(abrir.getAttribute("aria-expanded")).toBe("false");
    await clicar(abrir);
    await esperar();
    expect(abrir.getAttribute("aria-expanded")).toBe("true");
    await clicar(botao(raiz, ENTRA.origem.informado));
    const v = entradaDe(raiz, ENTRA.campo.valor) as HTMLInputElement;
    await digitar(v, "63");
    await tecla(v, "Enter");
    await clicar(botao(raiz, ENTRA.aplicar));
    await esperar();
    expect(definir).toHaveBeenCalledWith({ chave: "d", item: 0, unidade: "m", distribuicao: { tipo: "fixo", valor: 63 }, procedencia: { tipo: "informado", fonte: "" } });
    expect(raiz.querySelector(`button`)?.getAttribute("aria-expanded")).toBe("false");
    expect([...raiz.querySelectorAll("button")].some((b) => b.textContent === ENTRA.aplicar)).toBe(false);
  });
});
