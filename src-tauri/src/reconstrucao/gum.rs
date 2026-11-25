//! Conferência analítica: propagação de primeira ordem do GUM (JCGM 100:2008, 5.1.2), com a diferença numérica
//! de 5.1.3, nota 2: `Zᵢ = ½·[f(xᵢ + u(xᵢ)) − f(xᵢ − u(xᵢ))]`, `uᵢ(y) = |Zᵢ|`, `u_c² = Σ Zᵢ²`. Contrato, (d) D-P.
//! Dono: N1.

use crate::error::Result;

use super::motor::{GumBruto, Problema};

/// Balanço de incerteza da saída `saida` (posição na forma) no caso central.
pub fn propagar(_problema: &Problema, _saida: usize) -> Result<GumBruto> {
    Err(super::avisos::nao_implementado("gum::propagar"))
}
