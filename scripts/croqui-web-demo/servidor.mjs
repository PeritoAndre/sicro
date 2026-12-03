// Servidor falso do LUPA para a demo do croqui web: contrato v1 em memória + estáticos.
// Uso: pnpm build:croqui-web && node scripts/croqui-web-demo/servidor.mjs  →  http://localhost:5181/
// DRONE_FOTO=/caminho/foto.jpg usa uma foto real de drone na cena grande; ATRASO_MS simula rede lenta.
import { createServer } from "node:http";
import { createHash } from "node:crypto";
import { readFile } from "node:fs/promises";
import { existsSync } from "node:fs";
import path from "node:path";

const RAIZ = path.resolve(path.dirname(new URL(import.meta.url).pathname), "../..");
const PORTA = Number(process.env.PORTA ?? 5181);
const ESQUEMA = 6;
const ATRASO = Number(process.env.ATRASO_MS ?? 0);
const OVERPASS = process.env.OVERPASS_URL ?? "https://overpass-api.de/api/interpreter";
const UA = "SICRO-croqui-demo/1.0";

/** pericia → Map(cid → {id, nome, tipo, versao, alterado_em, alterado_por, figura, doc, arquivos: Map, png}) */
const pericias = new Map();
const tiles = new Map();
let seq = 0;

const croquisDe = (p) => {
  if (!pericias.has(p)) pericias.set(p, new Map());
  return pericias.get(p);
};
const novoId = () => (Date.now().toString(36) + (seq++).toString(36)).slice(-12).padStart(8, "x");
const linha = (c) => ({ id: c.id, nome: c.nome, tipo: c.tipo, versao: c.versao, alterado_em: c.alterado_em, alterado_por: c.alterado_por, figura: c.figura });

async function corpo(req) {
  const partes = [];
  for await (const p of req) partes.push(p);
  return Buffer.concat(partes);
}

function enviar(res, status, dados, headers = {}) {
  if (Buffer.isBuffer(dados)) {
    res.writeHead(status, headers);
    res.end(dados);
  } else if (dados === undefined) {
    res.writeHead(status, headers);
    res.end();
  } else {
    res.writeHead(status, { "Content-Type": "application/json", ...headers });
    res.end(JSON.stringify(dados));
  }
}

const TIPOS = { ".html": "text/html; charset=utf-8", ".js": "text/javascript", ".css": "text/css", ".json": "application/json", ".png": "image/png", ".webp": "image/webp", ".jpg": "image/jpeg", ".svg": "image/svg+xml", ".map": "application/json" };

async function estatico(res, arquivo) {
  if (!existsSync(arquivo)) return enviar(res, 404, { erro: "não encontrado" });
  enviar(res, 200, await readFile(arquivo), { "Content-Type": TIPOS[path.extname(arquivo).toLowerCase()] ?? "application/octet-stream", "Cache-Control": "no-cache" });
}

async function buscar(url, init = {}) {
  const r = await fetch(url, { ...init, headers: { "User-Agent": UA, ...(init.headers ?? {}) }, signal: AbortSignal.timeout(30000) });
  if (!r.ok) throw new Error(`${url} → ${r.status}`);
  return r;
}

const FONTES = {
  osm: (z, x, y) => `https://tile.openstreetmap.org/${z}/${x}/${y}.png`,
  "google-sat": (z, x, y) => `https://mt${(x + y) % 4}.google.com/vt/lyrs=s&x=${x}&y=${y}&z=${z}`,
  "google-map": (z, x, y) => `https://mt${(x + y) % 4}.google.com/vt/lyrs=m&x=${x}&y=${y}&z=${z}`,
};

async function api(req, res, url) {
  const m = (re) => url.pathname.match(re);
  const gravacao = req.method !== "GET";
  if (gravacao && url.pathname.startsWith("/api/laudo/")) {
    const esq = Number(req.headers["x-esquema"]);
    if (!esq) return enviar(res, 400, { erro: "falta X-Esquema" });
    if (esq < ESQUEMA) return enviar(res, 426, { erro: "esquema antigo" });
  }
  let r;
  if ((r = m(/^\/api\/laudo\/(\w+)\/croquis$/))) {
    const lista = croquisDe(r[1]);
    if (req.method === "GET") return enviar(res, 200, [...lista.values()].map(linha));
    if (req.method === "POST") {
      const b = JSON.parse((await corpo(req)).toString() || "{}");
      if (!["transito", "planta", "corporal", "odonto", "veterinaria"].includes(b.tipo)) return enviar(res, 400, { erro: "tipo" });
      const c = { id: novoId(), nome: String(b.nome ?? "Croqui"), tipo: b.tipo, versao: 1, alterado_em: new Date().toISOString(), alterado_por: "perito.demo", figura: null, doc: b.doc ?? null, arquivos: new Map(), png: null };
      lista.set(c.id, c);
      return enviar(res, 201, { id: c.id, versao: c.versao });
    }
  }
  if ((r = m(/^\/api\/laudo\/(\w+)\/croqui\/(\w+)(\/.*)?$/))) {
    const pericia = r[1];
    const c = croquisDe(pericia).get(r[2]);
    if (!c) return enviar(res, 404, { erro: "croqui" });
    const resto = r[3] ?? "";
    if (resto === "") {
      if (req.method === "GET") return enviar(res, 200, Buffer.from(JSON.stringify(c.doc ?? {})), { "Content-Type": "application/json", "X-Versao": String(c.versao) });
      if (req.method === "PUT") {
        if (String(req.headers["x-versao"]) !== String(c.versao)) return enviar(res, 409, { erro: "versão mudou", versao: c.versao });
        const b = await corpo(req);
        try {
          c.doc = JSON.parse(b.toString());
        } catch {
          return enviar(res, 400, { erro: "JSON" });
        }
        if (url.searchParams.get("nome")) c.nome = url.searchParams.get("nome");
        c.versao++;
        c.alterado_em = new Date().toISOString();
        return enviar(res, 200, { versao: c.versao });
      }
      if (req.method === "DELETE") {
        croquisDe(pericia).delete(c.id);
        return enviar(res, 204);
      }
    }
    if (resto === "/arquivo" && req.method === "POST") {
      const b = await corpo(req);
      const tipo = String(req.headers["content-type"] ?? "");
      if (!/^image\/(png|jpeg|webp)$/.test(tipo)) return enviar(res, 415, { erro: "tipo de imagem" });
      if (b.length > 60 * 1024 * 1024) return enviar(res, 413, { erro: "grande demais" });
      const hash = createHash("sha256").update(b).digest("hex");
      c.arquivos.set(hash, { b, tipo });
      return enviar(res, 201, { hash });
    }
    if ((r = resto.match(/^\/arquivo\/([0-9a-f]{64})$/)) && req.method === "GET") {
      const a = c.arquivos.get(r[1]);
      if (!a) return enviar(res, 404, { erro: "arquivo" });
      return enviar(res, 200, a.b, { "Content-Type": a.tipo, "Cache-Control": "private, max-age=31536000, immutable" });
    }
    if (resto === "/png") {
      if (req.method === "PUT") {
        const b = await corpo(req);
        c.png = b;
        // O LUPA liga o croqui a uma figura no laudo; aqui, a próxima livre.
        if (c.figura == null) c.figura = Math.max(0, ...[...croquisDe(pericia).values()].map((x) => x.figura ?? 0)) + 1;
        return enviar(res, 200, { hash: createHash("sha256").update(b).digest("hex") });
      }
      if (req.method === "GET") return c.png ? enviar(res, 200, c.png, { "Content-Type": "image/png" }) : enviar(res, 404, { erro: "sem png" });
    }
  }
  if ((r = m(/^\/api\/mapa\/tile\/([\w-]+)\/(\d+)\/(\d+)\/(\d+)$/))) {
    const [, fonte, z, x, y] = r;
    const f = FONTES[fonte];
    if (!f) return enviar(res, 404, { erro: "fonte" });
    const chave = r[0];
    try {
      if (!tiles.has(chave)) {
        const t = await buscar(f(+z, +x, +y));
        tiles.set(chave, { b: Buffer.from(await t.arrayBuffer()), tipo: t.headers.get("content-type") ?? "image/png" });
      }
      const t = tiles.get(chave);
      return enviar(res, 200, t.b, { "Content-Type": t.tipo, "Cache-Control": "private, max-age=86400" });
    } catch (e) {
      return enviar(res, 502, { erro: String(e.message) });
    }
  }
  if (url.pathname === "/api/mapa/overpass" && req.method === "POST") {
    const q = (await corpo(req)).toString();
    for (const alvo of [OVERPASS, "https://overpass-api.de/api/interpreter"]) {
      try {
        const t = await buscar(alvo, { method: "POST", body: new URLSearchParams({ data: q }) });
        return enviar(res, 200, Buffer.from(await t.text()), { "Content-Type": "application/json" });
      } catch {
        /* próximo */
      }
    }
    return enviar(res, 502, { erro: "overpass indisponível" });
  }
  if (url.pathname === "/api/mapa/endereco") {
    try {
      const q = url.searchParams.get("q") ?? "";
      const t = await buscar(`https://nominatim.openstreetmap.org/search?format=jsonv2&limit=6&accept-language=pt-BR&q=${encodeURIComponent(q)}`);
      const itens = await t.json();
      return enviar(res, 200, itens.map((i) => ({ nome: i.display_name, lat: Number(i.lat), lon: Number(i.lon) })));
    } catch (e) {
      return enviar(res, 502, { erro: String(e.message) });
    }
  }
  // Só da demo: outro "usuário" grava o croqui (para ver o 409).
  if ((r = m(/^\/demo\/conflito\/(\w+)\/(\w+)$/)) && req.method === "POST") {
    const c = croquisDe(r[1]).get(r[2]);
    if (!c) return enviar(res, 404, {});
    c.versao++;
    c.alterado_por = "outro.perito";
    return enviar(res, 200, { versao: c.versao });
  }
  return enviar(res, 404, { erro: "rota" });
}

createServer(async (req, res) => {
  const url = new URL(req.url, `http://${req.headers.host}`);
  try {
    if (ATRASO) await new Promise((r) => setTimeout(r, ATRASO));
    if (url.pathname === "/" || url.pathname === "/croqui-web-demo.html") return estatico(res, path.join(RAIZ, "croqui-web-demo.html"));
    // Build normal do SICRO (dist/) com um Tauri de mentira: só para comparar o desempenho.
    if (url.pathname === "/sicro/" || url.pathname === "/sicro/index.html") {
      const html = (await readFile(path.join(RAIZ, "dist/index.html"), "utf8")).replace("<head>", '<head><script src="/sicro/shim.js"></script>');
      return enviar(res, 200, Buffer.from(html), { "Content-Type": "text/html; charset=utf-8" });
    }
    if (url.pathname === "/sicro/shim.js") return estatico(res, path.join(RAIZ, "scripts/croqui-web-demo/shim-tauri.js"));
    if (url.pathname.startsWith("/assets/")) return estatico(res, path.join(RAIZ, "dist", path.normalize(url.pathname).replace(/^(\.\.[/\\])+/, "")));
    if (url.pathname.startsWith("/croqui/")) return estatico(res, path.join(RAIZ, "dist-croqui-web", path.normalize(url.pathname.slice(8)).replace(/^(\.\.[/\\])+/, "")));
    if (url.pathname === "/demo/cena-grande.json") return estatico(res, path.join(RAIZ, "scripts/croqui-web-demo/cena-grande.json"));
    if (url.pathname === "/demo/medicina-legal.json") return estatico(res, path.join(RAIZ, "scripts/croqui-web-demo/medicina-legal.json"));
    if (url.pathname === "/demo/drone.jpg") return process.env.DRONE_FOTO ? estatico(res, process.env.DRONE_FOTO) : enviar(res, 404, {});
    if (url.pathname.startsWith("/api/") || url.pathname.startsWith("/demo/")) return await api(req, res, url);
    enviar(res, 404, { erro: "rota" });
  } catch (e) {
    enviar(res, 500, { erro: String(e?.message ?? e) });
  }
}).listen(PORTA, () => console.log(`demo do croqui web: http://localhost:${PORTA}/`));
