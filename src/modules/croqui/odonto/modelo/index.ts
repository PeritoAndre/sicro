/**
 * Modelo do croqui de Odontologia Legal. Funções puras: recebem o documento e devolvem um novo,
 * sem tocar no original. São as mesmas que o conector MCP do LUPA vai expor para a IA:
 *
 * - `marcarDente(doc, fdi, estado, { material })`: estado geral do dente (FDI 11–48 ou 51–85).
 *   Estados: "higido" | "ausente_am" | "ausente_pm" | "nao_irrompido" | "sem_informacao" | "coroa" |
 *   "pontico" | "implante" | "endodontia" | "fratura" | "protese_removivel". Material (coroa e pôntico):
 *   "ouro" | "metaloceramica" | "ceramica" | "metalica" | "resina" | "outro".
 *   Compatíveis convivem (coroa + endodontia); incompatíveis saem (ausente apaga o resto).
 * - `marcarFace(doc, fdi, face, marca)`: face "O" | "M" | "D" | "V" | "L"; marca
 *   { tipo: "restauracao", material: "amalgama" | "resina" | "ionomero" | "ouro" | "outro" } |
 *   { tipo: "carie" } | { tipo: "sem_carie" } | { tipo: "sem_restauracao" } | { tipo: "higida" }.
 * - `descreverOdontograma(doc, { comFicha })`: texto para o laudo.
 * - `resumoParaFicha(doc)`: campos da ficha clínica odontolegal (ausências dentárias, dentição mista,
 *   elementos de interesse com dente e descrição curta).
 * - `ODONTO_JSON_SCHEMA`: esquema do documento.
 *
 * Dente inválido, face ou material desconhecido lançam `Error` com mensagem em português.
 */

export * from "./fdi";
export * from "./schema";
export {
  aceitaFaces,
  alternarDeciduo,
  alternarDente,
  alternarFace,
  anotarDente,
  colocarNaBoca,
  compativeis,
  definirMaterialProtese,
  desmarcarDente,
  marcarDente,
  marcarFace,
  temDeciduo,
  trocarDenticao,
  vizinhoNaTela,
  type MarcaFace,
} from "./marcar";
export {
  contarAchados,
  descreverDente,
  descreverOdontograma,
  listar,
  NOME_MATERIAL_PROTESE,
  NOME_MATERIAL_RESTAURACAO,
  resumoParaFicha,
  textoDaFicha,
  type ElementoDeInteresse,
  type ResumoParaFicha,
} from "./texto";
export { ODONTO_JSON_SCHEMA } from "./esquemaJson";
