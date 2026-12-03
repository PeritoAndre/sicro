/**
 * Modelo do croqui de Medicina Veterinária. Funções puras (o LUPA tem o porte em Rust para o conector MCP):
 *
 * - `marcar(doc, { vista, regiao, tipo, outro?, x?, y?, obs?, medida? })`: achado na região (sem x/y, no centro dela).
 * - `apagarMarca`, `editarMarca`, `moverMarca`, `limparMarcas`: pelo número da marca (1…).
 * - `definirEcc(doc, valor | null)`, `definirPpbea(doc, grupo, nivel | null)`, `definirAgressao`.
 * - `grauPpbea(doc)`: regra de Hammerschmidt & Molento; `descreverVeterinario(doc)`: texto do laudo.
 */

export * from "./catalogo";
export * from "./schema";
export * from "./marcar";
export * from "./texto";
export { VET_JSON_SCHEMA } from "./esquemaJson";
