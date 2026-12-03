// Capturas da demo em 1440×960 e 390×844. Uso: node scripts/croqui-web-demo/capturas.mjs <pasta> [url-base]
import { mkdirSync } from "node:fs";
import path from "node:path";
import { abrirNavegador, novaAba } from "./cdp.mjs";

const pasta = process.argv[2] ?? "capturas";
const base = process.argv[3] ?? "http://localhost:5181/";
mkdirSync(pasta, { recursive: true });

const TELAS = [
  { nome: "desktop", largura: 1440, altura: 960 },
  { nome: "celular", largura: 390, altura: 844, movel: true, escala: 2 },
];
const CENAS = [
  { nome: "laudo", q: "", pronto: "document.querySelector('.card')" },
  { nome: "lista", q: "?lista=1", pronto: "document.querySelector('[data-sicro-croqui] img')", espera: 800 },
  { nome: "viario", q: "?abrir=local", pronto: "document.querySelectorAll('[data-sicro-croqui] canvas').length > 0", espera: 3500 },
  {
    nome: "viario-exportar",
    q: "?abrir=local",
    pronto: "document.querySelectorAll('[data-sicro-croqui] canvas').length > 0",
    espera: 3000,
    passo: "document.querySelector('[aria-haspopup=menu]').click()",
  },
  { nome: "corporal", q: "?abrir=corporal", pronto: "document.querySelectorAll('[data-sicro-croqui] canvas').length > 0", espera: 2000 },
  { nome: "veterinaria", q: "?abrir=veterinaria", pronto: "document.querySelector('[data-sicro-croqui] [data-vet-regioes]')", espera: 1200 },
  { nome: "odonto", q: "?abrir=odonto", pronto: "document.querySelector('[data-sicro-croqui] .odonto-dente')", espera: 800 },
  { nome: "planta", q: "?abrir=planta", pronto: "document.querySelectorAll('[data-sicro-croqui] canvas').length > 0", espera: 2000 },
  { nome: "novo-transito", q: "?tipoNovo=transito", pronto: "document.querySelector('[data-sicro-croqui] input')", espera: 1500 },
];

const nav = await abrirNavegador();
try {
  for (const t of TELAS) {
    for (const c of CENAS) {
      const aba = await novaAba(nav.porta, base + c.q, t);
      try {
        await aba.esperar(c.pronto, 60000);
        if (c.espera) await new Promise((r) => setTimeout(r, c.espera));
        if (c.passo) {
          await aba.avaliar(c.passo);
          await new Promise((r) => setTimeout(r, 400));
        }
        const arq = path.join(pasta, `${c.nome}-${t.nome}.png`);
        await aba.capturar(arq);
        console.log(arq, aba.avisos.length ? `\n  avisos: ${aba.avisos.slice(0, 4).join("\n  ")}` : "");
      } catch (e) {
        console.log(`${c.nome}-${t.nome}: FALHOU ${e.message}\n  ${aba.avisos.slice(0, 6).join("\n  ")}`);
      } finally {
        aba.fechar();
      }
    }
  }
} finally {
  nav.fechar();
}
