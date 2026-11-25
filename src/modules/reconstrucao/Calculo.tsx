/**
 * O cálculo aberto: cabeçalho (pergunta, título, modelo) e as duas colunas, "O que entra" e "O que sai".
 * Dono: T1. Casca da abertura: monta os dois painéis quando há cálculo aberto.
 */

import { PainelEntradas } from "./entra/PainelEntradas";
import { PainelResultado } from "./sai/PainelResultado";
import { useReconstrucaoStore } from "./store/reconstrucaoStore";

export interface CalculoProps {
  workspacePath: string;
}

export function Calculo({ workspacePath }: CalculoProps) {
  const aberto = useReconstrucaoStore((s) => s.aberto);
  if (!aberto) return null;
  return (
    <>
      <PainelEntradas workspacePath={workspacePath} />
      <PainelResultado workspacePath={workspacePath} />
    </>
  );
}
