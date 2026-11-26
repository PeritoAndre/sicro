//! Distribuições de entrada: validação, esperança, incerteza-padrão, faixa e o amostrador por inversa da
//! acumulada (JCGM 101:2008, C.2), um uniforme por amostra. Contrato, (d) D-D. Dono: N1.
//! `phi`, `validar` e `faixa` vêm prontas da emenda da abertura (outros pacotes dependem delas no primeiro
//! dia): não mudam.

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

// AS241, rotina PPND16 (Wichura 1988, Appl. Statist. 37(3):477–484): coeficientes de
// `pesquisa/fontes/as241-statlib.f`, com todos os algarismos do Fortran; índice = grau. `B[0]`, `D[0]` e `F[0]`
// são o `ONE` do denominador.
#[allow(clippy::excessive_precision)]
const A: [f64; 8] = [
    3.387_132_872_796_366_608_0,
    1.331_416_678_917_843_774_5e2,
    1.971_590_950_306_551_442_7e3,
    1.373_169_376_550_946_112_5e4,
    4.592_195_393_154_987_145_7e4,
    6.726_577_092_700_870_085_3e4,
    3.343_057_558_358_812_810_5e4,
    2.509_080_928_730_122_672_7e3,
];
#[allow(clippy::excessive_precision)]
const B: [f64; 8] = [
    1.0,
    4.231_333_070_160_091_125_2e1,
    6.871_870_074_920_579_083_0e2,
    5.394_196_021_424_751_107_7e3,
    2.121_379_430_158_659_586_7e4,
    3.930_789_580_009_271_061_0e4,
    2.872_908_573_572_194_267_4e4,
    5.226_495_278_852_854_561_0e3,
];
#[allow(clippy::excessive_precision)]
const C: [f64; 8] = [
    1.423_437_110_749_683_577_34,
    4.630_337_846_156_545_295_90,
    5.769_497_221_460_691_405_50,
    3.647_848_324_763_204_605_04,
    1.270_458_252_452_368_382_58,
    2.417_807_251_774_506_117_70e-1,
    2.272_384_498_926_918_458_33e-2,
    7.745_450_142_783_414_076_40e-4,
];
#[allow(clippy::excessive_precision)]
const D: [f64; 8] = [
    1.0,
    2.053_191_626_637_758_821_87,
    1.676_384_830_183_803_849_40,
    6.897_673_349_851_000_045_50e-1,
    1.481_039_764_274_800_745_90e-1,
    1.519_866_656_361_645_719_66e-2,
    5.475_938_084_995_344_946_00e-4,
    1.050_750_071_644_416_843_24e-9,
];
#[allow(clippy::excessive_precision)]
const E: [f64; 8] = [
    6.657_904_643_501_103_777_20,
    5.463_784_911_164_114_369_90,
    1.784_826_539_917_291_335_80,
    2.965_605_718_285_048_912_30e-1,
    2.653_218_952_657_612_309_30e-2,
    1.242_660_947_388_078_438_60e-3,
    2.711_555_568_743_487_578_15e-5,
    2.010_334_399_292_288_132_65e-7,
];
#[allow(clippy::excessive_precision)]
const F: [f64; 8] = [
    1.0,
    5.998_322_065_558_879_376_90e-1,
    1.369_298_809_227_358_053_10e-1,
    1.487_536_129_085_061_485_25e-2,
    7.868_691_311_456_132_591_00e-4,
    1.846_318_317_510_054_681_80e-5,
    1.421_511_758_316_445_888_70e-7,
    2.044_263_103_389_939_785_64e-15,
];

/// Polinômio de grau 7 pela regra de Horner, do grau maior para o menor (a ordem do Fortran).
fn horner(c: &[f64; 8], r: f64) -> f64 {
    ((((((c[7] * r + c[6]) * r + c[5]) * r + c[4]) * r + c[3]) * r + c[2]) * r + c[1]) * r + c[0]
}

/// Quantil da normal padrão: algoritmo AS241 (Wichura 1988), rotina PPND16. Fora de (0, 1): `p ≤ 0` → −∞;
/// `p ≥ 1` → +∞; NaN → NaN.
pub fn phi_inv(p: f64) -> f64 {
    if p.is_nan() {
        return f64::NAN;
    }
    if p <= 0.0 {
        return f64::NEG_INFINITY;
    }
    if p >= 1.0 {
        return f64::INFINITY;
    }
    let q = p - 0.5;
    if q.abs() <= 0.425 {
        let r = 0.180625 - q * q;
        return q * horner(&A, r) / horner(&B, r);
    }
    let cauda = if q < 0.0 { p } else { 1.0 - p };
    let r = mat::raiz(-mat::ln(cauda));
    let z = if r <= 5.0 {
        let r = r - 1.6;
        horner(&C, r) / horner(&D, r)
    } else {
        let r = r - 5.0;
        horner(&E, r) / horner(&F, r)
    };
    if q < 0.0 {
        -z
    } else {
        z
    }
}

/// Densidade da normal padrão: φ(z) = exp(−z·z/2) / √(2π).
fn densidade(z: f64) -> f64 {
    mat::exp(-z * z / 2.0) / mat::raiz(2.0 * mat::PI)
}

/// Normal truncada em unidades de desvio: α e β (ausente = infinito), `pa = Φ(α)` e `pb = Φ(β)`.
struct Truncamento {
    alfa: Option<f64>,
    beta: Option<f64>,
    pa: f64,
    pb: f64,
}

impl Truncamento {
    fn novo(media: f64, desvio: f64, min: Option<f64>, max: Option<f64>) -> Self {
        let alfa = min.map(|a| (a - media) / desvio);
        let beta = max.map(|b| (b - media) / desvio);
        Truncamento { alfa, beta, pa: alfa.map_or(0.0, phi), pb: beta.map_or(1.0, phi) }
    }

    /// (φ(α), φ(β), α·φ(α), β·φ(β)), com φ(±∞) = 0 e o produto nulo no infinito.
    fn densidades(&self) -> (f64, f64, f64, f64) {
        let fa = self.alfa.map_or(0.0, densidade);
        let fb = self.beta.map_or(0.0, densidade);
        (fa, fb, self.alfa.map_or(0.0, |a| a * fa), self.beta.map_or(0.0, |b| b * fb))
    }
}

/// Limites de `p` no quantil da truncada: 2⁻⁵³ e 1 − 2⁻⁵³.
const P_MIN: f64 = 1.0 / 9_007_199_254_740_992.0;
const P_MAX: f64 = 1.0 - P_MIN;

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

/// Esperança (o valor central da entrada). `Encadeada`: não tem parâmetro (erro `entrada_invalida`; o motor
/// trata antes).
// CONTRATO: `Result` no lugar do pânico com `Encadeada` (pendência 15 do fecho); nas outras, o mesmo número.
pub fn media(d: &Distribuicao) -> Result<f64> {
    Ok(match *d {
        Distribuicao::Fixo { valor } => valor,
        Distribuicao::Uniforme { min, max } => (min + max) / 2.0,
        Distribuicao::Triangular { min, moda, max } => (min + moda + max) / 3.0,
        Distribuicao::Normal { media, min: None, max: None, .. } => media,
        Distribuicao::Normal { media, desvio, min, max } => {
            let t = Truncamento::novo(media, desvio, min, max);
            let (fa, fb, _, _) = t.densidades();
            media + desvio * (fa - fb) / (t.pb - t.pa)
        }
        Distribuicao::Encadeada => return Err(sem_parametro()),
    })
}

/// Incerteza-padrão (desvio-padrão da distribuição). `Encadeada`: erro, como em `media`.
pub fn desvio(d: &Distribuicao) -> Result<f64> {
    Ok(match *d {
        Distribuicao::Fixo { .. } => 0.0,
        // GUM 4.3.7
        Distribuicao::Uniforme { min, max } => (max - min) / mat::raiz(12.0),
        // a, c, b = min, moda, max; simétrica: meia-largura/√6 (GUM 4.3.9)
        Distribuicao::Triangular { min: a, moda: c, max: b } => {
            let v = (a * a + b * b + c * c - a * b - a * c - b * c) / 18.0;
            // faixa estreita diante do valor (largura abaixo de 10⁻⁷ dele): o cancelamento pode levar `v` abaixo
            // de zero; nunca NaN
            mat::raiz(if v > 0.0 { v } else { 0.0 })
        }
        Distribuicao::Normal { desvio, min: None, max: None, .. } => desvio,
        Distribuicao::Normal { media, desvio, min, max } => {
            let t = Truncamento::novo(media, desvio, min, max);
            let (fa, fb, afa, bfb) = t.densidades();
            let z = t.pb - t.pa;
            let q = (fa - fb) / z;
            let v = 1.0 + (afa - bfb) / z - q * q;
            // truncamento estreito na cauda: o cancelamento pode levar `v` abaixo de zero; nunca NaN
            desvio * mat::raiz(if v > 0.0 { v } else { 0.0 })
        }
        Distribuicao::Encadeada => return Err(sem_parametro()),
    })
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

/// Inversa da acumulada em `u` ∈ (0, 1). `Encadeada`: erro (a amostra vem do cálculo de origem).
pub fn quantil(d: &Distribuicao, u: f64) -> Result<f64> {
    Ok(match *d {
        Distribuicao::Fixo { valor } => valor,
        Distribuicao::Uniforme { min, max } => preso(min + (max - min) * u, Some(min), Some(max)),
        Distribuicao::Triangular { min, moda, max } => {
            let fc = (moda - min) / (max - min);
            let x = if u < fc { min + mat::raiz(u * (max - min) * (moda - min)) } else { max - mat::raiz((1.0 - u) * (max - min) * (max - moda)) };
            preso(x, Some(min), Some(max))
        }
        Distribuicao::Normal { media, desvio, min: None, max: None } => media + desvio * phi_inv(u),
        Distribuicao::Normal { media, desvio, min, max } => {
            let t = Truncamento::novo(media, desvio, min, max);
            let p = preso(t.pa + u * (t.pb - t.pa), Some(P_MIN), Some(P_MAX));
            preso(media + desvio * phi_inv(p), min, max)
        }
        Distribuicao::Encadeada => return Err(sem_parametro()),
    })
}

/// A entrada encadeada não tem parâmetro: a amostra, o centro e a incerteza vêm do cálculo de origem.
fn sem_parametro() -> crate::error::SicroError {
    avisos::erro(codigo::ENTRADA_INVALIDA, "encadeada")
}

/// `x` preso no suporte `[min, max]` (lado ausente = sem limite).
// CONTRATO: o D-D só manda prender a normal truncada. A uniforme e a triangular também ficam presas: com
// |min| muito maior que |max| o arredondamento da conta leva o último sorteio para fora do suporte (triangular
// de −10⁶ a 10⁻³ com a moda no máximo: 10⁻³ + 5·10⁻¹¹). Dentro do suporte o corte não muda um bit.
fn preso(x: f64, min: Option<f64>, max: Option<f64>) -> f64 {
    match (min, max) {
        (Some(a), _) if x < a => a,
        (_, Some(b)) if x > b => b,
        _ => x,
    }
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

    // ---------------------------------------------------------------- N1

    /// Aceite 3: valores de referência do contrato, (d) D-D, a 2·10⁻¹⁵ relativo, e os bits que o AS241 dá em f64
    /// (os mesmos de uma transcrição independente em Python, `statistics.NormalDist().inv_cdf` incluída).
    #[test]
    fn quantil_da_normal_valores_de_referencia() {
        let casos: [(f64, f64, u64); 5] = [
            (0.25, -0.674_489_750_196_081_7, 0xbfe5_956b_8752_8a49),
            (0.9, 1.281_551_565_544_601, 0x3ff4_813c_36e2_6d34),
            (0.975, 1.959_963_984_540_054, 0x3fff_5c03_31ee_ff82),
            (0.001, -3.090_232_306_167_813, 0xc008_b8cb_b720_4470),
            (1e-10, -6.361_340_902_404_056, 0xc019_7203_597a_2154),
        ];
        for (p, esperado, bits) in casos {
            let z = phi_inv(p);
            assert!(((z - esperado) / esperado).abs() < 2e-15, "Φ⁻¹({p}) = {z:e}");
            assert_eq!(z.to_bits(), bits, "Φ⁻¹({p}) = {z:e} = {:#018x}", z.to_bits());
        }
        // simetria exata no miolo (o mesmo polinômio com q de sinal trocado) e nas caudas de p exato
        assert_eq!(phi_inv(0.5), 0.0);
        assert_eq!(phi_inv(0.75), -phi_inv(0.25));
        assert_eq!(phi_inv(0.875), -phi_inv(0.125));
        // as três regiões do algoritmo emendam sem salto: |q| = 0,425 e r = 5 (p = e⁻²⁵)
        for p in [0.075, 0.925, 1.388_794_386_496_402e-11] {
            let (antes, depois) = (phi_inv(p * (1.0 - 1e-9)), phi_inv(p * (1.0 + 1e-9)));
            assert!(antes < phi_inv(p) && phi_inv(p) < depois && depois - antes < 1e-7, "{p}");
        }
    }

    /// Aceite 3: fora de (0, 1).
    #[test]
    fn quantil_da_normal_fora_de_zero_e_um() {
        assert_eq!(phi_inv(0.0), f64::NEG_INFINITY);
        assert_eq!(phi_inv(1.0), f64::INFINITY);
        assert_eq!(phi_inv(-0.5), f64::NEG_INFINITY);
        assert_eq!(phi_inv(1.5), f64::INFINITY);
        assert!(phi_inv(f64::NAN).is_nan());
        assert_eq!((phi_inv(f64::NEG_INFINITY), phi_inv(f64::INFINITY)), (f64::NEG_INFINITY, f64::INFINITY));
        // os extremos que o gerador dá ficam finitos
        let menor = 1.0 / 9_007_199_254_740_992.0;
        assert!(phi_inv(menor) < -8.0 && phi_inv(menor).is_finite());
        assert!(phi_inv(1.0 - menor) > 8.0 && phi_inv(1.0 - menor).is_finite());
    }

    /// Aceite 3: Φ(Φ⁻¹(p)) contra p, com erro relativo a min(p, 1 − p) ≤ 10⁻¹³; acima de 0,5 a conta é na cauda
    /// de cima (Φ(−z) contra 1 − p), senão o erro se esconderia no arredondamento de 1 − 10⁻¹².
    #[test]
    fn ida_e_volta_da_normal() {
        let mut grade: Vec<f64> = (1..1000).map(|j| f64::from(j) / 1000.0).collect();
        let mut p = 1.0;
        for _ in 1..=12 {
            p /= 10.0;
            grade.push(p);
            grade.push(1.0 - p);
        }
        assert_eq!(grade.len(), 999 + 24);
        let mut pior: f64 = 0.0;
        for p in grade {
            let z = phi_inv(p);
            let erro = if p > 0.5 { (phi(-z) - (1.0 - p)).abs() / (1.0 - p) } else { (phi(z) - p).abs() / p };
            assert!(erro <= 1e-13, "p = {p:e}: z = {z:e}, erro relativo {erro:e}");
            pior = pior.max(erro);
        }
        // a conta não é vazia: o erro existe e é da ordem do arredondamento
        assert!(pior > 0.0 && pior < 1e-13, "{pior:e}");
    }

    /// Aceite 3: as somas de conferência do Fortran ("HASH SUM": soma das mantissas dos coeficientes, exata) e
    /// cada constante igual, bit a bit, ao número escrito na fonte.
    #[test]
    fn coeficientes_do_as241_sem_erro_de_transcricao() {
        type Grupo = (&'static str, &'static [(&'static str, &'static str, i32)]);
        // (soma de conferência, [(nome, mantissa, expoente decimal)]), como em `pesquisa/fontes/as241-statlib.f`
        let grupos: [Grupo; 3] = [
            (
                "55.8831928806149014439",
                &[
                    ("A0", "3.3871328727963666080", 0),
                    ("A1", "1.3314166789178437745", 2),
                    ("A2", "1.9715909503065514427", 3),
                    ("A3", "1.3731693765509461125", 4),
                    ("A4", "4.5921953931549871457", 4),
                    ("A5", "6.7265770927008700853", 4),
                    ("A6", "3.3430575583588128105", 4),
                    ("A7", "2.5090809287301226727", 3),
                    ("B1", "4.2313330701600911252", 1),
                    ("B2", "6.8718700749205790830", 2),
                    ("B3", "5.3941960214247511077", 3),
                    ("B4", "2.1213794301586595867", 4),
                    ("B5", "3.9307895800092710610", 4),
                    ("B6", "2.8729085735721942674", 4),
                    ("B7", "5.2264952788528545610", 3),
                ],
            ),
            (
                "49.33206503301610289036",
                &[
                    ("C0", "1.42343711074968357734", 0),
                    ("C1", "4.63033784615654529590", 0),
                    ("C2", "5.76949722146069140550", 0),
                    ("C3", "3.64784832476320460504", 0),
                    ("C4", "1.27045825245236838258", 0),
                    ("C5", "2.41780725177450611770", -1),
                    ("C6", "2.27238449892691845833", -2),
                    ("C7", "7.74545014278341407640", -4),
                    ("D1", "2.05319162663775882187", 0),
                    ("D2", "1.67638483018380384940", 0),
                    ("D3", "6.89767334985100004550", -1),
                    ("D4", "1.48103976427480074590", -1),
                    ("D5", "1.51986665636164571966", -2),
                    ("D6", "5.47593808499534494600", -4),
                    ("D7", "1.05075007164441684324", -9),
                ],
            ),
            (
                "47.52583317549289671629",
                &[
                    ("E0", "6.65790464350110377720", 0),
                    ("E1", "5.46378491116411436990", 0),
                    ("E2", "1.78482653991729133580", 0),
                    ("E3", "2.96560571828504891230", -1),
                    ("E4", "2.65321895265761230930", -2),
                    ("E5", "1.24266094738807843860", -3),
                    ("E6", "2.71155556874348757815", -5),
                    ("E7", "2.01033439929228813265", -7),
                    ("F1", "5.99832206555887937690", -1),
                    ("F2", "1.36929880922735805310", -1),
                    ("F3", "1.48753612908506148525", -2),
                    ("F4", "7.86869131145613259100", -4),
                    ("F5", "1.84631831751005468180", -5),
                    ("F6", "1.42151175831644588870", -7),
                    ("F7", "2.04426310338993978564", -15),
                ],
            ),
        ];
        // os algarismos sem a vírgula: a soma é de inteiros, sem arredondar
        let inteiro = |s: &str| -> u128 { s.replace('.', "").parse().unwrap() };
        let tabela = |nome: &str| -> f64 {
            let grau = usize::from(nome.as_bytes()[1] - b'0');
            match nome.as_bytes()[0] {
                b'A' => A[grau],
                b'B' => B[grau],
                b'C' => C[grau],
                b'D' => D[grau],
                b'E' => E[grau],
                _ => F[grau],
            }
        };
        let mut conferidos = 0;
        for (soma, coeficientes) in grupos {
            let casas = soma.len() - soma.find('.').unwrap();
            assert!(coeficientes.iter().all(|(_, m, _)| m.len() - m.find('.').unwrap() == casas), "{soma}");
            assert_eq!(coeficientes.iter().map(|(_, m, _)| inteiro(m)).sum::<u128>(), inteiro(soma), "HASH SUM {soma}");
            for (nome, mantissa, expoente) in coeficientes {
                let da_fonte: f64 = format!("{mantissa}e{expoente}").parse().unwrap();
                assert_eq!(tabela(nome).to_bits(), da_fonte.to_bits(), "{nome}");
                conferidos += 1;
            }
        }
        assert_eq!(conferidos, 45);
        assert_eq!((B[0], D[0], F[0]), (1.0, 1.0, 1.0));
    }

    /// Média e desvio pela regra do ponto médio sobre os quantis, em `n` pontos.
    fn momentos_pelos_quantis(d: &Distribuicao, n: u32) -> (f64, f64) {
        let (mut s1, mut s2) = (0.0, 0.0);
        for k in 0..n {
            let q = quantil(d, (f64::from(k) + 0.5) / f64::from(n)).unwrap();
            s1 += q;
            s2 += q * q;
        }
        let m = s1 / f64::from(n);
        (m, (s2 / f64::from(n) - m * m).sqrt())
    }

    /// Aceite 4: `media` e `desvio` contra a integração numérica dos quantis (ponto médio, 10⁶ pontos), a 10⁻⁶
    /// relativo. As fórmulas da truncada e da triangular assimétrica não foram conferidas em fonte aberta: este
    /// é o aceite delas.
    #[test]
    fn momentos_contra_a_integracao_dos_quantis() {
        let casos = [
            Distribuicao::Uniforme { min: 0.7, max: 0.8 },
            Distribuicao::Triangular { min: -3.0, moda: -2.0, max: -1.0 },
            Distribuicao::Triangular { min: 0.6, moda: 0.65, max: 0.9 },
            Distribuicao::Triangular { min: 0.6, moda: 0.6, max: 0.8 },
            Distribuicao::Triangular { min: 0.6, moda: 0.8, max: 0.8 },
            // truncada dos dois lados (assimétrica e simétrica) e de um lado só (em cima e embaixo)
            normal(0.8, 0.1, Some(0.75), Some(1.2)),
            normal(9.8, 0.01, Some(9.78), Some(9.83)),
            normal(50.0, 5.0, Some(45.0), Some(55.0)),
            normal(0.95, 0.05, None, Some(1.0)),
            normal(2.0, 1.0, Some(1.0), None),
        ];
        for d in &casos {
            let (m, s) = (media(d).unwrap(), desvio(d).unwrap());
            let (mi, si) = momentos_pelos_quantis(d, 1_000_000);
            assert!((m - mi).abs() <= 1e-6 * mi.abs(), "{d:?}: média {m:e} × integral {mi:e}");
            assert!((s - si).abs() <= 1e-6 * si, "{d:?}: desvio {s:e} × integral {si:e}");
        }
        // fechadas: retangular (GUM 4.3.7) e triangular simétrica (GUM 4.3.9: meia-largura/√6)
        assert!((desvio(&Distribuicao::Uniforme { min: 0.7, max: 0.8 }).unwrap() - 0.1 / 12f64.sqrt()).abs() < 1e-15);
        assert!((desvio(&Distribuicao::Triangular { min: -3.0, moda: -2.0, max: -1.0 }).unwrap() - 1.0 / 6f64.sqrt()).abs() < 1e-15);
        assert_eq!(media(&Distribuicao::Triangular { min: -3.0, moda: -2.0, max: -1.0 }).unwrap(), -2.0);
        // truncada simétrica: a média não sai do lugar; e o desvio encolhe
        let simetrica = normal(50.0, 5.0, Some(45.0), Some(55.0));
        assert!((media(&simetrica).unwrap() - 50.0).abs() < 1e-12 && desvio(&simetrica).unwrap() < 5.0 / 3f64.sqrt());
        // fixo e normal sem truncamento: os próprios parâmetros
        assert_eq!((media(&Distribuicao::Fixo { valor: 9.81 }).unwrap(), desvio(&Distribuicao::Fixo { valor: 9.81 }).unwrap()), (9.81, 0.0));
        assert_eq!((media(&normal(68.0, 2.0, None, None)).unwrap(), desvio(&normal(68.0, 2.0, None, None)).unwrap()), (68.0, 2.0));
        // truncamento longe (20 desvios) não muda os momentos
        let longe = normal(68.0, 2.0, Some(28.0), Some(108.0));
        assert!((media(&longe).unwrap() - 68.0).abs() < 1e-12 && (desvio(&longe).unwrap() - 2.0).abs() < 1e-12);
        // truncamento estreito na cauda de cima (massa 4·10⁻⁹): o cancelamento não vira NaN
        let estreita = normal(0.0, 1.0, Some(3.0), Some(3.000_001));
        assert!(validar(&estreita).is_ok() && desvio(&estreita).unwrap() >= 0.0);
        // nesse caso o radicando ainda sai positivo; na grade de truncamentos estreitos que `validar` aceita (de
        // −5,9 a 5,9 desvios, largura de 10⁻¹² a 0,7) ele sai negativo em centenas: nenhum pode dar NaN
        let mut aceitos = 0;
        for a in -59..60 {
            for passo in [1e-1, 1e-2, 1e-3, 1e-4, 1e-5, 1e-6, 1e-7, 1e-8, 1e-9, 1e-10, 1e-11, 1e-12] {
                for m in [1.0, 2.0, 3.0, 5.0, 7.0] {
                    let alfa = f64::from(a) / 10.0;
                    let d = normal(0.0, 1.0, Some(alfa), Some(alfa + m * passo));
                    if validar(&d).is_ok() {
                        aceitos += 1;
                        let s = desvio(&d).unwrap();
                        assert!((0.0..1.0).contains(&s), "{d:?}: desvio {s:e}");
                    }
                }
            }
        }
        assert!(aceitos > 3000, "{aceitos}");
        // triangular estreita diante do valor (0,2 µm em 1 km): a fórmula do D-D cancela e o radicando sai
        // negativo (−6·10⁻¹²); também não vira NaN
        let estreita = Distribuicao::Triangular { min: 1000.0, moda: 1000.000_000_1, max: 1000.000_000_2 };
        let (a, c, b) = (1000.0_f64, 1000.000_000_1_f64, 1000.000_000_2_f64);
        assert!((a * a + b * b + c * c - a * b - a * c - b * c) < 0.0);
        assert!(validar(&estreita).is_ok() && desvio(&estreita).unwrap() >= 0.0);
        // e a largura que se usa (1 cm em 80 m) não sente o cancelamento: 0,01/√6 a 10⁻⁶
        let d = desvio(&Distribuicao::Triangular { min: 79.99, moda: 80.0, max: 80.01 }).unwrap();
        assert!((d * 6f64.sqrt() / 0.01 - 1.0).abs() < 1e-6, "{d:e}");
    }

    /// Aceite 4: o quantil não decresce com `u` e não sai do suporte, inclusive nos extremos do gerador.
    #[test]
    fn quantil_monotono_e_no_suporte() {
        let menor = 1.0 / 9_007_199_254_740_992.0;
        let casos: [(Distribuicao, f64, f64); 10] = [
            (Distribuicao::Fixo { valor: 9.81 }, 9.81, 9.81),
            (Distribuicao::Uniforme { min: 0.7, max: 0.8 }, 0.7, 0.8),
            (Distribuicao::Uniforme { min: -1e6, max: 1e-3 }, -1e6, 1e-3),
            (Distribuicao::Triangular { min: 0.6, moda: 0.65, max: 0.9 }, 0.6, 0.9),
            (Distribuicao::Triangular { min: 0.6, moda: 0.6, max: 0.8 }, 0.6, 0.8),
            // sem o corte no suporte, o último sorteio desta sai em 10⁻³ + 5·10⁻¹¹
            (Distribuicao::Triangular { min: -1e6, moda: 1e-3, max: 1e-3 }, -1e6, 1e-3),
            (normal(68.0, 2.0, None, None), 68.0 - 2.0 * 8.3, 68.0 + 2.0 * 8.3),
            (normal(0.8, 0.1, Some(0.75), Some(1.2)), 0.75, 1.2),
            (normal(0.95, 0.05, None, Some(1.0)), 0.95 - 0.05 * 8.3, 1.0),
            // truncada longe do centro (massa 2·10⁻⁸ e 10⁻³): o corte no suporte é o que segura
            (normal(0.0, 1.0, Some(5.5), None), 5.5, 9.0),
        ];
        for (d, min, max) in &casos {
            let mut us = vec![menor, 1e-300_f64.max(2.0 * menor), 1e-12, 1e-6];
            us.extend((1..10_000).map(|k| f64::from(k) / 10_000.0));
            us.extend([1.0 - 1e-6, 1.0 - 1e-12, 1.0 - menor]);
            let mut anterior = f64::NEG_INFINITY;
            for u in us {
                let q = quantil(d, u).unwrap();
                assert!(q >= anterior, "{d:?}: quantil decresce em u = {u:e} ({anterior:e} → {q:e})");
                assert!(q >= *min && q <= *max, "{d:?}: quantil({u:e}).unwrap() = {q:e} fora de [{min}, {max}]");
                anterior = q;
            }
        }
        // valores fechados: mediana e pontas
        assert_eq!(quantil(&Distribuicao::Uniforme { min: 0.0, max: 10.0 }, 0.25).unwrap(), 2.5);
        assert_eq!(quantil(&Distribuicao::Triangular { min: 0.0, moda: 1.0, max: 2.0 }, 0.5).unwrap(), 1.0);
        assert_eq!(quantil(&Distribuicao::Triangular { min: 0.0, moda: 1.0, max: 2.0 }, 0.125).unwrap(), 0.5);
        assert_eq!(quantil(&Distribuicao::Triangular { min: 0.0, moda: 1.0, max: 2.0 }, 0.875).unwrap(), 1.5);
        assert_eq!(quantil(&normal(68.0, 2.0, None, None), 0.5).unwrap(), 68.0);
        assert_eq!(quantil(&normal(68.0, 2.0, None, None), 0.975).unwrap().to_bits(), (68.0 + 2.0 * phi_inv(0.975)).to_bits());
        // truncada simétrica: a mediana é a média; truncada de um lado: Φ⁻¹ da probabilidade reescalada
        assert!((quantil(&normal(50.0, 5.0, Some(45.0), Some(55.0)), 0.5).unwrap() - 50.0).abs() < 1e-13);
        let em_cima = quantil(&normal(0.0, 1.0, None, Some(0.0)), 0.5).unwrap();
        assert!((em_cima - phi_inv(0.25)).abs() < 1e-15, "{em_cima:e}");
    }

    /// Aceite 4: a faixa usa os bits de `medida::Z_975`. O `phi_inv(0.975)` do AS241 fica 2 ulp abaixo da
    /// constante: quem trocar um pelo outro muda o último algarismo, e este teste acusa.
    #[test]
    fn faixa_com_os_bits_de_z_975() {
        assert_eq!(Z_975.to_bits(), 0x3fff_5c03_31ee_ff84);
        assert_eq!(phi_inv(0.975).to_bits(), Z_975.to_bits() - 2);
        let (lo, hi) = faixa(&normal(0.0, 1.0, None, None));
        assert_eq!((lo.to_bits(), hi.to_bits()), ((-Z_975).to_bits(), Z_975.to_bits()));
        assert_ne!(hi.to_bits(), phi_inv(0.975).to_bits());
        let (lo, hi) = faixa(&normal(1.0, 1.0, None, None));
        assert_eq!((lo.to_bits(), hi.to_bits()), ((1.0 - Z_975).to_bits(), (1.0 + Z_975).to_bits()));
        assert_ne!(lo.to_bits(), (1.0 - phi_inv(0.975)).to_bits());
    }

    /// Pendência 15 do fecho: a entrada encadeada não tem parâmetro; as três funções devolvem erro, não pânico.
    #[test]
    fn encadeada_da_erro_e_nao_panico() {
        let e = Distribuicao::Encadeada;
        for r in [media(&e), desvio(&e), quantil(&e, 0.5)] {
            assert_eq!(r.unwrap_err().to_string(), "validation error: entrada_invalida: encadeada");
        }
    }
}
