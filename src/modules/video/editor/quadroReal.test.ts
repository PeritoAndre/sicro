import { describe, expect, it } from "vitest";
import type { TabelaQuadros } from "@domain/edicao";
import type { VideoStoryboardFrame } from "@domain/video";
import { estimarQuadro, instanteDoQuadro, quadroDoRegistro, quadroExibido, quadroNoInstante, quadroPeloNumero, tempoEstimado, textoDoNumero } from "./quadroReal";

/** 501 quadros a 60 q/s em 1/600, depois passos de 4/60 e 6/60 s (o mesmo desenho do teste do Rust). */
function vfr(origem: TabelaQuadros["origem"] = "decodificador"): TabelaQuadros {
  const passos: number[] = Array.from({ length: 500 }, () => 10);
  for (let k = 0; k < 164; k++) passos.push(k % 2 === 0 ? 40 : 60);
  return { tb: { num: 1, den: 600 }, pts0: 0, passos, passo_mediano: 10, chaves: [0], vfr: true, origem };
}
const pts = (tab: TabelaQuadros, n: number) => quadroPeloNumero(tab, n)?.pts as number;
const s = (ticks: number) => ticks / 600;

describe("número real do quadro", () => {
  it("tempo → quadro nas bordas: antes do 1º, no pts, entre dois, meio tick, depois do último", () => {
    const tab = vfr();
    expect(quadroExibido(tab, -3)).toEqual({ numero: 1, pts: 0, pts_s: 0, exato: true });
    for (const n of [1, 2, 500, 501, 502, 503, 601, 664]) {
      const [a, b] = [pts(tab, n), pts(tab, n + 1)];
      expect(quadroExibido(tab, s(a))).toEqual({ numero: n, pts: a, pts_s: s(a), exato: true });
      expect(quadroExibido(tab, s((a + b) / 2))?.numero).toBe(n);
      expect(quadroExibido(tab, s(b - 0.6))?.numero).toBe(n);
      expect(quadroExibido(tab, s(b - 0.4))?.numero).toBe(n + 1);
    }
    expect(quadroExibido(tab, 1e6)?.numero).toBe(665);
    expect(quadroExibido(tab, Number.NaN)).toBeNull();
  });

  it("quadro → pts: bordas e ida e volta em todos", () => {
    const tab = vfr();
    expect([quadroPeloNumero(tab, 0), quadroPeloNumero(tab, 666), quadroPeloNumero(tab, 1.5)]).toEqual([null, null, null]);
    expect([pts(tab, 1), pts(tab, 501), pts(tab, 502), pts(tab, 665)]).toEqual([0, 5000, 5040, 13200]);
    for (let n = 1; n <= 665; n++) expect(quadroExibido(tab, quadroPeloNumero(tab, n)!.pts_s)?.numero).toBe(n);
    expect(instanteDoQuadro(tab, 502, 44)).toBe(s(5040));
    expect(instanteDoQuadro(tab, 666, 44)).toBeNull();
  });

  it("tabela de pacotes: o mesmo número, marcado ≈", () => {
    const q = quadroExibido(vfr("pacotes"), s(5040))!;
    expect([q.numero, q.exato, textoDoNumero(q)]).toEqual([502, false, "≈ 502"]);
    expect(textoDoNumero(quadroExibido(vfr(), s(5040))!)).toBe("502");
  });

  it("sem tabela: estimativa pela taxa a partir do 1º quadro, marcada ≈", () => {
    expect(estimarQuadro(0, 30)).toBe(1);
    expect(estimarQuadro(1 / 30, 30)).toBe(2);
    expect(estimarQuadro(0.049, 30)).toBe(2);
    expect(estimarQuadro(10.5, 30, 10)).toBe(16);
    expect(estimarQuadro(-1, 30)).toBe(1);
    expect([estimarQuadro(1, null), estimarQuadro(1, 0)]).toEqual([null, null]);
    for (let n = 1; n < 500; n++) expect(estimarQuadro(tempoEstimado(n, 29.97, 3.2)!, 29.97, 3.2)).toBe(n);
    expect(quadroNoInstante(null, 2, 30)).toEqual({ numero: 61, pts: null, pts_s: 2, exato: false });
    expect(quadroNoInstante(null, 2, null)).toBeNull();
    expect(instanteDoQuadro(null, 61, 30)).toBe(2);
  });

  it("taxa constante: o número novo é o antigo round(t × fps) + 1 na primeira metade do quadro e igual na segunda", () => {
    const tab: TabelaQuadros = { tb: { num: 1, den: 15360 }, pts0: 0, passos: Array(899).fill(512), passo_mediano: 512, chaves: [0], vfr: false, origem: "decodificador" };
    for (let j = 0; j < 899; j++) {
      for (const [f, soma] of [[0, 1], [0.25, 1], [0.75, 0]] as const) {
        const t = (j + f) / 30;
        expect(quadroExibido(tab, t)!.numero - Math.round(t * 30)).toBe(soma);
      }
    }
  });
});

describe("quadro de um registro do storyboard", () => {
  const base: VideoStoryboardFrame = {
    id: "f", occurrence_id: "o", media_hash: "h", event_id: null, export_id: null, title: "", caption: "", notes: "",
    requested_timestamp_s: s(5045), actual_timestamp_s: s(5040), delta_s: -s(5), observed_frame_index: 369, estimated_total_frames: 665,
    frame_index_is_estimated: true, pts: null, time_base: "1/600", output_path: "", sidecar_json_path: null, reviewed: false, created_at: "", updated_at: "",
  };
  it("antigo (estimativa gravada): a tabela do decodificador dá o real; sem ela, ≈ refeito do tempo", () => {
    expect(quadroDoRegistro(base, vfr(), 44)).toEqual({ numero: 502, pts: 5040, pts_s: s(5040), exato: true });
    expect(quadroDoRegistro(base, vfr("pacotes"), 44)).toMatchObject({ numero: 502, exato: false });
    expect(quadroDoRegistro(base, null, 30)).toEqual({ numero: estimarQuadro(s(5040), 30), pts: null, pts_s: s(5040), exato: false });
  });
  it("novo (número real gravado): vale sem a tabela", () => {
    const novo = { ...base, observed_frame_index: 502, frame_index_is_estimated: false, pts: 5040 };
    expect(quadroDoRegistro(novo, null, 30)).toEqual({ numero: 502, pts: 5040, pts_s: s(5040), exato: true });
    expect(quadroDoRegistro(novo, vfr("pacotes"), 30)).toMatchObject({ numero: 502, exato: true });
  });
  it("sem número gravado (realce): continua sem", () => {
    expect(quadroDoRegistro({ ...base, observed_frame_index: null }, vfr(), 30)).toBeNull();
  });
});
