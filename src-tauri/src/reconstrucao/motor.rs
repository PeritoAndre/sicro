//! Motor de incerteza: o problema (modelo + entradas + semente) e o resultado bruto em SI, sem texto.
//! `resolver` = Monte Carlo + resumo + probabilidades + GUM + pontos de virada. Contrato, (c) e (d). Dono: N1.

use crate::error::Result;
use crate::models::reconstrucao::{Distribuicao, Dominio, EstadoVirada, Operador, Unidade};

use super::estatistica::Resumo;
use super::modelo::{Forma, Modelo};

/// De onde saem as amostras de uma entrada. `Encadeada`: a saída `saida` (posição na forma da origem) de outro
/// problema, reavaliado nos subfluxos dele (a semente e as chaves da origem).
pub enum Fonte {
    Parametrica(Distribuicao),
    Encadeada { origem: Box<Problema>, saida: usize },
}

/// Entrada na ordem canônica da forma. A distribuição está na `unidade`; o modelo recebe o valor em SI
/// (`grandeza::para_si`), conferido contra o `dominio` (SI).
pub struct EntradaMotor {
    pub chave: String,
    pub item: u32,
    pub unidade: Unidade,
    pub fonte: Fonte,
    pub dominio: Dominio,
}

pub struct Problema {
    pub modelo: &'static dyn Modelo,
    pub forma: Forma,
    pub entradas: Vec<EntradaMotor>,
    pub semente: u64,
}

/// Condição sobre uma saída, em SI.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CondicaoSi {
    pub saida: usize,
    pub operador: Operador,
    pub valor: f64,
}

/// `principal` = saída (posição na forma) do balanço de incerteza e dos pontos de virada.
pub struct Pedido<'a> {
    pub problema: &'a Problema,
    pub n: u32,
    pub condicoes: &'a [CondicaoSi],
    pub principal: usize,
}

/// Uma saída, em SI: o caso central, o resumo das simulações válidas e o histograma (min, max, contagens).
#[derive(Debug, Clone, PartialEq)]
pub struct SaidaBruta {
    pub central: f64,
    pub resumo: Resumo,
    pub histograma: (f64, f64, Vec<u32>),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ProbBruta {
    pub favoraveis: u32,
    pub validas: u32,
}

/// Linha do balanço: `incerteza` = u(xᵢ) na unidade da entrada; `z` = Zᵢ em SI da saída, com sinal
/// (`None` quando a entrada é fixa ou o modelo falha nos dois lados).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LinhaGum {
    pub incerteza: f64,
    pub z: Option<f64>,
}

/// `central` = o modelo no centro das entradas; `incerteza_combinada` = u_c(y); ambos em SI da saída.
#[derive(Debug, Clone, PartialEq)]
pub struct GumBruto {
    pub central: f64,
    pub incerteza_combinada: f64,
    pub linhas: Vec<LinhaGum>,
}

/// `valor` na unidade da entrada.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ViradaBruta {
    pub condicao: usize,
    pub entrada: usize,
    pub estado: EstadoVirada,
    pub valor: Option<f64>,
}

/// Tudo em SI, salvo onde dito. `centrais` = esperança de cada entrada na unidade dela; `centrais_si` = a mesma
/// convertida (o caso central do modelo). `viradas` = por condição e, dentro dela, por entrada.
#[derive(Debug, Clone, PartialEq)]
pub struct Bruto {
    pub n: u32,
    pub validas: u32,
    pub falhas: Vec<(String, u32)>,
    pub centrais: Vec<f64>,
    pub centrais_si: Vec<f64>,
    pub saidas: Vec<SaidaBruta>,
    pub probabilidades: Vec<ProbBruta>,
    pub gum: GumBruto,
    pub viradas: Vec<ViradaBruta>,
}

/// Resolve o pedido. Erros: `config_invalida`, `entrada_invalida`, `centro_fora_do_dominio`, `encadeamento`,
/// `memoria`, `amostras_insuficientes`.
pub fn resolver(_pedido: &Pedido) -> Result<Bruto> {
    Err(super::avisos::nao_implementado("motor::resolver"))
}
