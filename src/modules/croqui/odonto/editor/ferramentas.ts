/** Pincéis do odontograma: o que cada um aplica, atalho e ícone. */

import {
  ArrowDownToLine,
  Bolt,
  CircleCheck,
  CircleDashed,
  CircleDot,
  CircleHelp,
  Crown,
  GitCommitVertical,
  Link2,
  MousePointer2,
  Paintbrush,
  Smile,
  X,
  Zap,
  type LucideIcon,
} from "lucide-react";
import type { EstadoDente } from "../modelo";
import { COR, COR_RESTAURACAO, corProtese } from "../desenho/cores";

export type Pincel = "selecionar" | "higido" | "restauracao" | "carie" | EstadoDente;

export interface Ferramenta {
  id: Pincel;
  rotulo: string;
  /** Nome completo, na dica. */
  nome: string;
  tecla: string;
  icone: LucideIcon;
  cor?: string;
}

export const FERRAMENTAS: (Ferramenta | "sep")[] = [
  { id: "selecionar", rotulo: "Selecionar", nome: "Selecionar", tecla: "V", icone: MousePointer2 },
  "sep",
  { id: "higido", rotulo: "Hígido", nome: "Hígido (limpa o dente)", tecla: "H", icone: CircleCheck, cor: "#16a34a" },
  { id: "ausente_am", rotulo: "Ausente AM", nome: "Ausente ante mortem", tecla: "A", icone: X, cor: COR.ausente },
  { id: "ausente_pm", rotulo: "Ausente PM", nome: "Ausente post mortem", tecla: "P", icone: CircleDashed, cor: COR.ausente },
  { id: "nao_irrompido", rotulo: "Não irromp.", nome: "Não irrompido", tecla: "N", icone: ArrowDownToLine, cor: COR.naoIrrompido },
  { id: "sem_informacao", rotulo: "Sem info.", nome: "Sem informação", tecla: "S", icone: CircleHelp, cor: "#64748b" },
  "sep",
  { id: "restauracao", rotulo: "Restauração", nome: "Restauração (na face)", tecla: "R", icone: Paintbrush, cor: COR_RESTAURACAO.resina },
  { id: "carie", rotulo: "Cárie", nome: "Cárie (na face)", tecla: "C", icone: CircleDot, cor: COR.carie },
  "sep",
  { id: "coroa", rotulo: "Coroa", nome: "Coroa protética", tecla: "K", icone: Crown, cor: corProtese(undefined).borda },
  { id: "pontico", rotulo: "Pôntico", nome: "Pôntico", tecla: "O", icone: Link2, cor: corProtese(undefined).borda },
  { id: "implante", rotulo: "Implante", nome: "Implante", tecla: "I", icone: Bolt, cor: COR.implanteEscuro },
  { id: "endodontia", rotulo: "Endodontia", nome: "Tratamento endodôntico", tecla: "E", icone: GitCommitVertical, cor: COR.canal },
  { id: "fratura", rotulo: "Fratura", nome: "Fratura", tecla: "F", icone: Zap, cor: COR.fratura },
  { id: "protese_removivel", rotulo: "Prót. remov.", nome: "Prótese removível", tecla: "D", icone: Smile, cor: COR.proteseBaseBorda },
];

export const POR_TECLA = new Map(
  FERRAMENTAS.filter((f): f is Ferramenta => f !== "sep").map((f) => [f.tecla.toLowerCase(), f.id] as const),
);

export const ferramenta = (id: Pincel): Ferramenta => FERRAMENTAS.find((f): f is Ferramenta => f !== "sep" && f.id === id)!;
