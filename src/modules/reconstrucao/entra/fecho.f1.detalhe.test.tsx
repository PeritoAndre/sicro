// @vitest-environment happy-dom
/**
 * Fecho da F1 (pendencias-do-fecho.md): o rótulo longo da entrada de biblioteca inteiro no `title` (item 6).
 */

import { afterEach, describe, expect, it, vi } from "vitest";
import type { EntradaVinculada } from "@domain/reconstrucao";

const cmd = vi.hoisted(() => ({ reconstrucaoResumosBiblioteca: vi.fn(async () => []) }));
vi.mock("@core/commands", () => ({ commands: cmd }));

import { desmontarTudo, montar } from "@modules/edicao/inspetor/testeTela";
import { modeloDe } from "../documento";
import { ESTADO_INICIAL, useReconstrucaoStore } from "../store/reconstrucaoStore";
import { fixtures } from "../testeFixtures";
import { LinhaEntrada } from "./LinhaEntrada";

afterEach(() => {
  desmontarTudo();
  useReconstrucaoStore.setState(ESTADO_INICIAL);
});

describe("item 6: rótulo longo da entrada de biblioteca", () => {
  it("o `.detalhe` leva o texto inteiro no `title` (o rótulo do B2 com 404 px sai com reticências)", async () => {
    const doc = fixtures.trechos();
    const modelo = modeloDe(fixtures.modelos(), doc)!;
    const fa = doc.entradas.find((e) => e.chave === "fa")!;
    const rotulo = "Motocicleta deitada · asfalto de pista · esportiva com protetor";
    const entrada: EntradaVinculada = fa.procedencia.tipo === "biblioteca" ? { ...fa, procedencia: { ...fa.procedencia, entrada: { ...fa.procedencia.entrada, rotulo } } } : fa;
    const { raiz } = await montar(
      <LinhaEntrada descricao={modelo.entradas.find((d) => d.chave === "fa")!} entrada={entrada} resumo={null} origem={null} onEditar={vi.fn()} onLerDeNovo={vi.fn()} item={1} />,
    );
    const det = raiz.querySelector<HTMLElement>("[data-dado][title]");
    expect([det?.textContent, det?.getAttribute("title")]).toEqual([rotulo, rotulo]);
  });
});
