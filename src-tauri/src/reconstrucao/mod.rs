//! Reconstrução: cálculo físico de acidente com propagação de incerteza. Matemática pura, sem Tauri nem SQLite
//! (como `video/speed/`). Contrato e donos de cada arquivo: `contrato-f0.md` no dossiê da Reconstrução.
//!
//! Regras do motor (o `contratos-reconstrucao.py` confere no fonte):
//! - função transcendente só por `mat` (sobre o crate `libm`): nada de `f64::ln/exp/sin/cos/tan/powf/powi/…`;
//! - sem `HashMap`/`HashSet`, sem `rayon`, sem `StdRng`/`rand_distr`/`thread_rng`: ordem de avaliação fixa;
//! - todo número de tela ou de PDF sai daqui já formatado (`formato`).
//!
//! Base pronta na abertura: `mat`, `grandeza`, `formato`, `avisos`, `medida`, `modelo` e a descrição do modelo de
//! referência. O resto é esqueleto com a assinatura do contrato.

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
mod n1_testes;
#[cfg(test)]
mod n2_testes;
