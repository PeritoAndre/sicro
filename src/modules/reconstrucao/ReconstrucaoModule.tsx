/**
 * Módulo Reconstrução: lista de cálculos à esquerda, o cálculo aberto no centro ("o que entra" e "o que sai").
 * Sem caso aberto, a tela padrão dos módulos. Dono: T1.
 */

import { useEffect, useRef } from "react";
import { Calculator, CircleAlert, X } from "lucide-react";
import { NoOccurrenceState } from "@components/NoOccurrenceState/NoOccurrenceState";
import { selectActiveOccurrence, selectActiveWorkspacePath, useWorkspaceStore } from "@stores/workspaceStore";
import { Calculo } from "./Calculo";
import { ListaCalculos } from "./lista/ListaCalculos";
import { ACOES, MENSAGEM, mensagemDe, MODULO } from "./rotulos";
import { useReconstrucaoStore } from "./store/reconstrucaoStore";
import styles from "./ReconstrucaoModule.module.css";

export function ReconstrucaoModule() {
  const occurrence = useWorkspaceStore(selectActiveOccurrence);
  const workspacePath = useWorkspaceStore(selectActiveWorkspacePath);
  const erro = useReconstrucaoStore((s) => s.erro);
  const ocupado = useReconstrucaoStore((s) => s.ocupado);
  const occurrenceId = occurrence?.id ?? null;
  // caso cuja lista já foi pedida
  const carregado = useRef<string | null>(null);

  useEffect(() => {
    if (!workspacePath || !occurrenceId) return;
    const s = useReconstrucaoStore.getState();
    // cálculo de outro caso: trocou de caso fora do módulo, ou chegou a resposta de um comando do caso anterior
    if (s.aberto && s.aberto.doc.occurrence_id !== occurrenceId) s.fechar();
    // com comando em curso o carregar seria recusado: espera ele terminar
    const caso = `${occurrenceId}\n${workspacePath}`;
    if (s.ocupado || carregado.current === caso) return;
    carregado.current = caso;
    // o cálculo ficou aberto enquanto o perito esteve em outro módulo (croqui editado, medida nova no vídeo):
    // reabre, para o estado das origens e as medidas oferecidas serem os de agora
    const aberto = s.aberto?.doc.id ?? null;
    s.carregar(workspacePath)
      .then(() => {
        const agora = useReconstrucaoStore.getState();
        return aberto && agora.aberto?.doc.id === aberto ? agora.abrir(workspacePath, aberto) : undefined;
      })
      .catch(() => undefined);
  }, [workspacePath, occurrenceId, ocupado]);

  if (!workspacePath || !occurrence) {
    return <NoOccurrenceState icon={<Calculator size={36} strokeWidth={1.5} />} moduleName={MODULO} />;
  }

  return (
    <div className={styles.modulo} data-testid="reconstrucao">
      <aside className={styles.lista}>
        <ListaCalculos workspacePath={workspacePath} />
      </aside>
      <main className={styles.calculo}>
        {erro && (
          <div className={styles.erro} role="alert">
            <CircleAlert size={15} strokeWidth={1.8} aria-hidden="true" />
            {erro.codigo in MENSAGEM ? (
              <span className={styles.mensagem}>{mensagemDe(erro.codigo)}</span>
            ) : (
              // erro fora do catálogo (disco, banco): a mensagem do sistema é o único dado
              <span className={styles.mensagem} data-dado>
                {erro.detalhe || mensagemDe(erro.codigo)}
              </span>
            )}
            <button type="button" className={styles.fecharErro} aria-label={ACOES.fechar} onClick={() => useReconstrucaoStore.getState().limparErro()}>
              <X size={14} strokeWidth={1.8} />
            </button>
          </div>
        )}
        <Calculo workspacePath={workspacePath} />
      </main>
    </div>
  );
}
