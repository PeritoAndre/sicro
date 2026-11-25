/**
 * Módulo Reconstrução: lista de cálculos à esquerda, o cálculo aberto no centro ("o que entra" e "o que sai").
 * Sem caso aberto, a tela padrão dos módulos. Dono: T1 (a abertura deixou a casca e as peças vazias no lugar).
 */

import { Calculator } from "lucide-react";
import { NoOccurrenceState } from "@components/NoOccurrenceState/NoOccurrenceState";
import { selectActiveOccurrence, selectActiveWorkspacePath, useWorkspaceStore } from "@stores/workspaceStore";
import { Calculo } from "./Calculo";
import { ListaCalculos } from "./lista/ListaCalculos";
import { MODULO } from "./rotulos";
import styles from "./ReconstrucaoModule.module.css";

export function ReconstrucaoModule() {
  const occurrence = useWorkspaceStore(selectActiveOccurrence);
  const workspacePath = useWorkspaceStore(selectActiveWorkspacePath);

  if (!workspacePath || !occurrence) {
    return <NoOccurrenceState icon={<Calculator size={36} strokeWidth={1.5} />} moduleName={MODULO} />;
  }

  return (
    <div className={styles.modulo} data-testid="reconstrucao">
      <aside className={styles.lista}>
        <ListaCalculos workspacePath={workspacePath} />
      </aside>
      <main className={styles.calculo}>
        <Calculo workspacePath={workspacePath} />
      </main>
    </div>
  );
}
