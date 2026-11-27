/**
 * Reconstrução: espelha `src-tauri/src/models/reconstrucao.rs` (mesma ordem de campos; snake_case = fio do serde).
 * O `contratos-reconstrucao.py` confere os dois lados. Todo número de tela vem do Rust já formatado (`Numero.t`):
 * o front não refaz conta. Compatibilidade: só acrescentar campo (`campo?` aqui, `serde(default)` lá).
 */

/** Maior `esquema` que este programa lê. F4: 2 = documento com medida de croqui `corda` ou `flecha`. F5: 3 = documento
 * de modelo da energia de deformação ou com unidade de rigidez ou de energia. */
export const ESQUEMA = 3;
export const N_PADRAO = 200_000;
export const N_MIN = 1_000;
export const N_MAX = 1_000_000;
/** A semente cabe num número de JavaScript sem perda (2^53 − 1). */
export const SEMENTE_MAX = 9_007_199_254_740_991;
export const PONTOS_CROQUI_MAX = 2048;
export const CLASSES_HISTOGRAMA = 50;
/** Entre-eixos padrão do desconto de uma marca de 4 rodas (m): o `ENTRE_EIXOS_M` do Croqui. */
export const ENTRE_EIXOS_PADRAO_M = 2.6;

// ----- Grandezas e unidades -----

/** F4 (crítica): `cm` = a flecha da guinada em centímetros (documento com `cm` grava esquema 2). */
/** F5: rigidez A (`kn_m`, `lb_in`, `n_m`), rigidez B (`kn_m2`, `lb_in2`, `n_m2`) e energia (`kj`, `j`). */
export type Unidade =
  | "m"
  | "m_s"
  | "km_h"
  | "m_s2"
  | "adim"
  | "pct"
  | "rad"
  | "grau"
  | "rampa_pct"
  | "s"
  | "kg"
  | "cm"
  | "kn_m"
  | "lb_in"
  | "n_m"
  | "kn_m2"
  | "lb_in2"
  | "n_m2"
  | "kj"
  | "j";

export type Grandeza =
  | "comprimento"
  | "velocidade"
  | "aceleracao"
  | "coeficiente"
  | "fracao"
  | "angulo"
  | "inclinacao"
  | "tempo"
  | "massa"
  | "rigidez_a"
  | "rigidez_b"
  | "energia";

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

/** `fonte` = texto do perito; vazio dá o aviso pericial `sem_fonte`. */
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

/** Traçado inteiro, ou traçado menos o entre-eixos (marca de 4 rodas). `padrao` = entre-eixos padrão do programa.
 *  F4: `corda` (reta entre as pontas) e `flecha` (ordenada média) de um vestígio sem marcas. */
export type MedidaCroqui = { tipo: "tracado" } | { tipo: "descontado"; entre_eixos_m: number; padrao: boolean } | { tipo: "corda" } | { tipo: "flecha" };

/**
 * Medida lida do croqui. `tracado_m` e a distância que vale são calculados no Rust a partir de `pontos`,
 * `px_por_m` e `medida`. `marcas` = marcas de frenagem do vestígio (1, 2 ou 4; nulo nos demais).
 */
export interface ProcCroqui {
  croqui_id: string;
  croqui_titulo: string;
  objeto_id: string;
  objeto_rotulo: string;
  objeto_tipo: TipoObjetoCroqui;
  pontos: PontoPx[];
  px_por_m: number;
  marcas: number | null;
  medida: MedidaCroqui;
  tracado_m: number;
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

/** `valor` em km/h (velocidade) ou m (distância), como gravado. `ressalvas` = as ressalvas técnicas da medida. */
export interface ProcVideo {
  medida: TipoMedidaVideo;
  id: string;
  media_hash: string;
  valor: number;
  intervalo: IntervaloVideo | null;
  ressalvas: string[];
  criado_em: string;
  lido_em: string;
}

/** Saída de outro cálculo, com a cópia do que basta para reavaliá-lo e do que o relatório mostra dele. */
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
  resumo: EntradaResumo[];
  avisos?: Aviso[];
  ciencias?: Ciencia[];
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
  acessado_em: string | null;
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

/** F1: valor de uma entrada da biblioteca pronto para a lista ("0,8 – 1,2", "0,45 · u = 0,09"). */
export interface ResumoBiblioteca {
  id: string;
  texto: string;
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

/**
 * `unidades`: aceitas, a primeira é a de exibição. `biblioteca` = grandezas da biblioteca que abastecem a entrada.
 * `premissa` = oração que entra na conclusão quando a entrada fica no padrão.
 */
export interface DescricaoEntrada {
  chave: string;
  simbolo: string;
  rotulo: string;
  grandeza: Grandeza;
  unidades: Unidade[];
  dominio: Dominio;
  padrao: ValorPadrao | null;
  biblioteca: string[];
  procedencias: TipoProcedencia[];
  incerteza_esperada: IncertezaEsperada;
  premissa: string | null;
  grupo?: string | null;
}

export interface DescricaoGrupo {
  chave: string;
  rotulo: string;
  min: number;
  max: number;
  /** F1: tipos de item ("Frenagem", "Arrasto"); vazio = todo item tem todas as entradas do grupo. */
  tipos?: TipoDeItem[];
}

/** Tipo de item de um grupo: as entradas do grupo que o item desse tipo tem. O tipo de um item é o primeiro cujas
 *  entradas com padrão estão todas no documento com aquele item; nenhum casa → o primeiro (`documento.tipoDoItem`). */
export interface TipoDeItem {
  chave: string;
  rotulo: string;
  entradas: string[];
}

export type PapelSaida = "principal" | "intermediaria";

/** A estimativa da grandeza, ou um piso ou teto dela. */
export type NaturezaSaida = "estimativa" | "minimo" | "maximo";

export interface DescricaoSaida {
  chave: string;
  simbolo: string;
  rotulo: string;
  grandeza: Grandeza;
  unidade: Unidade;
  papel: PapelSaida;
  natureza: NaturezaSaida;
  frase: string;
  grupo?: string | null;
}

/** `evitabilidade` (F2): probabilidade de a margem (saída principal) ser ≥ 0; a condição não fica no documento.
 * `momentum` (F3): a frase com as duas saídas principais (a velocidade de cada veículo no impacto). */
export type TipoConclusao = "valor_com_intervalo" | "evitabilidade" | "momentum" | "delta_v";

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

/** `origem` = título do cálculo de origem de onde o aviso veio (não pede ciência de novo). */
export interface Aviso {
  nivel: Nivel;
  codigo: string;
  mensagem: string;
  chave?: string | null;
  item?: number | null;
  n?: number | null;
  origem?: string | null;
}

/** Vale para o aviso de mesmo `codigo`, `chave` e `item`, enquanto a contagem dele não passar de `n`. */
export interface Ciencia {
  codigo: string;
  chave?: string | null;
  item?: number | null;
  n?: number | null;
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

/** `erro_padrao` em fração, como `p`; `erro_padrao_texto` pronto ("0,11 %"; "—" com nenhuma ou todas favoráveis). */
export interface ResultadoCondicao {
  chave: string;
  favoraveis: number;
  validas: number;
  p: number;
  erro_padrao: number;
  texto: string;
  erro_padrao_texto: string;
}

export interface ResumoGum {
  incerteza_combinada: Numero;
  intervalo_min: Numero;
  intervalo_max: Numero;
}

/** `sensibilidade_texto` com a unidade ("79,7 km/h", "1,04 km/h por m"). */
export interface LinhaBalanco {
  chave: string;
  item?: number;
  incerteza_padrao: Numero;
  sensibilidade: number | null;
  sensibilidade_texto: string | null;
  contribuicao: Numero;
  fracao: number;
  fracao_texto: string;
}

/**
 * `central` = o modelo no valor central das entradas; o resto vem do Monte Carlo. `histograma`, `gum` e `balanco`
 * só nas saídas de papel `principal`.
 */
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
  gum: ResumoGum | null;
  balanco: LinhaBalanco[];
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

/** `chave` "base" = o cálculo como está. Cada cenário tem as suas entradas, válidas, falhas e memória. */
export interface ResultadoCenario {
  chave: string;
  validas: number;
  falhas: ContagemFalha[];
  entradas: EntradaResumo[];
  saidas: ResultadoSaida[];
  probabilidades: ResultadoCondicao[];
  viradas: PontoDeVirada[];
  memoria: PassoMemoria[];
  /** Total de iterações fora do domínio, já formatado pelo Rust. */
  falhas_texto?: string;
}

/** `cenarios[0]` é sempre o "base". */
export interface ResultadoCalculo {
  n: number;
  cenarios: ResultadoCenario[];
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
  /** O valor lido da cópia (croqui, vídeo) já formatado pelo Rust; vazio no outro cálculo. */
  valor_texto?: string;
}

/** `avisos` = avisos de estado (origem alterada ou ausente, valor fora das faixas da biblioteca): não se gravam. */
export interface CalculoAberto {
  doc: CalculoDoc;
  origens: EstadoOrigem[];
  avisos: Aviso[];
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

/** Geometria que o leitor do croqui manda (`pontos` = sempre o traçado inteiro) e a escolha da medida. */
export interface LeituraCroqui {
  croqui_id: string;
  objeto_id: string;
  objeto_rotulo: string;
  objeto_tipo: TipoObjetoCroqui;
  pontos: PontoPx[];
  px_por_m: number;
  marcas: number | null;
  medida: MedidaCroqui;
}

export interface LeituraVideo {
  id: string;
}

export interface LeituraCalculo {
  id: string;
  saida: string;
  item?: number;
  /** O cálculo que lê e a entrada que recebe a leitura (teto de entradas contado como na validação). */
  leitor?: string | null;
  para?: RefEntrada | null;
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
  /** O valor lido já formatado pelo Rust (vazio sem um valor só). */
  valor_texto?: string;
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

/** PDF gravado em `Exportações/Reconstrução/` (`relativo` à raiz do caso, sempre com "/"). */
export interface RelatorioGerado {
  relativo: string;
  sha256: string;
  paginas: number;
  avisos: string[];
}
