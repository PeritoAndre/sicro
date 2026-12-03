/** Esquema JSON (draft 2020-12) do `.sicrovet`, para o conector MCP do LUPA e validação externa. */

import { ESPECIES } from "./catalogo";
import { MARCAS_MAX, MEDIDA_MAX, NIVEIS, OBS_MAX, OUTRO_MAX, TIPOS, VET_SCHEMA_VERSION } from "./schema";

const nivel = { enum: [...NIVEIS, null] } as const;

export const VET_JSON_SCHEMA = {
  $schema: "https://json-schema.org/draft/2020-12/schema",
  $id: "https://sicro.barroso.dev.br/esquemas/sicrovet.json",
  title: "Croqui de Medicina Veterinária",
  description:
    "Achados marcados nas pranchas do animal (cão, gato, equino, bovino), escore de condição corporal e PPBEA (POP 1.02, SENASP 2024). " +
    "O número da marca é a posição na lista (1…).",
  type: "object",
  required: ["schema_version", "vet_id", "especie", "vista", "marcas", "ecc", "ppbea"],
  properties: {
    schema_version: { const: VET_SCHEMA_VERSION },
    vet_id: { type: "string" },
    occurrence_id: { type: "string" },
    title: { type: "string" },
    created_at: { type: "string", format: "date-time" },
    updated_at: { type: "string", format: "date-time" },
    especie: { enum: [...ESPECIES] },
    vista: { type: "string", description: "Vista aberta na tela (id do catálogo, como lateral-esquerda)." },
    marcas: {
      type: "array",
      maxItems: MARCAS_MAX,
      items: {
        type: "object",
        required: ["especie", "vista", "regiao", "nome", "lado", "tipo", "x", "y"],
        additionalProperties: false,
        properties: {
          especie: { enum: [...ESPECIES] },
          vista: { type: "string" },
          regiao: { type: "string", description: "Id da região no catálogo." },
          nome: { type: "string", description: "Nome da região na hora da marca." },
          lado: { enum: ["esquerdo", "direito", null] },
          tipo: { enum: [...TIPOS] },
          outro: { type: "string", maxLength: OUTRO_MAX, description: "Nome do achado quando o tipo é outro." },
          x: { type: "number", description: "Coordenada na prancha." },
          y: { type: "number" },
          obs: { type: "string", maxLength: OBS_MAX },
          medida: { type: "string", maxLength: MEDIDA_MAX },
        },
      },
    },
    ecc: {
      type: "object",
      required: ["escala", "valor"],
      properties: {
        escala: { const: 5, description: "POP 1.02, Anexo 3 (1–5)." },
        valor: { type: ["integer", "null"], minimum: 1, maximum: 5 },
      },
    },
    ppbea: {
      type: "object",
      required: ["nutricionais", "conforto", "saude", "comportamentais", "agressao"],
      properties: { nutricionais: nivel, conforto: nivel, saude: nivel, comportamentais: nivel, agressao: { type: "boolean" } },
    },
    exportar: { enum: ["marcadas", "atual"], description: "Vistas da figura do laudo." },
  },
} as const;
