/**
 * Reconstrução: espelha `src-tauri/src/models/reconstrucao.rs` (mesma ordem de campos; snake_case = fio do serde).
 * O `contratos-reconstrucao.py` confere os dois lados. Todo número de tela vem do Rust já formatado (`Numero.t`):
 * o front não refaz conta. Compatibilidade: só acrescentar campo (`campo?` aqui, `serde(default)` lá).
 */

/** Maior `esquema` que este programa lê. */
export const ESQUEMA = 1;
export const N_PADRAO = 200_000;
export const N_MIN = 1_000;
export const N_MAX = 1_000_000;
/** A semente cabe num número de JavaScript sem perda (2^53 − 1). */
export const SEMENTE_MAX = 9_007_199_254_740_991;
export const PONTOS_CROQUI_MAX = 2048;
export const CLASSES_HISTOGRAMA = 50;

// ----- Grandezas e unidades -----

export type Unidade = "m" | "m_s" | "km_h" | "m_s2" | "adim" | "pct" | "rad" | "grau" | "rampa_pct" | "s" | "kg";

export type Grandeza =
  | "comprimento"
  | "velocidade"
  | "aceleracao"
  | "coeficiente"
  | "fracao"
  | "angulo"
  | "inclinacao"
  | "tempo"
  | "massa";

// ----- Distribuição de uma entrada (valores na unidade da entrada) -----

/** `normal`: `min`/`max` = truncamento. `encadeada`: as amostras vêm do cálculo de origem. */
export type Distribuicao =
  | { tipo: "fixo"; valor: number }
  | { tipo: "uniforme"; min: number; max: number }
  | { tipo: "normal"; media: number; desvio: number; min?: number | null; max?: number | null }
  | { tipo: "triangular"; min: number; moda: number; max: number }
  | { tipo: "encadeada" };

// ----- Procedência -----

export type TipoProcedencia = "padrao" | "informado" | "biblioteca" | "croqui" | "video" | "calculo";

export type Procedencia =
  | { tipo: "padrao" }
  | ({ tipo: "informado" } & ProcInformado)
  | ({ tipo: "biblioteca" } & ProcBiblioteca)
  | ({ tipo: "croqui" } & ProcCroqui)
  | ({ tipo: "video" } & ProcVideo)
  | ({ tipo: "calculo" } & ProcCalculo);

/** `fonte` = texto do perito (pode ser vazio). */
export interface ProcInformado {
  fonte: string;
}

export interface ProcBiblioteca {
  versao: string;
  entrada: EntradaBiblioteca;
}

export type TipoObjetoCroqui = "cota" | "vestigio" | "linha";

/** Ponto em px de mundo da folha do croqui. */
export interface PontoPx {
  x: number;
  y: number;
}

/** Medida lida do croqui; o comprimento é calculado no Rust a partir de `pontos` e `px_por_m`. */
export interface ProcCroqui {
  croqui_id: string;
  croqui_titulo: string;
  objeto_id: string;
  objeto_rotulo: string;
  objeto_tipo: TipoObjetoCroqui;
  pontos: PontoPx[];
  px_por_m: number;
  carimbo: string;
  lido_em: string;
}

export type TipoMedidaVideo = "velocidade" | "distancia";

export type OrigemIntervalo = "monte_carlo" | "regressao";

export interface IntervaloVideo {
  min: number;
  max: number;
  origem: OrigemIntervalo;
}

/** `valor` em km/h (velocidade) ou m (distância), como gravado. */
export interface ProcVideo {
  medida: TipoMedidaVideo;
  id: string;
  media_hash: string;
  valor: number;
  intervalo: IntervaloVideo | null;
  criado_em: string;
  lido_em: string;
}

/** Saída de outro cálculo, com a cópia do que basta para reavaliá-lo. */
export interface ProcCalculo {
  calculo_id: string;
  titulo: string;
  saida: string;
  item?: number;
  revisao: number;
  modelo_id: string;
  modelo_versao: number;
  semente: number;
  entradas: EntradaVinculada[];
  lido_em: string;
}

/** `item` = posição no grupo repetível (0 fora de grupo). */
export interface EntradaVinculada {
  chave: string;
  item?: number;
  unidade: Unidade;
  distribuicao: Distribuicao;
  procedencia: Procedencia;
}

// ----- Biblioteca -----

export type Acesso = "aberto" | "pago";

export type NivelConferencia = "primaria_aberta" | "secundaria_aberta" | "nao_conferida";

export interface FonteBibliografica {
  autores: string;
  ano: number;
  titulo: string;
  veiculo: string;
  local: string;
  doi: string | null;
  url: string | null;
  acesso: Acesso;
}

export interface CondicaoBiblioteca {
  chave: string;
  valor: string;
}

export interface EntradaBiblioteca {
  id: string;
  grandeza: string;
  rotulo: string;
  condicao: CondicaoBiblioteca[];
  unidade: Unidade;
  distribuicao: Distribuicao;
  fonte: FonteBibliografica;
  conferencia: NivelConferencia;
  conferido_em: string;
  observacao: string;
  conjunto?: string | null;
}

export interface Biblioteca {
  versao: string;
  entradas: EntradaBiblioteca[];
}

// ----- Descrição de um modelo -----

/** Domínio válido em SI. */
export interface Dominio {
  min: number;
  max: number;
  min_aberto: boolean;
  max_aberto: boolean;
}

export interface ValorPadrao {
  unidade: Unidade;
  distribuicao: Distribuicao;
}

export type IncertezaEsperada = "sempre" | "fora_do_padrao" | "nunca";

/** `unidades`: aceitas, a primeira é a de exibição. `biblioteca` = grandeza da biblioteca que abastece a entrada. */
export interface DescricaoEntrada {
  chave: string;
  simbolo: string;
  rotulo: string;
  grandeza: Grandeza;
  unidades: Unidade[];
  dominio: Dominio;
  padrao: ValorPadrao | null;
  biblioteca: string | null;
  procedencias: TipoProcedencia[];
  incerteza_esperada: IncertezaEsperada;
  grupo?: string | null;
}

export interface DescricaoGrupo {
  chave: string;
  rotulo: string;
  min: number;
  max: number;
}

export type PapelSaida = "principal" | "intermediaria" | "minimo" | "maximo";

export interface DescricaoSaida {
  chave: string;
  simbolo: string;
  rotulo: string;
  grandeza: Grandeza;
  unidade: Unidade;
  papel: PapelSaida;
  frase: string;
  grupo?: string | null;
}

export type TipoConclusao = "valor_com_intervalo";

export interface DescricaoModelo {
  id: string;
  versao: number;
  pergunta: string;
  titulo: string;
  formula: string;
  formula_typst: string;
  entradas: DescricaoEntrada[];
  grupos: DescricaoGrupo[];
  saidas: DescricaoSaida[];
  referencias: FonteBibliografica[];
  conclusao: TipoConclusao;
}

// ----- Configuração -----

export type Operador = "maior" | "maior_igual" | "menor" | "menor_igual";

/** Condição sobre uma saída ("v > 60 km/h"). */
export interface Condicao {
  chave: string;
  saida: string;
  item?: number;
  operador: Operador;
  valor: number;
  unidade: Unidade;
}

export interface RefEntrada {
  chave: string;
  item?: number;
}

/** Na F0 a lista de correlações vem vazia. */
export interface Correlacao {
  a: RefEntrada;
  b: RefEntrada;
  r: number;
}

export interface ConfigCalculo {
  n: number;
  semente: number;
  condicoes?: Condicao[];
  correlacoes?: Correlacao[];
}

/** Na F0 a lista de cenários vem vazia. */
export interface Cenario {
  chave: string;
  rotulo: string;
  substituicoes: EntradaVinculada[];
}

// ----- Avisos e ciência -----

/** `erro` impede o cálculo; `pericial` pede "Ciente"; `aviso` informa; `ressalva` acompanha o resultado. */
export type Nivel = "erro" | "pericial" | "aviso" | "ressalva";

export interface Aviso {
  nivel: Nivel;
  codigo: string;
  mensagem: string;
  chave?: string | null;
  item?: number | null;
  n?: number | null;
}

export interface Ciencia {
  codigo: string;
  ciente_em: string;
}

// ----- Resultado -----

/** Valor na unidade de exibição e o texto pt-BR já arredondado. */
export interface Numero {
  v: number;
  t: string;
}

export type OrigemIncerteza = "nenhuma" | "da_fonte" | "informada";

export interface EntradaResumo {
  chave: string;
  item?: number;
  unidade: Unidade;
  central: Numero;
  faixa: string;
  incerteza: OrigemIncerteza;
  incerteza_padrao: Numero;
}

export interface Percentis {
  p2_5: Numero;
  p5: Numero;
  p25: Numero;
  p50: Numero;
  p75: Numero;
  p95: Numero;
  p97_5: Numero;
}

/** Classes de largura igual em [`min`, `max`], na unidade de exibição da saída. */
export interface Histograma {
  min: number;
  max: number;
  contagens: number[];
}

/** `central` = o modelo no valor central das entradas; o resto vem do Monte Carlo. */
export interface ResultadoSaida {
  chave: string;
  item?: number;
  unidade: Unidade;
  central: Numero;
  media: Numero;
  desvio: Numero;
  minimo: Numero;
  maximo: Numero;
  percentis: Percentis;
  histograma: Histograma | null;
}

export interface ResultadoCondicao {
  chave: string;
  favoraveis: number;
  validas: number;
  p: number;
  erro_padrao: number;
  texto: string;
}

export interface ResumoGum {
  incerteza_combinada: Numero;
  intervalo_min: Numero;
  intervalo_max: Numero;
}

export interface LinhaBalanco {
  chave: string;
  item?: number;
  incerteza_padrao: Numero;
  sensibilidade: number | null;
  contribuicao: Numero;
  fracao: number;
  fracao_texto: string;
}

export type EstadoVirada = "na_faixa" | "fora_da_faixa" | "nao_vira";

export interface PontoDeVirada {
  condicao: string;
  chave: string;
  item?: number;
  unidade: Unidade;
  estado: EstadoVirada;
  valor: Numero | null;
}

export interface PassoMemoria {
  simbolo: string;
  descricao: string;
  expressao: string;
  substituido: string;
  resultado: string;
  typst: string;
}

export interface ContagemFalha {
  codigo: string;
  n: number;
}

/** `chave` "base" = o cálculo como está. */
export interface ResultadoCenario {
  chave: string;
  saidas: ResultadoSaida[];
  probabilidades: ResultadoCondicao[];
  gum: ResumoGum;
  balanco: LinhaBalanco[];
  viradas: PontoDeVirada[];
}

/** `cenarios[0]` é sempre o "base". */
export interface ResultadoCalculo {
  n: number;
  validas: number;
  falhas: ContagemFalha[];
  entradas: EntradaResumo[];
  cenarios: ResultadoCenario[];
  memoria: PassoMemoria[];
  avisos: Aviso[];
  conclusao: string;
}

// ----- Documento -----

export type EstadoCalculo = "incompleto" | "calculado" | "invalido";

export interface Versoes {
  sicro: string;
  motor: number;
  biblioteca: string;
}

export interface AutorCalculo {
  nome: string;
  matricula: string;
  cargo: string;
}

export interface CalculoDoc {
  esquema: number;
  id: string;
  occurrence_id: string;
  revisao: number;
  titulo: string;
  modelo_id: string;
  modelo_versao: number;
  entradas: EntradaVinculada[];
  cenarios?: Cenario[];
  config: ConfigCalculo;
  ciencias?: Ciencia[];
  estado: EstadoCalculo;
  resultado: ResultadoCalculo | null;
  problemas?: Aviso[];
  versoes: Versoes;
  autor: AutorCalculo;
  criado_em: string;
  atualizado_em: string;
}

// ----- Comandos -----

/** `legivel` falso = gravado por versão mais nova. `pendentes` = avisos periciais sem ciência. */
export interface ResumoCalculo {
  id: string;
  titulo: string;
  modelo_id: string;
  modelo_versao: number;
  pergunta: string;
  estado: EstadoCalculo;
  destaque: string | null;
  pendentes: number;
  esquema: number;
  legivel: boolean;
  atualizado_em: string;
}

export type SituacaoOrigem = "atual" | "desatualizada" | "ausente";

export interface EstadoOrigem {
  chave: string;
  item?: number;
  situacao: SituacaoOrigem;
}

export interface CalculoAberto {
  doc: CalculoDoc;
  origens: EstadoOrigem[];
}

export interface PedidoCriar {
  modelo_id: string;
  titulo: string;
}

export interface PedidoSalvar {
  id: string;
  revisao: number;
  titulo: string;
  entradas: EntradaVinculada[];
  cenarios?: Cenario[];
  config: ConfigCalculo;
  ciencias?: Ciencia[];
}

/** Geometria que o leitor do croqui manda; título e carimbo o Rust lê do banco. */
export interface LeituraCroqui {
  croqui_id: string;
  objeto_id: string;
  objeto_rotulo: string;
  objeto_tipo: TipoObjetoCroqui;
  pontos: PontoPx[];
  px_por_m: number;
}

export interface LeituraVideo {
  id: string;
}

export interface LeituraCalculo {
  id: string;
  saida: string;
  item?: number;
}

export interface LeituraBiblioteca {
  id: string;
}

export type PedidoLeitura =
  | ({ tipo: "croqui" } & LeituraCroqui)
  | ({ tipo: "video_velocidade" } & LeituraVideo)
  | ({ tipo: "video_distancia" } & LeituraVideo)
  | ({ tipo: "calculo" } & LeituraCalculo)
  | ({ tipo: "biblioteca" } & LeituraBiblioteca);

/** Medida lida, pronta para virar `EntradaVinculada` (a tela acrescenta `chave` e `item`). */
export interface EntradaLida {
  unidade: Unidade;
  distribuicao: Distribuicao;
  procedencia: Procedencia;
}

export interface MedidaVideo {
  medida: TipoMedidaVideo;
  id: string;
  media_hash: string;
  rotulo: string;
  resumo: string;
  tem_intervalo: boolean;
  criado_em: string;
}

export interface SaidaDeCalculo {
  calculo_id: string;
  titulo: string;
  saida: string;
  item?: number;
  rotulo: string;
  grandeza: Grandeza;
  resumo: string;
}

export interface MedidasDisponiveis {
  video: MedidaVideo[];
  calculos: SaidaDeCalculo[];
}

export interface Diferenca {
  campo: string;
  gravado: string;
  refeito: string;
}

export type Comparacao =
  | { tipo: "igual" }
  | { tipo: "diferente"; diferencas: Diferenca[] }
  | { tipo: "nao_comparavel"; motivo: string };

/** PDF gravado em `Exportações/Reconstrução/` (`relativo` à raiz do caso). */
export interface RelatorioGerado {
  relativo: string;
  sha256: string;
  paginas: number;
  avisos: string[];
}
