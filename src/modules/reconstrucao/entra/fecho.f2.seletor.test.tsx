// @vitest-environment happy-dom
/**
 * Pendência O1 da F1 (contrato-f2, (i)): no seletor da biblioteca, a condição descreve o botão do item, a observação
 * é anunciada, e lista e observação rolam dentro do editor, com "Cancelar"/"Aplicar" fora da rolagem. Dono: P3.
 * A medida do layout (1366×768 e painel estreito) está no relato do P3.
 */

import { readFileSync } from "node:fs";
import { join } from "node:path";
import { afterEach, describe, expect, it, vi } from "vitest";
import type { Biblioteca, EntradaLida } from "@domain/reconstrucao";

const cmd = vi.hoisted(() => ({ listCroquis: vi.fn(async () => []), readCroqui: vi.fn(), reconstrucaoResumosBiblioteca: vi.fn(async () => []) }));
vi.mock("@core/commands", () => ({ commands: cmd }));

import { botao, clicar, desmontarTudo, esperar, montar } from "@modules/edicao/inspetor/testeTela";
import { ENTRA } from "../rotulos";
import { ESTADO_INICIAL, useReconstrucaoStore } from "../store/reconstrucaoStore";
import { fixtures } from "../testeFixtures";
import { EditorEntrada } from "./EditorEntrada";
import { SeletorBiblioteca } from "./Seletores";
import sel from "./Seletores.module.css";

afterEach(() => {
  desmontarTudo();
  useReconstrucaoStore.setState(ESTADO_INICIAL);
});

const LONGA = "Desvio-padrão entre os 15 eventos, não incerteza da média. ".repeat(12).trim();

function biblioteca(): Biblioteca {
  const b = fixtures.biblioteca();
  const base = { ...b.entradas[0]!, conferencia: "primaria_aberta" as const };
  const pista = { ...base, id: "pista", rotulo: "Pista", observacao: LONGA };
  const queda = { ...base, id: "queda", rotulo: "Queda", condicao: [{ chave: "pista", valor: "asfalto" }, { chave: "ensaio", valor: "queda" }], observacao: "Curta." };
  const sem = { ...base, id: "sem", rotulo: "Sem condição", condicao: [], observacao: "" };
  return { ...b, entradas: [pista, queda, sem] };
}

describe("O1: condição ligada ao botão e observação anunciada", () => {
  it("cada botão com condição a tem em aria-describedby (ids únicos); sem condição, sem o atributo; o nome do botão fica o da F0", async () => {
    const b = biblioteca();
    const { raiz } = await montar(<SeletorBiblioteca biblioteca={b} grandezas={["atrito_pneu_pavimento"]} onEscolher={vi.fn()} />);
    await esperar();
    const itens = [...raiz.querySelectorAll("li")];
    expect(itens).toHaveLength(3);
    const ids: string[] = [];
    for (const [k, li] of itens.entries()) {
      const botao = li.querySelector("button")!;
      const e = b.entradas[k]!;
      expect(botao.textContent).toBe(`${e.rotulo}${e.fonte.autores}, ${e.fonte.ano}`);
      const id = botao.getAttribute("aria-describedby");
      if (e.condicao.length === 0) {
        expect(id).toBeNull();
        expect(li.querySelector("[data-condicao]")).toBeNull();
        continue;
      }
      expect(id).toBeTruthy();
      const alvo = document.getElementById(id!);
      // a linha da condição logo abaixo do botão (a da F1), agora ligada a ele
      expect(alvo).toBe(li.children[1]);
      expect(alvo!.textContent).toBe(e.condicao.map((c) => c.valor).join("; "));
      ids.push(id!);
    }
    expect(new Set(ids).size).toBe(2);
    // duas listas na mesma tela não repetem id
    const outra = await montar(<SeletorBiblioteca biblioteca={b} grandezas={["atrito_pneu_pavimento"]} onEscolher={vi.fn()} />);
    const ids2 = [...outra.raiz.querySelectorAll("button[aria-describedby]")].map((x) => x.getAttribute("aria-describedby"));
    for (const id of ids2) expect(ids).not.toContain(id);
  });

  it("a região viva (polite) existe antes da escolha, vazia, e recebe a observação do escolhido", async () => {
    const b = biblioteca();
    const { raiz } = await montar(<SeletorBiblioteca biblioteca={b} grandezas={["atrito_pneu_pavimento"]} onEscolher={vi.fn()} />);
    await esperar();
    const vivas = raiz.querySelectorAll('[aria-live="polite"]');
    expect(vivas).toHaveLength(1);
    const viva = vivas[0]!;
    expect(viva.textContent).toBe("");
    await clicar(raiz.querySelectorAll("li button")[0] as HTMLElement);
    expect(viva.isConnected).toBe(true);
    expect(viva.querySelector("[data-observacao]")?.textContent).toBe(LONGA);
    await clicar(raiz.querySelectorAll("li button")[1] as HTMLElement);
    expect(raiz.querySelector('[aria-live="polite"]')).toBe(viva);
    expect(viva.textContent).toBe("Curta.");
    // sem observação: a região fica, vazia
    await clicar(raiz.querySelectorAll("li button")[2] as HTMLElement);
    expect(raiz.querySelector('[aria-live="polite"]')).toBe(viva);
    expect(viva.textContent).toBe("");
  });
});

describe("O1: lista e observação rolam; Cancelar e Aplicar ficam fora", () => {
  const css = readFileSync(join(process.cwd(), "src/modules/reconstrucao/entra/Seletores.module.css"), "utf8");
  const regra = (classe: string) => {
    const m = css.match(new RegExp(`\\.${classe}\\s*\\{([^}]*)\\}`));
    if (!m) throw new Error(`sem .${classe}`);
    return m[1]!.replace(/\s+/g, " ");
  };

  it("as regras: altura máxima e rolagem vertical na lista e na observação; 8 px entre itens", () => {
    for (const c of ["rolaLista", "rolaObservacao"]) {
      expect(regra(c), c).toMatch(/max-height: [^;]+;/);
      expect(regra(c), c).toContain("overflow-y: auto;");
      expect(regra(c), c).toContain("overflow-x: hidden;");
    }
    expect(regra("itensBiblioteca")).toContain("gap: 8px;");
  });

  it("no editor: a lista e a observação longa dentro das áreas que rolam; os dois botões fora delas", async () => {
    const b = biblioteca();
    const lida: EntradaLida = { unidade: "adim", distribuicao: b.entradas[0]!.distribuicao, procedencia: { tipo: "biblioteca", versao: b.versao, entrada: b.entradas[0]! } };
    useReconstrucaoStore.setState({ medidas: fixtures.medidas(), biblioteca: b, lerOrigem: async () => lida });
    const mu = fixtures.modelos()[0]!.entradas.find((e) => e.chave === "mu")!;
    const { raiz } = await montar(<EditorEntrada workspacePath="/caso" descricao={mu} atual={null} onAplicar={vi.fn()} onCancelar={vi.fn()} />);
    await esperar();
    await clicar(botao(raiz, `Pista${b.entradas[0]!.fonte.autores}, ${b.entradas[0]!.fonte.ano}`));
    await esperar();
    const lista = raiz.querySelector('[data-rolagem="lista"]')!;
    expect(lista.classList.contains(sel.rolaLista!)).toBe(true);
    expect(lista.querySelector("ul")!.classList.contains(sel.itensBiblioteca!)).toBe(true);
    const obs = raiz.querySelector("[data-observacao]") as HTMLElement;
    expect(obs.textContent).toBe(LONGA);
    expect(obs.classList.contains(sel.rolaObservacao!)).toBe(true);
    // focável: a observação longa rola pelo teclado
    expect(obs.tabIndex).toBe(0);
    for (const rotulo of [ENTRA.cancelar, ENTRA.aplicar]) {
      const x = botao(raiz, rotulo);
      expect(x.closest("[data-rolagem]"), rotulo).toBeNull();
      expect(x.closest(`.${sel.rolaLista}`), rotulo).toBeNull();
      // revisão do P3: o rodapé dos dois (último filho do editor) é o da regra que gruda no fim da coluna
      expect(x.parentElement!.matches(`.${sel.blocoBiblioteca} ~ :last-child`), rotulo).toBe(true);
    }
  });

  it("revisão do P3: rodapé fixo (sticky no fim da coluna) e o painel recorta sem virar área de rolagem", () => {
    const m = css.replace(/\/\*[\s\S]*?\*\//g, "").match(/\.blocoBiblioteca\s*~\s*:last-child\s*\{([^}]*)\}/);
    expect(m).not.toBeNull();
    const d = m![1]!.replace(/\s+/g, " ");
    expect(d).toContain("position: sticky;");
    expect(d).toContain("bottom: 0;");
    expect(d).toMatch(/background: [^;]+;/);
    // com overflow: hidden o painel viraria a área de rolagem do sticky e o rodapé não grudaria
    const entra = readFileSync(join(process.cwd(), "src/modules/reconstrucao/entra/Entra.module.css"), "utf8").replace(/\/\*[\s\S]*?\*\//g, "");
    expect(entra.match(/\.painel\s*\{([^}]*)\}/)![1]).toMatch(/overflow: clip;/);
  });
});
