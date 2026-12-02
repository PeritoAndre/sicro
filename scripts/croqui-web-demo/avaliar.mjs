// Abre a demo e avalia expressões (depuração). Uso: node avaliar.mjs "<query>" "<pronto>" "<expr>"…
import { abrirNavegador, novaAba } from "./cdp.mjs";

const [q = "", pronto = "true", ...exprs] = process.argv.slice(2);
const nav = await abrirNavegador();
const aba = await novaAba(nav.porta, `http://localhost:5181/${q}`);
try {
  await aba.esperar(pronto, 60000);
  await new Promise((r) => setTimeout(r, 1500));
  for (const e of exprs) console.log(e.slice(0, 60), "→", JSON.stringify(await aba.avaliar(e)));
} catch (e) {
  console.log("ERRO", e.message);
}
console.log(aba.avisos.slice(0, 6).join("\n"));
aba.fechar();
nav.fechar();
