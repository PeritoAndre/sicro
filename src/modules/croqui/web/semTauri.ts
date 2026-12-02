/** No bundle web os pacotes do Tauri apontam para cá: o hospedeiro do Tauri vem junto como padrão, mas nunca roda. */

function semTauri(): never {
  throw new Error("Tauri indisponível no navegador");
}

export const invoke = async (): Promise<never> => semTauri();
export const convertFileSrc = (p: string): string => p;
export const getCurrentWebview = () => ({ onDragDropEvent: async () => () => undefined });
export const open = async (): Promise<null> => null;
export const save = async (): Promise<null> => null;
