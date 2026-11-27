// @vitest-environment happy-dom
/**
 * Fecho da F1 (pendencias-do-fecho.md): o menu "Acrescentar trecho" que fecha com clique fora e ao perder o foco (item 7).
 */

import { afterEach, describe, expect, it, vi } from "vitest";
import type { CalculoDoc, DescricaoModelo } from "@domain/reconstrucao";

const cmd = vi.hoisted(() => ({ reconstrucaoResumosBiblioteca: vi.fn(async () => []) }));
vi.mock("@core/commands", () => ({ commands: cmd }));

import { botao, clicar, desmontarTudo, esperar, montar } from "@modules/edicao/inspetor/testeTela";
import { modeloDe } from "../documento";
import { TRECHOS } from "../rotulos";
import { ESTADO_INICIAL, useReconstrucaoStore } from "../store/reconstrucaoStore";
import { fixtures } from "../testeFixtures";
import { BlocoGrupo } from "./BlocoGrupo";

afterEach(() => {
  desmontarTudo();
  useReconstrucaoStore.setState(ESTADO_INICIAL);
});

describe("item 7: o menu \"Acrescentar trecho\" fecha com clique fora e ao perder o foco", () => {
  function montarBloco() {
    const doc: CalculoDoc = fixtures.trechos();
    const modelo: DescricaoModelo = modeloDe(fixtures.modelos(), doc)!;
    const grupo = modelo.grupos!.find((g) => g.chave === "trecho")!;
    useReconstrucaoStore.setState({ definirItens: vi.fn(async () => {}) });
    return montar(
      <div>
        <button type="button">fora</button>
        <BlocoGrupo workspacePath="/caso" modelo={modelo} doc={doc} grupo={grupo} linha={() => null} onMudar={vi.fn()} />
      </div>,
    );
  }

  it("clique fora fecha; clique no próprio botão alterna; clique num item do menu não fecha antes de escolher", async () => {
    const { raiz } = await montarBloco();
    const menu = () => raiz.querySelector('[role="menu"]');
    const mais = botao(raiz, TRECHOS.acrescentar);
    await clicar(mais);
    expect(menu()).not.toBeNull();
    // pressionar dentro do menu não fecha
    await esperar(() => {
      menu()!.querySelector("button")!.dispatchEvent(new PointerEvent("pointerdown", { bubbles: true }));
    });
    expect(menu()).not.toBeNull();
    await esperar(() => {
      document.body.dispatchEvent(new PointerEvent("pointerdown", { bubbles: true }));
    });
    expect([menu(), mais.getAttribute("aria-expanded")]).toEqual([null, "false"]);
    await clicar(mais);
    expect(menu()).not.toBeNull();
    await clicar(mais);
    expect(menu()).toBeNull();
  });

  it("o foco que sai do menu para fora do bloco fecha; dentro (do botão para o item) não", async () => {
    const { raiz } = await montarBloco();
    const menu = () => raiz.querySelector('[role="menu"]');
    await clicar(botao(raiz, TRECHOS.acrescentar));
    // o foco já foi do botão para o primeiro item: o menu ficou
    expect(document.activeElement?.getAttribute("role")).toBe("menuitem");
    expect(menu()).not.toBeNull();
    await esperar(() => botao(raiz, "fora").focus());
    expect(menu()).toBeNull();
  });
});
