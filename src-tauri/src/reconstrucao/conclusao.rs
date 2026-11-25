//! Frases-padrão da conclusão (contrato, (h) H-C): condicionais às premissas, sem nada além do que a conta
//! sustenta. A mesma frase vai para "Copiar conclusão" e para o PDF. Dono: C1.

use crate::models::reconstrucao::{Condicao, DescricaoModelo, ResultadoCenario};

/// Frase da conclusão do cenário `r`. `n` = iterações pedidas; `validas` = as que entraram no resultado.
pub fn frase(_modelo: &DescricaoModelo, _r: &ResultadoCenario, _condicoes: &[Condicao], _n: u32, _validas: u32) -> String {
    todo!("fecho F0: C1 (conclusao::frase)")
}
