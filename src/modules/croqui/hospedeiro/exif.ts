/**
 * Metadados de foto no navegador (exifr), com os nomes do exiftool `-G1 -s` para o croqui ler igual.
 * Valores numéricos em texto, como no `exiftool -n`. Conferido contra o exiftool: scripts/comparar-exif.mjs.
 */

import exifr from "exifr";
import type { MetadadosDaImagem } from "./tipos";

type Bruto = Record<string, Record<string, unknown> | undefined>;

/** FOV horizontal pela focal equivalente a 35 mm (o Composite:FOV do exiftool, sem a correção de foco). */
export function fovPelaFocal35(f35: number): number {
  return (2 * Math.atan(36 / (2 * f35)) * 180) / Math.PI;
}

export async function lerMetadados(entrada: Blob | ArrayBuffer | Uint8Array): Promise<MetadadosDaImagem> {
  const dados = entrada instanceof Blob ? await entrada.arrayBuffer() : entrada;
  const r = ((await exifr.parse(dados, {
    tiff: true,
    exif: true,
    gps: true,
    xmp: true,
    mergeOutput: false,
    translateValues: false,
    reviveValues: true,
  })) ?? {}) as Bruto;
  const entries: MetadadosDaImagem["entries"] = [];
  const pôr = (group: string, tag: string, v: unknown) => {
    if (v === undefined || v === null || typeof v === "object") return;
    entries.push({ group, tag, value: String(v) });
  };
  // Composite primeiro: é o que o exiftool ordena antes (e onde o croqui procura o GPS).
  const gps = r.gps ?? {};
  pôr("Composite", "GPSLatitude", gps.latitude);
  pôr("Composite", "GPSLongitude", gps.longitude);
  const f35 = r.exif?.FocalLengthIn35mmFormat;
  if (typeof f35 === "number" && f35 > 0) pôr("Composite", "FOV", fovPelaFocal35(f35));
  pôr("GPS", "GPSAltitude", gps.GPSAltitude);
  for (const k of ["Make", "Model"]) pôr("IFD0", k, r.ifd0?.[k]);
  for (const k of ["FocalLength", "FocalLengthIn35mmFormat", "ExifImageWidth", "ExifImageHeight"]) pôr("ExifIFD", k, r.exif?.[k]);
  const dto = r.exif?.DateTimeOriginal;
  if (dto instanceof Date) pôr("ExifIFD", "DateTimeOriginal", dto.toISOString());
  for (const [k, v] of Object.entries(r["drone-dji"] ?? {})) pôr("XMP-drone-dji", k, v);
  return { source: "exifr", entries };
}
