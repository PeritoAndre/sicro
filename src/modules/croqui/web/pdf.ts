/** PDF de uma página A4 com a imagem centrada (JPEG embutido como está, sem biblioteca). */

const A4: [number, number] = [595.28, 841.89];
const MARGEM = 28.35; // 1 cm

export function pdfDeJpeg(jpeg: Uint8Array, largura: number, altura: number): Blob {
  const [pw, ph] = largura >= altura ? [A4[1], A4[0]] : A4;
  const k = Math.min((pw - 2 * MARGEM) / largura, (ph - 2 * MARGEM) / altura);
  const iw = largura * k;
  const ih = altura * k;
  const f = (n: number) => n.toFixed(2);
  const conteudo = `q ${f(iw)} 0 0 ${f(ih)} ${f((pw - iw) / 2)} ${f((ph - ih) / 2)} cm /Im0 Do Q`;

  const enc = new TextEncoder();
  const partes: Uint8Array[] = [];
  const offsets: number[] = [];
  let tam = 0;
  const pôr = (p: string | Uint8Array) => {
    const b = typeof p === "string" ? enc.encode(p) : p;
    partes.push(b);
    tam += b.length;
  };
  const objeto = (n: number, corpo: string, stream?: Uint8Array) => {
    offsets[n] = tam;
    pôr(`${n} 0 obj\n${corpo}\n`);
    if (stream) {
      pôr("stream\n");
      pôr(stream);
      pôr("\nendstream\n");
    }
    pôr("endobj\n");
  };

  pôr("%PDF-1.4\n%\xE2\xE3\xCF\xD3\n");
  objeto(1, "<< /Type /Catalog /Pages 2 0 R >>");
  objeto(2, "<< /Type /Pages /Kids [3 0 R] /Count 1 >>");
  objeto(3, `<< /Type /Page /Parent 2 0 R /MediaBox [0 0 ${f(pw)} ${f(ph)}] /Resources << /XObject << /Im0 4 0 R >> >> /Contents 5 0 R >>`);
  objeto(
    4,
    `<< /Type /XObject /Subtype /Image /Width ${largura} /Height ${altura} /ColorSpace /DeviceRGB /BitsPerComponent 8 /Filter /DCTDecode /Length ${jpeg.length} >>`,
    jpeg,
  );
  const c = enc.encode(conteudo);
  objeto(5, `<< /Length ${c.length} >>`, c);

  const xref = tam;
  let tabela = "xref\n0 6\n0000000000 65535 f \n";
  for (let i = 1; i <= 5; i++) tabela += `${String(offsets[i]).padStart(10, "0")} 00000 n \n`;
  pôr(tabela);
  pôr(`trailer\n<< /Size 6 /Root 1 0 R >>\nstartxref\n${xref}\n%%EOF\n`);
  return new Blob(partes as BlobPart[], { type: "application/pdf" });
}
