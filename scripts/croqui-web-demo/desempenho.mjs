// Mede o croqui web na demo: tempo até interativo e quadros por segundo arrastando (Pan) e com zoom (roda).
// Uso: node scripts/croqui-web-demo/desempenho.mjs [url] [cpu=1] [rodadas=3]
// "Interativo" = folha desenhada com o fundo de satélite e a foto de drone carregados (+2 quadros).
import { abrirNavegador, novaAba } from "./cdp.mjs";

const url = process.argv[2] ?? "http://localhost:5181/?abrir=local";
const cpu = Number(process.argv[3] ?? 1);
const rodadas = Number(process.argv[4] ?? 3);
/** MODO=sicro mede o build normal do SICRO (dist/, Tauri de mentira) no mesmo navegador. */
const SICRO = process.env.MODO === "sicro";
const pausa = (ms) => new Promise((r) => setTimeout(r, ms));
const W = 1440;
const H = 960;

const GRAVADOR = `(() => {
  const q = (window.__q = { t: [], on: true });
  const f = (t) => { if (!q.on) return; q.t.push(t); requestAnimationFrame(f); };
  requestAnimationFrame(f);
  window.__lt = window.__lt || [];
  if (!window.__ltObs) { window.__ltObs = new PerformanceObserver((l) => window.__lt.push(...l.getEntries().map((e) => e.duration))); window.__ltObs.observe({ type: "longtask" }); }
})()`;
const RESUMO = `(() => {
  const q = window.__q; q.on = false;
  const d = q.t.slice(1).map((t, i) => t - q.t[i]).sort((a, b) => a - b);
  const total = q.t[q.t.length - 1] - q.t[0];
  return { fps: Math.round(((q.t.length - 1) / total) * 1000 * 10) / 10, p95ms: Math.round(d[Math.floor(d.length * 0.95)] * 10) / 10, pior: Math.round(d[d.length - 1]), quadros: q.t.length };
})()`;

function mediana(v) {
  const s = [...v].sort((a, b) => a - b);
  return s[Math.floor(s.length / 2)];
}

const res = { tti: [], bundle: [], montar: [], pan: [], zoom: [] };
const nav = await abrirNavegador({ gpu: process.env.GPU === "1" });
try {
  for (let r = 0; r < rodadas; r++) {
    const aba = await novaAba(nav.porta, "about:blank", { largura: W, altura: H });
    if (cpu > 1) await aba.enviar("Emulation.setCPUThrottlingRate", { rate: cpu });
    await aba.enviar("Network.enable");
    await aba.enviar("Network.setCacheDisabled", { cacheDisabled: true });
    await aba.enviar("Page.navigate", { url });
    if (SICRO) {
      // Build normal do SICRO com o Tauri de mentira: Início → caso → Croquis → "Croqui do local".
      await aba.esperar(`document.querySelector('[title="/caso263"]')`, 60000);
      await aba.avaliar(`document.querySelector('[title="/caso263"]').click()`);
      await pausa(1000);
      await aba.avaliar("location.hash = '#/croqui'");
      await aba.esperar("[...document.querySelectorAll('button')].some((b) => /Croqui do local/.test(b.innerText))", 60000);
      await aba.avaliar("window.__t0 = performance.now(); [...document.querySelectorAll('button')].find((b) => /Croqui do local/.test(b.innerText)).click()");
    }
    await aba.esperar("document.querySelector('.konvajs-content canvas')", 120000);
    await aba.esperar(`performance.getEntriesByType("resource").filter((e) => /\\/arquivo\\//.test(e.name) && e.responseEnd > 0).length >= ${process.env.ARQUIVOS ?? 2}`, 120000);
    const tti = await aba.avaliar("new Promise((ok) => requestAnimationFrame(() => requestAnimationFrame(() => ok(performance.now()))))");
    if (SICRO) {
      res.montar.push(tti - (await aba.avaliar("window.__t0")));
    } else {
      const js = await aba.avaliar("({ bundle: window.__demo.bundleEm, montar: window.__demo.inicio })");
      res.tti.push(tti);
      res.bundle.push(js.bundle);
      res.montar.push(tti - js.montar);
    }
    await pausa(1500);

    // Pan: ferramenta H e arrasto de 480 px em 60 passos.
    await aba.enviar("Input.dispatchKeyEvent", { type: "keyDown", key: "h", code: "KeyH", text: "h" });
    await aba.enviar("Input.dispatchKeyEvent", { type: "keyUp", key: "h", code: "KeyH" });
    await aba.avaliar(GRAVADOR);
    let x = 560;
    let y = 480;
    await aba.mouse("mousePressed", x, y);
    for (let i = 0; i < 60; i++) {
      x += 8 * (i < 30 ? 1 : -1);
      y += 4 * (i < 30 ? 1 : -1);
      await aba.enviar("Input.dispatchMouseEvent", { type: "mouseMoved", x, y, button: "left", buttons: 1 });
      await pausa(16);
    }
    await aba.mouse("mouseReleased", x, y);
    res.pan.push(await aba.avaliar(RESUMO));

    // Zoom: 40 passos de roda no centro (entra e sai).
    await aba.avaliar(GRAVADOR);
    for (let i = 0; i < 40; i++) {
      await aba.enviar("Input.dispatchMouseEvent", { type: "mouseWheel", x: 620, y: 480, deltaX: 0, deltaY: i < 20 ? -120 : 120 });
      await pausa(16);
    }
    await pausa(100);
    res.zoom.push(await aba.avaliar(RESUMO));
    const lt = await aba.avaliar("window.__lt || []");
    if (r === 0) console.log(`  tarefas longas na interação: ${lt.length} (maior ${Math.round(Math.max(0, ...lt))} ms)`);
    if (aba.avisos.length && r === 0) console.log("  avisos:", aba.avisos.slice(0, 3));
    aba.fechar();
  }
} finally {
  nav.fechar();
}
const f = (v) => `${Math.round(mediana(v))} ms`;
console.log(`CPU ${cpu}× · ${rodadas} rodadas (mediana) · ${W}×${H}`);
if (!SICRO) console.log(`  bundle carregado e executado: ${f(res.bundle)} após a navegação`);
console.log(`  ${SICRO ? "clique no croqui" : "montar"} → interativo (folha + fundo + drone): ${f(res.montar)}`);
if (!SICRO) console.log(`  navegação → interativo: ${f(res.tti)}`);
const q = (k) => `${mediana(res[k].map((x) => x.fps))} fps (p95 ${mediana(res[k].map((x) => x.p95ms))} ms, pior quadro ${mediana(res[k].map((x) => x.pior))} ms)`;
console.log(`  arrastar (Pan): ${q("pan")}`);
console.log(`  zoom (roda): ${q("zoom")}`);
