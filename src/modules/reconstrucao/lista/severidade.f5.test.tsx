// @vitest-environment happy-dom
/**
 * F5, T12 (contrato-f5, (j) "Novo cálculo" e lista): a pergunta da severidade com os três modelos, pelo mouse e pelo
 * teclado; a lista agrupa os cálculos da F5 sob ela, depois das perguntas das fases anteriores, com o destaque do
 * Rust ("EBS …", "ΔV …"); documento de versão mais nova desligado.
 */

import { createElement } from "react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { ResumoCalculo } from "@domain/reconstrucao";

vi.mock("@core/commands", () => ({ commands: {} }));

import { botao, clicar, desmontarTudo, esperar, montar } from "@modules/edicao/inspetor/testeTela";
import { MODELO_DELTA_V, MODELO_ENERGIA, MODELO_ENERGIA_ENSAIO } from "../documento";
import { LISTA, PERGUNTA } from "../rotulos";
import { ESTADO_INICIAL, useReconstrucaoStore, type ReconstrucaoState } from "../store/reconstrucaoStore";
import { fixtures } from "../testeFixtures";
import { grupos, ListaCalculos } from "./ListaCalculos";

const WS = "/caso";
const original = useReconstrucaoStore.getState();
const TITULOS_F5 = ["Energia de deformação · perfil de esmagamento", "Energia de deformação · rigidez pelo ensaio de barreira", "Variação de velocidade · energia de deformação"];

/** Uma linha da F5 com o destaque como o `calculo::destaque` do Rust o escreve. */
function f5(id: string, modelo_id: string, titulo: string, destaque: string | null, extra: Partial<ResumoCalculo> = {}): ResumoCalculo {
  return { id, titulo, modelo_id, modelo_versao: 1, pergunta: "severidade", estado: "calculado", destaque, pendentes: 0, esquema: 3, legivel: true, atualizado_em: "2026-11-27T10:00:00Z", ...extra };
}
const LINHAS_F5 = [
  f5("f5000000-0000-4000-8000-000000000001", MODELO_ENERGIA, "Energia do veículo 2", "EBS 27,1 km/h · 26,2–28,0"),
  f5("f5000000-0000-4000-8000-000000000002", MODELO_ENERGIA_ENSAIO, "Energia do veículo 1", "EBS 42,8 km/h · 41,0–44,6"),
  f5("f5000000-0000-4000-8000-000000000003", MODELO_DELTA_V, "ΔV", "ΔV Veículo 1 36,2 km/h · Veículo 2 34,9 km/h"), // fecho F5 (pendência 1): o texto de `listar`
];
/** As fases anteriores (a fixture da lista) com as da F5 no meio: a ordem do Rust é a de atualização. */
const comF5 = () => {
  const r = fixtures.resumos();
  return [r[0]!, ...LINHAS_F5, ...r.slice(1)];
};

const linhas = (raiz: ParentNode) => [...raiz.querySelectorAll<HTMLButtonElement>("button[data-id]")];
const texto = (e: Element | null) => (e?.textContent ?? "").replace(/\s+/g, " ").trim();

beforeEach(() => useReconstrucaoStore.setState({ ...ESTADO_INICIAL, modelos: fixtures.modelos(), lista: comF5() }));
afterEach(() => {
  desmontarTudo();
  useReconstrucaoStore.setState(original, true);
});

describe("lista com a pergunta da severidade", () => {
  it("os três cálculos da F5 sob \"Qual foi a severidade do impacto?\", depois de \"Qual era a velocidade?\"", async () => {
    expect(grupos(comF5()).map((g) => [g.pergunta, g.linhas.map((l) => l.id)])).toEqual([
      ["velocidade", fixtures.resumos().filter((r) => r.pergunta === "velocidade").map((r) => r.id)],
      ["severidade", LINHAS_F5.map((l) => l.id)],
      [null, ["6bc0a0b8-d364-4fc7-ac71-90b35e8f7c07"]],
    ]);
    const tela = await montar(createElement(ListaCalculos, { workspacePath: WS }));
    const secoes = [...tela.raiz.querySelectorAll("section")];
    expect(secoes.map((s) => s.querySelector("h3")?.textContent ?? null)).toEqual([PERGUNTA.velocidade, PERGUNTA.severidade, null]);
    expect(linhas(secoes[1]!).map((b) => b.dataset.id)).toEqual(LINHAS_F5.map((l) => l.id));
  });

  it("o destaque do Rust na linha, com \"EBS\" e \"ΔV\" na frente do número", async () => {
    const tela = await montar(createElement(ListaCalculos, { workspacePath: WS }));
    const porId = new Map(linhas(tela.raiz).map((b) => [b.dataset.id, b]));
    for (const l of LINHAS_F5) {
      const b = porId.get(l.id)!;
      expect(b.textContent).toBe(l.titulo + l.destaque);
      expect(b.dataset.estado).toBe("calculado");
    }
    // o texto vem do resumo, tal qual
    await esperar(() => useReconstrucaoStore.setState({ lista: [{ ...LINHAS_F5[0]!, destaque: "EBS <x>" }] }));
    expect(texto(linhas(tela.raiz)[0]!.lastElementChild)).toContain("EBS <x>");
  });

  it("documento de versão mais nova (esquema acima do do programa): linha desligada, com o ícone; pergunta desconhecida no fim, sem título", async () => {
    const e = { abrir: vi.fn().mockResolvedValue(undefined) };
    useReconstrucaoStore.setState({
      ...e,
      lista: [
        f5("f5000000-0000-4000-8000-000000000009", MODELO_ENERGIA, "Energia gravada por versão mais nova", null, { esquema: 4, legivel: false }),
        f5("f5000000-0000-4000-8000-00000000000a", "outro", "Pergunta de versão mais nova", null, { pergunta: "outra", esquema: 4, legivel: false }),
      ],
    } as Partial<ReconstrucaoState>);
    const tela = await montar(createElement(ListaCalculos, { workspacePath: WS }));
    expect([...tela.raiz.querySelectorAll("section")].map((s) => s.querySelector("h3")?.textContent ?? null)).toEqual([PERGUNTA.severidade, null]);
    for (const b of linhas(tela.raiz)) {
      expect(b.disabled).toBe(true);
      expect(b.querySelector('[role="img"]')!.getAttribute("aria-label")).toBe(LISTA.estado.ilegivel);
      await clicar(b);
    }
    expect(e.abrir).not.toHaveBeenCalled();
  });

  it("só as fases anteriores: nenhum grupo da severidade", async () => {
    useReconstrucaoStore.setState({ lista: fixtures.resumos() });
    const tela = await montar(createElement(ListaCalculos, { workspacePath: WS }));
    expect([...tela.raiz.querySelectorAll("h3")].map((h) => h.textContent)).toEqual([PERGUNTA.velocidade]);
  });
});

describe("Novo cálculo com a pergunta da severidade", () => {
  it("o grupo por último, com os três modelos na ordem do registro; cada um cria o seu", async () => {
    const criar = vi.fn().mockResolvedValue(undefined);
    useReconstrucaoStore.setState({ criar } as Partial<ReconstrucaoState>);
    const tela = await montar(createElement(ListaCalculos, { workspacePath: WS }));
    for (const [i, id] of [MODELO_ENERGIA, MODELO_ENERGIA_ENSAIO, MODELO_DELTA_V].entries()) {
      await clicar(botao(tela.raiz, LISTA.novo));
      const dialogo = document.querySelector<HTMLElement>('[role="dialog"]')!;
      const secoes = [...dialogo.querySelectorAll("section")];
      expect(secoes.map((s) => s.querySelector("h3")!.textContent)).toEqual([PERGUNTA.velocidade, PERGUNTA.evitavel, PERGUNTA.severidade]);
      expect([...secoes[2]!.querySelectorAll("button")].map((b) => b.textContent)).toEqual(TITULOS_F5);
      // nenhum modelo da F5 sob as outras perguntas
      for (const s of secoes.slice(0, 2)) for (const t of TITULOS_F5) expect(texto(s)).not.toContain(t);
      await clicar(botao(secoes[2]!, TITULOS_F5[i]!));
      expect(criar.mock.calls.at(-1)).toEqual([WS, id]);
      expect(document.querySelector('[role="dialog"]')).toBeNull();
    }
  });

  it("teclado: os três são botões no ciclo do Tab; Shift+Tab do primeiro vai ao último da severidade", async () => {
    const tela = await montar(createElement(ListaCalculos, { workspacePath: WS }));
    await clicar(botao(tela.raiz, LISTA.novo));
    await esperar(() => new Promise((r) => setTimeout(r, 5)));
    const dialogo = document.querySelector<HTMLElement>('[role="dialog"]')!;
    const sev = [...[...dialogo.querySelectorAll("section")][2]!.querySelectorAll("button")];
    for (const b of sev) {
      expect(b.getAttribute("type")).toBe("button");
      expect(b.disabled).toBe(false);
      expect(b.getAttribute("tabindex")).toBeNull();
    }
    // o foco abre no primeiro modelo; Shift+Tab do "Fechar" (o primeiro focável) dá a volta ao último
    const fechar = dialogo.querySelector<HTMLButtonElement>('button[aria-label="Fechar"]')!;
    await esperar(() => fechar.focus());
    await esperar(() => {
      window.dispatchEvent(new KeyboardEvent("keydown", { key: "Tab", shiftKey: true, bubbles: true }));
    });
    expect(document.activeElement).toBe(sev[2]);
    expect(document.activeElement!.textContent).toBe(TITULOS_F5[2]);
  });
});
