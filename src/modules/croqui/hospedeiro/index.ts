/** Injeção do hospedeiro: o SICRO usa o do Tauri (padrão); o bundle web troca pelo dele ao montar. */

import { hospedeiroTauri } from "./tauri";
import type { CroquiHospedeiro } from "./tipos";

export type * from "./tipos";

let atual: CroquiHospedeiro = hospedeiroTauri;

export function hospedeiro(): CroquiHospedeiro {
  return atual;
}

export function definirHospedeiro(h: CroquiHospedeiro | null): void {
  atual = h ?? hospedeiroTauri;
}
