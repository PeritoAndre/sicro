/**
 * Ponte entre o editor aberto e a barra superior do modo web (salvar, desfazer, PNG para o laudo).
 * No desktop o hook não faz nada.
 */

import { useEffect } from "react";
import { create } from "zustand";
import { hospedeiro } from "./hospedeiro";

export type VarianteDoPng = "tecnico" | "limpo";

export interface AcoesDoEditor {
  salvar: () => Promise<boolean>;
  /** Data URL da folha na resolução de exportação. */
  gerarPng: (variante: VarianteDoPng) => Promise<string>;
  desfazer?: () => void;
  refazer?: () => void;
}

export interface EstadoDaPonte {
  ativo: boolean;
  sujo: boolean;
  salvando: boolean;
  podeDesfazer: boolean;
  podeRefazer: boolean;
}

export const usePonte = create<EstadoDaPonte>(() => ({
  ativo: false,
  sujo: false,
  salvando: false,
  podeDesfazer: false,
  podeRefazer: false,
}));

let acoes: AcoesDoEditor | null = null;

export function acoesDoEditor(): AcoesDoEditor | null {
  return acoes;
}

export function usePonteDoEditor(a: AcoesDoEditor & Omit<EstadoDaPonte, "ativo">): void {
  const web = hospedeiro().tipo === "web";
  // Funções mudam a cada render: ficam fora do estado reativo para não redesenhar a barra.
  useEffect(() => {
    if (web) acoes = { salvar: a.salvar, gerarPng: a.gerarPng, desfazer: a.desfazer, refazer: a.refazer };
  });
  const { sujo, salvando, podeDesfazer, podeRefazer } = a;
  useEffect(() => {
    if (web) usePonte.setState({ ativo: true, sujo, salvando, podeDesfazer, podeRefazer });
  }, [web, sujo, salvando, podeDesfazer, podeRefazer]);
  useEffect(
    () => () => {
      if (!web) return;
      acoes = null;
      usePonte.setState({ ativo: false, sujo: false, salvando: false, podeDesfazer: false, podeRefazer: false });
    },
    [web],
  );
}
