// Compara exiftool e exifr nas mesmas fotos (campos do croqui). Uso: node scripts/comparar-exif.mjs foto.jpg…
import exifr from "exifr";
import { readFileSync } from "node:fs";
import { execFileSync } from "node:child_process";

const campos = ["Composite:GPSLatitude", "Composite:GPSLongitude", "GPS:GPSAltitude", "XMP-drone-dji:AbsoluteAltitude", "XMP-drone-dji:RelativeAltitude", "XMP-drone-dji:GimbalPitchDegree", "XMP-drone-dji:GimbalYawDegree", "XMP-drone-dji:GimbalRollDegree", "XMP-drone-dji:FlightYawDegree", "Composite:FOV", "ExifIFD:FocalLengthIn35mmFormat"];

for (const f of process.argv.slice(2)) {
  const et = JSON.parse(execFileSync("exiftool", ["-n", "-j", "-G1", "-s", ...campos.map((c) => "-" + c), f]).toString())[0];
  const r = await exifr.parse(readFileSync(f), { tiff: true, exif: true, gps: true, xmp: true, mergeOutput: false, translateValues: false, reviveValues: true });
  const dji = r?.["drone-dji"] ?? {};
  const f35 = r?.exif?.FocalLengthIn35mmFormat;
  const nosso = {
    "Composite:GPSLatitude": r?.gps?.latitude,
    "Composite:GPSLongitude": r?.gps?.longitude,
    "GPS:GPSAltitude": r?.gps?.GPSAltitude,
    "XMP-drone-dji:AbsoluteAltitude": dji.AbsoluteAltitude,
    "XMP-drone-dji:RelativeAltitude": dji.RelativeAltitude,
    "XMP-drone-dji:GimbalPitchDegree": dji.GimbalPitchDegree,
    "XMP-drone-dji:GimbalYawDegree": dji.GimbalYawDegree,
    "XMP-drone-dji:GimbalRollDegree": dji.GimbalRollDegree,
    "XMP-drone-dji:FlightYawDegree": dji.FlightYawDegree,
    "Composite:FOV": f35 ? (2 * Math.atan(36 / (2 * f35)) * 180) / Math.PI : undefined,
    "ExifIFD:FocalLengthIn35mmFormat": f35,
  };
  console.log("\n" + f);
  for (const c of campos) {
    const a = et[c] === undefined ? "—" : Number(et[c]);
    const b = nosso[c] === undefined ? "—" : Number(nosso[c]);
    const ok = a === "—" ? b === "—" : Math.abs(a - b) < 1e-6 * Math.max(1, Math.abs(a));
    console.log(`  ${ok ? "igual" : "DIFERE"}  ${c.padEnd(34)} exiftool=${a}  exifr=${b}`);
  }
}
