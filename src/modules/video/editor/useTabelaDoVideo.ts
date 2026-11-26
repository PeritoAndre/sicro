/**
 * Tabela de quadros do vídeo aberto, a mesma da Edição (`edicao_tabela_quadros`): chega em segundo plano (primeiro a
 * de pacotes, depois a do decodificador, pela fila de fundo) e a tela não espera por ela.
 */

import { useEffect } from "react";
import type { TabelaQuadros } from "@domain/edicao";
import { useTabela } from "@modules/edicao/inspetor/contexto";
import { useFundoStore } from "@modules/edicao/store/fundoStore";

export function useTabelaDoVideo(ws: string | null, sha: string | null): TabelaQuadros | null {
  useEffect(() => {
    // o aviso de "tabela pronta" vem pelo evento da fila de fundo
    useFundoStore
      .getState()
      .ouvir()
      .catch(() => {});
  }, []);
  const t = useTabela(ws, sha);
  // resposta sem a forma da tabela (comando que falhou pelo caminho, teste com resposta genérica): sem tabela
  return t && t.tb && Array.isArray(t.passos) ? t : null;
}
