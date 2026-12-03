/**
 * Modelo do croqui de Medicina Legal. Funções puras (o LUPA tem o porte em Rust para o conector MCP):
 *
 * - `marcar(doc, { regiao, tipo, vista?, x?, y?, orientacao?, medidas?, comprimento?, opcoes?, medida?, obs? })`.
 * - `apagarMarca`, `editarMarca`, `moverMarca`, `trocarMarca`, `limparMarcas`: pela marca n (1…).
 * - `trocarModo`, `abrirPrancha`; `descreverMedicinaLegal(doc)`: texto do laudo.
 * - `coerceMedicinaDoc`: qualquer JSON, inclusive o formato antigo (migra).
 */

export * from "./catalogo";
export * from "./parametros";
export * from "./geometria";
export * from "./schema";
export * from "./marcar";
export * from "./texto";
export { migrarMarcador, numerosDaMedida, TIPO_ANTIGO } from "./migrar";
export { caixaDe, reprojetarMarca } from "./reprojetar";
export { ML_JSON_SCHEMA } from "./esquemaJson";
