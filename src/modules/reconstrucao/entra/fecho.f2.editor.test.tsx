// @vitest-environment happy-dom
/**
 * Fecho da F2 (pendências, item 3; resíduo R1 do P3): com a linha no pé da coluna, o editor abria fora da vista.
 * Ao abrir, ele rola para dentro dela (`scrollIntoView({ block: "nearest" })`, sem animação), uma vez, quando o
 * editor de verdade aparece (depois da espera pelos croquis); o HTML não muda.
 */

import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

const cmd = vi.hoisted(() => ({ listCroquis: vi.fn(), readCroqui: vi.fn() }));
vi.mock("@core/commands", () => ({ commands: cmd }));

import { desmontarTudo, esperar, montar } from "@modules/edicao/inspetor/testeTela";
import { ESTADO_INICIAL, useReconstrucaoStore } from "../store/reconstrucaoStore";
import { fixtures } from "../testeFixtures";
import { EditorEntrada } from "./EditorEntrada";

const rolar = vi.fn();
const original = Element.prototype.scrollIntoView;

beforeEach(() => {
  rolar.mockReset();
  Element.prototype.scrollIntoView = rolar;
  cmd.listCroquis.mockResolvedValue([]);
  useReconstrucaoStore.setState({ medidas: fixtures.medidas(), biblioteca: fixtures.biblioteca() });
});

afterEach(() => {
  desmontarTudo();
  Element.prototype.scrollIntoView = original;
  useReconstrucaoStore.setState(ESTADO_INICIAL);
});

describe("editor de entrada abre dentro da vista", () => {
  it("rola o editor uma vez, com block nearest e sem animação, depois de carregar", async () => {
    const modelo = fixtures.modelos()[0]!;
    const desc = modelo.entradas.find((e) => e.chave === "d")!;
    const { raiz } = await montar(<EditorEntrada workspacePath="/caso" descricao={desc} atual={null} onAplicar={vi.fn()} onCancelar={vi.fn()} />);
    await esperar();
    expect(rolar).toHaveBeenCalledTimes(1);
    expect(rolar).toHaveBeenCalledWith({ block: "nearest" });
    const alvo = rolar.mock.contexts[0] as HTMLElement;
    expect(alvo.querySelector('[role="group"]')).not.toBeNull();
    expect(raiz.contains(alvo)).toBe(true);
  });
});
