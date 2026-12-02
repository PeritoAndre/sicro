/**
 * Hospedeiro do croqui: tudo que o módulo pede para fora (documentos, arquivos, rede, diálogos).
 * Duas implementações: Tauri (SICRO desktop) e web (página do LUPA).
 */

import type {
  Croqui,
  CroquiDocPayload,
  DroneImportInput,
  DroneImportResult,
  ExportCroquiPngInput,
  NewCroquiInput,
} from "@domain/croqui";
import type { MapaBase } from "../engine/mapasBase";

export type CalibracaoPop = Record<string, readonly [number, number]>;

/** Mesmo formato do exiftool `-j -a -u -G1 -s`: grupo, nome curto, valor em texto. */
export interface MetadadosDaImagem {
  source: string;
  entries: { group: string; tag: string; value: string }[];
}

export interface EscolhaDeArquivo {
  titulo: string;
  extensoes: string[];
  multiplo?: boolean;
  /** Só o Tauri usa (pasta do caso). */
  pastaInicial?: string;
}

export type EventoDeArraste =
  | { tipo: "sobre" }
  | { tipo: "saiu" }
  | { tipo: "soltou"; caminhos: string[] };

export interface CroquiHospedeiro {
  readonly tipo: "tauri" | "web";

  // ----- Documentos -----
  listCroquis(ws: string): Promise<Croqui[]>;
  createCroqui(ws: string, input: NewCroquiInput): Promise<CroquiDocPayload>;
  readCroqui(ws: string, croquiId: string): Promise<CroquiDocPayload>;
  saveCroqui(ws: string, croquiId: string, doc: unknown): Promise<Croqui>;
  deleteCroqui(ws: string, croquiId: string): Promise<void>;

  // ----- Arquivos do croqui -----
  /** Grava o fundo de mapa; devolve o caminho que vai no documento. */
  saveCroquiBackground(ws: string, pngBase64: string, nome: string): Promise<string>;
  saveCroquiThumbnail(ws: string, croquiId: string, pngBase64: string): Promise<string>;
  /** PNG dos botões de exportar do editor; devolve onde ficou. */
  exportCroquiPng(ws: string, croquiId: string, input: ExportCroquiPngInput): Promise<string>;
  /** PDF (base64) dos botões de exportar; devolve onde ficou. */
  exportCroquiPdf(ws: string, croquiId: string, pdfBase64: string): Promise<string>;
  /** Correção de lente + recorte; o derivado vira arquivo do croqui. */
  importDroneImage(ws: string, input: DroneImportInput): Promise<DroneImportResult>;
  /** `caminho` como veio de `escolherArquivos`. */
  readAllImageMetadata(ws: string, caminho: string): Promise<MetadadosDaImagem>;
  loadPopCalibration(): Promise<CalibracaoPop>;
  savePopCalibration(c: CalibracaoPop): Promise<void>;

  // ----- Rede -----
  fetchOverpass(query: string): Promise<string>;
  geocodePlace(query: string): Promise<{ nome: string; lat: number; lon: number }[]>;
  /** URL que o `<img>` carrega (data URL no Tauri); `mapa` null = OSM de referência. */
  urlDoTile(mapa: MapaBase | null, z: number, x: number, y: number): Promise<string>;
  /** Mapas base que este hospedeiro serve; null = todos. */
  readonly mapasPermitidos: ReadonlySet<string> | null;

  // ----- Arquivos locais e janela -----
  /** Caminho gravado no documento (ou escolhido agora) → URL para `<img>`. */
  urlArquivo(ws: string, caminho: string): string | null;
  urlMiniatura(ws: string, croquiId: string, versao: string): string;
  /** Diálogo de abrir; vazio se cancelou. */
  escolherArquivos(o: EscolhaDeArquivo): Promise<string[]>;
  /** Imagem escolhida que vai ficar no documento: no web sobe para o servidor. */
  guardarImagem(ws: string, caminho: string): Promise<string>;
  /** Arrastar e soltar arquivos sobre a janela; devolve o "desligar". */
  aoArrastarArquivos(cb: (ev: EventoDeArraste) => void): Promise<() => void>;
  revelarExportado(ws: string, caminho: string): void;
}
