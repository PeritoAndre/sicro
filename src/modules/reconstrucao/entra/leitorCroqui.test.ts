/**
 * Leitor do croqui (contrato-f0.md, (j) T2 e (d) D-C): cota, vestígio e linha com o traçado inteiro, `marcas` do
 * vestígio de frenagem, croqui sem escala, corporal fora, forma da fixture `leituras-forma.json` e "Ler de novo".
 */

import { beforeEach, describe, expect, it, vi } from "vitest";
import type { Croqui } from "@domain/croqui";
import { PONTOS_CROQUI_MAX, type LeituraCroqui, type PedidoLeitura } from "@domain/reconstrucao";

const cmd = vi.hoisted(() => ({ listCroquis: vi.fn(), readCroqui: vi.fn() }));
vi.mock("@core/commands", () => ({ commands: cmd }));

import { coerceCroquiDoc, makeTrace, traceGeom, type SicroCroquiDoc } from "@modules/croqui/engine";
import { fixtures } from "../testeFixtures";
import { croquisComMedidas, medidasDoCroqui, releituraDoCroqui } from "./leitorCroqui";

const ESCALA = 20;

function frenagem(id: string, p0: { x: number; y: number }, p1: { x: number; y: number }, rodas: number | null, bend = 0) {
  const t = makeTrace("frenagem", p0, p1, ESCALA);
  t.id = id;
  t.bend = bend;
  if (rodas != null) t.params.rodas = rodas;
  else delete t.params.rodas;
  return t;
}

function croqui(objetos: unknown[], escala: number | null = ESCALA, id = "c1"): SicroCroquiDoc {
  return coerceCroquiDoc({ croqui_id: id, occurrence_id: "o1", title: "Croqui do local", scale: escala == null ? null : { px_per_m: escala }, objects: objetos });
}

const cota = { id: "m1", layer_id: "layer_objects", kind: "measurement", p1: { x: 0, y: 0 }, p2: { x: 300, y: 400 } };
const linha = { id: "l1", layer_id: "layer_objects", kind: "line", subtype: "freehand", points: [0, 0, 100, 0, 100, 100], stroke_width: 2, label: "Rastro" };
const veiculo = { id: "v1", layer_id: "layer_objects", kind: "vehicle", x: 0, y: 0, width: 80, height: 40, rotation: 0 };

function todos(): unknown[] {
  const f4 = frenagem("obj-frenagem-1", { x: 100, y: 200 }, { x: 702, y: 200 }, 4);
  const curva = frenagem("f-curva", { x: 0, y: 0 }, { x: 400, y: 0 }, 2, 30);
  const oculta = { ...frenagem("f-oculta", { x: 0, y: 50 }, { x: 200, y: 50 }, 1), visible: false };
  const derrapagem = { ...makeTrace("derrapagem", { x: 0, y: 100 }, { x: 300, y: 100 }, ESCALA), id: "d1" };
  const fluido = { ...makeTrace("fluido", { x: 0, y: 0 }, { x: 50, y: 0 }, ESCALA), id: "fl1" };
  const colisao = { ...makeTrace("colisao", { x: 0, y: 0 }, { x: 50, y: 0 }, ESCALA), id: "pc1" };
  return [cota, f4, curva, oculta, derrapagem, fluido, colisao, linha, veiculo];
}

const comprimento = (ps: readonly { x: number; y: number }[]) => ps.slice(1).reduce((s, p, i) => s + Math.hypot(p.x - ps[i]!.x, p.y - ps[i]!.y), 0);

describe("medidasDoCroqui", () => {
  const doc = croqui(todos());
  const medidas = medidasDoCroqui("c1", doc);
  const de = (id: string) => medidas.find((m) => m.leitura.objeto_id === id)!;

  it("oferece cota, vestígio (frenagem, derrapagem; oculto também) e linha; fluido, colisão e veículo ficam fora", () => {
    expect(medidas.map((m) => [m.leitura.objeto_id, m.leitura.objeto_tipo])).toEqual([
      ["m1", "cota"],
      ["obj-frenagem-1", "vestigio"],
      ["f-curva", "vestigio"],
      ["f-oculta", "vestigio"],
      ["d1", "vestigio"],
      ["l1", "linha"],
    ]);
    for (const m of medidas) {
      expect(m.leitura.croqui_id).toBe("c1");
      expect(m.leitura.px_por_m).toBe(ESCALA);
      expect(m.leitura.medida).toEqual({ tipo: "tracado" });
    }
  });

  it("cota: os dois pontos; linha: os vértices", () => {
    expect(de("m1").leitura.pontos).toEqual([{ x: 0, y: 0 }, { x: 300, y: 400 }]);
    expect(de("l1").leitura.pontos).toEqual([{ x: 0, y: 0 }, { x: 100, y: 0 }, { x: 100, y: 100 }]);
  });

  it("vestígio: os pontos de traceGeom, o traçado inteiro, sem encurtar (nem com 4 marcas)", () => {
    const f4 = de("obj-frenagem-1").leitura;
    expect(f4.pontos).toEqual(traceGeom({ x: 100, y: 200 }, { x: 702, y: 200 }, 0).pts.map((p) => ({ x: p.x, y: p.y })));
    expect(f4.pontos[0]).toEqual({ x: 100, y: 200 });
    expect(f4.pontos.at(-1)).toEqual({ x: 702, y: 200 });
    // 602 px a 20 px/m = 30,1 m: o desconto do entre-eixos é do Rust, nunca da geometria
    expect(comprimento(f4.pontos) / ESCALA).toBeCloseTo(30.1, 9);
    const curva = de("f-curva").leitura;
    expect(curva.pontos).toEqual(traceGeom({ x: 0, y: 0 }, { x: 400, y: 0 }, 30).pts.map((p) => ({ x: p.x, y: p.y })));
    expect(comprimento(curva.pontos)).toBeGreaterThan(400);
  });

  it("marcas = rodas do vestígio de frenagem (1, 2, 4); nulo fora da frenagem", () => {
    expect(["f-oculta", "f-curva", "obj-frenagem-1"].map((id) => de(id).leitura.marcas)).toEqual([1, 2, 4]);
    expect(["m1", "d1", "l1"].map((id) => de(id).leitura.marcas)).toEqual([null, null, null]);
    // frenagem sem o parâmetro: o padrão do vestígio (2)
    expect(medidasDoCroqui("c1", croqui([frenagem("f", { x: 0, y: 0 }, { x: 100, y: 0 }, null)]))[0]!.leitura.marcas).toBe(2);
  });

  it("rodas fora de 1, 2 e 4 dão marcas nulas; objeto malformado fica fora sem tirar o croqui", () => {
    const tres = frenagem("f3", { x: 0, y: 0 }, { x: 100, y: 0 }, 3);
    const zero = frenagem("f0", { x: 0, y: 10 }, { x: 100, y: 10 }, 0);
    const quebrada = { ...cota, id: "sem-ponta", p2: undefined };
    const ms = medidasDoCroqui("c1", croqui([tres, zero, quebrada, cota]));
    expect(ms.map((m) => [m.leitura.objeto_id, m.leitura.marcas])).toEqual([
      ["f3", null],
      ["f0", null],
      ["m1", null],
    ]);
  });

  it("rótulo do objeto, ou a sigla com a ordem; resumo com o comprimento do croqui em pt-BR", () => {
    expect(medidas.map((m) => m.resumo)).toEqual(["Cota 1 · 25,0 m", "F1 · 30,1 m", expect.stringMatching(/^F2 · 2\d,\d m$/), "F3 · 10,0 m", expect.stringMatching(/^D1 · 1\d,\d m$/), "Rastro · 10,0 m"]);
    expect(medidas.map((m) => m.leitura.objeto_rotulo)).toEqual(["Cota 1", "F1", "F2", "F3", "D1", "Rastro"]);
  });

  it("croqui sem escala (ou escala inválida) não oferece nada", () => {
    expect(medidasDoCroqui("c1", croqui(todos(), null))).toEqual([]);
    expect(medidasDoCroqui("c1", { ...doc, scale: { px_per_m: 0 } })).toEqual([]);
  });

  it("geometria além do limite do Rust (2048 pontos) ou de comprimento zero fica fora", () => {
    const pontos = (n: number) => Array.from({ length: n }, (_, i) => [i, 0]).flat();
    const l = (id: string, n: number) => ({ ...linha, id, label: id, points: pontos(n) });
    const zero = { ...cota, id: "zero", p2: { x: 0, y: 0 } };
    const ids = medidasDoCroqui("c1", croqui([l("cabe", PONTOS_CROQUI_MAX), l("passa", PONTOS_CROQUI_MAX + 1), zero])).map((m) => m.leitura.objeto_id);
    expect(ids).toEqual(["cabe"]);
  });

  it("a leitura com a escolha bate com a fixture leituras-forma.json na forma", () => {
    const fx = fixtures.leituras()[0]! as Extract<PedidoLeitura, { tipo: "croqui" }>;
    const l = medidasDoCroqui(fx.croqui_id, doc).find((m) => m.leitura.objeto_id === fx.objeto_id)!.leitura;
    const pedido: PedidoLeitura = { tipo: "croqui", ...l, medida: { tipo: "descontado", entre_eixos_m: 2.6, padrao: true } };
    expect(Object.keys(pedido)).toEqual(Object.keys(fx));
    for (const k of Object.keys(fx) as (keyof typeof fx)[]) expect(typeof pedido[k]).toBe(typeof fx[k]);
    const { pontos, ...resto } = pedido as typeof fx;
    const { pontos: pontosFx, ...restoFx } = fx;
    expect(resto).toEqual(restoFx);
    expect([pontos[0], pontos.at(-1)]).toEqual(pontosFx);
    expect(Object.keys(pontos[0]!)).toEqual(Object.keys(pontosFx[0]!));
  });
});

describe("releituraDoCroqui", () => {
  const medida = { tipo: "descontado", entre_eixos_m: 2.45, padrao: false } as const;

  it("o mesmo objeto como está agora, com a medida gravada na cópia", () => {
    const movido = croqui([frenagem("obj-frenagem-1", { x: 100, y: 200 }, { x: 800, y: 200 }, 4)]);
    const l = releituraDoCroqui("c1", movido, "obj-frenagem-1", medida)!;
    expect(l.medida).toEqual(medida);
    expect(l.pontos.at(-1)).toEqual({ x: 800, y: 200 });
    expect(l.marcas).toBe(4);
    // a marca deixou de ter 4 rodas: a leitura vai assim mesmo e quem recusa é o Rust
    const duas = croqui([frenagem("obj-frenagem-1", { x: 100, y: 200 }, { x: 800, y: 200 }, 2)]);
    expect(releituraDoCroqui("c1", duas, "obj-frenagem-1", medida)).toMatchObject({ marcas: 2, medida });
  });

  it("objeto que não existe mais, ou croqui sem escala: nulo", () => {
    expect(releituraDoCroqui("c1", croqui([cota]), "obj-frenagem-1", medida)).toBeNull();
    expect(releituraDoCroqui("c1", croqui(todos(), null), "obj-frenagem-1", medida)).toBeNull();
  });
});

describe("croquisComMedidas", () => {
  const linhaDe = (id: string, kind: Croqui["kind"]): Croqui => ({
    id,
    occurrence_id: "o1",
    title: `Croqui ${id}`,
    relative_path: `Croquis/${id}.sicrocroqui`,
    status: "draft",
    schema_version: "0.3",
    last_export_relative_path: null,
    kind,
    created_at: "2026-11-25T14:00:00Z",
    updated_at: "2026-11-25T14:00:00Z",
  });

  beforeEach(() => {
    cmd.listCroquis.mockReset();
    cmd.readCroqui.mockReset();
  });

  it("só croqui viário, com escala e alguma medida; corporal e planta nem são lidos; ilegível é pulado", async () => {
    const antigo = { ...linhaDe("c6", "viario"), kind: undefined } as unknown as Croqui;
    cmd.listCroquis.mockResolvedValue([linhaDe("c1", "viario"), linhaDe("c2", "corporal"), linhaDe("c3", "planta"), linhaDe("c4", "viario"), linhaDe("c5", "viario"), antigo]);
    const docs: Record<string, unknown> = {
      c1: { croqui_id: "c1", occurrence_id: "o1", scale: { px_per_m: ESCALA }, objects: [cota] },
      c4: { croqui_id: "c4", occurrence_id: "o1", scale: null, objects: [cota] },
      c5: "não é croqui",
      c6: { croqui_id: "c6", occurrence_id: "o1", scale: { px_per_m: ESCALA }, objects: [linha] },
    };
    cmd.readCroqui.mockImplementation(async (_ws: string, id: string) => ({ croqui: linhaDe(id, "viario"), doc: docs[id] }));
    const r = await croquisComMedidas("/caso");
    expect(r.map((c) => [c.croqui.id, c.medidas.map((m) => m.leitura.objeto_id)])).toEqual([
      ["c1", ["m1"]],
      ["c6", ["l1"]],
    ]);
    expect(cmd.readCroqui.mock.calls.map((c) => c[1]).sort()).toEqual(["c1", "c4", "c5", "c6"]);
    const l: LeituraCroqui = r[0]!.medidas[0]!.leitura;
    expect(l.croqui_id).toBe("c1");
  });
});

// Fecho F0 (L7): a leitura de um croqui de verdade foi feita no app real, num caso temporário (cota, marca de 4 rodas
// pelo traçado e descontada, "Ler de novo" com o croqui alterado): adendos/f0/verificacao-final.md, roteiro, passos 3 a 5 e 12.
