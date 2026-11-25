//! Frases-padrão da conclusão (contrato, (h) H-C): condicionais às premissas, sem nada além do que a conta
//! sustenta. A mesma frase vai para "Copiar conclusão" e para o PDF. Dono: C1.

use crate::models::reconstrucao::{Condicao, DescricaoModelo, EntradaVinculada, ResultadoCenario};

/// Frase da conclusão do cenário `r` (que traz as válidas). `entradas` = as do documento: a de procedência
/// `padrao` com `premissa` na descrição põe a premissa na frase. `n` = iterações pedidas.
pub fn frase(_modelo: &DescricaoModelo, _entradas: &[EntradaVinculada], _r: &ResultadoCenario, _condicoes: &[Condicao], _n: u32) -> String {
    todo!("fecho F0: C1 (conclusao::frase)")
}
