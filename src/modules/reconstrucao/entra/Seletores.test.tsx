// @vitest-environment happy-dom
/**
 * Seletores (contrato-f0.md, (j) T2): marca de 4 rodas com as duas medidas (só com 4 marcas), entre-eixos padrão
 * e editado no pedido; vídeo e outro cálculo pela grandeza; biblioteca sem `nao_conferida`.
 */

import { afterEach, describe, expect, it, vi } from "vitest";
import { ENTRE_EIXOS_PADRAO_M, type PedidoLeitura } from "@domain/reconstrucao";

vi.mock("@core/commands", () => ({ commands: { listCroquis: vi.fn(), readCroqui: vi.fn() } }));

import { coerceCroquiDoc, makeTrace } from "@modules/croqui/engine";
import { botao, clicar, desmontarTudo, digitar, entradaDe, montar, sair, tecla } from "@modules/edicao/inspetor/testeTela";
import type { Croqui } from "@domain/croqui";
import { ENTRA } from "../rotulos";
import { fixtures } from "../testeFixtures";
import { medidasDoCroqui, type CroquiLido } from "./leitorCroqui";
import { SeletorBiblioteca, SeletorCalculo, SeletorCroqui, SeletorVideo } from "./Seletores";

function frenagem(id: string, rodas: number, y: number) {
  const t = makeTrace("frenagem", { x: 0, y }, { x: 602, y }, 20);
  t.id = id;
  t.params.rodas = rodas;
  return t;
}

function croquis(): CroquiLido[] {
  const doc = coerceCroquiDoc({ croqui_id: "c1", occurrence_id: "o1", scale: { px_per_m: 20 }, objects: [frenagem("f4", 4, 0), frenagem("f2", 2, 100)] });
  return [{ croqui: { id: "c1", title: "Croqui do local" } as Croqui, medidas: medidasDoCroqui("c1", doc) }];
}

const radios = (raiz: HTMLElement) => [...raiz.querySelectorAll<HTMLInputElement>('input[type="radio"]')].map((r) => r.parentElement!.textContent);
const ultimo = (f: ReturnType<typeof vi.fn>) => f.mock.calls.at(-1)![0] as Extract<PedidoLeitura, { tipo: "croqui" }>;

describe("SeletorCroqui", () => {
  afterEach(desmontarTudo);

  it("marca de 2 rodas: lê pelo traçado na hora, sem oferecer o desconto", async () => {
    const onEscolher = vi.fn();
    const { raiz } = await montar(<SeletorCroqui workspacePath="/caso" croquis={croquis()} onEscolher={onEscolher} />);
    expect(raiz.textContent).toContain("Croqui do local");
    await clicar(botao(raiz, "F2 · 30,1 m"));
    expect(radios(raiz)).toEqual([]);
    expect(onEscolher).toHaveBeenCalledTimes(1);
    const p = ultimo(onEscolher);
    expect([p.tipo, p.objeto_id, p.marcas, p.medida]).toEqual(["croqui", "f2", 2, { tipo: "tracado" }]);
  });

  it("marca de 4 rodas: as duas medidas; o desconto nasce no entre-eixos padrão e, editado, deixa de ser padrão", async () => {
    const onEscolher = vi.fn();
    const { raiz } = await montar(<SeletorCroqui workspacePath="/caso" croquis={croquis()} onEscolher={onEscolher} />);
    await clicar(botao(raiz, "F1 · 30,1 m"));
    // nada se lê antes da escolha da medida
    expect(onEscolher).not.toHaveBeenCalled();
    expect(radios(raiz)).toEqual([ENTRA.medidaCroqui.tracado, ENTRA.medidaCroqui.descontado]);
    const [tracado, descontado] = [...raiz.querySelectorAll<HTMLInputElement>('input[type="radio"]')];
    await clicar(tracado!);
    expect(ultimo(onEscolher).medida).toEqual({ tipo: "tracado" });
    await clicar(descontado!);
    const p = ultimo(onEscolher);
    expect(p.medida).toEqual({ tipo: "descontado", entre_eixos_m: ENTRE_EIXOS_PADRAO_M, padrao: true });
    // o pedido leva sempre o traçado inteiro
    expect([p.pontos[0], p.pontos.at(-1), p.marcas]).toEqual([{ x: 0, y: 0 }, { x: 602, y: 0 }, 4]);
    const e = entradaDe(raiz, ENTRA.entreEixos) as HTMLInputElement;
    expect(e.value).toBe("2,6");
    await digitar(e, "2,45");
    await tecla(e, "Enter");
    await sair(e);
    expect(onEscolher).toHaveBeenCalledTimes(3);
    expect(ultimo(onEscolher).medida).toEqual({ tipo: "descontado", entre_eixos_m: 2.45, padrao: false });
    // outra marca fecha as opções da primeira
    await clicar(botao(raiz, "F2 · 30,1 m"));
    expect(radios(raiz)).toEqual([]);
  });
});

describe("Seletores de vídeo, biblioteca e outro cálculo", () => {
  afterEach(desmontarTudo);

  it("vídeo: só as medidas da grandeza da entrada", async () => {
    const onEscolher = vi.fn();
    const { raiz } = await montar(<SeletorVideo medidas={fixtures.medidas()} grandeza="comprimento" onEscolher={onEscolher} />);
    expect([...raiz.querySelectorAll("button")].map((b) => b.textContent)).toEqual(["Distância · 25/11/2026 11:0025,00 m · 24,20–25,80"]);
    await clicar(raiz.querySelector("button")!);
    expect(onEscolher).toHaveBeenCalledWith({ tipo: "video_distancia", id: "3e9d7d85-a031-4c94-bf4e-6d802b5c4f04" });
    desmontarTudo();
    const v = await montar(<SeletorVideo medidas={fixtures.medidas()} grandeza="coeficiente" onEscolher={onEscolher} />);
    expect(v.raiz.querySelectorAll("button")).toHaveLength(0);
  });

  it("biblioteca: a `nao_conferida` não aparece", async () => {
    const onEscolher = vi.fn();
    const b = fixtures.biblioteca();
    const { raiz } = await montar(<SeletorBiblioteca biblioteca={b} grandezas={["atrito_pneu_pavimento", "gravidade"]} onEscolher={onEscolher} />);
    expect(b.entradas.map((e) => e.conferencia)).toEqual(["nao_conferida", "primaria_aberta"]);
    expect([...raiz.querySelectorAll("button")].map((x) => x.textContent)).toEqual(["Fixture · gravidadeFixture, 2026"]);
    await clicar(raiz.querySelector("button")!);
    expect(onEscolher).toHaveBeenCalledWith({ tipo: "biblioteca", id: "fixture_gravidade" });
  });

  it("outro cálculo: as saídas da grandeza da entrada", async () => {
    const onEscolher = vi.fn();
    const { raiz } = await montar(<SeletorCalculo medidas={fixtures.medidas()} grandeza="velocidade" onEscolher={onEscolher} />);
    await clicar(raiz.querySelector("button")!);
    expect(onEscolher).toHaveBeenCalledWith({ tipo: "calculo", id: "1c7b5b63-8e1f-4a72-9d2c-4b6e0f3a2d02", saida: "v", item: 0 });
    desmontarTudo();
    const c = await montar(<SeletorCalculo medidas={fixtures.medidas()} grandeza="comprimento" onEscolher={onEscolher} />);
    expect(c.raiz.querySelectorAll("button")).toHaveLength(0);
  });
});
