/** O cabeçalho mostra o nome do módulo de cada item do menu lateral (nunca o traço de "rota sem nome"). */

import { createElement } from "react";
import { renderToStaticMarkup } from "react-dom/server";
import { MemoryRouter } from "react-router-dom";
import { describe, expect, it, vi } from "vitest";

vi.mock("@tauri-apps/api/core", () => ({ invoke: vi.fn(), convertFileSrc: (p: string) => p }));

import { TopBar } from "./TopBar";

function modulo(rota: string): string {
  const html = renderToStaticMarkup(createElement(MemoryRouter, { initialEntries: [rota] }, createElement(TopBar)));
  return /<nav[^>]*>\s*<span[^>]*>([^<]*)<\/span>/.exec(html)?.[1] ?? "";
}

describe("TopBar", () => {
  it("dá nome a cada módulo do menu", () => {
    expect(modulo("/")).toBe("Início");
    expect(modulo("/croqui")).toBe("Croqui");
    expect(modulo("/imagem")).toBe("Imagem");
    expect(modulo("/video")).toBe("Vídeo e Áudio");
    expect(modulo("/reconstrucao")).toBe("Reconstrução");
  });
});
