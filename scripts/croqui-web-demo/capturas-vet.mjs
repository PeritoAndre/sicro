// Capturas do croqui veterinário na demo. Uso: node scripts/croqui-web-demo/capturas-vet.mjs <pasta> [url-base]
import { mkdirSync, writeFileSync } from "node:fs";
import path from "node:path";
import { abrirNavegador, novaAba } from "./cdp.mjs";

const pasta = process.argv[2] ?? "capturas";
const base = process.argv[3] ?? "http://localhost:5181/";
mkdirSync(pasta, { recursive: true });
const PRONTO = "document.querySelector('[data-sicro-croqui] [data-vet-regioes] path')";
const CENAS = [
  { nome: "vet-editor-desktop", q: "?abrir=veterinaria", pronto: PRONTO },
  { nome: "vet-editor-celular", q: "?abrir=veterinaria", pronto: PRONTO, tela: { largura: 390, altura: 844, movel: true, escala: 2 } },
  { nome: "vet-novo", q: "?tipoNovo=veterinaria", pronto: PRONTO },
  { nome: "vet-lista", q: "?lista=1", pronto: "document.querySelector('[data-sicro-croqui] img')" },
  // Clica numa região e seleciona a marca: a ficha abre a edição.
  {
    nome: "vet-marcar",
    q: "?abrir=veterinaria",
    pronto: PRONTO,
    passo: `(() => { const p = document.querySelector('[data-sicro-croqui] path[data-regiao="mp_e_perna"]'); const r = p.getBoundingClientRect();
      p.dispatchEvent(new MouseEvent('click', { bubbles: true, clientX: r.x + r.width / 2, clientY: r.y + r.height / 2 })); return true; })()`,
  },
  { nome: "vet-bovino-cabeca", q: "?tipoNovo=veterinaria", pronto: PRONTO, passo: `(() => { [...document.querySelectorAll('[data-sicro-croqui] button')].find(b => b.textContent === 'Bovino').click(); setTimeout(() => [...document.querySelectorAll('[data-sicro-croqui] button')].find(b => b.textContent === 'Cabeça').click(), 100); return true; })()` },
  { nome: "vet-equino-cabeca", q: "?tipoNovo=veterinaria", pronto: PRONTO, passo: `(() => { [...document.querySelectorAll('[data-sicro-croqui] button')].find(b => b.textContent === 'Equino').click(); setTimeout(() => [...document.querySelectorAll('[data-sicro-croqui] button')].find(b => b.textContent === 'Cabeça').click(), 100); return true; })()` },
];

const nav = await abrirNavegador();
try {
  for (const c of CENAS) {
    const aba = await novaAba(nav.porta, base + c.q, c.tela ?? { largura: 1440, altura: 960 });
    try {
      await aba.esperar(c.pronto, 60000);
      await new Promise((r) => setTimeout(r, 1200));
      if (c.passo) {
        await aba.avaliar(c.passo);
        await new Promise((r) => setTimeout(r, 700));
      }
      const arq = path.join(pasta, `${c.nome}.png`);
      await aba.capturar(arq);
      console.log(arq, aba.avisos.length ? `\n  avisos: ${aba.avisos.slice(0, 4).join("\n  ")}` : "");
    } catch (e) {
      console.log(`${c.nome}: FALHOU ${e.message}\n  ${aba.avisos.slice(0, 6).join("\n  ")}`);
    } finally {
      aba.fechar();
    }
  }
  // A figura do laudo ("limpo") e a técnica, geradas pelo editor via "Levar para o laudo" (PNG gravado no servidor falso).
  const aba = await novaAba(nav.porta, base + "?abrir=veterinaria", { largura: 1440, altura: 960 });
  try {
    await aba.esperar(PRONTO, 60000);
    await new Promise((r) => setTimeout(r, 1000));
    await aba.avaliar("document.querySelector('[aria-haspopup=menu]').click()");
    await new Promise((r) => setTimeout(r, 400));
    await aba.capturar(path.join(pasta, "vet-menu-exportar.png"));
    await aba.avaliar("[...document.querySelectorAll('[role=menuitem]')][0].click()");
    await new Promise((r) => setTimeout(r, 4000));
    const b64 = await aba.avaliar(`(async () => { const l = await (await fetch('/api/laudo/263/croquis')).json(); const v = l.find(x => x.tipo === 'veterinaria');
      const r = await fetch('/api/laudo/263/croqui/' + v.id + '/png'); if (!r.ok) return 'ERRO ' + r.status; const b = new Uint8Array(await r.arrayBuffer()); let s=''; for (const x of b) s += String.fromCharCode(x); return btoa(s); })()`);
    if (b64.startsWith("ERRO")) console.log("figura:", b64);
    else writeFileSync(path.join(pasta, "vet-figura-laudo.png"), Buffer.from(b64, "base64"));
    console.log("figura ok", aba.avisos.slice(0, 4));
  } finally {
    aba.fechar();
  }
} finally {
  nav.fechar();
}
