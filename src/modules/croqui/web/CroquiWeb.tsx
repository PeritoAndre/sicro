/** Casca do croqui no LUPA: barra superior + o mesmo módulo do SICRO (lista, novo, editores). */

import { useCallback, useEffect, useState } from "react";
import { AskHost } from "@components/Dialog/ask";
import { toSicroError } from "@core/errors";
import { useWorkspaceStore } from "@stores/workspaceStore";
import { CroquiModule } from "../CroquiModule";
import { useCroquiStore } from "../store/croquiStore";
import type { HospedeiroWeb } from "../hospedeiro/web";
import { BarraWeb } from "./BarraWeb";
import { useEstadoWeb } from "./estado";
import type { OpcoesDeMontagem } from "./tipos";
import styles from "./CroquiWeb.module.css";

/** Abre o croqui pelo id, cada tipo pelo caminho do seu editor. */
async function abrir(ws: string, cid: string): Promise<void> {
  const st = useCroquiStore.getState();
  await st.loadList(ws);
  const linha = useCroquiStore.getState().list.find((c) => c.id === cid);
  if (!linha) throw new Error("Croqui não encontrado nesta perícia.");
  if (linha.kind === "corporal" || linha.kind === "odonto" || linha.kind === "veterinaria") st.openCorpo(cid);
  else if (linha.kind === "planta") st.openPlanta(cid);
  else await st.openCroqui(ws, cid);
}

export function CroquiWeb({ opcoes, hosp }: { opcoes: OpcoesDeMontagem; hosp: HospedeiroWeb }) {
  const ws = useWorkspaceStore((s) => s.activeWorkspacePath) ?? "";
  const [pronto, setPronto] = useState(!opcoes.croqui);
  const [falha, setFalha] = useState<string | null>(null);

  useEffect(() => {
    const st = useCroquiStore.getState();
    if (opcoes.croqui) {
      abrir(ws, opcoes.croqui)
        .catch((e) => setFalha(toSicroError(e).message))
        .finally(() => setPronto(true));
    } else if (opcoes.tipoNovo === "transito") st.abrirNovoViario();
    else if (opcoes.tipoNovo === "corporal") st.abrirNovoCorporal();
    else if (opcoes.tipoNovo === "planta") st.abrirNovoPlanta();
    else if (opcoes.tipoNovo === "odonto") st.abrirNovoOdonto();
    else if (opcoes.tipoNovo === "veterinaria") st.abrirNovoVeterinaria();
    // Só na montagem: depois disso a navegação é do próprio módulo.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, []);

  // Conflito: descarta o que está na tela e reabre a versão do servidor.
  const recarregar = useCallback(() => {
    const cid = useEstadoWeb.getState().conflito?.croqui ?? useCroquiStore.getState().activeCroquiId;
    useEstadoWeb.setState({ conflito: null });
    if (!cid) return;
    useCroquiStore.getState().clearCurrent();
    setPronto(false);
    void hosp
      .adotarVersaoDoServidor(cid)
      .then(() => abrir(ws, cid))
      .catch((e) => setFalha(toSicroError(e).message))
      .finally(() => setPronto(true));
  }, [hosp, ws]);

  return (
    <div className={styles.app}>
      <BarraWeb opcoes={opcoes} hosp={hosp} aoRecarregar={recarregar} />
      <div className={styles.area}>
        {falha ? (
          <div className={styles.msg}>{falha}</div>
        ) : pronto ? (
          <CroquiModule />
        ) : (
          <div className={styles.msg}>Abrindo o croqui…</div>
        )}
      </div>
      <AskHost />
    </div>
  );
}
