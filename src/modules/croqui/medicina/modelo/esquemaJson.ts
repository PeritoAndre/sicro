/** Esquema JSON (draft 2020-12) do `.sicrocorpo` 1.0, para o conector MCP do LUPA e validação externa. */

import { ACHADOS_NECROPSIA, TIPOS_LESAO } from "./catalogo";
import { MARCAS_MAX, MEDIDA_MAX, ML_SCHEMA_VERSION, OBS_MAX, PONTOS_MAX } from "./schema";

export const ML_JSON_SCHEMA = {
  $schema: "https://json-schema.org/draft/2020-12/schema",
  $id: "https://sicro.barroso.dev.br/esquemas/sicrocorpo.json",
  title: "Croqui de Medicina Legal",
  description:
    "Marcas nas pranchas do local de crime e da necropsia (atlas), as duas desenhadas por parâmetros. " +
    "O número da marca é a posição na lista (1…). Documentos 0.1 (template_id, markers) migram ao abrir.",
  type: "object",
  required: ["schema_version", "corpo_id", "modo", "pranchas", "marcas"],
  properties: {
    schema_version: { const: ML_SCHEMA_VERSION },
    arte_externo: { type: "integer", minimum: 1, description: "Versão da arte do local de crime das coordenadas; sem o campo, a primeira (as marcas são reprojetadas ao abrir)." },
    corpo_id: { type: "string" },
    occurrence_id: { type: "string" },
    title: { type: "string" },
    created_at: { type: "string", format: "date-time" },
    updated_at: { type: "string", format: "date-time" },
    modo: { enum: ["externo", "necropsia"], description: "externo = local de crime; necropsia = corpo aberto." },
    pranchas: {
      type: "object",
      required: ["externo", "necropsia"],
      properties: { externo: { type: "string" }, necropsia: { type: "string" } },
      description: "Prancha aberta em cada modo (id do catálogo).",
    },
    marcas: {
      type: "array",
      maxItems: MARCAS_MAX,
      items: {
        type: "object",
        required: ["vista", "tipo", "x", "y", "rot", "p", "med", "regiao", "seed"],
        additionalProperties: false,
        properties: {
          vista: { type: "string", description: "Id da vista (define a família)." },
          tipo: { enum: [...new Set([...TIPOS_LESAO.map((t) => t.id), ...ACHADOS_NECROPSIA.map((t) => t.id)])] },
          x: { type: "number", description: "Centro, nas coordenadas da vista." },
          y: { type: "number" },
          rot: { type: "number", description: "Graus; 0 = eixo x da imagem." },
          p: { type: "object", description: "Parâmetros do desenho em px da vista (d, comp, larg, rx, ry, cor, grau…; necropsia: desvio, frag, bisel, coagulos, deformado, irreg). Ausentes vêm do padrão do tipo." },
          pts: { type: "array", maxItems: PONTOS_MAX, items: { type: "array", items: { type: "number" }, minItems: 2, maxItems: 2 } },
          med: { type: "object", properties: { a: { type: "number", minimum: 0 }, b: { type: "number", minimum: 0 } }, description: "Medidas em cm para o laudo (as duas famílias)." },
          regiao: { type: ["string", "null"] },
          reg_ini: { type: ["string", "null"] },
          reg_fim: { type: ["string", "null"] },
          seed: { type: "integer" },
          medida: { type: "string", maxLength: MEDIDA_MAX, description: "Necropsia: medida em texto livre (documentos anteriores às medidas)." },
          obs: { type: "string", maxLength: OBS_MAX },
        },
      },
    },
    exportar: { enum: ["marcadas", "atual"], description: "Pranchas da figura do laudo." },
  },
} as const;
