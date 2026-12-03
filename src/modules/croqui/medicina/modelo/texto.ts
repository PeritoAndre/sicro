/**
 * Texto do laudo e legenda da figura. Local de crime: um parágrafo por lesão, em ordem topográfica, com a
 * morfologia que o desenho mostra; medida não preenchida sai "[medida]" (o LUPA pinta de amarelo).
 * Necropsia: os achados numa frase, com as medidas preenchidas (sem "[medida]"). O LUPA tem o porte em Rust: mudança aqui vai para lá.
 */

import {
  achadoNecropsia,
  espectro,
  familiaDaVista,
  prancha as pranchaDoCatalogo,
  regiao as regiaoDoCatalogo,
  tipoLesao,
  todasAsVistas,
  vista as vistaDoCatalogo,
  type Familia,
} from "./catalogo";
import type { MarcaML, SicroMedicinaDoc } from "./schema";

/** "2,1" (uma casa, vírgula). */
export function fmt(v: number): string {
  return (Math.floor(v * 10 + 0.5) / 10).toFixed(1).replace(".", ",");
}

const M = (v: number | undefined): string => (v === undefined ? "[medida]" : `${fmt(v)} cm`);
export const minuscula = (t: string): string => t.charAt(0).toLowerCase() + t.slice(1);
const maiuscula = (t: string): string => t.charAt(0).toUpperCase() + t.slice(1);

/** Termos de direção pelos eixos da vista (frente: −x da imagem = lado direito do corpo). */
export function termo(vistaId: string, dx: number, dy: number): string {
  const v = vistaDoCatalogo(vistaId);
  if (!v?.eixo_x || !v.eixo_y) return "";
  const n = Math.hypot(dx, dy) || 1;
  const t: string[] = [];
  if (Math.abs(dy) / n > 0.38) t.push(dy < 0 ? v.eixo_y[0] : v.eixo_y[1]);
  if (Math.abs(dx) / n > 0.38) t.push(dx < 0 ? v.eixo_x[0] : v.eixo_x[1]);
  return t.join(" ");
}

export function orientacao(rot: number): string {
  const a = ((rot % 180) + 180) % 180;
  if (a < 20 || a > 160) return "transversalmente";
  if (a > 70 && a < 110) return "longitudinalmente";
  return "obliquamente";
}

/** "na região X" → ["da região X", "à região X"]. */
export function deA(loc: string): [string, string] {
  const troca = (pares: [string, string][]) => {
    for (const [de, para] of pares) if (loc.startsWith(de)) return para + loc.slice(de.length);
    return loc;
  };
  return [
    troca([["nas ", "das "], ["nos ", "dos "], ["na ", "da "], ["no ", "do "]]),
    troca([["nas ", "às "], ["nos ", "aos "], ["na ", "à "], ["no ", "ao "]]),
  ];
}

const QUEIMADURA = ["", "eritema", "flictenas", "escara", "carbonização"];
const QUANTIDADE = ["", "", "Duas", "Três", "Quatro"];

/** Uma lesão do local de crime, com o número da marca. */
export function fraseExterna(m: MarcaML, n: number): string {
  const t = tipoLesao(m.tipo);
  if (!t) return "";
  const p = m.p;
  const v = m.vista;
  const md = m.med;
  const ri = regiaoDoCatalogo(v, m.regiao);
  const loc = ri ? ri.loc : "[região]";
  const a = (m.rot * Math.PI) / 180;
  const ux = Math.cos(a);
  const uy = Math.sin(a);
  let s = t.texto;
  if (m.tipo === "equimose" || m.tipo === "hematoma") s += ` de coloração ${espectro(p.cor).nome}`;
  if (m.tipo === "queimadura") s = `Queimadura de ${p.grau}º grau (${QUEIMADURA[p.grau as number] ?? ""})`;
  if (m.tipo === "sulco") s = `Sulco ${p.mecanismo === "enforcamento" ? "de enforcamento" : "de estrangulamento"}`;
  if (m.tipo === "defesa") s = `${QUANTIDADE[p.n as number] ?? "Três"} feridas incisas paralelas`;
  if (m.tipo === "outro") s = m.obs ? maiuscula(m.obs) : "Achado";
  const ini = regiaoDoCatalogo(v, m.reg_ini);
  const fim = regiaoDoCatalogo(v, m.reg_fim);
  if (ini && fim && ini.id !== fim.id) s += `, estendendo-se ${deA(ini.loc)[0]} ${deA(fim.loc)[1]} (marca ${n})`;
  else s += ` ${loc} (marca ${n})`;
  const det: string[] = [];
  switch (m.tipo) {
    case "faf_entrada": {
      det.push(`medindo ${M(md.a)} de diâmetro`);
      if (p.encostado) det.push("com bordas lacero-estreladas e enegrecidas (câmara de mina de Hoffmann) e impressão da boca do cano (sinal de Puppe-Werkgaertner)");
      else {
        det.push((p.obliq as number) > 0.15 ? `com orla de contusão e escoriação excêntrica, mais larga na margem ${termo(v, -ux, -uy) || "indicada no croqui"}` : "com orla de contusão e escoriação");
        const z = [p.tatuagem && "de tatuagem", p.esfumacamento && "de esfumaçamento"].filter(Boolean);
        if (z.length) det.push(`circundado por zona ${z.join(" e ")}`);
      }
      break;
    }
    case "faf_saida":
      det.push(`de forma irregular, com bordas evertidas, sem orla de contusão e escoriação, medindo ${M(md.a)} por ${M(md.b)}`);
      break;
    case "incisa": {
      det.push(`medindo ${M(md.a)} de comprimento`);
      const i0 = termo(v, -ux, -uy);
      const f0 = termo(v, ux, uy);
      det.push(`orientada ${orientacao(m.rot)}` + (i0 && f0 ? `, com início na porção ${i0}` + (p.cauda ? ` e cauda de escoriação na porção ${f0}` : ` e término na porção ${f0}`) : ""));
      break;
    }
    case "perfurocortante":
      det.push(`em botoeira, medindo ${M(md.a)} de comprimento por ${M(md.b)} de largura`);
      det.push(`com eixo maior orientado ${orientacao(m.rot)}`);
      det.push(p.gumes === 2 ? "com ambos os ângulos agudos" : `com um ângulo agudo, voltado para a porção ${termo(v, ux, uy) || "indicada"}, e outro romo`);
      if (p.cauda) det.push("com cauda de escoriação junto ao ângulo agudo");
      break;
    case "perfurocontusa":
      det.push(`de forma arredondada, com orla de contusão, medindo ${M(md.a)} de diâmetro`);
      break;
    case "contusa":
      det.push(`de bordas irregulares e escoriadas, medindo ${M(md.a)} de comprimento por ${M(md.b)} de largura, com eixo maior orientado ${orientacao(m.rot)}`);
      if (p.pontes) det.push("com pontes de tecido no fundo");
      break;
    case "escoriacao":
      det.push(`${m.pts ? "de contorno irregular" : "de forma ovalar"}, medindo ${M(md.a)} por ${M(md.b)}`);
      if (p.crosta) det.push("recoberta por crosta hemática");
      break;
    case "equimose":
    case "hematoma":
      det.push(`medindo ${M(md.a)} por ${M(md.b)}`);
      det.push(`coloração que, pelo espectro equimótico de Legrand du Saulle, é compatível com ${espectro(p.cor).texto} de evolução`);
      break;
    case "queimadura":
      det.push(`ocupando área de ${M(md.a)} por ${M(md.b)}`);
      break;
    case "mordedura":
      det.push(`constituída por dois arcos opostos de escoriações e equimoses, de concavidades voltadas entre si, medindo ${M(md.a)} por ${M(md.b)}`);
      break;
    case "sulco":
      det.push(`com ${M(md.a)} de largura e fundo pergaminhado`);
      det.push(
        p.mecanismo === "enforcamento"
          ? `oblíquo, interrompido na extremidade ${termo(v, ux, uy) || "indicada no croqui"} e de profundidade desigual`
          : `de trajeto ${orientacao(m.rot) === "transversalmente" ? "horizontal" : "oblíquo"}, contínuo e de profundidade uniforme`,
      );
      break;
    case "defesa":
      det.push(`a maior medindo ${M(md.a)} de comprimento, orientadas ${orientacao(m.rot + 90)}, compatíveis com lesões de defesa`);
      break;
    case "outro":
      if (md.a !== undefined) det.push(`medindo ${M(md.a)}`);
      break;
  }
  if (m.obs && m.tipo !== "outro") det.push(m.obs);
  return s + (det.length ? `, ${det.join(", ")}` : "") + ".";
}

const BISEL: Record<string, string> = { interno: "com bisel interno", externo: "com bisel externo" };

/** Medidas do achado pela frase do tipo ({a}, {b}); nada quando não há medida. */
export function medidasDoAchado(m: MarcaML): string {
  const fr = achadoNecropsia(m.tipo)?.frase ?? {};
  const { a, b } = m.med;
  const chave = a !== undefined && b !== undefined ? (fr.ab ? "ab" : "a") : a !== undefined ? "a" : b !== undefined ? "b" : null;
  const molde = chave ? fr[chave] : undefined;
  if (!molde) return "";
  return molde.replace("{a}", a !== undefined ? `${fmt(a)} cm` : "").replace("{b}", b !== undefined ? `${fmt(b)} cm` : "");
}

/** Um achado da necropsia: "fratura no fêmur direito, medindo 3,0 cm de extensão (marca 2)". */
export function itemNecropsia(m: MarcaML, n: number): string {
  const ri = regiaoDoCatalogo(m.vista, m.regiao);
  const loc = ri ? ri.loc : "em [região]";
  const nome = m.tipo === "outro" && m.obs ? m.obs : minuscula(achadoNecropsia(m.tipo)?.nome ?? "outro achado");
  const ini = regiaoDoCatalogo(m.vista, m.reg_ini);
  const fim = regiaoDoCatalogo(m.vista, m.reg_fim);
  let t = ini && fim && ini.id !== fim.id ? `${minuscula(nome)}, estendendo-se ${deA(ini.loc)[0]} ${deA(fim.loc)[1]}` : `${minuscula(nome)} ${loc}`;
  const md = medidasDoAchado(m);
  if (md) t += `, ${md}`;
  if (m.medida) t += md ? `, ${m.medida}` : `, medindo ${m.medida}`;
  const p = m.p;
  if (m.tipo === "fratura" && p.desvio) t += ", com desvio dos fragmentos";
  if ((m.tipo === "orificio_entrada" || m.tipo === "orificio_saida") && BISEL[p.bisel as string]) t += `, ${BISEL[p.bisel as string]}`;
  if (m.tipo === "hemorragia" && p.coagulos) t += ", com coágulos";
  if (m.tipo === "corpo_estranho" && p.deformado) t += ", deformado";
  if (m.obs && m.tipo !== "outro") t += `, ${m.obs}`;
  return `${t} (marca ${n})`;
}

const ordem = (m: MarcaML) => regiaoDoCatalogo(m.vista, m.regiao)?.ordem ?? 99999;

/** Marcas da família com o número (1…), em ordem topográfica; empate pela ordem de marcação. */
export function emOrdem(doc: SicroMedicinaDoc, f: Familia): { m: MarcaML; n: number }[] {
  return doc.marcas
    .map((m, i) => ({ m, n: i + 1 }))
    .filter((x) => familiaDaVista(x.m.vista) === f)
    .sort((a, b) => ordem(a.m) - ordem(b.m) || a.n - b.n);
}

/** Texto do exame para o laudo, em parágrafos. */
export function paragrafos(doc: SicroMedicinaDoc): string[] {
  const ext = emOrdem(doc, "externo");
  const nec = emOrdem(doc, "necropsia");
  if (!ext.length && !nec.length) return ["Ao exame externo, não foram observadas lesões."];
  const par: string[] = [];
  if (ext.length) {
    par.push("Ao exame externo, em ordem topográfica, observaram-se as seguintes lesões, assinaladas e numeradas no croqui em anexo:");
    for (const { m, n } of ext) par.push(fraseExterna(m, n));
  }
  if (nec.length) par.push(`Ao exame interno, observaram-se: ${nec.map(({ m, n }) => itemNecropsia(m, n)).join("; ")}, conforme croqui em anexo.`);
  return par;
}

export function descreverMedicinaLegal(doc: SicroMedicinaDoc): string {
  return paragrafos(doc).join("\n\n");
}

/** Nome do tipo da marca (lista e legenda). */
export function nomeDaMarca(m: MarcaML): string {
  const f = familiaDaVista(m.vista);
  if (f === "necropsia") return achadoNecropsia(m.tipo)?.nome ?? "Outro achado";
  return tipoLesao(m.tipo)?.texto ?? "Achado";
}

/** "1. Ferida perfuroincisa – Região torácica esquerda (2,1 × 0,6 cm)". */
export function linhaDaLegenda(m: MarcaML, n: number): string {
  const ri = regiaoDoCatalogo(m.vista, m.regiao);
  const extra: string[] = [];
  if (m.med.a !== undefined) extra.push(m.med.b !== undefined ? `${fmt(m.med.a)} × ${fmt(m.med.b)} cm` : `${fmt(m.med.a)} cm`);
  if (m.medida) extra.push(m.medida);
  const nome = m.tipo === "outro" && m.obs ? maiuscula(m.obs) : nomeDaMarca(m);
  return `${n}. ${nome} – ${ri?.nome ?? "—"}${extra.length ? ` (${extra.join("; ")})` : ""}`;
}

/** Pranchas que vão na figura, na ordem do catálogo: as marcadas (das duas famílias) ou só a aberta. */
export function pranchasDaFigura(doc: SicroMedicinaDoc): string[] {
  const aberta = doc.pranchas[doc.modo];
  if (doc.exportar === "atual") return [aberta];
  const com = new Set(doc.marcas.map((m) => vistaDoCatalogo(m.vista)?.prancha).filter(Boolean));
  const ids: string[] = [];
  for (const v of todasAsVistas()) if (com.has(v.prancha) && !ids.includes(v.prancha)) ids.push(v.prancha);
  return ids.length ? ids : [aberta];
}

export const nomeDaPrancha = (id: string): string => {
  const p = pranchaDoCatalogo(id);
  return p ? (p.familia === "necropsia" ? `${p.grupo} – ${p.nome}` : p.nome) : id;
};
