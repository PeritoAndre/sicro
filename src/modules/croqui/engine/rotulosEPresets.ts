/** Rótulos automáticos (V1, Rotatória 1) e presets das ferramentas de via: o editor e o conector do LUPA usam os mesmos. */

import type { SicroObject } from "./schema";
import type { ParityEixo, ParityMarcacao, ParitySuperficie } from "./road-parity/types";

/** Próximo rótulo "V1", "V2", … livre. */
export function nextVehicleLabel(objs: SicroObject[]): string {
  const taken = new Set<number>();
  for (const o of objs) {
    if (o.kind !== "vehicle" || !o.label) continue;
    const m = /^V(\d+)$/.exec(o.label);
    if (m) taken.add(Number(m[1]));
  }
  for (let i = 1; i < 100; i++) {
    if (!taken.has(i)) return `V${i}`;
  }
  return "V";
}

export function nextRoundaboutLabel(objs: SicroObject[]): string {
  const taken = new Set<number>();
  for (const o of objs) {
    if (o.kind !== "roundabout_parity" || !o.label) continue;
    const m = /^Rotatória (\d+)$/.exec(o.label);
    if (m) taken.add(Number(m[1]));
  }
  for (let i = 1; i < 100; i++) {
    if (!taken.has(i)) return `Rotatória ${i}`;
  }
  return "Rotatória";
}

/** Preset de via parity por ferramenta `road_*`; o perito refina no Inspector. */
export function roadToolToParityPreset(
  tool: string,
):
  | {
      largura_m: number;
      superficie: ParitySuperficie;
      mao_dupla: boolean;
      marcacao: ParityMarcacao;
      eixo?: ParityEixo;
      faixas?: number | null;
      acostamento_m?: number;
    }
  | null {
  switch (tool) {
    case "road_urban":
      return {
        largura_m: 10,
        superficie: "asfalto",
        mao_dupla: true,
        marcacao: "amarela",
        eixo: "amarela_trac",
      };
    case "road_avenue":
      return {
        largura_m: 14,
        superficie: "asfalto",
        mao_dupla: true,
        marcacao: "amarela",
        eixo: "amarela_dupla",
        faixas: 2,
      };
    case "road_highway":
      return {
        largura_m: 7,
        superficie: "asfalto",
        mao_dupla: true,
        marcacao: "amarela",
        eixo: "amarela_dupla",
        acostamento_m: 2.5,
      };
    case "road_dirt":
      return {
        largura_m: 5,
        superficie: "terra",
        mao_dupla: false,
        marcacao: "nenhuma",
      };
    case "road_parking":
      return {
        largura_m: 6,
        superficie: "asfalto",
        mao_dupla: false,
        marcacao: "nenhuma",
      };
    default:
      return null;
  }
}
