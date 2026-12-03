/**
 * Shell do módulo Croquis: lista ou o editor conforme o `kind`
 * (viário e planta em Konva; medicina legal, odontologia legal e medicina veterinária em SVG).
 */

import { Component, lazy, Suspense, useEffect } from "react";
import type { ErrorInfo, ReactNode } from "react";
import { Map as MapIcon, AlertTriangle, ArrowLeft } from "lucide-react";
import {
  selectActiveOccurrence,
  selectActiveWorkspacePath,
  useWorkspaceStore,
} from "@stores/workspaceStore";
import { NoOccurrenceState } from "@components/NoOccurrenceState/NoOccurrenceState";
import { CroquiListView } from "./CroquiListView";
import { NovoCroquiView } from "./novo/NovoCroquiView";
import { NovoPlantaView } from "./novo/NovoPlantaView";
import { NovoOdontoView } from "./novo/NovoOdontoView";
import { CroquiEditor } from "./editor/CroquiEditor";
import { OdontoEditor } from "./odonto/editor/OdontoEditor";
import { useCroquiStore } from "./store/croquiStore";
import styles from "./CroquiModule.module.css";

// Lazy: as pranchas (medicina legal, veterinária) só carregam ao abrir um croqui desses.
const MedicinaLegalEditor = lazy(() => import("./medicina/editor/MedicinaLegalEditor").then((m) => ({ default: m.MedicinaLegalEditor })));
const NovoCorporalView = lazy(() => import("./novo/NovoCorporalView").then((m) => ({ default: m.NovoCorporalView })));
const VeterinariaEditor = lazy(() => import("./veterinaria/editor/VeterinariaEditor").then((m) => ({ default: m.VeterinariaEditor })));
const NovoVeterinariaView = lazy(() => import("./novo/NovoVeterinariaView").then((m) => ({ default: m.NovoVeterinariaView })));

// Lazy: o editor de planta fica em chunk separado e só carrega ao abrir uma planta.
const PlantaEditor = lazy(() =>
  import("./planta/editor/PlantaEditor").then((m) => ({
    default: m.PlantaEditor,
  })),
);

interface PlantaBoundaryProps {
  onBack: () => void;
  children: ReactNode;
}
interface PlantaBoundaryState {
  error: Error | null;
}

/** Isola falhas do editor de planta para não derrubar o módulo inteiro. */
class PlantaBoundary extends Component<PlantaBoundaryProps, PlantaBoundaryState> {
  state: PlantaBoundaryState = { error: null };

  static getDerivedStateFromError(error: Error) {
    return { error };
  }

  componentDidCatch(error: Error, info: ErrorInfo) {
    // eslint-disable-next-line no-console
    console.error("[PlantaBoundary] editor de planta falhou", error, info);
  }

  render() {
    const { error } = this.state;
    if (!error) return this.props.children;
    return (
      <div
        role="alert"
        style={{
          height: "100%",
          display: "flex",
          flexDirection: "column",
          alignItems: "center",
          justifyContent: "center",
          gap: 12,
          padding: 24,
          textAlign: "center",
        }}
      >
        <AlertTriangle size={28} color="#b91c1c" />
        <h2 style={{ margin: 0, fontSize: 16 }}>
          O editor de planta encontrou um problema
        </h2>
        <p style={{ maxWidth: 520, color: "#475569", fontSize: 13 }}>
          O editor de planta não pôde ser carregado. Isso não afeta os croquis
          viário, de medicina legal e de odontologia legal.
        </p>
        <pre
          style={{
            maxWidth: 640,
            maxHeight: 180,
            overflow: "auto",
            background: "#0f172a",
            color: "#e2e8f0",
            padding: 12,
            borderRadius: 8,
            fontSize: 11,
            textAlign: "left",
          }}
        >
          {error.name}: {error.message}
          {error.stack ? `\n\n${error.stack}` : ""}
        </pre>
        <button
          type="button"
          onClick={this.props.onBack}
          style={{
            display: "inline-flex",
            alignItems: "center",
            gap: 6,
            padding: "8px 14px",
            border: "1px solid #e2e8f0",
            borderRadius: 8,
            background: "#fff",
            cursor: "pointer",
          }}
        >
          <ArrowLeft size={14} /> Voltar para a lista
        </button>
      </div>
    );
  }
}

export function CroquiModule() {
  const occurrence = useWorkspaceStore(selectActiveOccurrence);
  const workspacePath = useWorkspaceStore(selectActiveWorkspacePath);
  const activeCroquiId = useCroquiStore((s) => s.activeCroquiId);
  const activeCroqui = useCroquiStore((s) => s.activeCroqui);
  const clearCurrent = useCroquiStore((s) => s.clearCurrent);
  const novoViario = useCroquiStore((s) => s.novoViario);
  const novoCorporal = useCroquiStore((s) => s.novoCorporal);
  const novoPlanta = useCroquiStore((s) => s.novoPlanta);
  const novoOdonto = useCroquiStore((s) => s.novoOdonto);
  const novoVeterinaria = useCroquiStore((s) => s.novoVeterinaria);

  // Solta o croqui aberto ao trocar de ocorrência, pra não mostrar o croqui de
  // um workspace sobre os dados de outro.
  useEffect(() => {
    return () => {
      clearCurrent();
    };
  }, [workspacePath, clearCurrent]);

  if (!workspacePath || !occurrence) {
    return (
      <NoOccurrenceState
        icon={<MapIcon size={36} strokeWidth={1.5} />}
        moduleName="Croqui"
      />
    );
  }

  const kind = activeCroqui?.kind;
  return (
    <div className={styles.wrap}>
      {novoViario ? (
        <NovoCroquiView />
      ) : novoCorporal ? (
        <Suspense fallback={<div className={styles.empty} />}>
          <NovoCorporalView />
        </Suspense>
      ) : novoPlanta ? (
        <NovoPlantaView />
      ) : novoOdonto ? (
        <NovoOdontoView />
      ) : novoVeterinaria ? (
        <Suspense fallback={<div className={styles.empty} />}>
          <NovoVeterinariaView />
        </Suspense>
      ) : activeCroquiId == null ? (
        <CroquiListView />
      ) : kind === "corporal" ? (
        <Suspense fallback={<div className={styles.empty} />}>
          <MedicinaLegalEditor />
        </Suspense>
      ) : kind === "odonto" ? (
        <OdontoEditor />
      ) : kind === "veterinaria" ? (
        <Suspense fallback={<div className={styles.empty} />}>
          <VeterinariaEditor />
        </Suspense>
      ) : kind === "planta" ? (
        <PlantaBoundary onBack={clearCurrent}>
          <Suspense
            fallback={
              <div className={styles.empty}>
                <p>Carregando editor de planta…</p>
              </div>
            }
          >
            <PlantaEditor />
          </Suspense>
        </PlantaBoundary>
      ) : (
        <CroquiEditor />
      )}
    </div>
  );
}
