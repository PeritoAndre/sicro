//! Ponto de virada: o valor de uma entrada, com as outras no centro, em que a condição muda de lado.
//! Varredura do domínio em 256 passos (a ponta aberta entra a 2⁻³⁰ do domínio) e bisseção de 60 passos, na saída
//! da condição. Contrato, (d) D-T. Dono: N1.

use super::motor::{CondicaoSi, Problema, ViradaBruta};

/// Procura a virada da condição `condicao` (posição em `condicoes`) movendo a entrada `entrada` (posição na forma).
pub fn procurar(_problema: &Problema, _condicoes: &[CondicaoSi], _condicao: usize, _entrada: usize) -> ViradaBruta {
    todo!("fecho F0: N1 (virada::procurar)")
}
