// @vitest-environment happy-dom
/**
 * Revisão do T5 (F1): os casos que os testes do construtor não pegavam. Duas cópias seguidas que respondem fora de
 * ordem (D9), simulação travada pela store de verdade durante a gravação (D10) e aviso de um cálculo de origem
 * rotulado pelo modelo da origem, não pelo trecho do cálculo aberto. Nada toca a área de transferência.
 */

import { createElement } from "react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { Aviso, CalculoAberto, CalculoDoc, EntradaVinculada } from "@domain/reconstrucao";

const cmd = vi.hoisted(() => ({ reconstrucaoSalvar: vi.fn(), reconstrucaoListar: vi.fn() }));
vi.mock("@core/commands", () => ({ commands: cmd }));
const clip = vi.hoisted(() => ({ writeText: vi.fn() }));
vi.mock("@tauri-apps/plugin-clipboard-manager", () => ({ writeText: clip.writeText }));
vi.mock("@core/reveal", () => ({ revealExported: vi.fn() }));

import { useToastStore } from "@components/toast/toastStore";
import { botao, clicar, desmontarTudo, digitar, entradaDe, esperar, montar, tecla } from "@modules/edicao/inspetor/testeTela";
import { ACOES, mensagemDe, SAI } from "../rotulos";
import { ESTADO_INICIAL, useReconstrucaoStore } from "../store/reconstrucaoStore";
import { fixtures } from "../testeFixtures";
import { PainelResultado } from "./PainelResultado";

const WS = "/caso";

function adiada<T>() {
  let resolver!: (v: T) => void;
  let rejeitar!: (e: unknown) => void;
  const p = new Promise<T>((s, r) => {
    resolver = s;
    rejeitar = r;
  });
  return { p, resolver, rejeitar };
}

async function abrir(aberto: CalculoAberto) {
  useReconstrucaoStore.setState({ ...ESTADO_INICIAL, aberto, modelos: fixtures.modelos() });
  return (await montar(createElement(PainelResultado, { workspacePath: WS }))).raiz;
}

const texto = (e: Element | null) => (e?.textContent ?? "").replace(/\s+/g, " ").trim();
const sel = (de: ParentNode, s: string) => {
  const e = de.querySelector<HTMLElement>(s);
  if (!e) throw new Error(`sem ${s}`);
  return e;
};

beforeEach(() => {
  cmd.reconstrucaoSalvar.mockReset();
  cmd.reconstrucaoListar.mockReset().mockResolvedValue([]);
  clip.writeText.mockReset();
  useToastStore.getState().clear();
});

afterEach(() => {
  desmontarTudo();
  useReconstrucaoStore.setState(ESTADO_INICIAL);
  vi.restoreAllMocks();
});

describe("D9: duas cópias seguidas", () => {
  const icone = (raiz: HTMLElement) => botao(raiz, ACOES.copiar).querySelector(`[aria-label="${ACOES.naoCopiado}"]`);

  it("a primeira falha depois de a segunda copiar: vale a última (sem ícone, sem toast de erro)", async () => {
    const primeira = adiada<void>();
    clip.writeText.mockReturnValueOnce(primeira.p).mockResolvedValueOnce(undefined);
    vi.spyOn(navigator.clipboard, "writeText").mockRejectedValue(new Error("negado"));
    const raiz = await abrir(fixtures.aberto());
    await clicar(botao(raiz, ACOES.copiar));
    await clicar(botao(raiz, ACOES.copiar));
    await esperar();
    await esperar(async () => {
      primeira.rejeitar(new Error("sem área de transferência"));
      await primeira.p.catch(() => undefined);
    });
    await esperar();
    expect(icone(raiz)).toBeNull();
    expect(useToastStore.getState().toasts.map((t) => [t.kind, t.message])).toEqual([["success", ACOES.copiado]]);
  });

  it("a primeira copia depois de a segunda falhar: o ícone fica", async () => {
    const primeira = adiada<void>();
    clip.writeText.mockReturnValueOnce(primeira.p).mockRejectedValueOnce(new Error("x"));
    vi.spyOn(navigator.clipboard, "writeText").mockRejectedValue(new Error("negado"));
    const raiz = await abrir(fixtures.aberto());
    await clicar(botao(raiz, ACOES.copiar));
    await clicar(botao(raiz, ACOES.copiar));
    await esperar();
    await esperar(async () => {
      primeira.resolver();
      await primeira.p;
    });
    await esperar();
    expect(icone(raiz)).not.toBeNull();
    expect(useToastStore.getState().toasts.map((t) => [t.kind, t.message])).toEqual([["error", ACOES.naoCopiado]]);
  });
});

describe("D10: pela store de verdade", () => {
  it("Enter em Iterações: os dois campos travam enquanto grava e destravam com o valor gravado", async () => {
    const gravar = adiada<CalculoAberto>();
    cmd.reconstrucaoSalvar.mockReturnValueOnce(gravar.p);
    const aberto = fixtures.aberto();
    const raiz = await abrir(aberto);
    const it_ = () => entradaDe(raiz, SAI.iteracoes) as HTMLInputElement;
    const se = () => entradaDe(raiz, SAI.semente) as HTMLInputElement;
    await digitar(it_(), "50000");
    await tecla(it_(), "Enter");
    expect(cmd.reconstrucaoSalvar).toHaveBeenCalledTimes(1);
    expect([useReconstrucaoStore.getState().ocupado, it_().disabled, se().disabled]).toEqual([true, true, true]);
    const novo: CalculoDoc = { ...aberto.doc, config: { ...aberto.doc.config, n: 50000 } };
    await esperar(async () => {
      gravar.resolver({ ...aberto, doc: novo });
      await gravar.p;
    });
    await esperar();
    // destrava só depois da lista recarregada (fim do `executar`)
    expect(cmd.reconstrucaoListar).toHaveBeenCalledTimes(1);
    expect([useReconstrucaoStore.getState().ocupado, it_().disabled, se().disabled, it_().value]).toEqual([false, false, false, "50000"]);
  });

  it("lista que demora: os campos seguem travados até ela voltar", async () => {
    const lista = adiada<never[]>();
    const aberto = fixtures.aberto();
    cmd.reconstrucaoSalvar.mockResolvedValueOnce({ ...aberto, doc: { ...aberto.doc, config: { ...aberto.doc.config, semente: 7 } } });
    cmd.reconstrucaoListar.mockReturnValueOnce(lista.p);
    const raiz = await abrir(aberto);
    let fim: Promise<unknown> = Promise.resolve();
    await esperar(() => {
      fim = useReconstrucaoStore.getState().definirSemente(WS, 7);
    });
    await esperar();
    expect([(entradaDe(raiz, SAI.semente) as HTMLInputElement).disabled, (entradaDe(raiz, SAI.iteracoes) as HTMLInputElement).disabled]).toEqual([true, true]);
    await esperar(async () => {
      lista.resolver([]);
      await fim;
    });
    expect([(entradaDe(raiz, SAI.semente) as HTMLInputElement).disabled, (entradaDe(raiz, SAI.semente) as HTMLInputElement).value]).toEqual([false, "7"]);
  });
});

describe("aviso de um cálculo de origem", () => {
  /** O cálculo de trechos com `v_f` vindo do cálculo "Arrasto depois do impacto" (frenagem · trecho único). */
  function trechosComOrigem(avisoDaOrigem: Aviso): CalculoDoc {
    const doc = fixtures.trechos();
    const vf = fixtures.calculo().entradas.find((e) => e.chave === "v_f")!;
    const entradas: EntradaVinculada[] = doc.entradas.map((e) => (e.chave === "v_f" ? { ...vf, item: 0 } : e));
    return { ...doc, entradas, resultado: { ...doc.resultado!, avisos: [...doc.resultado!.avisos, avisoDaOrigem] } };
  }

  it("cálculo de trechos com origem de trecho único: a entrada pelo modelo da origem, sem trecho", async () => {
    const a: Aviso = { nivel: "aviso", codigo: "video_normal_aproximada", mensagem: mensagemDe("video_normal_aproximada"), chave: "d", item: 0, n: null, origem: "Arrasto depois do impacto" };
    const raiz = await abrir({ doc: trechosComOrigem(a), origens: [], avisos: [] });
    expect(texto(sel(raiz, '[data-codigo="video_normal_aproximada"]'))).toBe(`${mensagemDe("video_normal_aproximada")} Distância de frenagem Arrasto depois do impacto`);
  });

  it("cálculo de trecho único com origem de trechos: a entrada com o trecho da origem", async () => {
    const doc = fixtures.calculo();
    const t = fixtures.trechos();
    const entradas = doc.entradas.map((e) =>
      e.procedencia.tipo === "calculo" ? { ...e, procedencia: { ...e.procedencia, titulo: "Trechos", modelo_id: t.modelo_id, modelo_versao: t.modelo_versao } } : e,
    );
    const a: Aviso = { nivel: "aviso", codigo: "arrasto_curto", mensagem: mensagemDe("arrasto_curto"), chave: "d", item: 1, n: null, origem: "Trechos" };
    const raiz = await abrir({ doc: { ...doc, entradas, resultado: { ...doc.resultado!, avisos: [a] } }, origens: [], avisos: [] });
    expect(texto(sel(raiz, '[data-codigo="arrasto_curto"]'))).toBe(`${mensagemDe("arrasto_curto")} Distância · Trecho 2 Trechos`);
  });

  it("origem que não está na árvore: o rótulo do modelo aberto, sem o trecho dele", async () => {
    const doc = fixtures.trechos();
    const a: Aviso = { nivel: "aviso", codigo: "sem_incerteza", mensagem: mensagemDe("sem_incerteza"), chave: "mu", item: 0, n: null, origem: "Sumiu" };
    const raiz = await abrir({ doc: { ...doc, resultado: { ...doc.resultado!, avisos: [a] } }, origens: [], avisos: [] });
    expect(texto(sel(raiz, '[data-codigo="sem_incerteza"]'))).toBe(`${mensagemDe("sem_incerteza")} Atrito pneu–pavimento Sumiu`);
  });
});
