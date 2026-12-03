// Capturas do croqui de Medicina Legal na demo. Uso: node scripts/croqui-web-demo/capturas-ml.mjs <pasta> [url-base]
import { mkdirSync, writeFileSync } from "node:fs";
import path from "node:path";
import { abrirNavegador, novaAba } from "./cdp.mjs";

const pasta = process.argv[2] ?? "capturas";
const base = process.argv[3] ?? "http://localhost:5181/";
mkdirSync(pasta, { recursive: true });
const PRONTO = "document.querySelector('[data-sicro-croqui] [data-ml-regioes] path')";
const espera = (ms) => new Promise((r) => setTimeout(r, ms));
/** Id do croqui corporal da demo pelo nome. */
const idDe = (nome) => `fetch('/api/laudo/263/croquis').then(r => r.json()).then(l => l.find(x => x.nome.startsWith(${JSON.stringify(nome)})).id)`;
const clicar = (texto) => `(() => { const b = [...document.querySelectorAll('[data-sicro-croqui] button')].find(b => b.textContent.trim().startsWith(${JSON.stringify(texto)})); b.click(); return !!b; })()`;
/** Pointer down/move/up numa região (coordenadas relativas à caixa dela), para marcar ou arrastar. */
const arrastar = (regiao, pts) => `(() => {
  const p = document.querySelector('[data-sicro-croqui] path[data-regiao=${JSON.stringify(regiao)}]'); const r = p.getBoundingClientRect(); const svg = p.ownerSVGElement;
  const ev = (t, [fx, fy], alvo) => alvo.dispatchEvent(new PointerEvent(t, { bubbles: true, pointerId: 1, button: 0, buttons: t === 'pointerup' ? 0 : 1, clientX: r.x + r.width * fx, clientY: r.y + r.height * fy }));
  const pts = ${JSON.stringify(pts)};
  ev('pointerdown', pts[0], p); for (const q of pts.slice(1)) ev('pointermove', q, svg); ev('pointerup', pts[pts.length - 1], svg); return true; })()`;

const nav = await abrirNavegador();
try {
  const cenas = [
    { nome: "ml-editor-desktop", croqui: "Lesões" },
    { nome: "ml-editor-celular", croqui: "Lesões", tela: { largura: 390, altura: 844, movel: true, escala: 2 } },
    { nome: "ml-selecionada", croqui: "Lesões", passo: `(() => { document.querySelector('[data-sicro-croqui] [data-n="2"]').dispatchEvent(new PointerEvent('pointerdown', { bubbles: true, button: 0, pointerId: 1 })); document.querySelector('[data-sicro-croqui] svg').dispatchEvent(new PointerEvent('pointerup', { bubbles: true, pointerId: 1 })); return true; })()` },
    { nome: "ml-incisa-arrastada", croqui: "Lesões", passos: [clicar("Incisa"), arrastar("coxa_d", [[0.2, 0.3], [0.5, 0.5], [0.8, 0.7]])] },
    { nome: "ml-escoriacao-contorno", croqui: "Lesões", passos: [clicar("Escoriação"), arrastar("flanco_e", [[0.3, 0.3], [0.7, 0.25], [0.85, 0.6], [0.6, 0.85], [0.25, 0.7], [0.3, 0.35]])] },
    { nome: "ml-necropsia", croqui: "Lesões", passos: [clicar("Necropsia")] },
    { nome: "ml-necropsia-figado", croqui: "Lesões", passos: [clicar("Necropsia"), clicar("Órgãos"), clicar("Fígado, face visceral"), arrastar("figado_lobo_direito", [[0.5, 0.5]])] },
    { nome: "ml-antigo-migrado", croqui: "Corporal antigo" },
    { nome: "ml-antigo-orelhas", croqui: "Corporal antigo", passos: [clicar("Orelhas")] },
    { nome: "ml-novo", tipoNovo: true },
    // cada prancha do local de crime (arte de atlas) com duas lesões
    ...[
      ["Masculino", "toracica_d", "coxa_e"],
      ["Feminino", "toracica_d", "coxa_d"],
      ["Masculino, perfil", "toracica_d", "coxa_d"],
      ["Feminino, perfil", "mamaria_d", "coxa_d"],
      ["Cabeça frontal e dorsal", "frontal", "occipital"],
      ["Cabeça em perfil", "zigomatica_e", "parietal_d"],
      ["Mão direita", "palmar_d", "dorso_mao_d"],
      ["Mão esquerda", "tenar_e", "dorso_mao_e"],
      ["Perna direita", "patelar_d", "poplitea_d"],
      ["Perna esquerda", "coxa_ant_e", "perna_post_med_e"],
      ["Orelhas", "helice_d", "lobulo_e"],
    ].map(([pr, a, b], i) => ({
      nome: `ml-prancha-${String(i + 1).padStart(2, "0")}`,
      croqui: "Lesões",
      passos: [clicar("Local de crime"), clicar(pr), clicar("PAF – entrada"), arrastar(a, [[0.5, 0.5]]), clicar("Equimose"), arrastar(b, [[0.45, 0.55]])],
    })),
    { nome: "ml-novo-necropsia", tipoNovo: true, passos: [clicar("Necropsia")] },
  ];
  for (const c of cenas.filter((x) => !process.env.SO || x.nome.startsWith(process.env.SO))) {
    const aba = await novaAba(nav.porta, base + "?lista=1", c.tela ?? { largura: 1440, altura: 960 });
    try {
      await aba.esperar("window.__demo && window.__demo.pronto", 60000);
      if (c.tipoNovo) await aba.avaliar(`(window.__demo.montado?.desmontar(), true)`);
      const id = c.croqui ? await aba.avaliar(idDe(c.croqui)) : null;
      await aba.avaliar(
        `(() => { window.__demo.montado?.desmontar(); window.__demo.montado = window.SicroCroqui.montar(document.getElementById('croqui'), { base: '', pericia: 263, croqui: ${JSON.stringify(id)}, ${c.tipoNovo ? "tipoNovo: 'corporal'," : ""} esquema: 6, tema: 'claro', figuraNoLaudo: null, aoVoltar() {}, aoLevarParaLaudo() {} }); return true; })()`,
      );
      await aba.esperar(c.tipoNovo ? "document.querySelector('[data-sicro-croqui] img')" : PRONTO, 60000);
      await espera(1200);
      for (const p of c.passos ?? (c.passo ? [c.passo] : [])) {
        await aba.avaliar(p);
        await espera(600);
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
  // Figura do laudo: "Levar para o laudo" pela barra web (PNG gravado no servidor falso) e o texto do laudo.
  for (const [nome, croqui] of [["ml-figura-laudo", "Lesões"], ["ml-figura-antigo", "Corporal antigo"]]) {
    const aba = await novaAba(nav.porta, base + "?lista=1", { largura: 1440, altura: 960 });
    try {
      await aba.esperar("window.__demo && window.__demo.pronto", 60000);
      const id = await aba.avaliar(idDe(croqui));
      await aba.avaliar(`(() => { window.__demo.montado?.desmontar(); window.__demo.montado = window.SicroCroqui.montar(document.getElementById('croqui'), { base: '', pericia: 263, croqui: ${JSON.stringify(id)}, esquema: 6, tema: 'claro', figuraNoLaudo: null, aoVoltar() {}, aoLevarParaLaudo(i) { window.__levado = i; } }); return true; })()`);
      await aba.esperar(PRONTO, 60000);
      await espera(1500);
      await aba.avaliar("document.querySelector('[aria-haspopup=menu]').click()");
      await espera(400);
      if (nome === "ml-figura-laudo") await aba.capturar(path.join(pasta, "ml-menu-levar.png"));
      await aba.avaliar("[...document.querySelectorAll('[role=menuitem]')][0].click()");
      await espera(5000);
      const b64 = await aba.avaliar(`(async () => { const r = await fetch('/api/laudo/263/croqui/${id}/png'); if (!r.ok) return 'ERRO ' + r.status; const b = new Uint8Array(await r.arrayBuffer()); let s=''; for (const x of b) s += String.fromCharCode(x); return btoa(s); })()`);
      if (b64.startsWith("ERRO")) console.log(nome, b64, aba.avisos.slice(0, 6));
      else writeFileSync(path.join(pasta, `${nome}.png`), Buffer.from(b64, "base64"));
      console.log(nome, "levado:", await aba.avaliar("JSON.stringify(window.__levado ?? null)"), aba.avisos.slice(0, 4));
    } finally {
      aba.fechar();
    }
  }
} finally {
  nav.fechar();
}
