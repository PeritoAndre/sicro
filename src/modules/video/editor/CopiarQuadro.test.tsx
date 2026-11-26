// @vitest-environment happy-dom
/**
 * Copiar a imagem do quadro: botão "Copiar" no cartão do storyboard; a coleta manual copia depois de gravar; a
 * sequência não copia; a cópia que falha não desfaz a coleta e mostra o ícone de erro. Área de transferência simulada.
 */

import { act } from "react";
import { createRoot, type Root } from "react-dom/client";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { VideoBundle, VideoMedia, VideoStoryboardFrame } from "@domain/video";

const ordem = vi.hoisted(() => [] as string[]);
const cmd = vi.hoisted(() => ({
  collectVideoFrame: vi.fn(),
  copyStoryboardFrameImage: vi.fn(),
  openVideoMedia: vi.fn(async () => ({ storyboard: [], events: [] })),
}));
vi.mock("@core/commands", () => {
  const outros = new Map<PropertyKey, unknown>();
  return {
    commands: new Proxy(cmd, {
      get: (alvo, k) => {
        if (k in alvo) return alvo[k as keyof typeof alvo];
        if (!outros.has(k)) outros.set(k, vi.fn(async () => []));
        return outros.get(k);
      },
    }),
  };
});
vi.mock("@tauri-apps/api/event", () => ({ listen: vi.fn(async () => () => {}) }));
vi.mock("@tauri-apps/api/core", () => ({ convertFileSrc: (p: string) => `asset://${p}`, invoke: vi.fn(async () => null) }));
vi.mock("@tauri-apps/plugin-dialog", () => ({ open: vi.fn(async () => null), save: vi.fn(async () => null) }));
vi.mock("./VideoPlayerPanel", () => ({
  VideoPlayerPanel: (p: { registerController(c: unknown): void }) => {
    p.registerController({ seek() {}, scrubStart() {}, scrub() {}, scrubEnd() {}, getTime: () => 0 });
    return null;
  },
}));
// sequência: o diálogo vira um botão que pede 3 quadros
vi.mock("./AnalysisDialogs", async (orig) => ({
  ...(await orig<typeof import("./AnalysisDialogs")>()),
  SequenceDialog: (p: { onStart(n: number, k: number): void }) => (
    <button type="button" onClick={() => p.onStart(3, 1)}>
      iniciar-seq
    </button>
  ),
}));

import { VideoAnalysisView } from "./VideoAnalysisView";
import { VideoStoryboardPanel } from "./VideoStoryboardPanel";
import { StoryboardGallery } from "./StoryboardGallery";
import { MultiCamView } from "./MultiCamView";
import { useMedirStore } from "./medir/medirStore";
import { useVideoStore } from "../store/videoStore";
import { useWorkspaceStore } from "@stores/workspaceStore";
import { useDialogosAbertos } from "@components/Dialog/Dialog";

(globalThis as unknown as { IS_REACT_ACT_ENVIRONMENT: boolean }).IS_REACT_ACT_ENVIRONMENT = true;

const WS = "/casos/c1";
const SHA = "ab".repeat(32);
const media = {
  id: "v1",
  occurrence_id: "o1",
  relative_path: "Mídias/Vídeos/cam1.mp4",
  filename: "cam1.mp4",
  sha256: SHA,
  duration_s: 60,
  width: 1280,
  height: 720,
  fps_declared: 30,
  frame_count: 1800,
  time_base: "1/15360",
  raw_probe_json: JSON.stringify({ format: { start_time: "0" }, streams: [{ codec_type: "video" }] }),
  warnings_json: "[]",
} as unknown as VideoMedia;

let n = 0;
const quadro = (id = `q${++n}`, t = 1): VideoStoryboardFrame =>
  ({
    id,
    occurrence_id: "o1",
    media_hash: SHA,
    event_id: null,
    title: `Frame ${id}`,
    requested_timestamp_s: t,
    actual_timestamp_s: t,
    delta_s: null,
    output_path: `Mídias/Vídeos/Quadros/${id}.png`,
  }) as unknown as VideoStoryboardFrame;

let raiz: Root | null = null;
let div: HTMLDivElement;
const montar = async (el: React.ReactElement) => {
  div = document.createElement("div");
  document.body.appendChild(div);
  raiz = createRoot(div);
  await act(async () => raiz!.render(el));
};
const botoes = (texto: string) => [...div.querySelectorAll("button")].filter((b) => (b.textContent ?? "").trim() === texto);
const copiar = () => [...div.querySelectorAll<HTMLButtonElement>('button[aria-label="Copiar"]')];
const clicar = (b: HTMLElement | undefined) => act(async () => b!.click());

beforeEach(() => {
  ordem.length = 0;
  cmd.collectVideoFrame.mockReset();
  cmd.collectVideoFrame.mockImplementation(async (_ws: string, input: { timestamp_s: number }) => {
    const f = quadro(undefined, input.timestamp_s);
    ordem.push(`coletou:${f.id}`);
    return { export: { id: `e-${f.id}` }, storyboard_frame: f, warnings: [] };
  });
  cmd.copyStoryboardFrameImage.mockReset();
  cmd.copyStoryboardFrameImage.mockImplementation(async (_ws: string, id: string) => {
    ordem.push(`copiou:${id}`);
  });
  useWorkspaceStore.setState({ activeWorkspacePath: WS, activeOccurrence: { id: "o1", peritos: [] } as never });
  useVideoStore.setState({
    activeMediaId: "v1",
    bundle: { media, events: [], exports: [], storyboard: [] } as unknown as VideoBundle,
    edicao: false,
    list: [media],
  });
  useMedirStore.getState().setModo("assistir");
  useDialogosAbertos.setState({ pilha: [] });
});
afterEach(() => {
  act(() => raiz?.unmount());
  raiz = null;
  document.body.innerHTML = "";
});

describe("cartão do storyboard", () => {
  it("botão Copiar entre o olho e a lixeira, pelo teclado, com o quadro certo; ícone de feito e de erro", async () => {
    const fs = [quadro("a"), quadro("b", 2)];
    const onCopy = vi.fn(async (_f: VideoStoryboardFrame) => {});
    await montar(
      <VideoStoryboardPanel workspacePath={WS} frames={fs} events={[]} onSelectFrame={() => {}} onDelete={() => {}} onCopyImage={onCopy} />,
    );
    expect(copiar()).toHaveLength(2);
    const bs = copiar() as [HTMLButtonElement, HTMLButtonElement];
    // vizinhos no cartão: olho, Copiar, lixeira
    const irmaos = [...bs[1].parentElement!.querySelectorAll("button")];
    expect(irmaos.map((b) => b.getAttribute("title"))).toEqual(["Ir para o frame no player", "Copiar", "Remover do storyboard (mantém PNG no disco)"]);
    // botão nativo, no Tab
    expect(bs[1].tagName).toBe("BUTTON");
    expect(bs[1].tabIndex).toBe(0);
    await clicar(bs[1]);
    expect(onCopy).toHaveBeenCalledTimes(1);
    expect(onCopy.mock.calls[0]?.[0].id).toBe("b");
    expect(bs[1].dataset.copia).toBe("ok");
    expect(bs[1].querySelector('[aria-label="Copiado"]')).toBeTruthy();
    onCopy.mockRejectedValueOnce(new Error("sem área de transferência"));
    await clicar(bs[0]);
    expect(onCopy.mock.calls[1]?.[0].id).toBe("a");
    expect(bs[0].dataset.copia).toBe("erro");
    expect(bs[0].querySelector('[aria-label="Não copiado"]')).toBeTruthy();
  });

  it("sem onCopyImage, sem botão", async () => {
    await montar(<VideoStoryboardPanel workspacePath={WS} frames={[quadro()]} events={[]} onSelectFrame={() => {}} onDelete={() => {}} />);
    expect(copiar()).toHaveLength(0);
  });
});

describe("análise: coletar e copiar", () => {
  it("Coletar frame atual copia o quadro coletado, depois de gravado; o botão do cartão copia o mesmo", async () => {
    await montar(<VideoAnalysisView visivel />);
    await clicar(botoes("Coletar frame atual")[0]);
    const id = useVideoStore.getState().bundle!.storyboard[0]!.id;
    expect(ordem).toEqual([`coletou:${id}`, `copiou:${id}`]);
    expect(cmd.copyStoryboardFrameImage).toHaveBeenCalledWith(WS, id);
    expect(div.querySelector('[data-copia="ok"][aria-label="Copiado"]')).toBeTruthy();
    // cartão do storyboard
    await clicar(copiar()[0]);
    expect(cmd.copyStoryboardFrameImage).toHaveBeenLastCalledWith(WS, id);
  });

  it("coleta que falha não copia", async () => {
    cmd.collectVideoFrame.mockRejectedValueOnce({ kind: "filesystem", message: "sem ffmpeg" });
    await montar(<VideoAnalysisView visivel />);
    await clicar(botoes("Coletar frame atual")[0]);
    expect(cmd.copyStoryboardFrameImage).not.toHaveBeenCalled();
    expect(div.textContent).toContain("Falha: sem ffmpeg");
  });

  it("sequência coleta vários e não copia", async () => {
    await montar(<VideoAnalysisView visivel />);
    await clicar(botoes("Sequência…")[0]);
    await clicar(botoes("iniciar-seq")[0]);
    expect(cmd.collectVideoFrame).toHaveBeenCalledTimes(3);
    expect(cmd.copyStoryboardFrameImage).not.toHaveBeenCalled();
  });

  it("cópia que falha: a coleta continua no storyboard e o ícone de erro aparece", async () => {
    cmd.copyStoryboardFrameImage.mockRejectedValueOnce({ kind: "io", message: "sem servidor de área de transferência" });
    await montar(<VideoAnalysisView visivel />);
    await clicar(botoes("Coletar frame atual")[0]);
    expect(cmd.copyStoryboardFrameImage).toHaveBeenCalledTimes(1);
    expect(useVideoStore.getState().bundle!.storyboard).toHaveLength(1);
    expect(div.textContent).toContain("Frame coletado em");
    expect(div.querySelector('[data-copia="erro"][aria-label="Não copiado"]')).toBeTruthy();
    expect(div.textContent).not.toContain("sem servidor");
  });
});

describe("galeria em tela grande", () => {
  it("botão Copiar ao lado de copiar tempo, com o quadro mostrado", async () => {
    const fs = [quadro("a"), quadro("b", 2)];
    const onCopy = vi.fn(async (_f: VideoStoryboardFrame) => {});
    await montar(
      <StoryboardGallery workspacePath={WS} frames={fs} events={[]} startIndex={1} onClose={() => {}} onGoto={() => {}} onCopyTime={() => {}} onCopyImage={onCopy} />,
    );
    const b = copiar();
    expect(b).toHaveLength(1);
    expect(b[0]!.previousElementSibling?.textContent).toContain("copiar tempo");
    await clicar(b[0]);
    expect(onCopy).toHaveBeenCalledTimes(1);
    expect(onCopy.mock.calls[0]?.[0].id).toBe("b");
    expect(copiar()[0]!.dataset.copia).toBe("ok");
  });

  it("a galeria aberta pela análise copia pelo comando, com o id do quadro", async () => {
    useVideoStore.setState({
      bundle: { media, events: [], exports: [], storyboard: [quadro("g1")] } as unknown as VideoBundle,
    });
    await montar(<VideoAnalysisView visivel />);
    await clicar(div.querySelector<HTMLElement>('button[title="Ver os quadros em tela grande"]')!);
    const naGaleria = div.querySelector('[role="dialog"]')!.querySelector<HTMLElement>('button[aria-label="Copiar"]');
    await clicar(naGaleria!);
    expect(cmd.copyStoryboardFrameImage).toHaveBeenCalledWith(WS, "g1");
  });
});

describe("guias de medição", () => {
  it("velocidade: Marcar este instante copia; Marcar 5 seguidos não", async () => {
    useMedirStore.getState().setModo("velocidade");
    await montar(<VideoAnalysisView visivel />);
    await clicar(botoes("Marcar este instante")[0]);
    const id = useVideoStore.getState().bundle!.storyboard[0]!.id;
    expect(ordem).toEqual([`coletou:${id}`, `copiou:${id}`]);
    expect(div.querySelector('[data-copia="ok"][aria-label="Copiado"]')).toBeTruthy();
    await clicar(botoes("Marcar 5 seguidos")[0]);
    expect(cmd.collectVideoFrame.mock.calls.length).toBeGreaterThan(1);
    expect(cmd.copyStoryboardFrameImage).toHaveBeenCalledTimes(1);
  });

  it("distância: Marcar este instante copia", async () => {
    useMedirStore.getState().setModo("distancia");
    await montar(<VideoAnalysisView visivel />);
    await clicar(botoes("Marcar este instante")[0]);
    const id = useVideoStore.getState().bundle!.storyboard[0]!.id;
    expect(cmd.copyStoryboardFrameImage).toHaveBeenCalledWith(WS, id);
  });
});

describe("comparador de câmeras", () => {
  const b = { ...media, id: "v2", sha256: "cd".repeat(32), filename: "cam2.mp4" } as unknown as VideoMedia;
  const relogio = (m: VideoMedia) => ({ media_hash: m.sha256, media_time_s: 0, clock_seconds: 3600, clock_date: null });

  it("um lado (desvinculadas): Coletar frame copia o quadro coletado", async () => {
    await montar(<MultiCamView workspacePath={WS} a={media} b={b} clocks={[]} initialTime={0} onClose={() => {}} />);
    await clicar(botoes("Coletar frame")[0]);
    const id = useVideoStore.getState().bundle!.storyboard[0]!.id;
    expect(ordem).toEqual([`coletou:${id}`, `copiou:${id}`]);
    expect(div.querySelector('[data-copia="ok"][aria-label="Copiado"]')).toBeTruthy();
  });

  it("par (vinculadas): Coletar par não copia", async () => {
    await montar(
      <MultiCamView workspacePath={WS} a={media} b={b} clocks={[relogio(media), relogio(b)] as never} initialTime={0} onClose={() => {}} />,
    );
    await clicar(botoes("Coletar par")[0]);
    expect(cmd.collectVideoFrame).toHaveBeenCalled();
    expect(cmd.copyStoryboardFrameImage).not.toHaveBeenCalled();
  });
});
