/** Estado do modo web que a barra superior mostra (gravação, conflito, erro de servidor). */

import { create } from "zustand";

export interface Conflito {
  croqui: string;
}

export interface EstadoWeb {
  salvoEm: Date | null;
  conflito: Conflito | null;
  /** Erro que pede ação (sessão caiu, LUPA atualizado); some na próxima gravação boa. */
  erro: string | null;
}

export const useEstadoWeb = create<EstadoWeb>(() => ({ salvoEm: null, conflito: null, erro: null }));
