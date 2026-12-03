// Croqui veterinário montado pelo pciCroqui do LUPA (página de scripts do LUPA + servidor falso).
// Uso: node capturas-lupa.mjs <pasta> <url-demo-sicro> <url-pagina-lupa>
import { mkdirSync, writeFileSync } from "node:fs";
import path from "node:path";
import { abrirNavegador, novaAba } from "./cdp.mjs";
const [pasta, demo, lupa] = process.argv.slice(2);
mkdirSync(pasta, { recursive: true });
const espera = (ms) => new Promise((r) => setTimeout(r, ms));
const nav = await abrirNavegador();
try {
  // Semeia a perícia 263 pela página da demo.
  const s = await novaAba(nav.porta, demo + "?lista=1", { largura: 1440, altura: 960 });
  await s.esperar("document.querySelector('[data-sicro-croqui] img')", 60000);
  s.fechar();
  for (const tela of [{ nome: "desktop", largura: 1440, altura: 960 }, { nome: "celular", largura: 390, altura: 844, movel: true, escala: 2 }]) {
    const a = await novaAba(nav.porta, lupa, tela);
    await a.esperar("!!window.pciCroqui && document.readyState === 'complete'");
    const vet = await a.avaliar("fetch('/api/laudo/263/croquis').then(r => r.json()).then(l => l.find(x => x.tipo === 'veterinaria').id)");
    await a.avaliar(`pciCroqui.abrir(JSON.stringify({ pericia: 263, croqui: ${JSON.stringify(vet)}, esquema: 12, somenteLeitura: false, figuraNoLaudo: null, figuraPrevista: 3 })), true`);
    await a.esperar("document.querySelector('[data-sicro-croqui] [data-vet-regioes] path')", 60000);
    await espera(1500);
    await a.capturar(path.join(pasta, `lupa-croqui-vet-${tela.nome}.png`));
    if (tela.nome === "desktop") {
      // Levar para o laudo: o evento chega ao LUPA pela fila do pciCroqui.
      await a.avaliar("document.querySelector('[aria-haspopup=menu]').click()");
      await espera(400);
      await a.capturar(path.join(pasta, "lupa-croqui-vet-menu.png"));
      await a.avaliar("[...document.querySelectorAll('[role=menuitem]')][0].click()");
      await espera(4000);
      const ev = await a.avaliar("pciCroqui.tirar()");
      console.log("eventos:", ev);
      await a.capturar(path.join(pasta, "lupa-croqui-vet-levado.png"));
      const b64 = await a.avaliar(`(async () => { const r = await fetch('/api/laudo/263/croqui/${vet}/png'); const b = new Uint8Array(await r.arrayBuffer()); let s=''; for (const x of b) s += String.fromCharCode(x); return btoa(s); })()`);
      writeFileSync(path.join(pasta, "lupa-figura-do-laudo.png"), Buffer.from(b64, "base64"));
      // Novo croqui pelo LUPA (tipoNovo).
      await a.avaliar("pciCroqui.fechar(), true");
      await a.avaliar(`pciCroqui.abrir(JSON.stringify({ pericia: 263, croqui: null, tipoNovo: "veterinaria", esquema: 12, somenteLeitura: false, figuraNoLaudo: null, figuraPrevista: 3 })), true`);
      await a.esperar("document.querySelector('[data-sicro-croqui] [data-vet-regioes] path')", 60000);
      await espera(1200);
      await a.capturar(path.join(pasta, "lupa-croqui-vet-novo.png"));
    }
    console.log(tela.nome, a.avisos.slice(0, 5));
    a.fechar();
  }
} finally {
  nav.fechar();
}
