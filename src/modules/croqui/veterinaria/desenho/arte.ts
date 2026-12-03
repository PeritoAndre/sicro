/** URLs das pranchas (arquivos do catálogo) e a imagem decodificada para o canvas da exportação. */

const URLS = import.meta.glob<string>("../arte/*.webp", { eager: true, query: "?url", import: "default" });

export function urlDaPrancha(imagem: string): string | null {
  return URLS[`../arte/${imagem}`] ?? null;
}

const bitmaps = new Map<string, Promise<CanvasImageSource>>();

/** Pela fetch e blob: o canvas não fica "contaminado" no WebKit do desktop. */
export function imagemDaPrancha(imagem: string): Promise<CanvasImageSource> {
  const url = urlDaPrancha(imagem);
  if (!url) return Promise.reject(new Error(`prancha ${imagem} ausente`));
  let p = bitmaps.get(url);
  if (!p) {
    p = fetch(url)
      .then((r) => (r.ok ? r.blob() : Promise.reject(new Error(`HTTP ${r.status}`))))
      .then((b) => createImageBitmap(b));
    p.catch(() => bitmaps.delete(url));
    bitmaps.set(url, p);
  }
  return p;
}
