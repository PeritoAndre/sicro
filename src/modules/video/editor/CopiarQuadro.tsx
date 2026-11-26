/** Copiar a imagem de um quadro do storyboard: estado por ícone (copiado / falhou). */

import { useEffect, useRef, useState } from "react";
import { ClipboardCheck, ClipboardCopy, ClipboardX } from "lucide-react";
import { commands } from "@core/commands";

export type EstadoCopia = "ocioso" | "copiando" | "ok" | "erro";

/** Estado da última cópia; volta a "ocioso" depois de `ms`. */
export function useEstadoCopia(ms = 1500) {
  const [estado, setEstado] = useState<EstadoCopia>("ocioso");
  const timer = useRef<ReturnType<typeof setTimeout> | null>(null);
  useEffect(() => () => {
    if (timer.current) clearTimeout(timer.current);
  }, []);
  const copiar = async (fn: () => Promise<unknown>) => {
    if (timer.current) clearTimeout(timer.current);
    setEstado("copiando");
    let fim: EstadoCopia = "ok";
    try {
      await fn();
    } catch {
      fim = "erro";
    }
    setEstado(fim);
    timer.current = setTimeout(() => setEstado("ocioso"), ms);
    return fim;
  };
  return { estado, copiar };
}

/**
 * Regra única da coleta manual de UM quadro: coleta e, dado certo, copia a imagem.
 * Lote (sequência, par) chama a coleta direto, sem passar por aqui.
 */
export function useColetaComCopia(ms = 6000) {
  const { estado, copiar } = useEstadoCopia(ms);
  const um = async <T extends { id: string }>(workspacePath: string, coletar: () => Promise<T>): Promise<T> => {
    const f = await coletar();
    void copiar(() => commands.copyStoryboardFrameImage(workspacePath, f.id));
    return f;
  };
  return { estado, um };
}

/** Ícone do resultado (nada quando ocioso). */
export function IconeCopia({ estado, size = 12 }: { estado: EstadoCopia; size?: number }) {
  if (estado === "ok")
    return <ClipboardCheck size={size} color="var(--sicro-success)" aria-label="Copiado" data-copia="ok" />;
  if (estado === "erro")
    return <ClipboardX size={size} color="var(--sicro-danger)" aria-label="Não copiado" data-copia="erro" />;
  return null;
}

export function BotaoCopiarQuadro({
  onCopy,
  size = 11,
  texto,
}: {
  onCopy: () => Promise<unknown>;
  size?: number;
  /** Texto ao lado do ícone (galeria). */
  texto?: string;
}) {
  const { estado, copiar } = useEstadoCopia();
  return (
    <button
      type="button"
      title="Copiar"
      aria-label="Copiar"
      data-copia={estado}
      disabled={estado === "copiando"}
      onClick={() => void copiar(onCopy)}
    >
      {estado === "ok" || estado === "erro" ? <IconeCopia estado={estado} size={size} /> : <ClipboardCopy size={size} />}
      {texto && <> {texto}</>}
    </button>
  );
}
