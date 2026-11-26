// @vitest-environment happy-dom
/**
 * Editor de uma entrada (contrato-f0.md, (j) T2): só as origens que o modelo aceita e que têm o que escolher no
 * caso; "Aplicar" devolve a `EntradaVinculada` exata para cada forma de incerteza; o centro lido trava; erro do
 * Rust aparece; sem texto de exemplo.
 */

import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { Biblioteca, DescricaoEntrada, EntradaLida, EntradaVinculada, MedidasDisponiveis, PedidoLeitura } from "@domain/reconstrucao";

const cmd = vi.hoisted(() => ({ listCroquis: vi.fn(), readCroqui: vi.fn() }));
vi.mock("@core/commands", () => ({ commands: cmd }));

import { makeTrace } from "@modules/croqui/engine";
import { botao, clicar, desmontarTudo, digitar, entradaDe, escolher, esperar, montar, tecla } from "@modules/edicao/inspetor/testeTela";
import { ENTRA } from "../rotulos";
import { ESTADO_INICIAL, useReconstrucaoStore } from "../store/reconstrucaoStore";
import { fixtures } from "../testeFixtures";
import { EditorEntrada } from "./EditorEntrada";

const WS = "/caso";
const modelo = fixtures.modelos()[0]!;
const desc = (chave: string): DescricaoEntrada => modelo.entradas.find((e) => e.chave === chave)!;
const lidas = fixtures.lidas();
/** A entrada vinculada não leva o texto do valor lido. */
const semTexto = ({ valor_texto: _, ...l }: EntradaLida) => l;
const L = 27.93542536231921;
const lidaCroqui: EntradaLida = { ...lidas[0]!, distribuicao: { tipo: "fixo", valor: L }, valor_texto: "27,94" };

const croquiLinha = { id: "c1", occurrence_id: "o1", title: "Croqui do local", relative_path: "c1.sicrocroqui", status: "draft", schema_version: "0.3", last_export_relative_path: null, kind: "viario", created_at: "", updated_at: "" };
const cota = { id: "m1", layer_id: "layer_objects", kind: "measurement", p1: { x: 0, y: 0 }, p2: { x: 300, y: 400 } };

function bibliotecaComConferida(): Biblioteca {
  const b = fixtures.biblioteca();
  const atrito = { ...b.entradas[0]!, id: "asfalto_seco", rotulo: "Asfalto seco", conferencia: "primaria_aberta" as const, conferido_em: "p. 3" };
  return { ...b, entradas: [...b.entradas, atrito] };
}

function semVideoDeDistancia(): MedidasDisponiveis {
  const m = fixtures.medidas();
  return { ...m, video: m.video.filter((v) => v.medida === "velocidade") };
}

function preparar(opcoes: { croquis?: boolean; medidas?: MedidasDisponiveis | null; biblioteca?: Biblioteca | null; lerOrigem?: (p: PedidoLeitura) => Promise<EntradaLida> } = {}) {
  cmd.listCroquis.mockResolvedValue(opcoes.croquis === false ? [] : [croquiLinha]);
  cmd.readCroqui.mockResolvedValue({ croqui: croquiLinha, doc: { croqui_id: "c1", occurrence_id: "o1", scale: { px_per_m: 20 }, objects: [cota] } });
  const lerOrigem = vi.fn(opcoes.lerOrigem ?? (async () => lidaCroqui));
  useReconstrucaoStore.setState({
    medidas: opcoes.medidas === undefined ? fixtures.medidas() : opcoes.medidas,
    biblioteca: opcoes.biblioteca === undefined ? fixtures.biblioteca() : opcoes.biblioteca,
    lerOrigem: (_ws: string, p: PedidoLeitura) => lerOrigem(p),
  });
  return lerOrigem;
}

async function abrir(chave: string, atual: EntradaVinculada | null = null) {
  const onAplicar = vi.fn();
  const onCancelar = vi.fn();
  const tela = await montar(<EditorEntrada workspacePath={WS} descricao={desc(chave)} atual={atual} onAplicar={onAplicar} onCancelar={onCancelar} />);
  await esperar(); // os croquis do caso
  return { raiz: tela.raiz, onAplicar, onCancelar };
}

/** Textos das abas de origem (o primeiro grupo do editor). */
const origens = (raiz: HTMLElement) => [...raiz.querySelector('[role="group"]')!.querySelectorAll("button")].map((b) => b.textContent);
const valor = (raiz: HTMLElement, rotulo: string) => entradaDe(raiz, rotulo) as HTMLInputElement;

async function preencher(raiz: HTMLElement, rotulo: string, texto: string) {
  const i = valor(raiz, rotulo);
  await digitar(i, texto);
  await tecla(i, "Enter");
}

const aplicado = (f: ReturnType<typeof vi.fn>) => f.mock.calls.at(-1)![0] as EntradaVinculada;

describe("EditorEntrada: origens", () => {
  afterEach(() => {
    desmontarTudo();
    useReconstrucaoStore.setState(ESTADO_INICIAL);
  });

  it("d: croqui com escala, vídeo de distância e informar; some o que o caso não tem", async () => {
    preparar();
    expect(origens((await abrir("d")).raiz)).toEqual([ENTRA.origem.croqui, ENTRA.origem.video, ENTRA.origem.informado]);
    desmontarTudo();
    // sem croqui e só vídeo de velocidade: a distância só se informa
    preparar({ croquis: false, medidas: semVideoDeDistancia() });
    expect(origens((await abrir("d")).raiz)).toEqual([ENTRA.origem.informado]);
    desmontarTudo();
    // croqui sem escala não conta
    preparar();
    cmd.readCroqui.mockResolvedValue({ croqui: croquiLinha, doc: { croqui_id: "c1", occurrence_id: "o1", scale: null, objects: [cota] } });
    expect(origens((await abrir("d")).raiz)).toEqual([ENTRA.origem.video, ENTRA.origem.informado]);
  });

  it("μ: a biblioteca só aparece com entrada conferida da grandeza", async () => {
    preparar(); // a fixture só tem o atrito `nao_conferida`
    expect(origens((await abrir("mu")).raiz)).toEqual([ENTRA.origem.informado]);
    desmontarTudo();
    preparar({ biblioteca: bibliotecaComConferida() });
    expect(origens((await abrir("mu")).raiz)).toEqual([ENTRA.origem.biblioteca, ENTRA.origem.informado]);
    desmontarTudo();
    preparar({ biblioteca: null });
    expect(origens((await abrir("mu")).raiz)).toEqual([ENTRA.origem.informado]);
  });

  it("v_f: padrão, vídeo de velocidade, outro cálculo e informar; sem medidas, só padrão e informar", async () => {
    preparar();
    expect(origens((await abrir("v_f")).raiz)).toEqual([ENTRA.origem.padrao, ENTRA.origem.video, ENTRA.origem.calculo, ENTRA.origem.informado]);
    desmontarTudo();
    preparar({ medidas: null });
    expect(origens((await abrir("v_f")).raiz)).toEqual([ENTRA.origem.padrao, ENTRA.origem.informado]);
    // g: a gravidade conferida da biblioteca
    desmontarTudo();
    preparar();
    expect(origens((await abrir("g")).raiz)).toEqual([ENTRA.origem.padrao, ENTRA.origem.biblioteca, ENTRA.origem.informado]);
  });
});

describe("EditorEntrada: Aplicar devolve a entrada exata", () => {
  beforeEach(() => {
    cmd.listCroquis.mockReset();
    cmd.readCroqui.mockReset();
  });
  afterEach(() => {
    desmontarTudo();
    useReconstrucaoStore.setState(ESTADO_INICIAL);
  });

  it("croqui com ±: a média é o valor lido, intacto, e o centro não se edita", async () => {
    const ler = preparar();
    const { raiz, onAplicar } = await abrir("d");
    await clicar(botao(raiz, "Cota 1 · 25,0 m"));
    expect(ler).toHaveBeenCalledWith(expect.objectContaining({ tipo: "croqui", croqui_id: "c1", objeto_id: "m1", medida: { tipo: "tracado" } }));
    // fixo: o valor lido travado, com o texto que o Rust formatou (pendência 7 do fecho: nada de 17 algarismos)
    expect(valor(raiz, ENTRA.campo.valor).readOnly).toBe(true);
    expect(valor(raiz, ENTRA.campo.valor).value).toBe("27,94");
    await preencher(raiz, ENTRA.campo.valor, "30");
    await clicar(botao(raiz, ENTRA.aplicar));
    expect(aplicado(onAplicar)).toEqual({ chave: "d", item: 0, unidade: "m", distribuicao: { tipo: "fixo", valor: L }, procedencia: lidaCroqui.procedencia });
    await clicar(botao(raiz, ENTRA.distribuicao.normal));
    expect(valor(raiz, ENTRA.campo.valor).value).toBe("27,94");
    expect(botao(raiz, ENTRA.aplicar).disabled).toBe(true);
    await preencher(raiz, ENTRA.campo.desvio, "0,5");
    await clicar(botao(raiz, ENTRA.aplicar));
    const e = aplicado(onAplicar);
    expect(e).toEqual({ chave: "d", item: 0, unidade: "m", distribuicao: { tipo: "normal", media: L, desvio: 0.5, min: null, max: null }, procedencia: lidaCroqui.procedencia });
    expect(Object.is((e.distribuicao as { media: number }).media, L)).toBe(true);
  });

  it("marca de 4 rodas tocada depois de outra leitura: a leitura anterior sai, e nada se aplica antes da escolha da medida", async () => {
    const ler = preparar();
    const marca = makeTrace("frenagem", { x: 0, y: 100 }, { x: 602, y: 100 }, 20);
    marca.id = "f4";
    marca.params.rodas = 4;
    cmd.readCroqui.mockResolvedValue({ croqui: croquiLinha, doc: { croqui_id: "c1", occurrence_id: "o1", scale: { px_per_m: 20 }, objects: [cota, marca] } });
    const { raiz, onAplicar } = await abrir("d");
    await clicar(botao(raiz, "Cota 1 · 25,0 m"));
    expect(botao(raiz, ENTRA.aplicar).disabled).toBe(false);
    // a marca fica realçada sem medida escolhida: o valor da cota não pode continuar na tela nem ser aplicado
    await clicar(botao(raiz, "F1 · 30,1 m"));
    expect(ler).toHaveBeenCalledTimes(1);
    expect(botao(raiz, ENTRA.aplicar).disabled).toBe(true);
    expect([...raiz.querySelectorAll<HTMLInputElement>('input[type="text"]')].map((i) => i.value)).toEqual([]);
    await clicar(botao(raiz, ENTRA.aplicar));
    expect(onAplicar).not.toHaveBeenCalled();
    const [tracado] = [...raiz.querySelectorAll<HTMLInputElement>('input[type="radio"]')];
    await clicar(tracado!);
    expect(ler).toHaveBeenLastCalledWith(expect.objectContaining({ objeto_id: "f4", marcas: 4, medida: { tipo: "tracado" } }));
    expect(botao(raiz, ENTRA.aplicar).disabled).toBe(false);
  });

  it("croqui com faixa e com mais provável em volta do valor lido", async () => {
    preparar();
    const { raiz, onAplicar } = await abrir("d");
    await clicar(botao(raiz, "Cota 1 · 25,0 m"));
    await clicar(botao(raiz, ENTRA.distribuicao.uniforme));
    await preencher(raiz, ENTRA.campo.min, "27");
    expect(botao(raiz, ENTRA.aplicar).disabled).toBe(true);
    await preencher(raiz, ENTRA.campo.max, "28,5");
    await clicar(botao(raiz, ENTRA.aplicar));
    expect(aplicado(onAplicar).distribuicao).toEqual({ tipo: "uniforme", min: 27, max: 28.5 });
    await clicar(botao(raiz, ENTRA.distribuicao.triangular));
    expect(valor(raiz, ENTRA.campo.moda).readOnly).toBe(true);
    await clicar(botao(raiz, ENTRA.aplicar));
    expect(aplicado(onAplicar).distribuicao).toEqual({ tipo: "triangular", min: 27, moda: L, max: 28.5 });
  });

  it("informar com ± e mínimo e máximo: normal truncada, com a fonte e a unidade", async () => {
    preparar();
    const { raiz, onAplicar } = await abrir("eta");
    await clicar(botao(raiz, ENTRA.origem.informado));
    expect(valor(raiz, ENTRA.campo.valor).readOnly).toBe(false);
    await clicar(botao(raiz, ENTRA.distribuicao.normal));
    await preencher(raiz, ENTRA.campo.valor, "87,5");
    await preencher(raiz, ENTRA.campo.desvio, "5");
    await clicar(botao(raiz, ENTRA.aplicar));
    expect(aplicado(onAplicar)).toEqual({ chave: "eta", item: 0, unidade: "pct", distribuicao: { tipo: "normal", media: 87.5, desvio: 5, min: null, max: null }, procedencia: { tipo: "informado", fonte: "" } });
    await preencher(raiz, ENTRA.campo.min, "80");
    await preencher(raiz, ENTRA.campo.max, "100");
    await escolher(entradaDe(raiz, ENTRA.campo.unidade) as HTMLSelectElement, "adim");
    await digitar(entradaDe(raiz, ENTRA.campo.fonte) as HTMLInputElement, "Ensaio no local");
    await clicar(botao(raiz, ENTRA.aplicar));
    expect(aplicado(onAplicar)).toEqual({
      chave: "eta",
      item: 0,
      unidade: "adim",
      distribuicao: { tipo: "normal", media: 87.5, desvio: 5, min: 80, max: 100 },
      procedencia: { tipo: "informado", fonte: "Ensaio no local" },
    });
  });

  it("informar: fixo, faixa e mais provável como digitados", async () => {
    preparar();
    const { raiz, onAplicar } = await abrir("mu");
    expect(botao(raiz, ENTRA.aplicar).disabled).toBe(true);
    await preencher(raiz, ENTRA.campo.valor, "0,725");
    await clicar(botao(raiz, ENTRA.aplicar));
    expect(aplicado(onAplicar).distribuicao).toEqual({ tipo: "fixo", valor: 0.725 });
    await clicar(botao(raiz, ENTRA.distribuicao.uniforme));
    await preencher(raiz, ENTRA.campo.min, "0,7");
    await preencher(raiz, ENTRA.campo.max, "0,8");
    await clicar(botao(raiz, ENTRA.aplicar));
    expect(aplicado(onAplicar).distribuicao).toEqual({ tipo: "uniforme", min: 0.7, max: 0.8 });
    await clicar(botao(raiz, ENTRA.distribuicao.triangular));
    await preencher(raiz, ENTRA.campo.moda, "0,7255");
    await clicar(botao(raiz, ENTRA.aplicar));
    expect(aplicado(onAplicar)).toEqual({ chave: "mu", item: 0, unidade: "adim", distribuicao: { tipo: "triangular", min: 0.7, moda: 0.7255, max: 0.8 }, procedencia: { tipo: "informado", fonte: "" } });
  });

  it("biblioteca de valor fixo com faixa por cima; a de faixa entra como a cópia", async () => {
    const b = bibliotecaComConferida();
    const lidaG: EntradaLida = { unidade: "m_s2", distribuicao: { tipo: "fixo", valor: 9.80665 }, procedencia: { tipo: "biblioteca", versao: b.versao, entrada: b.entradas[1]! } };
    const lidaMu: EntradaLida = { unidade: "adim", distribuicao: b.entradas[2]!.distribuicao, procedencia: { tipo: "biblioteca", versao: b.versao, entrada: b.entradas[2]! } };
    const ler = preparar({ biblioteca: b, lerOrigem: async (p) => (p.tipo === "biblioteca" && p.id === "fixture_gravidade" ? lidaG : lidaMu) });
    let { raiz, onAplicar } = await abrir("g");
    await clicar(botao(raiz, ENTRA.origem.biblioteca));
    await clicar(botao(raiz, "Fixture · gravidadeFixture, 2026"));
    expect(ler).toHaveBeenLastCalledWith({ tipo: "biblioteca", id: "fixture_gravidade" });
    await clicar(botao(raiz, ENTRA.distribuicao.uniforme));
    await preencher(raiz, ENTRA.campo.min, "9,8");
    await preencher(raiz, ENTRA.campo.max, "9,81");
    await clicar(botao(raiz, ENTRA.aplicar));
    expect(aplicado(onAplicar)).toEqual({ chave: "g", item: 0, unidade: "m_s2", distribuicao: { tipo: "uniforme", min: 9.8, max: 9.81 }, procedencia: lidaG.procedencia });
    desmontarTudo();
    ({ raiz, onAplicar } = await abrir("mu"));
    // a `nao_conferida` não se oferece
    expect(raiz.textContent).not.toContain("Fixture · asfalto seco");
    await clicar(botao(raiz, "Asfalto secoFixture, 2026"));
    expect(raiz.textContent).not.toContain(ENTRA.distribuicao.uniforme);
    await clicar(botao(raiz, ENTRA.aplicar));
    expect(aplicado(onAplicar)).toEqual({ chave: "mu", item: 0, ...semTexto(lidaMu) });
  });

  it("vídeo com intervalo entra exatamente como o Rust leu; outro cálculo entra encadeado", async () => {
    const lidaVideo = lidas[2]!;
    const lidaCalc = lidas[5]!;
    const ler = preparar({ lerOrigem: async (p) => (p.tipo === "calculo" ? lidaCalc : lidaVideo) });
    let { raiz, onAplicar } = await abrir("v_f");
    await clicar(botao(raiz, ENTRA.origem.video));
    await clicar(botao(raiz, "Velocidade · 25/11/2026 11:0068,0 km/h · 64,0–72,0"));
    expect(ler).toHaveBeenLastCalledWith({ tipo: "video_velocidade", id: "4fae8e96-b142-4da5-8a5f-7e913c6d5a05" });
    expect(raiz.textContent).not.toContain(ENTRA.distribuicao.normal);
    await clicar(botao(raiz, ENTRA.aplicar));
    expect(aplicado(onAplicar)).toEqual({ chave: "v_f", item: 0, ...semTexto(lidaVideo) });
    desmontarTudo();
    ({ raiz, onAplicar } = await abrir("v_f"));
    await clicar(botao(raiz, ENTRA.origem.calculo));
    await clicar(botao(raiz, "Arrasto depois do impacto · Velocidade no início da marca56,4 km/h · 53,1–59,7"));
    expect(ler).toHaveBeenLastCalledWith({ tipo: "calculo", id: "1c7b5b63-8e1f-4a72-9d2c-4b6e0f3a2d02", saida: "v", item: 0 });
    // com um cálculo aberto, o pedido leva quem lê e a entrada (pendência 12 do fecho)
    useReconstrucaoStore.setState({ aberto: fixtures.aberto() });
    desmontarTudo();
    ({ raiz, onAplicar } = await abrir("v_f"));
    await clicar(botao(raiz, ENTRA.origem.calculo));
    await clicar(botao(raiz, "Arrasto depois do impacto · Velocidade no início da marca56,4 km/h · 53,1–59,7"));
    expect(ler).toHaveBeenLastCalledWith({ tipo: "calculo", id: "1c7b5b63-8e1f-4a72-9d2c-4b6e0f3a2d02", saida: "v", item: 0, leitor: fixtures.aberto().doc.id, para: { chave: "v_f", item: 0 } });
    await clicar(botao(raiz, ENTRA.aplicar));
    expect(aplicado(onAplicar)).toEqual({ chave: "v_f", item: 0, ...semTexto(lidaCalc) });
  });

  it("vídeo sem intervalo: o valor lido trava e o perito põe a incerteza", async () => {
    const lidaFixa = lidas[3]!;
    preparar({ lerOrigem: async () => lidaFixa });
    const { raiz, onAplicar } = await abrir("v_f");
    await clicar(botao(raiz, ENTRA.origem.video));
    await clicar(botao(raiz, "Velocidade · 25/11/2026 11:0068,0 km/h · 64,0–72,0"));
    await clicar(botao(raiz, ENTRA.distribuicao.normal));
    expect(valor(raiz, ENTRA.campo.valor).readOnly).toBe(true);
    // a unidade é a da medida lida: não se troca
    expect(raiz.querySelector("select")).toBeNull();
    await preencher(raiz, ENTRA.campo.desvio, "2");
    await clicar(botao(raiz, ENTRA.aplicar));
    expect(aplicado(onAplicar)).toEqual({ chave: "v_f", item: 0, unidade: "km_h", distribuicao: { tipo: "normal", media: 68, desvio: 2, min: null, max: null }, procedencia: lidaFixa.procedencia });
  });

  it("padrão: \"Voltar ao padrão\" devolve o padrão do modelo", async () => {
    preparar();
    const atual: EntradaVinculada = { chave: "v_f", item: 0, unidade: "km_h", distribuicao: { tipo: "fixo", valor: 20 }, procedencia: { tipo: "informado", fonte: "x" } };
    const { raiz, onAplicar } = await abrir("v_f", atual);
    // abre na origem gravada, com o que foi digitado
    expect(valor(raiz, ENTRA.campo.valor).value).toBe("20");
    expect((entradaDe(raiz, ENTRA.campo.fonte) as HTMLInputElement).value).toBe("x");
    await clicar(botao(raiz, ENTRA.origem.padrao));
    await clicar(botao(raiz, ENTRA.voltarAoPadrao));
    expect(aplicado(onAplicar)).toEqual({ chave: "v_f", item: 0, unidade: "km_h", distribuicao: { tipo: "fixo", valor: 0 }, procedencia: { tipo: "padrao" } });
  });

  it("espera os croquis do caso antes de escolher a aba inicial (a aba não troca sob o perito)", async () => {
    preparar();
    let soltar: (l: unknown[]) => void = () => {};
    cmd.listCroquis.mockReturnValue(new Promise((r) => (soltar = r)));
    const tela = await montar(<EditorEntrada workspacePath={WS} descricao={desc("d")} atual={null} onAplicar={vi.fn()} onCancelar={vi.fn()} />);
    expect(tela.raiz.querySelectorAll("button")).toHaveLength(0);
    await esperar(() => soltar([croquiLinha]));
    await esperar();
    const ativa = [...tela.raiz.querySelector('[role="group"]')!.querySelectorAll('button[aria-pressed="true"]')].map((b) => b.textContent);
    expect(ativa).toEqual([ENTRA.origem.croqui]);
  });

  it("entrada no padrão abre na primeira outra origem", async () => {
    preparar();
    const eta = fixtures.incompleto().entradas.find((e) => e.chave === "eta")!;
    const { raiz } = await abrir("eta", eta);
    const ativa = [...raiz.querySelector('[role="group"]')!.querySelectorAll('button[aria-pressed="true"]')].map((b) => b.textContent);
    expect(ativa).toEqual([ENTRA.origem.informado]);
  });

  it("reabre a entrada de croqui gravada com o valor lido travado", async () => {
    preparar();
    const doc = fixtures.calculo();
    const d = doc.entradas.find((e) => e.chave === "d")!; // normal 27,5 com u = 0,5, descontado
    const { raiz, onAplicar } = await abrir("d", d);
    expect(valor(raiz, ENTRA.campo.valor).readOnly).toBe(true);
    expect(valor(raiz, ENTRA.campo.valor).value).toBe("27,5");
    await preencher(raiz, ENTRA.campo.desvio, "0,3");
    await clicar(botao(raiz, ENTRA.aplicar));
    expect(aplicado(onAplicar)).toEqual({ ...d, distribuicao: { tipo: "normal", media: 27.5, desvio: 0.3, min: null, max: null } });
  });

  it("erro do Rust na leitura aparece e nada se aplica; Escape cancela", async () => {
    preparar({
      lerOrigem: async () => {
        throw { kind: "validation", message: "validation error: origem_invalida: entre-eixos" };
      },
    });
    const { raiz, onAplicar, onCancelar } = await abrir("d");
    await clicar(botao(raiz, "Cota 1 · 25,0 m"));
    expect(raiz.querySelector('[role="img"][aria-label="Medida de origem inválida"]')).not.toBeNull();
    expect(botao(raiz, ENTRA.aplicar).disabled).toBe(true);
    expect(onAplicar).not.toHaveBeenCalled();
    await tecla(botao(raiz, ENTRA.aplicar), "Escape");
    expect(onCancelar).toHaveBeenCalledTimes(1);
  });

  it("nenhum texto de exemplo em campo", async () => {
    preparar();
    const { raiz } = await abrir("eta");
    await clicar(botao(raiz, ENTRA.origem.informado));
    for (const f of [ENTRA.distribuicao.fixo, ENTRA.distribuicao.uniforme, ENTRA.distribuicao.normal, ENTRA.distribuicao.triangular]) {
      await clicar(botao(raiz, f));
      expect(raiz.querySelectorAll("input").length).toBeGreaterThan(0);
      expect(raiz.querySelector("[placeholder]")).toBeNull();
    }
  });
});
