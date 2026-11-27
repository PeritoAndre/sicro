// Testes do pacote M7 (contrato-f5, (c), (d) e (n)): os dois modelos de energia de deformação. Dono: M7.
//
// Fontes abertas (`pesquisa/fontes/`): NHTSA 1986, CRASH3 Technical Manual, eqs. 2.48 (6 estações, com o "2" do C₅²
// que a impressão perdeu: M-F5-4), 2.49 (4) e 2.50 (2), eq. 2.58 (força oblíqua) e a amostra 1 (fig. 1.35, p. 1.180,
// veículo 2: 30 100,4 ft·lb; só aritmética e unidade, "1 de 4 energias impressas", M-F5-5/16); Hicks 1993, p. 64
// ('84 Chevrolet Light Truck: A 288,2 lb/in, B 66,3 lb/in² com b₀ 5 mph; 35,2 mph). Os números de ouro são os de
// contrato-f5, (d); a conferência por fora do M7 (outro script, Simpson, as formas fechadas do manual, unidades por
// outro caminho, Monte Carlo com outro gerador) está em `adendos/f5/M7-construcao.md`.

use std::path::Path;

use chrono::TimeZone;
use serde_json::Value;

use crate::models::reconstrucao::*;
use crate::reconstrucao::avisos::{self, codigo, falha};
use crate::reconstrucao::biblioteca;
use crate::reconstrucao::calculo::{self, Contexto, PedidoCalculo};
use crate::reconstrucao::conclusao::{PREMISSA_ENERGIA, RESULTADO_SEM_ENSAIO, RESULTADO_SEM_RIGIDEZ};
use crate::reconstrucao::formato::{self, MENOS};
use crate::reconstrucao::grandeza::{self, IN_M, LBF_N};
use crate::reconstrucao::modelo::{ContextoAvisos, Falha, Forma, Modelo};
use crate::reconstrucao::modelos::energia::{
    self, conta, conta_ensaio, energia_do_perfil, EnergiaEnsaioV1, EnergiaV1, GRUPO, PREMISSA_NORMAL, XE_ALFA, XE_B0, XE_ESTACOES, XE_VT, X_ALFA,
    X_ESTACOES, Y_A, Y_B, Y_E, Y_EBS,
};

fn forma(n: usize) -> Forma {
    Forma::nova(&EnergiaV1.descricao(), &[(GRUPO, n as u32)]).unwrap()
}

fn forma_e(n: usize) -> Forma {
    Forma::nova(&EnergiaEnsaioV1.descricao(), &[(GRUPO, n as u32)]).unwrap()
}

/// Entradas do modelo dos A e B dados, em SI (C em m, α em graus convertido como o programa converte).
fn x(l: f64, a: f64, b: f64, alfa_graus: f64, m: f64, cs: &[f64]) -> Vec<f64> {
    let mut x = vec![l, a, b, grandeza::para_si(Unidade::Grau, alfa_graus), m];
    x.extend_from_slice(cs);
    x
}

/// Entradas do modelo do ensaio, em SI: caso (L, α°, m), ensaio (v_t, m_t, C_t, L_t, b₀) e as estações.
#[allow(clippy::too_many_arguments)]
fn xe(l: f64, alfa_graus: f64, m: f64, vt: f64, mt: f64, ct: f64, lt: f64, b0: f64, cs: &[f64]) -> Vec<f64> {
    let mut x = vec![l, grandeza::para_si(Unidade::Grau, alfa_graus), m, vt, mt, ct, lt, b0];
    x.extend_from_slice(cs);
    x
}

fn avaliar(xx: &[f64]) -> Result<Vec<f64>, Falha> {
    let mut y = vec![f64::NAN; 2];
    EnergiaV1.avaliar(&forma(xx.len() - X_ESTACOES), xx, &mut y).map(|()| y)
}

fn avaliar_e(xx: &[f64]) -> Result<Vec<f64>, Falha> {
    let mut y = vec![f64::NAN; 4];
    EnergiaEnsaioV1.avaliar(&forma_e(xx.len() - XE_ESTACOES), xx, &mut y).map(|()| y)
}

fn perto(a: f64, b: f64, rel: f64) -> bool {
    (a - b).abs() <= rel * b.abs()
}

fn kmh(v: f64) -> f64 {
    grandeza::de_si(Unidade::KmH, v)
}

fn raiz_fixtures() -> std::path::PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/reconstrucao")
}

fn ler(nome: &str) -> Value {
    serde_json::from_str(&std::fs::read_to_string(raiz_fixtures().join(nome)).unwrap()).unwrap()
}

const EN1_C: [f64; 6] = [0.10, 0.20, 0.30, 0.25, 0.15, 0.05];

fn en1() -> Vec<f64> {
    x(1.6, 50e3, 500e3, 0.0, 1300.0, &EN1_C)
}

fn ee1() -> Vec<f64> {
    xe(1.4, 0.0, 1250.0, 56.0 / 3.6, 1400.0, 0.5, 1.5, 8.0 / 3.6, &[0.30, 0.35, 0.40, 0.30])
}

// ---------------------------------------------------------------------------
// Casos de ouro, (d)

/// EN1 e EN2 (fator 4/3 com α 30°), EN3 (4 estações), EN4 (5 estações), EZ (só G: 3 750 J).
#[test]
fn en_casos_do_contrato() {
    let y = avaliar(&en1()).unwrap();
    assert!(perto(y[Y_E], 36_733.333_333_333_3, 1e-12) && perto(kmh(y[Y_EBS]), 27.063_003_415_1, 1e-11), "{y:?}");
    let y2 = avaliar(&x(1.6, 50e3, 500e3, 30.0, 1300.0, &EN1_C)).unwrap();
    assert!(perto(y2[Y_E], 48_977.777_777_777_8, 1e-12) && perto(kmh(y2[Y_EBS]), 31.249_664_613_6, 1e-11), "{y2:?}");
    assert!(perto(y2[Y_E] / y[Y_E], 4.0 / 3.0, 1e-12));
    // α −30° dá o mesmo (tan² é par)
    assert!(perto(avaliar(&x(1.6, 50e3, 500e3, -30.0, 1300.0, &EN1_C)).unwrap()[Y_E], y2[Y_E], 1e-15));
    let y3 = avaliar(&x(1.2, 35e3, 1200e3, 0.0, 1100.0, &[0.15, 0.25, 0.20, 0.10])).unwrap();
    assert!(perto(y3[Y_E], 36_262.5, 1e-12) && perto(kmh(y3[Y_EBS]), 29.231_427_670_2, 1e-11), "{y3:?}");
    let y4 = avaliar(&x(1.2, 35e3, 1200e3, 0.0, 1100.0, &[0.15, 0.25, 0.20, 0.10, 0.05])).unwrap();
    assert!(perto(y4[Y_E], 29_187.5, 1e-12), "{y4:?}");
    // crítica: EZ = L·A²/(2B) = 1,5 × 50 000²/(2 × 500 000) = 3 750 J (a abertura dizia 2 000)
    let ez = avaliar(&x(1.5, 50e3, 500e3, 0.0, 1000.0, &[0.0; 4])).unwrap();
    assert!(perto(ez[Y_E], 3_750.0, 1e-12), "{ez:?}");
}

/// EU: perfil uniforme de 30 cm em 1,6 m (A 40 kN/m, B 600 kN/m²) com 2 a 6 estações = L·(A·C + B·C²/2 + A²/2B)
/// = 64 533,333… J, o caso de cabeça; ET: triangular 0 → 40 cm em 1,2 m (A 30, B 400) = 21 350 J com 2 a 6.
#[test]
fn eu_et_uniforme_e_triangular_em_toda_contagem() {
    let (l, a, b, c) = (1.6, 40e3, 600e3, 0.30);
    let cabeca = l * (a * c + b * c * c / 2.0 + a * a / (2.0 * b));
    assert!(perto(cabeca, 64_533.333_333_333_3, 1e-14));
    for n in 2..=6 {
        let e = avaliar(&x(l, a, b, 0.0, 1300.0, &vec![c; n])).unwrap()[Y_E];
        assert!(perto(e, cabeca, 1e-12), "EU n = {n}: {e}");
        let tri: Vec<f64> = (0..n).map(|k| 0.4 * k as f64 / (n - 1) as f64).collect();
        let e = avaliar(&x(1.2, 30e3, 400e3, 0.0, 1300.0, &tri)).unwrap()[Y_E];
        assert!(perto(e, 21_350.0, 1e-12), "ET n = {n}: {e}");
        // o triangular ao contrário (a ponta zero do outro lado) dá o mesmo
        let inv: Vec<f64> = tri.iter().rev().copied().collect();
        assert!(perto(avaliar(&x(1.2, 30e3, 400e3, 0.0, 1300.0, &inv)).unwrap()[Y_E], 21_350.0, 1e-12), "ET invertido n = {n}");
    }
}

/// As fórmulas fechadas do manual (NHTSA 1986, eq. 2.50 com 2 estações, 2.49 com 4, 2.48 com 6 com o "2" do C₅²)
/// e, para qualquer contagem, a integral de A·C + B·C²/2 + G por Simpson em cada trecho (exata: C² é quadrático em
/// cada trecho), contra o modelo, numa grade de perfis (uniforme, triangular, zero numa ponta, zero nas duas, um
/// pico e perfis quaisquer) com 2 a 6 estações, a 10⁻¹².
#[test]
fn formas_fechadas_do_manual_e_simpson() {
    fn manual(l: f64, a: f64, b: f64, c: &[f64]) -> f64 {
        let g = a * a / (2.0 * b);
        match c.len() {
            2 => l * (a / 2.0 * (c[0] + c[1]) + b / 6.0 * (c[0] * c[0] + c[0] * c[1] + c[1] * c[1]) + g),
            4 => {
                let s1 = c[0] + 2.0 * c[1] + 2.0 * c[2] + c[3];
                let s2 = c[0] * c[0] + 2.0 * c[1] * c[1] + 2.0 * c[2] * c[2] + c[3] * c[3] + c[0] * c[1] + c[1] * c[2] + c[2] * c[3];
                l / 3.0 * (a / 2.0 * s1 + b / 6.0 * s2 + 3.0 * g)
            }
            6 => {
                let s1 = c[0] + 2.0 * (c[1] + c[2] + c[3] + c[4]) + c[5];
                let mut s2 = c[0] * c[0] + c[5] * c[5];
                for k in 1..5 {
                    s2 += 2.0 * c[k] * c[k];
                }
                for k in 0..5 {
                    s2 += c[k] * c[k + 1];
                }
                l / 5.0 * (a / 2.0 * s1 + b / 6.0 * s2 + 5.0 * g)
            }
            _ => f64::NAN,
        }
    }
    fn simpson(l: f64, a: f64, b: f64, c: &[f64]) -> f64 {
        let h = l / (c.len() - 1) as f64;
        let f = |x: f64| a * x + b * x * x / 2.0 + a * a / (2.0 * b);
        c.windows(2).map(|w| h / 6.0 * (f(w[0]) + 4.0 * f((w[0] + w[1]) / 2.0) + f(w[1]))).sum()
    }
    let mut perfis: Vec<Vec<f64>> = Vec::new();
    for n in 2..=6_usize {
        let t = |k: usize| k as f64 / (n - 1) as f64;
        perfis.push(vec![0.25; n]);
        perfis.push((0..n).map(|k| 0.6 * t(k)).collect());
        perfis.push((0..n).map(|k| if k == 0 { 0.0 } else { 0.2 }).collect());
        perfis.push((0..n).map(|k| if k == 0 || k == n - 1 { 0.0 } else { 0.3 }).collect());
        perfis.push((0..n).map(|k| 0.4 * (1.0 - (2.0 * t(k) - 1.0).abs())).collect());
        perfis.push((0..n).map(|k| [0.05, 0.42, 0.13, 0.0, 0.77, 0.31][k]).collect());
        perfis.push(vec![0.0; n]);
    }
    let mut com_manual = 0;
    for c in &perfis {
        for (l, a, b) in [(1.6, 50e3, 500e3), (0.3, 0.0, 100e3), (2.5, 100e3, 2_000e3), (1.2, 35e3, 1_200e3)] {
            let e = avaliar(&x(l, a, b, 0.0, 1300.0, c)).unwrap()[Y_E];
            let s = simpson(l, a, b, c);
            assert!(perto(e, s, 1e-12), "{c:?} {l} {a} {b}: {e} × Simpson {s}");
            if matches!(c.len(), 2 | 4 | 6) {
                let m = manual(l, a, b, c);
                assert!(perto(e, m, 1e-12), "{c:?} {l} {a} {b}: {e} × manual {m}");
                com_manual += 1;
            }
        }
    }
    assert_eq!(com_manual, 3 * 7 * 4);
    // zero numa ponta com 3 e 5 estações (L 1, A 30, B 400), por trechos à mão: 10 958,333… e 6 791,666… J
    let e3 = avaliar(&x(1.0, 30e3, 400e3, 0.0, 1300.0, &[0.0, 0.2, 0.2])).unwrap()[Y_E];
    let e5 = avaliar(&x(1.0, 30e3, 400e3, 0.0, 1300.0, &[0.0, 0.1, 0.2, 0.1, 0.0])).unwrap()[Y_E];
    assert!(perto(e3, 10_958.333_333_333_3, 1e-12) && perto(e5, 6_791.666_666_666_7, 1e-12), "{e3} {e5}");
}

/// A ordem das estações não muda E (a soma é simétrica), a 10⁻¹².
#[test]
fn estacoes_na_ordem_inversa() {
    for c in [&EN1_C[..], &[0.15, 0.25, 0.20, 0.10], &[0.0, 0.3, 0.05], &[0.8, 0.0]] {
        let inv: Vec<f64> = c.iter().rev().copied().collect();
        let (a, b) = (avaliar(&x(1.6, 50e3, 500e3, 20.0, 1300.0, c)).unwrap(), avaliar(&x(1.6, 50e3, 500e3, 20.0, 1300.0, &inv)).unwrap());
        assert!(perto(a[Y_E], b[Y_E], 1e-12) && perto(a[Y_EBS], b[Y_EBS], 1e-12), "{c:?}");
    }
}

/// AM (NHTSA 1986, fig. 1.35, p. 1.180, amostra 1, veículo 2; Hicks 1993 Tab. 1, lateral, classe 2): A 140,4 lb/in,
/// B 66,7 lb/in², L 95 in, C 0/5/10/7/5/3 in, α 40° (PDOF 50°) → 40 805,43 J = 30 096,5 ft·lb, contra 30 100,4
/// impressos (−0,013 %). Revisão M7: o veículo 1 da mesma amostra também se reproduz com a categoria de rigidez que a
/// entrada declara (9, não 4): `amostra_1_os_dois_veiculos_com_a_categoria_declarada`.
#[test]
fn am_amostra_do_manual_em_unidades_da_fonte() {
    let pol = |v: f64| v * IN_M;
    let cs: Vec<f64> = [0.0, 5.0, 10.0, 7.0, 5.0, 3.0].iter().map(|c| pol(*c)).collect();
    let xx = x(pol(95.0), grandeza::para_si(Unidade::LbIn, 140.4), grandeza::para_si(Unidade::LbIn2, 66.7), 40.0, 1300.0, &cs);
    let e = avaliar(&xx).unwrap()[Y_E];
    assert!(perto(e, 40_805.432_150_710_7, 1e-9), "{e}");
    let ft_lb = LBF_N * 12.0 * IN_M;
    assert!(perto(e / ft_lb, 30_096.542_239_265_8, 1e-9));
    let impresso = 30_100.4;
    assert!(((e / ft_lb - impresso) / impresso * 100.0 - (-0.0128)).abs() < 0.0005, "{}", (e / ft_lb - impresso) / impresso * 100.0);
}

/// EHf (Hicks 1993, p. 64; b₀ 5 mph: A 288,2 lb/in, B 66,3 lb/in²; W 4 839 lb, L 77,5 in, C 26,25 in uniforme; a
/// fonte dá 35,2 mph): E 271 744,30 J = 2 405 139,75 in·lb; EBS 56,648321 km/h = 35,1996 mph, que arredonda a 35,2.
#[test]
fn ehf_hicks_nas_duas_unidades() {
    let m = 4839.0 * 0.453_592_37;
    assert!(perto(m, 2_194.933_478_43, 1e-12));
    let xx = x(77.5 * IN_M, grandeza::para_si(Unidade::LbIn, 288.2), grandeza::para_si(Unidade::LbIn2, 66.3), 0.0, m, &[26.25 * IN_M; 2]);
    let y = avaliar(&xx).unwrap();
    assert!(perto(y[Y_E], 271_744.303_674_263, 1e-9), "{}", y[Y_E]);
    // nas unidades da fonte: E = L·(A·C + B·C²/2 + A²/2B) em in·lb
    let e_inlb = 77.5 * (288.2 * 26.25 + 66.3 * 26.25 * 26.25 / 2.0 + 288.2 * 288.2 / (2.0 * 66.3));
    assert!(perto(y[Y_E] / (LBF_N * IN_M), e_inlb, 1e-9) && perto(e_inlb, 2_405_139.752_062, 1e-12));
    let mph = kmh(y[Y_EBS]) / 1.609_344;
    assert!(perto(kmh(y[Y_EBS]), 56.648_320_934_86, 1e-9) && formato::arredondar(mph, 1) == "35,2", "{mph}");
}

/// EH (Hicks 1993, p. 64, em SI): v_t 35,2 mph, b₀ 5 mph → A 50 465,2739716 N/m e B 457 158,237403 N/m² (288,164
/// lb/in e 66,305 lb/in²; a fonte, com g 386,04 in/s², 288,2 e 66,3); o perfil do próprio ensaio devolve v_t.
#[test]
fn eh_ensaio_de_hicks() {
    let (vt, mt, ct, lt, b0) = (35.2 * 0.447_04, 4839.0 * 0.453_592_37, 26.25 * IN_M, 77.5 * IN_M, 5.0 * 0.447_04);
    assert!(perto(kmh(vt), 56.648_908_8, 1e-12) && perto(kmh(b0), 8.046_72, 1e-12));
    let y = avaliar_e(&xe(lt, 0.0, mt, vt, mt, ct, lt, b0, &[ct; 6])).unwrap();
    assert!(perto(y[Y_A], 50_465.273_971_6, 1e-11) && perto(y[Y_B], 457_158.237_403, 1e-11), "{y:?}");
    assert!(perto(y[Y_EBS], vt, 1e-12), "{} × {vt}", y[Y_EBS]);
    assert_eq!(formato::arredondar(grandeza::de_si(Unidade::LbIn, y[Y_A]), 1), "288,2");
    assert_eq!(formato::arredondar(grandeza::de_si(Unidade::LbIn2, y[Y_B]), 1), "66,3");
}

/// EE1: ensaio 1400 kg, 56 km/h, 50 cm, 1,50 m, b₀ 8 km/h; caso 1,40 m, 30/35/40/30 cm, 1250 kg.
#[test]
fn ee1_ensaio_do_contrato() {
    let xx = ee1();
    let c = conta_ensaio(&forma_e(4), &xx).unwrap();
    assert!(perto(c.b1, 26.666_666_666_666_7, 1e-12), "{}", c.b1);
    let y = avaliar_e(&xx).unwrap();
    assert!(perto(y[Y_A], 55_308.641_975_308_6, 1e-12) && perto(y[Y_B], 663_703.703_703_704, 1e-12), "{y:?}");
    assert!(perto(y[Y_E], 87_627.325_102_880_7, 1e-12) && perto(kmh(y[Y_EBS]), 42.626_754_665_7, 1e-11), "{y:?}");
    // o perfil do próprio ensaio devolve 56 km/h para qualquer b₀ (A e B do mesmo b₀)
    for b0 in [0.0, 1.0, 5.0, 8.0, 12.0, 30.0] {
        let y = avaliar_e(&xe(1.5, 0.0, 1400.0, 56.0 / 3.6, 1400.0, 0.5, 1.5, b0 / 3.6, &[0.5; 3])).unwrap();
        assert!(perto(kmh(y[Y_EBS]), 56.0, 1e-12), "b₀ {b0}: {}", kmh(y[Y_EBS]));
    }
}

/// EF1: b₀ = v_t (56 km/h) e acima → `limiar_acima_do_ensaio`; sem estações aceitas ou com `x`/`y` de tamanho
/// errado → `entrada_invalida`; massa zero → não finito.
#[test]
fn falhas() {
    let mut xx = ee1();
    xx[XE_B0] = 56.0 / 3.6;
    assert_eq!(avaliar_e(&xx), Err(Falha(falha::LIMIAR_ACIMA_DO_ENSAIO)));
    xx[XE_B0] = 57.0 / 3.6;
    assert_eq!(avaliar_e(&xx), Err(Falha(falha::LIMIAR_ACIMA_DO_ENSAIO)));
    let f = forma(6);
    let mut y = vec![0.0; 2];
    assert_eq!(EnergiaV1.avaliar(&f, &en1()[..10], &mut y), Err(Falha(codigo::ENTRADA_INVALIDA)));
    assert_eq!(EnergiaV1.avaliar(&f, &en1(), &mut y[..1]), Err(Falha(codigo::ENTRADA_INVALIDA)));
    assert_eq!(EnergiaEnsaioV1.avaliar(&forma_e(4), &ee1(), &mut [0.0; 2]), Err(Falha(codigo::ENTRADA_INVALIDA)));
    assert_eq!(energia_do_perfil(1.0, 1.0, 1.0, 0.0, 1.0, &[0.1]), Err(Falha(codigo::ENTRADA_INVALIDA)));
    assert_eq!(energia_do_perfil(1.0, 1.0, 1.0, 0.0, 1.0, &[0.1; 7]), Err(Falha(codigo::ENTRADA_INVALIDA)));
    assert_eq!(avaliar(&x(1.6, 50e3, 500e3, 0.0, 0.0, &EN1_C)), Err(Falha(falha::NAO_FINITO)));
}

/// `avaliar` pura (os mesmos bits em duas chamadas) e as posições pela `forma`, nos dois modelos.
#[test]
fn avaliar_pura_e_posicoes() {
    for xx in [en1(), x(0.3, 0.0, 100e3, -45.0, 60_000.0, &[0.8, 0.0]), x(2.5, 100e3, 2e6, 45.0, 1.0, &[0.1, 0.0, 0.4, 0.2, 0.33])] {
        let n = xx.len() - X_ESTACOES;
        let (mut y1, mut y2) = (vec![f64::NAN; 2], vec![0.0; 2]);
        EnergiaV1.avaliar(&forma(n), &xx, &mut y1).unwrap();
        EnergiaV1.avaliar(&forma(n), &xx, &mut y2).unwrap();
        assert_eq!(y1.iter().map(|v| v.to_bits()).collect::<Vec<_>>(), y2.iter().map(|v| v.to_bits()).collect::<Vec<_>>());
    }
    let xx = ee1();
    let (mut y1, mut y2) = (vec![f64::NAN; 4], vec![0.0; 4]);
    EnergiaEnsaioV1.avaliar(&forma_e(4), &xx, &mut y1).unwrap();
    EnergiaEnsaioV1.avaliar(&forma_e(4), &xx, &mut y2).unwrap();
    assert_eq!(y1.iter().map(|v| v.to_bits()).collect::<Vec<_>>(), y2.iter().map(|v| v.to_bits()).collect::<Vec<_>>());
    // posições pela forma: a conta à mão (2 estações) nas saídas que a forma aponta
    let f = forma(2);
    let mut v = vec![f64::NAN; 7];
    for ((c, i), val) in [("l", 0), ("a", 0), ("b", 0), ("alfa", 0), ("m", 0), ("c", 0), ("c", 1)].into_iter().zip([2.0, 30e3, 400e3, 0.0, 1000.0, 0.1, 0.3]) {
        v[f.entrada(c, i).unwrap()] = val;
    }
    let mut y = vec![f64::NAN; 2];
    EnergiaV1.avaliar(&f, &v, &mut y).unwrap();
    let e: f64 = 2.0 * (30e3 * (0.1 + 0.3) / 2.0 + 400e3 * (0.1 * 0.1 + 0.1 * 0.3 + 0.3 * 0.3) / 6.0 + 30e3 * 30e3 / (2.0 * 400e3));
    assert_eq!(y[f.saida(energia::SAIDA_E, 0).unwrap()].to_bits(), e.to_bits());
    assert_eq!(y[f.saida("ebs", 0).unwrap()].to_bits(), (2.0 * e / 1000.0).sqrt().to_bits());
    let f = forma_e(2);
    let mut v = vec![f64::NAN; 10];
    let chaves = [("l", 0), ("alfa", 0), ("m", 0), ("v_t", 0), ("m_t", 0), ("c_t", 0), ("l_t", 0), ("b0", 0), ("c", 0), ("c", 1)];
    for ((c, i), val) in chaves.into_iter().zip([1.5, 0.0, 1400.0, 15.0, 1400.0, 0.5, 1.5, 2.0, 0.5, 0.5]) {
        v[f.entrada(c, i).unwrap()] = val;
    }
    let mut y = vec![f64::NAN; 4];
    EnergiaEnsaioV1.avaliar(&f, &v, &mut y).unwrap();
    let b1: f64 = (15.0 - 2.0) / 0.5;
    assert_eq!(y[f.saida("a", 0).unwrap()].to_bits(), (1400.0 * 2.0 * b1 / 1.5).to_bits());
    assert_eq!(y[f.saida("b", 0).unwrap()].to_bits(), (1400.0 * b1 * b1 / 1.5).to_bits());
    assert!(perto(y[f.saida("ebs", 0).unwrap()], 15.0, 1e-14));
}

/// Só `mat::tan` e `mat::raiz` no modelo.
#[test]
fn so_tan_e_raiz() {
    let fonte = include_str!("modelos/energia.rs");
    let usados: Vec<&str> = fonte.match_indices("mat::").map(|(i, _)| fonte[i + 5..].split(|c: char| !c.is_alphanumeric() && c != '_').next().unwrap()).collect();
    assert!(usados.contains(&"tan") && usados.contains(&"raiz"), "{usados:?}");
    assert!(usados.iter().all(|u| ["tan", "raiz"].contains(u)), "{usados:?}");
    assert!(!fonte.contains(".tan()") && !fonte.contains(".sqrt()") && !fonte.contains(".powi(") && !fonte.contains(".powf("));
}

// ---------------------------------------------------------------------------
// Avisos do modelo

fn codigos_de(modelo: &dyn Modelo, f: &Forma, xx: &[f64]) -> Vec<(String, Option<String>)> {
    // todas fixas (revisão M7: α com incerteza também dá `forca_obliqua`)
    let (fixas, falsos) = (vec![true; xx.len()], vec![false; xx.len()]);
    modelo.avisos(f, &ContextoAvisos { centrais: xx, sem_incerteza: &fixas, no_padrao: &falsos }).into_iter().map(|a| (a.codigo, a.chave)).collect()
}

/// `rigidez_sem_incerteza` só no modelo dos A e B dados (na entrada `a`); `rigidez_do_ensaio` só no do ensaio;
/// `perfil_fora_do_protocolo` com 3 e 5 estações e não com 2, 4, 6; `forca_obliqua` com α ≠ 0; as quatro ressalvas
/// sempre (com `exatidao_do_metodo`); na ordem do catálogo.
#[test]
fn avisos_do_modelo() {
    let sempre = [codigo::PREMISSAS_DA_ENERGIA, codigo::EBS_NAO_E_VELOCIDADE, codigo::RESTITUICAO_IGNORADA, codigo::EXATIDAO_DO_METODO];
    for n in 2..=6_usize {
        for alfa in [0.0, 30.0, -10.0] {
            let xx = x(1.6, 50e3, 500e3, alfa, 1300.0, &vec![0.2; n]);
            let lista = codigos_de(&EnergiaV1, &forma(n), &xx);
            let mut esperado = vec![(codigo::RIGIDEZ_SEM_INCERTEZA.to_string(), Some("a".to_string()))];
            if n == 3 || n == 5 {
                esperado.push((codigo::PERFIL_FORA_DO_PROTOCOLO.into(), None));
            }
            let mut ressalvas: Vec<&str> = sempre.to_vec();
            if alfa != 0.0 {
                ressalvas.push(codigo::FORCA_OBLIQUA);
            }
            ressalvas.sort_by_key(|c| avisos::ordem(c));
            esperado.extend(ressalvas.iter().map(|c| (c.to_string(), None)));
            assert_eq!(lista, esperado, "n {n}, α {alfa}");
            let xe_ = xe(1.6, alfa, 1300.0, 15.0, 1400.0, 0.5, 1.5, 2.0, &vec![0.2; n]);
            let lista = codigos_de(&EnergiaEnsaioV1, &forma_e(n), &xe_);
            let mut ressalvas: Vec<&str> = sempre.to_vec();
            ressalvas.push(codigo::RIGIDEZ_DO_ENSAIO);
            if alfa != 0.0 {
                ressalvas.push(codigo::FORCA_OBLIQUA);
            }
            ressalvas.sort_by_key(|c| avisos::ordem(c));
            let mut esperado: Vec<(String, Option<String>)> = Vec::new();
            if n == 3 || n == 5 {
                esperado.push((codigo::PERFIL_FORA_DO_PROTOCOLO.into(), None));
            }
            esperado.extend(ressalvas.iter().map(|c| (c.to_string(), None)));
            assert_eq!(lista, esperado, "ensaio n {n}, α {alfa}");
            assert!(!lista.iter().any(|(c, _)| c == codigo::RIGIDEZ_SEM_INCERTEZA || c == codigo::RIGIDEZ_DA_FROTA));
        }
    }
    assert_eq!(avisos::nivel(codigo::RIGIDEZ_SEM_INCERTEZA), Nivel::Pericial);
}

// ---------------------------------------------------------------------------
// Memória

fn campos(p: &PassoMemoria) -> [&str; 6] {
    [&p.simbolo, &p.descricao, &p.expressao, &p.substituido, &p.resultado, &p.typst]
}

/// Casas das saídas sem incerteza (D-A: quatro significativos), na unidade de exibição.
fn casas_fixas(y: &[f64]) -> Vec<i32> {
    let un = [Unidade::KmH, Unidade::Kj, Unidade::KnM, Unidade::KnM2];
    y.iter().zip(un).map(|(v, u)| formato::casas_do_valor(grandeza::de_si(u, *v), 0.0)).collect()
}

/// Memória de EN1 caractere a caractere: Δw, G, um passo por trecho, a soma, o kJ, a EBS em m/s e em km/h.
#[test]
fn memoria_de_en1() {
    let xx = en1();
    let casas = casas_fixas(&avaliar(&xx).unwrap());
    assert_eq!(casas, [2, 2]);
    let p = EnergiaV1.memoria(&forma(6), &xx, &casas).unwrap();
    let r = "Energia de deformação";
    let trecho = |i: usize, j: usize, ci: &str, cj: &str, res: &str| -> [String; 6] {
        let (si, sj) = (char::from_u32(0x2080 + i as u32).unwrap(), char::from_u32(0x2080 + j as u32).unwrap());
        [
            format!("E{si}{sj}"),
            format!("{r} · Estação {i} a {j}"),
            format!("E{si}{sj} = Δw·[A·(C{si} + C{sj})/2 + B·(C{si}² + C{si}·C{sj} + C{sj}²)/6 + G]"),
            format!("E{si}{sj} = 0,32 × [50000 × ({ci} + {cj})/2 + 500000 × ({ci}² + {ci} × {cj} + {cj}²)/6 + 2500]"),
            format!("{res} J"),
            format!(
                r#"E_({i}{j}) &= Delta w [A (C_{i} + C_{j}) / 2 + B (C_{i}^2 + C_{i} C_{j} + C_{j}^2) / 6 + G] \ &= "0,32" times ["50000" times ("{ci}" + "{cj}") / 2 + "500000" times ("{ci}"^2 + "{ci}" times "{cj}" + "{cj}"^2) / 6 + "2500"] \ &= "{res} J""#
            ),
        ]
    };
    let s = |a: [&str; 6]| a.map(str::to_string);
    let esperado: Vec<[String; 6]> = vec![
        s(["Δw", "Espaçamento entre estações", "Δw = L/(n − 1)", "Δw = 1,6/(6 − 1)", "0,32 m", r#"Delta w &= L / (n - 1) \ &= "1,6" / (6 - 1) \ &= "0,32 m""#]),
        s(["G", "Energia sem deformação permanente por largura", "G = A²/(2B)", "G = 50000²/(2 × 500000)", "2500 J/m", r#"G &= A^2 / (2 B) \ &= "50000"^2 / (2 times "500000") \ &= "2500 J/m""#]),
        trecho(1, 2, "0,1", "0,2", "5066,67"),
        trecho(2, 3, "0,2", "0,3", "9866,67"),
        trecho(3, 4, "0,3", "0,25", "11266,7"),
        trecho(4, 5, "0,25", "0,15", "7266,67"),
        trecho(5, 6, "0,15", "0,05", "3266,67"),
        s([
            "E",
            r,
            "E = E₁₂ + E₂₃ + E₃₄ + E₄₅ + E₅₆",
            "E = 5066,67 + 9866,67 + 11266,7 + 7266,67 + 3266,67",
            "36733,3 J",
            r#"E &= E_(12) + E_(23) + E_(34) + E_(45) + E_(56) \ &= "5066,67" + "9866,67" + "11266,7" + "7266,67" + "3266,67" \ &= "36733,3 J""#,
        ]),
        s(["E", r, "E [kJ] = E [J] ÷ 1000", "E = 36733,3 ÷ 1000", "36,73 kJ", r#"E &= "36733,3" div 1000 \ &= "36,73 kJ""#]),
        s([
            "v_EBS",
            "Velocidade equivalente de barreira (EBS)",
            "v_EBS = √(2E/m)",
            "v_EBS = √(2 × 36733,3/1300)",
            "7,5175 m/s",
            r#"v_"EBS" &= sqrt(2 E / m) \ &= sqrt(2 times "36733,3" / "1300") \ &= "7,5175 m/s""#,
        ]),
        s([
            "v_EBS",
            "Velocidade equivalente de barreira (EBS)",
            "v_EBS [km/h] = 3,6·v_EBS [m/s]",
            "v_EBS = 3,6 × 7,5175",
            "27,06 km/h",
            r#"v_"EBS" &= "3,6" times "7,5175" \ &= "27,06 km/h""#,
        ]),
    ];
    let obtido: Vec<[String; 6]> = p.iter().map(|q| campos(q).map(str::to_string)).collect();
    for (k, (o, e)) in obtido.iter().zip(&esperado).enumerate() {
        assert_eq!(o, e, "passo {}", k + 1);
    }
    assert_eq!(obtido.len(), esperado.len());
}

/// Memória de EE1: b₁, A e B do ensaio, depois os passos da energia com o A e o B impressos.
#[test]
fn memoria_de_ee1() {
    let xx = ee1();
    let casas = casas_fixas(&avaliar_e(&xx).unwrap());
    let p = EnergiaEnsaioV1.memoria(&forma_e(4), &xx, &casas).unwrap();
    assert_eq!(p.len(), 3 + 2 + 3 + 4);
    let esperado: [[&str; 5]; 3] = [
        ["b₁", "Coeficiente b₁ do ensaio", "b₁ = (v_t − b₀)/C_t", "b₁ = (15,5556 − 2,22222)/0,5", "26,6667 1/s"],
        ["A", "Rigidez A", "A = m_t·b₀·b₁/L_t", "A = 1400 × 2,22222 × 26,6667/1,5", "55308,6 N/m"],
        ["B", "Rigidez B", "B = m_t·b₁²/L_t", "B = 1400 × 26,6667²/1,5", "663700 N/m²"],
    ];
    for (q, e) in p.iter().zip(esperado) {
        assert_eq!(&campos(q)[..5], &e[..], "{}", q.simbolo);
    }
    assert_eq!(p[0].typst, r#"b_1 &= (v_t - b_0) / C_t \ &= ("15,5556" - "2,22222") / "0,5" \ &= "26,6667 1/s""#);
    assert_eq!(p[1].typst, r#"A &= m_t b_0 b_1 / L_t \ &= "1400" times "2,22222" times "26,6667" / "1,5" \ &= "55308,6 N/m""#);
    // os passos da energia usam o A e o B impressos
    assert_eq!(p[4].substituido, "G = 55308,6²/(2 × 663700)");
    assert!(p[5].substituido.starts_with("E₁₂ = 0,466667 × [55308,6 × (0,3 + 0,35)/2 + 663700 × "), "{}", p[5].substituido);
    assert_eq!(p[11].resultado, "42,63 km/h");
}

/// Os números impressos num texto, na ordem; "−" seguido de espaço é operador; dígito subscrito ou "²" não conta.
fn numeros(texto: &str) -> Vec<&str> {
    let cs: Vec<(usize, char)> = texto.char_indices().collect();
    let digito = |k: usize| cs.get(k).is_some_and(|(_, c)| c.is_ascii_digit());
    let (mut saida, mut i) = (Vec::new(), 0);
    while i < cs.len() {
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

fn casas_de(t: &str) -> i32 {
    t.split_once(',').map_or(0, |(_, d)| d.len() as i32)
}

/// O número do resultado, sem a unidade ("5066,67 J" → "5066,67").
fn valor(t: &str) -> String {
    t.split(' ').next().unwrap().to_string()
}

/// Refaz cada passo só com os números impressos (calculadora: `tan` e `√` comuns) e confere que os operandos são
/// as entradas (`formato::memoria` do SI) ou o resultado impresso de um passo anterior. Devolve (refeito, impresso).
fn refazer(p: &[PassoMemoria], ent: &[(&str, f64)]) -> Vec<(f64, String)> {
    let m = |chave: &str| formato::memoria(ent.iter().find(|(c, _)| *c == chave).unwrap().1);
    let mut feitos: Vec<(f64, String)> = Vec::new();
    let ultimo = |simbolo: &str, p: &[PassoMemoria], k: usize| -> String {
        valor(&p[..k].iter().rev().find(|q| q.simbolo == simbolo).unwrap_or_else(|| panic!("{simbolo} antes do passo {k}")).resultado)
    };
    let mut parcelas: Vec<String> = Vec::new();
    for (k, q) in p.iter().enumerate() {
        let ns = numeros(&q.substituido);
        let n: Vec<f64> = ns.iter().map(|t| le(t)).collect();
        let r = valor(&q.resultado);
        let refeito = match (q.simbolo.as_str(), q.expressao.as_str()) {
            ("b₁", _) => {
                assert_eq!(ns, [m("v_t"), m("b0"), m("c_t")]);
                (n[0] - n[1]) / n[2]
            }
            ("A", _) => {
                assert_eq!(ns, [m("m_t"), m("b0"), ultimo("b₁", p, k), m("l_t")]);
                n[0] * n[1] * n[2] / n[3]
            }
            ("B", _) => {
                assert_eq!(ns, [m("m_t"), ultimo("b₁", p, k), m("l_t")]);
                n[0] * n[1] * n[1] / n[2]
            }
            ("Δw", _) => {
                assert_eq!(ns[0], m("l"));
                n[0] / (n[1] - n[2])
            }
            ("G", _) => {
                let (a, b) = if p.iter().any(|q| q.simbolo == "b₁") { (ultimo("A", p, k), ultimo("B", p, k)) } else { (m("a"), m("b")) };
                assert_eq!(ns, [a.as_str(), "2", b.as_str()]);
                n[0] * n[0] / (n[1] * n[2])
            }
            (s, _) if s.starts_with('E') && s.len() > 1 => {
                let (a, b) = if p.iter().any(|q| q.simbolo == "b₁") { (ultimo("A", p, k), ultimo("B", p, k)) } else { (m("a"), m("b")) };
                let [dw, aa, c0, c1, dois, bb, c0b, c0c, c1b, c1c, seis, g] = ns[..] else { panic!("{}", q.substituido) };
                assert_eq!([dw, aa, bb, g, dois, seis], [ultimo("Δw", p, k).as_str(), a.as_str(), b.as_str(), ultimo("G", p, k).as_str(), "2", "6"]);
                assert!(c0 == c0b && c0 == c0c && c1 == c1b && c1 == c1c);
                parcelas.push(r.clone());
                let (c0, c1) = (le(c0), le(c1));
                le(dw) * (le(aa) * (c0 + c1) / 2.0 + le(bb) * (c0 * c0 + c0 * c1 + c1 * c1) / 6.0 + le(g))
            }
            ("E", e) if e.starts_with("E = (1 + tan²α)") => {
                assert_eq!(ns[0], "1");
                assert_eq!(ns[2..], parcelas.iter().map(String::as_str).collect::<Vec<_>>()[..]);
                assert_eq!(n[1], le(&formato::memoria(grandeza::de_si(Unidade::Grau, ent.iter().find(|(c, _)| *c == "alfa").unwrap().1))));
                let t = (n[1] * std::f64::consts::PI / 180.0).tan();
                (1.0 + t * t) * n[2..].iter().sum::<f64>()
            }
            ("E", e) if e.starts_with("E = E") => {
                assert_eq!(ns, parcelas.iter().map(String::as_str).collect::<Vec<_>>());
                n.iter().sum()
            }
            ("E", _) => {
                assert_eq!(ns, [feitos.last().unwrap().1.as_str(), "1000"]);
                n[0] / 1000.0
            }
            ("v_EBS", e) if e.starts_with("v_EBS = √") => {
                assert_eq!(ns, ["2", ultimo("E", p, k - 1).as_str(), m("m").as_str()]);
                (n[0] * n[1] / n[2]).sqrt()
            }
            ("v_EBS", _) => {
                assert_eq!(ns, ["3,6", feitos.last().unwrap().1.as_str()]);
                n[0] * n[1]
            }
            (s, _) => panic!("passo {s}"),
        };
        feitos.push((refeito, r));
    }
    feitos
}

/// D-R numa grade (L 0,3–2,5 m; C 0–80 cm; A 0–100 kN/m; B 100–2000 kN/m²; 2 a 6 estações; α −45° a 45°; e o
/// ensaio com b₀ de 0 a 30 km/h; 0, 1, 2, 4 e 6 casas pedidas e as sem incerteza): cada passo refeito com os
/// operandos impressos, arredondado às casas impressas, fica a ±1 na última; o impresso é o exato arredondado; os
/// intermediários com no máximo seis significativos e as saídas com no máximo as casas pedidas.
#[test]
fn memoria_fecha_na_calculadora() {
    let perfis: [&[f64]; 8] = [
        &[0.0, 0.8],
        &[0.33, 0.12, 0.0],
        &[0.15, 0.25, 0.2, 0.1],
        &[0.15, 0.25, 0.2, 0.1, 0.05],
        &EN1_C,
        &[0.8, 0.8, 0.8, 0.8, 0.8, 0.8],
        &[0.0, 0.0, 0.0],
        &[0.011, 0.777, 0.123_45, 0.4, 0.0, 0.5],
    ];
    let (mut casos, mut passos, mut diferem) = (0_u32, 0_u32, 0_u32);
    let mut conferir = |p: &[PassoMemoria], ent: &[(&str, f64)], exatos: &[f64], pedidas: &[i32], saidas: &[(usize, usize)], onde: &str| {
        let feitos = refazer(p, ent);
        assert_eq!(feitos.len(), exatos.len(), "{onde}");
        for (k, ((refeito, impresso), exato)) in feitos.iter().zip(exatos).enumerate() {
            let teto = saidas.iter().find(|(passo, _)| *passo == k).map_or_else(|| formato::casas_significativas(*exato, 6), |(_, j)| pedidas[*j]);
            let casas = if impresso.contains(',') {
                casas_de(impresso)
            } else {
                (-2..=teto.min(0)).rev().find(|c| formato::arredondar(*exato, *c) == *impresso).unwrap_or_else(|| panic!("{onde}: {impresso}"))
            };
            assert!(casas <= teto.max(-2), "{onde}: passo {} com {casas} casas", k + 1);
            assert_eq!(le(impresso), le(&formato::arredondar(*exato, casas)), "{onde}: passo {}", k + 1);
            let u = ((le(&formato::arredondar(*refeito, casas)) - le(impresso)).abs() * 10_f64.powi(casas)).round() as u32;
            assert!(u <= 1, "{onde}: passo {} refeito {refeito} × {impresso}", k + 1);
            diferem += u32::from(u > 0);
            passos += 1;
        }
    };
    for l in [0.3, 1.234_5, 2.5] {
        for (a, b) in [(0.0, 100e3), (13.5e3, 777e3), (50_471.553_918, 457_122.4), (100e3, 2_000e3), (61_234.5, 123_456.7)] {
            for alfa in [-45.0, -12.5, 0.0, 30.0, 45.0] {
                for (ip, cs) in perfis.iter().enumerate() {
                    let n = cs.len();
                    let xx = x(l, a, b, alfa, 1_234.5, cs);
                    let c = conta(&forma(n), &xx).unwrap();
                    let cf = casas_fixas(&[c.ebs, c.e]);
                    let mut exatos = vec![c.dw, c.g];
                    exatos.extend(&c.trechos[..n - 1]);
                    exatos.extend([c.e, c.e / 1000.0, c.ebs, kmh(c.ebs)]);
                    let ent: Vec<(&str, f64)> = vec![("l", l), ("a", a), ("b", b), ("alfa", xx[X_ALFA]), ("m", 1_234.5)];
                    let fim = exatos.len();
                    for pedidas in [vec![0; 2], vec![1; 2], vec![2; 2], vec![4; 2], vec![6; 2], cf.clone()] {
                        let p = EnergiaV1.memoria(&forma(n), &xx, &pedidas).unwrap();
                        conferir(&p, &ent, &exatos, &pedidas, &[(fim - 3, Y_E), (fim - 1, Y_EBS)], &format!("L {l} A {a} B {b} α {alfa} perfil {ip} {pedidas:?}"));
                    }
                    casos += 1;
                }
            }
        }
    }
    // o ensaio (b₀ de 0 a 30 km/h)
    for b0 in [0.0, 3.3, 8.0, 12.0, 30.0] {
        for (vt, mt, ct, lt) in [(56.0, 1400.0, 0.5, 1.5), (35.2 * 1.609_344, 2_194.933_478_43, 0.666_75, 1.968_5), (120.0, 900.0, 0.123_4, 0.77)] {
            for (ip, cs) in perfis.iter().enumerate() {
                let n = cs.len();
                let xx = xe(1.4, 20.0, 1_250.0, vt / 3.6, mt, ct, lt, b0 / 3.6, cs);
                let c = conta_ensaio(&forma_e(n), &xx).unwrap();
                let cf = casas_fixas(&[c.ebs, c.e, c.a, c.b]);
                let mut exatos = vec![c.b1, c.a, c.b, c.dw, c.g];
                exatos.extend(&c.trechos[..n - 1]);
                exatos.extend([c.e, c.e / 1000.0, c.ebs, kmh(c.ebs)]);
                let ent: Vec<(&str, f64)> =
                    vec![("l", 1.4), ("alfa", xx[XE_ALFA]), ("m", 1_250.0), ("v_t", xx[XE_VT]), ("m_t", mt), ("c_t", ct), ("l_t", lt), ("b0", xx[XE_B0])];
                let fim = exatos.len();
                for pedidas in [vec![0; 4], vec![2; 4], vec![6; 4], cf.clone()] {
                    let p = EnergiaEnsaioV1.memoria(&forma_e(n), &xx, &pedidas).unwrap();
                    conferir(&p, &ent, &exatos, &pedidas, &[(fim - 3, Y_E), (fim - 1, Y_EBS)], &format!("ensaio b₀ {b0} v_t {vt} perfil {ip} {pedidas:?}"));
                }
                casos += 1;
            }
        }
    }
    let medido = format!("{casos} casos; {passos} passos; última casa refeita difere em {diferem}");
    println!("memoria_fecha_na_calculadora (energia): {medido}");
    assert!(casos > 600 && passos > 35_000, "{medido}");
}

/// Cada `typst` da memória (EN1, EN2 com α, α negativo, EE1, duas estações) e as fórmulas dos dois modelos compilam no
/// gerador do relatório, em PDF comum e em PDF/A-2b, sem aviso; os números aparecem no texto.
#[test]
fn typst_da_memoria_compila_no_relatorio() {
    use crate::relatorio_pdf::{self, Entrada, Modelo as ModeloPdf};
    let mut equacoes = Vec::new();
    for d in [EnergiaV1.descricao(), EnergiaEnsaioV1.descricao()] {
        equacoes.push(serde_json::json!({ "typst": d.formula_typst, "alt": d.formula }));
    }
    let mut juntar = |p: Vec<PassoMemoria>| {
        for q in p {
            equacoes.push(serde_json::json!({ "typst": q.typst, "alt": format!("{} = {}", q.substituido, q.resultado) }));
        }
    };
    for xx in [en1(), x(1.6, 50e3, 500e3, 30.0, 1300.0, &EN1_C), x(0.3, 0.0, 100e3, -45.0, 1.0, &[0.8, 0.0])] {
        let n = xx.len() - X_ESTACOES;
        juntar(EnergiaV1.memoria(&forma(n), &xx, &casas_fixas(&avaliar(&xx).unwrap())).unwrap());
    }
    let xx = ee1();
    juntar(EnergiaEnsaioV1.memoria(&forma_e(4), &xx, &casas_fixas(&avaliar_e(&xx).unwrap())).unwrap());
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
    for t in ["0,32 m", "2500 J/m", "27,06 km/h", "42,63 km/h", "26,6667 1/s", &format!("{MENOS}45°"), "36,73 kJ"] {
        assert!(texto.contains(t), "{t}");
    }
}

// ---------------------------------------------------------------------------
// Ponta a ponta por `calculo::calcular`

fn ctx() -> Contexto<'static> {
    Contexto { biblioteca: biblioteca::biblioteca(), versao_sicro: "6.4.0" }
}

fn doc(nome: &str) -> CalculoDoc {
    serde_json::from_value(ler(nome)).unwrap()
}

fn calcular(modelo_id: &str, entradas: &[EntradaVinculada], n: u32, semente: u64) -> ResultadoCalculo {
    let cfg = ConfigCalculo { n, semente, condicoes: vec![], correlacoes: vec![] };
    let p = PedidoCalculo { modelo_id, modelo_versao: 1, entradas, cenarios: &[], config: &cfg };
    let c = calculo::calcular(&p, &ctx()).unwrap();
    assert_eq!(c.estado, EstadoCalculo::Calculado, "{:?}", c.problemas);
    c.resultado.unwrap()
}

fn tem(r: &ResultadoCalculo, codigo: &str) -> bool {
    r.avisos.iter().any(|a| a.codigo == codigo)
}

const PROIBIDAS: [&str; 6] = ["confiança", "certeza", "comprovad", "culpa", "causa", "preferênc"];

/// As duas fixtures com N 200 000 e a semente delas: o central é a conta do centro (EN1; EE1 com b₀ 8,5 km/h) e a
/// média e as pontas do intervalo batem com a referência por fora (10⁶ sorteios, gerador Mersenne do Python, por lotes
/// para o erro-padrão; `adendos/f5/M7-construcao.md`) com |z| < 3. A frase leva a premissa do método, a frase da EBS
/// e, por último, o que o resultado não inclui; o destaque leva "EBS".
#[test]
fn fixtures_ponta_a_ponta() {
    // (fixture, modelo, central, [(p2,5, ep), (p97,5, ep), (média, ep)], oração final); ep = √(ep(2·10⁵)² + ep(ref)²)
    let casos: [(&str, &str, f64, [(f64, f64); 3], &str); 2] = [
        ("f5-energia-forma.json", energia::ID, 27.063_003_415_1, [(26.155_20, 0.003_5), (28.002_61, 0.003_0), (27.071_63, 0.001_3)], RESULTADO_SEM_RIGIDEZ),
        ("f5-energia-ensaio-forma.json", energia::ID_ENSAIO, 42.777_834_343_4, [(40.997_28, 0.003_3), (44.550_69, 0.006_0), (42.786_16, 0.002_3)], RESULTADO_SEM_ENSAIO),
    ];
    for (nome, id, central, refe, fim) in casos {
        let d = doc(nome);
        assert_eq!((d.config.n, d.modelo_id.as_str()), (200_000, id));
        let r = calcular(id, &d.entradas, d.config.n, d.config.semente);
        let base = calculo::cenario_base(&r).unwrap();
        assert_eq!((base.validas, base.falhas.len()), (200_000, 0), "{nome}");
        let desc = modelos_desc(id);
        let s = calculo::saida_principal(base, &desc).unwrap();
        assert!(perto(s.central.v, central, 1e-10), "{nome}: {}", s.central.v);
        for ((obtido, (v, ep)), qual) in [s.percentis.p2_5.v, s.percentis.p97_5.v, s.media.v].into_iter().zip(refe).zip(["p2,5", "p97,5", "média"]) {
            let z = (obtido - v) / ep;
            assert!(z.abs() < 3.0, "{nome} {qual}: {obtido} × {v}: z {z}");
        }
        let destaque = calculo::destaque(&r, &desc).unwrap();
        assert!(destaque.starts_with("EBS ") && destaque.contains(" km/h · "), "{destaque}");
        let inicio = format!("Admitidas as entradas e as distribuições do relatório de cálculo anexo, tratadas como independentes, e {PREMISSA_NORMAL}, {PREMISSA_ENERGIA}, estima-se a velocidade equivalente de barreira do veículo (a de um choque contra barreira rígida e fixa, na face danificada, com a mesma energia de deformação, que não é a velocidade de tráfego nem a de impacto) em ");
        assert!(r.conclusao.starts_with(&inicio), "{nome}: {}", r.conclusao);
        assert!(r.conclusao.ends_with(&format!("(simulação de Monte Carlo, 200.000 iterações).{fim}")), "{nome}: {}", r.conclusao);
        // "incerteza" contém "certeza": só a palavra solta conta
        let sem_incerteza = r.conclusao.to_lowercase().replace("incerteza", "");
        for p in PROIBIDAS {
            assert!(!sem_incerteza.contains(p), "{p}: {}", r.conclusao);
        }
        for c in [codigo::PREMISSAS_DA_ENERGIA, codigo::EBS_NAO_E_VELOCIDADE, codigo::RESTITUICAO_IGNORADA, codigo::EXATIDAO_DO_METODO] {
            assert!(tem(&r, c), "{nome}: {c}");
        }
        assert!(!tem(&r, codigo::RIGIDEZ_DA_FROTA) && !tem(&r, codigo::FORCA_OBLIQUA) && !tem(&r, codigo::PERFIL_FORA_DO_PROTOCOLO), "{nome}");
        assert_eq!(tem(&r, codigo::RIGIDEZ_SEM_INCERTEZA), id == energia::ID);
        assert_eq!(tem(&r, codigo::RIGIDEZ_DO_ENSAIO), id == energia::ID_ENSAIO);
        // a memória do resultado fecha com a do modelo no centro
        assert_eq!(base.memoria.last().unwrap().resultado, format!("{} km/h", s.central.t));
    }
}

fn modelos_desc(id: &str) -> DescricaoModelo {
    if id == energia::ID {
        EnergiaV1.descricao()
    } else {
        EnergiaEnsaioV1.descricao()
    }
}

fn ev(chave: &str, item: u32, unidade: Unidade, distribuicao: Distribuicao, procedencia: Procedencia) -> EntradaVinculada {
    EntradaVinculada { chave: chave.into(), item, unidade, distribuicao, procedencia }
}

fn informado() -> Procedencia {
    Procedencia::Informado(ProcInformado { fonte: "trena".into() })
}

fn fixo(valor: f64) -> Distribuicao {
    Distribuicao::Fixo { valor }
}

/// Entrada de biblioteca de teste (o `biblioteca.json` da F5 é do B4): Hicks 1993, Tab. 1, lateral, classe 2.
fn da_biblioteca(grandeza: &str, unidade: Unidade, valor: f64) -> Procedencia {
    let ref_ = crate::reconstrucao::modelos::energia::referencia_hicks();
    Procedencia::Biblioteca(ProcBiblioteca {
        versao: "teste".into(),
        entrada: EntradaBiblioteca {
            id: format!("teste_{grandeza}"),
            grandeza: grandeza.into(),
            rotulo: "Lateral · classe 2".into(),
            condicao: vec![],
            unidade,
            distribuicao: fixo(valor),
            fonte: ref_,
            conferencia: NivelConferencia::SecundariaAberta,
            conferido_em: "p. 57, Tab. 1".into(),
            observacao: String::new(),
            conjunto: Some("teste_c2".into()),
        },
    })
}

/// O caso EN1 sem incerteza, com A e B como pedidos.
fn en1_fixo(a: EntradaVinculada, b: EntradaVinculada, alfa: f64) -> Vec<EntradaVinculada> {
    let mut v = vec![
        ev("l", 0, Unidade::M, fixo(1.6), informado()),
        a,
        b,
        if alfa == 0.0 { ev("alfa", 0, Unidade::Grau, fixo(0.0), Procedencia::Padrao) } else { ev("alfa", 0, Unidade::Grau, fixo(alfa), informado()) },
        ev("m", 0, Unidade::Kg, fixo(1300.0), informado()),
    ];
    v.extend(EN1_C.iter().enumerate().map(|(k, c)| ev("c", k as u32, Unidade::Cm, fixo(c * 100.0), informado())));
    v
}

/// `rigidez_da_frota` pelo `calculo` com A ou B da biblioteca, e não com os dois informados; sem incerteza, a forma 4
/// da frase termina com `RESULTADO_SEM_RIGIDEZ`; α 30° dá `forca_obliqua` e a energia × 4/3.
#[test]
fn frota_pela_procedencia_e_frase_sem_incerteza() {
    let a_inf = ev("a", 0, Unidade::KnM, fixo(50.0), informado());
    let b_inf = ev("b", 0, Unidade::KnM2, fixo(500.0), informado());
    let r = calcular(energia::ID, &en1_fixo(a_inf.clone(), b_inf.clone(), 0.0), 1000, 1);
    assert!(!tem(&r, codigo::RIGIDEZ_DA_FROTA) && tem(&r, codigo::RIGIDEZ_SEM_INCERTEZA));
    assert!(r.conclusao.starts_with("Admitidos os valores do relatório de cálculo anexo, sem incerteza informada,"), "{}", r.conclusao);
    assert!(r.conclusao.ends_with(RESULTADO_SEM_RIGIDEZ) && r.conclusao.contains(PREMISSA_ENERGIA), "{}", r.conclusao);
    let base = calculo::cenario_base(&r).unwrap();
    assert_eq!(base.saidas.iter().find(|s| s.chave == "ebs").unwrap().central.t, "27,06");
    let a_bib = ev("a", 0, Unidade::KnM, fixo(50.0), da_biblioteca(energia::BIB_RIGIDEZ_A, Unidade::KnM, 50.0));
    let b_bib = ev("b", 0, Unidade::KnM2, fixo(500.0), da_biblioteca(energia::BIB_RIGIDEZ_B, Unidade::KnM2, 500.0));
    for (a, b) in [(a_bib.clone(), b_inf.clone()), (a_inf.clone(), b_bib.clone()), (a_bib, b_bib)] {
        let r = calcular(energia::ID, &en1_fixo(a, b, 0.0), 1000, 1);
        assert_eq!(r.avisos.iter().filter(|x| x.codigo == codigo::RIGIDEZ_DA_FROTA).count(), 1, "{:?}", r.avisos);
        let e = calculo::cenario_base(&r).unwrap().saidas.iter().find(|s| s.chave == "e").unwrap().central.v;
        assert!(perto(e, 36.733_333_333_3, 1e-11), "{e}");
    }
    let r = calcular(energia::ID, &en1_fixo(a_inf, b_inf, 30.0), 1000, 1);
    assert!(tem(&r, codigo::FORCA_OBLIQUA) && !r.conclusao.contains(PREMISSA_NORMAL), "{}", r.conclusao);
    let e = calculo::cenario_base(&r).unwrap().saidas.iter().find(|s| s.chave == "e").unwrap().central.v;
    assert!(perto(e, 48.977_777_777_8, 1e-11), "{e}");
}

/// A em lb/in e B em lb/in² dão a mesma energia que em kN/m e kN/m² (o fator vem do Rust); o passo de entrada da
/// memória mostra a conversão para o SI e fecha na calculadora com o fator impresso (4,44822 ÷ 0,0254).
#[test]
fn rigidez_em_lb_in_e_passo_de_entrada() {
    let (a_kn, b_kn) = (grandeza::de_si(Unidade::KnM, grandeza::para_si(Unidade::LbIn, 140.4)), grandeza::de_si(Unidade::KnM2, grandeza::para_si(Unidade::LbIn2, 66.7)));
    let lb = calcular(energia::ID, &en1_fixo(ev("a", 0, Unidade::LbIn, fixo(140.4), informado()), ev("b", 0, Unidade::LbIn2, fixo(66.7), informado()), 0.0), 1000, 1);
    let kn = calcular(energia::ID, &en1_fixo(ev("a", 0, Unidade::KnM, fixo(a_kn), informado()), ev("b", 0, Unidade::KnM2, fixo(b_kn), informado()), 0.0), 1000, 1);
    let e = |r: &ResultadoCalculo| calculo::cenario_base(r).unwrap().saidas.iter().find(|s| s.chave == "e").unwrap().central.v;
    assert!(perto(e(&lb), e(&kn), 1e-12), "{} × {}", e(&lb), e(&kn));
    let mem = &calculo::cenario_base(&lb).unwrap().memoria;
    let pa = mem.iter().find(|p| p.simbolo == "A").unwrap();
    assert_eq!(campos(pa)[2..5], ["A [N/m] = A [lb/in] × 4,44822 ÷ 0,0254", "A = 140,4 × 4,44822 ÷ 0,0254", "24587,8 N/m"]);
    assert_eq!(pa.typst, r#"A = "140,4" times "4,44822" div "0,0254" = "24587,8 N/m""#);
    let pb = mem.iter().find(|p| p.simbolo == "B").unwrap();
    assert_eq!(campos(pb)[2..5], ["B [N/m²] = B [lb/in²] × 4,44822 ÷ 0,0254²", "B = 66,7 × 4,44822 ÷ 0,0254²", "459880 N/m²"]);
    let pk = calculo::cenario_base(&kn).unwrap().memoria.iter().find(|p| p.simbolo == "A").cloned().unwrap();
    assert_eq!(pk.expressao, "A [N/m] = A [kN/m] × 1000");
    // os passos do modelo usam o A e o B que a entrada imprimiu
    assert!(mem.iter().any(|p| p.substituido == "G = 24587,8²/(2 × 459880)"));
    // D-R do passo de entrada numa grade: refeito com 4,44822 e 0,0254 a ±1 na última casa impressa
    let mut n = 0;
    for v in [0.1, 1.0, 12.3, 66.3, 77.2, 140.4, 288.2, 383.0, 999.9, 5_710.0, 9_999.9] {
        for (u, div) in [(Unidade::LbIn, IN_M), (Unidade::LbIn2, IN_M * IN_M)] {
            let t = formato::memoria(grandeza::para_si(u, v));
            let refeito = le(&formato::memoria(v)) * 4.448_22 / div;
            let casas = formato::casas_significativas(grandeza::para_si(u, v), 6);
            let d = ((le(&formato::arredondar(refeito, casas)) - le(&t)).abs() * 10_f64.powi(casas)).round();
            assert!(d <= 1.0, "{v} {u:?}: {t} × {refeito}");
            n += 1;
        }
    }
    assert_eq!(n, 22);
}

// ---------------------------------------------------------------------------
// Revisão M7

/// NHTSA 1986, amostra 1 (fig. 1.35): as entradas (p. 1.173 a 1.177) declaram a categoria de rigidez "9 2" (pergunta 5;
/// o "4 3300 2 2560" da pergunta 2 é a classe de tamanho, que a abertura leu como categoria). Com a Tab. 1.2 (p. 1.56 e
/// 1.57), A e B inteiros: veículo 1, frente, cat. 9 (373 lb/in, 38 lb/in²), L 70 in, C 15/12/10/7/3/2 in, PDOF −40°;
/// veículo 2, lateral, cat. 2 (140, 67), L 95 in, C 0/5/10/7/5/3 in, PDOF 50° (α 40°). As energias impressas (p. 1.180:
/// 63 792,5 e 30 100,4 ft·lb) ficam dentro da faixa que o arredondamento de A e B ao inteiro (±0,5) permite. Com a eq.
/// 2.48 como impressa (C₅² sem o 2) a do veículo 2 sai da faixa: o programa usa a forma com o 2 (M-F5-4). Sem o fator
/// 1 + tan²α, as duas saem da faixa: valida a força oblíqua em duas energias.
#[test]
fn amostra_1_os_dois_veiculos_com_a_categoria_declarada() {
    let pol = |v: f64| v * IN_M;
    let ft_lb = LBF_N * 12.0 * IN_M;
    let e_ftlb = |a: f64, b: f64, l: f64, cs: &[f64], alfa: f64| {
        let cs: Vec<f64> = cs.iter().map(|c| pol(*c)).collect();
        avaliar(&x(pol(l), grandeza::para_si(Unidade::LbIn, a), grandeza::para_si(Unidade::LbIn2, b), alfa, 1500.0, &cs)).unwrap()[Y_E] / ft_lb
    };
    // C₅² com coeficiente 1 (eq. 2.48 impressa): tira Δw·B·C₅²/6 da soma, × (1 + tan²α)
    let impressa = |a: f64, b: f64, l: f64, cs: &[f64], alfa: f64| {
        let t = (alfa * std::f64::consts::PI / 180.0).tan();
        e_ftlb(a, b, l, cs, alfa) - (1.0 + t * t) * (l / 5.0) * b * cs[4] * cs[4] / 6.0 / 12.0
    };
    let casos: [(f64, f64, f64, [f64; 6], f64); 2] = [(373.0, 38.0, 70.0, [15.0, 12.0, 10.0, 7.0, 3.0, 2.0], 63_792.5), (140.0, 67.0, 95.0, [0.0, 5.0, 10.0, 7.0, 5.0, 3.0], 30_100.4)];
    for (k, (a, b, l, cs, impresso)) in casos.into_iter().enumerate() {
        let faixa = |f: &dyn Fn(f64, f64) -> f64| {
            let mut v = Vec::new();
            for i in 0..=10 {
                for j in 0..=10 {
                    v.push(f(a - 0.5 + i as f64 / 10.0, b - 0.5 + j as f64 / 10.0));
                }
            }
            (v.iter().copied().fold(f64::INFINITY, f64::min), v.iter().copied().fold(f64::NEG_INFINITY, f64::max))
        };
        let (lo, hi) = faixa(&|a, b| e_ftlb(a, b, l, &cs, 40.0));
        assert!(lo <= impresso && impresso <= hi, "veículo {}: {impresso} fora de [{lo}, {hi}]", k + 1);
        // centro (A e B inteiros): 63 718,1 (−0,12 %) e 30 123,4 (+0,08 %)
        assert!(perto(e_ftlb(a, b, l, &cs, 40.0), impresso, 2e-3));
        let (lo0, hi0) = faixa(&|a, b| e_ftlb(a, b, l, &cs, 0.0));
        assert!(hi0 < impresso || lo0 > impresso, "sem o fator, veículo {}", k + 1);
        if k == 1 {
            let (lo2, hi2) = faixa(&|a, b| impressa(a, b, l, &cs, 40.0));
            assert!(hi2 < impresso, "eq. 2.48 impressa: [{lo2}, {hi2}]");
        }
    }
}

/// Modelo do ensaio com o caso de perfil uniforme C (largura L, massa m): A + B·C = (m_t·b₁/L_t)·(b₀ + b₁·C) e
/// E = L·(A + B·C)²/(2B), logo EBS = √(L·m_t/(L_t·m))·(v_t·C/C_t + b₀·(1 − C/C_t)): linear em b₀, de inclinação nula
/// quando C = C_t (o perfil do ensaio) e de sinal trocado quando C > C_t. A incerteza de b₀ passa ao resultado por essa
/// reta; com b₀ uniforme, a EBS é uniforme entre as imagens das pontas.
#[test]
fn ensaio_ebs_linear_em_b0() {
    let (vt, mt, ct, lt): (f64, f64, f64, f64) = (56.0 / 3.6, 1400.0, 0.5, 1.5);
    for (l, m, c) in [(1.4_f64, 1250.0_f64, 0.30_f64), (1.5, 1400.0, 0.5), (1.2, 1000.0, 0.8), (0.7, 2000.0, 0.05)] {
        let k = (l * mt / (lt * m)).sqrt();
        for b0k in [0.0, 2.5, 8.0, 12.0, 16.0, 30.0] {
            let b0 = b0k / 3.6;
            for n in [2, 4, 6] {
                let y = avaliar_e(&xe(l, 0.0, m, vt, mt, ct, lt, b0, &vec![c; n])).unwrap();
                let reta = k * (vt * c / ct + b0 * (1.0 - c / ct));
                assert!(perto(y[Y_EBS], reta, 1e-12), "L {l} m {m} C {c} b₀ {b0k} n {n}: {} × {reta}", y[Y_EBS]);
            }
        }
    }
    // pelo cálculo: b₀ ~ U(5; 12) km/h, o resto fixo, caso uniforme de 30 cm em 1,4 m (1250 kg): os percentis da EBS são
    // a reta nos percentis de b₀ (erro-padrão do percentil de 2,5 % com N = 20 000: ~0,008 km/h de b₀)
    let mut d = doc("f5-energia-ensaio-forma.json");
    for e in d.entradas.iter_mut() {
        match e.chave.as_str() {
            "l" => e.distribuicao = fixo(1.4),
            "m" => e.distribuicao = fixo(1250.0),
            "c" => e.distribuicao = fixo(30.0),
            _ => {}
        }
    }
    let r = calcular(energia::ID_ENSAIO, &d.entradas, 20_000, 7);
    let base = calculo::cenario_base(&r).unwrap();
    let s = calculo::saida_principal(base, &EnergiaEnsaioV1.descricao()).unwrap();
    let k = (1.4 * 1400.0 / (1.5 * 1250.0_f64)).sqrt();
    let reta = |b0_kmh: f64| k * (56.0 * 0.6 + b0_kmh * (1.0 - 0.6));
    let inclinacao = k * 0.4;
    for (obtido, p) in [(s.percentis.p2_5.v, 0.025), (s.percentis.p97_5.v, 0.975)] {
        let esperado = reta(5.0 + 7.0 * p);
        assert!((obtido - esperado).abs() < 4.0 * 0.008 * inclinacao + 1e-9, "p {p}: {obtido} × {esperado}");
    }
    assert!(perto(s.central.v, reta(8.5), 1e-10));
}

/// α sorteado em torno de 0° multiplica cada iteração por 1 + tan²α ≥ 1: a ressalva `forca_obliqua` aparece mesmo com
/// o central em 0 (a premissa da força perpendicular já sai da frase, porque α não está no padrão), e a média da
/// energia passa a do centro.
#[test]
fn forca_obliqua_com_alfa_sorteado_em_torno_de_zero() {
    let a = ev("a", 0, Unidade::KnM, fixo(50.0), informado());
    let b = ev("b", 0, Unidade::KnM2, fixo(500.0), informado());
    let mut v = en1_fixo(a, b, 0.0);
    let i = v.iter().position(|e| e.chave == "alfa").unwrap();
    v[i] = ev("alfa", 0, Unidade::Grau, Distribuicao::Normal { media: 0.0, desvio: 10.0, min: None, max: None }, informado());
    let r = calcular(energia::ID, &v, 20_000, 3);
    assert!(tem(&r, codigo::FORCA_OBLIQUA) && !r.conclusao.contains(PREMISSA_NORMAL), "{:?}", r.avisos);
    let e = calculo::cenario_base(&r).unwrap().saidas.iter().find(|s| s.chave == "e").unwrap().clone();
    assert!(perto(e.central.v, 36.733_333_333_3, 1e-11) && e.media.v > e.central.v, "{} {}", e.central.v, e.media.v);
    // α informado fixo em 0: sem a ressalva (fator 1)
    let r = calcular(energia::ID, &en1_fixo(ev("a", 0, Unidade::KnM, fixo(50.0), informado()), ev("b", 0, Unidade::KnM2, fixo(500.0), informado()), 0.0), 1000, 1);
    assert!(!tem(&r, codigo::FORCA_OBLIQUA));
}
