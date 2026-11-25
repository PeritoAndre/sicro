/**
 * Rótulos da tela da Reconstrução: a lista fechada do contrato-f0.md, (h). Texto de tela sai daqui (ou vem pronto
 * do Rust: nomes de entradas e saídas, mensagens de aviso, números). Nenhuma frase explicativa; estado por ícone.
 * Dono: abertura (rótulo novo só pelo orquestrador).
 */

import type { EstadoVirada, Nivel, SituacaoOrigem, TipoMedidaVideo, TipoObjetoCroqui, TipoProcedencia, Unidade } from "@domain/reconstrucao";

export const MODULO = "Reconstrução";

/** Pergunta (código do modelo) → título do grupo na lista e do cálculo. */
export const PERGUNTA: Record<string, string> = {
  velocidade: "Qual era a velocidade?",
};

/** Ordem dos grupos na lista. */
export const ORDEM_DAS_PERGUNTAS = ["velocidade"] as const;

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
};

/** Texto com a unidade, como `reconstrucao::formato::com_unidade`: "113,2 km/h", "85 %", "2,5°", "0,80". */
export function comUnidade(texto: string, unidade: Unidade): string {
  const s = UNIDADE[unidade];
  if (s === "") return texto;
  return s === "°" ? `${texto}°` : `${texto} ${s}`;
}
