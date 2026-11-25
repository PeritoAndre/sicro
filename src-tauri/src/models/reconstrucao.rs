//! Reconstrução: tudo que cruza a fronteira Tauri ou vai para o banco. Espelho em `src/types/reconstrucao.ts`
//! (mesma ordem de campos; `contratos-reconstrucao.py` confere). Contrato: `contrato-f0.md`, (b).
//! Compatibilidade: só acrescentar campo, com `#[serde(default)]`; variante nova de enum ou campo que muda a conta
//! sobe o `esquema` do documento que a usa.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// Maior `esquema` que este programa lê. Documento com esquema maior não abre (erro `esquema`).
pub const ESQUEMA: u32 = 1;
/// Versão dos algoritmos fixados do motor de incerteza (contrato, (d)). Muda = número pode mudar.
pub const VERSAO_MOTOR: u32 = 1;
/// Iterações do Monte Carlo: padrão e limites (JCGM 101:2008, 7.2.2: M ≥ 10⁴/(1 − p); p = 0,95 → 200 000).
pub const N_PADRAO: u32 = 200_000;
pub const N_MIN: u32 = 1_000;
pub const N_MAX: u32 = 1_000_000;
/// A semente cabe num número de JavaScript sem perda (53 bits).
pub const SEMENTE_MAX: u64 = (1 << 53) - 1;
/// Cálculo dentro de cálculo ("outro cálculo"): níveis e total de entradas na árvore.
pub const PROFUNDIDADE_MAX: u32 = 4;
pub const ENTRADAS_MAX: usize = 256;
/// Pontos da cópia de uma medida do croqui.
pub const PONTOS_CROQUI_MAX: usize = 2048;
/// Classes do histograma.
pub const CLASSES_HISTOGRAMA: usize = 50;
/// Simulações válidas mínimas para haver resultado.
pub const VALIDAS_MIN: u32 = 100;

// ---------------------------------------------------------------------------
// Grandezas e unidades

/// Unidade em que um valor foi informado ou é exibido. Conversão: `reconstrucao::grandeza`.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "snake_case")]
pub enum Unidade {
    M,
    MS,
    KmH,
    MS2,
    Adim,
    Pct,
    Rad,
    Grau,
    RampaPct,
    S,
    Kg,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "snake_case")]
pub enum Grandeza {
    Comprimento,
    Velocidade,
    Aceleracao,
    Coeficiente,
    Fracao,
    Angulo,
    Inclinacao,
    Tempo,
    Massa,
}

// ---------------------------------------------------------------------------
// Distribuição de uma entrada (valores na `unidade` da entrada)

/// `normal`: `min`/`max` = truncamento. `encadeada`: as amostras vêm do cálculo de origem (`Procedencia::Calculo`).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(tag = "tipo", rename_all = "snake_case")]
pub enum Distribuicao {
    Fixo {
        valor: f64,
    },
    Uniforme {
        min: f64,
        max: f64,
    },
    Normal {
        media: f64,
        desvio: f64,
        #[serde(default)]
        min: Option<f64>,
        #[serde(default)]
        max: Option<f64>,
    },
    Triangular {
        min: f64,
        moda: f64,
        max: f64,
    },
    Encadeada,
}

// ---------------------------------------------------------------------------
// Procedência: de onde veio a medida e a cópia do que foi lido

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "snake_case")]
pub enum TipoProcedencia {
    Padrao,
    Informado,
    Biblioteca,
    Croqui,
    Video,
    Calculo,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(tag = "tipo", rename_all = "snake_case")]
pub enum Procedencia {
    /// Valor padrão do modelo.
    Padrao,
    Informado(ProcInformado),
    Biblioteca(ProcBiblioteca),
    Croqui(ProcCroqui),
    Video(ProcVideo),
    Calculo(ProcCalculo),
}

/// `fonte` = texto do perito (pode ser vazio).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ProcInformado {
    pub fonte: String,
}

/// Cópia da entrada usada e a versão da biblioteca de onde saiu.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ProcBiblioteca {
    pub versao: String,
    pub entrada: EntradaBiblioteca,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum TipoObjetoCroqui {
    Cota,
    Vestigio,
    Linha,
}

/// Ponto em px de mundo da folha do croqui.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq)]
pub struct PontoPx {
    pub x: f64,
    pub y: f64,
}

/// Medida lida do croqui: o comprimento é Σ|pᵢ₊₁ − pᵢ| / `px_por_m`, calculado no Rust.
/// `carimbo` = `updated_at` do croqui na leitura (lido do banco, não do front).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ProcCroqui {
    pub croqui_id: Uuid,
    pub croqui_titulo: String,
    pub objeto_id: String,
    pub objeto_rotulo: String,
    pub objeto_tipo: TipoObjetoCroqui,
    pub pontos: Vec<PontoPx>,
    pub px_por_m: f64,
    pub carimbo: String,
    pub lido_em: DateTime<Utc>,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum TipoMedidaVideo {
    Velocidade,
    Distancia,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum OrigemIntervalo {
    MonteCarlo,
    Regressao,
}

/// Intervalo de 95 % gravado com a medida (percentis 2,5/97,5 do Monte Carlo, ou o do ajuste).
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq)]
pub struct IntervaloVideo {
    pub min: f64,
    pub max: f64,
    pub origem: OrigemIntervalo,
}

/// Medida do vídeo: `valor` em km/h (velocidade) ou m (distância), como gravado.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ProcVideo {
    pub medida: TipoMedidaVideo,
    pub id: Uuid,
    pub media_hash: String,
    pub valor: f64,
    pub intervalo: Option<IntervaloVideo>,
    pub criado_em: DateTime<Utc>,
    pub lido_em: DateTime<Utc>,
}

/// Saída de outro cálculo: cópia do que basta para reavaliá-lo (modelo, versão, semente e entradas).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ProcCalculo {
    pub calculo_id: Uuid,
    pub titulo: String,
    pub saida: String,
    #[serde(default)]
    pub item: u32,
    pub revisao: u32,
    pub modelo_id: String,
    pub modelo_versao: u32,
    pub semente: u64,
    pub entradas: Vec<EntradaVinculada>,
    pub lido_em: DateTime<Utc>,
}

/// Entrada do modelo ligada a uma medida. `item` = posição no grupo repetível (0 fora de grupo).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct EntradaVinculada {
    pub chave: String,
    #[serde(default)]
    pub item: u32,
    pub unidade: Unidade,
    pub distribuicao: Distribuicao,
    pub procedencia: Procedencia,
}

// ---------------------------------------------------------------------------
// Biblioteca de coeficientes

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Acesso {
    Aberto,
    Pago,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum NivelConferencia {
    PrimariaAberta,
    SecundariaAberta,
    NaoConferida,
}

/// `local` = onde na obra (equação, tabela, página).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct FonteBibliografica {
    pub autores: String,
    pub ano: u32,
    pub titulo: String,
    pub veiculo: String,
    pub local: String,
    pub doi: Option<String>,
    pub url: Option<String>,
    pub acesso: Acesso,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct CondicaoBiblioteca {
    pub chave: String,
    pub valor: String,
}

/// `conferido_em` = onde e como o número foi conferido (trecho citado). `conjunto` liga entradas que se usam juntas.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct EntradaBiblioteca {
    pub id: String,
    pub grandeza: String,
    pub rotulo: String,
    pub condicao: Vec<CondicaoBiblioteca>,
    pub unidade: Unidade,
    pub distribuicao: Distribuicao,
    pub fonte: FonteBibliografica,
    pub conferencia: NivelConferencia,
    pub conferido_em: String,
    pub observacao: String,
    #[serde(default)]
    pub conjunto: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Biblioteca {
    pub versao: String,
    pub entradas: Vec<EntradaBiblioteca>,
}

// ---------------------------------------------------------------------------
// Descrição de um modelo (para a tela e o PDF)

/// Domínio válido em SI.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq)]
pub struct Dominio {
    pub min: f64,
    pub max: f64,
    pub min_aberto: bool,
    pub max_aberto: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ValorPadrao {
    pub unidade: Unidade,
    pub distribuicao: Distribuicao,
}

/// Quando a entrada fixa (sem incerteza) vira aviso `sem_incerteza`.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum IncertezaEsperada {
    Sempre,
    ForaDoPadrao,
    Nunca,
}

/// `unidades`: aceitas na entrada, a primeira é a de exibição. `biblioteca` = grandeza da biblioteca que a abastece.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct DescricaoEntrada {
    pub chave: String,
    pub simbolo: String,
    pub rotulo: String,
    pub grandeza: Grandeza,
    pub unidades: Vec<Unidade>,
    pub dominio: Dominio,
    pub padrao: Option<ValorPadrao>,
    pub biblioteca: Option<String>,
    pub procedencias: Vec<TipoProcedencia>,
    pub incerteza_esperada: IncertezaEsperada,
    #[serde(default)]
    pub grupo: Option<String>,
}

/// Grupo repetível de entradas (trechos, estações, veículos): de `min` a `max` itens.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct DescricaoGrupo {
    pub chave: String,
    pub rotulo: String,
    pub min: u32,
    pub max: u32,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum PapelSaida {
    Principal,
    Intermediaria,
    Minimo,
    Maximo,
}

/// `frase` = sujeito da frase de conclusão ("a velocidade do veículo no início da marca de frenagem").
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct DescricaoSaida {
    pub chave: String,
    pub simbolo: String,
    pub rotulo: String,
    pub grandeza: Grandeza,
    pub unidade: Unidade,
    pub papel: PapelSaida,
    pub frase: String,
    #[serde(default)]
    pub grupo: Option<String>,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum TipoConclusao {
    ValorComIntervalo,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct DescricaoModelo {
    pub id: String,
    pub versao: u32,
    pub pergunta: String,
    pub titulo: String,
    pub formula: String,
    pub formula_typst: String,
    pub entradas: Vec<DescricaoEntrada>,
    pub grupos: Vec<DescricaoGrupo>,
    pub saidas: Vec<DescricaoSaida>,
    pub referencias: Vec<FonteBibliografica>,
    pub conclusao: TipoConclusao,
}

// ---------------------------------------------------------------------------
// Configuração do cálculo

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Operador {
    Maior,
    MaiorIgual,
    Menor,
    MenorIgual,
}

/// Condição sobre uma saída ("v > 60 km/h"): dá a probabilidade e o ponto de virada.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Condicao {
    pub chave: String,
    pub saida: String,
    #[serde(default)]
    pub item: u32,
    pub operador: Operador,
    pub valor: f64,
    pub unidade: Unidade,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct RefEntrada {
    pub chave: String,
    #[serde(default)]
    pub item: u32,
}

/// Correlação entre duas entradas. Na F0 a lista tem de vir vazia (`nao_suportado`).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Correlacao {
    pub a: RefEntrada,
    pub b: RefEntrada,
    pub r: f64,
}

/// `semente` em 0..=`SEMENTE_MAX`; `n` em `N_MIN`..=`N_MAX`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ConfigCalculo {
    pub n: u32,
    pub semente: u64,
    #[serde(default)]
    pub condicoes: Vec<Condicao>,
    #[serde(default)]
    pub correlacoes: Vec<Correlacao>,
}

/// Cenário comparado: o mesmo modelo com algumas entradas trocadas, nos mesmos sorteios. Na F0 a lista vem vazia.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Cenario {
    pub chave: String,
    pub rotulo: String,
    pub substituicoes: Vec<EntradaVinculada>,
}

// ---------------------------------------------------------------------------
// Avisos e ciência

/// `erro` impede o cálculo; `pericial` pede "Ciente" antes do relatório; `aviso` informa; `ressalva` acompanha o resultado.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Nivel {
    Erro,
    Pericial,
    Aviso,
    Ressalva,
}

/// `mensagem` vem do catálogo (`reconstrucao::avisos`); `chave`/`item` = entrada citada; `n` = contagem.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Aviso {
    pub nivel: Nivel,
    pub codigo: String,
    pub mensagem: String,
    #[serde(default)]
    pub chave: Option<String>,
    #[serde(default)]
    pub item: Option<u32>,
    #[serde(default)]
    pub n: Option<u64>,
}

/// Ciência do perito num aviso pericial, por código; `ciente_em` em RFC 3339.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Ciencia {
    pub codigo: String,
    pub ciente_em: String,
}

// ---------------------------------------------------------------------------
// Resultado como calculado

/// Valor na unidade de exibição e o texto pt-BR já arredondado.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Numero {
    pub v: f64,
    pub t: String,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum OrigemIncerteza {
    Nenhuma,
    DaFonte,
    Informada,
}

/// Linha de "O que entra": valor central, faixa pronta ("0,70 – 0,80", "± 0,05", "fixo") e incerteza-padrão.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct EntradaResumo {
    pub chave: String,
    #[serde(default)]
    pub item: u32,
    pub unidade: Unidade,
    pub central: Numero,
    pub faixa: String,
    pub incerteza: OrigemIncerteza,
    pub incerteza_padrao: Numero,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Percentis {
    pub p2_5: Numero,
    pub p5: Numero,
    pub p25: Numero,
    pub p50: Numero,
    pub p75: Numero,
    pub p95: Numero,
    pub p97_5: Numero,
}

/// Classes de largura igual em [`min`, `max`], na unidade de exibição da saída.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Histograma {
    pub min: f64,
    pub max: f64,
    pub contagens: Vec<u32>,
}

/// `central` = o modelo no valor central das entradas (o da memória de cálculo); o resto vem do Monte Carlo.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ResultadoSaida {
    pub chave: String,
    #[serde(default)]
    pub item: u32,
    pub unidade: Unidade,
    pub central: Numero,
    pub media: Numero,
    pub desvio: Numero,
    pub minimo: Numero,
    pub maximo: Numero,
    pub percentis: Percentis,
    pub histograma: Option<Histograma>,
}

/// Probabilidade de uma condição: `favoraveis`/`validas`, com o erro-padrão do Monte Carlo.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ResultadoCondicao {
    pub chave: String,
    pub favoraveis: u32,
    pub validas: u32,
    pub p: f64,
    pub erro_padrao: f64,
    pub texto: String,
}

/// Conferência analítica (GUM, 1ª ordem) da saída principal: incerteza-padrão combinada e intervalo `central ± 1,96·u`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ResumoGum {
    pub incerteza_combinada: Numero,
    pub intervalo_min: Numero,
    pub intervalo_max: Numero,
}

/// Linha do balanço de incerteza. `sensibilidade` = variação da saída (unidade de exibição) por unidade da entrada.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct LinhaBalanco {
    pub chave: String,
    #[serde(default)]
    pub item: u32,
    pub incerteza_padrao: Numero,
    pub sensibilidade: Option<f64>,
    pub contribuicao: Numero,
    pub fracao: f64,
    pub fracao_texto: String,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum EstadoVirada {
    NaFaixa,
    ForaDaFaixa,
    NaoVira,
}

/// Valor da entrada (na unidade dela, as outras no centro) em que a condição muda de lado.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct PontoDeVirada {
    pub condicao: String,
    pub chave: String,
    #[serde(default)]
    pub item: u32,
    pub unidade: Unidade,
    pub estado: EstadoVirada,
    pub valor: Option<Numero>,
}

/// Passo da memória de cálculo do caso central. `typst` = o passo em matemática Typst (PDF).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct PassoMemoria {
    pub simbolo: String,
    pub descricao: String,
    pub expressao: String,
    pub substituido: String,
    pub resultado: String,
    pub typst: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ContagemFalha {
    pub codigo: String,
    pub n: u32,
}

/// Resultado de um cenário; `chave` "base" = o cálculo como está.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ResultadoCenario {
    pub chave: String,
    pub saidas: Vec<ResultadoSaida>,
    pub probabilidades: Vec<ResultadoCondicao>,
    pub gum: ResumoGum,
    pub balanco: Vec<LinhaBalanco>,
    pub viradas: Vec<PontoDeVirada>,
}

/// `cenarios[0]` é sempre o "base". `conclusao` = frase-padrão pronta (tela e PDF).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ResultadoCalculo {
    pub n: u32,
    pub validas: u32,
    pub falhas: Vec<ContagemFalha>,
    pub entradas: Vec<EntradaResumo>,
    pub cenarios: Vec<ResultadoCenario>,
    pub memoria: Vec<PassoMemoria>,
    pub avisos: Vec<Aviso>,
    pub conclusao: String,
}

// ---------------------------------------------------------------------------
// Documento do cálculo

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum EstadoCalculo {
    Incompleto,
    Calculado,
    Invalido,
}

/// Versões com que o resultado foi calculado.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct Versoes {
    pub sicro: String,
    pub motor: u32,
    pub biblioteca: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct AutorCalculo {
    pub nome: String,
    pub matricula: String,
    pub cargo: String,
}

/// `esquema` = menor leitor que entende o documento. `problemas` = erros quando `estado` não é `calculado`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct CalculoDoc {
    pub esquema: u32,
    pub id: Uuid,
    pub occurrence_id: Uuid,
    pub revisao: u32,
    pub titulo: String,
    pub modelo_id: String,
    pub modelo_versao: u32,
    pub entradas: Vec<EntradaVinculada>,
    #[serde(default)]
    pub cenarios: Vec<Cenario>,
    pub config: ConfigCalculo,
    #[serde(default)]
    pub ciencias: Vec<Ciencia>,
    pub estado: EstadoCalculo,
    pub resultado: Option<ResultadoCalculo>,
    #[serde(default)]
    pub problemas: Vec<Aviso>,
    pub versoes: Versoes,
    pub autor: AutorCalculo,
    pub criado_em: DateTime<Utc>,
    pub atualizado_em: DateTime<Utc>,
}

// ---------------------------------------------------------------------------
// Comandos: pedidos e respostas

/// Linha da lista, só das colunas do banco. `legivel` falso = `esquema` maior que o do programa.
/// `pendentes` = avisos periciais sem ciência.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ResumoCalculo {
    pub id: Uuid,
    pub titulo: String,
    pub modelo_id: String,
    pub modelo_versao: u32,
    pub pergunta: String,
    pub estado: EstadoCalculo,
    pub destaque: Option<String>,
    pub pendentes: u32,
    pub esquema: u32,
    pub legivel: bool,
    pub atualizado_em: DateTime<Utc>,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum SituacaoOrigem {
    Atual,
    Desatualizada,
    Ausente,
}

/// Estado da origem de uma entrada lida de croqui, vídeo ou outro cálculo.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct EstadoOrigem {
    pub chave: String,
    #[serde(default)]
    pub item: u32,
    pub situacao: SituacaoOrigem,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct CalculoAberto {
    pub doc: CalculoDoc,
    pub origens: Vec<EstadoOrigem>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct PedidoCriar {
    pub modelo_id: String,
    pub titulo: String,
}

/// `revisao` = a que a tela tem; diferente da gravada → erro `revisao`.
#[derive(Debug, Clone, Deserialize)]
pub struct PedidoSalvar {
    pub id: Uuid,
    pub revisao: u32,
    pub titulo: String,
    pub entradas: Vec<EntradaVinculada>,
    #[serde(default)]
    pub cenarios: Vec<Cenario>,
    pub config: ConfigCalculo,
    #[serde(default)]
    pub ciencias: Vec<Ciencia>,
}

/// Geometria que o leitor do croqui (TypeScript) manda; título e carimbo o Rust lê do banco.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct LeituraCroqui {
    pub croqui_id: Uuid,
    pub objeto_id: String,
    pub objeto_rotulo: String,
    pub objeto_tipo: TipoObjetoCroqui,
    pub pontos: Vec<PontoPx>,
    pub px_por_m: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct LeituraVideo {
    pub id: Uuid,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct LeituraCalculo {
    pub id: Uuid,
    pub saida: String,
    #[serde(default)]
    pub item: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct LeituraBiblioteca {
    pub id: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(tag = "tipo", rename_all = "snake_case")]
pub enum PedidoLeitura {
    Croqui(LeituraCroqui),
    VideoVelocidade(LeituraVideo),
    VideoDistancia(LeituraVideo),
    Calculo(LeituraCalculo),
    Biblioteca(LeituraBiblioteca),
}

/// Medida lida, pronta para virar `EntradaVinculada` (a tela acrescenta `chave` e `item`).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct EntradaLida {
    pub unidade: Unidade,
    pub distribuicao: Distribuicao,
    pub procedencia: Procedencia,
}

/// Medida do vídeo oferecida: `rotulo` e `resumo` prontos para a lista ("68 km/h · 64–72").
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct MedidaVideo {
    pub medida: TipoMedidaVideo,
    pub id: Uuid,
    pub media_hash: String,
    pub rotulo: String,
    pub resumo: String,
    pub tem_intervalo: bool,
    pub criado_em: DateTime<Utc>,
}

/// Saída de outro cálculo oferecida como entrada.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct SaidaDeCalculo {
    pub calculo_id: Uuid,
    pub titulo: String,
    pub saida: String,
    #[serde(default)]
    pub item: u32,
    pub rotulo: String,
    pub grandeza: Grandeza,
    pub resumo: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct MedidasDisponiveis {
    pub video: Vec<MedidaVideo>,
    pub calculos: Vec<SaidaDeCalculo>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Diferenca {
    pub campo: String,
    pub gravado: String,
    pub refeito: String,
}

/// Resultado do Refazer: recalcula do zero e compara com o gravado.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(tag = "tipo", rename_all = "snake_case")]
pub enum Comparacao {
    Igual,
    Diferente { diferencas: Vec<Diferenca> },
    NaoComparavel { motivo: String },
}

/// PDF gravado em `Exportações/Reconstrução/` (`relativo` à raiz do caso).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct RelatorioGerado {
    pub relativo: String,
    pub sha256: String,
    pub paginas: u32,
    pub avisos: Vec<String>,
}
