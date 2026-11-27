// @vitest-environment happy-dom
/**
 * F3, T8 (contrato-f3, (j) e (o)): "O que entra" do momentum. `theta_2` fora do grupo; o grupo "Veículo" em dois
 * blocos fixos ("Veículo 1", "Veículo 2") com a marca do número e a cor de cada um, sem acrescentar, tirar nem mudar a
 * ordem; no colinear `v_2` fora do grupo com "Padrão". Ângulo: unidade, sentido positivo, sinal digitável ("−" e "-")
 * e o domínio por ícone. Velocidade de saída de outro cálculo: o seletor mostra os cálculos do caso e o aviso da
 * mesma grandeza vem do motor. Rodapé do editor fixo só no momentum.
 */

import { readFileSync } from "node:fs";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { Aviso, CalculoAberto, CalculoDoc, EntradaVinculada, PedidoLeitura } from "@domain/reconstrucao";

const cmd = vi.hoisted(() => ({ listCroquis: vi.fn(), readCroqui: vi.fn() }));
vi.mock("@core/commands", () => ({ commands: cmd }));

import { botao, clicar, desmontarTudo, digitar, entradaDe, esperar, montar, sair, textosVisiveis } from "@modules/edicao/inspetor/testeTela";
import { avisosDe, modeloDe } from "../documento";
import * as ROTULOS from "../rotulos";
import { ENTRA, MENSAGEM, PROCEDENCIA, TRECHOS } from "../rotulos";
import { Avisos } from "../sai/Avisos";
import { ESTADO_INICIAL, useReconstrucaoStore } from "../store/reconstrucaoStore";
import { fixtures } from "../testeFixtures";
import { SEM_UNIDADE } from "./CampoDistribuicao";
import { angulosForaDoDominio, SENTIDO } from "./entrada";
import { PainelEntradas } from "./PainelEntradas";

const WS = "/caso";

function preparar(aberto: CalculoAberto) {
  const ler = vi.fn(async (_p: PedidoLeitura) => fixtures.lidas()[0]!);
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

/** O colinear recém-criado: `v_2` no padrão, os dois veículos sem nada. */
function colinear(): CalculoAberto {
  const doc: CalculoDoc = { ...fixtures.momentum(), modelo_id: "momentum_colinear", modelo_versao: 1, estado: "incompleto", resultado: null, problemas: [] };
  doc.entradas = [{ chave: "v_2", item: 0, unidade: "km_h", distribuicao: { tipo: "fixo", valor: 0 }, procedencia: { tipo: "padrao" } }];
  return { doc, origens: [], avisos: [] };
}

const linha = (raiz: ParentNode, chave: string, item = 0) =>
  [...raiz.querySelectorAll<HTMLElement>(`[data-chave="${chave}"]`)].find((l) => (l.getAttribute("data-item") ?? "0") === String(item))!;
const abrirLinha = (raiz: ParentNode, chave: string, item = 0) => clicar(linha(raiz, chave, item).querySelector("button")!);
/** O editor aberto: o dono das abas de origem (grupo sem nome; o do tipo do trecho tem). */
const editor = (raiz: HTMLElement) => raiz.querySelector<HTMLElement>('[role="group"]:not([aria-label])')!.parentElement!;
const titulos = (raiz: ParentNode) => [...raiz.querySelectorAll("[data-item-grupo] h4")].map((h) => h.textContent);

beforeEach(() => cmd.listCroquis.mockReset().mockResolvedValue([]));
afterEach(() => {
  desmontarTudo();
  useReconstrucaoStore.setState(ESTADO_INICIAL);
});

describe("dois veículos em blocos fixos", () => {
  it("theta_2 antes e fora do grupo; dois blocos 'Veículo 1' e 'Veículo 2' com Massa, Direção de saída e Velocidade de saída", async () => {
    preparar(fixtures.abertoMomentum());
    const { raiz } = await montar(<PainelEntradas workspacePath={WS} />);
    const grupo = raiz.querySelector<HTMLElement>('[data-grupo="veiculo"]')!;
    expect(grupo.hasAttribute("data-fixo")).toBe(true);
    expect(titulos(raiz)).toEqual(["Veículo 1", "Veículo 2"]);
    expect(grupo.contains(linha(raiz, "theta_2"))).toBe(false);
    expect([...raiz.querySelectorAll("[data-chave]")].map((e) => `${e.getAttribute("data-chave")}${e.getAttribute("data-item") ?? ""}`)).toEqual([
      "theta_2",
      "m0",
      "phi0",
      "v_s0",
      "m1",
      "phi1",
      "v_s1",
    ]);
    // cada linha no bloco do seu veículo
    const blocos = [...grupo.querySelectorAll<HTMLElement>("[data-item-grupo]")];
    expect(blocos.map((b) => [...b.querySelectorAll("[data-chave]")].map((l) => l.getAttribute("data-item")))).toEqual([
      ["0", "0", "0"],
      ["1", "1", "1"],
    ]);
  });

  it("de relance, sem depender da cor: a marca com o número, a cor de cada um e a seta da referência só no 1", async () => {
    preparar(fixtures.abertoMomentum());
    const { raiz } = await montar(<PainelEntradas workspacePath={WS} />);
    const blocos = [...raiz.querySelectorAll<HTMLElement>("[data-item-grupo]")];
    expect(blocos.map((b) => b.querySelector("[data-marca]")?.textContent)).toEqual(["1", "2"]);
    expect(blocos.map((b) => b.querySelector("[data-marca]")?.getAttribute("aria-hidden"))).toEqual(["true", "true"]);
    // a cor de cada bloco é outra classe (o CSS: Veiculos.module.css, .v0 e .v1)
    expect(blocos[0]!.className).not.toBe(blocos[1]!.className);
    expect(blocos.map((b) => b.querySelector("[data-referencia]")?.textContent ?? null)).toEqual([SENTIDO.referencia, null]);
  });

  it("sem acrescentar, tirar, subir, descer nem tipo (por ausência), no plano e no colinear", async () => {
    for (const aberto of [fixtures.abertoMomentum(), colinear()]) {
      preparar(aberto);
      const { raiz, desmontar } = await montar(<PainelEntradas workspacePath={WS} />);
      expect(titulos(raiz)).toEqual(["Veículo 1", "Veículo 2"]);
      const rotulos = [...raiz.querySelectorAll("button")].flatMap((b) => [b.textContent?.trim(), b.getAttribute("aria-label")]);
      for (const r of [TRECHOS.acrescentar, TRECHOS.tirar, TRECHOS.subir, TRECHOS.descer]) expect(rotulos).not.toContain(r);
      expect(raiz.querySelector(`[aria-label="${TRECHOS.tipo}"], [role="menu"], [aria-haspopup]`)).toBeNull();
      desmontar();
    }
  });

  it("os trechos (F1) seguem com os três botões e o acrescentar", async () => {
    preparar(fixtures.abertoTrechos());
    const { raiz } = await montar(<PainelEntradas workspacePath={WS} />);
    expect(raiz.querySelector("[data-fixo]")).toBeNull();
    expect(botao(raiz, TRECHOS.acrescentar)).toBeTruthy();
    expect(raiz.querySelectorAll(`[aria-label="${TRECHOS.subir}"]`).length).toBeGreaterThan(0);
  });

  it("colinear: v_2 fora do grupo, no padrão, com a aba 'Padrão' no editor; os veículos com Massa e Velocidade de saída", async () => {
    preparar(colinear());
    const { raiz } = await montar(<PainelEntradas workspacePath={WS} />);
    const v2 = linha(raiz, "v_2");
    expect(raiz.querySelector('[data-grupo="veiculo"]')!.contains(v2)).toBe(false);
    expect(v2.querySelector("[data-procedencia]")?.textContent).toBe(PROCEDENCIA.padrao);
    expect([...raiz.querySelectorAll("[data-chave]")].map((e) => `${e.getAttribute("data-chave")}${e.getAttribute("data-item") ?? ""}`)).toEqual(["v_2", "m0", "v_s0", "m1", "v_s1"]);
    await abrirLinha(raiz, "v_2");
    expect(botao(editor(raiz), ENTRA.origem.padrao)).toBeTruthy();
  });

  it("só rótulos do contrato e dados na tela (com o editor de um ângulo aberto); nenhum texto de exemplo", async () => {
    preparar(fixtures.abertoMomentum());
    const { raiz } = await montar(<PainelEntradas workspacePath={WS} />);
    await abrirLinha(raiz, "phi", 1);
    await digitar(entradaDe(editor(raiz), ENTRA.campo.valor) as HTMLInputElement, "200");
    await sair(entradaDe(editor(raiz), ENTRA.campo.valor));
    const permitidos = new Set<string>(["1", "2", SEM_UNIDADE]);
    const juntar = (v: unknown) => {
      if (typeof v === "string") permitidos.add(v);
      else if (v && typeof v === "object") Object.values(v).forEach(juntar);
    };
    juntar(ROTULOS);
    juntar(SENTIDO);
    for (const m of fixtures.modelos()) for (const e of m.entradas) permitidos.add(e.rotulo);
    for (const m of fixtures.modelos()) for (const g of m.grupos) for (const k of [1, 2]) permitidos.add(`${g.rotulo} ${k}`);
    expect(textosVisiveis(raiz).filter((t) => !permitidos.has(t))).toEqual([]);
    expect(raiz.querySelector("[placeholder]")).toBeNull();
  });
});

describe("ângulos", () => {
  const abrirAngulo = async (chave = "theta_2", item = 0) => {
    const { definir } = preparar(fixtures.abertoMomentum());
    const { raiz } = await montar(<PainelEntradas workspacePath={WS} />);
    await abrirLinha(raiz, chave, item);
    await clicar(botao(editor(raiz), ENTRA.distribuicao.fixo));
    return { raiz, definir };
  };
  const valor = (raiz: HTMLElement, campo: string = ENTRA.campo.valor) => entradaDe(editor(raiz), campo) as HTMLInputElement;
  const escrever = async (raiz: HTMLElement, texto: string, campo: string = ENTRA.campo.valor) => {
    await digitar(valor(raiz, campo), texto);
    await sair(valor(raiz, campo));
  };
  const fora = (raiz: HTMLElement, campo: string = ENTRA.campo.valor) => valor(raiz, campo).parentElement!.querySelector('[role="img"][data-fora]');
  const aplicar = (raiz: HTMLElement) => botao(editor(raiz), ENTRA.aplicar);

  it("unidades ° e rad; ° com o ícone do sentido positivo (anti-horário, com nome) ao lado; a massa sem ele", async () => {
    const { raiz } = await abrirAngulo();
    const campoValor = valor(raiz).parentElement!;
    expect(campoValor.textContent).toContain(ROTULOS.UNIDADE.grau);
    const sentido = campoValor.querySelector("[data-sentido]")!;
    expect([sentido.getAttribute("role"), sentido.getAttribute("aria-label"), sentido.getAttribute("title")]).toEqual(["img", SENTIDO.antiHorario, SENTIDO.antiHorario]);
    const unidade = entradaDe(editor(raiz), ENTRA.campo.unidade) as HTMLSelectElement;
    expect([...unidade.options].map((o) => o.value)).toEqual(["grau", "rad"]);
    await abrirLinha(raiz, "m", 0);
    expect(editor(raiz).querySelector("[data-sentido]")).toBeNull();
  });

  it("sinal negativo pelo '-' do teclado e pelo '−' tipográfico, vírgula decimal; grava −27,3", async () => {
    for (const t of ["-27,3", "−27,3"]) {
      const { raiz, definir } = await abrirAngulo("phi", 1);
      await escrever(raiz, t);
      expect(valor(raiz).value).toBe("−27,3");
      expect(fora(raiz)).toBeNull();
      await digitar(entradaDe(editor(raiz), ENTRA.campo.fonte) as HTMLInputElement, "Croqui do local");
      await clicar(aplicar(raiz));
      expect(definir.mock.calls[0]![0]).toMatchObject({ chave: "phi", item: 1, unidade: "grau", distribuicao: { tipo: "fixo", valor: -27.3 } });
      desmontarTudo();
    }
  });

  // revisão T8: o domínio é o do motor, [−360°, 360°] (seno e cosseno): −180, 200 e π arredondado (3,1416 rad) passam
  it("fora do domínio do modelo [−360°, 360°]: ícone com o nome do erro do motor, aria-invalid e Aplicar desligado", async () => {
    const { raiz } = await abrirAngulo();
    await digitar(entradaDe(editor(raiz), ENTRA.campo.fonte) as HTMLInputElement, "Croqui do local");
    const casos: [string, boolean][] = [
      ["90", true],
      ["180", true],
      ["−180", true],
      ["200", true],
      ["360", true],
      ["−360", true],
      ["360,01", false],
      ["−400", false],
    ];
    for (const [t, vale] of casos) {
      await escrever(raiz, t);
      expect([t, fora(raiz) == null, valor(raiz).getAttribute("aria-invalid") == null, aplicar(raiz).disabled]).toEqual([t, vale, vale, !vale]);
    }
    expect(fora(raiz)!.getAttribute("aria-label")).toBe(MENSAGEM.centro_fora_do_dominio);
  });

  it("em rad, [−2π, 2π] (π com quatro casas vale); os limites da faixa e do corte também, com o nome 'Entrada inválida'", () => {
    expect(angulosForaDoDominio({ tipo: "fixo", valor: 3.1416 }, "rad")).toEqual([]);
    expect(angulosForaDoDominio({ tipo: "fixo", valor: -Math.PI }, "rad")).toEqual([]);
    expect(angulosForaDoDominio({ tipo: "fixo", valor: 2 * Math.PI }, "rad")).toEqual([]);
    expect(angulosForaDoDominio({ tipo: "fixo", valor: 6.3 }, "rad")).toEqual(["valor"]);
    expect(angulosForaDoDominio({ tipo: "fixo", valor: 360 }, "rad")).toEqual(["valor"]);
    expect(angulosForaDoDominio({ tipo: "uniforme", min: 175, max: 185 }, "grau")).toEqual([]);
    expect(angulosForaDoDominio({ tipo: "uniforme", min: -361, max: 360 }, "grau")).toEqual(["min"]);
    expect(angulosForaDoDominio({ tipo: "normal", media: 181, desvio: 3, min: null, max: 360 }, "grau")).toEqual([]);
    expect(angulosForaDoDominio({ tipo: "normal", media: 361, desvio: 3, min: null, max: 370 }, "grau")).toEqual(["media", "max"]);
    expect(angulosForaDoDominio({ tipo: "triangular", min: 170, moda: 365, max: 370 }, "grau")).toEqual(["moda", "max"]);
    expect(angulosForaDoDominio({ tipo: "triangular", min: 170, moda: Number.NaN, max: 190 }, "grau")).toEqual([]);
    expect(angulosForaDoDominio({ tipo: "fixo", valor: 500 }, "km_h")).toEqual([]);
  });

  it("faixa: limite além de ±360° marca o campo dele", async () => {
    const { raiz } = await abrirAngulo();
    await clicar(botao(editor(raiz), ENTRA.distribuicao.uniforme));
    await escrever(raiz, "170", ENTRA.campo.min);
    await escrever(raiz, "370", ENTRA.campo.max);
    expect([fora(raiz, ENTRA.campo.min) == null, fora(raiz, ENTRA.campo.max) == null]).toEqual([true, false]);
    expect(fora(raiz, ENTRA.campo.max)!.getAttribute("aria-label")).toBe(MENSAGEM.entrada_invalida);
    await escrever(raiz, "190", ENTRA.campo.max);
    expect(fora(raiz, ENTRA.campo.max)).toBeNull();
  });

  it("o que se digita e o que se grava: '+90' e '1e2' não são número (o campo volta), espaço esvazia e desliga Aplicar", async () => {
    const { raiz, definir } = await abrirAngulo();
    await digitar(entradaDe(editor(raiz), ENTRA.campo.fonte) as HTMLInputElement, "Croqui do local");
    await escrever(raiz, "90,5");
    for (const t of ["+90", "1e2"]) {
      await escrever(raiz, t);
      expect([t, valor(raiz).value]).toEqual([t, "90,5"]);
    }
    await escrever(raiz, " ");
    expect([valor(raiz).value, aplicar(raiz).disabled]).toEqual(["", true]);
    await escrever(raiz, "−90");
    await clicar(aplicar(raiz));
    expect(definir.mock.calls.map((c) => c[0].distribuicao)).toEqual([{ tipo: "fixo", valor: -90 }]);
  });

  it("entrada que não é ângulo não ganha ícone nem trava (massa 200 000 kg: quem recusa é o Rust)", async () => {
    const { raiz } = await abrirAngulo("m", 1);
    await digitar(entradaDe(editor(raiz), ENTRA.campo.fonte) as HTMLInputElement, "CRLV");
    await escrever(raiz, "200000");
    expect([fora(raiz), aplicar(raiz).disabled]).toEqual([null, false]);
  });
});

describe("velocidade de saída de outro cálculo", () => {
  it("o seletor mostra os cálculos do caso nos dois veículos; a leitura leva o item do veículo", async () => {
    const { ler } = preparar(fixtures.abertoMomentum());
    const { raiz } = await montar(<PainelEntradas workspacePath={WS} />);
    const calculos = fixtures.medidas().calculos;
    for (const item of [0, 1]) {
      await abrirLinha(raiz, "v_s", item);
      await clicar(botao(editor(raiz), ENTRA.origem.calculo));
      const opcoes = [...editor(raiz).querySelectorAll("li button")].map((b) => b.querySelector("span")?.textContent);
      expect(opcoes).toEqual(calculos.map((c) => `${c.titulo} · ${c.rotulo}`));
      await clicar(editor(raiz).querySelector<HTMLButtonElement>("li button")!);
      await esperar();
      expect(ler.mock.calls.at(-1)![0]).toMatchObject({ tipo: "calculo", id: calculos[0]!.calculo_id, para: { chave: "v_s", item } });
      await clicar(botao(editor(raiz), ENTRA.cancelar));
    }
  });

  /** As duas saídas de cálculos de frenagem (o chip "outro cálculo" nas duas). */
  function deCalculos(avisos: Aviso[]): CalculoAberto {
    const a = fixtures.abertoMomentum();
    const proc = fixtures.calculo().entradas.find((e) => e.chave === "v_f")!.procedencia;
    a.doc.entradas = a.doc.entradas.map((e) => (e.chave === "v_s" ? { ...e, distribuicao: { tipo: "encadeada" }, procedencia: proc } : e));
    a.doc.resultado = { ...a.doc.resultado!, avisos: [...a.doc.resultado!.avisos, ...avisos] };
    return a;
  }
  const mesma = (item: number): Aviso => ({ nivel: "pericial", codigo: "mesma_grandeza_nas_origens", mensagem: MENSAGEM.mesma_grandeza_nas_origens!, chave: "v_s", item, n: null, origem: null });

  it("o aviso da mesma grandeza aparece pelo que o motor devolve, com o veículo; sem ele no resultado, a tela não inventa", async () => {
    for (const [avisos, esperado] of [
      [[mesma(0), mesma(1)], ["Velocidade de saída · Veículo 1", "Velocidade de saída · Veículo 2"]],
      [[], []],
    ] as const) {
      const aberto = deCalculos([...avisos]);
      preparar(aberto);
      const modelo = modeloDe(fixtures.modelos(), aberto.doc)!;
      const tela = await montar(
        <>
          <PainelEntradas workspacePath={WS} />
          <Avisos avisos={avisosDe(aberto.doc, aberto.avisos)} ciencias={[]} onCiente={() => {}} modelo={modelo} entradas={aberto.doc.entradas} modelos={fixtures.modelos()} ocupado={false} />
        </>,
      );
      expect([0, 1].map((k) => linha(tela.raiz, "v_s", k).querySelector("[data-procedencia]")?.textContent)).toEqual([PROCEDENCIA.calculo, PROCEDENCIA.calculo]);
      const itens = [...tela.raiz.querySelectorAll('[data-codigo="mesma_grandeza_nas_origens"]')];
      expect(itens.map((li) => li.textContent)).toEqual(esperado.map((r) => expect.stringContaining(r)));
      tela.desmontar();
    }
  });
});

describe("o mesmo cálculo de origem nos dois veículos", () => {
  it("o motor recusa (semente_repetida) e o problema aparece na Velocidade de saída do Veículo 2, só nela", async () => {
    const a = fixtures.abertoMomentum();
    const proc = fixtures.calculo().entradas.find((e) => e.chave === "v_f")!.procedencia;
    a.doc.entradas = a.doc.entradas.map((e) => (e.chave === "v_s" ? { ...e, distribuicao: { tipo: "encadeada" }, procedencia: proc } : e));
    const problema: Aviso = { nivel: "erro", codigo: "semente_repetida", mensagem: MENSAGEM.semente_repetida!, chave: "v_s", item: 1, n: null, origem: null };
    a.doc = { ...a.doc, estado: "invalido", resultado: null, problemas: [problema] };
    preparar(a);
    const modelo = modeloDe(fixtures.modelos(), a.doc)!;
    const { raiz } = await montar(
      <Avisos avisos={avisosDe(a.doc, a.avisos)} ciencias={[]} onCiente={() => {}} modelo={modelo} entradas={a.doc.entradas} modelos={fixtures.modelos()} ocupado={false} />,
    );
    const itens = [...raiz.querySelectorAll('[data-codigo="semente_repetida"]')].map((li) => li.textContent ?? "");
    expect(itens).toEqual([expect.stringContaining("Velocidade de saída · Veículo 2")]);
    expect(itens[0]).toContain(MENSAGEM.semente_repetida);
  });
});

describe("rodapé fixo do editor (Cancelar e Aplicar à vista)", () => {
  const css = readFileSync(join(process.cwd(), "src/modules/reconstrucao/entra/Veiculos.module.css"), "utf8").replace(/\/\*[\s\S]*?\*\//g, "");
  const regra = (sel: string) => Object.fromEntries([...(new RegExp(`${sel.replace(/[.*+?^${}()|[\]\\>]/g, "\\$&")}\\s*\\{([^}]*)\\}`).exec(css)?.[1] ?? "").matchAll(/([a-z-]+)\s*:\s*([^;]+);/g)].map((d) => [d[1]!, d[2]!.trim()]));

  it("o rodapé é o último filho do editor e gruda no fim da coluna", () => {
    expect(regra(".rodapeFixo > * > :last-child")).toMatchObject({ position: "sticky", bottom: "0" });
  });

  it("no momentum o editor fica no envoltório; os rótulos dos botões no último filho dele", async () => {
    preparar(fixtures.abertoMomentum());
    const { raiz } = await montar(<PainelEntradas workspacePath={WS} />);
    await abrirLinha(raiz, "v_s", 1);
    const ed = editor(raiz);
    expect(ed.parentElement!.tagName).toBe("DIV");
    expect(ed.parentElement!.className).toMatch(/rodapeFixo/);
    expect([...ed.lastElementChild!.querySelectorAll("button")].map((b) => b.textContent)).toEqual([ENTRA.cancelar, ENTRA.aplicar]);
  });

  it("frenagem, trechos e evitabilidade: o editor como está (filho da linha, sem envoltório)", async () => {
    for (const aberto of [fixtures.aberto(), fixtures.abertoTrechos(), fixtures.abertoEvitabilidade()]) {
      preparar(aberto);
      const { raiz, desmontar } = await montar(<PainelEntradas workspacePath={WS} />);
      await clicar(raiz.querySelector<HTMLElement>("[data-chave] button")!);
      await esperar();
      expect(editor(raiz).parentElement!.tagName).toBe("LI");
      expect(raiz.querySelector('[class*="rodapeFixo"]')).toBeNull();
      desmontar();
    }
  });
});
