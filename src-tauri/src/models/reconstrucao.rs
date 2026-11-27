//! Reconstrução: tudo que cruza a fronteira Tauri ou vai para o banco. Espelho em `src/types/reconstrucao.ts`
//! (mesma ordem de campos; `contratos-reconstrucao.py` confere). Contrato: `contrato-f0.md`, (b).
//! Compatibilidade: só acrescentar campo, com `#[serde(default)]`; variante nova de enum ou campo que muda a conta
//! sobe o `esquema` do documento que a usa.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// Maior `esquema` que este programa lê. Documento com esquema maior não abre (erro `esquema`). F4: 2 = documento
/// com medida de croqui `corda` ou `flecha` (`calculo::esquema_do_documento`); o resto continua gravado com 1.
/// F5: 3 = documento de modelo da energia de deformação ou com unidade de rigidez ou de energia (`calculo::esquema_do`).
pub const ESQUEMA: u32 = 3;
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
/// Iterações válidas mínimas para haver resultado.
pub const VALIDAS_MIN: u32 = 100;
/// Entre-eixos padrão do desconto de uma marca de 4 rodas (m): o `ENTRE_EIXOS_M` do Croqui (`engine/traces.ts`).
pub const ENTRE_EIXOS_PADRAO_M: f64 = 2.6;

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
    /// F4 (crítica): a flecha da guinada em centímetros; o documento que a usa grava `esquema` 2.
    Cm,
    /// F5 (contrato-f5, (g)): rigidez A (força por largura), rigidez B (força por área) e energia. O SI é N/m, N/m² e J
    /// (o da entrada encadeada); a tela abre em kN/m, kN/m² e kJ; lb/in e lb/in² são as das tabelas americanas.
    KnM,
    LbIn,
    NM,
    KnM2,
    LbIn2,
    NM2,
    Kj,
    J,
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
    /// F5: coeficiente A do CRASH3 (força por unidade de largura do dano), B (força por unidade de área) e energia.
    RigidezA,
    RigidezB,
    Energia,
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

/// `fonte` = texto do perito; vazio dá o aviso pericial `sem_fonte`.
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

/// Qual distância sai do traçado: o comprimento dele, ou o traçado menos o entre-eixos do veículo (marca de 4
/// rodas: traseiras e dianteiras sobrepostas). `padrao` = o entre-eixos é o padrão do programa, não o do veículo.
/// F4 (contrato-f4, (e)): `corda` = a distância reta entre as pontas do traçado; `flecha` = a distância do meio da
/// corda ao traçado, na perpendicular à corda (ordenada média). Só em vestígio sem `marcas`; o documento que usa
/// uma das duas grava `esquema` 2.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq)]
#[serde(tag = "tipo", rename_all = "snake_case")]
pub enum MedidaCroqui {
    Tracado,
    Descontado { entre_eixos_m: f64, padrao: bool },
    Corda,
    Flecha,
}

/// Medida lida do croqui. `tracado_m` = Σ|pᵢ₊₁ − pᵢ| / `px_por_m`, calculado no Rust; a distância que vale é a de
/// `medida` (`reconstrucao::medida::distancia_do_croqui`). `marcas` = marcas de frenagem do vestígio (1, 2 ou 4;
/// nulo nos demais objetos). `carimbo` = "sha256:" + SHA-256 do arquivo do croqui na leitura (lido pelo Rust).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ProcCroqui {
    pub croqui_id: Uuid,
    pub croqui_titulo: String,
    pub objeto_id: String,
    pub objeto_rotulo: String,
    pub objeto_tipo: TipoObjetoCroqui,
    pub pontos: Vec<PontoPx>,
    pub px_por_m: f64,
    pub marcas: Option<u32>,
    pub medida: MedidaCroqui,
    pub tracado_m: f64,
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

/// Medida do vídeo: `valor` em km/h (velocidade) ou m (distância), como gravado. `ressalvas` = as `limitations`
/// da medida (ressalvas técnicas que o módulo de vídeo manda transcrever no laudo).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ProcVideo {
    pub medida: TipoMedidaVideo,
    pub id: Uuid,
    pub media_hash: String,
    pub valor: f64,
    pub intervalo: Option<IntervaloVideo>,
    pub ressalvas: Vec<String>,
    pub criado_em: DateTime<Utc>,
    pub lido_em: DateTime<Utc>,
}

/// Saída de outro cálculo: cópia do que basta para reavaliá-lo (modelo, versão, semente e entradas) e do que o
/// relatório mostra dele como foi lido: `resumo` (as linhas das entradas), `avisos` e `ciencias` do cálculo de origem.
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
    pub resumo: Vec<EntradaResumo>,
    #[serde(default)]
    pub avisos: Vec<Aviso>,
    #[serde(default)]
    pub ciencias: Vec<Ciencia>,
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

/// `local` = onde na obra (equação, tabela, página). `acessado_em` = data do acesso ao documento em linha
/// ("AAAA-MM-DD"; ABNT NBR 6023 pede "Acesso em").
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
    pub acessado_em: Option<String>,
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

/// Valor de uma entrada da biblioteca pronto para a lista de escolha (F1; comando `reconstrucao_resumos_biblioteca`,
/// `biblioteca::resumo_de`): "0,8 – 1,2", "0,45 · u = 0,09", "9,80665 m/s²". Não vai para o documento.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ResumoBiblioteca {
    pub id: String,
    pub texto: String,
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

/// `unidades`: aceitas na entrada, a primeira é a de exibição. `biblioteca` = grandezas da biblioteca que a
/// abastecem (vazio = nenhuma). `premissa` = oração que entra na conclusão quando a entrada fica no padrão
/// ("admitida velocidade nula no fim da marca"). `simbolo` vale como está em matemática Typst (letra e índice).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct DescricaoEntrada {
    pub chave: String,
    pub simbolo: String,
    pub rotulo: String,
    pub grandeza: Grandeza,
    pub unidades: Vec<Unidade>,
    pub dominio: Dominio,
    pub padrao: Option<ValorPadrao>,
    pub biblioteca: Vec<String>,
    pub procedencias: Vec<TipoProcedencia>,
    pub incerteza_esperada: IncertezaEsperada,
    pub premissa: Option<String>,
    #[serde(default)]
    pub grupo: Option<String>,
}

/// Grupo repetível de entradas (trechos, estações, veículos): de `min` a `max` itens. `tipos` (F1): cada item é de um
/// tipo, que diz quais entradas do grupo ele tem; vazio = todo item tem todas (a regra do tipo: `modelo::tipo_do_item`).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct DescricaoGrupo {
    pub chave: String,
    pub rotulo: String,
    pub min: u32,
    pub max: u32,
    #[serde(default)]
    pub tipos: Vec<TipoDeItem>,
}

/// Tipo de item de um grupo ("Frenagem", "Arrasto"): `entradas` = chaves das entradas do grupo que o item
/// desse tipo tem, na ordem da descrição. O tipo de um item é o primeiro da lista cujas entradas com padrão estão
/// todas no documento com aquele item (qualquer procedência); nenhum casa → o primeiro.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct TipoDeItem {
    pub chave: String,
    pub rotulo: String,
    pub entradas: Vec<String>,
}

/// `principal` = a do destaque, da conclusão, do balanço e dos pontos de virada (uma por modelo; em grupo, uma por item).
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum PapelSaida {
    Principal,
    Intermediaria,
}

/// O que o valor da saída é: a estimativa da grandeza, ou um piso ou teto dela ("trafegava a pelo menos").
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum NaturezaSaida {
    Estimativa,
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
    pub natureza: NaturezaSaida,
    pub frase: String,
    #[serde(default)]
    pub grupo: Option<String>,
}

/// `evitabilidade` (F2): a frase da probabilidade de a saída principal (a margem) ser ≥ 0, condição que o cálculo
/// acrescenta sozinho (`calculo::criterio`, chave "evitavel"); não fica no documento. `momentum` (F3): a frase com
/// as duas saídas principais (a velocidade de cada veículo no impacto); também só na descrição.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum TipoConclusao {
    ValorComIntervalo,
    Evitabilidade,
    Momentum,
    /// F5: a variação de velocidade dos dois veículos (duas principais, uma por veículo).
    DeltaV,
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

/// `mensagem` vem do catálogo (`reconstrucao::avisos`); `chave`/`item` = entrada citada; `n` = contagem;
/// `origem` = título do cálculo de origem de onde o aviso veio (copiado com a leitura; não pede ciência de novo).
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
    #[serde(default)]
    pub origem: Option<String>,
}

/// Ciência do perito num aviso pericial: vale para o aviso de mesmo `codigo`, `chave` e `item`, enquanto a
/// contagem dele não passar de `n` (`reconstrucao::calculo::ciente`). `ciente_em` em RFC 3339, carimbado no Rust.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Ciencia {
    pub codigo: String,
    #[serde(default)]
    pub chave: Option<String>,
    #[serde(default)]
    pub item: Option<u32>,
    #[serde(default)]
    pub n: Option<u64>,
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

/// Linha de "O que entra": valor central, faixa pronta ("0,7 – 0,8", "u = 0,050", "fixo") e incerteza-padrão.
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

/// Probabilidade de uma condição: `favoraveis`/`validas`, com o erro-padrão do Monte Carlo (`erro_padrao` em
/// fração, como `p`; `erro_padrao_texto` em porcentagem com dois algarismos significativos, "0,11 %"; "—" com
/// nenhuma ou todas favoráveis).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ResultadoCondicao {
    pub chave: String,
    pub favoraveis: u32,
    pub validas: u32,
    pub p: f64,
    pub erro_padrao: f64,
    pub texto: String,
    pub erro_padrao_texto: String,
}

/// Conferência analítica (GUM, 1ª ordem) de uma saída principal: incerteza-padrão combinada e intervalo `central ± 1,96·u`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ResumoGum {
    pub incerteza_combinada: Numero,
    pub intervalo_min: Numero,
    pub intervalo_max: Numero,
}

/// Linha do balanço de incerteza. `sensibilidade` = variação da saída (unidade de exibição) por unidade da entrada
/// (a de `incerteza_padrao`); `sensibilidade_texto` com três significativos e a unidade ("79,7 km/h", "1,04 km/h por m").
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct LinhaBalanco {
    pub chave: String,
    #[serde(default)]
    pub item: u32,
    pub incerteza_padrao: Numero,
    pub sensibilidade: Option<f64>,
    pub sensibilidade_texto: Option<String>,
    pub contribuicao: Numero,
    pub fracao: f64,
    pub fracao_texto: String,
}

/// `central` = o modelo no valor central das entradas (o da memória de cálculo); o resto vem do Monte Carlo.
/// `histograma`, `gum` e `balanco` só nas saídas de papel `principal` (nulo, nulo e vazio nas demais).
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
    pub gum: Option<ResumoGum>,
    pub balanco: Vec<LinhaBalanco>,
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

/// Resultado de um cenário; `chave` "base" = o cálculo como está. Cada cenário tem as suas entradas (as trocadas
/// já no lugar), as suas iterações válidas e falhas e a sua memória de cálculo.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ResultadoCenario {
    pub chave: String,
    pub validas: u32,
    pub falhas: Vec<ContagemFalha>,
    pub entradas: Vec<EntradaResumo>,
    pub saidas: Vec<ResultadoSaida>,
    pub probabilidades: Vec<ResultadoCondicao>,
    pub viradas: Vec<PontoDeVirada>,
    pub memoria: Vec<PassoMemoria>,
    /// Total de iterações fora do domínio (soma de `falhas`), com ponto de milhar (`formato::inteiro`); emenda do
    /// fecho: a tela não soma nem formata.
    #[serde(default)]
    pub falhas_texto: String,
}

/// `cenarios[0]` é sempre o "base". `conclusao` = frase-padrão pronta (tela e PDF).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ResultadoCalculo {
    pub n: u32,
    pub cenarios: Vec<ResultadoCenario>,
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
    /// O valor lido da cópia (croqui, vídeo) já formatado, como o `EntradaLida.valor_texto` da leitura: o editor
    /// reaberto e a linha sem resultado mostram este texto (emenda da verificação); vazio no outro cálculo.
    #[serde(default)]
    pub valor_texto: String,
}

/// O documento com o que depende do que está fora dele e por isso não se grava: o estado das origens e os
/// `avisos` de estado (`origem_desatualizada`, `origem_ausente`, `fora_da_biblioteca`), calculados a cada resposta.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct CalculoAberto {
    pub doc: CalculoDoc,
    pub origens: Vec<EstadoOrigem>,
    pub avisos: Vec<Aviso>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct PedidoCriar {
    pub modelo_id: String,
    pub titulo: String,
}

/// `revisao` = a que a tela tem; diferente da gravada → erro `revisao`. Em `ciencias`, o `ciente_em` de uma
/// ciência nova é carimbado no Rust (o que vier é ignorado).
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

/// Geometria que o leitor do croqui (TypeScript) manda, com a escolha da medida; título e carimbo o Rust lê.
/// `pontos` = sempre o traçado inteiro (o desconto do entre-eixos é feito no Rust, uma vez).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct LeituraCroqui {
    pub croqui_id: Uuid,
    pub objeto_id: String,
    pub objeto_rotulo: String,
    pub objeto_tipo: TipoObjetoCroqui,
    pub pontos: Vec<PontoPx>,
    pub px_por_m: f64,
    pub marcas: Option<u32>,
    pub medida: MedidaCroqui,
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
    /// O cálculo que lê e a entrada que vai receber a leitura (emenda do fecho): com eles, o teto de entradas da
    /// árvore conta como a validação (as entradas de quem lê mais a árvore da origem).
    #[serde(default)]
    pub leitor: Option<Uuid>,
    #[serde(default)]
    pub para: Option<RefEntrada>,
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
    /// O valor lido (croqui, vídeo, biblioteca de valor fixo) já formatado, para o editor mostrar sem conta no front
    /// (emenda do fecho); vazio quando não há um valor só (faixa da biblioteca, outro cálculo).
    #[serde(default)]
    pub valor_texto: String,
}

/// Medida do vídeo oferecida: `rotulo` e `resumo` prontos para a lista ("68,0 km/h · 64,0–72,0").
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

/// Resultado do Refazer: recalcula do zero e compara os números com os gravados (os textos não entram).
/// `motivo`: `sem_resultado`, `modelo_desconhecido`, `motor` (gravado por outra versão do motor) ou o código do erro.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(tag = "tipo", rename_all = "snake_case")]
pub enum Comparacao {
    Igual,
    Diferente { diferencas: Vec<Diferenca> },
    NaoComparavel { motivo: String },
}

/// PDF gravado em `Exportações/Reconstrução/` (`relativo` à raiz do caso, sempre com "/").
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct RelatorioGerado {
    pub relativo: String,
    pub sha256: String,
    pub paginas: u32,
    pub avisos: Vec<String>,
}
