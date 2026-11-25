/**
 * Editor de uma entrada: escolhe a origem (as que o modelo aceita: croqui, vídeo, biblioteca, outro cálculo,
 * informar, padrão) e, onde cabe, a incerteza ("Fixo", "Faixa", "±", "Mais provável"). Origem sem nada para
 * escolher no caso (nenhum croqui com escala, nenhuma medida de vídeo, nenhuma entrada conferida da biblioteca,
 * nenhum outro cálculo) não aparece. Sem texto de exemplo nos campos. "Aplicar" devolve a `EntradaVinculada`.
 * Dono: T2. Peça vazia da abertura.
 */

import type { DescricaoEntrada, EntradaVinculada } from "@domain/reconstrucao";

export interface EditorEntradaProps {
  workspacePath: string;
  descricao: DescricaoEntrada;
  atual: EntradaVinculada | null;
  onAplicar(entrada: EntradaVinculada): void;
  onCancelar(): void;
}

export function EditorEntrada(_props: EditorEntradaProps) {
  return null;
}
