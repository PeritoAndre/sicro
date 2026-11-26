// @vitest-environment happy-dom
/**
 * "O que sai" na F1 (T5): contrato-f1.md (i) e (k) T5, e as pendências D9 e D10 de (h). Tela montada sobre a store
 * (ações de mentira) e as fixtures de forma; nenhum comando sai daqui e nada toca a área de transferência (o plugin
 * e `navigator.clipboard` são de mentira).
 */

import { createHash } from "node:crypto";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { createElement } from "react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { Aviso, CalculoAberto, CalculoDoc, ResultadoSaida } from "@domain/reconstrucao";

const tauri = vi.hoisted(() => ({ invoke: vi.fn() }));
vi.mock("@tauri-apps/api/core", () => ({ invoke: tauri.invoke, convertFileSrc: (p: string) => p }));
const clip = vi.hoisted(() => ({ writeText: vi.fn() }));
vi.mock("@tauri-apps/plugin-clipboard-manager", () => ({ writeText: clip.writeText }));
vi.mock("@core/reveal", () => ({ revealExported: vi.fn() }));

import { useToastStore } from "@components/toast/toastStore";
import { botao, clicar, desmontarTudo, entradaDe, esperar, montar } from "@modules/edicao/inspetor/testeTela";
import { cenarioBase, rotuloDaEntrada, rotuloDaSaida } from "../documento";
import * as rotulos from "../rotulos";
import { ACOES, mensagemDe, SAI } from "../rotulos";
import { ESTADO_INICIAL, useReconstrucaoStore } from "../store/reconstrucaoStore";
import { fixtures } from "../testeFixtures";
import { PainelResultado } from "./PainelResultado";
import { saidasPorItem } from "./PorTrecho";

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

async function abrir(aberto: CalculoAberto = fixtures.abertoTrechos(), extra: Partial<ReturnType<typeof useReconstrucaoStore.getState>> = {}) {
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
const modeloTrechos = () => fixtures.modelos().find((m) => m.id === "velocidade_trechos")!;

/** O documento de trechos com as saídas `v_t` trocadas. */
function comTrechos(vt: (base: ResultadoSaida) => ResultadoSaida[], doc = fixtures.trechos()): CalculoDoc {
  const base = cenarioBase(doc)!;
  const molde = base.saidas.find((s) => s.chave === "v_t")!;
  const saidas = [...base.saidas.filter((s) => s.chave !== "v_t"), ...vt(molde)];
  return { ...doc, resultado: { ...doc.resultado!, cenarios: [{ ...base, saidas }] } };
}

/** Uma saída `v_t` por trecho, com textos marcados ("C3", "A3", "B3") para provar que vêm do documento. */
const seis = (molde: ResultadoSaida) =>
  [5, 4, 3, 2, 1, 0].map((item) => ({
    ...molde,
    item,
    central: { v: 100 - item, t: `C${item}` },
    percentis: { ...molde.percentis, p2_5: { v: 90 - item, t: `A${item}` }, p97_5: { v: 110 - item, t: `B${item}` } },
  }));

beforeEach(() => {
  tauri.invoke.mockReset().mockRejectedValue(new Error("nenhum comando direto"));
  clip.writeText.mockReset().mockResolvedValue(undefined);
  useToastStore.getState().clear();
});

afterEach(() => {
  desmontarTudo();
  useReconstrucaoStore.setState(ESTADO_INICIAL);
  expect(tauri.invoke).not.toHaveBeenCalled();
  vi.restoreAllMocks();
});

describe("cálculo da F0: a tela fica igual", () => {
  // SHA-256 do HTML montado pelo código de `de5dd72` (antes do T5), com os mesmos casos; gerado por um teste
  // temporário naquele código e refeito pela revisão (T5-revisao.md), que gravou o HTML em `f0-tela/`.
  const BASE: Record<string, string> = {
    calculo: "a44e2b06d62c0b07d9206bddc878ea74ab5ab19530224326b2fa7ad9a8e015be",
    "calculo:memoria": "b0767b91a3446643aec78403e6aaf61b80094ce328fce29944b41d92894bdcd1",
    comEstado: "5142b6ffa6dd5fac168dd89bf4320043e18e5b4c8274b85d93539c19bc597a50",
    gravadoF0: "e23407545782f875790aaebf50363ab77e03525d988ec909bd6dd86e1e31eace",
    "gravadoF0:memoria": "31d60b53b7996b986e783dc60887dcfb7b04f8f0fab543ce8af18a8cd1395b0c",
    incompleto: "1b5ff007aabdb3720476bb2fe1dc25d8976e9607aa3b7468f66484f9fa97b402",
  };
  const sha = (s: string) => createHash("sha256").update(s).digest("hex");

  it("mesmo HTML, byte a byte, nos cálculos de trecho único (forma, origem alterada, gravado pela F0, incompleto)", async () => {
    const casos: [string, CalculoAberto, boolean][] = [
      ["calculo", fixtures.aberto(), true],
      ["comEstado", fixtures.abertoComEstado(), false],
      ["gravadoF0", { doc: fixtures.gravadoF0(), origens: [], avisos: [] }, true],
      ["incompleto", { doc: fixtures.incompleto(), origens: [], avisos: [] }, false],
    ];
    // o HTML de `de5dd72` está em `f0-tela/` (o hash prova a origem); a comparação é por linha, para o erro mostrar
    // o que mudou (ícone de outra versão do lucide, nome de classe do vitest) em vez de só um hash diferente
    const linhas = (h: string) => h.replace(/></g, ">\n<").split("\n");
    const gravado = (nome: string) => readFileSync(join(process.cwd(), "src/modules/reconstrucao/sai/f0-tela", `${nome.replace(":", ".")}.html`), "utf8");
    const visto: Record<string, string> = {};
    for (const [nome, aberto, memoria] of casos) {
      const { raiz } = await abrir(aberto, { refeito: nome === "calculo" ? fixtures.comparacoes()[0]! : null });
      visto[nome] = raiz.innerHTML;
      if (memoria) {
        await clicar(botao(raiz, ACOES.memoria));
        visto[`${nome}:memoria`] = sel(document.body, '[data-testid="memoria"]').outerHTML;
      }
      desmontarTudo();
    }
    expect(Object.keys(visto).sort()).toEqual(Object.keys(BASE).sort());
    for (const [nome, h] of Object.entries(visto)) {
      expect([nome, sha(gravado(nome))]).toEqual([nome, BASE[nome]]);
      expect(linhas(h)).toEqual(linhas(gravado(nome)));
    }
  });

  it("sem saída de grupo não há linha por trecho", async () => {
    const { raiz } = await abrir(fixtures.aberto());
    expect(raiz.querySelector('[data-testid="por-item"]')).toBeNull();
  });
});

describe("velocidade no início de cada trecho", () => {
  // célula a célula (numa tabela não há espaço entre as células)
  const linhas = (raiz: HTMLElement) =>
    [...raiz.querySelectorAll('[data-testid="por-item"] tbody tr')].map((l) => [...l.children].map((c) => texto(c)).filter(Boolean).join(" "));

  it("uma linha por trecho com o valor central e o intervalo como vieram, sob o rótulo da saída", async () => {
    const { raiz } = await abrir();
    const cartao = sel(raiz, '[data-testid="por-item"]');
    expect(texto(cartao.querySelector("h4"))).toBe("Velocidade no início do trecho");
    expect(texto(cartao.querySelector("thead"))).toBe(SAI.intervalo);
    expect(linhas(raiz)).toEqual(["Trecho 1 72,4 km/h 0,682–0,777 km/h", "Trecho 2 40,6 km/h 0,682–0,777 km/h"]);
    // o destaque continua o da saída principal
    expect(texto(sel(raiz, '[data-testid="destaque"]')).startsWith("Velocidade no início do primeiro trecho 72,4 km/h")).toBe(true);
  });

  it("seis trechos: seis linhas na ordem dos trechos (não na que veio), textos do documento", async () => {
    const { raiz } = await abrir({ doc: comTrechos(seis), origens: [], avisos: [] });
    expect(linhas(raiz)).toEqual([0, 1, 2, 3, 4, 5].map((i) => `Trecho ${i + 1} C${i} km/h A${i}–B${i} km/h`));
    expect([...raiz.querySelectorAll('[data-testid="por-item"] tbody tr')].map((l) => l.getAttribute("data-item"))).toEqual(["0", "1", "2", "3", "4", "5"]);
  });

  it("fica depois do destaque, do histograma e do limite: não os empurra", async () => {
    const { raiz } = await abrir({ doc: comTrechos(seis), origens: [], avisos: [] });
    const ordem = [...sel(raiz, '[data-testid="painel-resultado"]').children].map((c) => c.getAttribute("data-testid")).filter(Boolean);
    expect(ordem.slice(0, 5)).toEqual(["destaque", "histograma", "limite", "por-item", "o-que-mais-pesa"]);
  });

  it("um trecho só: sem a lista (é o número do destaque)", async () => {
    const { raiz } = await abrir({ doc: comTrechos((m) => [{ ...m, item: 0 }]), origens: [], avisos: [] });
    expect(raiz.querySelector('[data-testid="por-item"]')).toBeNull();
    expect(raiz.querySelector('[data-testid="destaque"]')).not.toBeNull();
  });

  it("sem incerteza: só o valor, sem a coluna do intervalo", async () => {
    const fixo = (m: ResultadoSaida) => [0, 1].map((item) => ({ ...m, item, desvio: { v: 0, t: "0" }, central: { v: 1, t: `F${item}` } }));
    const { raiz } = await abrir({ doc: comTrechos(fixo), origens: [], avisos: [] });
    expect(raiz.querySelector('[data-testid="por-item"] thead')).toBeNull();
    expect(linhas(raiz)).toEqual(["Trecho 1 F0 km/h", "Trecho 2 F1 km/h"]);
  });

  it("intervalo com negativo usa \" a \" (formato::faixa_curta)", async () => {
    const neg = (m: ResultadoSaida) =>
      [0, 1].map((item) => ({ ...m, item, percentis: { ...m.percentis, p2_5: { v: -1, t: "−1,0" }, p97_5: { v: 2, t: "2,0" } } }));
    const { raiz } = await abrir({ doc: comTrechos(neg), origens: [], avisos: [] });
    expect(linhas(raiz)[0]).toBe("Trecho 1 72,4 km/h −1,0 a 2,0 km/h");
  });

  it("saidasPorItem: só saídas de grupo com dois itens ou mais; sem cenário, nada", () => {
    const m = modeloTrechos();
    expect(saidasPorItem(m, cenarioBase(fixtures.trechos())).map((s) => [s.descricao.chave, s.linhas.map((l) => l.item)])).toEqual([["v_t", [0, 1]]]);
    expect(saidasPorItem(m, null)).toEqual([]);
    expect(saidasPorItem(fixtures.modelos()[0]!, cenarioBase(fixtures.calculo()))).toEqual([]);
  });

  it("seis trechos cabem na coluna de 1366×768 sem rolar na horizontal (medida pela letra)", () => {
    // Coluna "o que sai" a 1366 (o mesmo cálculo do teste de layout da F0): 409 px; menos o cartão (2 × 16 de
    // preenchimento, 2 × 1 de borda). Linha mais larga com 6 trechos e velocidade de 3 algarismos:
    // "Trecho 6" (letra da interface, ≤ 0,6 em) + "100,4 km/h" + "100,4–112,3 km/h" (mono 12,5 px: 0,6 em), com os
    // dois vãos de 10 px. A unidade é 13 px (≤ 0,6 em).
    const coluna = (1366 - 232 - 244 - 2 * 26 - 20) / 2;
    const util = coluna - 2 * 16 - 2;
    const em = (chars: number, px: number) => chars * 0.6 * px;
    const linha = em("Trecho 6".length, 12.5) + 10 + em("100,4".length, 12.5) + em(" km/h".length, 13) + 10 + em("100,4–112,3".length, 12.5) + em(" km/h".length, 13);
    expect(linha).toBeLessThan(util);
    // a tabela ocupa a coluna e as células quebram (o cabeçalho do intervalo, mais largo que a coluna dele, quebra
    // em vez de alargar); sem largura fixa nem nowrap: o teste de layout da F0 lê o mesmo arquivo
    const css = readFileSync(join(process.cwd(), "src/modules/reconstrucao/sai/Sai.module.css"), "utf8");
    expect(css).toMatch(/\.porItem\s*\{[^}]*width:\s*100%/);
    expect(css).toMatch(/\.porItem th,\s*\.porItem td\s*\{[^}]*overflow-wrap:\s*anywhere/);
  });
});

describe("rótulos de entrada com o trecho", () => {
  it("o que mais pesa: rótulo com o trecho, na ordem do balanço", async () => {
    const { raiz } = await abrir();
    const l = [...raiz.querySelectorAll("[data-testid=o-que-mais-pesa] li")].map((x) => texto(x));
    expect(l).toEqual([
      "Fator de arrasto · Trecho 2 78 %",
      "Atrito pneu–pavimento · Trecho 1 18 %",
      "Inclinação da via · Trecho 2 2 %",
      "Distância · Trecho 1 1 %",
      "Distância · Trecho 2 1 %",
    ]);
  });

  it("ponto de virada: rótulo com o trecho", async () => {
    const { raiz } = await abrir();
    const l = [...raiz.querySelectorAll("[data-testid=pontos-de-virada] li")].map((x) => texto(x));
    expect(l).toEqual([`Atrito pneu–pavimento · Trecho 1 ${SAI.viraEm} 0,52`, `Fator de arrasto · Trecho 2 ${SAI.viraEm} 0,21`]);
  });

  it("avisos: a entrada citada com o trecho; Ciente leva o aviso com o item", async () => {
    const doc = fixtures.trechos();
    const comum: Aviso = { nivel: "ressalva", codigo: "coeficiente_comum", mensagem: mensagemDe("coeficiente_comum"), chave: "mu", item: 2, n: null, origem: null };
    const pericial: Aviso = { nivel: "pericial", codigo: "sem_fonte", mensagem: mensagemDe("sem_fonte"), chave: "fa", item: 1, n: null, origem: null };
    const avisos = [...doc.resultado!.avisos, comum, pericial];
    const { raiz, acoes } = await abrir({ doc: { ...doc, resultado: { ...doc.resultado!, avisos } }, origens: [], avisos: [] });
    expect(texto(sel(raiz, '[data-codigo="arrasto_curto"]'))).toBe("Trecho de arrasto curto Distância · Trecho 2");
    expect(texto(sel(raiz, '[data-codigo="coeficiente_comum"]'))).toBe("Mesmo coeficiente em mais de um trecho Atrito pneu–pavimento · Trecho 3");
    expect(texto(sel(raiz, '[data-codigo="sem_fonte"]'))).toBe(`${mensagemDe("sem_fonte")} Fator de arrasto · Trecho 2 ${SAI.ciente}`);
    // aviso sem entrada continua sem rótulo
    expect(texto(sel(raiz, '[data-codigo="repouso_no_fim_dos_trechos"]'))).toBe("Velocidade nula admitida no fim do último trecho");
    await clicar(botao(sel(raiz, '[data-codigo="sem_fonte"]'), SAI.ciente));
    expect(acoes.darCiencia.mock.calls).toEqual([[WS, pericial]]);
  });

  it("os rótulos são os de documento.rotuloDaEntrada (\"<rótulo> · Trecho k\")", () => {
    const m = modeloTrechos();
    expect([rotuloDaEntrada(m, "fa", 1), rotuloDaEntrada(m, "v_f", 0), rotuloDaSaida(m, "v_t", 1)]).toEqual([
      "Fator de arrasto · Trecho 2",
      "Velocidade no fim do último trecho",
      "Velocidade no início do trecho · Trecho 2",
    ]);
  });
});

describe("memória de cálculo com trechos", () => {
  it("os passos como vieram, um por linha: f e v de cada trecho em linha própria", async () => {
    const { raiz } = await abrir();
    await clicar(botao(raiz, ACOES.memoria));
    const m = sel(document.body, '[data-testid="memoria"]');
    expect(texto(m.querySelector("p"))).toBe(modeloTrechos().formula);
    const passos = cenarioBase(fixtures.trechos())!.memoria;
    const lis = [...m.querySelectorAll("li")];
    expect(lis.map((l) => texto(l))).toEqual(passos.map((p) => `${p.descricao} ${p.expressao} ${p.substituido} = ${p.resultado}`));
    for (const k of [1, 2]) {
      expect(lis.filter((l) => texto(l.querySelector("span")) === `Fator de arrasto efetivo · Trecho ${k}`)).toHaveLength(1);
      expect(lis.filter((l) => texto(l.querySelector("span")) === `Velocidade no início do trecho · Trecho ${k}`)).toHaveLength(1);
    }
  });
});

describe("D9: Copiar conclusão que falha", () => {
  const icone = (raiz: HTMLElement) => botao(raiz, ACOES.copiar).querySelector(`[aria-label="${ACOES.naoCopiado}"]`);

  it("plugin e navegador recusam: toast de erro \"Conclusão não copiada\" e ícone no botão até a próxima tentativa", async () => {
    clip.writeText.mockRejectedValue(new Error("sem área de transferência"));
    const nav = vi.spyOn(navigator.clipboard, "writeText").mockRejectedValue(new Error("negado"));
    const { raiz } = await abrir(fixtures.aberto());
    expect(icone(raiz)).toBeNull();
    await clicar(botao(raiz, ACOES.copiar));
    await esperar();
    const conclusao = fixtures.calculo().resultado!.conclusao;
    expect(clip.writeText.mock.calls).toEqual([[conclusao]]);
    expect(nav.mock.calls).toEqual([[conclusao]]);
    expect(useToastStore.getState().toasts.map((t) => [t.kind, t.message])).toEqual([["error", ACOES.naoCopiado]]);
    expect(icone(raiz)).not.toBeNull();
    expect(icone(raiz)!.getAttribute("role")).toBe("img");
    // a próxima tentativa (que dá certo) tira o ícone
    clip.writeText.mockReset().mockResolvedValue(undefined);
    useToastStore.getState().clear();
    await clicar(botao(raiz, ACOES.copiar));
    await esperar();
    expect(icone(raiz)).toBeNull();
    expect(useToastStore.getState().toasts.map((t) => [t.kind, t.message])).toEqual([["success", ACOES.copiado]]);
  });

  it("o ícone não passa para outro cálculo aberto", async () => {
    clip.writeText.mockRejectedValue(new Error("x"));
    vi.spyOn(navigator.clipboard, "writeText").mockRejectedValue(new Error("x"));
    const { raiz } = await abrir(fixtures.aberto());
    await clicar(botao(raiz, ACOES.copiar));
    await esperar();
    expect(icone(raiz)).not.toBeNull();
    await esperar(() => useReconstrucaoStore.setState({ aberto: { ...fixtures.aberto(), doc: { ...fixtures.calculo(), id: "outro" } } }));
    expect(icone(raiz)).toBeNull();
  });

  it("o plugin recusa e o navegador copia: sem erro", async () => {
    clip.writeText.mockRejectedValue(new Error("x"));
    const nav = vi.spyOn(navigator.clipboard, "writeText").mockResolvedValue(undefined);
    const { raiz } = await abrir(fixtures.aberto());
    await clicar(botao(raiz, ACOES.copiar));
    await esperar();
    expect(nav).toHaveBeenCalledTimes(1);
    expect(useToastStore.getState().toasts.map((t) => t.message)).toEqual([ACOES.copiado]);
    expect(icone(raiz)).toBeNull();
  });
});

describe("D10: simulação travada enquanto calcula", () => {
  it("iterações e semente desligadas com ocupado; ligadas sem", async () => {
    for (const ocupado of [true, false]) {
      const { raiz } = await abrir(fixtures.aberto(), { ocupado });
      expect([ocupado, (entradaDe(raiz, SAI.iteracoes) as HTMLInputElement).disabled, (entradaDe(raiz, SAI.semente) as HTMLInputElement).disabled]).toEqual([
        ocupado,
        ocupado,
        ocupado,
      ]);
      desmontarTudo();
    }
  });

  it("vale também sem resultado (cálculo incompleto)", async () => {
    const { raiz } = await abrir({ doc: fixtures.incompleto(), origens: [], avisos: [] }, { ocupado: true });
    expect((entradaDe(raiz, SAI.iteracoes) as HTMLInputElement).disabled).toBe(true);
    expect((entradaDe(raiz, SAI.semente) as HTMLInputElement).disabled).toBe(true);
  });
});

describe("texto de tela com trechos", () => {
  it("só rótulos, dados e os rótulos com o trecho; sem texto de exemplo", async () => {
    const aberto: CalculoAberto = { doc: comTrechos(seis), origens: [], avisos: [] };
    const { raiz } = await abrir(aberto, { refeito: fixtures.comparacoes()[0]! });
    await clicar(botao(raiz, ACOES.memoria));
    const m = modeloTrechos();
    const ok = new Set<string>(["–", "a", "→", "=", "%", "°"]);
    const juntar = (o: unknown) => {
      if (typeof o === "string") ok.add(o.trim());
      else if (o && typeof o === "object") Object.values(o).forEach(juntar);
    };
    juntar(rotulos);
    juntar(aberto);
    juntar(fixtures.modelos());
    for (let i = 0; i < 6; i++) {
      ok.add(`Trecho ${i + 1}`);
      for (const d of m.entradas) ok.add(rotuloDaEntrada(m, d.chave, i));
    }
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
  });
});
