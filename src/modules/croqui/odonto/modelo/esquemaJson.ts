/** Esquema JSON (draft 2020-12) do `.sicroodonto`, para o conector MCP do LUPA e validação externa. */

import { DENTICOES, ESTADOS, MATERIAIS_PROTESE, MATERIAIS_RESTAURACAO, ODONTO_SCHEMA_VERSION } from "./schema";

const marcaDeFace = {
  type: "object",
  additionalProperties: false,
  properties: {
    restauracao: { enum: [...MATERIAIS_RESTAURACAO], description: "Material da restauração na face." },
    carie: { const: true, description: "Lesão de cárie na face." },
  },
} as const;

export const ODONTO_JSON_SCHEMA = {
  $schema: "https://json-schema.org/draft/2020-12/schema",
  $id: "https://sicro.barroso.dev.br/esquemas/sicroodonto.json",
  title: "Croqui de Odontologia Legal (odontograma FDI)",
  description:
    "Odontograma pericial pelo POP 7.05 (SENASP 2024) e formulário PM da INTERPOL (campos 630, 635 e 645). " +
    "Dente sem registro em `dentes` está hígido. Faces: O oclusal/incisal, M mesial, D distal, V vestibular, L lingual/palatina.",
  type: "object",
  required: ["schema_version", "odonto_id", "denticao", "deciduos", "dentes"],
  properties: {
    schema_version: { const: ODONTO_SCHEMA_VERSION },
    odonto_id: { type: "string" },
    occurrence_id: { type: "string" },
    title: { type: "string" },
    created_at: { type: "string", format: "date-time" },
    updated_at: { type: "string", format: "date-time" },
    denticao: { enum: [...DENTICOES], description: "Campo 645 da INTERPOL." },
    deciduos: {
      type: "array",
      description: "Na dentição mista, posições (número do permanente, unidade 1–5) ocupadas pelo decíduo. Ex.: 14 → está o 54.",
      items: { type: "integer", enum: [11, 12, 13, 14, 15, 21, 22, 23, 24, 25, 31, 32, 33, 34, 35, 41, 42, 43, 44, 45] },
      uniqueItems: true,
    },
    dentes: {
      type: "object",
      description: "Registro por número FDI (11–48, 51–85).",
      propertyNames: { pattern: "^([1-4][1-8]|[5-8][1-5])$" },
      additionalProperties: {
        type: "object",
        required: ["estados", "faces"],
        additionalProperties: false,
        properties: {
          estados: {
            type: "array",
            uniqueItems: true,
            items: { enum: [...ESTADOS] },
            description:
              "Vazio = hígido. ausente_am, ausente_pm, nao_irrompido e sem_informacao ficam sozinhos; pontico, implante e protese_removivel " +
              "não convivem entre si nem com endodontia; coroa convive com endodontia, fratura e implante.",
          },
          material: { enum: [...MATERIAIS_PROTESE], description: "Material da coroa ou do pôntico." },
          faces: {
            type: "object",
            additionalProperties: false,
            properties: { O: marcaDeFace, M: marcaDeFace, D: marcaDeFace, V: marcaDeFace, L: marcaDeFace },
          },
          obs: { type: "string" },
        },
      },
    },
    vista: { enum: ["tecnica", "boca"] },
    exportar: { enum: ["tecnica", "boca", "ambas"], description: "Vista que vai para a figura do laudo." },
  },
} as const;
