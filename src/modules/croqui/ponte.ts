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
  /** Troca o que vai na exportação (ex.: vista do odontograma). */
  escolherExportacao?: (id: string) => void;
}

/** Opções de conteúdo da exportação que o editor oferece (a barra mostra como seletor). */
export interface OpcoesDeExportacaoDaPonte {
  opcoes: { id: string; rotulo: string }[];
  atual: string;
}

export interface EstadoDaPonte {
  ativo: boolean;
  sujo: boolean;
  salvando: boolean;
  podeDesfazer: boolean;
  podeRefazer: boolean;
  exportacao?: OpcoesDeExportacaoDaPonte | null;
}

export const usePonte = create<EstadoDaPonte>(() => ({
  ativo: false,
  sujo: false,
  salvando: false,
  podeDesfazer: false,
  podeRefazer: false,
  exportacao: null,
}));

let acoes: AcoesDoEditor | null = null;

export function acoesDoEditor(): AcoesDoEditor | null {
  return acoes;
}

export function usePonteDoEditor(a: AcoesDoEditor & Omit<EstadoDaPonte, "ativo">): void {
  const web = hospedeiro().tipo === "web";
  // Funções mudam a cada render: ficam fora do estado reativo para não redesenhar a barra.
  useEffect(() => {
    if (web) acoes = { salvar: a.salvar, gerarPng: a.gerarPng, desfazer: a.desfazer, refazer: a.refazer, escolherExportacao: a.escolherExportacao };
  });
  const { sujo, salvando, podeDesfazer, podeRefazer } = a;
  const exp = a.exportacao ?? null;
  const chaveExp = exp ? `${exp.atual}|${exp.opcoes.map((o) => o.id).join(",")}` : "";
  useEffect(() => {
    if (web) usePonte.setState({ ativo: true, sujo, salvando, podeDesfazer, podeRefazer, exportacao: exp });
    // `exp` muda de identidade a cada render; a chave basta.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [web, sujo, salvando, podeDesfazer, podeRefazer, chaveExp]);
  useEffect(
    () => () => {
      if (!web) return;
      acoes = null;
      usePonte.setState({ ativo: false, sujo: false, salvando: false, podeDesfazer: false, podeRefazer: false, exportacao: null });
    },
    [web],
  );
}
