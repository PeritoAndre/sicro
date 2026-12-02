// Fluxo de ponta a ponta na demo: edita → salva sozinho → "Levar para o laudo" → conflito 409 → "Manter a minha" → renomear.
import { abrirNavegador, novaAba } from "./cdp.mjs";

const base = process.argv[2] ?? "http://localhost:5181";
const P = "263";
const lista = async () => (await fetch(`${base}/api/laudo/${P}/croquis`)).json();
const local = async () => (await lista()).find((c) => c.tipo === "transito");
const pausa = (ms) => new Promise((r) => setTimeout(r, ms));
let falhas = 0;
const conferir = (ok, txt) => {
  console.log(`${ok ? "ok   " : "FALHA"} ${txt}`);
  if (!ok) falhas++;
};

const nav = await abrirNavegador();
const aba = await novaAba(nav.porta, `${base}/?abrir=local`);
try {
  await aba.esperar("document.querySelector('[data-sicro-croqui] canvas')", 60000);
  await pausa(1500);
  const antes = await local();

  // Uma cota: ferramenta pela tecla M, dois cliques na folha.
  await aba.enviar("Input.dispatchKeyEvent", { type: "keyDown", key: "m", code: "KeyM", text: "m" });
  await aba.enviar("Input.dispatchKeyEvent", { type: "keyUp", key: "m", code: "KeyM" });
  for (const [x, y] of [[500, 400], [700, 420]]) {
    await aba.mouse("mousePressed", x, y);
    await aba.mouse("mouseReleased", x, y);
    await pausa(150);
  }
  await aba.esperar("/Alterado|Salvando|Salvo/.test(document.querySelector('header').innerText)", 5000).catch(() => {});
  await pausa(4500);
  const depois = await local();
  conferir(depois.versao > antes.versao, `salvou sozinho (versão ${antes.versao} → ${depois.versao})`);
  const barra = await aba.avaliar("document.querySelector('header').innerText");
  conferir(/Salvo\s*\d\d:\d\d/.test(barra), `barra mostra "Salvo hh:mm" (${JSON.stringify(barra)})`);

  // Levar para o laudo.
  await aba.avaliar("document.querySelector('[aria-haspopup=menu]').click()");
  await pausa(200);
  await aba.avaliar("document.querySelector('[role=menu] [role=menuitem]').click()");
  await aba.esperar("window.__demo.eventos.length > 0", 30000);
  const ev = await aba.avaliar("window.__demo.eventos[0]");
  conferir(/^[0-9a-f]{64}$/.test(ev.pngHash) && ev.largura > 0, `aoLevarParaLaudo(${JSON.stringify(ev).slice(0, 140)}…)`);
  const png = await fetch(`${base}/api/laudo/${P}/croqui/${ev.croqui}/png`);
  conferir(png.ok && png.headers.get("content-type") === "image/png", "PUT …/png gravou a imagem");
  await pausa(500);
  await aba.avaliar("document.querySelector('[aria-haspopup=menu]').click()");
  await pausa(200);
  const item = await aba.avaliar("document.querySelector('[role=menu] [role=menuitem]').innerText");
  conferir(/Atualizar Figura 1/.test(item), `item do menu agora: "${item.trim()}"`);
  await aba.avaliar("document.querySelector('[aria-haspopup=menu]').click()");

  // Outro perito grava: a próxima gravação dá 409.
  await fetch(`${base}/demo/conflito/${P}/${ev.croqui}`, { method: "POST" });
  await aba.enviar("Input.dispatchKeyEvent", { type: "keyDown", key: "m", code: "KeyM", text: "m" });
  for (const [x, y] of [[520, 600], [760, 640]]) {
    await aba.mouse("mousePressed", x, y);
    await aba.mouse("mouseReleased", x, y);
    await pausa(150);
  }
  await aba.esperar("/alterado em outro lugar/.test(document.body.innerText)", 10000).catch(() => {});
  conferir(await aba.avaliar("/alterado em outro lugar/.test(document.body.innerText)"), "409 mostra a faixa de conflito");
  const v409 = (await local()).versao;
  await aba.avaliar("[...document.querySelectorAll('[role=alert] button')].find(b => /Manter/.test(b.innerText)).click()");
  await pausa(2500);
  conferir((await local()).versao === v409 + 1 && !(await aba.avaliar(`[...document.querySelectorAll("[role=alert]")].some((e) => /alterado em outro lugar/.test(e.innerText) && e.querySelector("button"))`)), "\"Manter a minha\" grava por cima e some a faixa");

  // Renomear pelo título.
  await aba.avaliar("document.querySelector('header button[title=Renomear]').click()");
  await pausa(200);
  await aba.avaliar(`(() => { const i = document.querySelector('header input'); const set = Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, 'value').set; set.call(i, 'Croqui do cruzamento'); i.dispatchEvent(new Event('input', { bubbles: true })); i.dispatchEvent(new KeyboardEvent('keydown', { key: 'Enter', bubbles: true })); })()`);
  await pausa(2000);
  conferir((await local()).nome === "Croqui do cruzamento", `renomeado no servidor: "${(await local()).nome}"`);

  // Desfazer pela barra.
  const podia = await aba.avaliar("!document.querySelector('[aria-label=Desfazer]').disabled");
  conferir(podia, "desfazer habilitado depois de editar");
  if (aba.avisos.length) console.log("avisos do console:\n  " + aba.avisos.slice(0, 8).join("\n  "));
} catch (e) {
  console.log("ERRO", e.message, aba.avisos.slice(0, 6));
  falhas++;
} finally {
  aba.fechar();
  nav.fechar();
}
process.exitCode = falhas ? 1 : 0;
