/**
 * Campo de número das entradas do cálculo. Não é o `CampoNumero` do app: aquele mostra o valor com casas fixas e
 * devolve o número lido do texto arredondado (0,725 vira 0,72), e aqui o que o perito digita é o que se grava.
 * Aceita vírgula ou ponto; confirma em Enter e ao sair do campo; mostra o número como digitado (a menor escrita
 * que volta ao mesmo valor, com vírgula); texto que não é número não chama `onChange` e volta ao valor ao sair.
 * Sem texto de exemplo. Aparência do `CampoNumero` (tokens `--sicro-*`), sem os botões de passo.
 * Dono: T2. Peça vazia da emenda da abertura.
 */

import type { ReactNode } from "react";

export interface CampoValorProps {
  rotulo: ReactNode;
  /** `null` = campo vazio (valor ainda não informado). */
  valor: number | null;
  /** Chamado ao confirmar, com o número exato do texto (`null` se o campo ficou vazio). */
  onChange(valor: number | null): void;
  /** Símbolo ao lado (`rotulos.UNIDADE`). */
  unidade?: string;
  /** O centro de uma medida lida da evidência não se edita. */
  travado?: boolean;
}

/** O número como digitado: "0,725", "9,80665", "100". */
export function textoDoValor(valor: number | null): string {
  return valor == null || !Number.isFinite(valor) ? "" : String(valor).replace(".", ",").replace("-", "\u2212");
}

/** O número do texto (vírgula ou ponto, menos com hífen ou U+2212); `null` se vazio; `NaN` se não é número. */
export function valorDoTexto(texto: string): number | null {
  const t = texto.trim().replace("\u2212", "-").replace(",", ".");
  if (t === "") return null;
  return /^-?(\d+\.?\d*|\.\d+)$/.test(t) ? Number(t) : Number.NaN;
}

export function CampoValor(_props: CampoValorProps) {
  return null;
}
