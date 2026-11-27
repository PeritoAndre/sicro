//! Reconstrução: cálculo físico de acidente com propagação de incerteza. Matemática pura, sem Tauri nem SQLite
//! (como `video/speed/`). Contrato e donos de cada arquivo: `contrato-f0.md` no dossiê da Reconstrução.
//!
//! Regras do motor (o `contratos-reconstrucao.py` confere no fonte):
//! - função transcendente só por `mat` (sobre o crate `libm`): nada de `.ln()`, `.sin()`, `.powf()`… nem de
//!   `f64::atan2`, `f64::hypot`…;
//! - sem `HashMap`/`HashSet`, sem `rayon` nem thread, sem `StdRng`/`OsRng`/`rand_distr`/`thread_rng`, sem relógio
//!   (`Utc::now`, `Instant`): ordem de avaliação fixa, e a hora chega por parâmetro;
//! - todo número de tela ou de PDF sai daqui já formatado (`formato`).
//!
//! Base pronta (abertura e emenda): `mat`, `grandeza`, `formato`, `avisos`, `medida`, `modelo`, a descrição do
//! modelo de referência, `distribuicao::{phi, validar, faixa}`, `biblioteca::faixas_de` e, em `calculo`, a origem
//! da incerteza, o destaque, a ciência e o aviso de tela da biblioteca. O resto é esqueleto com a assinatura do contrato.

pub mod avisos;
pub mod biblioteca;
pub mod calculo;
pub mod conclusao;
pub mod distribuicao;
pub mod estatistica;
pub mod formato;
pub mod gerador;
pub mod grandeza;
pub mod gum;
pub mod mat;
pub mod medida;
pub mod modelo;
pub mod modelos;
pub mod montecarlo;
pub mod motor;
pub mod ponte;
pub mod relatorio;
pub mod virada;

// Testes fora do arquivo de cada peça: um arquivo por dono (os `*_testes.rs` ficam fora da regra da fachada).
#[cfg(test)]
mod c1_testes;
#[cfg(test)]
mod contrato_testes;
#[cfg(test)]
mod f1_testes;
#[cfg(test)]
mod f2_testes;
#[cfg(test)]
mod f3_testes;
#[cfg(test)]
mod f4_testes;
#[cfg(test)]
mod m1_testes;
#[cfg(test)]
mod m2_testes;
#[cfg(test)]
mod m3_testes;
#[cfg(test)]
mod m4_testes;
#[cfg(test)]
mod m6_testes;
#[cfg(test)]
mod n1_testes;
#[cfg(test)]
mod n2_testes;
#[cfg(test)]
mod p3_testes;
#[cfg(test)]
mod m5_testes;
#[cfg(test)]
mod f5_testes;
#[cfg(test)]
mod b4_testes;
#[cfg(test)]
mod m7_testes;
#[cfg(test)]
mod m8_testes;
