/**
 * Rótulos da tela da Reconstrução: a lista fechada do contrato-f0.md, (h). Texto de tela sai daqui (ou vem pronto
 * do Rust: nomes de entradas e saídas, mensagens de aviso, números). Nenhuma frase explicativa; estado por ícone.
 * Dono: abertura (rótulo novo só pelo orquestrador).
 */

import type { EstadoVirada, MedidaCroqui, Nivel, Operador, SituacaoOrigem, TipoMedidaVideo, TipoObjetoCroqui, TipoProcedencia, Unidade } from "@domain/reconstrucao";

export const MODULO = "Reconstrução";

/** Pergunta (código do modelo) → título do grupo na lista e do cálculo. */
export const PERGUNTA: Record<string, string> = {
  velocidade: "Qual era a velocidade?",
  evitavel: "Seria evitável no limite da via?",
  /** F5: a energia de deformação e o ΔV (não respondem "Qual era a velocidade?"). */
  severidade: "Qual foi a severidade do impacto?",
};

/** Ordem dos grupos na lista. */
export const ORDEM_DAS_PERGUNTAS = ["velocidade", "evitavel", "severidade"] as const;

export const LISTA = {
  novo: "Novo cálculo",
  renomear: "Renomear",
  duplicar: "Duplicar",
  excluir: "Excluir",
  excluirTitulo: "Excluir cálculo?",
  cancelar: "Cancelar",
  /** Nome acessível do ícone de estado de cada linha. */
  estado: {
    calculado: "Calculado",
    incompleto: "Incompleto",
    invalido: "Inválido",
    pendente: "Aviso pericial sem ciência",
    ilegivel: "Gravado por versão mais nova",
  },
} as const;

export const ENTRA = {
  titulo: "O que entra",
  escolher: "Escolher",
  lerDeNovo: "Ler de novo",
  aplicar: "Aplicar",
  cancelar: "Cancelar",
  voltarAoPadrao: "Voltar ao padrão",
  fixo: "fixo",
  /** Abas do editor da entrada. */
  origem: {
    croqui: "Croqui",
    video: "Vídeo",
    biblioteca: "Biblioteca",
    calculo: "Outro cálculo",
    informado: "Informar",
    padrao: "Padrão",
  } satisfies Record<TipoProcedencia, string>,
  /** Formas de informar a incerteza. */
  distribuicao: {
    fixo: "Fixo",
    uniforme: "Faixa",
    normal: "±",
    triangular: "Mais provável",
  },
  campo: {
    valor: "Valor",
    min: "Mínimo",
    max: "Máximo",
    moda: "Mais provável",
    desvio: "Incerteza-padrão",
    unidade: "Unidade",
    fonte: "Fonte",
  },
  /** Marca de 4 rodas lida do croqui: as duas medidas e o campo do entre-eixos. */
  medidaCroqui: {
    tracado: "Traçado",
    descontado: "Descontado o entre-eixos",
    /** F4: a medida que a entrada "Corda"/"Flecha" da guinada lê do vestígio (rótulo da linha da lista). */
    corda: "Corda",
    flecha: "Flecha",
  } satisfies Record<MedidaCroqui["tipo"], string>,
  entreEixos: "Entre-eixos",
} as const;

/** F1: grupo de trechos em "O que entra" (o título de cada trecho e o nome do tipo vêm do modelo: "Trecho 2",
 *  "Arrasto"). */
export const TRECHOS = {
  acrescentar: "Acrescentar trecho",
  tirar: "Tirar trecho",
  tirarTitulo: "Tirar trecho?",
  tirarConfirma: "Tirar",
  subir: "Subir",
  descer: "Descer",
  tipo: "Tipo do trecho",
  trocarTitulo: "Trocar o tipo do trecho?",
  trocarConfirma: "Trocar",
  cancelar: "Cancelar",
} as const;

/** F4: grupo de estações da guinada em "O que entra" (o `BlocoGrupo` escolhe pelo grupo; o título "Estação k" vem
 *  do modelo). Mesmas ações dos trechos, sem tipo. */
export const ESTACOES = {
  /** Crítica F4: junto do cabeçalho da estação 1 ("Estação 1 · início da marca"), na tela e no PDF. */
  inicio: "início da marca",
  acrescentar: "Acrescentar estação",
  tirar: "Tirar estação",
  tirarTitulo: "Tirar estação?",
  tirarConfirma: "Tirar",
  subir: "Subir",
  descer: "Descer",
  cancelar: "Cancelar",
} as const;

/** F5: grupo de estações do perfil de esmagamento (`estacao_dano`): as ações das estações, sem "início da marca". */
export const ESTACOES_DANO = {
  acrescentar: "Acrescentar estação",
  tirar: "Tirar estação",
  tirarTitulo: "Tirar estação?",
  tirarConfirma: "Tirar",
  subir: "Subir",
  descer: "Descer",
  cancelar: "Cancelar",
} as const;

/** F5: o par A/B da biblioteca (uma escolha preenche os dois; trocar um à mão desfaz o par, à vista). */
export const RIGIDEZ = {
  par: "Par A/B da biblioteca",
  parDesfeito: "Par A/B desfeito",
} as const;

/** F4: o lado da superelevação junto do campo (ícone com nome; o texto curto é o estado do sinal informado). */
export const GUINADA = {
  paraDentro: "Caída para dentro da curva",
  paraFora: "Caída para fora da curva",
  dentro: "para dentro",
  fora: "para fora",
} as const;

/** Chip de procedência de cada entrada. */
export const PROCEDENCIA: Record<TipoProcedencia, string> = {
  padrao: "padrão",
  informado: "informado",
  biblioteca: "biblioteca",
  croqui: "croqui",
  video: "vídeo",
  calculo: "outro cálculo",
};

export const OBJETO_CROQUI: Record<TipoObjetoCroqui, string> = {
  cota: "Cota",
  vestigio: "Vestígio",
  linha: "Linha",
};

export const MEDIDA_VIDEO: Record<TipoMedidaVideo, string> = {
  velocidade: "Velocidade",
  distancia: "Distância",
};

/** Nome acessível do ícone de estado da origem. */
export const ORIGEM: Record<SituacaoOrigem, string> = {
  atual: "Origem conferida",
  desatualizada: "Origem alterada",
  ausente: "Origem não encontrada",
};

export const SAI = {
  titulo: "O que sai",
  intervalo: "Intervalo de abrangência de 95 %",
  incerteza: "Incerteza-padrão",
  limite: "Limite",
  acimaDoLimite: "Acima do limite",
  oQueMaisPesa: "O que mais pesa",
  pontoDeVirada: "Ponto de virada",
  viraEm: "vira em",
  naoVira: "não vira",
  avisos: "Avisos",
  ciente: "Ciente",
  iteracoes: "Iterações",
  semente: "Semente",
  falhas: "Fora do domínio",
  /** Marcas do histograma. */
  percentis: { p2_5: "2,5 %", p50: "50 %", p97_5: "97,5 %" },
} as const;

export const ACOES = {
  relatorio: "Relatório (PDF)",
  copiar: "Copiar conclusão",
  memoria: "Memória de cálculo",
  refazer: "Refazer",
  fechar: "Fechar",
  /** Resultado do Refazer. */
  igual: "Igual",
  diferente: "Diferente",
  naoComparavel: "Não comparável",
  /** Avisos de retorno (toast). */
  copiado: "Conclusão copiada",
  /** F1 (D9): a cópia falhou. */
  naoCopiado: "Conclusão não copiada",
  relatorioGerado: "Relatório gerado",
  abrirPasta: "Abrir pasta",
} as const;

/** Nome acessível do ícone de cada nível de aviso. */
export const NIVEL: Record<Nivel, string> = {
  erro: "Erro",
  pericial: "Aviso pericial",
  aviso: "Aviso",
  ressalva: "Ressalva",
};

export const VIRADA: Record<EstadoVirada, string> = {
  na_faixa: "Vira dentro da faixa",
  fora_da_faixa: "Vira fora da faixa",
  nao_vira: "Não vira",
};

/** F2: "O que sai" da evitabilidade (a pergunta, as saídas e as entradas vêm do modelo). `para`/`naoPara`/
 *  `inconclusivo` = nome acessível do ícone da resposta (`ladoDaResposta`, contrato-f2, (h)): nunca "inevitável", a
 *  conta só examina a parada. `acima`/`abaixo` = lado do ponto de virada. */
export const EVITABILIDADE = {
  probabilidade: "Parada antes do impacto",
  para: "Pararia antes do impacto",
  naoPara: "Não pararia antes do impacto",
  inconclusivo: "Inconclusivo",
  distancias: "DR × DNE",
  viraAcima: "vira acima de",
  viraAbaixo: "vira abaixo de",
} as const;

/** F3: "O que sai" do momentum em 2D (contrato-f3, (j)). As velocidades, o ΔV, a PDOF e a energia têm o rótulo da
 *  saída (do modelo); "Veículo 1"/"Veículo 2" vêm do grupo. `dv` e `pdof` = cabeçalhos curtos da tabela por veículo. */
export const MOMENTUM = {
  porVeiculo: "Por veículo",
  dv: "ΔV",
  pdof: "PDOF",
  /** Título da figura de direções (crítica F3): só os ângulos informados, setas sem escala. */
  direcoes: "Direções",
  /** T8 (revisão; fecho F3): nome do ícone do sentido positivo nos campos de ângulo. */
  antiHorario: "Anti-horário",
  /** T8 (revisão; fecho F3): a referência das direções, no cabeçalho do Veículo 1. */
  referencia: "0°",
} as const;

/** F2 (pendência O2 da F1): o rótulo da probabilidade do "Limite" por operador da condição gravada. */
export const LIMITE_OPERADOR: Record<Operador, string> = {
  maior: "Acima do limite",
  maior_igual: "No limite ou acima",
  menor: "Abaixo do limite",
  menor_igual: "No limite ou abaixo",
};

/**
 * Texto de tela de cada código de erro e de aviso: o mesmo de `reconstrucao::avisos::CATALOGO` (o conferidor
 * compara). Os avisos do resultado já chegam com a `mensagem`; este mapa serve ao erro de comando (`codigoDoErro`).
 */
export const MENSAGEM: Record<string, string> = {
  nao_implementado: "Ainda não disponível",
  nao_suportado: "Recurso não suportado nesta versão",
  esquema: "Cálculo gravado por versão mais nova do SICRO",
  revisao: "Cálculo alterado em outra janela",
  calculo_ausente: "Cálculo não encontrado",
  modelo_desconhecido: "Modelo desconhecido",
  falta_entrada: "Falta entrada",
  entrada_desconhecida: "Entrada que o modelo não tem",
  entrada_invalida: "Entrada inválida",
  unidade_invalida: "Unidade não aceita",
  procedencia_invalida: "Procedência não aceita",
  valor_alterado: "Valor difere do que foi lido",
  centro_fora_do_dominio: "Valor fora do domínio do modelo",
  config_invalida: "Configuração inválida",
  encadeamento: "Encadeamento de cálculos além do limite",
  semente_repetida: "Cálculo de origem com a mesma semente",
  amostras_insuficientes: "Iterações válidas insuficientes",
  memoria: "Simulação acima do teto de memória",
  origem_invalida: "Medida de origem inválida",
  sem_resultado: "Cálculo sem resultado",
  ciencia: "Há aviso pericial sem ciência",
  perito_ausente: "Caso sem perito",
  motor: "Motor de outra versão",
  sem_incerteza: "Entrada sem incerteza",
  sem_fonte: "Entrada informada sem fonte",
  nao_conferida: "Coeficiente não conferido na fonte",
  marca_sem_desconto: "Marca de 4 rodas sem desconto do entre-eixos",
  grandeza_repetida: "Mesma grandeza com incerteza no cálculo de origem",
  video_assimetrica: "Intervalo do vídeo assimétrico em torno do valor",
  simulacoes_fora_do_dominio: "Iterações fora do domínio do modelo",
  origem_desatualizada: "Origem alterada depois da leitura",
  origem_ausente: "Origem não encontrada",
  fora_da_biblioteca: "Valor fora das faixas da biblioteca",
  marca_curta: "Marca curta",
  gum_diverge: "Monte Carlo e propagação analítica divergem",
  poucas_iteracoes: "Iterações abaixo do recomendado",
  arrasto_curto: "Trecho de arrasto curto",
  entradas_independentes: "Entradas tratadas como independentes",
  energia_antes_da_marca: "Energia dissipada antes da marca visível não contabilizada",
  repouso_no_fim_da_marca: "Velocidade nula admitida no fim da marca",
  eta_sem_referencia: "Eficiência de frenagem sem referência no modelo",
  entre_eixos_padrao: "Entre-eixos no valor padrão",
  video_normal_aproximada: "Medida do vídeo aproximada por distribuição normal",
  video_com_ressalvas: "Medida do vídeo com ressalvas próprias",
  repouso_no_fim_dos_trechos: "Velocidade nula admitida no fim do último trecho",
  coeficiente_comum: "Mesmo coeficiente em mais de um trecho",
  percepcao_no_mesmo_ponto: "Percepção no mesmo ponto na velocidade regulamentar",
  so_parada_antes_do_impacto: "Só a parada antes do ponto de impacto",
  aproximacao_quase_colinear: "Direções de aproximação quase alinhadas",
  energia_cresce: "Energia cinética maior depois do impacto",
  mesma_grandeza_nas_origens: "Mesma grandeza com incerteza em duas origens",
  saida_do_veiculo_um_maior: "Veículo 1 sai mais rápido que o veículo 2",
  momentum_sem_forcas_externas: "Forças externas desprezadas no impacto",
  velocidade_no_impacto: "Velocidades no instante do impacto",
  pdof_pela_aproximacao: "PDOF medida pela direção de aproximação",
  intervalos_dependentes: "Intervalos dependentes entre si",
  saida_no_sentido_do_veiculo_um: "Saídas no sentido de marcha do veículo 1",
  flecha_pequena: "Flecha pequena para a medida",
  raios_nao_decrescem: "Raios não decrescem ao longo da marca",
  corda_curta: "Corda curta",
  premissas_da_guinada: "Premissas do método da guinada",
  raio_da_marca: "Raio da marca tomado como o do centro de massa",
  atrito_transversal: "Atrito na direção transversal",
  uma_estacao: "Uma estação só",
  curva_sem_tombamento: "Curva pelo atrito, sem tombamento",
  rigidez_sem_incerteza: "Rigidez sem incerteza",
  massa_difere_da_origem: "Massa diferente da do cálculo de energia",
  perfil_fora_do_protocolo: "Perfil fora de 2, 4 ou 6 estações",
  premissas_da_energia: "Premissas do método da energia de deformação",
  ebs_nao_e_velocidade: "EBS não é velocidade de tráfego nem de impacto",
  rigidez_da_frota: "Coeficientes de veículos americanos de 1970 a 1984",
  rigidez_do_ensaio: "Rigidez de um ensaio de barreira",
  forca_obliqua: "Energia corrigida pela força oblíqua",
  restituicao_ignorada: "Restituição não modelada",
  colisao_central: "Colisão central, sem massa efetiva",
  dv_nao_e_velocidade: "ΔV não é velocidade de tráfego nem de impacto",
  exatidao_do_metodo: "Exatidão do método em colisões encenadas",
};

/** Texto do código; fora do catálogo, o próprio código. */
export const mensagemDe = (codigo: string): string => MENSAGEM[codigo] ?? codigo;

/** Casas decimais de um valor medido sem incerteza, por unidade. O mesmo de `reconstrucao::grandeza::casas`. */
export const CASAS: Record<Unidade, number> = {
  m: 2,
  m_s: 2,
  km_h: 1,
  m_s2: 2,
  adim: 3,
  pct: 1,
  rad: 4,
  grau: 2,
  rampa_pct: 1,
  s: 2,
  kg: 0,
  cm: 1,
  kn_m: 2,
  lb_in: 1,
  n_m: 0,
  kn_m2: 1,
  lb_in2: 1,
  n_m2: 0,
  kj: 2,
  j: 0,
};

/** Símbolo da unidade ("" = adimensional). O mesmo de `reconstrucao::grandeza::simbolo`. */
export const UNIDADE: Record<Unidade, string> = {
  m: "m",
  m_s: "m/s",
  km_h: "km/h",
  m_s2: "m/s²",
  adim: "",
  pct: "%",
  rad: "rad",
  grau: "°",
  rampa_pct: "%",
  s: "s",
  kg: "kg",
  cm: "cm",
  kn_m: "kN/m",
  lb_in: "lb/in",
  n_m: "N/m",
  kn_m2: "kN/m²",
  lb_in2: "lb/in²",
  n_m2: "N/m²",
  kj: "kJ",
  j: "J",
};

/** Texto com a unidade, como `reconstrucao::formato::com_unidade`: "113,2 km/h", "85 %", "2,5°", "0,80". */
export function comUnidade(texto: string, unidade: Unidade): string {
  const s = UNIDADE[unidade];
  if (s === "") return texto;
  return s === "°" ? `${texto}°` : `${texto} ${s}`;
}
