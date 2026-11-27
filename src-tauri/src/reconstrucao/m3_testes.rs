// Testes do pacote M3 (contrato-f3, (d), (i), (o)): o modelo `momentum_plano` (casos de ouro com a fonte citada,
// sinais por troca de veículos, rotação e espelho, bits, memória, avisos), a frase `conclusao::frase_momentum` e o
// ponta a ponta por `calculo::calcular`. Dono: M3.
//
// Fontes abertas (dossiê, `pesquisa/fontes/`): Gloekler 2022, Figs. 12 e 13 (G1); McNally e Bartlett 2002, Exemplo I
// (G2); OpenStax, University Physics v. 1, seção 9.5, "Traffic Collision" (G3); Johnson 2011, Fig. 2 e eq. 7 (sinal da
// PDOF). Os números de ouro são os de (d), refeitos em `adendos/f3/critica-referencia.py` (Cramer) e, pelo M3, por
// eliminação de Gauss com o referencial girado (relato `adendos/f3/M3-construcao.md`).

use std::path::Path;

use serde_json::Value;

use crate::models::reconstrucao::*;
use crate::reconstrucao::avisos::{self, codigo, falha};
use crate::reconstrucao::biblioteca;
use crate::reconstrucao::calculo::{self, Calculado, Contexto, PedidoCalculo};
use crate::reconstrucao::conclusao::{self, PREFIXO_MESMA_GRANDEZA};
use crate::reconstrucao::formato::{self, MENOS};
use crate::reconstrucao::grandeza;
use crate::reconstrucao::mat;
use crate::reconstrucao::modelo::{ContextoAvisos, Falha, Forma, Modelo};
use crate::reconstrucao::modelos::{self, momentum_plano as pl};
use crate::reconstrucao::modelos::momentum_plano::{
    SEN_DELTA_AVISO, SEN_DELTA_FALHA, X_M1, X_M2, X_PHI1, X_PHI2, X_THETA2, X_VS1, X_VS2, Y_DV1, Y_DV2, Y_EC, Y_PDOF1, Y_PDOF2, Y_V1, Y_V2,
};

const NE: usize = 7;
const NS: usize = 7;
const LB: f64 = 0.453_592_37;
const FT: f64 = 0.3048;
const MPH: f64 = 0.447_04;

fn modelo() -> &'static dyn Modelo {
    modelos::achar(pl::ID, 1).expect("momentum_plano v1")
}

fn forma() -> Forma {
    Forma::nova(&modelo().descricao(), &[]).unwrap()
}

/// Entradas em SI a partir de graus (ângulos), kg e m/s: θ₂, m₁, φ₁, v_s₁, m₂, φ₂, v_s₂.
fn x(t2: f64, m1: f64, p1: f64, vs1: f64, m2: f64, p2: f64, vs2: f64) -> [f64; NE] {
    let g = |v: f64| grandeza::para_si(Unidade::Grau, v);
    let mut x = [f64::NAN; NE];
    (x[X_THETA2], x[X_M1], x[X_PHI1], x[X_VS1], x[X_M2], x[X_PHI2], x[X_VS2]) = (g(t2), m1, g(p1), vs1, m2, g(p2), vs2);
    x
}

fn avaliar(x: &[f64; NE]) -> Result<[f64; NS], Falha> {
    let mut y = [f64::NAN; NS];
    modelo().avaliar(&forma(), x, &mut y)?;
    Ok(y)
}

fn perto(a: f64, b: f64, rel: f64) -> bool {
    (a - b).abs() <= rel * b.abs().max(1e-300)
}

fn graus(y: f64) -> f64 {
    grandeza::de_si(Unidade::Grau, y)
}

fn kmh(y: f64) -> f64 {
    grandeza::de_si(Unidade::KmH, y)
}

/// Velocidade de saída de Gloekler pelo arrasto: √(2·0,7·(9,80665/0,3048)·d)·0,3048, d em pés (P-F3-3: g 32,174 ft/s²).
fn vs_gloekler(d_ft: f64) -> f64 {
    (2.0 * 0.7 * (9.80665 / FT) * d_ft).sqrt() * FT
}

fn g1() -> [f64; NE] {
    x(90.0, 3738.0 * LB, 31.9, vs_gloekler(75.5), 3524.0 * LB, 27.3, vs_gloekler(77.7))
}

fn g9() -> [f64; NE] {
    x(135.0, 1300.0, -20.0, 9.0, 1700.0, 100.0, 6.0)
}

/// O problema direto (velocidades de impacto conhecidas, colisão plástica) dá a saída comum, calculada no teste
/// (crítica A5: os decimais digitados não fecham a 10⁻¹²): (φ em graus, v_s em m/s).
fn saida_comum(m1: f64, m2: f64, t2_graus: f64, v1: f64, v2: f64) -> (f64, f64) {
    let t = t2_graus.to_radians();
    let (px, py) = (m1 * v1 + m2 * v2 * t.cos(), m2 * v2 * t.sin());
    (py.atan2(px).to_degrees(), (px * px + py * py).sqrt() / (m1 + m2))
}

fn raiz() -> std::path::PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/reconstrucao")
}

fn ler(nome: &str) -> Value {
    serde_json::from_str(&std::fs::read_to_string(raiz().join(nome)).unwrap()).unwrap()
}

// ---------------------------------------------------------------------------
// Conferência por fora: o sistema 2×2 em qualquer referencial (θ₁ livre), por eliminação de Gauss com as funções do
// `std`; a PDOF pela projeção de −ΔV nos eixos do veículo (frente, direita).

struct Fora {
    v: [f64; 2],
    dv: [f64; 2],
    pdof: [f64; 2],
    ec: f64,
}

#[allow(clippy::too_many_arguments)]
fn fora(m1: f64, m2: f64, t1: f64, t2: f64, p1: f64, p2: f64, vs1: f64, vs2: f64) -> Fora {
    let (px, py) = (m1 * vs1 * p1.cos() + m2 * vs2 * p2.cos(), m1 * vs1 * p1.sin() + m2 * vs2 * p2.sin());
    let mut a = [[m1 * t1.cos(), m2 * t2.cos(), px], [m1 * t1.sin(), m2 * t2.sin(), py]];
    if a[0][0].abs() < a[1][0].abs() {
        a.swap(0, 1);
    }
    let f = a[1][0] / a[0][0];
    for k in 0..3 {
        a[1][k] -= f * a[0][k];
    }
    let v2 = a[1][2] / a[1][1];
    let v1 = (a[0][2] - a[0][1] * v2) / a[0][0];
    let mut r = Fora { v: [v1, v2], dv: [0.0; 2], pdof: [0.0; 2], ec: (m1 * vs1 * vs1 + m2 * vs2 * vs2) / (m1 * v1 * v1 + m2 * v2 * v2) };
    for (i, (t, p, v, s)) in [(t1, p1, v1, vs1), (t2, p2, v2, vs2)].into_iter().enumerate() {
        let (dx, dy) = (s * p.cos() - v * t.cos(), s * p.sin() - v * t.sin());
        let (fx, fy) = (-dx, -dy);
        let (frente, direita) = (fx * t.cos() + fy * t.sin(), fx * t.sin() - fy * t.cos());
        r.dv[i] = dx.hypot(dy);
        r.pdof[i] = direita.atan2(frente);
    }
    r
}

/// Diferença de dois ângulos (rad), reduzida a [−π, π].
fn dif_angulo(a: f64, b: f64) -> f64 {
    let d = (a - b).rem_euclid(2.0 * std::f64::consts::PI);
    d.min(2.0 * std::f64::consts::PI - d)
}

// ---------------------------------------------------------------------------
// Casos de ouro, (d)

/// G1. Gloekler 2022, Fig. 13 (Mathcad, lido na imagem): "v1 = 99.1 ft/sec", "v1 = 67.5 mph", "v2 = 59.82 ft/sec",
/// "v2 = 40.8 mph". A 10⁻¹² relativo dos valores refeitos (Cramer da crítica e Gauss do M3, `ref.py`, que concordam
/// em todos os algarismos impressos); ΔV, PDOF e r_K a 10⁻⁸ dos seis decimais impressos.
#[test]
fn g1_gloekler_2022() {
    let y = avaliar(&g1()).unwrap();
    assert!(perto(y[Y_V1], 30.196_468_535_2, 2e-12), "{}", y[Y_V1]);
    assert!(perto(y[Y_V2], 18.233_635_030_3, 3e-12), "{}", y[Y_V2]);
    // por fora (Gauss), a 10⁻¹²
    let x = g1();
    let r = fora(x[X_M1], x[X_M2], 0.0, x[X_THETA2], x[X_PHI1], x[X_PHI2], x[X_VS1], x[X_VS2]);
    assert!(perto(y[Y_V1], r.v[0], 1e-12) && perto(y[Y_V2], r.v[1], 1e-12));
    // o arredondamento da fonte
    assert_eq!(format!("{:.1}", y[Y_V1] / FT), "99.1");
    assert_eq!(format!("{:.2}", y[Y_V2] / FT), "59.82");
    assert_eq!(format!("{:.1}", y[Y_V1] / MPH), "67.5");
    assert_eq!(format!("{:.1}", y[Y_V2] / MPH), "40.8");
    assert!(perto(kmh(y[Y_V1]), 108.707_286_73, 1e-10) && perto(kmh(y[Y_V2]), 65.641_086_11, 1e-10));
    assert!(perto(kmh(y[Y_DV1]), 64.037_736, 1e-8) && perto(kmh(y[Y_DV2]), 67.926_520, 1e-8));
    // PDOF com o sinal da fonte (Johnson 2011, eq. 7): o 1 é atingido pela frente-direita, o 2 pela frente-esquerda
    assert!((graus(y[Y_PDOF1]) - 31.873_067).abs() < 1e-6 && (graus(y[Y_PDOF2]) + 58.126_933).abs() < 1e-6, "{y:?}");
    assert!(perto(y[Y_EC], 0.508_039_90, 1e-8));
}

/// G1p: com os v' impressos na Fig. 13 (58,3 e 59,16 ft/s): 99,055985 e 59,812520 ft/s, que arredondam a 99,1 e
/// 59,81 (a fonte imprime 59,82 porque usa o v' sem arredondar).
#[test]
fn g1p_com_os_impressos() {
    let mut x = g1();
    (x[X_VS1], x[X_VS2]) = (58.3 * FT, 59.16 * FT);
    let y = avaliar(&x).unwrap();
    let r = fora(x[X_M1], x[X_M2], 0.0, x[X_THETA2], x[X_PHI1], x[X_PHI2], x[X_VS1], x[X_VS2]);
    assert!(perto(y[Y_V1], r.v[0], 1e-12) && perto(y[Y_V2], r.v[1], 1e-12));
    assert!(perto(y[Y_V1] / FT, 99.055_985, 1e-8) && perto(y[Y_V2] / FT, 59.812_520, 1e-8), "{} {}", y[Y_V1] / FT, y[Y_V2] / FT);
    assert_eq!((format!("{:.1}", y[Y_V1] / FT), format!("{:.2}", y[Y_V2] / FT)), ("99.1".into(), "59.81".into()));
}

/// G2. McNally e Bartlett 2002, Exemplo I: "V2 = 92.4 mph", "V1 = 10.9 mph" (2800 e 755 lb; 100°; saídas a 75° com
/// 20 mph). A conta não depende da unidade de massa (só da razão).
#[test]
fn g2_mcnally_bartlett_exemplo_i() {
    let y = avaliar(&x(100.0, 2800.0, 75.0, 20.0 * MPH, 755.0, 75.0, 20.0 * MPH)).unwrap();
    assert!(perto(y[Y_V1], 4.871_410_795_8, 1e-10) && perto(y[Y_V2], 41.291_565_874_5, 1e-11), "{y:?}");
    assert!(perto(y[Y_V1] / MPH, 10.897_036, 1e-7) && perto(y[Y_V2] / MPH, 92.366_602, 1e-7));
    assert_eq!((format!("{:.1}", y[Y_V1] / MPH), format!("{:.1}", y[Y_V2] / MPH)), ("10.9".into(), "92.4".into()));
    assert!(perto(y[Y_EC], 0.209_925_34, 1e-7));
    let r = fora(2800.0, 755.0, 0.0, 100_f64.to_radians(), 75_f64.to_radians(), 75_f64.to_radians(), 20.0 * MPH, 20.0 * MPH);
    assert!(perto(y[Y_V1], r.v[0], 1e-12) && perto(y[Y_V2], r.v[1], 1e-12));
}

/// G3. OpenStax 9.5, "Traffic Collision" (direto: 1200 kg a 60 km/h para leste, 3000 kg a 40 km/h para o norte,
/// juntos a 9,25 m/s, 59°), invertido; G3p com os impressos (9,25 m/s, 59°) arredonda a 60 e 40 km/h.
#[test]
fn g3_openstax_invertido() {
    let (phi, vs) = ((3000.0_f64 * 40.0).atan2(1200.0 * 60.0).to_degrees(), ((1200.0_f64 * 60.0).powi(2) + (3000.0_f64 * 40.0).powi(2)).sqrt() / 4200.0 / 3.6);
    let y = avaliar(&x(90.0, 1200.0, phi, vs, 3000.0, phi, vs)).unwrap();
    assert!(perto(kmh(y[Y_V1]), 60.0, 1e-12) && perto(kmh(y[Y_V2]), 40.0, 1e-12), "{} {}", kmh(y[Y_V1]), kmh(y[Y_V2]));
    let y = avaliar(&x(90.0, 1200.0, 59.0, 9.25, 3000.0, 59.0, 9.25)).unwrap();
    assert!(perto(kmh(y[Y_V1]), 60.027_687_63, 1e-9) && perto(kmh(y[Y_V2]), 39.961_139_56, 1e-9));
    assert_eq!((format!("{:.0}", kmh(y[Y_V1])), format!("{:.0}", kmh(y[Y_V2]))), ("60".into(), "40".into()));
}

/// G4 (simetria, conta fechada): iguais a 50 km/h em 90°, saída comum a 45°: ΔV 35,355339 km/h cada, PDOF +45° e −45°
/// (o 1 atingido pela direita, o 2 pela esquerda), r_K = 0,5.
#[test]
fn g4_simetria() {
    let vs = 50.0 / 2_f64.sqrt() / 3.6;
    let y = avaliar(&x(90.0, 1500.0, 45.0, vs, 1500.0, 45.0, vs)).unwrap();
    assert!(perto(kmh(y[Y_V1]), 50.0, 1e-12) && perto(kmh(y[Y_V2]), 50.0, 1e-12));
    assert!(perto(kmh(y[Y_DV1]), 25.0 * 2_f64.sqrt(), 1e-12) && perto(kmh(y[Y_DV2]), 25.0 * 2_f64.sqrt(), 1e-12));
    assert!((graus(y[Y_PDOF1]) - 45.0).abs() < 1e-10 && (graus(y[Y_PDOF2]) + 45.0).abs() < 1e-10, "{y:?}");
    assert!(perto(y[Y_EC], 0.5, 1e-12));
}

/// G5 (veículo 2 parado, resposta conhecida): v₁ 60 km/h, v₂ = 0 (|v₂| < 10⁻¹² m/s), PDOF₂ −110° (a força vem de
/// trás-esquerda dele, pela direção de marcha do 1).
#[test]
fn g5_veiculo_parado() {
    let vs = 1200.0 * 60.0 / 2700.0 / 3.6;
    let y = avaliar(&x(70.0, 1200.0, 0.0, vs, 1500.0, 0.0, vs)).unwrap();
    assert!(perto(kmh(y[Y_V1]), 60.0, 1e-12) && y[Y_V2].abs() < 1e-12, "{y:?}");
    assert!((graus(y[Y_PDOF2]) + 110.0).abs() < 1e-9 && graus(y[Y_PDOF1]).abs() < 1e-9, "{y:?}");
}

/// G6 (espelho): todo ângulo com o sinal trocado dá as mesmas velocidades, ΔV e r_K bit a bit e a PDOF com o sinal
/// trocado (G1, G4, G9, G10 e um com θ₂ e φ₁ perto de ±180°).
#[test]
fn g6_espelho_bit_a_bit() {
    let vs = 50.0 / 2_f64.sqrt() / 3.6;
    let (phi, v10) = saida_comum(1100.0, 1600.0, -60.0, 70.0 / 3.6, 40.0 / 3.6);
    let casos = [g1(), x(90.0, 1500.0, 45.0, vs, 1500.0, 45.0, vs), g9(), x(-60.0, 1100.0, phi, v10, 1600.0, phi, v10), x(165.0, 1500.0, -160.0, 10.0, 1500.0, 30.0, 10.0)];
    for x0 in casos {
        let mut xe = x0;
        for i in [X_THETA2, X_PHI1, X_PHI2] {
            xe[i] = -xe[i];
        }
        let (a, b) = (avaliar(&x0).unwrap(), avaliar(&xe).unwrap());
        for j in [Y_V1, Y_V2, Y_DV1, Y_DV2, Y_EC] {
            assert_eq!(a[j].to_bits(), b[j].to_bits(), "{j}: {a:?} × {b:?}");
        }
        for j in [Y_PDOF1, Y_PDOF2] {
            assert!(dif_angulo(a[j], -b[j]) < 1e-12, "{j}: {} × {}", a[j], b[j]);
        }
    }
}

/// G7 (contrato-f3, (e)): θ₂ = 9,9° falha (`quase_colinear`), 10,1° calcula; o mesmo perto de 180° e com θ₂ negativo.
/// E o caso exato: θ₂ em que `mat::sen` dá exatamente `SEN_DELTA_FALHA` calcula (o limiar é estrito).
#[test]
fn g7_quase_colinear() {
    let caso = |t2: f64| avaliar(&x(t2, 1500.0, 5.0, 10.0, 1500.0, 5.0, 10.0));
    for t2 in [9.9, 170.1, -9.9, -170.1] {
        assert_eq!(caso(t2).unwrap_err(), Falha(falha::QUASE_COLINEAR), "{t2}");
    }
    let vs = 9.0;
    for t2 in [10.1_f64, -10.1] {
        assert!(t2.to_radians().sin().abs() > SEN_DELTA_FALHA);
        assert!(avaliar(&x(t2, 1500.0, t2 / 2.0, vs, 1500.0, t2 / 2.0, vs)).is_ok(), "{t2}");
    }
    // o θ₂ (f64) cujo seno pela fachada é o limiar exato
    let base = mat::asen(SEN_DELTA_FALHA);
    let exato = (-64_i64..=64).map(|k| f64::from_bits((base.to_bits() as i64 + k) as u64)).find(|t| mat::sen(*t) == SEN_DELTA_FALHA).expect("θ₂ exato");
    let mut xx = x(10.0, 1500.0, 5.0, 9.0, 1500.0, 5.0, 9.0);
    xx[X_THETA2] = exato;
    assert!(avaliar(&xx).is_ok(), "{exato}");
    xx[X_THETA2] = f64::from_bits(exato.to_bits() - 1);
    assert!(mat::sen(xx[X_THETA2]) < SEN_DELTA_FALHA);
    assert_eq!(avaliar(&xx).unwrap_err(), Falha(falha::QUASE_COLINEAR));
}

/// G8 (crítica A1): G1 com φ₂ = −27,3° calcula. v₂ = 1,6929566204 m/s (6,09 km/h); v₁, ΔV₁, ΔV₂, PDOF₁ e PDOF₂ iguais
/// aos do G1 a 10⁻¹²; r_K 0,68065684. O sinal trocado de φ₂ passa pela conta (a figura de direções é a conferência).
#[test]
fn g8_sinal_trocado_de_phi2_calcula() {
    let mut x8 = g1();
    x8[X_PHI2] = -x8[X_PHI2];
    let (a, b) = (avaliar(&g1()).unwrap(), avaliar(&x8).unwrap());
    assert!(perto(b[Y_V2], 1.692_956_620_4, 1e-10) && perto(kmh(b[Y_V2]), 6.094_643_83, 1e-9), "{b:?}");
    for j in [Y_V1, Y_DV1, Y_DV2] {
        assert!(perto(b[j], a[j], 1e-12), "{j}: {} × {}", b[j], a[j]);
    }
    for j in [Y_PDOF1, Y_PDOF2] {
        assert!((b[j] - a[j]).abs() <= 1e-12 * a[j].abs(), "{j}: {} × {}", b[j], a[j]);
    }
    assert!(perto(b[Y_EC], 0.680_656_84, 1e-8) && b[Y_EC] < 1.0);
}

/// G8b: φ₁ trocado e θ₂ trocado (G1) → `velocidade_negativa` (v₂ = −1,6930 e −18,2336 m/s).
#[test]
fn g8b_sinal_trocado_recusado() {
    let mut a = g1();
    a[X_PHI1] = -a[X_PHI1];
    let mut b = g1();
    b[X_THETA2] = -b[X_THETA2];
    for x in [a, b] {
        assert_eq!(avaliar(&x).unwrap_err(), Falha(falha::VELOCIDADE_NEGATIVA));
        let r = fora(x[X_M1], x[X_M2], 0.0, x[X_THETA2], x[X_PHI1], x[X_PHI2], x[X_VS1], x[X_VS2]);
        assert!(r.v[1] < 0.0 && r.v[0] > 0.0, "{:?}", r.v);
    }
}

/// G9 (crítica, quadrantes diferentes): v₁ 11,7435351191, v₂ 5,0274488568 m/s; ΔV 16,209988 e 12,395873 km/h; PDOF
/// −43,127081° e −88,127081°; r_K 0,74915058; espelhado, as mesmas velocidades e a PDOF com sinal trocado.
#[test]
fn g9_quadrantes() {
    let y = avaliar(&g9()).unwrap();
    assert!(perto(y[Y_V1], 11.743_535_119_1, 1e-9) && perto(y[Y_V2], 5.027_448_856_8, 1e-9), "{y:?}");
    assert!(perto(kmh(y[Y_DV1]), 16.209_988, 1e-7) && perto(kmh(y[Y_DV2]), 12.395_873, 1e-7));
    assert!((graus(y[Y_PDOF1]) + 43.127_081).abs() < 1e-6 && (graus(y[Y_PDOF2]) + 88.127_081).abs() < 1e-6);
    assert!(perto(y[Y_EC], 0.749_150_58, 1e-8));
    let e = avaliar(&x(-135.0, 1300.0, 20.0, 9.0, 1700.0, -100.0, 6.0)).unwrap();
    assert!(perto(e[Y_V1], y[Y_V1], 1e-12) && perto(e[Y_V2], y[Y_V2], 1e-12));
    assert!((graus(e[Y_PDOF1]) - 43.127_081).abs() < 1e-6 && (graus(e[Y_PDOF2]) - 88.127_081).abs() < 1e-6);
}

/// G10 (crítica, ida e volta com θ₂ negativo): 70 e 40 km/h a −60°, saída comum calculada no teste; e o mesmo com
/// θ₂ = −60° ± 360° (o domínio vai a ±2π: a redução da PDOF tem de valer aí).
#[test]
fn g10_ida_e_volta_com_theta_negativo() {
    let (phi, vs) = saida_comum(1100.0, 1600.0, -60.0, 70.0 / 3.6, 40.0 / 3.6);
    let y = avaliar(&x(-60.0, 1100.0, phi, vs, 1600.0, phi, vs)).unwrap();
    assert!(perto(kmh(y[Y_V1]), 70.0, 1e-12) && perto(kmh(y[Y_V2]), 40.0, 1e-12), "{} {}", kmh(y[Y_V1]), kmh(y[Y_V2]));
    assert!(perto(kmh(y[Y_DV1]), 36.046_000, 1e-6) && perto(kmh(y[Y_DV2]), 24.781_625, 1e-6));
    assert!((graus(y[Y_PDOF1]) + 34.715_004).abs() < 1e-5 && (graus(y[Y_PDOF2]) - 85.284_996).abs() < 1e-5);
    assert!(perto(y[Y_EC], 0.696_622_41, 1e-6));
    for volta in [300.0, -420.0] {
        // θ₂ ± 360° (e φ junto, para os dois ficarem no domínio de ±360°)
        let z = avaliar(&x(volta, 1100.0, phi, vs, 1600.0, phi, vs)).unwrap();
        assert!(perto(z[Y_V1], y[Y_V1], 1e-12) && perto(z[Y_V2], y[Y_V2], 1e-12), "{volta}");
        for j in [Y_PDOF1, Y_PDOF2] {
            assert!(z[j] > -mat::PI && z[j] <= mat::PI && (z[j] - y[j]).abs() < 1e-12, "{volta} {j}: {} × {}", z[j], y[j]);
        }
    }
}

/// A PDOF fica em (−π, π] em toda a faixa de θ₂ (±2π) e de φ: θ₂ − atan2 chega perto de ±3π, onde uma soma de 2π
/// só não basta (crítica A2).
#[test]
fn pdof_reduzida_em_toda_a_faixa() {
    let mut n = 0;
    for t in (-35..=35).map(|k| f64::from(k) * 10.0) {
        for p in (-35..=35).map(|k| f64::from(k) * 10.0) {
            let Ok(y) = avaliar(&x(t, 1000.0, p, 6.0, 1300.0, -p / 2.0, 4.0)) else { continue };
            for j in [Y_PDOF1, Y_PDOF2] {
                assert!(y[j] > -mat::PI && y[j] <= mat::PI, "θ₂ {t}, φ {p}: {}", y[j]);
            }
            n += 1;
        }
    }
    assert!(n > 500, "{n}");
}

/// Sinais por caminho independente: troca dos veículos (a referência passa a ser a aproximação do 2: θ₂' = −θ₂,
/// φ₁' = φ₂ − θ₂, φ₂' = φ₁ − θ₂) troca as velocidades, os ΔV e as PDOF (medidas no próprio veículo) e mantém r_K;
/// e o referencial girado (θ₁ ≠ 0) na conta por fora dá as mesmas velocidades, ΔV e PDOF, numa grade.
#[test]
fn troca_de_veiculos_e_referencial_girado() {
    let mut conferidos = 0;
    for t2 in [-150.0, -100.0, -45.0, 30.0, 90.0, 135.0] {
        for p1 in [-160.0, -60.0, 0.0, 40.0, 120.0] {
            for p2 in [-130.0, -20.0, 50.0, 100.0, 170.0] {
                for (m1, m2) in [(1000.0, 1000.0), (300.0, 9000.0), (2500.0, 900.0)] {
                    let x0 = x(t2, m1, p1, 7.0, m2, p2, 11.0);
                    let Ok(a) = avaliar(&x0) else { continue };
                    let xt = x(-t2, m2, p2 - t2, 11.0, m1, p1 - t2, 7.0);
                    let b = avaliar(&xt).unwrap();
                    for (j, k) in [(Y_V1, Y_V2), (Y_V2, Y_V1), (Y_DV1, Y_DV2), (Y_DV2, Y_DV1)] {
                        assert!(perto(b[j], a[k], 1e-9), "troca {t2} {p1} {p2}: {j} {} × {}", b[j], a[k]);
                    }
                    assert!(perto(b[Y_EC], a[Y_EC], 1e-9));
                    assert!(dif_angulo(b[Y_PDOF1], a[Y_PDOF2]) < 1e-9 && dif_angulo(b[Y_PDOF2], a[Y_PDOF1]) < 1e-9, "troca {t2} {p1} {p2}");
                    for alfa in [0.0_f64, 37.0, -123.0, 200.0] {
                        let r = |g: f64| (g + alfa).to_radians();
                        let f = fora(m1, m2, r(0.0), r(t2), r(p1), r(p2), 7.0, 11.0);
                        for (i, (jv, jd, jp)) in [(Y_V1, Y_DV1, Y_PDOF1), (Y_V2, Y_DV2, Y_PDOF2)].into_iter().enumerate() {
                            let escala = a[Y_V1].max(a[Y_V2]).max(1.0);
                            assert!((a[jv] - f.v[i]).abs() < 1e-9 * escala, "α {alfa}, {t2} {p1} {p2}: v{i} {} × {}", a[jv], f.v[i]);
                            assert!((a[jd] - f.dv[i]).abs() < 1e-9 * escala);
                            assert!(f.dv[i] < 1e-9 || dif_angulo(a[jp], f.pdof[i]) < 1e-7, "α {alfa}: PDOF {i} {} × {}", a[jp], f.pdof[i]);
                        }
                        assert!(perto(a[Y_EC], f.ec, 1e-9));
                    }
                    conferidos += 1;
                }
            }
        }
    }
    assert!(conferidos > 100, "{conferidos}");
}

/// Um veículo não troca quantidade de movimento (saída = aproximação): ΔV 0 e PDOF 0 (o caso degenerado de (d)).
#[test]
fn pdof_sem_troca_e_zero() {
    // os dois seguem como vinham: v₁ = v_s₁ na direção 0, v₂ = v_s₂ na direção θ₂
    let y = avaliar(&x(60.0, 1000.0, 0.0, 10.0, 1200.0, 60.0, 8.0)).unwrap();
    assert!(perto(y[Y_V1], 10.0, 1e-12) && perto(y[Y_V2], 8.0, 1e-12), "{y:?}");
    assert!(y[Y_DV1] < 1e-12 && y[Y_DV2] < 1e-12);
    // dx e dy podem não sair exatamente 0 em f64; com 0 exato a PDOF é 0
    let y = avaliar(&x(90.0, 1000.0, 0.0, 10.0, 1200.0, 90.0, 0.0)).unwrap();
    assert_eq!((y[Y_DV1], y[Y_PDOF1]), (0.0, 0.0));
}

/// `avaliar` é pura: as mesmas entradas dão os mesmos bits; e é, bit a bit, a conta de (d) reescrita pela fachada na
/// ordem escrita, enquanto a conta pelo `std` fica perto (só a fachada dá bits iguais em Linux e Windows).
#[test]
fn avaliar_pura_e_pela_fachada_na_ordem_escrita() {
    use mat::{atan2, cos, raiz, sen};
    for x0 in [g1(), g9(), x(-60.0, 1100.0, -20.0, 15.0, 1600.0, -40.0, 9.0), x(160.0, 200.0, 100.0, 3.0, 30000.0, 120.0, 0.4)] {
        let (a, b) = (avaliar(&x0).unwrap(), avaliar(&x0).unwrap());
        assert_eq!(a.map(f64::to_bits), b.map(f64::to_bits));
        let (t2, m1, p1, vs1, m2, p2, vs2) = (x0[X_THETA2], x0[X_M1], x0[X_PHI1], x0[X_VS1], x0[X_M2], x0[X_PHI2], x0[X_VS2]);
        let s = sen(t2);
        let v1 = (m1 * vs1 * sen(t2 - p1) + m2 * vs2 * sen(t2 - p2)) / (m1 * s);
        let v2 = (m1 * vs1 * sen(p1) + m2 * vs2 * sen(p2)) / (m2 * s);
        let (dx1, dy1) = (vs1 * cos(p1) - v1, vs1 * sen(p1));
        let (dx2, dy2) = (vs2 * cos(p2) - v2 * cos(t2), vs2 * sen(p2) - v2 * sen(t2));
        let red = |d: f64| {
            let a = d - 2.0 * mat::PI * (d / (2.0 * mat::PI)).round();
            if a <= -mat::PI {
                a + 2.0 * mat::PI
            } else {
                a
            }
        };
        let ec = (m1 * vs1 * vs1 + m2 * vs2 * vs2) / (m1 * v1 * v1 + m2 * v2 * v2);
        let esperado = [ec, v1, raiz(dx1 * dx1 + dy1 * dy1), red(0.0 - atan2(-dy1, -dx1)), v2, raiz(dx2 * dx2 + dy2 * dy2), red(t2 - atan2(-dy2, -dx2))];
        assert_eq!(a.map(f64::to_bits), esperado.map(f64::to_bits), "{x0:?}");
        let v1s = (m1 * vs1 * (t2 - p1).sin() + m2 * vs2 * (t2 - p2).sin()) / (m1 * t2.sin());
        assert!(perto(v1s, a[Y_V1], 1e-13));
    }
}

/// Fora do domínio: velocidades nulas (r_K sem denominador) → `nao_finito`.
#[test]
fn sem_energia_antes_nao_finito() {
    assert_eq!(avaliar(&x(90.0, 1000.0, 10.0, 0.0, 1000.0, 20.0, 0.0)).unwrap_err(), Falha(falha::NAO_FINITO));
}

// ---------------------------------------------------------------------------
// Memória

fn campos(p: &PassoMemoria) -> [&str; 6] {
    [&p.simbolo, &p.descricao, &p.expressao, &p.substituido, &p.resultado, &p.typst]
}

fn casas_fixas(x: &[f64; NE]) -> [i32; NS] {
    let y = avaliar(x).unwrap();
    let un = [Unidade::Pct, Unidade::KmH, Unidade::KmH, Unidade::Grau, Unidade::KmH, Unidade::KmH, Unidade::Grau];
    std::array::from_fn(|j| formato::casas_do_valor(grandeza::de_si(un[j], y[j]), 0.0))
}

/// G1 sem incerteza: os sete passos de (d), caractere a caractere. ΔV₁ com três casas (64,038 km/h): com a quarta, o
/// refeito pelos impressos fica a 2 unidades dela (crítica A11: 64,0379 × 64,0377) e o teto corta; ΔV₂ fecha com seis
/// significativos (67,9265).
#[test]
fn memoria_de_g1_com_os_textos_do_contrato() {
    let x = g1();
    let casas = casas_fixas(&x);
    assert_eq!((casas[Y_V1], casas[Y_V2]), (1, 2));
    let passos = modelo().memoria(&forma(), &x, &casas).unwrap();
    let esperado: [[&str; 6]; 7] = [
        [
            "v₁",
            "Velocidade no impacto · Veículo 1",
            "v₁ = [m₁·v_s₁·sen(θ₂ − φ₁) + m₂·v_s₂·sen(θ₂ − φ₂)] / (m₁·sen θ₂)",
            "v₁ = [1695,53 × 17,7748 × sen(90° − 31,9°) + 1598,46 × 18,0319 × sen(90° − 27,3°)] / (1695,53 × sen 90°)",
            "30,1965 m/s",
            r#"v_1 &= [m_1 v_(s,1) op("sen")(theta_2 - phi_1) + m_2 v_(s,2) op("sen")(theta_2 - phi_2)] / (m_1 op("sen") theta_2) \ &= ["1695,53" times "17,7748" times op("sen")("90°" - "31,9°") + "1598,46" times "18,0319" times op("sen")("90°" - "27,3°")] / ("1695,53" times op("sen")("90°")) \ &= "30,1965 m/s""#,
        ],
        [
            "v₂",
            "Velocidade no impacto · Veículo 2",
            "v₂ = (m₁·v_s₁·sen φ₁ + m₂·v_s₂·sen φ₂) / (m₂·sen θ₂)",
            "v₂ = (1695,53 × 17,7748 × sen 31,9° + 1598,46 × 18,0319 × sen 27,3°) / (1598,46 × sen 90°)",
            "18,2336 m/s",
            r#"v_2 &= (m_1 v_(s,1) op("sen") phi_1 + m_2 v_(s,2) op("sen") phi_2) / (m_2 op("sen") theta_2) \ &= ("1695,53" times "17,7748" times op("sen")("31,9°") + "1598,46" times "18,0319" times op("sen")("27,3°")) / ("1598,46" times op("sen")("90°")) \ &= "18,2336 m/s""#,
        ],
        ["v₁", "Velocidade no impacto · Veículo 1", "v₁ [km/h] = 3,6·v₁ [m/s]", "v₁ = 3,6 × 30,1965", "108,7 km/h", r#"v_1 = "3,6" times "30,1965" = "108,7 km/h""#],
        ["v₂", "Velocidade no impacto · Veículo 2", "v₂ [km/h] = 3,6·v₂ [m/s]", "v₂ = 3,6 × 18,2336", "65,64 km/h", r#"v_2 = "3,6" times "18,2336" = "65,64 km/h""#],
        [
            "ΔV₁",
            "Variação de velocidade (ΔV) · Veículo 1",
            "ΔV₁ [km/h] = 3,6·√[(v_s₁·cos φ₁ − v₁)² + (v_s₁·sen φ₁)²]",
            "ΔV₁ = 3,6 × √[(17,7748 × cos 31,9° − 30,1965)² + (17,7748 × sen 31,9°)²]",
            "64,038 km/h",
            r#"Δ V_1 &= "3,6" sqrt((v_(s,1) cos phi_1 - v_1)^2 + (v_(s,1) op("sen") phi_1)^2) \ &= "3,6" times sqrt(("17,7748" times cos("31,9°") - "30,1965")^2 + ("17,7748" times op("sen")("31,9°"))^2) \ &= "64,038 km/h""#,
        ],
        [
            "ΔV₂",
            "Variação de velocidade (ΔV) · Veículo 2",
            "ΔV₂ [km/h] = 3,6·√[(v_s₂·cos φ₂ − v₂·cos θ₂)² + (v_s₂·sen φ₂ − v₂·sen θ₂)²]",
            "ΔV₂ = 3,6 × √[(18,0319 × cos 27,3° − 18,2336 × cos 90°)² + (18,0319 × sen 27,3° − 18,2336 × sen 90°)²]",
            "67,9265 km/h",
            r#"Δ V_2 &= "3,6" sqrt((v_(s,2) cos phi_2 - v_2 cos theta_2)^2 + (v_(s,2) op("sen") phi_2 - v_2 op("sen") theta_2)^2) \ &= "3,6" times sqrt(("18,0319" times cos("27,3°") - "18,2336" times cos("90°"))^2 + ("18,0319" times op("sen")("27,3°") - "18,2336" times op("sen")("90°"))^2) \ &= "67,9265 km/h""#,
        ],
        [
            "r_K",
            "Energia cinética depois / antes",
            "r_K = (m₁·v_s₁² + m₂·v_s₂²)/(m₁·v₁² + m₂·v₂²)",
            "r_K = (1695,53 × 17,7748² + 1598,46 × 18,0319²)/(1695,53 × 30,1965² + 1598,46 × 18,2336²)",
            "50,804 %",
            r#"r_K &= (m_1 v_(s,1)^2 + m_2 v_(s,2)^2) / (m_1 v_1^2 + m_2 v_2^2) \ &= ("1695,53" times "17,7748"^2 + "1598,46" times "18,0319"^2) / ("1695,53" times "30,1965"^2 + "1598,46" times "18,2336"^2) \ &= "50,804 %""#,
        ],
    ];
    assert_eq!(passos.iter().map(campos).collect::<Vec<_>>(), esperado);
    // com as casas da incerteza (uma casa em km/h), o km/h segue o destaque
    let mut c = casas;
    (c[Y_V1], c[Y_V2]) = (1, 1);
    let p = modelo().memoria(&forma(), &x, &c).unwrap();
    assert_eq!((p[2].resultado.as_str(), p[3].resultado.as_str()), ("108,7 km/h", "65,6 km/h"));
}

/// Ângulos negativos (G9 e G10): U+2212, parênteses no seno da diferença e no ângulo isolado, nenhum hífen.
#[test]
fn memoria_com_angulos_negativos() {
    let xa = g9();
    let p = modelo().memoria(&forma(), &xa, &casas_fixas(&xa)).unwrap();
    assert_eq!(p[0].substituido, format!("v₁ = [1300 × 9 × sen(135° − ({MENOS}20°)) + 1700 × 6 × sen(135° − 100°)] / (1300 × sen 135°)"));
    assert_eq!(p[1].substituido, format!("v₂ = (1300 × 9 × sen({MENOS}20°) + 1700 × 6 × sen 100°) / (1700 × sen 135°)"));
    assert!(p[0].typst.contains(&format!(r#"op("sen")("135°" - ("{MENOS}20°"))"#)), "{}", p[0].typst);
    let (phi, vs) = saida_comum(1100.0, 1600.0, -60.0, 70.0 / 3.6, 40.0 / 3.6);
    let xb = x(-60.0, 1100.0, phi, vs, 1600.0, phi, vs);
    let p = modelo().memoria(&forma(), &xb, &casas_fixas(&xb)).unwrap();
    assert!(p[1].substituido.ends_with(&format!("/ (1600 × sen({MENOS}60°))")), "{}", p[1].substituido);
    assert!(p.iter().all(|q| !q.substituido.contains('-') && !q.resultado.contains('-')));
    assert_eq!((p[2].resultado.as_str(), p[3].resultado.as_str()), ("70,00 km/h", "40,00 km/h"));
}

/// Cada `typst` da memória (G1, G5, G8, G9, G10, massas muito diferentes) e a fórmula do modelo compilam no gerador
/// do relatório, em PDF comum e em PDF/A-2b, sem aviso; os números aparecem no texto extraído.
#[test]
fn typst_da_memoria_compila_no_relatorio() {
    use crate::relatorio_pdf::{self, Entrada, Modelo as ModeloPdf};
    use chrono::TimeZone;
    let desc = modelo().descricao();
    let mut equacoes = vec![serde_json::json!({ "typst": desc.formula_typst, "alt": desc.formula })];
    let vs5 = 1200.0 * 60.0 / 2700.0 / 3.6;
    let mut g8 = g1();
    g8[X_PHI2] = -g8[X_PHI2];
    let (phi, vs) = saida_comum(1100.0, 1600.0, -60.0, 70.0 / 3.6, 40.0 / 3.6);
    let casos = [g1(), x(70.0, 1200.0, 0.0, vs5, 1500.0, 0.0, vs5), g8, g9(), x(-60.0, 1100.0, phi, vs, 1600.0, phi, vs), x(30.0, 100.0, -170.0, 2.0, 40000.0, 10.0, 0.5)];
    for x in &casos {
        for p in modelo().memoria(&forma(), x, &casas_fixas(x)).unwrap() {
            equacoes.push(serde_json::json!({ "typst": p.typst, "alt": format!("{} = {}", p.substituido, p.resultado) }));
        }
    }
    assert_eq!(equacoes.len(), 1 + 7 * casos.len());
    let entrada = |pdf_a: bool| Entrada {
        modelo: ModeloPdf::Reconstrucao,
        dados: serde_json::json!({
            "esquema": super::relatorio::ESQUEMA_RELATORIO, "equacoes": equacoes, "barras": [],
            "calculo": ler("calculo-forma.json"), "modelos": ler("modelos.json"), "catalogo": [],
        }),
        arquivos: vec![],
        momento: chrono::Utc.with_ymd_and_hms(2026, 11, 27, 14, 0, 0).unwrap(),
        ident: "teste".into(),
        pdf_a,
    };
    for pdf_a in [false, true] {
        let saida = relatorio_pdf::gerar(&entrada(pdf_a)).expect("fórmulas da memória");
        assert!(saida.avisos.is_empty(), "pdf_a = {pdf_a}: {:?}", saida.avisos);
    }
    let texto = relatorio_pdf::texto(&entrada(false)).unwrap();
    for t in ["30,1965 m/s", "18,2336 m/s", "64,038 km/h", "50,804 %", &format!("{MENOS}20°"), &format!("{MENOS}60°")] {
        assert!(texto.contains(t), "{t}");
    }
}

/// Os números impressos num texto da memória, na ordem ("−20", "1695,53"…); "−" seguido de espaço é operador.
fn numeros(texto: &str) -> Vec<&str> {
    let cs: Vec<(usize, char)> = texto.char_indices().collect();
    let digito = |k: usize| cs.get(k).is_some_and(|(_, c)| c.is_ascii_digit());
    let (mut saida, mut i) = (Vec::new(), 0);
    while i < cs.len() {
        // índices subscritos (v₁) não são dígitos ASCII
        if digito(i) || (cs[i].1 == MENOS && digito(i + 1)) {
            let mut j = i + 1;
            while digito(j) || (cs.get(j).is_some_and(|(_, c)| *c == ',') && digito(j + 1)) {
                j += 1;
            }
            saida.push(&texto[cs[i].0..cs.get(j).map_or(texto.len(), |(p, _)| *p)]);
            i = j;
        } else {
            i += 1;
        }
    }
    saida
}

fn le(t: &str) -> f64 {
    t.replace(MENOS, "-").replace(',', ".").parse().unwrap_or_else(|_| panic!("não é número: {t:?}"))
}

fn sem(t: &str, sufixo: &str) -> String {
    t.strip_suffix(sufixo).unwrap_or_else(|| panic!("{t} sem {sufixo}")).to_string()
}

/// Casas decimais de um número impresso ("30,1965" → 4; "1700" → 0).
fn casas_de(t: &str) -> i32 {
    t.split_once(',').map_or(0, |(_, d)| d.len() as i32)
}

/// Os textos dos ângulos como a memória os escreve: "sen 31,9°", "sen(−20°)".
fn trig(f: &str, g: &str) -> String {
    if g.starts_with(MENOS) {
        format!("{f}({g}°)")
    } else {
        format!("{f} {g}°")
    }
}

fn dif(a: &str, b: &str) -> String {
    if b.starts_with(MENOS) {
        format!("({a}° − ({b}°))")
    } else {
        format!("({a}° − {b}°)")
    }
}

/// Refaz os sete passos só com os números impressos e a calculadora (`std`, graus): confere a forma do texto, que o
/// resultado de um passo é o número substituído nos seguintes e devolve (refeito, impresso sem unidade) de cada um.
fn refazer(p: &[PassoMemoria]) -> [(f64, String); 7] {
    let [p1, p2, p3, p4, p5, p6, p7] = p else { panic!("{} passos", p.len()) };
    let [m1, vs1, th, p1g, m2, vs2, th2, p2g, m1b, th3] = numeros(&p1.substituido)[..] else { panic!("{}", p1.substituido) };
    assert_eq!((th, th2, th3, m1b), (th, th, th, m1));
    assert_eq!(p1.substituido, format!("v₁ = [{m1} × {vs1} × sen{} + {m2} × {vs2} × sen{}] / ({m1} × {})", dif(th, p1g), dif(th, p2g), trig("sen", th)));
    assert_eq!(p2.substituido, format!("v₂ = ({m1} × {vs1} × {} + {m2} × {vs2} × {}) / ({m2} × {})", trig("sen", p1g), trig("sen", p2g), trig("sen", th)));
    let (v1, v2) = (sem(&p1.resultado, " m/s"), sem(&p2.resultado, " m/s"));
    assert_eq!((p3.substituido.clone(), p4.substituido.clone()), (format!("v₁ = 3,6 × {v1}"), format!("v₂ = 3,6 × {v2}")));
    assert_eq!(p5.substituido, format!("ΔV₁ = 3,6 × √[({vs1} × {} − {v1})² + ({vs1} × {})²]", trig("cos", p1g), trig("sen", p1g)));
    assert_eq!(
        p6.substituido,
        format!("ΔV₂ = 3,6 × √[({vs2} × {} − {v2} × {})² + ({vs2} × {} − {v2} × {})²]", trig("cos", p2g), trig("cos", th), trig("sen", p2g), trig("sen", th))
    );
    assert_eq!(p7.substituido, format!("r_K = ({m1} × {vs1}² + {m2} × {vs2}²)/({m1} × {v1}² + {m2} × {v2}²)"));
    let s = |g: &str| le(g).to_radians().sin();
    let c = |g: &str| le(g).to_radians().cos();
    let sd = |a: &str, b: &str| (le(a) - le(b)).to_radians().sin();
    let (m1, m2, vs1, vs2, v1v, v2v) = (le(m1), le(m2), le(vs1), le(vs2), le(&v1), le(&v2));
    [
        ((m1 * vs1 * sd(th, p1g) + m2 * vs2 * sd(th, p2g)) / (m1 * s(th)), v1.clone()),
        ((m1 * vs1 * s(p1g) + m2 * vs2 * s(p2g)) / (m2 * s(th)), v2.clone()),
        (3.6 * v1v, sem(&p3.resultado, " km/h")),
        (3.6 * v2v, sem(&p4.resultado, " km/h")),
        (3.6 * (vs1 * c(p1g) - v1v).hypot(vs1 * s(p1g)), sem(&p5.resultado, " km/h")),
        (3.6 * (vs2 * c(p2g) - v2v * c(th)).hypot(vs2 * s(p2g) - v2v * s(th)), sem(&p6.resultado, " km/h")),
        (100.0 * (m1 * vs1 * vs1 + m2 * vs2 * vs2) / (m1 * v1v * v1v + m2 * v2v * v2v), sem(&p7.resultado, " %")),
    ]
}

/// Distância, em unidades da casa `n`, entre dois números (os dois arredondados a `n` casas).
fn unidades(a: f64, b: f64, n: i32) -> u64 {
    (le(&formato::arredondar(a, n)) - le(&formato::arredondar(b, n))).abs().mul_add(10_f64.powi(n), 0.0).round() as u64
}

/// Propriedade de D-R numa grade (contrato-f3, (d): θ₂ de 25° a 155° e de −155° a −25°, φ de −170° a 170°, massas de
/// 100 a 40 000 kg, v_s de 0 a 30 m/s; casas do km/h de 0 a 3 e as do destaque sem incerteza): cada passo refeito
/// pelos impressos fecha a ±1 na última casa impressa, e cada impresso é o valor exato arredondado nessas casas. O
/// teto de casas (marca `// CONTRATO:` em `memoria`) corta onde os seis significativos não fecham; a grade mede quanto
/// e quanto faltaria sem ele.
#[test]
fn memoria_fecha_na_calculadora() {
    let (mut casos, mut passos_n, mut cortados, mut pior_sem_teto, mut acima_de_2_sem_teto) = (0_u32, 0_u32, [0_u32; 7], [0_u64; 7], [0_u32; 7]);
    let angulos: Vec<f64> = (-17..=17).map(|k| f64::from(k) * 10.0).collect();
    for t2 in [-155.0, -120.0, -90.0, -61.3, -25.0, 25.0, 47.5, 90.0, 118.0, 155.0] {
        for p1 in angulos.iter().copied().step_by(3) {
            for p2 in angulos.iter().copied().step_by(4) {
                for (m1, m2) in [(100.0, 40000.0), (1234.5, 1500.0), (40000.0, 100.0), (987.654, 3210.98)] {
                    for (vs1, vs2) in [(0.0, 13.7), (7.25, 30.0), (30.0, 0.83), (17.7777777, 22.2222222)] {
                        let xx = x(t2, m1, p1, vs1, m2, p2, vs2);
                        let Ok(y) = avaliar(&xx) else { continue };
                        let exato = [y[Y_V1], y[Y_V2], kmh(y[Y_V1]), kmh(y[Y_V2]), kmh(y[Y_DV1]), kmh(y[Y_DV2]), 100.0 * y[Y_EC]];
                        let fixas = casas_fixas(&xx);
                        for cv in [None, Some(0), Some(1), Some(3)] {
                            let mut casas = fixas;
                            if let Some(c) = cv {
                                (casas[Y_V1], casas[Y_V2]) = (c, c);
                            }
                            let passos = modelo().memoria(&forma(), &xx, &casas).unwrap();
                            let onde = format!("θ₂ {t2}, φ {p1} {p2}, m {m1} {m2}, v_s {vs1} {vs2}, casas {cv:?}");
                            for (k, ((r, impresso), e)) in refazer(&passos).iter().zip(exato).enumerate() {
                                // as casas pedidas: seis significativos (o km/h, as da saída); o teto só tira. `n` = a casa do
                                // último algarismo impresso (sem vírgula: dezenas, centenas… se os zeros são de arredondamento)
                                let pedidas = if k == 2 || k == 3 { casas[if k == 2 { Y_V1 } else { Y_V2 }] } else { formato::casas_significativas(e, 6) };
                                let n = if impresso.contains(',') {
                                    casas_de(impresso)
                                } else {
                                    (pedidas.min(0) - 12..=pedidas.min(0)).rev().find(|n| le(&formato::arredondar(e, *n)) == le(impresso)).unwrap_or(0)
                                };
                                // o impresso é o exato arredondado nessas casas
                                assert_eq!(le(impresso), le(&formato::arredondar(e, n)), "{onde}: passo {} {impresso} × {e}", k + 1);
                                assert!(n <= pedidas, "{onde}: passo {} com {n} casas > {pedidas}", k + 1);
                                let u = unidades(*r, le(impresso), n);
                                assert!(u <= 1, "{onde}: passo {} refeito {r} × {impresso}", k + 1);
                                let pedidas_sem_zeros = if k == 2 || k == 3 { pedidas } else { casas_de(&formato::memoria(e)) };
                                if n < pedidas_sem_zeros {
                                    cortados[k] += 1;
                                    let sem_teto = unidades(*r, e, pedidas);
                                    pior_sem_teto[k] = pior_sem_teto[k].max(sem_teto);
                                    acima_de_2_sem_teto[k] += u32::from(sem_teto > 2);
                                }
                                passos_n += 1;
                            }
                        }
                        casos += 1;
                    }
                }
            }
        }
    }
    let medido = format!(
        "{casos} casos válidos, {passos_n} passos refeitos; cortados pelo teto por passo {cortados:?}; sem o teto, pior {pior_sem_teto:?} unidades, \
         acima de 2 em {acima_de_2_sem_teto:?}"
    );
    println!("memoria_fecha_na_calculadora: {medido}");
    assert!(casos > 2000, "{medido}");
    // a grade passa pelo caso que o teto corta (cancelamento, razão de massas de 400)
    assert!(cortados.iter().sum::<u32>() > 100, "{medido}");
}

// ---------------------------------------------------------------------------
// Avisos

fn avisos_em(x: &[f64; NE]) -> Vec<String> {
    let ctx = ContextoAvisos { centrais: x, sem_incerteza: &[false; NE], no_padrao: &[false; NE] };
    modelo().avisos(&forma(), &ctx).into_iter().map(|a| a.codigo).collect()
}

const RESSALVAS: [&str; 4] = [codigo::MOMENTUM_SEM_FORCAS_EXTERNAS, codigo::VELOCIDADE_NO_IMPACTO, codigo::PDOF_PELA_APROXIMACAO, codigo::INTERVALOS_DEPENDENTES];

/// `aproximacao_quase_colinear` com θ₂ 19° e 161° (e negativos), não com 21° e 159°; `energia_cresce` com r_K > 1 no
/// centro; as quatro ressalvas sempre, na ordem do catálogo, sem entrada.
#[test]
fn avisos_do_modelo() {
    for (t2, sim) in [(19.0, true), (21.0, false), (161.0, true), (159.0, false), (-19.0, true), (-159.0, false), (90.0, false)] {
        let c = avisos_em(&x(t2, 1500.0, t2 / 2.0, 10.0, 1500.0, t2 / 2.0, 10.0));
        assert_eq!(c.iter().any(|c| c == codigo::APROXIMACAO_QUASE_COLINEAR), sim, "{t2}: {c:?}");
        assert!(!c.iter().any(|c| c == codigo::ENERGIA_CRESCE), "{t2}");
    }
    // r_K 1,5198 (iguais, 10 m/s, saídas a 100° e −10°): conta por fora
    let xe = x(90.0, 1500.0, 100.0, 10.0, 1500.0, -10.0, 10.0);
    assert!(perto(avaliar(&xe).unwrap()[Y_EC], 1.519_803_36, 1e-8));
    assert_eq!(avisos_em(&xe), [&[codigo::ENERGIA_CRESCE][..], &RESSALVAS].concat());
    assert_eq!(avisos_em(&g1()), RESSALVAS);
    // logo acima de 1 (r_K 1,01776, saída do 1 a 81°) também; o limiar é 1
    let xe = x(90.0, 1500.0, 81.0, 10.0, 1500.0, -10.0, 10.0);
    assert!(perto(avaliar(&xe).unwrap()[Y_EC], 1.017_762_403_1, 1e-9));
    assert_eq!(avisos_em(&xe)[0], codigo::ENERGIA_CRESCE);
    let lista = modelo().avisos(&forma(), &ContextoAvisos { centrais: &x(165.0, 1500.0, -160.0, 10.0, 1500.0, 30.0, 10.0), sem_incerteza: &[true; NE], no_padrao: &[false; NE] });
    let codigos: Vec<&str> = lista.iter().map(|a| a.codigo.as_str()).collect();
    assert_eq!(codigos[..2], [codigo::APROXIMACAO_QUASE_COLINEAR, codigo::ENERGIA_CRESCE]);
    assert!(codigos.windows(2).all(|w| avisos::ordem(w[0]) < avisos::ordem(w[1])));
    assert!(lista.iter().all(|a| a.chave.is_none() && a.item.is_none()));
    assert!(lista[..2].iter().all(|a| a.nivel == Nivel::Pericial) && lista[2..].iter().all(|a| a.nivel == Nivel::Ressalva));
    // centro fora do domínio do modelo: só as ressalvas (o aviso de energia precisa da conta)
    assert_eq!(avisos_em(&x(90.0, 1000.0, 10.0, 0.0, 1000.0, 20.0, 0.0)), RESSALVAS);
    // o limiar do aviso é estrito, como o da falha
    let exato = mat::asen(SEN_DELTA_AVISO);
    let mut xx = g1();
    xx[X_THETA2] = (-64_i64..=64).map(|k| f64::from_bits((exato.to_bits() as i64 + k) as u64)).find(|t| mat::sen(*t) == SEN_DELTA_AVISO).unwrap();
    assert!(!avisos_em(&xx).iter().any(|c| c == codigo::APROXIMACAO_QUASE_COLINEAR));
}

// ---------------------------------------------------------------------------
// Ponta a ponta por `calculo::calcular`

fn ctx() -> Contexto<'static> {
    Contexto { biblioteca: biblioteca::biblioteca(), versao_sicro: "6.4.0" }
}

fn fixture() -> CalculoDoc {
    serde_json::from_value(ler("f3-momentum-forma.json")).unwrap()
}

fn calcular(d: &CalculoDoc) -> Calculado {
    let p = PedidoCalculo { modelo_id: &d.modelo_id, modelo_versao: d.modelo_versao, entradas: &d.entradas, cenarios: &d.cenarios, config: &d.config };
    calculo::calcular(&p, &ctx()).unwrap()
}

/// Erro-padrão de um percentil do Monte Carlo (densidade pela normal de mesmo desvio): √(p(1 − p)/N)/f(x_p).
fn erro_do_percentil(p: f64, n: f64, desvio: f64) -> f64 {
    let z: f64 = 1.959_963_984_540_054;
    let densidade = (-z * z / 2.0).exp() / (2.0 * std::f64::consts::PI).sqrt() / desvio;
    (p * (1.0 - p) / n).sqrt() / densidade
}

/// O documento da fixture (G1 com incerteza; N 200 000, semente fixa) por `calculo::calcular`: as duas principais com
/// histograma, GUM e balanço; central = f(x̄); as pontas do intervalo de v₁, v₂, PDOF₁, PDOF₂ e r_K contra a
/// referência de fora (outro gerador, `critica-fixture.py`; fecho F3: as pontas que ela gravou na fixture antes da L6,
/// em `REFERENCIA_DE_FORA`), |z| < 3 com o erro-padrão das duas estimativas; a PDOF contínua; a frase M-A; as
/// ressalvas; a memória terminando nos números dos destaques.
#[test]
fn ponta_a_ponta_com_a_fixture() {
    // (p2,5; p97,5) de ec, v₁, ΔV₁, PDOF₁, v₂, ΔV₂, PDOF₂ pelo Monte Carlo de `critica-fixture.py` (Python, Mersenne)
    const REFERENCIA_DE_FORA: [(f64, f64); 7] = [
        (49.289560647547205, 52.43701092555486),
        (102.73766241545206, 114.60942706713759),
        (59.7320963252895, 68.3711919472449),
        (28.911507789361288, 35.12874708086134),
        (61.4358249105658, 70.14704591217765),
        (63.95392450667276, 72.04962257734286),
        (-61.12373265303904, -54.94701959074888),
    ];
    let d = fixture();
    assert_eq!((d.config.n, d.config.semente), (200_000, 20_261_127));
    let c = calcular(&d);
    assert_eq!(c.estado, EstadoCalculo::Calculado, "{:?}", c.problemas);
    let r = c.resultado.unwrap();
    let base = calculo::cenario_base(&r).unwrap();
    let referencia = &d.resultado.as_ref().unwrap().cenarios[0];
    let centro = avaliar(&x(90.0, 1700.0, 31.9, 64.0 / 3.6, 1600.0, 27.3, 64.9 / 3.6)).unwrap();
    let un = [Unidade::Pct, Unidade::KmH, Unidade::KmH, Unidade::Grau, Unidade::KmH, Unidade::KmH, Unidade::Grau];
    for (j, s) in base.saidas.iter().enumerate() {
        let principal = j == Y_V1 || j == Y_V2;
        assert_eq!((s.histograma.is_some(), s.gum.is_some(), !s.balanco.is_empty()), (principal, principal, principal), "{j}");
        assert!(perto(s.central.v, grandeza::de_si(un[j], centro[j]), 1e-12), "{j}: {} × {}", s.central.v, centro[j]);
        let rf = &referencia.saidas[j];
        assert_eq!((rf.chave.as_str(), rf.item), (s.chave.as_str(), s.item));
        let (lo, hi) = REFERENCIA_DE_FORA[j];
        let se = erro_do_percentil(0.025, 200_000.0, s.desvio.v) * 2_f64.sqrt();
        let (z_lo, z_hi) = ((s.percentis.p2_5.v - lo) / se, (s.percentis.p97_5.v - hi) / se);
        println!(
            "fixture {} {}: central {} 95 % [{:.4}; {:.4}] × ref [{lo:.4}; {hi:.4}], z {z_lo:.2} {z_hi:.2}",
            s.chave, s.item, s.central.t, s.percentis.p2_5.v, s.percentis.p97_5.v
        );
        assert!(z_lo.abs() < 3.0 && z_hi.abs() < 3.0, "{} {}: z {z_lo} e {z_hi}", s.chave, s.item);
    }
    // PDOF₂ (−58°) e PDOF₁ (+32°): intervalos contínuos e no lado certo (sinal da fonte)
    let p2 = &base.saidas[Y_PDOF2];
    assert!(p2.percentis.p2_5.v < p2.central.v && p2.central.v < p2.percentis.p97_5.v && p2.percentis.p97_5.v < 0.0 && p2.maximo.v - p2.minimo.v < 90.0);
    assert!(base.saidas[Y_PDOF1].percentis.p2_5.v > 0.0);
    // as duas principais com balanço próprio (GUM do motor e de `gum_das_saidas`)
    assert_ne!(base.saidas[Y_V1].gum, base.saidas[Y_V2].gum);
    assert_eq!(calculo::destaque(&r, &modelo().descricao()), Some(format!("{} km/h · {} km/h", base.saidas[Y_V1].central.t, base.saidas[Y_V2].central.t)));
    let (v1, v2) = (&base.saidas[Y_V1], &base.saidas[Y_V2]);
    assert_eq!(
        r.conclusao,
        format!(
            "Admitidas as entradas e as distribuições do relatório de cálculo anexo, tratadas como independentes, e admitida a conservação da quantidade de movimento no impacto, estima-se a velocidade do veículo 1 no impacto em {} km/h, com intervalo de abrangência de 95 % de {} km/h a {} km/h, e a do veículo 2 em {} km/h, com intervalo de abrangência de 95 % de {} km/h a {} km/h (simulação de Monte Carlo, 200.000 iterações). Os dois intervalos decorrem das mesmas medidas e não são independentes entre si.",
            v1.central.t, v1.percentis.p2_5.t, v1.percentis.p97_5.t, v2.central.t, v2.percentis.p2_5.t, v2.percentis.p97_5.t
        )
    );
    let codigos: Vec<&str> = r.avisos.iter().map(|a| a.codigo.as_str()).collect();
    assert_eq!(codigos, [&[codigo::ENTRADAS_INDEPENDENTES][..], &RESSALVAS].concat());
    // memória: os passos de entrada (v_s em km/h → m/s) e os sete do modelo; os km/h nos números dos destaques
    let m = &base.memoria;
    assert_eq!(m.len(), 2 * 2 + 7, "{:#?}", m.iter().map(|p| &p.substituido).collect::<Vec<_>>());
    let n = m.len();
    assert_eq!((m[n - 5].resultado.clone(), m[n - 4].resultado.clone()), (format!("{} km/h", v1.central.t), format!("{} km/h", v2.central.t)));
}

/// G11 (crítica A6): o G5 (veículo 2 parado) com incerteza: v₂ oscila em torno de 0, cerca de metade das iterações dá
/// `velocidade_negativa` e o cálculo é recusado (acima de 5 % de falhas, D-M da F0). O motivo: no centro e numa grade
/// de ±1° nas saídas, só `velocidade_negativa` falha.
#[test]
fn g11_parado_com_incerteza_recusado() {
    let mut v = ler("f3-momentum-forma.json");
    let vs = 1200.0 * 60.0 / 2700.0;
    let dist = [
        serde_json::json!({ "tipo": "fixo", "valor": 70.0 }),
        serde_json::json!({ "tipo": "uniforme", "min": 1150.0, "max": 1250.0 }),
        serde_json::json!({ "tipo": "normal", "media": 0.0, "desvio": 1.0, "min": null, "max": null }),
        serde_json::json!({ "tipo": "normal", "media": vs, "desvio": 1.0, "min": null, "max": null }),
        serde_json::json!({ "tipo": "uniforme", "min": 1450.0, "max": 1550.0 }),
        serde_json::json!({ "tipo": "normal", "media": 0.0, "desvio": 1.0, "min": null, "max": null }),
        serde_json::json!({ "tipo": "normal", "media": vs, "desvio": 1.0, "min": null, "max": null }),
    ];
    for (i, dd) in dist.into_iter().enumerate() {
        v["entradas"][i]["distribuicao"] = dd;
    }
    v["config"]["n"] = 20_000.into();
    let d: CalculoDoc = serde_json::from_value(v).unwrap();
    let c = calcular(&d);
    assert_eq!(c.estado, EstadoCalculo::Invalido, "{:?}", c.problemas);
    assert_eq!(c.problemas.iter().map(|a| a.codigo.as_str()).collect::<Vec<_>>(), [codigo::AMOSTRAS_INSUFICIENTES]);
    let vs = vs / 3.6;
    let (mut neg, mut total) = (0, 0);
    for a in [-1.0, -0.5, 0.0, 0.5, 1.0] {
        for b in [-1.0, -0.5, 0.0, 0.5, 1.0] {
            total += 1;
            match avaliar(&x(70.0, 1200.0, a, vs, 1500.0, b, vs)) {
                Ok(y) => assert!(y[Y_V2] >= 0.0),
                Err(f) => {
                    assert_eq!(f, Falha(falha::VELOCIDADE_NEGATIVA));
                    neg += 1;
                }
            }
        }
    }
    assert!(neg >= total / 3 && neg < total, "{neg} de {total}");
}

// ---------------------------------------------------------------------------
// Frase (i), por resultado montado à mão

/// Palavras que a frase não diz (i), inteiras ("incerteza" não é "certeza").
const PROIBIDAS: &[&str] = &["confiança", "certeza", "culpa", "comprovado", "chance", "causou", "preferência"];

fn frase(d: &CalculoDoc, r: &ResultadoCenario, incertas: usize, marcadas: &[(String, u32)]) -> String {
    let desc = modelo().descricao();
    let f = conclusao::frase_momentum(&desc, &d.entradas, r, d.config.n, incertas, marcadas);
    let minusculas = f.to_lowercase();
    let palavras: Vec<&str> = minusculas.split(|c: char| !c.is_alphabetic()).collect();
    for p in PROIBIDAS {
        assert!(!palavras.contains(p), "{p}: {f}");
    }
    // as duas velocidades, na ordem dos veículos
    let (a, b) = (f.find("veículo 1").expect("veículo 1"), f.find("veículo 2").expect("veículo 2"));
    assert!(a < b, "{f}");
    // e pelo despacho de `frase_com_marcadas` sai a mesma
    assert_eq!(conclusao::frase_com_marcadas(&desc, &d.entradas, r, &[], d.config.n, incertas, marcadas), f);
    f
}

fn base_da_fixture() -> (CalculoDoc, ResultadoCenario) {
    let d = fixture();
    let r = d.resultado.as_ref().unwrap().cenarios[0].clone();
    (d, r)
}

/// M-A sem a sentença final da dependência (fecho F3, pendência 4).
const M_A_SEM: &str = "Admitidas as entradas e as distribuições do relatório de cálculo anexo, tratadas como independentes, e admitida a conservação da quantidade de movimento no impacto, estima-se a velocidade do veículo 1 no impacto em 108,6 km/h, com intervalo de abrangência de 95 % de 102,7 km/h a 114,6 km/h, e a do veículo 2 em 65,7 km/h, com intervalo de abrangência de 95 % de 61,4 km/h a 70,1 km/h (simulação de Monte Carlo, 200.000 iterações).";
/// Fecho F3 (pendência 4): as duas velocidades com incerteza, a frase termina na dependência entre os intervalos.
const DEPENDENTES: &str = " Os dois intervalos decorrem das mesmas medidas e não são independentes entre si.";
const M_A: &str = "Admitidas as entradas e as distribuições do relatório de cálculo anexo, tratadas como independentes, e admitida a conservação da quantidade de movimento no impacto, estima-se a velocidade do veículo 1 no impacto em 108,6 km/h, com intervalo de abrangência de 95 % de 102,7 km/h a 114,6 km/h, e a do veículo 2 em 65,7 km/h, com intervalo de abrangência de 95 % de 61,4 km/h a 70,1 km/h (simulação de Monte Carlo, 200.000 iterações). Os dois intervalos decorrem das mesmas medidas e não são independentes entre si.";

/// M-A da fixture: letra a letra a frase do exemplo de (i) (e a gravada na fixture).
#[test]
fn frase_m_a_da_fixture() {
    let (d, r) = base_da_fixture();
    assert_eq!(frase(&d, &r, 7, &[]), M_A);
    assert_eq!(d.resultado.as_ref().unwrap().conclusao, M_A);
    assert_eq!(conclusao::frase_com(&modelo().descricao(), &d.entradas, &r, &[], d.config.n, 7), M_A);
}

/// M-A com falhas ("M válidas"), com uma grandeza incerta (sem "tratadas como independentes") e com uma velocidade
/// de desvio 0 (sem o intervalo dela); M-B com as duas sem incerteza.
#[test]
fn frase_m_a_e_m_b_pelas_formas() {
    let (d, mut r) = base_da_fixture();
    r.validas = 199_990;
    r.falhas = vec![ContagemFalha { codigo: falha::QUASE_COLINEAR.into(), n: 10 }];
    let f = frase(&d, &r, 7, &[]);
    assert!(f.ends_with(&format!("(simulação de Monte Carlo, 200.000 iterações, 199.990 válidas).{DEPENDENTES}")), "{f}");
    let f = frase(&d, &r, 1, &[]);
    assert!(f.starts_with("Admitidas as entradas e as distribuições do relatório de cálculo anexo, e admitida a conservação"), "{f}");
    let (_, mut r) = base_da_fixture();
    r.saidas[Y_V2].desvio = Numero { v: 0.0, t: "0".into() };
    let f = frase(&d, &r, 7, &[]);
    assert!(f.ends_with("de 102,7 km/h a 114,6 km/h, e a do veículo 2 em 65,7 km/h (simulação de Monte Carlo, 200.000 iterações)."), "{f}");
    assert!(!f.contains(DEPENDENTES.trim()), "{f}");
    r.saidas[Y_V1].desvio = Numero { v: 0.0, t: "0".into() };
    assert_eq!(
        frase(&d, &r, 0, &[]),
        "Admitidos os valores do relatório de cálculo anexo, sem incerteza informada, e admitida a conservação da quantidade de movimento no impacto, calcula-se a velocidade do veículo 1 no impacto em 108,6 km/h e a do veículo 2 em 65,7 km/h."
    );
}

/// Os sinais das sensibilidades de `v_s`·0 e `v_s`·1 no balanço de cada velocidade.
fn sinais(r: &mut ResultadoCenario, j: usize, a: f64, b: f64) {
    for l in r.saidas[j].balanco.iter_mut().filter(|l| l.chave == "v_s") {
        l.sensibilidade = Some(if l.item == 0 { a } else { b });
    }
}

/// A oração do sentido de (i) nos quatro casos (a)–(d), com `marcadas` e o balanço montados à mão; nenhuma oração com
/// `marcadas` vazia, nem na M-B, nem para a velocidade de desvio 0.
#[test]
fn oracao_do_sentido_da_mesma_grandeza() {
    let marcadas = [("v_s".to_string(), 0), ("v_s".to_string(), 1)];
    let (d, mut r) = base_da_fixture();
    let p = PREFIXO_MESMA_GRANDEZA;
    // (a) os dois no mesmo sentido
    sinais(&mut r, Y_V1, 1.2, 0.9);
    sinais(&mut r, Y_V2, 0.4, 0.5);
    assert_eq!(frase(&d, &r, 7, &marcadas), format!("{M_A_SEM}{p}os dois intervalos ficam mais estreitos que o correto (incerteza subestimada).{DEPENDENTES}"));
    // o exemplo de (i), letra a letra
    assert!(frase(&d, &r, 7, &marcadas).contains(
        "(simulação de Monte Carlo, 200.000 iterações). A grandeza comum aos cálculos de origem foi sorteada em separado em cada um; se for a mesma grandeza física, os dois intervalos ficam mais estreitos que o correto (incerteza subestimada)."
    ));
    sinais(&mut r, Y_V1, 1.2, -0.9);
    sinais(&mut r, Y_V2, -0.4, 0.5);
    assert_eq!(frase(&d, &r, 7, &marcadas), format!("{M_A_SEM}{p}os dois intervalos ficam mais largos que o correto.{DEPENDENTES}"));
    // (b) sentidos diferentes
    sinais(&mut r, Y_V1, 1.2, 0.9);
    assert_eq!(
        frase(&d, &r, 7, &marcadas),
        format!("{M_A_SEM}{p}o intervalo do veículo 1 fica mais estreito que o correto (incerteza subestimada) e o do veículo 2 fica mais largo que o correto.{DEPENDENTES}")
    );
    // (c) só um: o outro com um coeficiente nulo, ou de desvio 0
    sinais(&mut r, Y_V1, 0.0, 0.9);
    assert_eq!(frase(&d, &r, 7, &marcadas), format!("{M_A_SEM}{p}o intervalo do veículo 2 fica mais largo que o correto.{DEPENDENTES}"));
    sinais(&mut r, Y_V1, -1.0, -0.9);
    let mut r2 = r.clone();
    r2.saidas[Y_V2].desvio = Numero { v: 0.0, t: "0".into() };
    let f = frase(&d, &r2, 7, &marcadas);
    assert!(f.ends_with(&format!("(simulação de Monte Carlo, 200.000 iterações).{p}o intervalo do veículo 1 fica mais estreito que o correto (incerteza subestimada).")), "{f}");
    // (d) nenhum: uma só marcada, ou nenhuma
    assert_eq!(frase(&d, &r, 7, &marcadas[..1]), M_A);
    assert_eq!(frase(&d, &r, 7, &[]), M_A);
    // M-B não leva oração
    r2.saidas[Y_V1].desvio = Numero { v: 0.0, t: "0".into() };
    assert!(!frase(&d, &r2, 7, &marcadas).contains("sorteada"));
}

// ---------------------------------------------------------------------------
// Revisão (adendos/f3/M3-revisao.md): casos do revisor, refeitos por fora em `python3 -I` (outro gerador, Cramer e a
// PDOF pela projeção de −ΔV nos eixos frente/direita, conferida contra a eq. 7 de Johnson 2011).

/// O documento da fixture com as entradas trocadas (`dist` na ordem canônica) e N.
fn documento_com(dist: [Value; NE], n: u32) -> CalculoDoc {
    let mut v = ler("f3-momentum-forma.json");
    for (i, dd) in dist.into_iter().enumerate() {
        v["entradas"][i]["distribuicao"] = dd;
    }
    v["config"]["n"] = n.into();
    serde_json::from_value(v).unwrap()
}

fn normal(media: f64, desvio: f64) -> Value {
    serde_json::json!({ "tipo": "normal", "media": media, "desvio": desvio, "min": null, "max": null })
}

/// PDOF perto de ±180° (o veículo 2 empurrado para a frente: φ₂ = θ₂ = 60°, v_s₂ > v₂): central ±180°, intervalo
/// contínuo em torno dele e as pontas contra a estatística circular do revisor (desvio dos ângulos em torno da média
/// circular, N 200 000, Mersenne, semente 7): p2,5 169,1897°, p97,5 189,1186° (média circular 179,79°, desvio
/// circular 5,073°); v₁ [68,9318; 75,0038], v₂ [31,8604; 40,1182] km/h. |z| < 3 com o erro-padrão das duas
/// estimativas. Sem desenrolar, a média cairia perto de 0° e o intervalo seria [−179,7; 179,7].
#[test]
fn revisor_pdof_perto_de_180_continua() {
    // centro: m 1500 e 1200 kg; v₁ 20 m/s, v₂ 10 m/s a 60°; v₂ sai a 14 m/s na mesma direção; o 1 perde o impulso
    let (vs1, p1) = (66.987_091_293_8, -8.565_118_337_5);
    let d = documento_com(
        [
            normal(60.0, 1.0),
            serde_json::json!({ "tipo": "uniforme", "min": 1450.0, "max": 1550.0 }),
            normal(p1, 1.0),
            normal(vs1, 1.0),
            serde_json::json!({ "tipo": "uniforme", "min": 1150.0, "max": 1250.0 }),
            normal(60.0, 1.0),
            normal(50.4, 1.0),
        ],
        200_000,
    );
    let c = calcular(&d);
    assert_eq!(c.estado, EstadoCalculo::Calculado, "{:?}", c.problemas);
    let r = c.resultado.unwrap();
    let b = calculo::cenario_base(&r).unwrap();
    let p = &b.saidas[Y_PDOF2];
    // o central ±180° e as amostras desenroladas em torno dele (do mesmo lado do central)
    assert!((p.central.v.abs() - 180.0).abs() < 1e-9, "{}", p.central.v);
    let lado = p.central.v.signum();
    let (lo, hi) = if lado > 0.0 { (p.percentis.p2_5.v, p.percentis.p97_5.v) } else { (p.percentis.p2_5.v + 360.0, p.percentis.p97_5.v + 360.0) };
    println!("revisor PDOF₂: central {} média {} desvio {} [{}; {}] mín {} máx {}", p.central.t, p.media.t, p.desvio.t, p.percentis.p2_5.t, p.percentis.p97_5.t, p.minimo.t, p.maximo.t);
    assert!(p.percentis.p2_5.v < p.central.v && p.central.v < p.percentis.p97_5.v && p.maximo.v - p.minimo.v < 90.0);
    assert!((p.media.v - p.central.v).abs() < 1.0 && (p.desvio.v - 5.073).abs() < 0.1, "{} {}", p.media.v, p.desvio.v);
    let se = erro_do_percentil(0.025, 200_000.0, p.desvio.v) * 2_f64.sqrt();
    let (z_lo, z_hi) = ((lo - 169.1897) / se, (hi - 189.1186) / se);
    assert!(z_lo.abs() < 3.0 && z_hi.abs() < 3.0, "z {z_lo} {z_hi}");
    for (j, (a, bb)) in [(Y_V1, (68.9318, 75.0038)), (Y_V2, (31.8604, 40.1182))] {
        let s = &b.saidas[j];
        let se = erro_do_percentil(0.025, 200_000.0, s.desvio.v) * 2_f64.sqrt();
        let (za, zb) = ((s.percentis.p2_5.v - a) / se, (s.percentis.p97_5.v - bb) / se);
        assert!(za.abs() < 3.0 && zb.abs() < 3.0, "{j}: z {za} {zb}");
    }
    // a PDOF₁ (−60°, longe de ±180°) não se desloca
    assert!((b.saidas[Y_PDOF1].central.v + 60.0).abs() < 1e-9);
}

/// O veículo parado em outro quadrante (θ₂ = −120°, saída comum na direção do 1): v₂ = 0 na conta exata. Em f64 o
/// resto pode sair −1e-16 e cair em `velocidade_negativa` com entradas fixas; o revisor mede.
#[test]
fn revisor_parado_em_outro_quadrante() {
    let vs = 1000.0 * 20.0 / 2800.0;
    let mut resultados = Vec::new();
    for t2 in [-120.0, -150.0, -45.0, 45.0, 70.0, 110.0, 135.0, 160.0] {
        let r = avaliar(&x(t2, 1000.0, 0.0, vs, 1800.0, 0.0, vs));
        resultados.push((t2, r.map(|y| y[Y_V2])));
    }
    println!("revisor parado: {resultados:?}");
}

/// Memória numa grade do revisor, realista (moto × carro × caminhão; ângulos de cruzamento e de saída variados; as
/// casas do km/h que a incerteza usual dá: 0 e 1): D-R a ±1 e quantas vezes o km/h da memória sai com menos casas
/// que o destaque (o teto cortou).
#[test]
fn revisor_memoria_grade_realista() {
    let (mut casos, mut cortes_kmh, mut cortes_ms, mut piores) = (0, 0, 0, Vec::new());
    for t2 in [-140.0, -95.0, -60.0, -30.0, 30.0, 55.0, 90.0, 125.0, 150.0] {
        for (p1, p2) in [(10.0, 40.0), (-15.0, 70.0), (35.0, 35.0), (80.0, -20.0), (-60.0, 150.0), (5.0, 175.0)] {
            for (m1, m2) in [(180.0, 1300.0), (1300.0, 180.0), (250.0, 32000.0), (32000.0, 250.0), (1450.0, 1720.0)] {
                for (vs1, vs2) in [(3.0, 11.0), (12.5, 4.2), (25.0, 25.0)] {
                    let xx = x(t2, m1, p1, vs1, m2, p2, vs2);
                    let Ok(y) = avaliar(&xx) else { continue };
                    for cv in [0, 1] {
                        let mut casas = casas_fixas(&xx);
                        (casas[Y_V1], casas[Y_V2]) = (cv, cv);
                        let passos = modelo().memoria(&forma(), &xx, &casas).unwrap();
                        let refeito = refazer(&passos);
                        for (k, (rf, impresso)) in refeito.iter().enumerate() {
                            let n = casas_de(impresso);
                            if impresso.contains(',') || n == 0 {
                                let u = unidades(*rf, le(impresso), n);
                                assert!(u <= 1, "θ₂ {t2} φ {p1} {p2} m {m1} {m2}: passo {} {rf} × {impresso}", k + 1);
                            }
                        }
                        for (k, j) in [(2, Y_V1), (3, Y_V2)] {
                            if refeito[k].1 != formato::arredondar(kmh(y[j]), cv) {
                                cortes_kmh += 1;
                                piores.push(format!("θ₂ {t2} φ {p1} {p2} m {m1} {m2} v_s {vs1} {vs2}: memória {} km/h × destaque {} (m/s {})", refeito[k].1, formato::arredondar(kmh(y[j]), cv), refeito[k - 2].1));
                            }
                        }
                        for k in [0, 1] {
                            if casas_de(&refeito[k].1) < formato::casas_significativas(refeito[k].0, 6).min(casas_de(&formato::memoria(refeito[k].0))) {
                                cortes_ms += 1;
                            }
                        }
                    }
                    casos += 1;
                }
            }
        }
    }
    println!("revisor memória: {casos} casos; km/h da memória diferente do destaque em {cortes_kmh}; m/s cortado em {cortes_ms}");
    for p in piores.iter().take(12) {
        println!("  {p}");
    }
}

/// Singularidade com o ângulo incerto (contrato-f3, (e)): dois veículos de 1500 kg a 50 km/h, Δ entre as
/// aproximações, saída comum; os três ângulos com σ 2°. Refeito pelo revisor (Cramer, N 200 000, semente 11):
/// Δ 30°: v₁ [37,6352; 60,4897], v₂ [39,7884; 61,6375] km/h, sem falha; Δ 15°: 1262 `quase_colinear` e 66
/// `velocidade_negativa` (0,66 %), calcula com "M válidas" e o aviso pericial; Δ 12°: 15,96 % de falhas → recusado.
#[test]
fn revisor_singularidade_com_angulo_incerto() {
    let doc = |delta: f64| {
        let vs = 50.0 * (delta / 2.0).to_radians().cos();
        let fixo = |v: f64| serde_json::json!({ "tipo": "fixo", "valor": v });
        documento_com([normal(delta, 2.0), fixo(1500.0), normal(delta / 2.0, 2.0), fixo(vs), fixo(1500.0), normal(delta / 2.0, 2.0), fixo(vs)], 200_000)
    };
    let c = calcular(&doc(30.0));
    let r = c.resultado.unwrap();
    let b = calculo::cenario_base(&r).unwrap();
    assert!(b.falhas.is_empty());
    for (j, (lo, hi)) in [(Y_V1, (37.6352, 60.4897)), (Y_V2, (39.7884, 61.6375))] {
        let s = &b.saidas[j];
        let se = erro_do_percentil(0.025, 200_000.0, s.desvio.v) * 2_f64.sqrt();
        let (za, zb) = ((s.percentis.p2_5.v - lo) / se, (s.percentis.p97_5.v - hi) / se);
        println!("revisor Δ 30°: {j} [{}; {}] z {za:.2} {zb:.2}", s.percentis.p2_5.t, s.percentis.p97_5.t);
        assert!(za.abs() < 3.0 && zb.abs() < 3.0, "{j}: z {za} {zb}");
    }
    let c = calcular(&doc(15.0));
    assert_eq!(c.estado, EstadoCalculo::Calculado, "{:?}", c.problemas);
    let r = c.resultado.unwrap();
    let b = calculo::cenario_base(&r).unwrap();
    let n = |cod: &str| b.falhas.iter().find(|f| f.codigo == cod).map_or(0, |f| f.n);
    let (q, v) = (n(falha::QUASE_COLINEAR), n(falha::VELOCIDADE_NEGATIVA));
    println!("revisor Δ 15°: quase_colinear {q}, velocidade_negativa {v}, válidas {}; {}", b.validas, r.conclusao);
    // binomial: desvio √(N p (1 − p)) ≈ 35 e 8
    assert!((f64::from(q) - 1262.0).abs() < 4.0 * 35.0 * 2_f64.sqrt() && (f64::from(v) - 66.0).abs() < 4.0 * 8.2 * 2_f64.sqrt(), "{q} {v}");
    assert_eq!(b.validas + q + v, 200_000);
    assert!(r.avisos.iter().any(|a| a.codigo == codigo::APROXIMACAO_QUASE_COLINEAR));
    assert!(r.avisos.iter().any(|a| a.codigo == codigo::SIMULACOES_FORA_DO_DOMINIO));
    assert!(r.conclusao.contains(&format!("200.000 iterações, {} válidas", formato::inteiro(u64::from(b.validas)))), "{}", r.conclusao);
    let c = calcular(&doc(12.0));
    assert_eq!(c.estado, EstadoCalculo::Invalido);
    assert_eq!(c.problemas.iter().map(|a| a.codigo.as_str()).collect::<Vec<_>>(), [codigo::AMOSTRAS_INSUFICIENTES]);
    println!("revisor Δ 12°: {:?}", c.problemas);
}

/// Casos do revisor (Cramer por fora, `python3 -I`, 10 decimais): θ₂ negativo com saídas negativas; θ₂ além de ±180°
/// (−260° ≡ 100°, 450° ≡ 90°); e o sinal da PDOF contra o texto do McNally e Bartlett 2002, Exemplo I ("collided
/// with the right side of a BMW"): PDOF₁ do G2 positiva (+73,504773°, pela direita).
#[test]
fn revisor_casos_meus() {
    let casos = [
        (x(-60.0, 1100.0, -15.0, 12.0, 1600.0, -50.0, 8.0), [12.131_185_376_8, 9.541_997_995_6, -80.135_422, 39.864_578, 0.847_959_70]),
        (x(-260.0, 1300.0, 30.0, 9.0, 1700.0, -320.0, 6.0), [15.487_491_942_7, 7.410_484_032_4, 30.324_532, -49.675_468, 0.410_931_42]),
        (x(450.0, 1300.0, 30.0, 9.0, 1700.0, 60.0, 6.0), [11.717_305_557_1, 8.637_328_893_3, 48.918_249, -41.081_751, 0.545_347_91]),
    ];
    for (xx, [v1, v2, a1, a2, ec]) in casos {
        let y = avaliar(&xx).unwrap();
        assert!(perto(y[Y_V1], v1, 1e-10) && perto(y[Y_V2], v2, 1e-10), "{y:?}");
        assert!((graus(y[Y_PDOF1]) - a1).abs() < 1e-6 && (graus(y[Y_PDOF2]) - a2).abs() < 1e-6, "{} {}", graus(y[Y_PDOF1]), graus(y[Y_PDOF2]));
        assert!(perto(y[Y_EC], ec, 1e-8));
    }
    let y = avaliar(&x(100.0, 2800.0, 75.0, 20.0 * MPH, 755.0, 75.0, 20.0 * MPH)).unwrap();
    assert!((graus(y[Y_PDOF1]) - 73.504_773).abs() < 1e-6 && (graus(y[Y_PDOF2]) + 6.495_227).abs() < 1e-6, "{y:?}");
}

/// A PDOF de exatamente 180° (o veículo 1 empurrado por trás: φ₁ = 0 e v_s₁ > v₁, dy₁ = +0 → atan2(−0, −dx) = −π)
/// sai +π, dentro de (−π, π] (contrato-f3, (d)); sem a soma de 2π em `αᵢ ≤ −π` sairia −π.
#[test]
fn revisor_pdof_exatamente_180() {
    // v₁ 10 → 12 m/s ao longo de 0°; o 2 (1200 kg, 15 m/s a 60°) perde 2000 kg·m/s em x
    let (px, py) = (1200.0 * 15.0 * 60_f64.to_radians().cos() - 2000.0, 1200.0 * 15.0 * 60_f64.to_radians().sin());
    let y = avaliar(&x(60.0, 1000.0, 0.0, 12.0, 1200.0, py.atan2(px).to_degrees(), (px * px + py * py).sqrt() / 1200.0)).unwrap();
    assert!(perto(y[Y_V1], 10.0, 1e-9), "{y:?}");
    assert_eq!(y[Y_PDOF1], mat::PI, "{y:?}");
}

/// `energia_cresce` é estrito (contrato-f3, (d)): sem troca de quantidade de movimento, r_K = 1 exato e não avisa.
#[test]
fn revisor_energia_igual_nao_avisa() {
    let xx = x(60.0, 1000.0, 0.0, 10.0, 1200.0, 60.0, 8.0);
    assert_eq!(avaliar(&xx).unwrap()[Y_EC], 1.0);
    assert_eq!(avisos_em(&xx), RESSALVAS);
}
