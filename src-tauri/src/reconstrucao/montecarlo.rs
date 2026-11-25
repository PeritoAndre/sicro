//! Laço do Monte Carlo: sorteia cada entrada no seu subfluxo, converte para o SI, confere o domínio e avalia o
//! modelo. Uma thread, ordem fixa. Simulação fora do domínio é contada com o motivo. Contrato, (d) D-M. Dono: N1.

use crate::error::Result;

use super::motor::Problema;

/// Saídas em SI de cada simulação válida, na ordem das iterações, e as falhas por código (ordem de `avisos::FALHAS`).
#[derive(Debug, Clone, PartialEq)]
pub struct Amostras {
    pub n: u32,
    pub validas: u32,
    pub falhas: Vec<(String, u32)>,
    /// `saidas[j][k]` = saída `j` na k-ésima simulação válida.
    pub saidas: Vec<Vec<f64>>,
}

/// Roda `n` simulações do problema. Erro `memoria` acima do teto, `config_invalida` com `n` fora da faixa.
pub fn simular(_problema: &Problema, _n: u32) -> Result<Amostras> {
    todo!("fecho F0: N1 (montecarlo::simular)")
}
