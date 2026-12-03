/**
 * Entrada do bundle web do croqui: `window.SicroCroqui.montar(elemento, opcoes)`.
 * Um croqui montado por vez (stores e hospedeiro são globais do módulo).
 */

import { createRoot } from "react-dom/client";
import "leaflet/dist/leaflet.css";
import "../../../index.css";
import "./tema-lupa.css";
import { definirAlvoDoPortal } from "@components/Dialog/alvoDoPortal";
import type { Occurrence } from "@domain/occurrence";
import { useWorkspaceStore } from "@stores/workspaceStore";
import { definirHospedeiro } from "../hospedeiro";
import { criarHospedeiroWeb } from "../hospedeiro/web";
import { useCroquiStore } from "../store/croquiStore";
import { CroquiWeb } from "./CroquiWeb";
import { useEstadoWeb } from "./estado";
import type { CroquiMontado, OpcoesDeMontagem } from "./tipos";

const VERSAO = __SICRO_VERSAO__;

/** O CSS vai ao lado do script; a página não precisa incluí-lo. */
function garantirCss(): void {
  const href = new URL(/* @vite-ignore */ "croqui.css", import.meta.url).href;
  if (document.querySelector(`link[data-sicro-croqui-css]`)) return;
  const l = document.createElement("link");
  l.rel = "stylesheet";
  l.href = href;
  l.dataset.sicroCroquiCss = "";
  document.head.appendChild(l);
}

/** A perícia faz o papel da ocorrência do SICRO (carimbo do PNG, centro do mapa). */
function ocorrencia(pericia: string): Occurrence {
  const agora = new Date().toISOString();
  return {
    id: pericia,
    titulo: `Perícia ${pericia}`,
    numero_bo: null,
    protocolo: null,
    requisicao: null,
    oficio: null,
    delegacia: null,
    tipo_pericia: null,
    natureza: null,
    municipio: null,
    bairro: null,
    logradouro: null,
    referencia: null,
    latitude: null,
    longitude: null,
    data_fato: null,
    data_acionamento: null,
    data_chegada: null,
    data_encerramento: null,
    peritos: [],
    status: "em_andamento",
    created_at: agora,
    updated_at: agora,
  };
}

let montado: CroquiMontado | null = null;

export function montar(elemento: HTMLElement, opcoes: OpcoesDeMontagem): CroquiMontado {
  montado?.desmontar();
  garantirCss();
  const pericia = String(opcoes.pericia);

  const raiz = document.createElement("div");
  raiz.setAttribute("data-sicro-croqui", VERSAO);
  raiz.dataset.tema = opcoes.tema ?? "claro";
  raiz.dataset.theme = opcoes.tema === "escuro" ? "dark" : "light";
  const app = document.createElement("div");
  const portal = document.createElement("div");
  raiz.append(app, portal);
  elemento.appendChild(raiz);
  definirAlvoDoPortal(portal);

  const hosp = criarHospedeiroWeb({
    base: opcoes.base ?? "",
    pericia,
    esquema: opcoes.esquema,
    somenteLeitura: !!opcoes.somenteLeitura,
    croquiAtual: () => useCroquiStore.getState().activeCroquiId,
  });
  definirHospedeiro(hosp);
  useEstadoWeb.setState({ salvoEm: null, conflito: null, erro: null });
  useWorkspaceStore.setState({ activeWorkspacePath: `lupa:${pericia}`, activeOccurrence: ocorrencia(pericia) });

  const root = createRoot(app);
  root.render(<CroquiWeb opcoes={opcoes} hosp={hosp} />);

  const m: CroquiMontado = {
    desmontar() {
      if (montado !== m) return;
      montado = null;
      root.unmount();
      raiz.remove();
      useCroquiStore.setState({ list: [], activeCroquiId: null, activeCroqui: null, activeDoc: null, novoViario: false, novoCorporal: false, novoPlanta: false, novoOdonto: false, novoVeterinaria: false });
      useWorkspaceStore.setState({ activeWorkspacePath: null, activeOccurrence: null });
      definirAlvoDoPortal(null);
      definirHospedeiro(null);
    },
  };
  montado = m;
  return m;
}

declare global {
  interface Window {
    SicroCroqui?: { montar: typeof montar; versao: string };
  }
}

window.SicroCroqui = { montar, versao: VERSAO };
