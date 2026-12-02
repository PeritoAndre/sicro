/** Hospedeiro do SICRO desktop: comandos do Rust, asset protocol e diálogos do Tauri. */

import { convertFileSrc } from "@tauri-apps/api/core";
import { getCurrentWebview } from "@tauri-apps/api/webview";
import { open as openFileDialog } from "@tauri-apps/plugin-dialog";
import { commands } from "@core/commands";
import { caminhoDoCaso } from "@core/caminhoDoCaso";
import { revealExported } from "@core/reveal";
import { urlDoTile } from "../engine/mapasBase";
import type { CroquiHospedeiro } from "./tipos";

const ABSOLUTO = /^([a-zA-Z]:)?[\\/]/;

function mimeDoTile(url: string | null): string {
  return url && !/\.png(\?|$)/i.test(url) ? "image/jpeg" : "image/png";
}

export const hospedeiroTauri: CroquiHospedeiro = {
  tipo: "tauri",

  listCroquis: (ws) => commands.listCroquis(ws),
  createCroqui: (ws, input) => commands.createCroqui(ws, input),
  readCroqui: (ws, id) => commands.readCroqui(ws, id),
  saveCroqui: (ws, id, doc) => commands.saveCroqui(ws, id, doc),
  deleteCroqui: (ws, id) => commands.deleteCroqui(ws, id),

  saveCroquiBackground: (ws, b64, nome) => commands.saveCroquiBackground(ws, b64, nome),
  saveCroquiThumbnail: (ws, id, b64) => commands.saveCroquiThumbnail(ws, id, b64),
  exportCroquiPng: (ws, id, input) => commands.exportCroquiPng(ws, id, input),
  exportCroquiPdf: (ws, id, b64) => commands.exportCroquiPdf(ws, id, b64),
  importDroneImage: (ws, input) =>
    commands.importDroneImage(ws, {
      ...input,
      // Caminho gravado no documento pode ser relativo ao caso.
      source_absolute_path: ABSOLUTO.test(input.source_absolute_path)
        ? input.source_absolute_path
        : caminhoDoCaso(ws, input.source_absolute_path),
    }),
  async readAllImageMetadata(ws, caminho) {
    // O Rust só lê dentro da pasta do caso.
    const raiz = ws.replace(/\\/g, "/").replace(/\/$/, "");
    const abs = caminho.replace(/\\/g, "/");
    if (!abs.startsWith(raiz + "/")) throw new Error("A foto precisa estar dentro da pasta do caso.");
    return commands.readAllImageMetadata(ws, abs.slice(raiz.length + 1));
  },
  loadPopCalibration: () => commands.loadPopCalibration(),
  savePopCalibration: (c) => commands.savePopCalibration(c),

  fetchOverpass: (q) => commands.fetchOverpass(q),
  geocodePlace: (q) => commands.geocodePlace(q),
  async urlDoTile(mapa, z, x, y) {
    const url = mapa ? urlDoTile(mapa, z, x, y) : null;
    const b64 = await (url ? commands.fetchMapTile(url) : commands.fetchOsmTile(z, x, y));
    return `data:${mimeDoTile(url)};base64,${b64}`;
  },
  mapasPermitidos: null,

  urlArquivo(ws, caminho) {
    try {
      const abs =
        ABSOLUTO.test(caminho) || caminho.startsWith("file://")
          ? caminho.replace(/^file:\/\//, "")
          : caminhoDoCaso(ws, caminho);
      return convertFileSrc(abs);
    } catch {
      return null;
    }
  },
  urlMiniatura(ws, id, versao) {
    return `${convertFileSrc(caminhoDoCaso(ws, `Sistema/croquis/thumbs/${id}.png`))}?t=${encodeURIComponent(versao)}`;
  },
  async escolherArquivos(o) {
    const r = await openFileDialog({
      multiple: !!o.multiplo,
      title: o.titulo,
      defaultPath: o.pastaInicial,
      filters: [{ name: "Imagens", extensions: o.extensoes }],
    });
    return Array.isArray(r) ? r : typeof r === "string" ? [r] : [];
  },
  guardarImagem: async (_ws, caminho) => caminho,
  aoArrastarArquivos(cb) {
    return getCurrentWebview().onDragDropEvent((ev) => {
      const p = ev.payload;
      if (p.type === "over" || p.type === "enter") cb({ tipo: "sobre" });
      else if (p.type === "leave") cb({ tipo: "saiu" });
      else if (p.type === "drop") cb({ tipo: "soltou", caminhos: p.paths });
    });
  },
  revelarExportado: (ws, caminho) => revealExported(ws, caminho),
};
