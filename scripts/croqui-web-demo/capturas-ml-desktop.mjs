// Croqui de Medicina Legal no SICRO desktop (build dist/ com o Tauri de mentira do servidor da demo).
// Uso: pnpm exec vite build && node scripts/croqui-web-demo/capturas-ml-desktop.mjs <pasta> [url-base]
import { mkdirSync } from "node:fs";
import path from "node:path";
import { abrirNavegador, novaAba } from "./cdp.mjs";

const pasta = process.argv[2] ?? "capturas";
const base = process.argv[3] ?? "http://localhost:5181/";
mkdirSync(pasta, { recursive: true });
const espera = (ms) => new Promise((r) => setTimeout(r, ms));
const clicar = (t) => `(() => { const b = [...document.querySelectorAll('button,a,[role=button],[role=menuitem]')].find(b => b.textContent.trim().startsWith(${JSON.stringify(t)})); b?.click(); return !!b; })()`;
const PRONTO = "document.querySelector('[data-ml-regioes] path')";
const nav = await abrirNavegador();
try {
  const s = await novaAba(nav.porta, base + "?lista=1", { largura: 1440, altura: 960 });
  await s.esperar("window.__demo && window.__demo.pronto", 60000);
  s.fechar();
  const cenas = [
    { nome: "desktop-editor", passos: [clicar("Lesões · vítima 1")] },
    { nome: "desktop-selecionada", passos: [clicar("Lesões · vítima 1"), "(() => { document.querySelector('[data-n=\"1\"]').dispatchEvent(new PointerEvent('pointerdown', { bubbles: true, button: 0, pointerId: 1 })); document.querySelector('[data-ml-regioes]').ownerSVGElement.dispatchEvent(new PointerEvent('pointerup', { bubbles: true, pointerId: 1 })); return true; })()"] },
    { nome: "desktop-exportar", passos: [clicar("Lesões · vítima 1"), clicar("Exportar")] },
    { nome: "desktop-necropsia", passos: [clicar("Lesões · vítima 1"), clicar("Necropsia"), clicar("Músculos")] },
    { nome: "desktop-antigo-migrado", passos: [clicar("Corporal antigo")] },
    { nome: "desktop-novo", passos: [clicar("Medicina Legal")], pronto: "document.querySelector('img[alt=Frente]')" },
  ];
  for (const c of cenas) {
    const a = await novaAba(nav.porta, base + "sicro/", { largura: 1440, altura: 960 });
    try {
      await a.esperar("[...document.querySelectorAll('button')].some(b => b.textContent.includes('Perícia 263'))", 60000);
      await a.avaliar(clicar("Perícia 263"));
      await espera(1500);
      await a.avaliar(clicar("Croquis"));
      await espera(1500);
      for (const [i, p] of c.passos.entries()) {
        await a.avaliar(p);
        if (i === 0) await a.esperar(c.pronto ?? PRONTO, 30000);
        await espera(900);
      }
      const arq = path.join(pasta, `${c.nome}.png`);
      await a.capturar(arq);
      console.log(arq, a.avisos.slice(0, 4));
    } catch (e) {
      console.log(`${c.nome}: FALHOU ${e.message}`, a.avisos.slice(0, 6));
    } finally {
      a.fechar();
    }
  }
} finally {
  nav.fechar();
}
