import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";
import { pdfDeJpeg } from "./pdf";

const jpeg = new Uint8Array(readFileSync(new URL("../hospedeiro/__fixtures__/drone-dji.jpg", import.meta.url)));

describe("pdfDeJpeg", () => {
  it("PDF de uma página com xref apontando para cada objeto", async () => {
    const bytes = new Uint8Array(await pdfDeJpeg(jpeg, 64, 48).arrayBuffer());
    const txt = new TextDecoder("latin1").decode(bytes);
    expect(txt.startsWith("%PDF-1.4")).toBe(true);
    expect(txt.trimEnd().endsWith("%%EOF")).toBe(true);
    const xref = Number(/startxref\n(\d+)/.exec(txt)![1]);
    expect(txt.slice(xref, xref + 4)).toBe("xref");
    const offs = [...txt.slice(xref).matchAll(/^(\d{10}) 00000 n $/gm)].map((m) => Number(m[1]));
    expect(offs).toHaveLength(5);
    offs.forEach((o, i) => expect(txt.slice(o, o + 7)).toBe(`${i + 1} 0 obj`));
    // Paisagem: A4 deitada.
    expect(txt).toContain("/MediaBox [0 0 841.89 595.28]");
    expect(txt).toContain(`/Length ${jpeg.length}`);
  });
});
