/**
 * Hospedeiro web: o croqui dentro da página do LUPA, falando HTTP com o servidor dele
 * (contrato croqui SICRO-web ⇄ LUPA v1). Arquivos viram `arquivo/<sha256>` no documento.
 */

import type { Croqui, CroquiKind } from "@domain/croqui";
import { useEstadoWeb } from "../web/estado";
import { lerMetadados } from "./exif";
import { corrigirERecortar, recorteValido } from "./lente";
import type { CalibracaoPop, CroquiHospedeiro } from "./tipos";

export interface OpcoesDoHospedeiroWeb {
  base: string;
  pericia: number | string;
  esquema: number;
  somenteLeitura: boolean;
  /** Croqui aberto agora (os arquivos são por croqui). */
  croquiAtual: () => string | null;
}

export interface HospedeiroWeb extends CroquiHospedeiro {
  readonly tipo: "web";
  /** O próximo PUT leva `?nome=`. */
  renomear(croqui: string, nome: string): void;
  /** Pega a versão atual do servidor para o próximo PUT sobrescrever (conflito resolvido "fica o meu"). */
  adotarVersaoDoServidor(croqui: string): Promise<void>;
  /** PNG da folha para o laudo; devolve o hash. */
  gravarPngDoLaudo(croqui: string, png: Blob): Promise<string>;
  figuraDe(croqui: string): number | null;
}

export class ErroDoServidor extends Error {
  constructor(
    readonly status: number,
    message: string,
  ) {
    super(message);
    this.name = "ErroDoServidor";
  }
}

/** Linha da lista do contrato. */
interface LinhaDoServidor {
  id: string;
  nome: string;
  tipo: "transito" | "planta" | "corporal" | "odonto" | "veterinaria";
  versao: number | string;
  alterado_em: string;
  alterado_por?: string | null;
  figura?: number | null;
}

const PARA_KIND: Record<LinhaDoServidor["tipo"], CroquiKind> = { transito: "viario", planta: "planta", corporal: "corporal", odonto: "odonto", veterinaria: "veterinaria" };
const PARA_TIPO: Record<CroquiKind, LinhaDoServidor["tipo"]> = { viario: "transito", planta: "planta", corporal: "corporal", odonto: "odonto", veterinaria: "veterinaria" };

/** Fontes de tile do contrato, pelo id do mapa base do SICRO (null = OSM de referência). */
const FONTE_DO_MAPA: Record<string, string> = { osm: "osm", "google-satelite": "google-sat", "google-mapas": "google-map" };

const ARQUIVO = /^arquivo\/([0-9a-f]{64})$/;

function mensagemDoStatus(status: number, corpo: string): string {
  if (status === 401) return "A sessão do LUPA expirou. Entre de novo e reabra o croqui.";
  if (status === 403) return "Sem permissão para alterar este croqui.";
  if (status === 404) return "Croqui não encontrado.";
  if (status === 409) return "O croqui foi alterado em outro lugar.";
  if (status === 413) return "Arquivo grande demais para o servidor.";
  if (status === 426) return "O LUPA foi atualizado. Recarregue a página para continuar.";
  const txt = corpo.trim().slice(0, 200);
  return txt ? `Servidor respondeu ${status}: ${txt}` : `Servidor respondeu ${status}.`;
}

function blobDeBase64(b64: string, tipo: string): Blob {
  const bin = atob(b64);
  const bytes = new Uint8Array(bin.length);
  for (let i = 0; i < bin.length; i++) bytes[i] = bin.charCodeAt(i);
  return new Blob([bytes], { type: tipo });
}

function carregarImagem(src: string): Promise<HTMLImageElement> {
  return new Promise((ok, erro) => {
    const im = new Image();
    im.onload = () => ok(im);
    im.onerror = () => erro(new Error("não foi possível ler a imagem"));
    im.src = src;
  });
}

function paraBlob(c: HTMLCanvasElement, tipo: string, q?: number): Promise<Blob> {
  return new Promise((ok, erro) => c.toBlob((b) => (b ? ok(b) : erro(new Error("falha ao codificar a imagem"))), tipo, q));
}

/** Foto (drone, mapa): WebP com alfa se o navegador codifica; senão JPEG sobre branco. */
async function codificarFoto(c: HTMLCanvasElement): Promise<Blob> {
  const webp = await paraBlob(c, "image/webp", 0.92);
  if (webp.type === "image/webp") return webp;
  const j = document.createElement("canvas");
  j.width = c.width;
  j.height = c.height;
  const cx = j.getContext("2d")!;
  cx.fillStyle = "#ffffff";
  cx.fillRect(0, 0, j.width, j.height);
  cx.drawImage(c, 0, 0);
  return paraBlob(j, "image/jpeg", 0.92);
}

export function baixarArquivo(blob: Blob, nome: string): void {
  const url = URL.createObjectURL(blob);
  const a = document.createElement("a");
  a.href = url;
  a.download = nome;
  a.style.display = "none";
  document.body.appendChild(a);
  a.click();
  a.remove();
  setTimeout(() => URL.revokeObjectURL(url), 30_000);
}

export function nomeDeArquivo(nome: string): string {
  return nome.replace(/[\\/:*?"<>|]+/g, "-").trim() || "croqui";
}

/** Envelopes vazios iguais aos do Rust (`croqui_commands.rs`), que o engine de cada tipo completa. */
export function envelopeVazio(c: Croqui): Record<string, unknown> {
  const base = { schema_version: "0.1", occurrence_id: c.occurrence_id, title: c.title, created_at: c.created_at, updated_at: c.updated_at };
  if (c.kind === "corporal") {
    return { ...base, schema_version: "1.0.0", corpo_id: c.id, modo: "externo", pranchas: { externo: "corpo_masc", necropsia: "esqueleto_anterior" }, marcas: [], exportar: "marcadas" };
  }
  if (c.kind === "planta") return { ...base, schema_version: "2.0.0", planta_id: c.id };
  if (c.kind === "veterinaria") return { ...base, schema_version: "1.0.0", vet_id: c.id, especie: "cao", marcas: [] };
  if (c.kind === "odonto") return { ...base, schema_version: "1.0.0", odonto_id: c.id, denticao: "permanente", deciduos: [], dentes: {} };
  return {
    ...base,
    croqui_id: c.id,
    canvas: { width_px: 1600, height_px: 1000, background_color: "#ffffff", grid: { enabled: true, size_px: 50 } },
    scale: null,
    background_image: null,
    layers: [
      { id: "layer_background", name: "Imagem de fundo", visible: true, locked: true, kind: "background" },
      { id: "layer_objects", name: "Objetos", visible: true, locked: false, kind: "objects" },
    ],
    objects: [],
  };
}

export function criarHospedeiroWeb(o: OpcoesDoHospedeiroWeb): HospedeiroWeb {
  const raiz = `${o.base.replace(/\/$/, "")}/api`;
  const doLaudo = `${raiz}/laudo/${encodeURIComponent(String(o.pericia))}`;
  const doCroqui = (cid: string) => `${doLaudo}/croqui/${encodeURIComponent(cid)}`;
  const versoes = new Map<string, string>();
  const linhas = new Map<string, Croqui>();
  const figuras = new Map<string, number | null>();
  const nomes = new Map<string, string>();
  /** Arquivos escolhidos/soltos nesta sessão: `blob:…#nome` → File. */
  const escolhidos = new Map<string, File>();

  async function pedir(url: string, init: RequestInit = {}, gravacao = false): Promise<Response> {
    const headers = new Headers(init.headers);
    if (gravacao) {
      if (o.somenteLeitura) throw new ErroDoServidor(403, "Croqui aberto só para leitura: as alterações não são gravadas.");
      headers.set("X-Esquema", String(o.esquema));
    }
    let r: Response;
    try {
      r = await fetch(url, { ...init, headers, credentials: "same-origin" });
    } catch {
      throw new ErroDoServidor(0, "Sem conexão com o servidor do LUPA.");
    }
    if (!r.ok) {
      const msg = mensagemDoStatus(r.status, await r.text().catch(() => ""));
      if (r.status === 401 || r.status === 426) useEstadoWeb.setState({ erro: msg });
      throw new ErroDoServidor(r.status, msg);
    }
    return r;
  }

  function paraLinha(l: LinhaDoServidor): Croqui {
    versoes.set(l.id, String(l.versao));
    figuras.set(l.id, l.figura ?? null);
    const c: Croqui = {
      id: l.id,
      occurrence_id: String(o.pericia),
      title: l.nome,
      relative_path: "",
      status: "draft",
      schema_version: "",
      last_export_relative_path: null,
      kind: PARA_KIND[l.tipo] ?? "viario",
      created_at: l.alterado_em,
      updated_at: l.alterado_em,
    };
    linhas.set(l.id, c);
    return c;
  }

  async function listar(): Promise<Croqui[]> {
    const r = await pedir(`${doLaudo}/croquis`);
    return ((await r.json()) as LinhaDoServidor[]).map(paraLinha);
  }

  async function linha(cid: string): Promise<Croqui> {
    const c = linhas.get(cid);
    if (c) return c;
    await listar();
    const d = linhas.get(cid);
    if (!d) throw new ErroDoServidor(404, "Croqui não encontrado.");
    return d;
  }

  async function enviarArquivo(cid: string, corpo: Blob): Promise<string> {
    const r = await pedir(`${doCroqui(cid)}/arquivo`, { method: "POST", body: corpo, headers: { "Content-Type": corpo.type || "application/octet-stream" } }, true);
    const { hash } = (await r.json()) as { hash: string };
    return hash;
  }

  function croquiAtual(): string {
    const cid = o.croquiAtual();
    if (!cid) throw new Error("nenhum croqui aberto");
    return cid;
  }

  async function bytesDe(caminho: string): Promise<Blob> {
    const f = escolhidos.get(caminho);
    if (f) return f;
    const url = h.urlArquivo("", caminho);
    if (!url) throw new Error("arquivo desconhecido");
    return (await pedir(url)).blob();
  }

  function registrar(f: File): string {
    const caminho = `${URL.createObjectURL(f)}#${encodeURIComponent(f.name)}`;
    escolhidos.set(caminho, f);
    return caminho;
  }

  async function gravar(cid: string, doc: unknown): Promise<Croqui> {
    if (useEstadoWeb.getState().conflito?.croqui === cid) {
      throw new ErroDoServidor(409, "O croqui foi alterado em outro lugar.");
    }
    const atual = await linha(cid);
    const nome = nomes.get(cid);
    const url = `${doCroqui(cid)}${nome ? `?nome=${encodeURIComponent(nome)}` : ""}`;
    let r: Response;
    try {
      r = await pedir(
        url,
        { method: "PUT", body: JSON.stringify(doc), headers: { "Content-Type": "application/json", "X-Versao": versoes.get(cid) ?? "0" } },
        true,
      );
    } catch (e) {
      if (e instanceof ErroDoServidor && e.status === 409) useEstadoWeb.setState({ conflito: { croqui: cid } });
      throw e;
    }
    const { versao } = (await r.json()) as { versao: number | string };
    versoes.set(cid, String(versao));
    nomes.delete(cid);
    const agora = new Date();
    const nova: Croqui = { ...atual, title: nome ?? atual.title, updated_at: agora.toISOString() };
    linhas.set(cid, nova);
    useEstadoWeb.setState({ salvoEm: agora, erro: null });
    return nova;
  }

  const h: HospedeiroWeb = {
    tipo: "web",

    listCroquis: () => listar(),
    async createCroqui(_ws, input) {
      const kind = input.kind ?? "viario";
      const nome = input.title.trim() || "Croqui";
      const r = await pedir(
        `${doLaudo}/croquis`,
        { method: "POST", body: JSON.stringify({ nome, tipo: PARA_TIPO[kind] }), headers: { "Content-Type": "application/json" } },
        true,
      );
      const { id, versao } = (await r.json()) as { id: string; versao: number | string };
      const agora = new Date().toISOString();
      const croqui = paraLinha({ id, nome, tipo: PARA_TIPO[kind], versao, alterado_em: agora });
      const doc = envelopeVazio(croqui);
      // O servidor nasce sem documento: grava o envelope já, para uma leitura nunca falhar.
      return { croqui: await gravar(id, doc), doc };
    },
    async readCroqui(_ws, cid) {
      const r = await pedir(doCroqui(cid));
      const v = r.headers.get("X-Versao");
      if (v != null) versoes.set(cid, v);
      const doc: unknown = await r.json();
      return { croqui: await linha(cid), doc };
    },
    saveCroqui: (_ws, cid, doc) => gravar(cid, doc),
    async deleteCroqui(_ws, cid) {
      await pedir(doCroqui(cid), { method: "DELETE" }, true);
      linhas.delete(cid);
      versoes.delete(cid);
    },

    async saveCroquiBackground(_ws, pngBase64) {
      const im = await carregarImagem(`data:image/png;base64,${pngBase64}`);
      const c = document.createElement("canvas");
      c.width = im.naturalWidth;
      c.height = im.naturalHeight;
      c.getContext("2d")!.drawImage(im, 0, 0);
      return `arquivo/${await enviarArquivo(croquiAtual(), await codificarFoto(c))}`;
    },
    // A miniatura da lista é o PNG do laudo (GET …/png).
    saveCroquiThumbnail: async () => "",
    async exportCroquiPng(_ws, cid, input) {
      const nome = `${nomeDeArquivo((await linha(cid)).title)}.png`;
      baixarArquivo(blobDeBase64(input.png_base64, "image/png"), nome);
      return nome;
    },
    async exportCroquiPdf(_ws, cid, b64) {
      const nome = `${nomeDeArquivo((await linha(cid)).title)}.pdf`;
      baixarArquivo(blobDeBase64(b64, "application/pdf"), nome);
      return nome;
    },
    async importDroneImage(_ws, input) {
      const fonte = await bytesDe(input.source_absolute_path);
      const url = URL.createObjectURL(fonte);
      try {
        const im = await carregarImagem(url);
        const w = im.naturalWidth;
        const hh = im.naturalHeight;
        const rc = recorteValido(input.crop, w, hh);
        if (!rc) throw new Error("o recorte ficou vazio: ajuste e tente de novo");
        const c = document.createElement("canvas");
        c.width = rc.width;
        c.height = rc.height;
        const cx = c.getContext("2d")!;
        if (input.intensity <= 0) {
          cx.drawImage(im, rc.x, rc.y, rc.width, rc.height, 0, 0, rc.width, rc.height);
        } else {
          const t = document.createElement("canvas");
          t.width = w;
          t.height = hh;
          const tx = t.getContext("2d", { willReadFrequently: true })!;
          tx.drawImage(im, 0, 0);
          const px = corrigirERecortar(tx.getImageData(0, 0, w, hh).data, w, hh, input.intensity, rc);
          cx.putImageData(new ImageData(px, rc.width, rc.height), 0, 0);
        }
        const hash = await enviarArquivo(croquiAtual(), await codificarFoto(c));
        return {
          output_relative_path: `arquivo/${hash}`,
          sidecar_relative_path: "",
          output_width: rc.width,
          output_height: rc.height,
          output_hash_sha256: hash,
        };
      } finally {
        URL.revokeObjectURL(url);
      }
    },
    async readAllImageMetadata(_ws, caminho) {
      return lerMetadados(await bytesDe(caminho));
    },
    // Calibração da numeração POP é ferramenta do desktop: no web fica só neste navegador.
    async loadPopCalibration() {
      try {
        return JSON.parse(localStorage.getItem("sicro-croqui.pop") ?? "{}") as CalibracaoPop;
      } catch {
        return {};
      }
    },
    async savePopCalibration(c) {
      try {
        localStorage.setItem("sicro-croqui.pop", JSON.stringify(c));
      } catch {
        /* sem armazenamento: fica na memória da tela */
      }
    },

    async fetchOverpass(q) {
      const r = await pedir(`${raiz}/mapa/overpass`, { method: "POST", body: q, headers: { "Content-Type": "text/plain; charset=utf-8" } });
      return r.text();
    },
    async geocodePlace(q) {
      if (q.trim().length < 3) return [];
      const r = await pedir(`${raiz}/mapa/endereco?q=${encodeURIComponent(q.trim())}`);
      return (await r.json()) as { nome: string; lat: number; lon: number }[];
    },
    async urlDoTile(mapa, z, x, y) {
      const fonte = mapa ? FONTE_DO_MAPA[mapa.id] : "osm";
      if (!fonte) throw new Error(`mapa ${mapa?.rotulo} indisponível no LUPA`);
      return `${raiz}/mapa/tile/${fonte}/${z}/${x}/${y}`;
    },
    mapasPermitidos: new Set(Object.keys(FONTE_DO_MAPA)),

    urlArquivo(_ws, caminho) {
      if (/^(blob:|data:|https?:|\/)/.test(caminho)) return caminho;
      const m = ARQUIVO.exec(caminho);
      const cid = o.croquiAtual();
      if (!m || !cid) return null;
      return `${doCroqui(cid)}/arquivo/${m[1]}`;
    },
    urlMiniatura(_ws, cid, versao) {
      return `${doCroqui(cid)}/png?t=${encodeURIComponent(versao)}`;
    },
    escolherArquivos(e) {
      return new Promise((ok) => {
        const inp = document.createElement("input");
        inp.type = "file";
        inp.accept = e.extensoes.map((x) => `.${x}`).join(",");
        inp.multiple = !!e.multiplo;
        inp.style.display = "none";
        const fim = (lista: string[]) => {
          inp.remove();
          ok(lista);
        };
        inp.addEventListener("change", () => fim(Array.from(inp.files ?? []).map(registrar)));
        inp.addEventListener("cancel", () => fim([]));
        document.body.appendChild(inp);
        inp.click();
      });
    },
    async guardarImagem(_ws, caminho) {
      if (ARQUIVO.test(caminho)) return caminho;
      return `arquivo/${await enviarArquivo(croquiAtual(), await bytesDe(caminho))}`;
    },
    async aoArrastarArquivos(cb) {
      const temArquivos = (ev: DragEvent) => !!ev.dataTransfer && Array.from(ev.dataTransfer.types).includes("Files");
      const sobre = (ev: DragEvent) => {
        if (!temArquivos(ev)) return;
        ev.preventDefault();
        cb({ tipo: "sobre" });
      };
      const saiu = (ev: DragEvent) => {
        // Só quando sai da janela (relatedTarget nulo), não a cada filho.
        if (temArquivos(ev) && !ev.relatedTarget) cb({ tipo: "saiu" });
      };
      const soltou = (ev: DragEvent) => {
        if (!temArquivos(ev)) return;
        ev.preventDefault();
        cb({ tipo: "soltou", caminhos: Array.from(ev.dataTransfer?.files ?? []).map(registrar) });
      };
      window.addEventListener("dragenter", sobre);
      window.addEventListener("dragover", sobre);
      window.addEventListener("dragleave", saiu);
      window.addEventListener("drop", soltou);
      return () => {
        window.removeEventListener("dragenter", sobre);
        window.removeEventListener("dragover", sobre);
        window.removeEventListener("dragleave", saiu);
        window.removeEventListener("drop", soltou);
      };
    },
    revelarExportado: () => undefined,

    renomear(cid, nome) {
      nomes.set(cid, nome);
    },
    async adotarVersaoDoServidor(cid) {
      const r = await pedir(doCroqui(cid));
      const v = r.headers.get("X-Versao");
      if (v != null) versoes.set(cid, v);
      useEstadoWeb.setState({ conflito: null });
    },
    async gravarPngDoLaudo(cid, png) {
      const r = await pedir(`${doCroqui(cid)}/png`, { method: "PUT", body: png, headers: { "Content-Type": "image/png" } }, true);
      const { hash } = (await r.json()) as { hash: string };
      return hash;
    },
    figuraDe: (cid) => figuras.get(cid) ?? null,
  };
  return h;
}
