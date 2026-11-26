import { describe, expect, it } from "vitest";
import type { TabelaQuadros } from "@domain/edicao";
import type { VideoStoryboardFrame } from "@domain/video";
import { estimarQuadro, instanteDoQuadro, instanteDoRegistro, instanteVizinho, quadroDoRegistro, quadroExibido, quadroNaTela, quadroNoInstante, quadroPeloNumero, tempoDoPlayerConfiavel, tempoEstimado, textoDoNumero } from "./quadroReal";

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
    // "ir para": o meio do quadro (no pts exato o WebKit às vezes mostra o anterior)
    expect(instanteDoQuadro(tab, 502, 44)).toBeCloseTo(s(5070), 12);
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
    expect(instanteDoQuadro(null, 61, 30)).toBeCloseTo(2 + 1 / 60, 12);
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

/** 30 q/s em 1/15360 (MP4 do x264). */
const cfr = (n = 300): TabelaQuadros => ({ tb: { num: 1, den: 15360 }, pts0: 0, passos: Array(n - 1).fill(512), passo_mediano: 512, chaves: [0], vfr: false, origem: "decodificador" });

describe("quadro na tela do player (currentTime do WebKitGTK)", () => {
  it("em ns, sem folga: o passo de 1/30 s para 1 ns antes do pts e a tela mostra o anterior (medido no WebKitGTK 2.52)", () => {
    const tab = cfr();
    const n = (t: number) => quadroNaTela(tab, t)!.numero;
    expect([n(0.099999999), n(0.1), n(0.133333332), n(0.133333333), n(-1), n(1e6)]).toEqual([3, 4, 4, 5, 1, 300]);
    expect(quadroNaTela(tab, Number.NaN)).toBeNull();
    expect(quadroNoInstante(tab, 0.099999999, 30)!.numero).toBe(3);
  });
  it("a menos de 1 ms da borda de dois quadros, ≈ (no pts exato o MKV mostra o anterior); no 1º pts e no meio, exato", () => {
    const tab = cfr();
    const e = (t: number) => quadroNoInstante(tab, t, 30)!.exato;
    expect([e(0), e(1 / 60), e(0.1), e(0.1 + 0.0009), e(0.1 - 0.0009), e(0.1 + 0.0011), e(0.1 - 0.0011), e(299 / 30 + 0.0005)]).toEqual([true, true, false, false, false, true, true, false]);
    expect(quadroNoInstante(tab, 0.1 - 0.0009, 30)!.numero).toBe(3);
  });
  it("base grossa (AVI 1/25): 0,6 quadro depois do pts ainda é o mesmo; pts fora do ns (1001/30000) pelo chão", () => {
    const avi: TabelaQuadros = { tb: { num: 1, den: 25 }, pts0: 0, passos: Array(99).fill(1), passo_mediano: 1, chaves: [0], vfr: false, origem: "decodificador" };
    expect([quadroNaTela(avi, 2.024)!.numero, quadroExibido(avi, 2.024)!.numero]).toEqual([51, 52]);
    const ntsc: TabelaQuadros = { tb: { num: 1, den: 30000 }, pts0: 0, passos: Array(99).fill(1001), passo_mediano: 1001, chaves: [0], vfr: false, origem: "decodificador" };
    expect([quadroNaTela(ntsc, 0.033366666)!.numero, quadroNaTela(ntsc, 0.033366665)!.numero]).toEqual([2, 1]);
  });
  it("3 h a 1/90000 começando em 3601 s: sem perder precisão", () => {
    const longo: TabelaQuadros = { tb: { num: 1, den: 90000 }, pts0: 324_090_000, passos: Array(323_999).fill(3000), passo_mediano: 3000, chaves: [0], vfr: false, origem: "decodificador" };
    const t = (324_090_000 + 300_000 * 3000) / 90000;
    expect([quadroNaTela(longo, t)!.numero, quadroNaTela(longo, t - 1e-6)!.numero]).toEqual([300_001, 300_000]);
  });
  it("passo pelo meio do vizinho, a partir do que está na tela; preso às pontas; sem tabela, pela taxa", () => {
    const tab = cfr();
    const meio = (n: number) => (n - 1) / 30 + 1 / 60;
    expect(instanteVizinho(tab, 0.099999999, 1, 30)).toBeCloseTo(meio(4), 9);
    expect(instanteVizinho(tab, 0.099999999, -1, 30)).toBeCloseTo(meio(2), 9);
    expect(instanteVizinho(tab, meio(4), 1, 30)).toBeCloseTo(meio(5), 9);
    expect([quadroNaTela(tab, instanteVizinho(tab, 0, -1, 30)!)!.numero, quadroNaTela(tab, instanteVizinho(tab, 100, 1, 30)!)!.numero]).toEqual([1, 300]);
    // ida e volta pelos passos: cada passo anda um quadro na tela
    let t = 0;
    for (let k = 2; k <= 300; k++) {
      t = instanteVizinho(tab, t, 1, 30)!;
      expect(quadroNaTela(tab, t)!.numero).toBe(k);
    }
    expect(instanteVizinho(null, 0.099999999, 1, 30)).toBeCloseTo(4 / 30 + 1 / 60, 9);
    expect(instanteVizinho(null, 1, 1, null)).toBeNull();
  });
  it("MPEG-TS/PS: o tempo do player não é o pts", () => {
    const p = (nome: string) => JSON.stringify({ format: { format_name: nome } });
    expect([tempoDoPlayerConfiavel(p("mpegts")), tempoDoPlayerConfiavel(p("mpeg"))]).toEqual([false, false]);
    expect([tempoDoPlayerConfiavel(p("mov,mp4,m4a,3gp,3g2,mj2")), tempoDoPlayerConfiavel(p("matroska,webm")), tempoDoPlayerConfiavel(null), tempoDoPlayerConfiavel("x")]).toEqual([true, true, true, true]);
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
  it("a tela, no instante pedido, mostrava outro quadro (passo que parou 1 ns antes do pts): o número do PNG, com ≈", () => {
    const antigo = { ...base, requested_timestamp_s: s(5040) - 1e-9, actual_timestamp_s: s(5040) };
    expect(quadroDoRegistro(antigo, vfr(), 44)).toEqual({ numero: 502, pts: 5040, pts_s: s(5040), exato: false });
    expect(quadroDoRegistro({ ...antigo, actual_timestamp_s: null }, vfr(), 44)).toMatchObject({ numero: 501, exato: true });
    expect(instanteDoRegistro(antigo, vfr())).toBeCloseTo(s(5070), 12);
    expect(instanteDoRegistro(antigo, null)).toBe(s(5040));
  });
  it("sem número gravado (realce): continua sem", () => {
    expect(quadroDoRegistro({ ...base, observed_frame_index: null }, vfr(), 30)).toBeNull();
  });
});
