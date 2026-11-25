//! Distribuições de entrada: validação, esperança, incerteza-padrão, faixa e o amostrador por inversa da
//! acumulada (JCGM 101:2008, C.2), um uniforme por amostra. Contrato, (d) D-D. Dono: N1.
//! `phi`, `validar` e `faixa` já vêm prontas da emenda da abertura (outros pacotes dependem delas no primeiro
//! dia): não mudam. Faltam `phi_inv`, `media`, `desvio` e `quantil`.

use crate::error::Result;
use crate::models::reconstrucao::Distribuicao;

use super::avisos::{self, codigo};
use super::mat;
use super::medida::Z_975;

/// Massa mínima de uma normal truncada (Φ(β) − Φ(α)).
pub const MASSA_MINIMA_DA_TRUNCADA: f64 = 1e-9;

/// Acumulada da normal padrão: Φ(z) = erfc(−z/√2) / 2.
pub fn phi(z: f64) -> f64 {
    0.5 * mat::erfc(-z / mat::RAIZ_DE_2)
}

/// Quantil da normal padrão: algoritmo AS241 (Wichura 1988), rotina PPND16. Fora de (0, 1): `p ≤ 0` → −∞;
/// `p ≥ 1` → +∞; NaN → NaN.
pub fn phi_inv(_p: f64) -> f64 {
    todo!("fecho F0: N1 (distribuicao::phi_inv)")
}

fn invalida(detalhe: &str) -> crate::error::SicroError {
    avisos::erro(codigo::ENTRADA_INVALIDA, detalhe)
}

/// Parâmetros coerentes (finitos; min < max; desvio > 0; min ≤ moda ≤ max; truncamento com massa ≥ 10⁻⁹).
/// Erro `entrada_invalida`. `Encadeada` não tem parâmetro: passa.
pub fn validar(d: &Distribuicao) -> Result<()> {
    match *d {
        Distribuicao::Fixo { valor } => {
            if !valor.is_finite() {
                return Err(invalida("valor"));
            }
        }
        Distribuicao::Uniforme { min, max } => {
            if !(min.is_finite() && max.is_finite() && min < max) {
                return Err(invalida("faixa"));
            }
        }
        Distribuicao::Normal { media, desvio, min, max } => {
            if !(media.is_finite() && desvio.is_finite() && desvio > 0.0) {
                return Err(invalida("incerteza-padrão"));
            }
            if min.is_some_and(|x| !x.is_finite()) || max.is_some_and(|x| !x.is_finite()) {
                return Err(invalida("truncamento"));
            }
            if let (Some(a), Some(b)) = (min, max) {
                if a >= b {
                    return Err(invalida("truncamento"));
                }
            }
            let pa = min.map_or(0.0, |a| phi((a - media) / desvio));
            let pb = max.map_or(1.0, |b| phi((b - media) / desvio));
            if (min.is_some() || max.is_some()) && pb - pa < MASSA_MINIMA_DA_TRUNCADA {
                return Err(invalida("truncamento sem massa"));
            }
        }
        Distribuicao::Triangular { min, moda, max } => {
            if !(min.is_finite() && moda.is_finite() && max.is_finite() && min <= moda && moda <= max && min < max) {
                return Err(invalida("faixa"));
            }
        }
        Distribuicao::Encadeada => {}
    }
    Ok(())
}

/// Esperança (o valor central da entrada). `Encadeada`: não se aplica (pânico; o motor trata antes).
pub fn media(_d: &Distribuicao) -> f64 {
    todo!("fecho F0: N1 (distribuicao::media)")
}

/// Incerteza-padrão (desvio-padrão da distribuição).
pub fn desvio(_d: &Distribuicao) -> f64 {
    todo!("fecho F0: N1 (distribuicao::desvio)")
}

/// Faixa da entrada para o ponto de virada e para a biblioteca: fixo = (v, v); uniforme e triangular =
/// (min, max); normal = média ± `Z_975`·desvio (a constante de `medida`, nunca `phi_inv(0.975)`), cortada no
/// truncamento. `Encadeada` não tem faixa própria (o motor dá a dela em `Bruto.faixas`): (−∞, +∞).
pub fn faixa(d: &Distribuicao) -> (f64, f64) {
    match *d {
        Distribuicao::Fixo { valor } => (valor, valor),
        Distribuicao::Uniforme { min, max } | Distribuicao::Triangular { min, max, .. } => (min, max),
        Distribuicao::Normal { media, desvio, min, max } => {
            let (mut lo, mut hi) = (media - Z_975 * desvio, media + Z_975 * desvio);
            if let Some(a) = min {
                if lo < a {
                    lo = a;
                }
            }
            if let Some(b) = max {
                if hi > b {
                    hi = b;
                }
            }
            (lo, hi)
        }
        Distribuicao::Encadeada => (f64::NEG_INFINITY, f64::INFINITY),
    }
}

/// Inversa da acumulada em `u` ∈ (0, 1).
pub fn quantil(_d: &Distribuicao, _u: f64) -> f64 {
    todo!("fecho F0: N1 (distribuicao::quantil)")
}

#[cfg(test)]
mod testes {
    use super::*;

    fn normal(media: f64, desvio: f64, min: Option<f64>, max: Option<f64>) -> Distribuicao {
        Distribuicao::Normal { media, desvio, min, max }
    }

    /// Valores de referência do contrato, (d) D-D, a 2·10⁻¹⁵ relativo; e a simetria Φ(z) + Φ(−z) = 1.
    #[test]
    fn acumulada_da_normal() {
        for (z, esperado) in [(1.0, 0.841_344_746_068_542_9), (-3.0, 0.001_349_898_031_630_096), (0.0, 0.5), (Z_975, 0.975)] {
            let p = phi(z);
            assert!(((p - esperado) / esperado).abs() < 2e-15, "Φ({z}) = {p:e}");
        }
        for z in [0.1, 0.5, 1.0, 2.0, 3.5, 6.0] {
            assert!((phi(z) + phi(-z) - 1.0).abs() < 1e-15, "{z}");
        }
        assert_eq!((phi(f64::NEG_INFINITY), phi(f64::INFINITY)), (0.0, 1.0));
        assert!(phi(-40.0) >= 0.0 && phi(40.0) <= 1.0);
    }

    #[test]
    fn valida_cada_distribuicao() {
        let boas = [
            Distribuicao::Fixo { valor: 0.0 },
            Distribuicao::Uniforme { min: 0.7, max: 0.8 },
            normal(0.8, 0.05, None, None),
            normal(9.8, 0.01, Some(9.78), Some(9.83)),
            normal(0.95, 0.05, None, Some(1.0)),
            normal(0.0, 1.0, Some(-1.0), None),
            Distribuicao::Triangular { min: -3.0, moda: -2.0, max: -1.0 },
            Distribuicao::Triangular { min: 0.6, moda: 0.6, max: 0.8 },
            Distribuicao::Triangular { min: 0.6, moda: 0.8, max: 0.8 },
            Distribuicao::Encadeada,
        ];
        for d in &boas {
            assert!(validar(d).is_ok(), "{d:?}");
        }
        let ruins = [
            Distribuicao::Fixo { valor: f64::NAN },
            Distribuicao::Fixo { valor: f64::INFINITY },
            Distribuicao::Uniforme { min: 0.8, max: 0.7 },
            Distribuicao::Uniforme { min: 0.7, max: 0.7 },
            Distribuicao::Uniforme { min: f64::NEG_INFINITY, max: 0.7 },
            normal(0.8, 0.0, None, None),
            normal(0.8, -0.1, None, None),
            normal(f64::NAN, 0.1, None, None),
            normal(0.8, f64::INFINITY, None, None),
            normal(0.8, 0.1, Some(0.9), Some(0.7)),
            normal(0.8, 0.1, Some(0.9), Some(0.9)),
            normal(0.8, 0.1, Some(f64::NAN), None),
            // truncamento sem massa: a mais de 6 desvios, de um lado e dos dois
            normal(0.0, 1.0, Some(7.0), None),
            normal(0.0, 1.0, None, Some(-7.0)),
            normal(0.0, 1.0, Some(7.0), Some(8.0)),
            Distribuicao::Triangular { min: 0.6, moda: 0.5, max: 0.8 },
            Distribuicao::Triangular { min: 0.6, moda: 0.9, max: 0.8 },
            Distribuicao::Triangular { min: 0.6, moda: 0.6, max: 0.6 },
            Distribuicao::Triangular { min: 0.6, moda: f64::NAN, max: 0.8 },
        ];
        for d in &ruins {
            let e = validar(d).unwrap_err().to_string();
            assert!(e.starts_with("validation error: entrada_invalida"), "{d:?}: {e}");
        }
        // o limiar da massa: Φ(−5,9) ≈ 1,8·10⁻⁹ passa; Φ(−6,1) ≈ 5,3·10⁻¹⁰ não
        assert!(validar(&normal(0.0, 1.0, None, Some(-5.9))).is_ok());
        assert!(validar(&normal(0.0, 1.0, None, Some(-6.1))).is_err());
    }

    #[test]
    fn faixa_de_cada_distribuicao() {
        assert_eq!(faixa(&Distribuicao::Fixo { valor: 9.81 }), (9.81, 9.81));
        assert_eq!(faixa(&Distribuicao::Uniforme { min: 0.7, max: 0.8 }), (0.7, 0.8));
        assert_eq!(faixa(&Distribuicao::Triangular { min: -3.0, moda: -2.0, max: -1.0 }), (-3.0, -1.0));
        // normal: média ± Z_975·desvio, com os bits da constante de `medida`
        let (lo, hi) = faixa(&normal(68.0, 2.0, None, None));
        assert_eq!((lo.to_bits(), hi.to_bits()), ((68.0 - Z_975 * 2.0).to_bits(), (68.0 + Z_975 * 2.0).to_bits()));
        assert!((lo - 64.080_072).abs() < 1e-6 && (hi - 71.919_928).abs() < 1e-6);
        // truncada: corta só o lado que passa
        assert_eq!(faixa(&normal(9.8, 0.01, Some(9.79), Some(9.83))), (9.79, 9.8 + Z_975 * 0.01));
        assert_eq!(faixa(&normal(0.95, 0.05, None, Some(1.0))), (0.95 - Z_975 * 0.05, 1.0));
        assert_eq!(faixa(&Distribuicao::Encadeada), (f64::NEG_INFINITY, f64::INFINITY));
    }
}
