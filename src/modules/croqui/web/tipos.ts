/** Opções de `window.SicroCroqui.montar` (contrato croqui SICRO-web ⇄ LUPA v1). */

export interface InfoParaOLaudo {
  croqui: string;
  nome: string;
  pngHash: string;
  largura: number;
  altura: number;
}

export interface OpcoesDeMontagem {
  /** Prefixo das rotas (mesma origem). */
  base?: string;
  pericia: number | string;
  /** null abre a lista (ou o "novo", com `tipoNovo`). */
  croqui?: string | null;
  tipoNovo?: "transito" | "planta" | "corporal" | "odonto" | "veterinaria";
  /** Vai em X-Esquema nas gravações. */
  esquema: number;
  somenteLeitura?: boolean;
  tema?: "claro" | "escuro";
  aoVoltar?: () => void;
  aoLevarParaLaudo?: (info: InfoParaOLaudo) => void;
  figuraNoLaudo?: number | null;
}

export interface CroquiMontado {
  desmontar(): void;
}
