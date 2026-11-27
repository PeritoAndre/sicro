// @vitest-environment happy-dom
/**
 * F5, T12 (contrato-f5, (j) "O que sai"): energia (A e B dados e ensaio) e ΔV, com as fixtures da F5 e um resultado
 * na forma do Rust (`resultadoF5.teste.ts`). O nome da grandeza sempre junto do número; o ΔV com as duas principais
 * (o painel do momentum, sem tabela nem direções); sem "Limite"; o aviso da rigidez sem incerteza junto do número.
 */

import { createElement } from "react";
import { afterEach, describe, expect, it, vi } from "vitest";
import type { CalculoAberto, CalculoDoc } from "@domain/reconstrucao";

const tauri = vi.hoisted(() => ({ invoke: vi.fn() }));
vi.mock("@tauri-apps/api/core", () => ({ invoke: tauri.invoke, convertFileSrc: (p: string) => p }));
vi.mock("@tauri-apps/plugin-clipboard-manager", () => ({ writeText: vi.fn() }));
vi.mock("@core/reveal", () => ({ revealExported: vi.fn() }));

import { desmontarTudo, montar } from "@modules/edicao/inspetor/testeTela";
import { cenarioBase } from "../documento";
import { MOMENTUM, NIVEL, SAI } from "../rotulos";
import { ESTADO_INICIAL, useReconstrucaoStore } from "../store/reconstrucaoStore";
import { fixtures } from "../testeFixtures";
import { PainelResultado } from "./PainelResultado";
import { deltaVCalculado, energiaCalculada, ensaioCalculado } from "./resultadoF5.teste";

const texto = (e: Element | null) => (e?.textContent ?? "").replace(/\s+/g, " ").trim();
const celulas = (e: Element) => [...e.children].map(texto).join(" ");
const EBS = "Velocidade equivalente de barreira (EBS)";
const DV = "Variação de velocidade (ΔV)";

async function abrir(doc: CalculoDoc) {
  const aberto: CalculoAberto = { doc, origens: [], avisos: [] };
  useReconstrucaoStore.setState({
    ...ESTADO_INICIAL,
    aberto,
    modelos: fixtures.modelos(),
    definirCondicao: vi.fn().mockResolvedValue(undefined),
    darCiencia: vi.fn().mockResolvedValue(undefined),
    refazer: vi.fn().mockResolvedValue(undefined),
    relatorio: vi.fn().mockResolvedValue(fixtures.relatorio()),
    definirIteracoes: vi.fn().mockResolvedValue(undefined),
    definirSemente: vi.fn().mockResolvedValue(undefined),
  });
  return (await montar(createElement(PainelResultado, { workspacePath: "/caso" }))).raiz;
}

/** O bloco do resultado: tudo antes dos avisos (os avisos não têm número). */
function blocoDoResultado(raiz: HTMLElement): Element[] {
  const painel = raiz.querySelector('[data-testid="painel-resultado"]')!;
  const r: Element[] = [];
  for (const e of painel.children) {
    if (e.matches('[data-testid="avisos"]')) break;
    if (e.tagName !== "H3") r.push(e);
  }
  return r;
}

const saida = (doc: CalculoDoc, chave: string, item = 0) => cenarioBase(doc)!.saidas.find((s) => s.chave === chave && (s.item ?? 0) === item)!;

afterEach(() => {
  desmontarTudo();
  useReconstrucaoStore.setState(ESTADO_INICIAL);
});

describe("O que sai da energia de deformação (A e B dados)", () => {
  it("destaque com o rótulo inteiro da EBS e os textos do Rust; histograma; sem Limite nem ponto de virada", async () => {
    const doc = energiaCalculada(fixtures.energia());
    const raiz = await abrir(doc);
    const d = raiz.querySelector('[data-testid="destaque"]')!;
    const ebs = saida(doc, "ebs");
    expect(d.firstElementChild!.textContent).toBe(EBS);
    expect(texto(d)).toContain(`${ebs.central.t} km/h`);
    expect(texto(d)).toContain(`${ebs.percentis.p2_5.t}–${ebs.percentis.p97_5.t} km/h`);
    expect(raiz.querySelectorAll('[data-testid="destaque"]')).toHaveLength(1);
    expect(raiz.querySelectorAll('[data-testid="histograma"] rect[data-classe]').length).toBe(50);
    expect(raiz.querySelector('[data-testid="limite"]')).toBeNull();
    expect(raiz.querySelector('[data-testid="pontos-de-virada"]')).toBeNull();
    expect(texto(raiz)).not.toContain(SAI.limite);
    // ordem: destaque, histograma, intermediárias, o que mais pesa
    expect(blocoDoResultado(raiz).map((e) => e.getAttribute("data-testid"))).toEqual(["destaque", "histograma", "intermediarias", "o-que-mais-pesa"]);
  });

  it("a energia como intermediária, com o nome na linha e os textos do Rust", async () => {
    const doc = energiaCalculada(fixtures.energia());
    const raiz = await abrir(doc);
    const linhas = [...raiz.querySelectorAll('[data-testid="intermediarias"] tbody tr')];
    expect(linhas.map((l) => l.getAttribute("data-saida"))).toEqual(["e"]);
    const e = saida(doc, "e");
    expect(celulas(linhas[0]!)).toBe(`Energia de deformação ${e.central.t} kJ ${e.percentis.p2_5.t}–${e.percentis.p97_5.t} kJ`);
    expect(texto(raiz.querySelector('[data-testid="intermediarias"] thead')).replace(/\u00a0/g, " ")).toBe(SAI.intervalo);
  });

  it("A e B de tabela: o aviso pericial fica junto do número, com o ícone e o texto do catálogo", async () => {
    const raiz = await abrir(energiaCalculada(fixtures.energia()));
    const d = raiz.querySelector('[data-testid="destaque"]')!;
    const marca = d.querySelector('[data-aviso-junto="rigidez_sem_incerteza"]')!;
    expect(marca).not.toBeNull();
    expect(marca.querySelector('[role="img"]')!.getAttribute("aria-label")).toBe(NIVEL.pericial);
    expect(texto(marca)).toBe("Rigidez sem incerteza");
    // e continua na lista de avisos, com "Ciente"
    expect(raiz.querySelector('[data-testid="avisos"] [data-codigo="rigidez_sem_incerteza"] button')).not.toBeNull();
  });

  it("nenhum número do resultado sem o nome da grandeza no mesmo cartão", async () => {
    for (const doc of [energiaCalculada(fixtures.energia()), ensaioCalculado(fixtures.energiaEnsaio()), deltaVCalculado(fixtures.deltaV())]) {
      const raiz = await abrir(doc);
      const nomes = /Velocidade equivalente de barreira \(EBS\)|Variação de velocidade \(ΔV\)|Energia de deformação|Rigidez A|Rigidez B/;
      for (const cartao of blocoDoResultado(raiz)) {
        // dentro de um par do ΔV, cada destaque é o seu cartão
        const cartoes = cartao.querySelectorAll('[data-testid="destaque"]').length > 0 ? [...cartao.querySelectorAll('[data-testid="destaque"]')] : [cartao];
        for (const c of cartoes) {
          if (c.matches('[data-testid="histograma"], [data-testid="o-que-mais-pesa"]')) continue;
          for (const linha of c.matches('[data-testid="intermediarias"]') ? [...c.querySelectorAll("tbody tr")] : [c]) {
            if (/\d/.test(texto(linha))) expect(texto(linha), doc.modelo_id).toMatch(nomes);
          }
        }
      }
      desmontarTudo();
    }
  });

  it("número trocado no documento muda o texto: nada formatado na tela", async () => {
    const doc = energiaCalculada(fixtures.energia());
    saida(doc, "ebs").central.t = "<ebs>";
    saida(doc, "e").percentis.p97_5.t = "<e97>";
    const raiz = await abrir(doc);
    expect(texto(raiz.querySelector('[data-testid="destaque"]'))).toContain("<ebs> km/h");
    expect(texto(raiz.querySelector('[data-testid="intermediarias"]'))).toContain("<e97> kJ");
  });

  it("sem o aviso (A e B informados num documento sem ele), sem marca", async () => {
    const doc = energiaCalculada(fixtures.energia(), false);
    doc.resultado!.avisos = doc.resultado!.avisos.filter((a) => a.codigo !== "rigidez_sem_incerteza");
    const raiz = await abrir(doc);
    expect(raiz.querySelector("[data-aviso-junto]")).toBeNull();
  });
});

// Verificação final da F5 (decisão do orquestrador sobre a pendência 5): o motor recusa condição nos modelos da F5
// (`config_invalida`), então nenhum documento da energia tem resultado com condição; a tela da revisão T12 que a
// mostrava saiu. Uma condição gravada por comando dá "Configuração inválida" (estado inválido, sem resultado).
describe("verificação final F5: energia sem a tela da condição gravada", () => {
  it("mesmo com condição no documento, nada de Limite, linha no histograma nem pontos de virada", async () => {
    const doc = energiaCalculada(fixtures.energia());
    doc.config.condicoes = [{ chave: "limite", saida: "ebs", item: 0, operador: "maior", valor: 30, unidade: "km_h" }];
    const base = cenarioBase(doc)!;
    base.probabilidades = [{ chave: "limite", favoraveis: 10, validas: 200000, p: 0.00005, erro_padrao: 0, texto: "<p>", erro_padrao_texto: "" }];
    base.viradas = [{ condicao: "limite", chave: "m", item: 0, unidade: "kg", estado: "fora_da_faixa", valor: { v: 900, t: "<900>" } }];
    const raiz = await abrir(doc);
    expect(raiz.querySelector('[data-testid="limite"]')).toBeNull();
    expect(raiz.querySelector('[data-testid="pontos-de-virada"]')).toBeNull();
    expect(texto(raiz)).not.toContain("<p>");
    expect(blocoDoResultado(raiz).map((e) => e.getAttribute("data-testid"))).toEqual(["destaque", "histograma", "intermediarias", "o-que-mais-pesa"]);
  });
});

describe("revisão T12: a marca no ΔV pela procedência das energias", () => {
  const comAvisos = (codigos: [string, string][]) => {
    const doc = deltaVCalculado(fixtures.deltaV(), false);
    for (const [codigo, origem] of codigos)
      doc.resultado!.avisos.push({ nivel: codigo === "rigidez_sem_incerteza" ? "pericial" : "ressalva", codigo, mensagem: codigo === "rigidez_sem_incerteza" ? "Rigidez sem incerteza" : codigo, chave: null, item: null, n: null, origem });
    return doc;
  };
  it("as duas energias pelo ensaio: sem a marca", async () => {
    const raiz = await abrir(comAvisos([["rigidez_do_ensaio", "Energia do veículo 1"], ["rigidez_do_ensaio", "Energia do veículo 2"]]));
    expect(raiz.querySelector("[data-aviso-junto]")).toBeNull();
  });
  it("uma de tabela e outra do ensaio: a marca nos dois ΔV (os dois dependem da soma das energias)", async () => {
    const raiz = await abrir(comAvisos([["rigidez_do_ensaio", "Energia do veículo 1"], ["rigidez_sem_incerteza", "Energia do veículo 2"]]));
    expect(raiz.querySelectorAll('[data-testid="principal"] [data-aviso-junto="rigidez_sem_incerteza"]')).toHaveLength(2);
  });
});

describe("O que sai da energia pelo ensaio", () => {
  it("EBS no destaque; energia, Rigidez A e Rigidez B como intermediárias, na ordem do modelo; sem a marca dos A e B dados", async () => {
    const doc = ensaioCalculado(fixtures.energiaEnsaio());
    const raiz = await abrir(doc);
    expect(raiz.querySelector('[data-testid="destaque"]')!.firstElementChild!.textContent).toBe(EBS);
    const linhas = [...raiz.querySelectorAll('[data-testid="intermediarias"] tbody tr')];
    expect(linhas.map((l) => l.querySelector("th")!.textContent)).toEqual(["Energia de deformação", "Rigidez A", "Rigidez B"]);
    const b = saida(doc, "b");
    expect(celulas(linhas[2]!)).toBe(`Rigidez B ${b.central.t} kN/m² ${b.percentis.p2_5.t}–${b.percentis.p97_5.t} kN/m²`);
    expect(texto(linhas[1]!)).toContain("kN/m");
    expect(raiz.querySelector("[data-aviso-junto]")).toBeNull();
    expect(raiz.querySelector('[data-testid="limite"]')).toBeNull();
    expect(raiz.querySelector('[data-testid="avisos"] [data-codigo="rigidez_do_ensaio"]')).not.toBeNull();
  });
});

describe("O que sai do ΔV", () => {
  it("as duas principais, cada uma com o veículo no rótulo e o seu histograma; nenhuma é \"o\" resultado", async () => {
    const doc = deltaVCalculado(fixtures.deltaV());
    const raiz = await abrir(doc);
    const pares = [...raiz.querySelectorAll('[data-testid="principal"]')];
    expect(pares).toHaveLength(2);
    for (const [i, p] of pares.entries()) {
      const s = saida(doc, "dv", i);
      const d = p.querySelector('[data-testid="destaque"]')!;
      expect(d.firstElementChild!.textContent).toBe(`${DV} · Veículo ${i + 1}`);
      expect(texto(d)).toContain(`${s.central.t} km/h`);
      expect(texto(d)).toContain(`${s.percentis.p2_5.t}–${s.percentis.p97_5.t} km/h`);
      expect(p.querySelectorAll('[data-testid="histograma"] rect[data-classe]').length).toBe(50);
    }
    // os dois no mesmo contêiner, irmãos: o mesmo peso na tela
    expect(pares[0]!.parentElement).toBe(pares[1]!.parentElement);
    expect(raiz.querySelectorAll('[data-testid="painel-resultado"] > [data-testid="destaque"]')).toHaveLength(0);
  });

  it("sem Limite, sem a tabela por veículo e sem a figura de direções; dois \"O que mais pesa\" com o rótulo", async () => {
    const raiz = await abrir(deltaVCalculado(fixtures.deltaV()));
    expect(raiz.querySelector('[data-testid="limite"]')).toBeNull();
    expect(texto(raiz)).not.toContain(MOMENTUM.porVeiculo);
    expect(raiz.querySelector(`svg[aria-label="${MOMENTUM.direcoes}"]`)).toBeNull();
    expect(raiz.querySelector('[data-testid="por-item"]')).toBeNull();
    const pesos = [...raiz.querySelectorAll('[data-testid="pesos"] [data-testid="o-que-mais-pesa"]')];
    expect(pesos.map((p) => p.querySelector("p")!.textContent)).toEqual([`${DV} · Veículo 1`, `${DV} · Veículo 2`]);
  });

  it("energias com A e B de tabela: a marca junto de cada ΔV (o aviso vem da origem)", async () => {
    const raiz = await abrir(deltaVCalculado(fixtures.deltaV()));
    const marcas = [...raiz.querySelectorAll('[data-testid="principal"] [data-testid="destaque"] [data-aviso-junto="rigidez_sem_incerteza"]')];
    expect(marcas).toHaveLength(2);
    for (const m of marcas) expect(texto(m)).toBe("Rigidez sem incerteza");
    desmontarTudo();
    const sem = await abrir(deltaVCalculado(fixtures.deltaV(), false));
    expect(sem.querySelector("[data-aviso-junto]")).toBeNull();
  });
});

// Fecho F5, a fumaça: feita na verificação final no app inteiro (broadwayd, 1366×768, temas claro e escuro), com
// capturas e medidas no relato: energia do veículo 1 pelo par da biblioteca e do 2 pelo ensaio → ΔV → "O que sai" com
// os números do motor, a marca da rigidez junto do número, PDF, Refazer = Igual, nada cortado.
