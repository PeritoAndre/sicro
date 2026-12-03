import { existsSync, readFileSync, writeFileSync } from "node:fs";
import path from "node:path";
import { describe, expect, it } from "vitest";
import {
  ESPECIES,
  GRUPOS_PPBEA,
  NIVEIS,
  TIPOS,
  VET_JSON_SCHEMA,
  apagarMarca,
  artigo,
  coerceVetDoc,
  definirAgressao,
  definirEcc,
  definirPpbea,
  descreverVeterinario,
  editarMarca,
  linhaDaLegenda,
  emOrdem,
  grauPpbea,
  ladoDoNome,
  limparMarcas,
  makeVetDoc,
  marcar,
  regiao,
  serializeVetDoc,
  trocarEspecie,
  vistaPadrao,
  vistasDe,
  vistasDaFigura,
  type GrupoPpbea,
  type NivelPpbea,
  type SicroVetDoc,
} from "./index";

const novo = (especie: SicroVetDoc["especie"] = "cao") => makeVetDoc("v1", "oc1", { title: "Teste", especie });

describe("catálogo", () => {
  it("toda espécie tem vistas e toda região tem nome, contorno e centro dentro da prancha", () => {
    for (const e of ESPECIES) {
      expect(vistasDe(e).length).toBeGreaterThan(0);
      expect(vistaPadrao(e)).toBe("lateral-esquerda");
      for (const v of vistasDe(e)) {
        expect(v.imagem).toBe(`${e}-${v.id}.webp`);
        const ids = new Set<string>();
        for (const r of v.regioes) {
          expect(r.nome.length).toBeGreaterThan(2);
          expect(r.d.startsWith("M")).toBe(true);
          expect(r.centro[0]).toBeGreaterThanOrEqual(0);
          expect(r.centro[0]).toBeLessThanOrEqual(v.largura);
          expect(r.centro[1]).toBeGreaterThanOrEqual(0);
          expect(r.centro[1]).toBeLessThanOrEqual(v.altura);
          ids.add(r.id);
        }
        expect(ids.size).toBe(v.regioes.length);
      }
    }
    expect(vistasDe("equino").map((v) => v.id)).toEqual(["lateral-esquerda", "lateral-direita", "dorsal", "ventral", "cabeca-frontal"]);
    expect(vistasDe("gato").map((v) => v.id)).toEqual(["lateral-esquerda", "lateral-direita"]);
  });

  it("lado vem do nome", () => {
    expect(ladoDoNome("Tórax lateral esquerdo")).toBe("esquerdo");
    expect(ladoDoNome("Região auricular direita")).toBe("direito");
    expect(ladoDoNome("Membro pélvico direito – coxa")).toBe("direito");
    expect(ladoDoNome("Dorso")).toBeNull();
  });

  it("artigo da região", () => {
    expect(artigo("Região cervical dorsal")).toBe("na");
    expect(artigo("Garupa / região sacral")).toBe("na");
    expect(artigo("Tórax lateral esquerdo")).toBe("no");
    expect(artigo("Úbere")).toBe("no");
    expect(artigo("Membro torácico esquerdo – carpo")).toBe("no");
    expect(artigo("Cauda")).toBe("na");
  });
});

describe("marcas", () => {
  it("guarda espécie, vista, região, nome, lado, tipo e o ponto (centro sem coordenada)", () => {
    let d = marcar(novo(), { vista: "lateral-esquerda", regiao: "torax_lateral_e", tipo: "escoriacao", medida: " 3,0 cm ", obs: "" });
    d = marcar(d, { vista: "lateral-esquerda", regiao: "cervical_lateral_e", tipo: "lesao_coleira", x: 500, y: 400 });
    const r = regiao("cao", "lateral-esquerda", "torax_lateral_e")!;
    expect(d.marcas[0]).toEqual({ especie: "cao", vista: "lateral-esquerda", regiao: "torax_lateral_e", nome: r.nome, lado: "esquerdo", tipo: "escoriacao", x: r.centro[0], y: r.centro[1], medida: "3,0 cm" });
    expect(d.marcas[1]).toMatchObject({ x: 500, y: 400, lado: "esquerdo" });
  });

  it("recusa vista, região e tipo que não existem", () => {
    expect(() => marcar(novo("gato"), { vista: "dorsal", regiao: "dorso", tipo: "escoriacao" })).toThrow(/Vista "dorsal" não existe para gato/);
    expect(() => marcar(novo(), { vista: "dorsal", regiao: "xyz", tipo: "escoriacao" })).toThrow(/Região "xyz"/);
    expect(() => marcar(novo(), { vista: "dorsal", regiao: "dorso", tipo: "corte" as never })).toThrow(/Tipo de achado "corte"/);
  });

  it("apagar renumera; editar troca tipo, obs e medida", () => {
    let d = novo();
    for (const reg of ["torax_lateral_e", "dorso", "cauda"]) d = marcar(d, { vista: reg === "dorso" ? "dorsal" : "lateral-esquerda", regiao: reg, tipo: "contusao" });
    d = apagarMarca(d, 2);
    expect(d.marcas.map((m) => m.regiao)).toEqual(["torax_lateral_e", "cauda"]);
    d = editarMarca(d, 2, { tipo: "mordedura", obs: "com perda de pelos", medida: "2 cm" });
    expect(d.marcas[1]).toMatchObject({ tipo: "mordedura", obs: "com perda de pelos", medida: "2 cm" });
    d = editarMarca(d, 2, { obs: "  " });
    expect(d.marcas[1]!.obs).toBeUndefined();
    expect(() => apagarMarca(d, 3)).toThrow(/Não há marca 3/);
    expect(limparMarcas(d).marcas).toEqual([]);
  });

  it("espécie só troca sem marcas", () => {
    const d = trocarEspecie(novo(), "equino");
    expect([d.especie, d.vista]).toEqual(["equino", "lateral-esquerda"]);
    const m = marcar(novo(), { vista: "dorsal", regiao: "dorso", tipo: "alopecia" });
    expect(() => trocarEspecie(m, "gato")).toThrow(/Apague as marcas/);
  });
});

describe("PPBEA", () => {
  const com = (v: [NivelPpbea, NivelPpbea, NivelPpbea, NivelPpbea], agr = false) => {
    let d = novo();
    GRUPOS_PPBEA.forEach((g, i) => (d = definirPpbea(d, g.id, v[i]!)));
    return grauPpbea(definirAgressao(d, agr));
  };
  it("regra de Hammerschmidt & Molento", () => {
    expect(grauPpbea(novo())).toBeNull();
    expect(grauPpbea(definirPpbea(novo(), "saude", "inadequado"))).toBeNull();
    expect(grauPpbea(definirAgressao(novo(), true))).toBe("muito_baixo");
    expect(com(["inadequado", "inadequado", "inadequado", "adequado"])).toBe("muito_baixo");
    expect(com(["inadequado", "regular", "adequado", "adequado"])).toBe("baixo");
    expect(com(["regular", "regular", "adequado", "adequado"])).toBe("regular");
    expect(com(["regular", "adequado", "adequado", "adequado"])).toBe("alto");
    expect(com(["adequado", "adequado", "adequado", "adequado"])).toBe("muito_alto");
    expect(com(["adequado", "adequado", "adequado", "adequado"], true)).toBe("muito_baixo");
  });
});

describe("texto do laudo", () => {
  it("espécie, escore, achados em ordem topográfica e o grau", () => {
    let d = novo();
    d = marcar(d, { vista: "lateral-esquerda", regiao: "torax_lateral_e", tipo: "escoriacao" });
    d = marcar(d, { vista: "lateral-esquerda", regiao: "cervical_lateral_e", tipo: "lesao_coleira", medida: "12 cm", obs: "com tecido de granulação" });
    d = marcar(d, { vista: "lateral-esquerda", regiao: "auricular_e", tipo: "miiase" });
    d = definirEcc(d, 2);
    for (const [g, n] of [["nutricionais", "inadequado"], ["conforto", "regular"], ["saude", "inadequado"], ["comportamentais", "adequado"]] as [GrupoPpbea, NivelPpbea][]) d = definirPpbea(d, g, n);
    expect(emOrdem(d).map((m) => m.n)).toEqual([3, 2, 1]);
    expect(descreverVeterinario(d)).toBe(
      "Ao exame, tratava-se de um cão (Canis lupus familiaris), com escore de condição corporal 2/5 (magro), segundo a escala do POP 1.02, Anexo 3 (1–5).\n\n" +
        "Ao exame externo, em ordem topográfica, observaram-se: miíase na região auricular esquerda (orelha) (marca 3); lesão por coleira ou corda na região cervical lateral esquerda (pescoço), medindo 12 cm, com tecido de granulação (marca 2); escoriação no tórax lateral esquerdo (costelas) (marca 1), conforme croqui em anexo.\n\n" +
        "Pela aplicação do Protocolo Pericial de Bem-Estar Animal (PPBEA), o grau de bem-estar foi classificado como baixo, compatível com sofrimento animal (POP 1.02, item 6.11).",
    );
  });

  it("sem escore, sem marcas e sem PPBEA; com agressão; escala só 1–5", () => {
    expect(descreverVeterinario(novo("gato"))).toBe("Ao exame, tratava-se de um gato (Felis catus).\n\nAo exame externo, não foram observadas lesões.");
    const d = definirEcc(definirAgressao(novo("equino"), true), 3);
    const t = descreverVeterinario(d);
    expect(t).toContain("escore de condição corporal 3/5 (ideal), segundo a escala do POP 1.02, Anexo 3 (1–5).");
    expect(t).toContain("classificado como muito baixo, em razão de agressão física intencional evidente, compatível com sofrimento animal");
    let a = novo();
    for (const g of GRUPOS_PPBEA) a = definirPpbea(a, g.id, "adequado");
    expect(descreverVeterinario(a)).toContain("classificado como muito alto, não compatível com sofrimento animal por este protocolo (POP 1.02, item 6.11).");
    expect(() => definirEcc(novo(), 6)).toThrow(/1 a 5/);
  });

  it("outro achado com nome livre; casco crescido e arreio", () => {
    let d = marcar(novo("equino"), { vista: "lateral-esquerda", regiao: "mt_e_casco", tipo: "casco_unha_crescidos" });
    d = marcar(d, { vista: "lateral-esquerda", regiao: "dorso", tipo: "outro", outro: "Fístula" });
    d = marcar(d, { vista: "lateral-esquerda", regiao: "lombar", tipo: "marcas_arreio", outro: "ignorado" });
    expect(d.marcas[2]!.outro).toBeUndefined();
    const t = descreverVeterinario(d);
    expect(t).toContain("fístula no dorso (costas) (marca 2)");
    expect(t).toContain("casco ou unha crescidos no membro torácico esquerdo – úngula (casco) (marca 1)");
    expect(t).toContain("marcas de arreio na região lombar (lombo) (marca 3)");
    expect(linhaDaLegenda(d.marcas[1]!, 2)).toBe("2. Fístula – Dorso (costas)");
    // Trocar o tipo tira o nome livre; sem nome, volta "Outro achado".
    expect(editarMarca(d, 2, { tipo: "contusao" }).marcas[1]!.outro).toBeUndefined();
    expect(linhaDaLegenda(editarMarca(d, 2, { outro: "" }).marcas[1]!, 2)).toBe("2. Outro achado – Dorso (costas)");
    const s = serializeVetDoc(d);
    expect(serializeVetDoc(coerceVetDoc(JSON.parse(JSON.stringify(s))))).toEqual(s);
  });

  it("documento antigo com escala 1–9 volta sem escore", () => {
    expect(coerceVetDoc({ ecc: { escala: 9, valor: 3 } }).ecc).toEqual({ escala: 5, valor: null });
    expect(coerceVetDoc({ ecc: { escala: 5, valor: 3 } }).ecc).toEqual({ escala: 5, valor: 3 });
  });

  it("vistas da figura: as marcadas na ordem do catálogo, ou a aberta", () => {
    let d = marcar(novo(), { vista: "cabeca-frontal", regiao: vistasDe("cao")[3]!.regioes[0]!.id, tipo: "escoriacao" });
    d = marcar(d, { vista: "dorsal", regiao: "dorso", tipo: "escoriacao" });
    expect(vistasDaFigura(d)).toEqual(["dorsal", "cabeca-frontal"]);
    expect(vistasDaFigura({ ...d, exportar: "atual", vista: "lateral-direita" })).toEqual(["lateral-direita"]);
    expect(vistasDaFigura(novo())).toEqual(["lateral-esquerda"]);
  });
});

describe("esquema", () => {
  it("abre qualquer coisa sem quebrar e volta igual", () => {
    for (const raw of [null, 1, "x", [], { especie: "dragao", marcas: "x", ecc: { escala: 7, valor: 9 }, ppbea: { saude: "ótimo" } }]) {
      const d = coerceVetDoc(raw, { vet_id: "a" });
      expect(d.especie).toBe("cao");
      expect(d.marcas).toEqual([]);
      expect(d.ecc).toEqual({ escala: 5, valor: null });
      expect(d.ppbea.saude).toBeNull();
    }
    let d = marcar(novo("bovino"), { vista: "lateral-direita", regiao: vistasDe("bovino")[1]!.regioes[5]!.id, tipo: "queimadura", obs: "x" });
    d = definirEcc(definirPpbea(d, "conforto", "regular"), 5);
    const s = serializeVetDoc(d);
    expect(serializeVetDoc(coerceVetDoc(JSON.parse(JSON.stringify(s))))).toEqual(s);
    // Marca de região que saiu do catálogo continua (com o nome guardado); tipo desconhecido vira "outro".
    const velho = coerceVetDoc({ especie: "cao", marcas: [{ vista: "x", regiao: "y", nome: "Região antiga direita", tipo: "zzz", x: "a" }, { regiao: 3 }] });
    expect(velho.marcas).toEqual([{ especie: "cao", vista: "x", regiao: "y", nome: "Região antiga direita", lado: "direito", tipo: "outro", x: 0, y: 0 }]);
    expect(descreverVeterinario(velho)).toContain("outro achado na região antiga direita (marca 1)");
  });

  it("esquema JSON lista os tipos e as espécies", () => {
    expect(VET_JSON_SCHEMA.properties.especie.enum).toEqual([...ESPECIES]);
    expect(VET_JSON_SCHEMA.properties.marcas.items.properties.tipo.enum).toEqual([...TIPOS]);
  });
});

// ── Casos para o porte em Rust do LUPA (nucleo/src/veterinaria): o documento e o texto têm de sair iguais.
// GERAR_CASOS=1 regrava; sem ela, o teste confere que o arquivo ainda bate com este código.

type Op = ["marcar", string, string, string, string, string, string] | ["apagar", number] | ["editar", number, string, string, string, string] | ["ecc", number | null] | ["ppbea", string, string | null] | ["agressao", boolean];

function aplicar(d: SicroVetDoc, op: Op): SicroVetDoc {
  switch (op[0]) {
    case "marcar":
      return marcar(d, { vista: op[1], regiao: op[2], tipo: op[3] as never, obs: op[4], medida: op[5], outro: op[6] });
    case "apagar":
      return apagarMarca(d, op[1]);
    case "editar":
      return editarMarca(d, op[1], { tipo: op[2] as never, obs: op[3], medida: op[4], outro: op[5] });
    case "ecc":
      return definirEcc(d, op[1]);
    case "ppbea":
      return definirPpbea(d, op[1] as GrupoPpbea, op[2] as NivelPpbea | null);
    case "agressao":
      return definirAgressao(d, op[1]);
  }
}

function gerarCasos() {
  let semente = 20261202;
  const rnd = () => ((semente = (semente * 1103515245 + 12345) % 2147483648) / 2147483648);
  const um = <T,>(l: readonly T[]): T => l[Math.floor(rnd() * l.length)]!;
  const OBS = ["", "", "com crostas", "recente, com bordas irregulares", "em fase de cicatrização"];
  const MED = ["", "", "3,0 cm", "2 cm × 1 cm"];
  const OUTRO = ["", "Fístula", "Necrose de cauda"];
  const casos = [];
  for (let c = 0; c < 60; c++) {
    const especie = ESPECIES[c % ESPECIES.length]!;
    let d = makeVetDoc("caso", "oc", { especie });
    const ops: Op[] = [];
    // Dois em cada três casos com os quatro grupos avaliados (o grau sai).
    if (c % 3) for (const g of GRUPOS_PPBEA) ops.push(["ppbea", g.id, um(NIVEIS)]);
    for (const op of ops) d = aplicar(d, op);
    const n = 1 + Math.floor(rnd() * 12);
    for (let k = 0; k < n; k++) {
      const r = rnd();
      let op: Op;
      if (r < 0.55 || !d.marcas.length) {
        const v = um(vistasDe(especie));
        op = ["marcar", v.id, um(v.regioes).id, um(TIPOS), um(OBS), um(MED), um(OUTRO)];
      } else if (r < 0.65) op = ["apagar", 1 + Math.floor(rnd() * d.marcas.length)];
      else if (r < 0.72) op = ["editar", 1 + Math.floor(rnd() * d.marcas.length), um(TIPOS), um(OBS), um(MED), um(OUTRO)];
      else if (r < 0.82) op = ["ecc", rnd() < 0.15 ? null : 1 + Math.floor(rnd() * 5)];
      else if (r < 0.96) op = ["ppbea", um(GRUPOS_PPBEA).id, rnd() < 0.1 ? null : um(NIVEIS)];
      else op = ["agressao", rnd() < 0.5];
      d = aplicar(d, op);
      ops.push(op);
    }
    const s = serializeVetDoc(d);
    casos.push({ especie, ops, marcas: s.marcas, ecc: s.ecc, ppbea: s.ppbea, grau: grauPpbea(d), texto: descreverVeterinario(d) });
  }
  return casos;
}

describe("casos do LUPA", () => {
  it("o arquivo bate com o código", () => {
    const arq = path.join(__dirname, "casos_lupa.json");
    const casos = gerarCasos();
    if (process.env.GERAR_CASOS === "1" || !existsSync(arq)) writeFileSync(arq, JSON.stringify(casos));
    expect(JSON.parse(readFileSync(arq, "utf8"))).toEqual(casos);
  });
});
