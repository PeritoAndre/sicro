// @vitest-environment happy-dom
/**
 * "O que sai" (T3): cada aceite de contrato-f0.md, (j) T3, com a tela montada sobre a store (ações de mentira) e as
 * fixtures de forma. Nenhum comando sai daqui: a tela só chama a store.
 */

import { readFileSync } from "node:fs";
import { join } from "node:path";
import { createElement } from "react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { Aviso, CalculoAberto, CalculoDoc, Comparacao, ResultadoSaida } from "@domain/reconstrucao";
import { CLASSES_HISTOGRAMA, N_MAX, SEMENTE_MAX } from "@domain/reconstrucao";

const tauri = vi.hoisted(() => ({ invoke: vi.fn() }));
vi.mock("@tauri-apps/api/core", () => ({ invoke: tauri.invoke, convertFileSrc: (p: string) => p }));
const clip = vi.hoisted(() => ({ writeText: vi.fn() }));
vi.mock("@tauri-apps/plugin-clipboard-manager", () => ({ writeText: clip.writeText }));
const rev = vi.hoisted(() => ({ revealExported: vi.fn() }));
vi.mock("@core/reveal", () => ({ revealExported: rev.revealExported }));

import { useToastStore } from "@components/toast/toastStore";
import { botao, clicar, desmontarTudo, digitar, entradaDe, esperar, montar, sair, tecla } from "@modules/edicao/inspetor/testeTela";
import { avisosDe, balancoOrdenado, cenarioBase, cienciaDe, CONDICAO_LIMITE } from "../documento";
import * as rotulos from "../rotulos";
import { ACOES, mensagemDe, NIVEL, SAI, VIRADA } from "../rotulos";
import { ESTADO_INICIAL, useReconstrucaoStore } from "../store/reconstrucaoStore";
import { fixtures } from "../testeFixtures";
import { Destaque, separadorDaFaixa } from "./Destaque";
import { LARGURA, LARGURA_DO_CARACTERE, posicaoNoEixo } from "./Histograma";
import { condicaoDoLimite } from "./Limite";
import { linhasQuePesam } from "./OQueMaisPesa";
import { PainelResultado } from "./PainelResultado";
import { inteiroDoTexto } from "./Simulacao";

const WS = "/caso";

function acoesDeMentira() {
  return {
    definirCondicao: vi.fn().mockResolvedValue(undefined),
    darCiencia: vi.fn().mockResolvedValue(undefined),
    refazer: vi.fn().mockResolvedValue(undefined),
    relatorio: vi.fn().mockResolvedValue(fixtures.relatorio()),
    definirIteracoes: vi.fn().mockResolvedValue(undefined),
    definirSemente: vi.fn().mockResolvedValue(undefined),
  };
}

async function abrir(aberto: CalculoAberto = fixtures.aberto(), extra: Partial<ReturnType<typeof useReconstrucaoStore.getState>> = {}) {
  const acoes = acoesDeMentira();
  useReconstrucaoStore.setState({ ...ESTADO_INICIAL, aberto, modelos: fixtures.modelos(), ...acoes, ...extra });
  const tela = await montar(createElement(PainelResultado, { workspacePath: WS }));
  return { tela, acoes, raiz: tela.raiz };
}

const sel = <T extends Element = HTMLElement>(de: ParentNode, s: string) => {
  const e = de.querySelector<T>(s);
  if (!e) throw new Error(`sem ${s}`);
  return e;
};
const texto = (e: Element | null) => (e?.textContent ?? "").replace(/\s+/g, " ").trim();
const principal = (doc: CalculoDoc) => cenarioBase(doc)!.saidas[0]!;

/** O documento com a saída principal trocada. */
function comPrincipal(f: (s: ResultadoSaida) => ResultadoSaida, doc = fixtures.calculo()): CalculoDoc {
  const base = cenarioBase(doc)!;
  const saidas = base.saidas.map((s, i) => (i === 0 ? f(s) : s));
  return { ...doc, resultado: { ...doc.resultado!, cenarios: [{ ...base, saidas }] } };
}

beforeEach(() => {
  tauri.invoke.mockReset().mockRejectedValue(new Error("nenhum comando direto"));
  clip.writeText.mockReset().mockResolvedValue(undefined);
  rev.revealExported.mockReset();
  useToastStore.getState().clear();
});

afterEach(() => {
  desmontarTudo();
  useReconstrucaoStore.setState(ESTADO_INICIAL);
  expect(tauri.invoke).not.toHaveBeenCalled();
});

describe("destaque", () => {
  it("mostra central.t com a unidade, p2_5.t–p97_5.t e a incerteza-padrão", async () => {
    const { raiz } = await abrir();
    const d = sel(raiz, '[data-testid="destaque"]');
    expect(texto(d)).toContain("Velocidade no início da marca");
    expect(texto(d.children[1]!)).toBe("91,0 km/h");
    expect(texto(sel(d, `[data-campo="${SAI.intervalo}"]`))).toBe(`${SAI.intervalo} 84,9–97,1 km/h`);
    expect(texto(sel(d, `[data-campo="${SAI.incerteza}"]`))).toBe(`${SAI.incerteza} 3,1 km/h`);
  });

  it("faixa com valor negativo usa \" a \" (formato::faixa_curta) e sem incerteza só o valor", async () => {
    expect([separadorDaFaixa("84,9", "97,1"), separadorDaFaixa("−3,0", "−1,0"), separadorDaFaixa("−0,5", "1,0")]).toEqual(["–", " a ", " a "]);
    const modelo = fixtures.modelos()[0]!;
    const s = principal(fixtures.calculo());
    const neg = { ...s, percentis: { ...s.percentis, p2_5: { v: -3, t: "−3,0" }, p97_5: { v: -1, t: "−1,0" } } };
    const t1 = await montar(createElement(Destaque, { descricao: modelo.saidas[0]!, saida: neg }));
    expect(texto(sel(t1.raiz, `[data-campo="${SAI.intervalo}"]`))).toBe(`${SAI.intervalo} −3,0 a −1,0 km/h`);
    const fixo = { ...s, desvio: { v: 0, t: "0" } };
    const t2 = await montar(createElement(Destaque, { descricao: modelo.saidas[0]!, saida: fixo }));
    expect(texto(t2.raiz)).toBe("Velocidade no início da marca 91,0 km/h");
  });
});

describe("nenhum número refeito no front", () => {
  it("trocar o `t` na fixture muda o texto mostrado", async () => {
    const doc = comPrincipal((s) => ({
      ...s,
      central: { ...s.central, t: "T-central" },
      desvio: { ...s.desvio, t: "T-desvio" },
      minimo: { ...s.minimo, t: "T-min" },
      maximo: { ...s.maximo, t: "T-max" },
      percentis: { ...s.percentis, p2_5: { ...s.percentis.p2_5, t: "T-p2" }, p97_5: { ...s.percentis.p97_5, t: "T-p97" } },
      balanco: s.balanco.map((l) => (l.chave === "mu" ? { ...l, fracao_texto: "T-fracao" } : l)),
    }));
    const base = cenarioBase(doc)!;
    base.probabilidades = base.probabilidades.map((p) => ({ ...p, texto: "T-prob" }));
    base.viradas = base.viradas.map((v) => (v.chave === "d" ? { ...v, valor: { ...v.valor!, t: "T-virada" } } : v));
    const { raiz } = await abrir({ doc, origens: [], avisos: [] });
    const todo = texto(raiz);
    for (const t of ["T-central km/h", "T-p2–T-p97 km/h", "T-desvio km/h", "T-min", "T-max", "T-prob", "T-fracao", "T-virada m"]) expect(todo).toContain(t);
    expect(texto(sel(raiz, '[data-testid="destaque"]'))).not.toContain("91,0");
  });
});

describe("histograma", () => {
  it("50 barras, alturas pela contagem, marcas nos três percentis e no limite pela posicaoNoEixo", async () => {
    const { raiz } = await abrir();
    const s = principal(fixtures.calculo());
    const h = s.histograma!;
    const barras = [...raiz.querySelectorAll("[data-testid=histograma] rect[data-classe]")];
    expect(barras).toHaveLength(CLASSES_HISTOGRAMA);
    const maior = Math.max(...h.contagens);
    const alturas = barras.map((b) => Number(b.getAttribute("height")));
    expect(Math.max(...alturas)).toBeCloseTo(alturas[h.contagens.indexOf(maior)]!, 12);
    for (const [i, c] of h.contagens.entries()) expect(alturas[i]! / Math.max(...alturas)).toBeCloseTo(c / maior, 12);
    const x = (m: string) => Number(sel(raiz, `line[data-marca="${m}"]`).getAttribute("x1"));
    for (const m of ["p2_5", "p50", "p97_5"] as const) expect(x(m)).toBeCloseTo(posicaoNoEixo(s.percentis[m].v, h.min, h.max) * LARGURA, 9);
    expect(x("limite")).toBeCloseTo(posicaoNoEixo(90, h.min, h.max) * LARGURA, 9);
    // rótulos das marcas e do eixo, prontos
    const svg = texto(sel(raiz, "[data-testid=histograma] svg"));
    for (const r of [...Object.values(SAI.percentis), SAI.limite]) expect(svg).toContain(r);
    expect(texto(sel(raiz, "[data-testid=histograma] svg + div"))).toBe(`${s.minimo.t} ${s.maximo.t}`);
  });

  it("posicaoNoEixo: regra de três presa às bordas", () => {
    expect(posicaoNoEixo(15, 10, 20)).toBe(0.5);
    expect(posicaoNoEixo(10, 10, 20)).toBe(0);
    expect(posicaoNoEixo(20, 10, 20)).toBe(1);
    expect(posicaoNoEixo(5, 10, 20)).toBe(0);
    expect(posicaoNoEixo(500, 10, 20)).toBe(1);
    expect(posicaoNoEixo(3, 3, 3)).toBe(0);
    expect(posicaoNoEixo(Number.NaN, 0, 1)).toBe(0);
  });

  it("marca perto da borda (faixa dominada por uma uniforme): o rótulo fica inteiro dentro do desenho", async () => {
    // L1: μ uniforme 0,7–0,8 → v de 105,9 a 113,2 km/h, P2,5 a 106,1 e P97,5 a 113,0 (1,4 % e 98 % do eixo)
    const doc = comPrincipal((s) => ({
      ...s,
      histograma: { ...s.histograma!, min: 105.89, max: 113.21 },
      percentis: { ...s.percentis, p2_5: { v: 106.08, t: "106,1" }, p50: { v: 109.6, t: "109,6" }, p97_5: { v: 113.03, t: "113,0" } },
    }));
    const { raiz } = await abrir({ doc, origens: [], avisos: [] });
    for (const m of ["p2_5", "p50", "p97_5"] as const) {
      const t = sel(raiz, `text[data-rotulo="${m}"]`);
      const x = Number(t.getAttribute("x"));
      const w = SAI.percentis[m].length * LARGURA_DO_CARACTERE;
      const ancora = t.getAttribute("text-anchor");
      const [esq, dir] = ancora === "end" ? [x - w, x] : ancora === "start" ? [x, x + w] : [x - w / 2, x + w / 2];
      expect([m, esq >= 0, dir <= LARGURA]).toEqual([m, true, true]);
    }
  });

  it("sem incerteza (mín = máx) não há histograma", async () => {
    const doc = comPrincipal((s) => ({
      ...s,
      desvio: { v: 0, t: "0" },
      histograma: { min: 113.2, max: 113.2, contagens: [200_000, ...Array<number>(CLASSES_HISTOGRAMA - 1).fill(0)] },
    }));
    const { raiz } = await abrir({ doc, origens: [], avisos: [] });
    expect(raiz.querySelector('[data-testid="histograma"]')).toBeNull();
    expect(raiz.querySelector('[data-testid="destaque"]')).not.toBeNull();
  });

  it("sem limite não há linha do limite", async () => {
    const doc = fixtures.calculo();
    const { raiz } = await abrir({ doc: { ...doc, config: { ...doc.config, condicoes: [] } }, origens: [], avisos: [] });
    expect(raiz.querySelector('line[data-marca="limite"]')).toBeNull();
    expect(raiz.querySelectorAll("line[data-marca]")).toHaveLength(3);
  });
});

describe("limite", () => {
  const condicao = (valor: number) => ({ chave: CONDICAO_LIMITE, saida: "v", item: 0, operador: "maior", valor, unidade: "km_h" });

  it("grava no Enter, nunca a cada tecla; sair depois do Enter não grava de novo", async () => {
    const { raiz, acoes } = await abrir();
    const campo = entradaDe(raiz, SAI.limite) as HTMLInputElement;
    expect(campo.value).toBe("90");
    expect(campo.getAttribute("placeholder")).toBeNull();
    await digitar(campo, "100,5");
    expect(acoes.definirCondicao).not.toHaveBeenCalled();
    await tecla(campo, "Enter");
    expect(acoes.definirCondicao.mock.calls).toEqual([[WS, CONDICAO_LIMITE, condicao(100.5)]]);
    await sair(campo);
    expect(acoes.definirCondicao).toHaveBeenCalledTimes(1);
  });

  it("grava ao sair do campo", async () => {
    const { raiz, acoes } = await abrir();
    const campo = entradaDe(raiz, SAI.limite) as HTMLInputElement;
    await digitar(campo, "85");
    expect(acoes.definirCondicao).not.toHaveBeenCalled();
    await sair(campo);
    expect(acoes.definirCondicao.mock.calls).toEqual([[WS, CONDICAO_LIMITE, condicao(85)]]);
  });

  it("apagar tira a condição; texto que não é número e o mesmo valor não gravam", async () => {
    const { raiz, acoes } = await abrir();
    const campo = entradaDe(raiz, SAI.limite) as HTMLInputElement;
    await digitar(campo, "abc");
    await tecla(campo, "Enter");
    expect(campo.value).toBe("90");
    await digitar(campo, "90,0");
    await sair(campo);
    expect(acoes.definirCondicao).not.toHaveBeenCalled();
    await digitar(campo, "");
    await tecla(campo, "Enter");
    expect(acoes.definirCondicao.mock.calls).toEqual([[WS, CONDICAO_LIMITE, null]]);
  });

  it("gravação recusada volta o campo ao gravado", async () => {
    const { raiz, acoes } = await abrir();
    acoes.definirCondicao.mockRejectedValueOnce(new Error("ocupado"));
    const campo = entradaDe(raiz, SAI.limite) as HTMLInputElement;
    await digitar(campo, "70");
    await tecla(campo, "Enter");
    await esperar();
    expect(campo.value).toBe("90");
  });

  it("a condição leva a unidade e a chave da saída", () => {
    const saida = { ...fixtures.modelos()[0]!.saidas[0]!, chave: "w", unidade: "m_s" as const };
    expect(condicaoDoLimite(saida, 25)).toEqual({ chave: CONDICAO_LIMITE, saida: "w", item: 0, operador: "maior", valor: 25, unidade: "m_s" });
  });

  it("texto não confirmado não passa para outro cálculo aberto", async () => {
    const { raiz, acoes } = await abrir();
    const campo = entradaDe(raiz, SAI.limite) as HTMLInputElement;
    await digitar(campo, "120");
    // outro cálculo, com o mesmo limite gravado
    await esperar(() => useReconstrucaoStore.setState({ aberto: { ...fixtures.aberto(), doc: { ...fixtures.calculo(), id: "outro" } } }));
    const agora = entradaDe(raiz, SAI.limite) as HTMLInputElement;
    expect(agora.value).toBe("90");
    await sair(agora);
    expect(acoes.definirCondicao).not.toHaveBeenCalled();
  });

  it("probabilidade mostra o `texto`; sem condição não há probabilidade nem virada", async () => {
    const { raiz } = await abrir();
    expect(texto(sel(raiz, `[data-campo="${SAI.acimaDoLimite}"]`))).toBe(`${SAI.acimaDoLimite} 62 %`);
    desmontarTudo();
    const doc = fixtures.calculo();
    const r2 = await abrir({ doc: { ...doc, config: { ...doc.config, condicoes: [] } }, origens: [], avisos: [] });
    expect(r2.raiz.querySelector(`[data-campo="${SAI.acimaDoLimite}"]`)).toBeNull();
    expect(r2.raiz.querySelector('[data-testid="pontos-de-virada"]')).toBeNull();
    expect((entradaDe(r2.raiz, SAI.limite) as HTMLInputElement).value).toBe("");
  });
});

describe("o que mais pesa", () => {
  it("na ordem de balancoOrdenado(saída principal), com fracao_texto; sem as entradas sem incerteza", async () => {
    const { raiz } = await abrir();
    const s = principal(fixtures.calculo());
    const linhas = [...raiz.querySelectorAll("[data-testid=o-que-mais-pesa] li")];
    const esperado = balancoOrdenado(s).filter((l) => l.incerteza_padrao.v > 0);
    expect(linhas.map((l) => l.getAttribute("data-chave"))).toEqual(esperado.map((l) => l.chave));
    expect(linhas.map((l) => l.getAttribute("data-chave"))).toEqual(["mu", "v_f", "d", "theta"]);
    expect(linhas.map((l) => texto(l))).toEqual(["Atrito pneu–pavimento 55 %", "Velocidade no fim da marca 40 %", "Distância de frenagem 3 %", "Inclinação da via 2 %"]);
    // a ordem não depende da ordem que veio
    expect(linhasQuePesam([...s.balanco].reverse()).map((l) => l.chave)).toEqual(["mu", "v_f", "d", "theta"]);
  });
});

describe("ponto de virada", () => {
  it("três estados por ícone; alerta só em na_faixa; valor como veio", async () => {
    const { raiz } = await abrir();
    const linhas = [...raiz.querySelectorAll("[data-testid=pontos-de-virada] li")];
    const viradas = cenarioBase(fixtures.calculo())!.viradas;
    expect(linhas.map((l) => l.getAttribute("data-chave"))).toEqual(viradas.map((v) => v.chave));
    for (const [i, v] of viradas.entries()) {
      const icone = linhas[i]!.querySelector("svg")!;
      expect(icone.getAttribute("aria-label")).toBe(VIRADA[v.estado]);
      expect(icone.classList.contains("lucide-triangle-alert")).toBe(v.estado === "na_faixa");
    }
    expect(new Set(viradas.map((v) => v.estado))).toEqual(new Set(["na_faixa", "fora_da_faixa", "nao_vira"]));
    expect(texto(linhas[0]!)).toBe(`Distância de frenagem ${SAI.viraEm} 26,53 m`);
    expect(texto(linhas[3]!)).toBe(`Inclinação da via ${SAI.viraEm} −4,58 %`);
    expect(texto(linhas[5]!)).toBe(`Gravidade ${SAI.naoVira}`);
  });
});

describe("avisos", () => {
  const codigos = (raiz: HTMLElement) => [...raiz.querySelectorAll("[data-testid=avisos] li")].map((l) => l.getAttribute("data-codigo"));
  const comCiente = (raiz: HTMLElement) =>
    [...raiz.querySelectorAll("[data-testid=avisos] li")].filter((l) => [...l.querySelectorAll("button")].some((b) => texto(b) === SAI.ciente)).map((l) => l.getAttribute("data-codigo"));

  it("os do resultado e os de estado, com o ícone do nível; Ciente no pericial de estado chama darCiencia(aviso)", async () => {
    const aberto = fixtures.abertoComEstado();
    const { raiz, acoes } = await abrir(aberto);
    expect(codigos(raiz)).toEqual(avisosDe(aberto.doc, aberto.avisos).map((a) => a.codigo));
    for (const l of raiz.querySelectorAll("[data-testid=avisos] li")) expect(l.querySelector("svg")!.getAttribute("aria-label")).toBe(NIVEL[l.getAttribute("data-nivel") as Aviso["nivel"]]);
    expect(comCiente(raiz)).toEqual(["origem_desatualizada"]);
    await clicar(botao(sel(raiz, '[data-codigo="origem_desatualizada"]'), SAI.ciente));
    expect(acoes.darCiencia.mock.calls).toEqual([[WS, aberto.avisos[0]]]);
  });

  it("um Ciente por aviso pericial sem ciência; os já cientes têm o ícone, sem botão", async () => {
    const doc = { ...fixtures.calculo(), ciencias: [fixtures.calculo().ciencias![0]!] };
    const { raiz, acoes } = await abrir({ doc, origens: [], avisos: [] });
    expect(comCiente(raiz)).toEqual(["grandeza_repetida"]);
    const ja = sel(raiz, '[data-codigo="nao_conferida"]');
    expect(ja.querySelectorAll("svg")[1]?.getAttribute("aria-label")).toBe(SAI.ciente);
    await clicar(botao(sel(raiz, '[data-codigo="grandeza_repetida"]'), SAI.ciente));
    const aviso = doc.resultado!.avisos[1]!;
    expect(acoes.darCiencia.mock.calls).toEqual([[WS, aviso]]);
    expect(cienciaDe(aviso)).toMatchObject({ codigo: "grandeza_repetida", chave: "mu" });
  });

  it("aviso de origem mostra o título dela e não tem Ciente, mesmo pericial", async () => {
    const doc = fixtures.calculo();
    const daOrigem: Aviso = { nivel: "pericial", codigo: "sem_fonte", mensagem: mensagemDe("sem_fonte"), chave: "mu", item: 0, n: null, origem: "Arrasto depois do impacto" };
    const comOrigem = { ...doc, resultado: { ...doc.resultado!, avisos: [...doc.resultado!.avisos, daOrigem] } };
    const { raiz } = await abrir({ doc: comOrigem, origens: [], avisos: [] });
    const linha = sel(raiz, '[data-codigo="sem_fonte"]');
    expect(texto(linha)).toBe(`${mensagemDe("sem_fonte")} Atrito pneu–pavimento Arrasto depois do impacto`);
    expect(linha.querySelector("button")).toBeNull();
    expect(comCiente(raiz)).toEqual([]);
  });
});

describe("ações", () => {
  const desligado = (raiz: HTMLElement, r: string) => botao(raiz, r).disabled;

  it("relatório e conclusão só com podeEmitir (origem alterada sem Ciente, pericial pendente, ocupado)", async () => {
    const casos: [string, CalculoAberto, boolean, boolean][] = [
      ["pode", fixtures.aberto(), false, true],
      ["origem alterada sem Ciente", fixtures.abertoComEstado(), false, false],
      ["pericial pendente", { doc: { ...fixtures.calculo(), ciencias: [] }, origens: [], avisos: [] }, false, false],
      ["ocupado", fixtures.aberto(), true, false],
    ];
    for (const [nome, aberto, ocupado, pode] of casos) {
      const { raiz } = await abrir(aberto, { ocupado });
      expect([nome, desligado(raiz, ACOES.relatorio), desligado(raiz, ACOES.copiar)]).toEqual([nome, !pode, !pode]);
      expect(desligado(raiz, ACOES.memoria)).toBe(false);
      expect(desligado(raiz, ACOES.refazer)).toBe(ocupado);
      desmontarTudo();
    }
  });

  it("Copiar conclusão copia `resultado.conclusao` pelo plugin e avisa", async () => {
    const { raiz } = await abrir();
    await clicar(botao(raiz, ACOES.copiar));
    await esperar();
    expect(clip.writeText.mock.calls).toEqual([[fixtures.calculo().resultado!.conclusao]]);
    expect(useToastStore.getState().toasts.map((t) => t.message)).toEqual([ACOES.copiado]);
  });

  it("Relatório (PDF) chama a store e mostra \"Relatório gerado\" com \"Abrir pasta\" (revealExported com o relativo)", async () => {
    const { raiz, acoes } = await abrir();
    await clicar(botao(raiz, ACOES.relatorio));
    await esperar();
    expect(acoes.relatorio.mock.calls).toEqual([[WS]]);
    const [t] = useToastStore.getState().toasts;
    expect([t?.kind, t?.message, t?.acao?.rotulo]).toEqual(["success", ACOES.relatorioGerado, ACOES.abrirPasta]);
    t!.acao!.fazer();
    expect(rev.revealExported.mock.calls).toEqual([[WS, fixtures.relatorio().relativo]]);
  });

  it("relatório recusado não avisa nada (o erro fica na store)", async () => {
    const { raiz, acoes } = await abrir();
    acoes.relatorio.mockRejectedValueOnce(new Error("ciencia"));
    await clicar(botao(raiz, ACOES.relatorio));
    await esperar();
    expect(useToastStore.getState().toasts).toEqual([]);
  });

  it("Refazer chama a store e mostra as três respostas; no Diferente, as diferenças como vieram", async () => {
    const { raiz, acoes } = await abrir();
    await clicar(botao(raiz, ACOES.refazer));
    expect(acoes.refazer.mock.calls).toEqual([[WS]]);
    desmontarTudo();
    const esperado: Record<Comparacao["tipo"], string> = { igual: ACOES.igual, diferente: ACOES.diferente, nao_comparavel: ACOES.naoComparavel };
    for (const c of fixtures.comparacoes()) {
      const { raiz: r } = await abrir(fixtures.aberto(), { refeito: c });
      const bloco = sel(r, `[data-refeito="${c.tipo}"]`);
      expect(texto(bloco).startsWith(esperado[c.tipo])).toBe(true);
      if (c.tipo === "diferente")
        expect([...bloco.querySelectorAll("[data-diferenca]")].map((l) => [...l.children].filter((x) => x.getAttribute("aria-hidden") !== "true").map((x) => x.textContent))).toEqual(
          c.diferencas.map((d) => [d.campo, d.gravado, d.refeito]),
        );
      if (c.tipo === "nao_comparavel") expect(texto(bloco)).toBe(`${ACOES.naoComparavel} ${mensagemDe(c.motivo)}`);
      desmontarTudo();
    }
  });

  it("Não comparável por motor de outra versão mostra o texto do catálogo, não o código (pendência 10 do fecho)", async () => {
    const { raiz } = await abrir(fixtures.aberto(), { refeito: { tipo: "nao_comparavel", motivo: "motor" } });
    expect(texto(sel(raiz, '[data-refeito="nao_comparavel"]'))).toBe(`${ACOES.naoComparavel} Motor de outra versão`);
  });

  it("Memória de cálculo mostra a fórmula e os passos como vieram; Fechar e Esc fecham", async () => {
    const { raiz } = await abrir();
    await clicar(botao(raiz, ACOES.memoria));
    const m = sel(document.body, '[data-testid="memoria"]');
    const passos = cenarioBase(fixtures.calculo())!.memoria;
    expect(texto(m.querySelector("p"))).toBe(fixtures.modelos()[0]!.formula);
    const lis = [...m.querySelectorAll("li")];
    expect(lis).toHaveLength(passos.length);
    for (const [i, p] of passos.entries()) expect(texto(lis[i]!)).toBe(`${p.descricao} ${p.expressao} ${p.substituido} = ${p.resultado}`);
    await clicar(botao(document.body, ACOES.fechar));
    expect(document.body.querySelector('[data-testid="memoria"]')).toBeNull();
    await clicar(botao(raiz, ACOES.memoria));
    await esperar(() => {
      window.dispatchEvent(new KeyboardEvent("keydown", { key: "Escape" }));
    });
    expect(document.body.querySelector('[data-testid="memoria"]')).toBeNull();
  });
});

describe("simulação", () => {
  it("iterações e semente editáveis, gravando no Enter e ao sair, nunca a cada tecla", async () => {
    const { raiz, acoes } = await abrir();
    const n = entradaDe(raiz, SAI.iteracoes) as HTMLInputElement;
    const semente = entradaDe(raiz, SAI.semente) as HTMLInputElement;
    expect([n.value, semente.value]).toEqual(["200000", "4242424242424242"]);
    await digitar(n, "50.000");
    expect(acoes.definirIteracoes).not.toHaveBeenCalled();
    await tecla(n, "Enter");
    expect(acoes.definirIteracoes.mock.calls).toEqual([[WS, 50_000]]);
    await digitar(semente, "123");
    expect(acoes.definirSemente).not.toHaveBeenCalled();
    await sair(semente);
    expect(acoes.definirSemente.mock.calls).toEqual([[WS, 123]]);
    await digitar(semente, String(SEMENTE_MAX));
    await tecla(semente, "Enter");
    expect(acoes.definirSemente.mock.calls.at(-1)).toEqual([WS, SEMENTE_MAX]);
  });

  it("fora da faixa não grava e volta ao gravado", async () => {
    const { raiz, acoes } = await abrir();
    const n = entradaDe(raiz, SAI.iteracoes) as HTMLInputElement;
    const semente = entradaDe(raiz, SAI.semente) as HTMLInputElement;
    for (const t of ["999", String(N_MAX + 1), "abc", "1,5", ""]) {
      await digitar(n, t);
      await tecla(n, "Enter");
      expect(n.value).toBe("200000");
    }
    for (const t of [String(SEMENTE_MAX + 1), "-1", "1e3"]) {
      await digitar(semente, t);
      await sair(semente);
      expect(semente.value).toBe("4242424242424242");
    }
    expect(acoes.definirIteracoes).not.toHaveBeenCalled();
    expect(acoes.definirSemente).not.toHaveBeenCalled();
    expect([inteiroDoTexto("200.000", 1000, N_MAX), inteiroDoTexto("1000", 1000, N_MAX), inteiroDoTexto("999", 1000, N_MAX)]).toEqual([200_000, 1000, null]);
  });

  it("iterações fora do domínio aparecem só quando há", async () => {
    const r1 = await abrir();
    expect(r1.raiz.querySelector(`[data-campo="${SAI.falhas}"]`)).toBeNull();
    desmontarTudo();
    const doc = fixtures.calculo();
    const base = cenarioBase(doc)!;
    base.falhas = [
      { codigo: "entrada_fora_do_dominio", n: 1200 },
      { codigo: "arrasto_nao_positivo", n: 34 },
    ];
    // o total vem do Rust (pendência 10 do fecho): a tela mostra o texto, não soma
    base.falhas_texto = "1.234 (texto do Rust)";
    const { raiz } = await abrir({ doc, origens: [], avisos: [] });
    expect(texto(sel(raiz, `[data-campo="${SAI.falhas}"]`))).toBe(`${SAI.falhas} 1.234 (texto do Rust)`);
  });
});

describe("cálculo sem resultado", () => {
  it("incompleto não mostra resultado: só os avisos e a simulação", async () => {
    const { raiz } = await abrir({ doc: fixtures.incompleto(), origens: [], avisos: [] });
    for (const t of ["destaque", "histograma", "limite", "o-que-mais-pesa", "pontos-de-virada", "acoes"]) expect(raiz.querySelector(`[data-testid="${t}"]`), t).toBeNull();
    expect(codigosDe(raiz)).toEqual(["falta_entrada", "falta_entrada"]);
    expect(raiz.querySelector('[data-testid="simulacao"]')).not.toBeNull();
  });

  it("inválido com resultado antigo também não mostra", async () => {
    const doc = { ...fixtures.calculo(), estado: "invalido" as const };
    const { raiz } = await abrir({ doc, origens: [], avisos: [] });
    expect(raiz.querySelector('[data-testid="destaque"]')).toBeNull();
    expect(raiz.querySelector('[data-testid="acoes"]')).toBeNull();
  });

  function codigosDe(raiz: HTMLElement) {
    return [...raiz.querySelectorAll("[data-testid=avisos] li")].map((l) => l.getAttribute("data-codigo"));
  }
});

describe("texto de tela", () => {
  /** Todo texto da tela é rótulo do contrato, dado (documento, modelo) ou separador. */
  function permitidos(aberto: CalculoAberto): Set<string> {
    const s = new Set<string>(["–", "a", "→", "=", "%", "°"]);
    const juntar = (o: unknown) => {
      if (typeof o === "string") s.add(o.trim());
      else if (o && typeof o === "object") Object.values(o).forEach(juntar);
    };
    juntar(rotulos);
    juntar(aberto);
    juntar(fixtures.modelos());
    juntar(fixtures.comparacoes());
    s.add("1.234");
    return s;
  }

  it("sem frase explicativa nem texto de exemplo", async () => {
    const aberto = fixtures.abertoComEstado();
    const { raiz } = await abrir(aberto, { refeito: fixtures.comparacoes()[1]! });
    await clicar(botao(raiz, ACOES.memoria));
    const ok = permitidos(aberto);
    const fora: string[] = [];
    const andar = (n: Node) => {
      if (n.nodeType === Node.TEXT_NODE) {
        const t = (n.textContent ?? "").trim();
        if (t && !ok.has(t)) fora.push(t);
      }
      n.childNodes.forEach(andar);
    };
    andar(document.body);
    expect(fora).toEqual([]);
    expect(document.body.querySelector("[placeholder]")).toBeNull();
    expect(document.body.textContent).not.toMatch(/em breve/i);
  });
});

describe("layout em 1366×768", () => {
  it("nada mais largo que a coluna \"o que sai\"", () => {
    // 1366 − rail 232 − lista 244 − margens 2 × 26 − vão 20, em duas colunas
    const coluna = (1366 - 232 - 244 - 2 * 26 - 20) / 2;
    const css = readFileSync(join(process.cwd(), "src/modules/reconstrucao/sai/Sai.module.css"), "utf8");
    const larguras = [...css.matchAll(/(?:^|[\s;{])(?:min-)?width:\s*(\d+(?:\.\d+)?)px/g)].map((m) => Number(m[1]));
    expect(larguras.length).toBeGreaterThan(0);
    for (const l of larguras) expect(l).toBeLessThanOrEqual(coluna);
    expect(LARGURA).toBeLessThanOrEqual(coluna);
    expect(css).toMatch(/\.histograma\s*\{[^}]*width:\s*100%/);
    // a linha mais larga: rótulo + campo da semente (16 dígitos) cabe sem quebrar a coluna
    expect(css).not.toMatch(/white-space:\s*nowrap/);
  });
});

describe("letra das fórmulas", () => {
  it("a memória de cálculo não usa a letra de largura fixa do app, que desenha η igual a n", () => {
    // JetBrains Mono (a `--font-mono` do app na máquina do perito): o glifo de η (U+03B7) é o do n, sem perna;
    // "f = μ·η·cos θ" saía "f = μ·n·cos θ" na tela. A fórmula usa uma família em que as duas letras diferem.
    const css = readFileSync(join(process.cwd(), "src/modules/reconstrucao/sai/Sai.module.css"), "utf8");
    for (const sel of ["formula", "passoConta"]) {
      const regra = [...css.matchAll(new RegExp(`\\.${sel}\\s*\\{([^}]*)\\}`, "g"))].map((m) => m[1]).join("\n");
      expect([sel, /font[^;]*var\(--font-mono\)/.test(regra)]).toEqual([sel, false]);
      expect([sel, /font[^;]*var\(--formula-font\)/.test(regra)]).toEqual([sel, true]);
    }
    const familia = /--formula-font:\s*([^;]+);/.exec(css)?.[1] ?? "";
    expect(familia).not.toMatch(/JetBrains|Geist|--font-mono/);
    expect(familia).toMatch(/monospace\s*$/);
  });
});

// Fecho F0 (L7): relatório de verdade e "Abrir pasta" feitos no app real: adendos/f0/verificacao-final.md, roteiro, passo 9.
