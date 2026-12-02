// Chromium/Brave headless próprio (perfil temporário) pelo DevTools: abre, espera, roda passos e captura.
// Só encerra o processo que ele mesmo abriu. O binário direto do Brave: o /usr/bin/brave carrega os
// flags do usuário (extensões como o Dark Reader escurecem a página).
import { spawn } from "node:child_process";
import { existsSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import path from "node:path";

export async function abrirNavegador({ binario = process.env.NAVEGADOR ?? (existsSync("/opt/brave-bin/brave") ? "/opt/brave-bin/brave" : "brave"), gpu = false } = {}) {
  const perfil = mkdtempSync(path.join(process.env.TMPDIR ?? tmpdir(), "croqui-cdp-"));
  const args = ["--headless=new", "--no-first-run", "--no-default-browser-check", `--user-data-dir=${perfil}`, "--remote-debugging-port=0", "--window-size=1440,960", "--hide-scrollbars",
    "--force-color-profile=srgb", "about:blank"];
  if (!gpu) args.unshift("--disable-gpu");
  const proc = spawn(binario, args, { stdio: ["ignore", "ignore", "pipe"] });
  const porta = await new Promise((ok, erro) => {
    let buf = "";
    proc.stderr.on("data", (d) => {
      buf += d;
      const m = buf.match(/DevTools listening on ws:\/\/127\.0\.0\.1:(\d+)/);
      if (m) ok(Number(m[1]));
    });
    setTimeout(() => erro(new Error("sem DevTools: " + buf.slice(-400))), 20000);
  });
  const fechar = () => {
    try {
      proc.kill("SIGTERM");
    } catch {}
    setTimeout(() => {
      try {
        proc.kill("SIGKILL");
      } catch {}
      rmSync(perfil, { recursive: true, force: true });
    }, 1500);
  };
  return { porta, fechar, pid: proc.pid };
}

export async function novaAba(porta, url, { largura = 1440, altura = 960, escala = 1, movel = false } = {}) {
  const alvo = await (await fetch(`http://127.0.0.1:${porta}/json/new?about:blank`, { method: "PUT" })).json();
  const ws = new WebSocket(alvo.webSocketDebuggerUrl);
  await new Promise((r) => (ws.onopen = r));
  let id = 0;
  const pend = new Map();
  const ouvintes = [];
  const avisos = [];
  ws.onmessage = (ev) => {
    const m = JSON.parse(ev.data);
    if (m.id && pend.has(m.id)) {
      pend.get(m.id)(m);
      pend.delete(m.id);
    }
    if (m.method === "Runtime.exceptionThrown") avisos.push("EXC " + (m.params.exceptionDetails.exception?.description ?? m.params.exceptionDetails.text).slice(0, 400));
    if (m.method === "Runtime.consoleAPICalled" && (m.params.type === "error" || m.params.type === "warning")) avisos.push(m.params.type + " " + m.params.args.map((a) => a.value ?? a.description).join(" ").slice(0, 300));
    for (const o of ouvintes) o(m);
  };
  const enviar = (method, params = {}) =>
    new Promise((r) => {
      const i = ++id;
      pend.set(i, r);
      ws.send(JSON.stringify({ id: i, method, params }));
    });
  await enviar("Page.enable");
  await enviar("Runtime.enable");
  await enviar("Emulation.setDeviceMetricsOverride", { width: largura, height: altura, deviceScaleFactor: escala, mobile: movel });
  if (movel) await enviar("Emulation.setTouchEmulationEnabled", { enabled: true });
  // Aba em primeiro plano e com foco: sem isso o headless estrangula timers e rAF.
  await enviar("Page.bringToFront");
  await enviar("Emulation.setFocusEmulationEnabled", { enabled: true });
  await enviar("Page.navigate", { url });
  const avaliar = async (expr) => {
    const r = await enviar("Runtime.evaluate", { expression: expr, returnByValue: true, awaitPromise: true });
    if (r.result?.exceptionDetails) throw new Error(r.result.exceptionDetails.exception?.description ?? "erro no evaluate");
    return r.result?.result?.value;
  };
  const esperar = async (expr, ms = 30000) => {
    const t0 = Date.now();
    for (;;) {
      if (await avaliar(`!!(${expr})`).catch(() => false)) return Date.now() - t0;
      if (Date.now() - t0 > ms) throw new Error(`tempo esgotado esperando ${expr}`);
      await new Promise((r) => setTimeout(r, 50));
    }
  };
  const capturar = async (arquivo) => {
    const s = await enviar("Page.captureScreenshot", { format: "png" });
    writeFileSync(arquivo, Buffer.from(s.result.data, "base64"));
  };
  const mouse = (type, x, y, extra = {}) => enviar("Input.dispatchMouseEvent", { type, x, y, button: "left", buttons: type === "mouseReleased" ? 0 : 1, clickCount: 1, ...extra });
  return { enviar, avaliar, esperar, capturar, mouse, avisos, ouvintes, fechar: () => ws.close() };
}
