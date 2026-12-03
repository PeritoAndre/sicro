import { existsSync, readFileSync, writeFileSync } from "node:fs";
import path from "node:path";
import { describe, expect, it } from "vitest";
import {
  ACHADOS_NECROPSIA,
  ARTE_EXTERNO,
  reprojetarMarca,
  vistaAntiga,
  ML_JSON_SCHEMA,
  TIPOS_LESAO,
  abrirPrancha,
  apagarMarca,
  coerceMedicinaDoc,
  deA,
  descreverMedicinaLegal,
  editarMarca,
  emOrdem,
  fmt,
  linhaDaLegenda,
  makeMedicinaDoc,
  marcar,
  moverMarca,
  naRegiao,
  orientacao,
  padrao,
  paragrafos,
  pranchasDaFigura,
  pranchasDe,
  regiao,
  regiaoEm,
  serializeMedicinaDoc,
  termo,
  todasAsVistas,
  trocarModo,
  vista,
  type MudancaDaMarca,
  type NovaMarca,
  type SicroMedicinaDoc,
} from "./index";

const novo = () => makeMedicinaDoc("c1", "oc1", { title: "Teste", now: "2026-12-03T00:00:00.000Z" });

describe("catálogo", () => {
  it("duas famílias, pranchas com vistas e regiões com contorno, centro dentro e frase de localização", () => {
    expect(pranchasDe("externo").map((p) => p.id)).toEqual([
      "corpo_masc", "corpo_fem", "corpo_lateral_masc", "corpo_lateral_fem", "cabeca_frontal_dorsal", "cabeca_lateral",
      "mao_direita", "mao_esquerda", "perna_direita", "perna_esquerda", "orelhas",
    ]);
    expect(pranchasDe("necropsia")).toHaveLength(23);
    expect(todasAsVistas()).toHaveLength(43);
    for (const v of todasAsVistas()) {
      const ids = new Set<string>();
      expect(v.regioes.length).toBeGreaterThan(2);
      for (const r of v.regioes) {
        expect(r.d.startsWith("M")).toBe(true);
        expect(naRegiao(r, r.centro[0], r.centro[1])).toBe(true);
        expect(regiaoEm(v.id, r.centro[0], r.centro[1])?.id).toBe(r.id);
        expect(r.loc).toMatch(/^(na|no|nas|nos) /);
        ids.add(r.id);
      }
      expect(ids.size).toBe(v.regioes.length);
      if (v.familia === "externo") expect(v.escala_px_cm).toBeGreaterThan(0);
    }
  });

  it("orelhas pela anatomia: a figura da esquerda é a direita", () => {
    const d = vista("orelha-direita")!;
    const e = vista("orelha-esquerda")!;
    expect(d.recorte![0]).toBeLessThan(e.recorte![0]);
    expect(d.eixo_x).toEqual(["posterior", "anterior"]);
    expect(regiao("orelha-direita", "trago_d")?.nome).toBe("Trago da orelha direita");
  });

  it("tipos: 14 lesões e 15 achados", () => {
    expect(TIPOS_LESAO.map((t) => t.id)).toEqual([
      "faf_entrada", "faf_saida", "incisa", "perfurocortante", "perfurocontusa", "contusa", "escoriacao", "equimose", "hematoma",
      "queimadura", "mordedura", "sulco", "defesa", "outro",
    ]);
    expect(ACHADOS_NECROPSIA).toHaveLength(15);
  });
});

describe("texto", () => {
  it("as quatro lesões de exemplo do protótipo", () => {
    let d = novo();
    d = marcar(d, { regiao: "toracica_e", tipo: "perfurocortante", orientacao: -40, medidas: { a: 2.1, b: 0.6 } });
    d = marcar(d, { regiao: "hipocondrio_d", tipo: "faf_entrada", orientacao: 200, medidas: { a: 0.8 }, opcoes: { tatuagem: true, esfumacamento: true, obliq: 0.35 } });
    d = marcar(d, { regiao: "cervical_anterior", tipo: "incisa", orientacao: 18, medidas: { a: 6.4 } });
    d = marcar(d, { regiao: "braco_d", vista: "corpo-masc-costas", tipo: "equimose", orientacao: 75, medidas: { a: 4, b: 2.5 }, opcoes: { cor: "azulada" } });
    const p = paragrafos(d);
    expect(p[0]).toBe("Ao exame externo, em ordem topográfica, observaram-se as seguintes lesões, assinaladas e numeradas no croqui em anexo:");
    expect(p).toContain(
      "Orifício de entrada de projétil de arma de fogo no hipocôndrio direito (marca 2), medindo 0,8 cm de diâmetro, com orla de contusão e escoriação excêntrica, mais larga na margem esquerda, circundado por zona de tatuagem e de esfumaçamento.",
    );
    expect(p).toContain(
      "Ferida perfuroincisa na região torácica esquerda (marca 1), em botoeira, medindo 2,1 cm de comprimento por 0,6 cm de largura, com eixo maior orientado obliquamente, com um ângulo agudo, voltado para a porção superior esquerda, e outro romo.",
    );
    expect(p).toContain(
      "Equimose de coloração azulada na face posterior do braço direito (marca 4), medindo 4,0 cm por 2,5 cm, coloração que, pelo espectro equimótico de Legrand du Saulle, é compatível com o 4º ao 6º dia de evolução.",
    );
    const inc = p.find((x) => x.startsWith("Ferida incisa"))!;
    expect(inc).toMatch(/\(marca 3\), medindo 6,4 cm de comprimento, orientada transversalmente, com início na porção direita e cauda de escoriação na porção esquerda\.$/);
    // ordem topográfica: pescoço (2xx) antes do tórax
    expect(p.indexOf(inc)).toBeLessThan(p.findIndex((x) => x.startsWith("Ferida perfuroincisa")));
  });

  it("medida vazia vira [medida]; sem marcas, frase negativa", () => {
    expect(descreverMedicinaLegal(novo())).toBe("Ao exame externo, não foram observadas lesões.");
    const d = marcar(novo(), { regiao: "frontal", tipo: "contusa" });
    expect(paragrafos(d)[1]).toBe(
      "Ferida contusa na região frontal (marca 1), de bordas irregulares e escoriadas, medindo [medida] de comprimento por [medida] de largura, com eixo maior orientado obliquamente, com pontes de tecido no fundo.",
    );
  });

  it("incisa arrastada entre regiões: estende-se da primeira à segunda", () => {
    const v = vista("corpo-masc-frente")!;
    const a = regiao(v.id, "toracica_d")!.centro;
    const b = regiao(v.id, "toracica_e")!.centro;
    const d = marcar(novo(), { regiao: "esternal", tipo: "incisa", x: (a[0] + b[0]) / 2, y: (a[1] + b[1]) / 2, orientacao: 0, comprimento: (b[0] - a[0]) / v.escala_px_cm! });
    expect(d.marcas[0]!.reg_ini).toBe("toracica_d");
    expect(d.marcas[0]!.reg_fim).toBe("toracica_e");
    expect(paragrafos(d)[1]).toMatch(/^Ferida incisa, estendendo-se da região torácica direita à região torácica esquerda \(marca 1\)/);
    expect(deA("nos 2º a 5º dedos do pé direito")).toEqual(["dos 2º a 5º dedos do pé direito", "aos 2º a 5º dedos do pé direito"]);
  });

  it("queimadura, sulco, defesa, mordedura, saída, encostado e outro", () => {
    let d = novo();
    d = marcar(d, { regiao: "flanco_e", tipo: "queimadura", opcoes: { grau: 3 }, medidas: { a: 8, b: 5 } });
    d = marcar(d, { regiao: "cervical_anterior", tipo: "sulco", opcoes: { mecanismo: "enforcamento" }, orientacao: -15, medidas: { a: 1 } });
    d = marcar(d, { regiao: "antebraco_e", tipo: "defesa", opcoes: { n: 2 }, medidas: { a: 1.8 } });
    d = marcar(d, { regiao: "braco_e", tipo: "mordedura" });
    d = marcar(d, { regiao: "frontal", tipo: "faf_entrada", opcoes: { encostado: true }, medidas: { a: 1.2 } });
    d = marcar(d, { regiao: "mesogastrica", tipo: "outro", obs: "tatuagem artística em forma de âncora", medidas: { a: 3 } });
    const t = descreverMedicinaLegal(d);
    expect(t).toContain("Queimadura de 3º grau (escara) no flanco esquerdo (marca 1), ocupando área de 8,0 cm por 5,0 cm.");
    expect(t).toMatch(/Sulco de enforcamento(?: na região cervical anterior|, estendendo-se da região [a-z ]+ à região [a-z ]+) \(marca 2\), com 1,0 cm de largura e fundo pergaminhado, oblíquo, interrompido na extremidade [a-z ]+ e de profundidade desigual\./);
    expect(t).toContain("Duas feridas incisas paralelas na face anterior do antebraço esquerdo (marca 3), a maior medindo 1,8 cm de comprimento");
    expect(t).toContain("Lesão por mordedura na face anterior do braço esquerdo (marca 4), constituída por dois arcos opostos");
    expect(t).toContain("câmara de mina de Hoffmann");
    expect(t).toContain("Tatuagem artística em forma de âncora na região mesogástrica (marca 6), medindo 3,0 cm.");
  });

  it("necropsia: achados numa frase, depois do exame externo", () => {
    let d = abrirPrancha(novo(), "esqueleto_anterior");
    expect(d.modo).toBe("necropsia");
    d = marcar(d, { regiao: "femur_d", tipo: "fratura", medida: "terço médio", obs: "com desvio" });
    d = marcar(d, { regiao: "figado_lobo_direito", tipo: "laceracao", vista: "abdome_aberto", medida: "5 cm" });
    d = marcar(d, { regiao: "toracica_e", tipo: "perfurocortante", medidas: { a: 2, b: 0.5 } });
    const p = paragrafos(d);
    expect(p[0]).toMatch(/^Ao exame externo/);
    expect(p.at(-1)).toBe(
      "Ao exame interno, observaram-se: fratura no fêmur direito, medindo terço médio, com desvio (marca 1); laceração no fígado, lobo direito, medindo 5 cm (marca 2), conforme croqui em anexo.",
    );
    expect(emOrdem(d, "externo").map((x) => x.n)).toEqual([3]);
    expect(linhaDaLegenda(d.marcas[0]!, 1)).toBe("1. Fratura – Fêmur direito (terço médio)");
    expect(linhaDaLegenda(d.marcas[2]!, 3)).toBe("3. Ferida perfuroincisa – Região torácica esquerda (2,0 × 0,5 cm)");
    expect(pranchasDaFigura(d)).toEqual(["corpo_masc", "esqueleto_anterior", "abdome_aberto"]);
    expect(pranchasDaFigura({ ...d, exportar: "atual" })).toEqual(["esqueleto_anterior"]);
    // trocar o modo não mexe nas marcas
    expect(trocarModo(d, "externo").marcas).toBe(d.marcas);
  });

  it("orientação, termo e número", () => {
    expect(orientacao(0)).toBe("transversalmente");
    expect(orientacao(-90)).toBe("longitudinalmente");
    expect(orientacao(190)).toBe("transversalmente");
    expect(orientacao(135)).toBe("obliquamente");
    expect(termo("corpo-masc-frente", -1, 0)).toBe("direita");
    expect(termo("corpo-masc-costas", -1, -1)).toBe("superior esquerda");
    expect(termo("abdome_aberto", 1, 0)).toBe("");
    expect(fmt(2.05)).toBe("2,1");
    expect(fmt(3)).toBe("3,0");
  });
});

describe("marcas", () => {
  it("tamanho pela medida (cm × escala), nunca abaixo do mínimo; centro sem coordenada", () => {
    const d = marcar(novo(), { regiao: "toracica_e", tipo: "perfurocortante", medidas: { a: 6, b: 0.6 } });
    const m = d.marcas[0]!;
    const k = vista("corpo-masc-frente")!.escala_px_cm!;
    expect(m.p.comp).toBeCloseTo(6 * k);
    expect(m.p.larg).toBe(5); // mínimo
    expect([m.x, m.y]).toEqual(regiao("corpo-masc-frente", "toracica_e")!.centro);
    expect(padrao("faf_entrada", "corpo-masc-frente").raio_tat).toBeCloseTo(9 * 3.4);
  });

  it("recusas dizem o que corrigir", () => {
    const d = novo();
    expect(() => marcar(d, { regiao: "xyz", tipo: "incisa" })).toThrow(/Região "xyz"/);
    expect(() => marcar(d, { regiao: "femur_d", tipo: "incisa" })).toThrow(/Região "femur_d"/);
    expect(() => marcar(d, { regiao: "femur_d", tipo: "fratura", vista: "esqueleto_anterior", opcoes: { a: 1 } })).toThrow(/Opção "a" não vale para fratura \(aceita: irreg, desvio\)/);
    expect(() => marcar(d, { regiao: "femur_d", tipo: "orificio_entrada", vista: "esqueleto_anterior", opcoes: { bisel: "lateral" } })).toThrow(/Opção bisel: nao, interno, externo/);
    expect(() => marcar(d, { regiao: "femur_d", tipo: "perfuracao", vista: "esqueleto_anterior", opcoes: { cor: "vermelha" } })).toThrow(/sem opções/);
    expect(() => marcar(d, { regiao: "frontal", tipo: "incisa", opcoes: { d: 3 } })).toThrow(/Opção "d"/);
    expect(() => marcar(d, { regiao: "frontal", tipo: "equimose", opcoes: { cor: "roxa" } })).toThrow(/vermelha, violacea/);
    expect(() => marcar(d, { regiao: "frontal", tipo: "incisa", orientacao: "diagonal" })).toThrow(/orientacao/);
    expect(() => apagarMarca(d, 1)).toThrow(/Não há marca 1/);
  });

  it("editar e mover", () => {
    let d = marcar(novo(), { regiao: "toracica_e", tipo: "equimose" });
    d = editarMarca(d, 1, { medidas: { a: 8, b: 3 }, opcoes: { cor: "esverdeada" }, obs: "com halo amarelado" });
    expect(d.marcas[0]!.med).toEqual({ a: 8, b: 3 });
    expect(d.marcas[0]!.p.rx).toBeCloseTo(4 * vista("corpo-masc-frente")!.escala_px_cm!);
    d = editarMarca(d, 1, { tipo: "hematoma" });
    expect(d.marcas[0]!.p.cor).toBe("violacea");
    const c = regiao("corpo-masc-frente", "epigastrica")!.centro;
    d = moverMarca(d, 1, c[0], c[1]);
    expect(d.marcas[0]!.regiao).toBe("epigastrica");
    expect(paragrafos(d)[1]).toMatch(/^Hematoma de coloração violácea na região epigástrica \(marca 1\), medindo 8,0 cm por 3,0 cm, .*, com halo amarelado\.$/);
  });

  it("coerção: lixo não quebra; ida e volta pelo JSON", () => {
    for (const raw of [null, 3, "x", { marcas: "x" }, { modo: "lua", pranchas: { externo: "esqueleto_anterior" } }]) {
      const d = coerceMedicinaDoc(raw);
      expect(d.marcas).toEqual([]);
      expect(d.modo).toBe("externo");
      expect(d.pranchas.externo).toBe("corpo_masc");
    }
    const d = coerceMedicinaDoc({ marcas: [{ vista: "corpo-masc-frente", tipo: "zzz", x: "a", p: { d: "x", cor: 3 } }, { vista: "nada" }] });
    expect(d.marcas).toHaveLength(1);
    expect(d.marcas[0]!.tipo).toBe("outro");
    let e = novo();
    e = marcar(e, { regiao: "toracica_e", tipo: "escoriacao", opcoes: { crosta: true } });
    e = marcar(e, { regiao: "femur_d", tipo: "fratura", vista: "esqueleto_anterior" });
    const s = serializeMedicinaDoc(e);
    expect(serializeMedicinaDoc(coerceMedicinaDoc(JSON.parse(JSON.stringify(s))))).toEqual(s);
  });

  it("esquema JSON lista os tipos", () => {
    expect(ML_JSON_SCHEMA.properties.marcas.items.properties.tipo.enum).toContain("fratura");
  });
});

describe("necropsia desenhada", () => {
  const esq = () => abrirPrancha(novo(), "esqueleto_anterior");

  it("medidas dimensionam pela escala da prancha (com o mínimo do atlas) e entram no texto", () => {
    let d = marcar(esq(), { regiao: "femur_d", tipo: "fratura", medidas: { a: 12 }, orientacao: "transversal", opcoes: { desvio: true } });
    const m = d.marcas[0]!;
    expect(m.p.comp).toBeCloseTo(12 * 11);
    expect(m.p.larg).toBeCloseTo((2.5 * 2000) / 900); // mínimo × fator do atlas
    expect(m.rot).toBe(0);
    expect(paragrafos(d).at(-1)).toBe("Ao exame interno, observaram-se: fratura no fêmur direito, medindo 12,0 cm de extensão, com desvio dos fragmentos (marca 1), conforme croqui em anexo.");
    d = marcar(d, { regiao: "figado_lobo_direito", vista: "figado_anterior", tipo: "laceracao", medidas: { b: 1.5 } });
    d = marcar(d, { regiao: "frontal", vista: "cranio_frontal", tipo: "orificio_entrada", medidas: { a: 0.9 }, opcoes: { bisel: "interno" } });
    d = marcar(d, { regiao: "figado_lobo_direito", vista: "figado_anterior", tipo: "hemorragia", medidas: { a: 6, b: 4 }, opcoes: { coagulos: true } });
    d = marcar(d, { regiao: "figado_lobo_direito", vista: "figado_anterior", tipo: "corpo_estranho", opcoes: { deformado: true }, medidas: { a: 1.4 } });
    const t = paragrafos(d).at(-1)!;
    expect(t).toContain("laceração no fígado, lobo direito, com 1,5 cm de profundidade (marca 2)");
    expect(t).toContain("orifício de entrada de projétil no osso frontal, medindo 0,9 cm de diâmetro, com bisel interno (marca 3)");
    expect(t).toContain("hemorragia no fígado, lobo direito, ocupando área de 6,0 cm por 4,0 cm, com coágulos (marca 4)");
    expect(t).toContain("corpo estranho / projétil alojado no fígado, lobo direito, medindo 1,4 cm de comprimento, deformado (marca 5)");
    expect(d.marcas[3]!.p.rx).toBeCloseTo(3 * 65);
  });

  it("trajeto arrastado entre regiões: estende-se de uma à outra; editar e trocar o tipo", () => {
    const a = regiao("pulmoes", "pulmao_d_superior")!.centro;
    const b = regiao("pulmoes", "pulmao_d_inferior")!.centro;
    let d = marcar(novo(), {
      regiao: "pulmao_d_superior",
      vista: "pulmoes",
      tipo: "trajeto",
      x: (a[0] + b[0]) / 2,
      y: (a[1] + b[1]) / 2,
      orientacao: (Math.atan2(b[1] - a[1], b[0] - a[0]) * 180) / Math.PI,
      comprimento: Math.hypot(b[0] - a[0], b[1] - a[1]) / 70,
    });
    expect([d.marcas[0]!.reg_ini, d.marcas[0]!.reg_fim]).toEqual(["pulmao_d_superior", "pulmao_d_inferior"]);
    expect(paragrafos(d)[0]).toBe("Ao exame interno, observaram-se: trajeto de projétil, estendendo-se do pulmão direito, lobo superior ao pulmão direito, lobo inferior (marca 1), conforme croqui em anexo.");
    d = editarMarca(d, 1, { medidas: { a: 9 } });
    expect(d.marcas[0]!.p.comp).toBeCloseTo(9 * 70);
    expect(paragrafos(d)[0]).toContain("lobo inferior, com 9,0 cm de extensão (marca 1)");
    d = editarMarca(d, 1, { tipo: "contusao" });
    expect(d.marcas[0]!.p.rx).toBeGreaterThan(0);
    expect(d.marcas[0]!.reg_ini).toBeUndefined();
    expect(() => editarMarca(d, 1, { opcoes: { desvio: true } })).toThrow(/Opção "desvio" não vale para contusao/);
  });

  it("documento 1.0 com achado só no ponto abre com o desenho padrão e o mesmo texto", () => {
    const raw = {
      schema_version: "1.0.0",
      modo: "necropsia",
      pranchas: { externo: "corpo_masc", necropsia: "esqueleto_anterior" },
      marcas: [
        { vista: "esqueleto_anterior", tipo: "fratura", x: 742.3, y: 1344.7, rot: 0, p: {}, med: {}, regiao: "femur_d", seed: 1222, medida: "terço médio" },
        { vista: "abdome_aberto", tipo: "hematoma", x: 800, y: 900, rot: 0, p: {}, med: {}, regiao: "estomago", seed: 1259, obs: "subcapsular" },
      ],
    };
    const d = coerceMedicinaDoc(raw);
    expect(d.marcas[0]!.p).toEqual(padrao("fratura", "esqueleto_anterior"));
    expect(d.marcas[1]!.p.rx).toBeGreaterThan(0);
    expect(d.marcas[0]!.reg_ini).toBeUndefined();
    expect(paragrafos(d)[0]).toBe(`Ao exame interno, observaram-se: fratura no fêmur direito, medindo terço médio (marca 1); hematoma ${regiao("abdome_aberto", d.marcas[1]!.regiao)!.loc}, subcapsular (marca 2), conforme croqui em anexo.`);
    expect(linhaDaLegenda(d.marcas[0]!, 1)).toBe("1. Fratura – Fêmur direito (terço médio)");
    const s = serializeMedicinaDoc(d);
    expect(serializeMedicinaDoc(coerceMedicinaDoc(JSON.parse(JSON.stringify(s))))).toEqual(s);
  });
});

// ---------------------------------------------------------------- documento antigo (0.1)

/** Croqui corporal de antes da reforma: marcas na folha inteira, número do POP, tipos antigos. */
export const DOC_ANTIGO = {
  schema_version: "0.1",
  corpo_id: "11111111-2222-3333-4444-555555555555",
  occurrence_id: "oc-antigo",
  title: "Croqui corporal",
  created_at: "2026-10-01T10:00:00.000Z",
  updated_at: "2026-10-01T11:00:00.000Z",
  template_id: "corpo_masc",
  canvas: { width_px: 1536, height_px: 1024 },
  markers: [
    { id: "m2", number: 2, x: 1065, y: 262, template: "corpo_masc", tipo: "faf_saida", regiao: "pop_costas_7", lateralidade: "E", instrumento: null, dimensoes_cm: "1,5 x 1,0 cm", observacao: null, color: null, size: 12 },
    { id: "m1", number: 1, x: 497, y: 266, template: "corpo_masc", tipo: "faf_entrada", regiao: "pop_frente_11", lateralidade: "E", instrumento: "arma de fogo", dimensoes_cm: "0,8 cm", observacao: "com zona de tatuagem", color: null, size: 12 },
    { id: "m3", number: 3, x: 390, y: 420, template: "corpo_masc", tipo: "arma_branca", regiao: "pop_frente_15", lateralidade: "D", instrumento: null, dimensoes_cm: null, observacao: null, color: null, size: 12 },
    // fora da silhueta, perto do braço esquerdo: vai para dentro da região do POP
    { id: "m4", number: 4, x: 600, y: 300, template: "corpo_masc", tipo: "contusao", regiao: "pop_frente_21", lateralidade: "E", instrumento: null, dimensoes_cm: "3 x 2 x 1", observacao: "arroxeada", color: "#7c3aed", size: 14 },
    { id: "m5", number: 5, x: 220, y: 700, template: "orelhas", tipo: "mordida", regiao: null, lateralidade: null, instrumento: null, dimensoes_cm: null, observacao: null, color: null, size: 12 },
    { id: "m6", number: 6, x: 165, y: 600, template: "corpo_lateral_masc", tipo: "balistico", regiao: null, lateralidade: null, instrumento: null, dimensoes_cm: null, observacao: "projétil sob a pele", color: null, size: 12 },
    { id: "m7", number: 7, x: 860, y: 520, template: "cabeca_frontal_dorsal", tipo: "asfixia", regiao: null, lateralidade: null, instrumento: "corda", dimensoes_cm: "1 cm", observacao: null, color: null, size: 12 },
  ],
};

/** Documento 1.0 de antes do desenho da necropsia: achados só no ponto (p vazio, medida em texto). */
export const DOC_NEC_PONTO = {
  schema_version: "1.0.0",
  corpo_id: "nec-ponto",
  occurrence_id: "o",
  title: "Necropsia",
  modo: "necropsia",
  pranchas: { externo: "corpo_masc", necropsia: "cranio_lateral" },
  marcas: [
    { vista: "cranio_lateral", tipo: "fratura", x: 700, y: 500, rot: 0, p: {}, med: {}, regiao: "parietal_d", seed: 1037, medida: "6 cm" },
    { vista: "torax_aberto", tipo: "orificio_entrada", x: 600, y: 700, rot: 0, p: {}, med: {}, regiao: null, seed: 1074 },
    { vista: "abdome_aberto", tipo: "hemorragia", x: 900, y: 1000, rot: 0, p: {}, med: {}, regiao: "alcas_intestinais", seed: 1111, obs: "em moderada quantidade" },
    { vista: "rins", tipo: "laceracao", x: 500, y: 500, rot: 0, p: {}, med: {}, regiao: "rim_d_terco_medio", seed: 1148 },
  ],
  exportar: "marcadas",
};

describe("documento antigo", () => {
  const d = coerceMedicinaDoc(DOC_ANTIGO);

  it("abre sem perder marca: vista pelo recorte, ordem pelo número, tipo novo mais próximo", () => {
    expect(d.schema_version).toBe("1.0.0");
    expect(d.corpo_id).toBe(DOC_ANTIGO.corpo_id);
    expect(d.pranchas.externo).toBe("corpo_masc");
    expect(d.marcas).toHaveLength(7);
    expect(d.marcas.map((m) => [m.vista, m.tipo])).toEqual([
      ["corpo-masc-frente", "faf_entrada"],
      ["corpo-masc-costas", "faf_saida"],
      ["corpo-masc-frente", "perfurocortante"],
      ["corpo-masc-frente", "equimose"],
      ["orelha-direita", "mordedura"],
      ["corpo-masc-perfil", "outro"],
      ["cabeca-dorsal", "sulco"],
    ]);
    // na arte anterior o ponto caía na região; reprojetado, cai na mesma região da arte atual
    const m1 = d.marcas[0]!;
    const antiga = vistaAntiga("corpo-masc-frente")!;
    const r1 = antiga.regioes.find((r) => naRegiao(r, 497 - 309, 266 - 71))!;
    expect(m1.regiao).toBe(r1.id);
    expect(regiaoEm("corpo-masc-frente", m1.x, m1.y)!.id).toBe(r1.id);
    expect(d.arte_externo).toBe(ARTE_EXTERNO);
    expect(m1.med).toEqual({ a: 0.8 });
    expect(m1.obs).toBe("instrumento: arma de fogo; com zona de tatuagem");
    expect(d.marcas[1]!.med).toEqual({ a: 1.5, b: 1 });
    // 3 números para uma equimose (a, b): a medida inteira vai para a observação
    expect(d.marcas[3]!.obs).toBe("medidas: 3 x 2 x 1; arroxeada");
    expect(regiao(d.marcas[3]!.vista, d.marcas[3]!.regiao)?.pop).toMatch(/^frente 21 ·/);
    expect(naRegiao(regiao(d.marcas[3]!.vista, d.marcas[3]!.regiao)!, d.marcas[3]!.x, d.marcas[3]!.y)).toBe(true);
    expect(d.marcas[5]!.obs).toBe("achado balístico (projétil, estojo ou fragmento); projétil sob a pele");
    expect(d.marcas[6]!.obs).toBe("instrumento: corda");
    for (const m of d.marcas) expect(m.regiao).toBeTruthy();
  });

  it("texto do documento migrado", () => {
    const t = descreverMedicinaLegal(d);
    expect(t).toContain("Achado balístico (projétil, estojo ou fragmento); projétil sob a pele");
    expect(t).toContain("(marca 1), medindo 0,8 cm de diâmetro");
    expect(t).not.toContain("[região]");
  });

  it("1ª geração (corpo_completo, folha 1040 × 700) reescala", () => {
    const g = coerceMedicinaDoc({ corpo_id: "x", occurrence_id: "y", template_id: "corpo_completo", canvas: { width_px: 1040, height_px: 700 }, markers: [{ x: 330, y: 180, tipo: "outro", number: 1 }] });
    expect(g.marcas).toHaveLength(1);
    expect(g.marcas[0]!.vista).toBe("corpo-masc-frente");
    const r = vistaAntiga("corpo-masc-frente")!.regioes.find((x) => naRegiao(x, (330 * 1536) / 1040 - 309, (180 * 1024) / 700 - 71))!;
    expect(g.marcas[0]!.regiao).toBe(r.id);
    expect(naRegiao(regiao("corpo-masc-frente", r.id)!, g.marcas[0]!.x, g.marcas[0]!.y)).toBe(true);
  });

  it("envelope vazio do desktop vira documento novo", () => {
    const g = coerceMedicinaDoc({ schema_version: "0.1", corpo_id: "x", occurrence_id: "y", template_id: "corpo_completo", canvas: { width_px: 1040, height_px: 700 }, markers: [] });
    expect(g.marcas).toEqual([]);
    expect(g.modo).toBe("externo");
  });
});

describe("arte anterior do local de crime", () => {
  it("marca gravada na arte 1 vai para a mesma região da arte atual, com o tamanho pela razão das regiões, uma vez só", () => {
    const a = vistaAntiga("corpo-masc-frente")!;
    const r = a.regioes.find((x) => x.id === "toracica_e")!;
    const bruto = {
      schema_version: "1.0.0",
      corpo_id: "c",
      marcas: [
        { vista: "corpo-masc-frente", tipo: "faf_entrada", x: r.centro[0], y: r.centro[1], rot: 0, p: { d: 6 }, med: { a: 0.8 }, regiao: "toracica_e", seed: 1 },
        { vista: "esqueleto_anterior", tipo: "fratura", x: 700, y: 900, rot: 0, p: {}, med: {}, regiao: "femur_d", seed: 2 },
      ],
    };
    const d = coerceMedicinaDoc(bruto);
    const m = d.marcas[0]!;
    expect(m.regiao).toBe("toracica_e");
    expect(regiaoEm("corpo-masc-frente", m.x, m.y)?.id).toBe("toracica_e");
    expect(m.p.d).not.toBe(6);
    expect(d.marcas[1]!.x).toBe(700);
    expect(d.arte_externo).toBe(ARTE_EXTERNO);
    // gravado com a versão atual: não reprojeta de novo
    const de_novo = coerceMedicinaDoc(serializeMedicinaDoc(d));
    expect(de_novo.marcas[0]!.x).toBeCloseTo(m.x, 1);
    expect(de_novo.marcas[0]!.p.d).toBeCloseTo(m.p.d as number, 2);
  });

  it("toda região da arte anterior existe na atual (mesmos ids)", () => {
    for (const v of todasAsVistas().filter((x) => x.familia === "externo")) {
      const a = vistaAntiga(v.id)!;
      expect(a.regioes.map((r) => r.id).sort()).toEqual(v.regioes.map((r) => r.id).sort());
    }
  });

  it("perfil feminino ficou com a arte anterior: a marca não se move", () => {
    const m = { vista: "corpo-fem-perfil", tipo: "outro", x: 100.5, y: 400.2, rot: 0, p: { d: 9 }, med: {}, regiao: "toracica_d", seed: 1 };
    expect(reprojetarMarca(m)).toBe(m);
    const d = coerceMedicinaDoc({ schema_version: "1.0.0", marcas: [m] });
    expect([d.marcas[0]!.x, d.marcas[0]!.y, d.marcas[0]!.p.d]).toEqual([100.5, 400.2, 9]);
  });

  it("sem região: pela caixa do corpo inteiro", () => {
    const n = reprojetarMarca({ vista: "orelha-direita", tipo: "outro", x: 150, y: 250, rot: 0, p: { d: 10 }, med: {}, regiao: null, seed: 1 });
    expect(n.x).not.toBe(150);
    expect(n.regiao).toBeNull();
  });
});

// ---------------------------------------------------------------- casos para o LUPA

type Op = ["marcar", NovaMarca] | ["apagar", number] | ["editar", number, MudancaDaMarca] | ["mover", number, number, number] | ["modo", "externo" | "necropsia"];

function rng(seed: number) {
  let a = seed >>> 0 || 1;
  return () => {
    a |= 0;
    a = (a + 0x6d2b79f5) | 0;
    let t = Math.imul(a ^ (a >>> 15), 1 | a);
    t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t;
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };
}

function aplicar(d: SicroMedicinaDoc, op: Op): SicroMedicinaDoc {
  switch (op[0]) {
    case "marcar":
      return marcar(d, op[1]);
    case "apagar":
      return apagarMarca(d, op[1]);
    case "editar":
      return editarMarca(d, op[1], op[2]);
    case "mover":
      return moverMarca(d, op[1], op[2], op[3]);
    case "modo":
      return trocarModo(d, op[1]);
  }
}

const OPCOES: Record<string, [string, unknown[]][]> = {
  faf_entrada: [["tatuagem", [true, false]], ["esfumacamento", [true, false]], ["encostado", [true, false]], ["obliq", [0, 0.1, 0.35, 0.8]]],
  faf_saida: [["irreg", [0.2, 0.9]]],
  incisa: [["cauda", [true, false]]],
  perfurocortante: [["gumes", [1, 2]], ["cauda", [true, false]]],
  contusa: [["pontes", [true, false]]],
  escoriacao: [["crosta", [true, false]], ["estrias", [0, 45]]],
  equimose: [["cor", ["vermelha", "violacea", "azulada", "esverdeada", "amarelada"]]],
  hematoma: [["cor", ["vermelha", "amarelada"]]],
  queimadura: [["grau", [1, 2, 3, 4]]],
  sulco: [["mecanismo", ["enforcamento", "estrangulamento"]], ["curv", [-0.1, 0.2]]],
  defesa: [["n", [2, 3, 4]]],
};
const OPCOES_NEC: Record<string, [string, unknown[]][]> = {
  fratura: [["desvio", [true, false]], ["irreg", [0, 0.9]]],
  fratura_cominutiva: [["frag", [3, 4, 6]]],
  orificio_entrada: [["bisel", ["nao", "interno", "externo"]]],
  orificio_saida: [["bisel", ["interno", "externo"]], ["irreg", [0.2, 1]]],
  hemorragia: [["coagulos", [true, false]]],
  corpo_estranho: [["deformado", [true, false]]],
};
const ORIENT: (number | string | undefined)[] = [undefined, 0, 90, -35, 200, 17.5, "transversal", "longitudinal", "obliqua"];
const OBS = ["", "com bordas regulares", "em fase de cicatrização"];

function gerarOps(R: () => number): Op[] {
  const esc = <T,>(xs: readonly T[]): T => xs[Math.floor(R() * xs.length)]!;
  const vistas = todasAsVistas();
  const ops: Op[] = [];
  let n = 0;
  const total = 3 + Math.floor(R() * 7);
  for (let i = 0; i < total; i++) {
    const q = R();
    if (n > 0 && q < 0.12) {
      ops.push(["apagar", 1 + Math.floor(R() * n)]);
      n--;
    } else if (n > 0 && q < 0.25) {
      ops.push(["editar", 1 + Math.floor(R() * n), R() < 0.5 ? { medidas: { a: Math.round(R() * 80) / 10, b: R() < 0.5 ? null : 1.5 }, obs: esc(OBS) } : { obs: "editada" }]);
    } else if (n > 0 && q < 0.33) {
      ops.push(["modo", esc(["externo", "necropsia"] as const)]);
    } else {
      const v = R() < 0.6 ? esc(vistas.filter((x) => x.familia === "externo")) : esc(vistas.filter((x) => x.familia === "necropsia"));
      const r = esc(v.regioes);
      const nm: NovaMarca = { regiao: r.id, vista: v.id, tipo: "" };
      if (v.familia === "externo") {
        nm.tipo = esc(TIPOS_LESAO).id;
        const o = esc(ORIENT);
        if (o !== undefined) nm.orientacao = o;
        if (R() < 0.7) nm.medidas = { a: Math.round(1 + R() * 90) / 10, ...(R() < 0.6 ? { b: Math.round(1 + R() * 40) / 10 } : {}) };
        const opc: Record<string, number | boolean | string> = {};
        for (const [k, vs] of OPCOES[nm.tipo] ?? []) if (R() < 0.6) opc[k] = esc(vs) as number | boolean | string;
        if (Object.keys(opc).length) nm.opcoes = opc;
        if (nm.tipo === "sulco" && R() < 0.5) nm.comprimento = 9;
      } else {
        nm.tipo = esc(ACHADOS_NECROPSIA).id;
        if (R() < 0.3) nm.medida = esc(["3 cm", "2,0 × 1,5 cm", "terço médio"]);
        const o = esc(ORIENT);
        if (o !== undefined && R() < 0.5) nm.orientacao = o;
        if (R() < 0.5) nm.medidas = { ...(R() < 0.8 ? { a: Math.round(1 + R() * 90) / 10 } : {}), ...(R() < 0.5 ? { b: Math.round(1 + R() * 40) / 10 } : {}) };
        const opc: Record<string, number | boolean | string> = {};
        for (const [k, vs] of OPCOES_NEC[nm.tipo] ?? []) if (R() < 0.6) opc[k] = esc(vs) as number | boolean | string;
        if (Object.keys(opc).length) nm.opcoes = opc;
        if (nm.tipo === "trajeto" && R() < 0.5) nm.comprimento = 7;
      }
      const ob = esc(OBS);
      if (ob) nm.obs = ob;
      if (R() < 0.15) delete nm.vista;
      ops.push(["marcar", nm]);
      n++;
    }
  }
  return ops;
}

function gerarCasos() {
  const R = rng(20261203);
  const casos: unknown[] = [];
  while (casos.length < 60) {
    const ops = gerarOps(R);
    let d = novo();
    try {
      for (const op of ops) d = aplicar(d, op);
    } catch {
      continue; // região só na outra família sem vista etc.: sequência descartada
    }
    const s = serializeMedicinaDoc(d);
    casos.push({ ops, modo: d.modo, marcas: s.marcas, texto: descreverMedicinaLegal(d) });
  }
  // migração: documentos antigos sorteados (pontos espalhados pelas folhas)
  const tpls = ["corpo_masc", "corpo_fem", "corpo_lateral_masc", "corpo_lateral_fem", "cabeca_frontal_dorsal", "cabeca_lateral", "mao_direita", "mao_esquerda", "perna_direita", "perna_esquerda", "orelhas"];
  const dims: Record<string, [number, number]> = {
    corpo_masc: [1536, 1024], corpo_fem: [1536, 1024], corpo_lateral_masc: [330, 1272], corpo_lateral_fem: [309, 1257], cabeca_frontal_dorsal: [1536, 1024],
    cabeca_lateral: [1536, 1024], mao_direita: [1024, 1536], mao_esquerda: [1014, 806], perna_direita: [1024, 1536], perna_esquerda: [1024, 1536], orelhas: [1024, 1536],
  };
  const tiposAntigos = ["faf_entrada", "faf_saida", "arma_branca", "contusao", "queimadura", "asfixia", "mordida", "defesa", "balistico", "outro", "zzz"];
  const esc = <T,>(xs: readonly T[]): T => xs[Math.floor(R() * xs.length)]!;
  const antigos: unknown[] = [DOC_ANTIGO, DOC_NEC_PONTO];
  for (let i = 0; i < 19; i++) {
    const t = esc(tpls);
    const markers = Array.from({ length: 1 + Math.floor(R() * 5) }, (_, j) => {
      const tt = R() < 0.5 ? t : esc(tpls);
      const [w, h] = dims[tt]!;
      return {
        id: `m${j}`,
        number: 1 + Math.floor(R() * 9),
        x: Math.round(R() * w),
        y: Math.round(R() * h),
        template: R() < 0.8 ? tt : undefined,
        tipo: esc(tiposAntigos),
        regiao: R() < 0.5 ? `pop_${esc(["frente", "costas"])}_${1 + Math.floor(R() * 28)}` : null,
        instrumento: R() < 0.3 ? "faca" : null,
        dimensoes_cm: esc([null, "2 cm", "2,5 x 1,0 cm", "1 x 2 x 3", "grande"]),
        observacao: R() < 0.3 ? "recente" : null,
      };
    });
    antigos.push({ schema_version: "0.1", corpo_id: `a${i}`, occurrence_id: "o", title: "Croqui corporal", template_id: t, canvas: { width_px: dims[t]![0], height_px: dims[t]![1] }, markers });
  }
  for (const a of antigos) {
    const d = coerceMedicinaDoc(a);
    casos.push({ antigo: a, marcas: serializeMedicinaDoc(d).marcas, texto: descreverMedicinaLegal(d) });
  }
  // reprojeção: documentos 1.0 gravados sobre a arte anterior (sem arte_externo)
  const vistasExt = todasAsVistas().filter((v) => v.familia === "externo").map((v) => v.id);
  for (let i = 0; i < 20; i++) {
    const marcas = Array.from({ length: 1 + Math.floor(R() * 4) }, (_, j) => {
      const vid = esc(vistasExt);
      const a = vistaAntiga(vid)!;
      const r = esc(a.regioes);
      const tipo = esc(TIPOS_LESAO).id;
      const p = padrao(tipo, vid);
      const m: Record<string, unknown> = {
        vista: vid,
        tipo,
        x: Math.round((r.centro[0] + (R() - 0.5) * 20) * 10) / 10,
        y: Math.round((r.centro[1] + (R() - 0.5) * 20) * 10) / 10,
        rot: Math.round(R() * 180),
        p,
        med: { a: 1 + Math.floor(R() * 4) },
        regiao: R() < 0.85 ? r.id : null,
        seed: 100 + j,
      };
      if (tipo === "escoriacao" || tipo === "queimadura") m.pts = [[-8, -4], [6, -6], [9, 5], [-4, 7], [-9, 1]];
      if (tipo === "incisa" || tipo === "sulco") [m.reg_ini, m.reg_fim] = [r.id, null];
      return m;
    });
    const a = { schema_version: "1.0.0", corpo_id: `r${i}`, occurrence_id: "o", modo: "externo", marcas };
    const d = coerceMedicinaDoc(a);
    casos.push({ arte1: a, marcas: serializeMedicinaDoc(d).marcas, texto: descreverMedicinaLegal(d) });
  }
  return casos;
}

describe("casos para o LUPA", () => {
  it("60 sequências, 21 documentos anteriores e 20 da arte anterior rodados neste modelo (o porte em Rust confere)", () => {
    const arq = path.join(__dirname, "casos_lupa.json");
    const casos = gerarCasos();
    if (process.env.GERAR_CASOS === "1" || !existsSync(arq)) writeFileSync(arq, JSON.stringify(casos));
    expect(JSON.parse(readFileSync(arq, "utf8"))).toEqual(JSON.parse(JSON.stringify(casos)));
  });
});

describe("demo web", () => {
  it("documentos da demo (novo e antigo) gravados em scripts/croqui-web-demo/medicina-legal.json", () => {
    let d = makeMedicinaDoc("demo", "263", { title: "Lesões · vítima 1", now: "2026-12-03T00:00:00.000Z" });
    d = marcar(d, { regiao: "toracica_e", tipo: "perfurocortante", orientacao: -40, medidas: { a: 2.1, b: 0.6 } });
    d = marcar(d, { regiao: "hipocondrio_d", tipo: "faf_entrada", orientacao: 200, medidas: { a: 0.8 }, opcoes: { tatuagem: true, esfumacamento: true, obliq: 0.35 } });
    d = marcar(d, { regiao: "cervical_anterior", tipo: "incisa", orientacao: 18, medidas: { a: 6.4 } });
    d = marcar(d, { regiao: "braco_d", vista: "corpo-masc-costas", tipo: "equimose", orientacao: 75, opcoes: { cor: "azulada" } });
    d = marcar(d, { regiao: "joelho_e", tipo: "escoriacao", opcoes: { crosta: true }, medidas: { a: 3.5, b: 2 } });
    d = marcar(d, { regiao: "femur_d", tipo: "fratura", vista: "esqueleto_anterior", medida: "terço médio" });
    d = marcar(d, { regiao: "costelas_e", tipo: "fratura_cominutiva", vista: "esqueleto_anterior" });
    const arq = path.join(__dirname, "../../../../../scripts/croqui-web-demo/medicina-legal.json");
    const dados = { novo: serializeMedicinaDoc(d), antigo: DOC_ANTIGO };
    if (process.env.GERAR_CASOS === "1" || !existsSync(arq)) writeFileSync(arq, JSON.stringify(dados));
    expect(JSON.parse(readFileSync(arq, "utf8"))).toEqual(JSON.parse(JSON.stringify(dados)));
  });
});
