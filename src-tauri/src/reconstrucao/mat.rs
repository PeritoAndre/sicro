//! Fachada de matemática do motor: toda função transcendente passa por aqui, sobre o crate `libm` (Rust puro,
//! porte da musl), para o resultado ser o mesmo bit a bit em Linux e Windows. `f64::ln`, `sin`, `powf` e afins
//! chamam a libm da plataforma e não dão essa garantia. `sqrt` e as quatro operações são exatas no IEEE 754.
//! Dono: abertura (ninguém muda sem o orquestrador).

/// π em f64 (o vizinho mais próximo).
pub const PI: f64 = core::f64::consts::PI;
/// √2 em f64.
pub const RAIZ_DE_2: f64 = core::f64::consts::SQRT_2;

/// Logaritmo natural.
#[inline]
pub fn ln(x: f64) -> f64 {
    libm::log(x)
}

#[inline]
pub fn exp(x: f64) -> f64 {
    libm::exp(x)
}

#[inline]
pub fn sen(x: f64) -> f64 {
    libm::sin(x)
}

#[inline]
pub fn cos(x: f64) -> f64 {
    libm::cos(x)
}

#[inline]
pub fn tan(x: f64) -> f64 {
    libm::tan(x)
}

#[inline]
pub fn asen(x: f64) -> f64 {
    libm::asin(x)
}

#[inline]
pub fn acos(x: f64) -> f64 {
    libm::acos(x)
}

#[inline]
pub fn atan(x: f64) -> f64 {
    libm::atan(x)
}

#[inline]
pub fn atan2(y: f64, x: f64) -> f64 {
    libm::atan2(y, x)
}

/// x elevado a y. Quadrado e cubo se escrevem com a multiplicação.
#[inline]
pub fn pot(x: f64, y: f64) -> f64 {
    libm::pow(x, y)
}

/// Função erro complementar.
#[inline]
pub fn erfc(x: f64) -> f64 {
    libm::erfc(x)
}

/// Raiz quadrada (exata no IEEE 754; está aqui só para o motor ter um nome só).
#[inline]
pub fn raiz(x: f64) -> f64 {
    x.sqrt()
}

#[cfg(test)]
mod testes {
    use super::*;

    /// Diferença em ulps entre dois f64 do mesmo sinal.
    fn ulps(a: f64, b: f64) -> u64 {
        (a.to_bits() as i64 - b.to_bits() as i64).unsigned_abs()
    }

    /// Valores de referência com 17 algarismos (constantes matemáticas conhecidas): a fachada acerta a 1 ulp.
    #[test]
    fn valores_de_referencia() {
        let casos: [(&str, f64, f64); 12] = [
            ("ln 2", ln(2.0), 0.693_147_180_559_945_3),
            ("ln 10", ln(10.0), 2.302_585_092_994_046),
            ("exp 1", exp(1.0), 2.718_281_828_459_045),
            ("sen π/6", sen(PI / 6.0), 0.5),
            ("cos π/3", cos(PI / 3.0), 0.5),
            ("tan π/4", tan(PI / 4.0), 1.0),
            ("asen 0,5", asen(0.5), PI / 6.0),
            ("acos 0,5", acos(0.5), PI / 3.0),
            ("atan 1", atan(1.0), PI / 4.0),
            ("atan2(1, -1)", atan2(1.0, -1.0), 3.0 * PI / 4.0),
            ("2^0,5", pot(2.0, 0.5), RAIZ_DE_2),
            // erfc(1): Abramowitz & Stegun, tab. 7.1 (erf 1 = 0,84270 07929 49715)
            ("erfc 1", erfc(1.0), 0.157_299_207_050_285_13),
        ];
        for (nome, obtido, esperado) in casos {
            assert!(ulps(obtido, esperado) <= 1, "{nome}: {obtido:e} × {esperado:e}");
        }
        assert_eq!(raiz(2.0).to_bits(), RAIZ_DE_2.to_bits());
        assert_eq!(ln(1.0), 0.0);
        assert_eq!(exp(0.0), 1.0);
        assert_eq!(sen(0.0), 0.0);
        assert_eq!(cos(0.0), 1.0);
        assert_eq!(erfc(0.0), 1.0);
    }

    /// Teste de ouro: os bits que o `libm` 0.2.16 dá. Roda igual em Linux e Windows; se um porte ou uma versão
    /// nova do crate mudar um bit, é aqui que aparece.
    #[test]
    fn bits_de_ouro() {
        let casos: [(&str, f64, u64); 12] = [
            ("ln 0,8", ln(0.8), OURO[0]),
            ("exp -1,5", exp(-1.5), OURO[1]),
            ("sen 0,3", sen(0.3), OURO[2]),
            ("cos 0,3", cos(0.3), OURO[3]),
            ("tan 0,3", tan(0.3), OURO[4]),
            ("asen 0,3", asen(0.3), OURO[5]),
            ("acos 0,3", acos(0.3), OURO[6]),
            ("atan 0,06", atan(0.06), OURO[7]),
            ("atan2(3, 4)", atan2(3.0, 4.0), OURO[8]),
            ("1,7^2,3", pot(1.7, 2.3), OURO[9]),
            ("erfc 0,7", erfc(0.7), OURO[10]),
            ("erfc -1,96/√2", erfc(-1.96 / RAIZ_DE_2), OURO[11]),
        ];
        let diferentes: Vec<String> = casos
            .iter()
            .filter(|(_, obtido, bits)| obtido.to_bits() != *bits)
            .map(|(nome, obtido, _)| format!("{nome}: {obtido:e} = {:#018x}", obtido.to_bits()))
            .collect();
        assert!(diferentes.is_empty(), "{diferentes:#?}");
    }

    /// Gravados em 25/11/2026 (Linux x86-64, `libm` 0.2.16). O decimal ao lado é o que estes bits valem; a
    /// abertura conferiu cada um com o valor matemático até o 15º algarismo. Falta rodar no Windows (fecho).
    const OURO: [u64; 12] = [
        0xbfcc_8ff7_c79a_9a20, // ln 0,8 = −0,223 143 551 314 209 7
        0x3fcc_8f87_724b_5c1d, // exp −1,5 = 0,223 130 160 148 429 82
        0x3fd2_e9cd_95ba_ba33, // sen 0,3 = 0,295 520 206 661 339 55
        0x3fee_921d_d42f_09ba, // cos 0,3 = 0,955 336 489 125 606
        0x3fd3_cc2a_44e2_9998, // tan 0,3 = 0,309 336 249 609 623 25
        0x3fd3_8015_9e14_f6ff, // asen 0,3 = 0,304 692 654 015 397 5
        0x3ff4_41f5_ecbe_ef59, // acos 0,3 = 1,266 103 672 779 499 2
        0x3fae_aee7_34b5_dd23, // atan 0,06 = 0,059 928 155 121 207 88
        0x3fe4_978f_a326_9ee1, // atan2(3, 4) = 0,643 501 108 793 284 4
        0x400b_1c0c_46dc_b4ea, // 1,7^2,3 = 3,388 695 291 147 646
        0x3fd4_9ee7_bdd1_d374, // erfc 0,7 = 0,322 198 806 162 581 56
        0x3fff_3337_9d3b_d367, // erfc(−1,96/√2) = 2·Φ(1,96) = 1,950 004 209 703 559
    ];
}
