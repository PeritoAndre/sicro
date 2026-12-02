import { describe, expect, it } from "vitest";
import {
  ODONTO_JSON_SCHEMA,
  alternarDeciduo,
  alternarDente,
  alternarFace,
  anotarDente,
  arcadas,
  coerceOdontoDoc,
  compativeis,
  descreverOdontograma,
  dentesNaBoca,
  ehFdi,
  makeOdontoDoc,
  marcarDente,
  marcarFace,
  nomeDente,
  nomeFace,
  serializeOdontoDoc,
  trocarDenticao,
  ESTADOS,
  resumoParaFicha,
} from "./index";

const novo = () => makeOdontoDoc("o1", "oc1", { title: "Teste" });

describe("FDI", () => {
  it("aceita 11–48 e 51–85 e mais nada", () => {
    expect([11, 18, 48, 51, 55, 85].every(ehFdi)).toBe(true);
    expect([10, 19, 49, 56, 86, 9, 0, 1.5].some(ehFdi)).toBe(false);
  });
  it("nomeia dente e face", () => {
    expect(nomeDente(11)).toBe("incisivo central superior direito");
    expect(nomeDente(74)).toBe("primeiro molar inferior esquerdo decíduo");
    expect(nomeFace(11, "O")).toBe("incisal");
    expect(nomeFace(36, "O")).toBe("oclusal");
    expect(nomeFace(26, "L")).toBe("palatina");
    expect(nomeFace(46, "L")).toBe("lingual");
  });
});

describe("dentição", () => {
  it("permanente tem 32 na boca, decídua 20, mista 28 no padrão", () => {
    expect(dentesNaBoca(novo())).toHaveLength(32);
    expect(dentesNaBoca(trocarDenticao(novo(), "decidua"))).toHaveLength(20);
    const m = trocarDenticao(novo(), "mista");
    expect(dentesNaBoca(m)).toHaveLength(32);
    expect(dentesNaBoca(m)).toContain(54);
    expect(dentesNaBoca(m)).not.toContain(14);
  });
  it("ordem da tela: 18 à esquerda em cima, 48 à esquerda embaixo", () => {
    const a = arcadas(novo());
    expect(a.superior[0]).toBe(18);
    expect(a.superior[15]).toBe(28);
    expect(a.inferior[0]).toBe(48);
    expect(a.inferior[15]).toBe(38);
  });
  it("troca por dente: decíduo numa permanente vira mista só naquela posição", () => {
    const d = alternarDeciduo(novo(), 55);
    expect(d.denticao).toBe("mista");
    expect(d.deciduos).toEqual([15]);
    expect(dentesNaBoca(d)).toContain(55);
    expect(dentesNaBoca(d)).not.toContain(15);
    const volta = alternarDeciduo(d, 15);
    expect(volta.deciduos).toEqual([]);
  });
  it("molar 16 não tem decíduo", () => {
    expect(alternarDeciduo(novo(), 16)).toEqual(novo());
  });
  it("marcar um decíduo põe ele na boca", () => {
    const d = marcarDente(novo(), 75, "ausente_am");
    expect(dentesNaBoca(d)).toContain(75);
    expect(d.denticao).toBe("mista");
  });
});

describe("marcações", () => {
  it("ausente apaga o resto, inclusive as faces", () => {
    let d = marcarDente(novo(), 36, "coroa", { material: "ouro" });
    d = marcarDente(d, 36, "endodontia");
    d = marcarFace(d, 36, "O", { tipo: "carie" });
    expect(d.dentes["36"]!.estados).toEqual(["coroa", "endodontia"]);
    d = marcarDente(d, 36, "ausente_am");
    expect(d.dentes["36"]).toEqual({ estados: ["ausente_am"], faces: {} });
  });
  it("compatíveis convivem; substitutos se excluem", () => {
    expect(compativeis("coroa", "endodontia")).toBe(true);
    expect(compativeis("coroa", "implante")).toBe(true);
    expect(compativeis("implante", "endodontia")).toBe(false);
    expect(compativeis("pontico", "implante")).toBe(false);
    expect(compativeis("pontico", "coroa")).toBe(false);
    expect(compativeis("fratura", "pontico")).toBe(true);
    for (const e of ESTADOS) expect(compativeis("ausente_pm", e)).toBe(e === "ausente_pm");
    let d = marcarDente(novo(), 46, "implante");
    d = marcarDente(d, 46, "coroa", { material: "metaloceramica" });
    expect(d.dentes["46"]!.estados).toEqual(["coroa", "implante"]);
    d = marcarDente(d, 46, "pontico");
    expect(d.dentes["46"]!.estados).toEqual(["pontico"]);
    expect(d.dentes["46"]!.material).toBe("metaloceramica");
  });
  it("marca nova vence: face num dente ausente tira o ausente", () => {
    let d = marcarDente(novo(), 21, "ausente_pm");
    d = marcarFace(d, 21, "V", { tipo: "restauracao", material: "resina" });
    expect(d.dentes["21"]).toEqual({ estados: [], faces: { V: { restauracao: "resina" } } });
  });
  it("hígido limpa estados e faces e mantém a observação", () => {
    let d = marcarDente(novo(), 11, "fratura");
    d = anotarDente(d, 11, "fratura do ângulo mesial");
    d = marcarDente(d, 11, "higido");
    expect(d.dentes["11"]).toEqual({ estados: [], faces: {}, obs: "fratura do ângulo mesial" });
    expect(marcarDente(d, 11, "higido").dentes["11"]!.obs).toBeDefined();
    expect(anotarDente(d, 11, "").dentes["11"]).toBeUndefined();
  });
  it("idempotente e não muda o original", () => {
    const a = novo();
    const b = marcarDente(a, 16, "endodontia");
    expect(a.dentes).toEqual({});
    expect(marcarDente(b, 16, "endodontia")).toEqual(b);
  });
  it("pincel alterna; com outro material, troca o material", () => {
    let d = alternarDente(novo(), 11, "coroa", { material: "ouro" });
    d = alternarDente(d, 11, "coroa", { material: "ceramica" });
    expect(d.dentes["11"]!.material).toBe("ceramica");
    d = alternarDente(d, 11, "coroa", { material: "ceramica" });
    expect(d.dentes["11"]).toBeUndefined();
    d = alternarFace(d, 16, "O", { tipo: "restauracao", material: "amalgama" });
    d = alternarFace(d, 16, "O", { tipo: "carie" });
    expect(d.dentes["16"]!.faces.O).toEqual({ restauracao: "amalgama", carie: true });
    d = alternarFace(d, 16, "O", { tipo: "restauracao", material: "amalgama" });
    expect(d.dentes["16"]!.faces.O).toEqual({ carie: true });
  });
  it("erros legíveis", () => {
    expect(() => marcarDente(novo(), 19, "coroa")).toThrow(/FDI/);
    expect(() => marcarDente(novo(), 11, "quebrado" as never)).toThrow(/Estado/);
    expect(() => marcarFace(novo(), 11, "X" as never, { tipo: "carie" })).toThrow(/Face/);
    expect(() => marcarFace(novo(), 11, "O", { tipo: "restauracao", material: "prata" as never })).toThrow(/Material/);
  });
});

describe("serialização", () => {
  it("ida e volta sem perda", () => {
    let d = trocarDenticao(novo(), "mista");
    d = marcarDente(d, 21, "coroa", { material: "ouro" });
    d = marcarDente(d, 21, "endodontia");
    d = marcarFace(d, 36, "M", { tipo: "restauracao", material: "ionomero" });
    d = anotarDente(d, 54, "mobilidade");
    const s = serializeOdontoDoc(d);
    const volta = coerceOdontoDoc(JSON.parse(JSON.stringify(s)));
    expect(volta).toEqual(s);
    expect(Object.keys(s.dentes)).toEqual(["21", "36", "54"]);
  });
  it("coerce nunca quebra e limpa lixo", () => {
    expect(() => coerceOdontoDoc(null)).not.toThrow();
    expect(() => coerceOdontoDoc("x")).not.toThrow();
    const d = coerceOdontoDoc({
      denticao: "alienigena",
      deciduos: [14, 16, 54, "x"],
      dentes: { "11": { estados: ["coroa", "voando"], material: "prata", faces: { O: { carie: true }, Z: {} } }, "99": { estados: [] } },
    });
    expect(d.denticao).toBe("permanente");
    expect(d.deciduos).toEqual([14]);
    expect(d.dentes).toEqual({ "11": { estados: ["coroa"], faces: { O: { carie: true } } } });
    expect(d.schema_version).toBe("1.0.0");
  });
  it("esquema JSON cobre os campos do documento", () => {
    const props = Object.keys(ODONTO_JSON_SCHEMA.properties);
    expect(props.sort()).toEqual(Object.keys(serializeOdontoDoc(novo())).sort());
    expect(ODONTO_JSON_SCHEMA.properties.dentes.additionalProperties.properties.estados.items.enum).toEqual([...ESTADOS]);
  });
});

describe("texto do laudo", () => {
  it("sem marcações", () => {
    expect(descreverOdontograma(novo())).toBe(
      "Ao exame odontolegal, segundo a notação FDI, observou-se dentição permanente, com os 32 elementos hígidos.",
    );
  });
  it("agrupa por condição e fecha com os hígidos", () => {
    let d = novo();
    for (const n of [18, 28, 38]) d = marcarDente(d, n, "ausente_am");
    d = marcarDente(d, 31, "ausente_pm");
    d = marcarDente(d, 21, "coroa", { material: "ouro" });
    d = marcarDente(d, 11, "coroa", { material: "metaloceramica" });
    d = marcarDente(d, 12, "coroa", { material: "metaloceramica" });
    d = marcarDente(d, 21, "endodontia");
    d = marcarFace(d, 16, "O", { tipo: "restauracao", material: "amalgama" });
    d = marcarFace(d, 16, "M", { tipo: "restauracao", material: "amalgama" });
    d = marcarFace(d, 36, "O", { tipo: "restauracao", material: "amalgama" });
    d = marcarFace(d, 46, "O", { tipo: "carie" });
    d = marcarDente(d, 48, "sem_informacao");
    d = anotarDente(d, 21, "coroa com desadaptação cervical.");
    expect(descreverOdontograma(d)).toBe(
      "Ao exame odontolegal, segundo a notação FDI, observou-se: dentição permanente; " +
        "ausência ante mortem dos elementos 18, 28 e 38; ausência post mortem do elemento 31; " +
        "coroa protética em metalocerâmica nos elementos 11 e 12 e em ouro no elemento 21; " +
        "tratamento endodôntico no elemento 21; " +
        "restauração em amálgama nos elementos 16 (faces oclusal e mesial) e 36 (face oclusal); " +
        "lesão de cárie no elemento 46 (face oclusal). " +
        "Sem informação quanto ao elemento 48. Os demais elementos (21) apresentavam-se hígidos. " +
        "Observações: elemento 21: coroa com desadaptação cervical.",
    );
  });
  it("decíduo trocado pelo permanente não entra no texto", () => {
    let d = marcarDente(novo(), 55, "fratura");
    d = alternarDeciduo(d, 55);
    expect(descreverOdontograma(d)).not.toContain("55");
    expect(descreverOdontograma(alternarDeciduo(d, 15))).toContain("fratura no elemento 55");
  });
  it("faces com o nome do dente: incisal e palatina", () => {
    const d = marcarFace(marcarFace(novo(), 11, "O", { tipo: "carie" }), 11, "L", { tipo: "carie" });
    expect(descreverOdontograma(d)).toContain("elemento 11 (faces incisal e palatina)");
  });
  it("não irrompido e prótese removível", () => {
    let d = marcarDente(novo(), 38, "nao_irrompido");
    d = marcarDente(d, 48, "nao_irrompido");
    d = marcarDente(d, 41, "protese_removivel");
    const t = descreverOdontograma(d);
    expect(t).toContain("elementos 38 e 48 não irrompidos");
    expect(t).toContain("prótese removível repondo o elemento 41");
  });
});

describe("ficha clínica odontolegal", () => {
  it("ausências, dentição mista e elementos de interesse", () => {
    let d = trocarDenticao(novo(), "mista");
    d = marcarDente(d, 18, "ausente_am");
    d = marcarDente(d, 31, "ausente_pm");
    d = marcarDente(d, 21, "coroa", { material: "ouro" });
    d = marcarDente(d, 21, "endodontia");
    d = marcarFace(d, 16, "O", { tipo: "restauracao", material: "amalgama" });
    d = marcarFace(d, 16, "M", { tipo: "restauracao", material: "amalgama" });
    d = marcarFace(d, 11, "L", { tipo: "carie" });
    d = anotarDente(d, 54, "mobilidade grau II");
    const r = resumoParaFicha(d);
    expect(r.ausencias).toEqual([18, 31]);
    expect(r.denticaoMista).toBe(true);
    expect(r.semElementosDeInteresse).toBe(false);
    expect(r.elementosDeInteresse).toEqual([
      { dente: 11, descricao: "cárie (P)" },
      { dente: 16, descricao: "restauração em amálgama (OM)" },
      { dente: 21, descricao: "coroa protética em ouro; tratamento endodôntico" },
      { dente: 54, descricao: "mobilidade grau II" },
    ]);
    const t = descreverOdontograma(d, { comFicha: true });
    expect(t).toContain("\n\nAusências dentárias: 18 e 31.\nDentição mista: sim.\nElementos de interesse:\n11: cárie (P).");
  });
  it("sem nada marcado", () => {
    const r = resumoParaFicha(novo());
    expect(r).toEqual({ ausencias: [], denticaoMista: false, elementosDeInteresse: [], semElementosDeInteresse: true });
    expect(descreverOdontograma(novo(), { comFicha: true })).toContain("Sem elementos de interesse.");
  });
});
