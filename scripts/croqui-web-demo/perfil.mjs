// Perfil de CPU durante o arrasto (Pan) na cena grande: funções com mais tempo próprio.
import { abrirNavegador, novaAba } from "./cdp.mjs";

const url = process.argv[2] ?? "http://localhost:5181/?abrir=local";
const pausa = (ms) => new Promise((r) => setTimeout(r, ms));
const nav = await abrirNavegador();
const aba = await novaAba(nav.porta, url);
try {
  await aba.esperar("document.querySelector('[data-sicro-croqui] canvas')", 60000);
  await aba.esperar("performance.getEntriesByType('resource').filter((e) => /\\/arquivo\\//.test(e.name)).length >= 2", 60000);
  await pausa(2000);
  await aba.enviar("Input.dispatchKeyEvent", { type: "keyDown", key: "h", code: "KeyH", text: "h" });
  await aba.enviar("Profiler.enable");
  await aba.enviar("Profiler.setSamplingInterval", { interval: 200 });
  await aba.enviar("Profiler.start");
  let x = 560;
  let y = 480;
  await aba.mouse("mousePressed", x, y);
  for (let i = 0; i < 60; i++) {
    x += 8 * (i < 30 ? 1 : -1);
    await aba.enviar("Input.dispatchMouseEvent", { type: "mouseMoved", x, y, button: "left", buttons: 1 });
    await pausa(16);
  }
  await aba.mouse("mouseReleased", x, y);
  for (let i = 0; i < 20; i++) {
    await aba.enviar("Input.dispatchMouseEvent", { type: "mouseWheel", x: 620, y: 480, deltaX: 0, deltaY: i < 10 ? -120 : 120 });
    await pausa(16);
  }
  const { result } = await aba.enviar("Profiler.stop");
  const p = result.profile;
  const porId = new Map(p.nodes.map((n) => [n.id, n]));
  const conta = new Map();
  for (const s of p.samples) conta.set(s, (conta.get(s) ?? 0) + 1);
  const tot = new Map();
  let total = 0;
  for (const [id, c] of conta) {
    const n = porId.get(id);
    const nome = `${n.callFrame.functionName || "(anônima)"} ${n.callFrame.url.split("/").pop()}:${n.callFrame.lineNumber}:${n.callFrame.columnNumber}`;
    tot.set(nome, (tot.get(nome) ?? 0) + c);
    total += c;
  }
  for (const [k, v] of [...tot].sort((a, b) => b[1] - a[1]).slice(0, 25)) console.log(String(Math.round((v / total) * 1000) / 10).padStart(5) + "%", k);
} finally {
  aba.fechar();
  nav.fechar();
}
