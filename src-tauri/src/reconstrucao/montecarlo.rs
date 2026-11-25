//! Laço do Monte Carlo: sorteia cada entrada no seu subfluxo (em blocos, por `Subfluxo::preencher`), converte
//! para o SI, confere o domínio e avalia o modelo. Uma thread, ordem fixa. Iteração fora do domínio é contada com
//! o motivo. Contrato, (d) D-M. Dono: N1.

use crate::error::Result;

use super::motor::Problema;

/// Saídas em SI de cada iteração válida, na ordem das iterações, e as falhas por código (ordem de `avisos::FALHAS`).
#[derive(Debug, Clone, PartialEq)]
pub struct Amostras {
    pub n: u32,
    pub validas: u32,
    pub falhas: Vec<(String, u32)>,
    /// `saidas[j][k]` = saída `j` na k-ésima iteração válida.
    pub saidas: Vec<Vec<f64>>,
}

/// Falhas acima desta fração de `n` (1/20 = 5 %) dão erro `amostras_insuficientes`: a distribuição declarada
/// deixaria de ser a usada. Limiar de projeto.
pub const FALHAS_MAX_DIVISOR: u32 = 20;

/// Roda `n` iterações do problema. Erro `memoria` acima do teto, `config_invalida` com `n` fora da faixa,
/// `amostras_insuficientes` com menos de `VALIDAS_MIN` válidas ou com falhas acima de `n / FALHAS_MAX_DIVISOR`.
pub fn simular(_problema: &Problema, _n: u32) -> Result<Amostras> {
    Err(super::avisos::nao_implementado("montecarlo::simular"))
}
