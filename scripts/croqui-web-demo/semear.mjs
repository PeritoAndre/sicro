// Semeia a demo (satélite, foto de drone, corporal e planta) numa aba e mostra quanto cada etapa levou.
import { abrirNavegador, novaAba } from "./cdp.mjs";

const base = process.argv[2] ?? "http://localhost:5181/";
const nav = await abrirNavegador();
const aba = await novaAba(nav.porta, `${base}?lista=1`);
const t0 = Date.now();
while (!(await aba.avaliar("!!(window.__demo && window.__demo.pronto)").catch(() => false))) {
  if (Date.now() - t0 > Number(process.env.LIMITE_MS ?? 120000)) {
    console.log("ERRO: tempo esgotado");
    break;
  }
  await new Promise((r) => setTimeout(r, 5000));
  console.log(await aba.avaliar("JSON.stringify(window.__demo && window.__demo.etapas)").catch(() => "?"));
}
console.log(await aba.avaliar("JSON.stringify(window.__demo && window.__demo.etapas)"), aba.avisos.slice(0, 5));
aba.fechar();
nav.fechar();
