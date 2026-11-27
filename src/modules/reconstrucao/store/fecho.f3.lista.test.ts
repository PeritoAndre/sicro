/**
 * F3, pendência P-2 da F2 (contrato-f3, (m)): a origem volta ao estado de antes (ou muda) por fora, com o perito no
 * módulo. Ao abrir o cálculo, se as pendências que chegam (`CalculoAberto.avisos` e o resultado) diferem das da
 * linha da lista, a lista recarrega; iguais, nenhum comando a mais. Comandos de mentira (`vi.mock`).
 */

import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { CalculoAberto, EstadoOrigem, ResumoCalculo } from "@domain/reconstrucao";

const cmd = vi.hoisted(() => ({
  reconstrucaoAbrir: vi.fn(),
  reconstrucaoMedidas: vi.fn(),
  reconstrucaoListar: vi.fn(),
}));
vi.mock("@core/commands", () => ({ commands: cmd }));

import { estadoDaLinha } from "../lista/ListaCalculos";
import { situacaoDaOrigem } from "../documento";
import { ORIGEM } from "../rotulos";
import { fixtures } from "../testeFixtures";
import { ESTADO_INICIAL, useReconstrucaoStore } from "./reconstrucaoStore";

const WS = "/caso";
const st = () => useReconstrucaoStore.getState();
const ID = fixtures.calculo().id;

/** A lista do caso com a linha do cálculo contando `pendentes`. */
const lista = (pendentes: number): ResumoCalculo[] => fixtures.resumos().map((r) => (r.id === ID ? { ...r, pendentes } : r));
const linha = () => st().lista.find((r) => r.id === ID)!;

/** O croqui restaurado por fora: a origem do `d` volta a conferir e o aviso de estado some. */
const restaurado = (): CalculoAberto => {
  const a = fixtures.aberto();
  const origens: EstadoOrigem[] = a.origens.map((o) => ({ ...o, situacao: "atual" }));
  return { ...a, origens, avisos: [] };
};

beforeEach(() => {
  for (const f of Object.values(cmd)) f.mockReset();
  cmd.reconstrucaoMedidas.mockResolvedValue(fixtures.medidas());
  useReconstrucaoStore.setState({ ...ESTADO_INICIAL, modelos: fixtures.modelos() });
});
afterEach(() => useReconstrucaoStore.setState(ESTADO_INICIAL));

describe("P-2: a lista acompanha o estado das origens ao abrir", () => {
  it("origem restaurada por fora: a linha sai de 'pendente' e o 'd' fica 'Origem conferida', sem sair do módulo", async () => {
    useReconstrucaoStore.setState({ lista: lista(1) });
    expect(estadoDaLinha(linha())).toBe("pendente");
    cmd.reconstrucaoAbrir.mockResolvedValue(restaurado());
    cmd.reconstrucaoListar.mockResolvedValue(lista(0));
    await st().abrir(WS, ID);
    expect(cmd.reconstrucaoListar.mock.calls).toEqual([[WS]]);
    expect(estadoDaLinha(linha())).toBe("calculado");
    expect(ORIGEM[situacaoDaOrigem(st().aberto!.origens, "d")!]).toBe("Origem conferida");
  });

  it("origem alterada por fora: a linha passa a 'pendente'", async () => {
    useReconstrucaoStore.setState({ lista: lista(0) });
    cmd.reconstrucaoAbrir.mockResolvedValue(fixtures.abertoComEstado());
    cmd.reconstrucaoListar.mockResolvedValue(lista(1));
    await st().abrir(WS, ID);
    expect(cmd.reconstrucaoListar).toHaveBeenCalledTimes(1);
    expect(estadoDaLinha(linha())).toBe("pendente");
  });

  it("nada mudou: nenhum comando além de abrir e medidas", async () => {
    for (const [n, aberto] of [
      [0, fixtures.aberto()],
      [1, fixtures.abertoComEstado()],
    ] as const) {
      useReconstrucaoStore.setState({ lista: lista(n) });
      await (cmd.reconstrucaoAbrir.mockResolvedValue(aberto), st().abrir(WS, ID));
    }
    expect(cmd.reconstrucaoAbrir).toHaveBeenCalledTimes(2);
    expect(cmd.reconstrucaoListar).not.toHaveBeenCalled();
  });

  it("aviso do resultado sem ciência conta como na linha (as ciências do documento valem)", async () => {
    const a = fixtures.aberto();
    a.doc = { ...a.doc, ciencias: [] };
    useReconstrucaoStore.setState({ lista: lista(2) });
    cmd.reconstrucaoAbrir.mockResolvedValue(a);
    await st().abrir(WS, ID);
    expect(cmd.reconstrucaoListar).not.toHaveBeenCalled();
  });

  it("cálculo que não está na lista (lista ainda vazia) não recarrega", async () => {
    cmd.reconstrucaoAbrir.mockResolvedValue(fixtures.abertoComEstado());
    await st().abrir(WS, ID);
    expect(cmd.reconstrucaoListar).not.toHaveBeenCalled();
  });
});
