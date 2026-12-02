// Valores esperados = `exiftool -n` na mesma foto (escrita pelo exiftool com as tags de um DJI).
import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";
import { fovPelaFocal35, lerMetadados } from "./exif";

const foto = readFileSync(new URL("./__fixtures__/drone-dji.jpg", import.meta.url));

describe("lerMetadados (exifr) bate com o exiftool", () => {
  it("GPS, altitude, gimbal e FOV", async () => {
    const m = await lerMetadados(new Uint8Array(foto));
    const v = (g: string, t: string) => Number(m.entries.find((e) => e.group === g && e.tag === t)?.value);
    expect(v("Composite", "GPSLatitude")).toBeCloseTo(0.0339, 9);
    expect(v("Composite", "GPSLongitude")).toBeCloseTo(-51.0508, 9);
    expect(v("GPS", "GPSAltitude")).toBe(62.5);
    expect(v("XMP-drone-dji", "AbsoluteAltitude")).toBe(62.5);
    expect(v("XMP-drone-dji", "RelativeAltitude")).toBe(45.2);
    expect(v("XMP-drone-dji", "GimbalPitchDegree")).toBe(-90);
    expect(v("XMP-drone-dji", "GimbalYawDegree")).toBe(12.3);
    expect(v("XMP-drone-dji", "GimbalRollDegree")).toBe(0);
    expect(v("XMP-drone-dji", "FlightYawDegree")).toBe(12.1);
    expect(v("Composite", "FOV")).toBeCloseTo(73.7398575770811, 3);
  });

  it("GPS vem antes, como no exiftool (o croqui pega o primeiro)", async () => {
    const m = await lerMetadados(new Uint8Array(foto));
    expect(m.entries.findIndex((e) => /^GPS ?Latitude$/i.test(e.tag))).toBe(0);
  });

  it("FOV pela focal de 35 mm", () => {
    expect(fovPelaFocal35(24)).toBeCloseTo(73.74, 2);
  });
});
