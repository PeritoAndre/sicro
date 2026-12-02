/** Onde diálogos e fantasmas de arraste entram: `document.body` no app; no bundle web, dentro do elemento montado (o CSS é escopado nele). */

let alvo: HTMLElement | null = null;

export function definirAlvoDoPortal(el: HTMLElement | null): void {
  alvo = el;
}

export function alvoDoPortal(): HTMLElement {
  return alvo ?? document.body;
}
