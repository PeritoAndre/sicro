// Testes do pacote M1 (contrato-f1, (e) e (k)): modelo de vários trechos e o que muda em `calculo`. Conferência por
// fora pode usar o `std` (arquivo `*_testes.rs`, fora da regra da fachada). Dono: M1.
//
// Fontes abertas (dossiê, `pesquisa/fontes/`): Gurgel et al. 2015, RBEF 37(4):4305 (`gurgel-2015-rbef-37-4-4305.pdf`):
// Eq. (16) e Fig. 5 (dois trechos), seção 3 (caso validado), Eqs. (11) e (15) (rampa); Peck, Focha e Gloekler 2014
// (fator de arrasto, mesma equação). Números de ouro: contrato-f1 (e), refeitos por fora em
// `adendos/f1/M1-referencia.py` (Decimal de 50 algarismos; Monte Carlo com o gerador do Python e quantis exatos).

use crate::models::reconstrucao::*;

use super::avisos::{self, codigo, falha};
use super::biblioteca;
use super::calculo::{self, Contexto, PedidoCalculo};
use super::formato::{self, MENOS};
use super::grandeza;
use super::modelo::{ContextoAvisos, Falha, Forma, Modelo};
use super::modelos::{
    frenagem::{self, FrenagemV1},
    trechos::{self, TrechosV1, X_G, X_TRECHOS, X_VF, Y_TRECHOS, Y_V},
};

const G: f64 = 9.81;
/// Tolerância dos casos dados com oito algarismos no contrato (como G1–G4 da F0).
const TOL_OURO: f64 = 5e-7;

fn desc() -> DescricaoModelo {
    TrechosV1.descricao()
}

/// Um trecho em SI: frenagem (μ, η) ou arrasto (f_a); θ em rad.
#[derive(Clone, Copy, Debug)]
enum T {
    F { d: f64, mu: f64, eta: f64, theta: f64 },
    A { d: f64, fa: f64, theta: f64 },
}

fn fr(d: f64, mu: f64) -> T {
    T::F { d, mu, eta: 1.0, theta: 0.0 }
}

fn ar(d: f64, fa: f64) -> T {
    T::A { d, fa, theta: 0.0 }
}

fn tipo(t: &T) -> usize {
    match t {
        T::F { .. } => 0,
        T::A { .. } => 1,
    }
}

fn forma_de(ts: &[T]) -> Forma {
    Forma::com_tipos(&desc(), &[(trechos::GRUPO, ts.iter().map(tipo).collect())]).unwrap()
}

/// `x` em SI pela posição que a `Forma` dá a cada (chave, item): as posições do modelo têm de ser as da forma.
fn x_de(forma: &Forma, ts: &[T], vf: f64, g: f64) -> Vec<f64> {
    let mut x = vec![f64::NAN; forma.entradas().len()];
    let mut pos = |c: &str, i: usize, v: f64| x[forma.entrada(c, i as u32).unwrap_or_else(|| panic!("{c}{i}"))] = v;
    pos("v_f", 0, vf);
    pos("g", 0, g);
    for (k, t) in ts.iter().enumerate() {
        match *t {
            T::F { d, mu, eta, theta } => {
                pos("d", k, d);
                pos("mu", k, mu);
                pos("eta", k, eta);
                pos("theta", k, theta);
            }
            T::A { d, fa, theta } => {
                pos("d", k, d);
                pos("fa", k, fa);
                pos("theta", k, theta);
            }
        }
    }
    assert!(x.iter().all(|v| !v.is_nan()), "posição sem valor");
    x
}

/// `y` em SI: `[v, v_t·0, v_t·1, …]`.
fn avaliar(ts: &[T], vf: f64, g: f64) -> Result<Vec<f64>, Falha> {
    let f = forma_de(ts);
    let x = x_de(&f, ts, vf, g);
    let mut y = vec![f64::NAN; f.saidas().len()];
    TrechosV1.avaliar(&f, &x, &mut y).map(|()| y)
}

fn kmh(v: f64) -> f64 {
    grandeza::de_si(Unidade::KmH, v)
}

fn perto(a: f64, b: f64, rel: f64) -> bool {
    (a - b).abs() <= rel * b.abs()
}

fn graus(g: f64) -> f64 {
    grandeza::para_si(Unidade::Grau, g)
}

fn rampa(r: f64) -> f64 {
    grandeza::para_si(Unidade::RampaPct, r)
}

/// A equação de (e) escrita com o `std`, por fora da fachada e do modelo.
fn por_fora(ts: &[T], vf: f64, g: f64) -> Vec<f64> {
    let f: Vec<f64> = ts
        .iter()
        .map(|t| match *t {
            T::F { mu, eta, theta, .. } => mu * eta * theta.cos() + theta.sin(),
            T::A { fa, theta, .. } => fa * theta.cos() + theta.sin(),
        })
        .collect();
    let d = |t: &T| match *t {
        T::F { d, .. } | T::A { d, .. } => d,
    };
    let mut s = vf.powi(2);
    let mut v = vec![0.0; ts.len()];
    for k in (0..ts.len()).rev() {
        s += 2.0 * g * d(&ts[k]) * f[k];
        v[k] = s.sqrt();
    }
    v
}

// ---------------------------------------------------------------------------
// Casos de ouro, contrato-f1 (e)

/// GT1. Gurgel 2015, Fig. 5 (tela do SCTA): μ₁ 0,7 em 20 m, μ₂ 0,5 em 30 m, Vd 50 km/h → 99 km/h.
#[test]
fn gt1_gurgel_fig5() {
    let y = avaliar(&[fr(20.0, 0.7), fr(30.0, 0.5)], 50.0 / 3.6, G).unwrap();
    assert!(perto(y[Y_V], 27.602_196_191, 1e-10), "{}", y[Y_V]);
    assert!(perto(kmh(y[Y_V]), 99.367_906, TOL_OURO), "{}", kmh(y[Y_V]));
    assert!(perto(kmh(y[Y_TRECHOS + 1]), 79.461_488, TOL_OURO));
    assert_eq!(y[Y_V].to_bits(), y[Y_TRECHOS].to_bits(), "v_t do trecho 1 = v");
    assert_eq!(kmh(y[Y_V]).round(), 99.0, "a fonte dá 99 km/h");
    for g in [9.8, 9.80665] {
        assert_eq!(kmh(avaliar(&[fr(20.0, 0.7), fr(30.0, 0.5)], 50.0 / 3.6, g).unwrap()[Y_V]).round(), 99.0, "g = {g}");
    }
}

/// GT2. Gurgel 2015, seção 3: caso validado, 27,5 m + 25 m com μ 0,49 → 81 km/h (73–89; tacógrafo ≈ 85); igual ao
/// trecho único de 52,5 m (G2 da F0).
#[test]
fn gt2_gurgel_caso_validado() {
    let y = avaliar(&[fr(27.5, 0.49), fr(25.0, 0.49)], 0.0, G).unwrap();
    assert!(perto(kmh(y[Y_V]), 80.877_868, TOL_OURO), "{}", kmh(y[Y_V]));
    assert!(perto(kmh(y[Y_TRECHOS + 1]), 55.811_031, TOL_OURO));
    assert_eq!(kmh(y[Y_V]).round(), 81.0);
    let unico = avaliar(&[fr(52.5, 0.49)], 0.0, G).unwrap()[Y_V];
    assert!(perto(y[Y_V], unico, 1e-15), "{} × {unico}", y[Y_V]);
}

/// GT3 (G6 da F0). Gurgel 2015, Eq. (16): f 0,75 em 27,5 m e 0,5 em 25 m → 25,493 381 494 m/s; pelo trecho de
/// frenagem (μ com η = 1) e pelo de arrasto (f_a), o mesmo número.
#[test]
fn gt3_soma_das_energias() {
    for ts in [[fr(27.5, 0.75), fr(25.0, 0.5)], [ar(27.5, 0.75), ar(25.0, 0.5)], [fr(27.5, 0.75), ar(25.0, 0.5)]] {
        let v = avaliar(&ts, 0.0, G).unwrap()[Y_V];
        assert!(perto(v, 25.493_381_494, 1e-11), "{ts:?}: {v}");
        assert!(perto(v, (2.0 * G * (0.75 * 27.5 + 0.5 * 25.0)).sqrt(), 1e-12));
    }
}

/// GT5. Eqs. (11) e (15) por trecho: aclive de 5° e declive de 5°, 30 m cada, μ 0,7 → √(G3² + G4²); trocando a
/// ordem, v₁ fica e v₂ muda.
#[test]
fn gt5_rampa_por_trecho_e_ordem() {
    let sobe = T::F { d: 30.0, mu: 0.7, eta: 1.0, theta: graus(5.0) };
    let desce = T::F { d: 30.0, mu: 0.7, eta: 1.0, theta: graus(-5.0) };
    let a = avaliar(&[sobe, desce], 0.0, G).unwrap();
    let b = avaliar(&[desce, sobe], 0.0, G).unwrap();
    assert!((kmh(a[Y_V]) - 103.145_138).abs() < 1e-5, "{}", kmh(a[Y_V]));
    assert!((kmh(a[Y_TRECHOS + 1]) - 68.224_727).abs() < 1e-5);
    assert!((kmh(b[Y_TRECHOS + 1]) - 77.358_297).abs() < 1e-5);
    assert!(perto(a[Y_V], b[Y_V], 1e-15), "v₁ não depende da ordem");
    let g3 = kmh(avaliar(&[sobe], 0.0, G).unwrap()[Y_V]);
    let g4 = kmh(avaliar(&[desce], 0.0, G).unwrap()[Y_V]);
    assert!(perto(kmh(a[Y_V]), (g3 * g3 + g4 * g4).sqrt(), 1e-14));
}

/// GT6. Soma de energia: frenagem de 20 m com μ 0,7, depois arrasto de 15 m com f_a 0,45.
#[test]
fn gt6_frenagem_e_arrasto() {
    let y = avaliar(&[fr(20.0, 0.7), ar(15.0, 0.45)], 0.0, G).unwrap();
    assert!(perto(kmh(y[Y_V]), 72.637_527, TOL_OURO), "{}", kmh(y[Y_V]));
    assert!(perto(kmh(y[Y_TRECHOS + 1]), 41.428_946, TOL_OURO));
    // o tipo importa: o mesmo trecho 2 lido como frenagem com η 0,5 dá outro número
    let errado = avaliar(&[fr(20.0, 0.7), T::F { d: 15.0, mu: 0.45, eta: 0.5, theta: 0.0 }], 0.0, G).unwrap();
    assert!(!perto(errado[Y_V], y[Y_V], 1e-3));
}

/// GT7 e falha por trecho: arrasto 0,26 em declive de 30 % dá f = −0,038 313 → `arrasto_nao_positivo`, em qualquer
/// posição; nenhum resultado parcial.
#[test]
fn gt7_e_falha_por_trecho() {
    let t = rampa(-30.0);
    assert!((0.26 * t.cos() + t.sin() + 0.038_313_051).abs() < 1e-9);
    let cai = T::A { d: 10.0, fa: 0.26, theta: t };
    assert_eq!(avaliar(&[cai], 0.0, G), Err(Falha(falha::ARRASTO_NAO_POSITIVO)));
    let bom = fr(20.0, 0.7);
    for ts in [vec![cai, bom, bom], vec![bom, cai, bom], vec![bom, bom, cai], vec![bom, bom, bom, bom, bom, cai]] {
        assert_eq!(avaliar(&ts, 5.0, G), Err(Falha(falha::ARRASTO_NAO_POSITIVO)), "{ts:?}");
    }
    // frenagem que o declive anula também (o limiar da F0)
    let anula = T::F { d: 10.0, mu: 0.1, eta: 1.0, theta: graus(-10.0) };
    assert_eq!(avaliar(&[bom, anula], 0.0, G), Err(Falha(falha::ARRASTO_NAO_POSITIVO)));
}

// ---------------------------------------------------------------------------
// Um trecho = frenagem_trecho_unico, bit a bit (GT4)

fn f0(d: f64, mu: f64, eta: f64, theta: f64, vf: f64) -> f64 {
    let fm = FrenagemV1;
    let forma = Forma::nova(&fm.descricao(), &[]).unwrap();
    let mut x = [0.0; 6];
    (x[frenagem::X_D], x[frenagem::X_MU], x[frenagem::X_ETA], x[frenagem::X_THETA], x[frenagem::X_VF], x[frenagem::X_G]) = (d, mu, eta, theta, vf, G);
    let mut y = [0.0; 2];
    fm.avaliar(&forma, &x, &mut y).unwrap();
    y[frenagem::Y_V]
}

/// GT4 (G1 da F0: μ 0,8, 63 m → 113,205 433 km/h) e a grade de (k): μ 0,3–1, d 1–80 m, θ ±10 %, η 80–100 %,
/// v_f 0–40 km/h. `v` e `v_t·0` com os mesmos bits do modelo de trecho único.
#[test]
fn gt4_um_trecho_bit_a_bit_com_a_f0() {
    let y = avaliar(&[fr(63.0, 0.8)], 0.0, G).unwrap();
    assert!(perto(kmh(y[Y_V]), 113.205_433, TOL_OURO));
    assert_eq!(y[Y_V].to_bits(), f0(63.0, 0.8, 1.0, 0.0, 0.0).to_bits());
    let mut casos = 0;
    for m in (30..=100).step_by(5) {
        for d in [1.0, 2.5, 4.99, 5.0, 10.0, 17.3, 27.5, 40.0, 52.5, 63.0, 80.0] {
            for r in [-10.0, -3.7, 0.0, 2.0, 10.0] {
                for eta in [0.8, 0.875, 0.93, 1.0] {
                    for vf in [0.0, 12.5, 40.0] {
                        let (mu, theta, vf) = (f64::from(m) / 100.0, rampa(r), vf / 3.6);
                        let y = avaliar(&[T::F { d, mu, eta, theta }], vf, G).unwrap();
                        let a = f0(d, mu, eta, theta, vf);
                        assert_eq!((y[Y_V].to_bits(), y[Y_TRECHOS].to_bits()), (a.to_bits(), a.to_bits()), "μ {mu} d {d} rampa {r} η {eta} v_f {vf}");
                        casos += 1;
                    }
                }
            }
        }
    }
    assert_eq!(casos, 15 * 11 * 5 * 4 * 3);
}

// ---------------------------------------------------------------------------
// avaliar: pura, posições, contra a equação por fora

fn mistos() -> Vec<Vec<T>> {
    let f = |d, mu, eta, r| T::F { d, mu, eta, theta: rampa(r) };
    let a = |d, fa, r| T::A { d, fa, theta: rampa(r) };
    vec![
        vec![f(20.0, 0.7, 1.0, 0.0)],
        vec![a(12.0, 0.45, -1.0)],
        vec![f(20.0, 0.7, 0.9, 2.0), a(15.0, 0.45, -2.0)],
        vec![a(8.0, 0.48, 0.0), f(31.0, 0.62, 0.95, -4.0), a(3.0, 0.4, 1.0)],
        vec![f(5.5, 0.8, 1.0, 0.0), f(7.0, 0.5, 0.85, 6.0), a(14.0, 0.45, -3.0), f(22.0, 0.75, 1.0, 1.5)],
        vec![a(4.0, 0.5, 0.0), a(6.0, 0.46, 2.0), f(9.0, 0.66, 0.9, -5.0), a(11.0, 0.41, 0.0), f(13.0, 0.7, 1.0, 3.0), a(2.0, 0.55, -1.0)],
        vec![f(10.0, 0.7, 1.0, 0.0); 6],
    ]
}

/// `avaliar` é pura (mesmos bits em duas chamadas, com a mesma forma), lê cada entrada na posição que a `Forma`
/// dá (o `x` aqui é montado só por `forma.entrada`) e dá a equação escrita por fora a 10⁻¹³.
#[test]
fn avaliar_pura_posicoes_e_equacao_por_fora() {
    for ts in mistos() {
        for vf in [0.0, 30.0 / 3.6] {
            let forma = forma_de(&ts);
            let x = x_de(&forma, &ts, vf, 9.80665);
            let mut y1 = vec![0.0; forma.saidas().len()];
            let mut y2 = vec![1.0; forma.saidas().len()];
            TrechosV1.avaliar(&forma, &x, &mut y1).unwrap();
            TrechosV1.avaliar(&forma, &x, &mut y2).unwrap();
            assert_eq!(y1.iter().map(|v| v.to_bits()).collect::<Vec<_>>(), y2.iter().map(|v| v.to_bits()).collect::<Vec<_>>());
            let fora = por_fora(&ts, vf, 9.80665);
            assert!(perto(y1[Y_V], fora[0], 1e-13), "{ts:?}");
            for (k, v) in fora.iter().enumerate() {
                assert!(perto(y1[Y_TRECHOS + k], *v, 1e-13), "{ts:?} trecho {k}");
                assert_eq!(forma.saida("v_t", k as u32), Some(Y_TRECHOS + k));
            }
            // posições do contrato: v_f 0, g 1, trechos a partir de 2 (4 entradas na frenagem, 3 no arrasto)
            assert_eq!((forma.entrada("v_f", 0), forma.entrada("g", 0), forma.entrada("d", 0)), (Some(X_VF), Some(X_G), Some(X_TRECHOS)));
            let tamanho: usize = ts.iter().map(|t| if tipo(t) == 0 { 4 } else { 3 }).sum();
            assert_eq!(forma.entradas().len(), X_TRECHOS + tamanho);
            // saída com tamanho errado é falha, não pânico
            let mut curto = vec![0.0; forma.saidas().len() - 1];
            assert!(TrechosV1.avaliar(&forma, &x, &mut curto).is_err());
        }
    }
    // forma sem tipo (a regra da F0) não é avaliada
    let sem = Forma::nova(&desc(), &[]).unwrap();
    let mut y = vec![0.0; sem.saidas().len()];
    assert!(TrechosV1.avaliar(&sem, &vec![1.0; sem.entradas().len()], &mut y).is_err());
}

/// Ordem dos trechos: v₁ é a soma das energias (não depende da ordem); as `v_t` dependem.
#[test]
fn ordem_dos_trechos_muda_so_as_intermediarias() {
    let ts = mistos()[4].clone();
    let base = avaliar(&ts, 3.0, G).unwrap();
    let mut invertido = ts.clone();
    invertido.reverse();
    let mut girado = ts.clone();
    girado.rotate_left(1);
    for outro in [invertido, girado] {
        let y = avaliar(&outro, 3.0, G).unwrap();
        assert!(perto(y[Y_V], base[Y_V], 1e-14), "{} × {}", y[Y_V], base[Y_V]);
        assert!(!perto(y[Y_TRECHOS + 1], base[Y_TRECHOS + 1], 1e-6), "v_t do trecho 2 muda com a ordem");
    }
}

// ---------------------------------------------------------------------------
// Memória, contrato-f1 (e) e D-R

fn campos(p: &PassoMemoria) -> [&str; 6] {
    [&p.simbolo, &p.descricao, &p.expressao, &p.substituido, &p.resultado, &p.typst]
}

fn memoria_de(forma: &Forma, x: &[f64], casas_v: i32) -> Vec<PassoMemoria> {
    let mut casas = vec![casas_v];
    casas.extend(std::iter::repeat_n(1, forma.saidas().len() - 1));
    TrechosV1.memoria(forma, x, &casas).unwrap()
}

/// Memória do GT1 com entradas fixas (casas 2): os textos de (e), caractere a caractere.
#[test]
fn memoria_do_gt1_com_os_textos_do_contrato() {
    let ts = [fr(20.0, 0.7), fr(30.0, 0.5)];
    let forma = forma_de(&ts);
    let passos = memoria_de(&forma, &x_de(&forma, &ts, 50.0 / 3.6, G), 2);
    let esperado: [[&str; 6]; 5] = [
        [
            "f₁",
            "Fator de arrasto efetivo · Trecho 1",
            "f₁ = μ₁·η₁·cos θ₁ + sen θ₁",
            "f₁ = 0,7 × 1 × cos(0°) + sen(0°)",
            "0,7",
            r#"f_1 = μ_1 η_1 cos θ_1 + op("sen") θ_1 = "0,7" times "1" times cos("0°") + op("sen")("0°") = "0,7""#,
        ],
        [
            "f₂",
            "Fator de arrasto efetivo · Trecho 2",
            "f₂ = μ₂·η₂·cos θ₂ + sen θ₂",
            "f₂ = 0,5 × 1 × cos(0°) + sen(0°)",
            "0,5",
            r#"f_2 = μ_2 η_2 cos θ_2 + op("sen") θ_2 = "0,5" times "1" times cos("0°") + op("sen")("0°") = "0,5""#,
        ],
        [
            "v₂",
            "Velocidade no início do trecho · Trecho 2",
            "v₂ = √(v_f² + 2·g·d₂·f₂)",
            "v₂ = √(13,8889² + 2 × 9,81 × 30 × 0,5)",
            "22,0726 m/s",
            r#"v_2 = sqrt(v_f^2 + 2 g d_2 f_2) = sqrt("13,8889"^2 + 2 times "9,81" times "30" times "0,5") = "22,0726 m/s""#,
        ],
        [
            "v₁",
            "Velocidade no início do trecho · Trecho 1",
            "v₁ = √(v₂² + 2·g·d₁·f₁)",
            "v₁ = √(22,0726² + 2 × 9,81 × 20 × 0,7)",
            "27,6022 m/s",
            r#"v_1 = sqrt(v_2^2 + 2 g d_1 f_1) = sqrt("22,0726"^2 + 2 times "9,81" times "20" times "0,7") = "27,6022 m/s""#,
        ],
        [
            "v",
            "Velocidade no início do primeiro trecho",
            "v [km/h] = 3,6·v₁ [m/s]",
            "v = 3,6 × 27,6022",
            "99,37 km/h",
            r#"v = "3,6" times "27,6022" = "99,37 km/h""#,
        ],
    ];
    assert_eq!(passos.iter().map(campos).collect::<Vec<_>>(), esperado);
}

/// Trecho de arrasto em declive de 2 % (as entradas da fixture de forma `f1-trechos-forma.json`, cuja memória o fecho
/// regravou pelo motor; os números daqui foram refeitos por fora em Python, f₂ 0,429914026, v₂ 11,2482753 m/s, v 72,108
/// km/h).
#[test]
fn memoria_do_arrasto_com_angulo_negativo() {
    let ts = [fr(20.0, 0.7), T::A { d: 15.0, fa: 0.45, theta: rampa(-2.0) }];
    let forma = forma_de(&ts);
    let passos = memoria_de(&forma, &x_de(&forma, &ts, 0.0, G), 1);
    let f2 = &passos[1];
    assert_eq!(
        campos(f2),
        [
            "f₂",
            "Fator de arrasto efetivo · Trecho 2",
            "f₂ = f_a₂·cos θ₂ + sen θ₂",
            "f₂ = 0,45 × cos(−1,14576°) + sen(−1,14576°)",
            "0,429914",
            r#"f_2 = f_(a,2) cos θ_2 + op("sen") θ_2 = "0,45" times cos("−1,14576°") + op("sen")("−1,14576°") = "0,429914""#,
        ]
    );
    assert_eq!(passos[2].substituido, "v₂ = √(0² + 2 × 9,81 × 15 × 0,429914)");
    assert_eq!(passos[2].resultado, "11,2483 m/s");
    assert_eq!(passos[3].substituido, "v₁ = √(11,2483² + 2 × 9,81 × 20 × 0,7)");
    assert_eq!(passos[3].resultado, "20,0301 m/s");
    assert_eq!((passos[4].substituido.as_str(), passos[4].resultado.as_str()), ("v = 3,6 × 20,0301", "72,1 km/h"));
    for p in &passos {
        assert!(campos(p).iter().all(|t| !t.contains('-')), "hífen no lugar do sinal de menos: {p:?}");
    }
}

/// Texto de número da memória de volta a f64.
fn le(t: &str) -> f64 {
    t.replace(MENOS, "-").replace(',', ".").parse().unwrap_or_else(|_| panic!("não é número: {t:?}"))
}

/// Os números impressos num texto da memória, na ordem (índices subscritos não são dígitos ASCII).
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

/// Diferença entre dois números em unidades da sexta casa significativa.
fn unidades_da_sexta(refeito: f64, impresso: &str) -> u32 {
    let b = le(impresso);
    let unidade = 10_f64.powi(refeito.abs().min(b.abs()).log10().floor() as i32 - 5);
    ((refeito - b).abs() / unidade).round() as u32
}

/// Refaz a memória do modelo só com os números impressos, conferindo a forma de cada texto e o encadeamento (o
/// resultado de um passo é o texto substituído no seguinte). Devolve, por passo, as unidades da sexta casa entre o
/// refeito e o impresso; e se o último passo fecha a ±1 na última casa.
fn refazer(passos: &[PassoMemoria], ts: &[T], casas_v: i32) -> (Vec<u32>, bool) {
    let n = ts.len();
    assert_eq!(passos.len(), 2 * n + 1);
    let mut unidades = Vec::new();
    for (k, t) in ts.iter().enumerate() {
        let p = &passos[k];
        let nums = numeros(&p.substituido);
        let ang = |s: &str| le(s).to_radians();
        let f = match t {
            T::F { .. } => {
                let [mu, eta, t1, t2] = nums[..] else { panic!("{}", p.substituido) };
                assert_eq!(t1, t2);
                assert_eq!(p.substituido, format!("{} = {mu} × {eta} × cos({t1}°) + sen({t1}°)", p.simbolo));
                le(mu) * le(eta) * ang(t1).cos() + ang(t1).sin()
            }
            T::A { .. } => {
                let [fa, t1, t2] = nums[..] else { panic!("{}", p.substituido) };
                assert_eq!(t1, t2);
                assert_eq!(p.substituido, format!("{} = {fa} × cos({t1}°) + sen({t1}°)", p.simbolo));
                le(fa) * ang(t1).cos() + ang(t1).sin()
            }
        };
        unidades.push(unidades_da_sexta(f, &p.resultado));
    }
    for (j, k) in (0..n).rev().enumerate() {
        let p = &passos[n + j];
        let [antes, dois, g, d, f] = numeros(&p.substituido)[..] else { panic!("{}", p.substituido) };
        assert_eq!(p.substituido, format!("{} = √({antes}² + {dois} × {g} × {d} × {f})", p.simbolo));
        assert_eq!((dois, f), ("2", passos[k].resultado.as_str()), "o f do trecho entra com o mesmo texto");
        if k + 1 < n {
            let anterior = passos[n + j - 1].resultado.strip_suffix(" m/s").unwrap();
            assert_eq!(antes, anterior, "a velocidade do trecho seguinte entra com o mesmo texto");
        }
        let impresso = p.resultado.strip_suffix(" m/s").unwrap_or_else(|| panic!("{}", p.resultado));
        let v = (le(antes).powi(2) + 2.0 * le(g) * le(d) * le(f)).sqrt();
        unidades.push(unidades_da_sexta(v, impresso));
    }
    let ultimo = &passos[2 * n];
    let v1 = passos[2 * n - 1].resultado.strip_suffix(" m/s").unwrap();
    assert_eq!(ultimo.substituido, format!("v = 3,6 × {v1}"));
    let impresso = ultimo.resultado.strip_suffix(" km/h").unwrap();
    let refeito = formato::arredondar(3.6 * le(v1), casas_v);
    let passo = 10_f64.powi(-casas_v);
    (unidades, (le(&refeito) - le(impresso)).abs() < 1.5 * passo)
}

/// Propriedade da memória (D-R, com a emenda do fecho da F0): refeita com os números impressos, cada passo dá o
/// impresso (até 2 unidades da sexta casa quando o passo usa número calculado) e o último fecha a ±1 na última casa.
/// Grade: 1 a 6 trechos misturados, com e sem rampa e `v_f`, com e sem μ comum (no comum, as posições que não são
/// lidas valem NaN: a memória lê `x[forma.comum(i)]`), casas 0, 1 e 2.
#[test]
fn memoria_fecha_na_calculadora() {
    let (mut casos, mut pior, mut iguais, mut passos_total) = (0_u32, 0_u32, 0_u32, 0_u32);
    let ds = [3.0, 7.5, 12.0, 20.0, 27.5, 41.3];
    let mus = [0.3, 0.49, 0.62, 0.8, 1.0];
    let fas = [0.3, 0.45, 0.48, 0.6];
    let rampas = [0.0, -8.0, 3.0, 20.0];
    for n in 1..=6_usize {
        for padrao in 0..(1_u32 << n).min(16) {
            for variante in 0..12_usize {
                for comum in [false, true] {
                    let ts: Vec<T> = (0..n)
                        .map(|k| {
                            let h = variante * 7 + k * 3 + n;
                            let (d, r) = (ds[h % ds.len()], rampa(rampas[(h / 2) % rampas.len()]));
                            if padrao >> k & 1 == 1 {
                                T::A { d, fa: fas[h % fas.len()], theta: r }
                            } else {
                                T::F { d, mu: if comum { 0.62 } else { mus[h % mus.len()] }, eta: [1.0, 0.875][h % 2], theta: r }
                            }
                        })
                        .collect();
                    let vf = [0.0, 20.0 / 3.6, 56.4 / 3.6][variante % 3];
                    let mut forma = forma_de(&ts);
                    let mut x = x_de(&forma, &ts, vf, G);
                    if comum {
                        let pos: Vec<usize> = (0..n).filter_map(|k| forma.entrada("mu", k as u32)).collect();
                        let mut comuns: Vec<usize> = (0..x.len()).collect();
                        for p in pos.iter().skip(1) {
                            comuns[*p] = pos[0];
                            x[*p] = f64::NAN;
                        }
                        forma = forma.com_comuns(comuns).unwrap();
                    }
                    let mut y = vec![0.0; forma.saidas().len()];
                    TrechosV1.avaliar(&forma, &x, &mut y).unwrap();
                    for casas in [0, 1, 2] {
                        let passos = memoria_de(&forma, &x, casas);
                        // o impresso é o valor de avaliar (a mesma conta), em seis algarismos
                        for k in 0..n {
                            assert_eq!(passos[2 * n - 1 - k].resultado, formato::com_unidade(&formato::memoria(y[Y_TRECHOS + k]), Unidade::MS));
                        }
                        assert_eq!(passos[2 * n].resultado, formato::com_unidade(&formato::arredondar(kmh(y[Y_V]), casas), Unidade::KmH));
                        let (u, fecha) = refazer(&passos, &ts, casas);
                        assert!(fecha, "{ts:?} casas {casas}: {:?}", passos[2 * n]);
                        assert!(u.iter().all(|x| *x <= 2), "{ts:?}: {u:?}");
                        pior = pior.max(*u.iter().max().unwrap());
                        iguais += u.iter().filter(|x| **x == 0).count() as u32;
                        passos_total += u.len() as u32;
                        casos += 1;
                    }
                }
            }
        }
    }
    println!("memoria_fecha_na_calculadora: {casos} casos, {passos_total} passos, {iguais} iguais ao impresso, pior {pior} unidade(s) da sexta casa");
    assert!(casos > 2000);
}

/// O último passo sai com as casas pedidas (`casas[Y_V]` 0, 1 e 2); os outros não dependem delas.
#[test]
fn ultimo_passo_com_as_casas_do_destaque() {
    let ts = [fr(20.0, 0.7), fr(30.0, 0.5)];
    let forma = forma_de(&ts);
    let x = x_de(&forma, &ts, 50.0 / 3.6, G);
    for (casas, texto) in [(0, "99 km/h"), (1, "99,4 km/h"), (2, "99,37 km/h")] {
        let p = memoria_de(&forma, &x, casas);
        assert_eq!(p[4].resultado, texto);
        assert_eq!(p[4].typst, format!(r#"v = "3,6" times "27,6022" = "{texto}""#));
        assert_eq!(p[..4], memoria_de(&forma, &x, 1)[..4]);
    }
}

/// Em Typst todo número vai entre aspas; fora delas só o 2 da fórmula e os índices dos símbolos.
#[test]
fn typst_com_os_numeros_entre_aspas() {
    for ts in mistos() {
        let forma = forma_de(&ts);
        for p in memoria_de(&forma, &x_de(&forma, &ts, 7.0, G), 1) {
            assert_eq!(p.typst.matches('"').count() % 2, 0, "{}", p.typst);
            let fora: String = p.typst.split('"').step_by(2).collect();
            // índices: "_1", "_(a,2)"
            let mut limpo = fora.clone();
            for k in 1..=6 {
                limpo = limpo.replace(&format!("_(a,{k})"), "").replace(&format!("_{k}"), "");
            }
            assert!(!limpo.contains([',', '°', MENOS, '/', '-']), "{}", p.typst);
            assert!(limpo.chars().filter(char::is_ascii_digit).all(|c| c == '2'), "{}", p.typst);
            assert_eq!(fora.matches('(').count(), fora.matches(')').count(), "{}", p.typst);
            for n in numeros(&p.substituido) {
                assert!(n == "2" || p.typst.contains(&format!("\"{n}\"")) || p.typst.contains(&format!("\"{n}°\"")), "{n} em {}", p.typst);
            }
            assert!(p.typst.ends_with(&format!("= \"{}\"", p.resultado)), "{}", p.typst);
        }
    }
}

// ---------------------------------------------------------------------------
// Avisos do modelo

fn avisos_de(ts: &[T], vf_no_padrao: bool, eta_no_padrao: bool) -> Vec<Aviso> {
    let forma = forma_de(ts);
    let x = x_de(&forma, ts, if vf_no_padrao { 0.0 } else { 3.0 }, G);
    let no_padrao: Vec<bool> = forma
        .entradas()
        .iter()
        .map(|(c, _)| match c.as_str() {
            "v_f" => vf_no_padrao,
            "eta" => eta_no_padrao,
            "g" | "theta" => true,
            _ => false,
        })
        .collect();
    let sem = vec![false; x.len()];
    TrechosV1.avisos(&forma, &ContextoAvisos { centrais: &x, sem_incerteza: &sem, no_padrao: &no_padrao })
}

fn resumo(a: &[Aviso]) -> Vec<(String, Option<String>, Option<u32>)> {
    a.iter().map(|a| (a.codigo.clone(), a.chave.clone(), a.item)).collect()
}

fn av(c: &str, chave: Option<&str>, item: Option<u32>) -> (String, Option<String>, Option<u32>) {
    (c.into(), chave.map(str::to_string), item)
}

#[test]
fn avisos_do_modelo() {
    use codigo::*;
    // marca curta em 4,99 m e não em 5 m, só na frenagem; arrasto curto só no arrasto
    let a = avisos_de(&[fr(4.99, 0.7), ar(4.99, 0.45), fr(5.0, 0.7), ar(5.0, 0.45)], true, true);
    assert_eq!(
        resumo(&a),
        [av(MARCA_CURTA, Some("d"), Some(0)), av(ARRASTO_CURTO, Some("d"), Some(1)), av(ENERGIA_ANTES_DA_MARCA, None, None), av(REPOUSO_NO_FIM_DOS_TRECHOS, None, None)]
    );
    // energia antes da marca só com o trecho 1 de frenagem; repouso só com v_f no padrão
    let a = avisos_de(&[ar(10.0, 0.45), fr(10.0, 0.7)], false, true);
    assert!(a.is_empty(), "{:?}", resumo(&a));
    // η fora do padrão: uma ressalva por trecho de frenagem, na entrada η do trecho
    let a = avisos_de(&[fr(10.0, 0.7), ar(10.0, 0.45), fr(10.0, 0.7)], true, false);
    assert_eq!(
        resumo(&a),
        [
            av(ENERGIA_ANTES_DA_MARCA, None, None),
            av(ETA_SEM_REFERENCIA, Some("eta"), Some(0)),
            av(ETA_SEM_REFERENCIA, Some("eta"), Some(2)),
            av(REPOUSO_NO_FIM_DOS_TRECHOS, None, None)
        ]
    );
    // níveis e textos do catálogo; nada da F0 que fala de "marca" no fim (a ressalva é a dos trechos)
    assert!(a.iter().all(|x| x.nivel == avisos::nivel(&x.codigo) && x.mensagem == avisos::mensagem(&x.codigo)));
    assert!(!a.iter().any(|x| x.codigo == REPOUSO_NO_FIM_DA_MARCA));
    // vários trechos curtos: um aviso por trecho, na ordem dos trechos
    let a = avisos_de(&[fr(2.0, 0.7), fr(3.0, 0.7), ar(1.0, 0.45), ar(2.0, 0.45)], false, true);
    assert_eq!(
        resumo(&a),
        [
            av(MARCA_CURTA, Some("d"), Some(0)),
            av(MARCA_CURTA, Some("d"), Some(1)),
            av(ARRASTO_CURTO, Some("d"), Some(2)),
            av(ARRASTO_CURTO, Some("d"), Some(3)),
            av(ENERGIA_ANTES_DA_MARCA, None, None)
        ]
    );
}

// ---------------------------------------------------------------------------
// Do documento ao resultado (calculo): passos de entrada em grupo, coeficiente comum, ponta a ponta

fn ctx() -> Contexto<'static> {
    Contexto { biblioteca: biblioteca::biblioteca(), versao_sicro: "6.4.0" }
}

fn ent(chave: &str, item: u32, unidade: Unidade, distribuicao: Distribuicao, procedencia: Procedencia) -> EntradaVinculada {
    EntradaVinculada { chave: chave.into(), item, unidade, distribuicao, procedencia }
}

fn informado(fonte: &str) -> Procedencia {
    Procedencia::Informado(ProcInformado { fonte: fonte.into() })
}

fn fixo(chave: &str, item: u32, unidade: Unidade, valor: f64) -> EntradaVinculada {
    ent(chave, item, unidade, Distribuicao::Fixo { valor }, informado("medido"))
}

fn uniforme(chave: &str, item: u32, min: f64, max: f64, fonte: &str) -> EntradaVinculada {
    ent(chave, item, Unidade::Adim, Distribuicao::Uniforme { min, max }, informado(fonte))
}

fn padrao_de(d: &DescricaoModelo, chave: &str, item: u32) -> EntradaVinculada {
    let p = d.entradas.iter().find(|x| x.chave == chave).unwrap().padrao.clone().unwrap();
    ent(chave, item, p.unidade, p.distribuicao, Procedencia::Padrao)
}

fn calcular(modelo_id: &str, entradas: &[EntradaVinculada], n: u32, semente: u64) -> ResultadoCalculo {
    let config = ConfigCalculo { n, semente, condicoes: vec![], correlacoes: vec![] };
    let p = PedidoCalculo { modelo_id, modelo_versao: 1, entradas, cenarios: &[], config: &config };
    let c = calculo::calcular(&p, &ctx()).unwrap();
    assert_eq!(c.estado, EstadoCalculo::Calculado, "{:?}", c.problemas);
    c.resultado.unwrap()
}

/// Entradas de trechos de frenagem: v_f e g no padrão, cada trecho com `d` fixo, o μ dado, η e θ no padrão.
fn frenagens(ds: &[f64], mu: impl Fn(u32) -> EntradaVinculada) -> Vec<EntradaVinculada> {
    let d = desc();
    let mut v = vec![padrao_de(&d, "v_f", 0), padrao_de(&d, "g", 0)];
    for (k, dk) in ds.iter().enumerate() {
        let k = k as u32;
        v.extend([fixo("d", k, Unidade::M, *dk), mu(k), padrao_de(&d, "eta", k), padrao_de(&d, "theta", k)]);
    }
    v
}

/// As mesmas entradas no modelo de trecho único (d e μ dados; o resto no padrão).
fn frenagem_f0(d: f64, mu: EntradaVinculada) -> Vec<EntradaVinculada> {
    let fd = FrenagemV1.descricao();
    vec![fixo("d", 0, Unidade::M, d), mu, padrao_de(&fd, "eta", 0), padrao_de(&fd, "theta", 0), padrao_de(&fd, "v_f", 0), padrao_de(&fd, "g", 0)]
}

/// Passos de entrada em grupo (C1, contrato-f1 (e)): símbolo com o índice do item e rótulo com o item; fora de grupo,
/// como na F0. E a memória inteira do GT1 pelo cálculo: a conversão de v_f e os passos do modelo, até o destaque.
#[test]
fn memoria_pelo_calculo_com_passos_de_entrada_em_grupo() {
    let d = desc();
    let biblioteca = biblioteca::biblioteca();
    let atrito = biblioteca.entradas.iter().find(|e| e.grandeza == frenagem::BIB_ATRITO && !matches!(e.distribuicao, Distribuicao::Fixo { .. })).unwrap().clone();
    let entradas = vec![
        ent("v_f", 0, Unidade::KmH, Distribuicao::Fixo { valor: 50.0 }, informado("vídeo")),
        padrao_de(&d, "g", 0),
        fixo("d", 0, Unidade::M, 20.0),
        uniforme("mu", 0, 0.65, 0.75, "tabela"),
        padrao_de(&d, "eta", 0),
        padrao_de(&d, "theta", 0),
        fixo("d", 1, Unidade::M, 30.0),
        ent("fa", 1, atrito.unidade, atrito.distribuicao.clone(), Procedencia::Biblioteca(ProcBiblioteca { versao: biblioteca.versao.clone(), entrada: atrito.clone() })),
        ent("theta", 1, Unidade::RampaPct, Distribuicao::Triangular { min: -3.0, moda: -2.0, max: -1.0 }, informado("nível")),
    ];
    // a biblioteca de atrito não abastece f_a: o cálculo recusa (origem inválida); com f_a informado, passa
    let config = ConfigCalculo { n: N_MIN, semente: 3, condicoes: vec![], correlacoes: vec![] };
    let p = PedidoCalculo { modelo_id: trechos::ID, modelo_versao: 1, entradas: &entradas, cenarios: &[], config: &config };
    assert!(calculo::validar(&p, &ctx()).iter().any(|a| a.codigo == codigo::ORIGEM_INVALIDA && a.chave.as_deref() == Some("fa")));
    let mut entradas = entradas;
    entradas[7] = ent("fa", 1, Unidade::Adim, Distribuicao::Uniforme { min: 0.4, max: 0.5 }, informado("Peck 2014"));
    let r = calcular(trechos::ID, &entradas, N_MIN, 3);
    let mem = &r.cenarios[0].memoria;
    let t: Vec<[&str; 6]> = mem.iter().map(campos).collect();
    // v_f (fora de grupo): como na F0
    assert_eq!(t[0], ["v_f", "Velocidade no fim do último trecho", "v_f [m/s] = v_f [km/h] ÷ 3,6", "v_f = 50 ÷ 3,6", "13,8889 m/s", r#"v_f = "50" div "3,6" = "13,8889 m/s""#]);
    assert_eq!(t[1], ["μ₁", "Atrito pneu–pavimento · Trecho 1", "μ₁ = (mín + máx)/2", "μ₁ = (0,65 + 0,75)/2", "0,7", r#"μ_1 = ("0,65" + "0,75") / 2 = "0,7""#]);
    assert_eq!(t[2], ["f_a₂", "Fator de arrasto · Trecho 2", "f_a₂ = (mín + máx)/2", "f_a₂ = (0,4 + 0,5)/2", "0,45", r#"f_(a,2) = ("0,4" + "0,5") / 2 = "0,45""#]);
    assert_eq!(
        t[3],
        ["θ₂", "Inclinação da via · Trecho 2", "θ₂ = (mín + mais provável + máx)/3", "θ₂ = (−3 + (−2) + (−1))/3", "−2 %", r#"θ_2 = ("−3" + ("−2") + ("−1")) / 3 = "−2 %""#]
    );
    assert_eq!(t[4], ["θ₂", "Inclinação da via · Trecho 2", "θ₂ = arctan(rampa ÷ 100)", "θ₂ = arctan(−2 ÷ 100)", "−1,14576°", r#"θ_2 = arctan("−2" div 100) = "−1,14576°""#]);
    // d fixo (sem passo); depois os passos do modelo, com os mesmos números
    assert_eq!(t[5][0], "f₁");
    assert_eq!(t[6][3], "f₂ = 0,45 × cos(−1,14576°) + sen(−1,14576°)");
    assert_eq!(t[7][3], "v₂ = √(13,8889² + 2 × 9,81 × 30 × 0,429914)");
    assert_eq!(mem.len(), 10);
    // o último passo termina no número do destaque
    let v = calculo::saida_principal(&r.cenarios[0], &d).unwrap();
    assert!(mem[9].resultado.starts_with(&v.central.t), "{} × {}", mem[9].resultado, v.central.t);

    // GT1 com entradas fixas: a memória do contrato inteira, depois da conversão de v_f; destaque "99,37 km/h"
    let mut fixas = frenagens(&[20.0, 30.0], |k| fixo("mu", k, Unidade::Adim, [0.7, 0.5][k as usize]));
    fixas[0] = ent("v_f", 0, Unidade::KmH, Distribuicao::Fixo { valor: 50.0 }, informado("vídeo"));
    let r = calcular(trechos::ID, &fixas, N_MIN, 3);
    let mem: Vec<&str> = r.cenarios[0].memoria.iter().map(|p| p.resultado.as_str()).collect();
    assert_eq!(mem, ["13,8889 m/s", "0,7", "0,5", "22,0726 m/s", "27,6022 m/s", "99,37 km/h"]);
    assert_eq!(calculo::destaque(&r, &d).as_deref(), Some("99,37 km/h"));
}

fn codigos_comuns(r: &ResultadoCalculo) -> Vec<(String, u32)> {
    r.avisos.iter().filter(|a| a.codigo == codigo::COEFICIENTE_COMUM).map(|a| (a.chave.clone().unwrap(), a.item.unwrap())).collect()
}

/// Ressalva `coeficiente_comum` (E-1): uma por entrada que usa o sorteio de outra, no item maior.
#[test]
fn ressalva_do_coeficiente_comum() {
    let ds = [20.0, 20.0, 20.0];
    // μ igual com incerteza nos três trechos: ressalva nos itens 1 e 2
    let r = calcular(trechos::ID, &frenagens(&ds, |k| uniforme("mu", k, 0.55, 0.7, "tabela")), N_MIN, 5);
    assert_eq!(codigos_comuns(&r), [("mu".into(), 1), ("mu".into(), 2)]);
    let a = r.avisos.iter().find(|a| a.codigo == codigo::COEFICIENTE_COMUM).unwrap();
    assert_eq!((a.nivel, a.mensagem.as_str()), (Nivel::Ressalva, "Mesmo coeficiente em mais de um trecho"));
    // igual mas fixo: não; diferente (outra fonte, outra faixa): não
    let r = calcular(trechos::ID, &frenagens(&ds, |k| fixo("mu", k, Unidade::Adim, 0.62)), N_MIN, 5);
    assert!(codigos_comuns(&r).is_empty());
    let r = calcular(trechos::ID, &frenagens(&ds, |k| uniforme("mu", k, 0.55, 0.7, ["a", "b", "c"][k as usize])), N_MIN, 5);
    assert!(codigos_comuns(&r).is_empty());
    let r = calcular(trechos::ID, &frenagens(&ds, |k| uniforme("mu", k, 0.55, 0.7 + f64::from(k) * 0.01, "tabela")), N_MIN, 5);
    assert!(codigos_comuns(&r).is_empty());
    // a mesma entrada da biblioteca em dois trechos (o 1 e o 3): sim, no item 2
    let b = biblioteca::biblioteca();
    let atrito = b.entradas.iter().find(|e| e.grandeza == frenagem::BIB_ATRITO && !matches!(e.distribuicao, Distribuicao::Fixo { .. })).unwrap().clone();
    let da_bib = |k: u32| ent("mu", k, atrito.unidade, atrito.distribuicao.clone(), Procedencia::Biblioteca(ProcBiblioteca { versao: b.versao.clone(), entrada: atrito.clone() }));
    let r = calcular(trechos::ID, &frenagens(&ds, |k| if k == 1 { uniforme("mu", k, 0.55, 0.7, "tabela") } else { da_bib(k) }), N_MIN, 5);
    assert_eq!(codigos_comuns(&r), [("mu".into(), 2)]);
    // ressalvas depois dos avisos, na ordem do catálogo (coeficiente_comum é a última da lista)
    let pos = |c: &str| r.avisos.iter().position(|a| a.codigo == c).unwrap();
    assert!(pos(codigo::ENTRADAS_INDEPENDENTES) < pos(codigo::REPOUSO_NO_FIM_DOS_TRECHOS) && pos(codigo::REPOUSO_NO_FIM_DOS_TRECHOS) < pos(codigo::COEFICIENTE_COMUM));
}

/// Balanço com μ comum (2 × 20 m): a linha do μ do trecho 2 tem sensibilidade 0 (o sorteio dele não é lido) e a
/// do trecho 1 leva os dois trechos, igual à do trecho único de 40 m com o mesmo μ.
#[test]
fn balanco_com_coeficiente_comum() {
    let mu = |k: u32| uniforme("mu", k, 0.55, 0.7, "tabela");
    let r = calcular(trechos::ID, &frenagens(&[20.0, 20.0], mu), N_MIN, 9);
    let s = calculo::saida_principal(&r.cenarios[0], &desc()).unwrap();
    let linha = |chave: &str, item: u32| s.balanco.iter().find(|l| l.chave == chave && l.item == item).unwrap();
    assert_eq!(linha("mu", 1).sensibilidade, Some(0.0));
    assert_eq!((linha("mu", 1).contribuicao.v, linha("mu", 1).fracao), (0.0, 0.0));
    let r0 = calcular(frenagem::ID, &frenagem_f0(40.0, mu(0)), N_MIN, 9);
    let s0 = calculo::saida_principal(&r0.cenarios[0], &FrenagemV1.descricao()).unwrap();
    let l0 = s0.balanco.iter().find(|l| l.chave == "mu").unwrap();
    assert!(perto(linha("mu", 0).sensibilidade.unwrap(), l0.sensibilidade.unwrap(), 1e-12), "{:?} × {:?}", linha("mu", 0).sensibilidade, l0.sensibilidade);
    assert_eq!(linha("mu", 0).fracao, 1.0);
    // separado (fontes diferentes): cada μ leva só o trecho dele
    let r = calcular(trechos::ID, &frenagens(&[20.0, 20.0], |k| uniforme("mu", k, 0.55, 0.7, ["a", "b"][k as usize])), N_MIN, 9);
    let s = calculo::saida_principal(&r.cenarios[0], &desc()).unwrap();
    let sens: Vec<f64> = s.balanco.iter().filter(|l| l.chave == "mu").map(|l| l.sensibilidade.unwrap()).collect();
    assert!(sens.iter().all(|x| *x > 0.0 && *x < 0.6 * l0.sensibilidade.unwrap()), "{sens:?}");
}

/// Referência por fora (`adendos/f1/M1-referencia.py`, `python3 -I`): quantis exatos (pela distribuição) e Monte
/// Carlo do Python (Mersenne Twister, outro gerador), com o erro-padrão do quantil empírico sqrt(p(1 − p)/N)/f(q).
struct Referencia {
    exato: [f64; 2],
    python: [f64; 2],
    erro_padrao: [f64; 2],
}

/// |z| < 3 contra o exato (um Monte Carlo) e contra o Monte Carlo do Python (dois independentes: √2·EP).
fn confere(rust: [f64; 2], r: &Referencia, nome: &str) {
    for k in 0..2 {
        let z_exato = (rust[k] - r.exato[k]) / r.erro_padrao[k];
        let z_python = (rust[k] - r.python[k]) / (std::f64::consts::SQRT_2 * r.erro_padrao[k]);
        println!("{nome} P{}: rust {} exato {} python {} z {z_exato:.2} / {z_python:.2}", [2.5, 97.5][k], rust[k], r.exato[k], r.python[k]);
        assert!(z_exato.abs() < 3.0 && z_python.abs() < 3.0, "{nome}: {} × {} / {} (z {z_exato}, {z_python})", rust[k], r.exato[k], r.python[k]);
    }
}

fn pontas(r: &ResultadoCalculo, d: &DescricaoModelo) -> [f64; 2] {
    let s = calculo::saida_principal(&r.cenarios[0], d).unwrap();
    [s.percentis.p2_5.v, s.percentis.p97_5.v]
}

/// GT1 ponta a ponta (N = 200 000, semente fixa): μ₁ uniforme de 0,65 a 0,75, o resto fixo; central = o caso fixo
/// (99,367 906 km/h) e o intervalo contra a referência por fora.
#[test]
fn gt1_com_incerteza_pelo_calculo() {
    let mut e = frenagens(&[20.0, 30.0], |k| if k == 0 { uniforme("mu", 0, 0.65, 0.75, "tabela") } else { fixo("mu", 1, Unidade::Adim, 0.5) });
    e[0] = ent("v_f", 0, Unidade::KmH, Distribuicao::Fixo { valor: 50.0 }, informado("vídeo"));
    let r = calcular(trechos::ID, &e, N_PADRAO, 20_261_126);
    let d = desc();
    let s = calculo::saida_principal(&r.cenarios[0], &d).unwrap();
    assert!(perto(s.central.v, 99.367_906, TOL_OURO), "{}", s.central.v);
    // D-A: duas casas pela incerteza-padrão (0,72 km/h); o "99,4" de (k) é o mesmo número com uma casa
    assert_eq!((s.central.t.as_str(), formato::arredondar(s.central.v, 1).as_str()), ("99,37", "99,4"));
    confere(
        pontas(&r, &d),
        &Referencia {
            exato: [98.144_889_627_529_76, 100.576_052_020_349_27],
            python: [98.146_233_552_028_63, 100.576_339_208_504_56],
            erro_padrao: [0.000_904_468_878_474_688_4, 0.000_882_605_714_444_563_6],
        },
        "GT1",
    );
    // v_t do trecho 2 não depende de μ₁: sem incerteza
    let v2 = r.cenarios[0].saidas.iter().find(|s| s.chave == "v_t" && s.item == 1).unwrap();
    assert!(v2.desvio.v == 0.0 && perto(v2.central.v, 79.461_488, TOL_OURO));
}

/// GT8 (E-1): 3 × 20 m com o mesmo μ U(0,55; 0,70) informado com a mesma fonte, N 200 000: percentis 2,5 e 97,5
/// iguais aos do trecho único de 60 m com o mesmo μ e a mesma semente (o subfluxo é por chave e item: o μ do item 0
/// é o mesmo sorteio) a 10⁻¹²; a referência por fora; e a largura mais de 1,4 vez a do sorteio separado.
#[test]
fn gt8_coeficiente_comum_igual_ao_trecho_unico() {
    let semente = 77_001;
    let comum = calcular(trechos::ID, &frenagens(&[20.0; 3], |k| uniforme("mu", k, 0.55, 0.7, "tabela")), N_PADRAO, semente);
    let unico = calcular(frenagem::ID, &frenagem_f0(60.0, uniforme("mu", 0, 0.55, 0.7, "tabela")), N_PADRAO, semente);
    let separado = calcular(trechos::ID, &frenagens(&[20.0; 3], |k| uniforme("mu", k, 0.55, 0.7, ["a", "b", "c"][k as usize])), N_PADRAO, semente);
    let (c, u, s) = (pontas(&comum, &desc()), pontas(&unico, &FrenagemV1.descricao()), pontas(&separado, &desc()));
    for k in 0..2 {
        assert!(perto(c[k], u[k], 1e-12), "P{}: {} × {}", [2.5, 97.5][k], c[k], u[k]);
    }
    confere(
        c,
        &Referencia {
            exato: [91.914_599_058_038_68, 103.064_768_374_066_62],
            python: [91.916_311_554_549_62, 103.063_062_722_220_52],
            erro_padrao: [0.004_345_996_133_543_669, 0.003_875_820_015_164_035_7],
        },
        "GT8 comum",
    );
    confere(
        s,
        &Referencia {
            exato: [93.789_088_812_696_85, 101.361_959_430_962_39],
            python: [93.800_615_894_086_49, 101.375_219_452_335_83],
            erro_padrao: [0.010_057_794_340_651_16, 0.009_306_364_754_300_767],
        },
        "GT8 separado",
    );
    let razao = (c[1] - c[0]) / (s[1] - s[0]);
    println!("GT8 largura comum/separado: {razao}");
    assert!(razao > 1.4, "{razao}");
    assert_eq!(codigos_comuns(&comum), [("mu".into(), 1), ("mu".into(), 2)]);
    assert!(codigos_comuns(&separado).is_empty());
}

/// Um trecho de frenagem pelo cálculo inteiro (com incerteza em d, μ, η e θ): os números das saídas `v` com os
/// mesmos bits do modelo de trecho único (mesmas chaves e itens = mesmos sorteios); o GUM a 10⁻¹⁵ (a soma de Z² segue
/// a ordem canônica, que difere entre os modelos só quando v_f tem incerteza).
#[test]
fn um_trecho_pelo_calculo_igual_a_f0() {
    let d = desc();
    let fd = FrenagemV1.descricao();
    let incertas = |item: u32| {
        [
            ent("d", item, Unidade::M, Distribuicao::Normal { media: 27.5, desvio: 0.4, min: None, max: None }, informado("trena")),
            uniforme("mu", item, 0.65, 0.8, "tabela"),
            ent("eta", item, Unidade::Pct, Distribuicao::Triangular { min: 85.0, moda: 95.0, max: 100.0 }, informado("ensaio")),
            ent("theta", item, Unidade::RampaPct, Distribuicao::Normal { media: -2.0, desvio: 0.5, min: Some(-4.0), max: Some(0.0) }, informado("nível")),
        ]
    };
    for vf_incerto in [false, true] {
        let vf = if vf_incerto { ent("v_f", 0, Unidade::KmH, Distribuicao::Uniforme { min: 5.0, max: 15.0 }, informado("vídeo")) } else { padrao_de(&d, "v_f", 0) };
        let mut novo = vec![vf.clone(), padrao_de(&d, "g", 0)];
        novo.extend(incertas(0));
        let mut velho = incertas(0).to_vec();
        velho.extend([vf, padrao_de(&fd, "g", 0)]);
        let a = calcular(trechos::ID, &novo, N_PADRAO, 4242);
        let b = calcular(frenagem::ID, &velho, N_PADRAO, 4242);
        let (sa, sb) = (calculo::saida_principal(&a.cenarios[0], &d).unwrap(), calculo::saida_principal(&b.cenarios[0], &fd).unwrap());
        let bits = |s: &ResultadoSaida| {
            let p = &s.percentis;
            [s.central.v, s.media.v, s.desvio.v, s.minimo.v, s.maximo.v, p.p2_5.v, p.p5.v, p.p25.v, p.p50.v, p.p75.v, p.p95.v, p.p97_5.v].map(f64::to_bits)
        };
        assert_eq!(bits(sa), bits(sb), "v_f incerto: {vf_incerto}");
        assert_eq!(sa.histograma, sb.histograma);
        let (ga, gb) = (sa.gum.as_ref().unwrap(), sb.gum.as_ref().unwrap());
        assert!(perto(ga.incerteza_combinada.v, gb.incerteza_combinada.v, 1e-15));
        // o que vai ao laudo (textos do GUM) é o mesmo mesmo quando os bits diferem
        let textos = |g: &ResumoGum| [g.incerteza_combinada.t.clone(), g.intervalo_min.t.clone(), g.intervalo_max.t.clone()];
        assert_eq!(textos(ga), textos(gb));
        if !vf_incerto {
            assert_eq!(ga, gb);
        }
        // v_t·0 é o mesmo número de v
        let vt = a.cenarios[0].saidas.iter().find(|s| s.chave == "v_t" && s.item == 0).unwrap();
        assert_eq!(bits(vt), bits(sa));
        assert_eq!(a.cenarios[0].validas, b.cenarios[0].validas);
    }
}

/// Trecho que acelera (GT7 com incerteza): as iterações fora do domínio contam como falha e o perito vê
/// `simulacoes_fora_do_dominio`; acima de 5 % o cálculo é recusado.
#[test]
fn trecho_que_acelera_e_falha_contada() {
    let d = desc();
    let mut e = frenagens(&[20.0], |_| fixo("mu", 0, Unidade::Adim, 0.7));
    e.extend([
        fixo("d", 1, Unidade::M, 10.0),
        uniforme("fa", 1, 0.25, 0.8, "Peck 2014"),
        ent("theta", 1, Unidade::RampaPct, Distribuicao::Fixo { valor: -30.0 }, informado("nível")),
    ]);
    // f = f_a·cos θ + sen θ ≤ 0 com f_a ≤ tan(16,7°) = 0,3: 9 % das iterações → recusado
    let config = ConfigCalculo { n: N_MIN * 10, semente: 1, condicoes: vec![], correlacoes: vec![] };
    let p = PedidoCalculo { modelo_id: trechos::ID, modelo_versao: 1, entradas: &e, cenarios: &[], config: &config };
    let c = calculo::calcular(&p, &ctx()).unwrap();
    assert_eq!(c.estado, EstadoCalculo::Invalido);
    assert!(c.problemas.iter().any(|a| a.codigo == codigo::AMOSTRAS_INSUFICIENTES), "{:?}", c.problemas);
    // 0,29 a 0,8: cerca de 2 % de falhas, calculado com o aviso pericial
    e[7] = uniforme("fa", 1, 0.29, 0.8, "Peck 2014");
    let r = calcular(trechos::ID, &e, N_MIN * 10, 1);
    let a = r.avisos.iter().find(|a| a.codigo == codigo::SIMULACOES_FORA_DO_DOMINIO).unwrap();
    assert!(a.n.unwrap() > 0 && r.cenarios[0].falhas.iter().any(|f| f.codigo == falha::ARRASTO_NAO_POSITIVO));
    assert!(calculo::saida_principal(&r.cenarios[0], &d).is_some());
}


// ---------------------------------------------------------------------------
// Revisão do M1: reprodução por fora com o gerador de D-G e contas fechadas

/// Os sete percentis de `v` são os de uma reprodução por fora (revisor: ChaCha20 da RFC 8439 escrito em Python, o
/// subfluxo, o quantil e os índices de D-E do contrato-f0, a conta de (e) na ordem do contrato), bit a bit; média e
/// desvio a 10⁻¹³ (a soma do motor é em SI, a da reprodução em km/h). Prova que o desvio de GT8 separado contra o
/// quantil exato (P97,5 a z = −2,11) é a amostra da semente 77 001, não defeito: em 31 sementes os z ficam com média
/// ~0 e desvio ~1 (`adendos/f1/M1-revisao.md`).
#[test]
fn reproducao_por_fora_com_o_gerador_do_contrato() {
    let estat = |r: &ResultadoCalculo| {
        let s = calculo::saida_principal(&r.cenarios[0], &desc()).unwrap();
        let p = &s.percentis;
        ([s.media.v, s.desvio.v], [p.p2_5.v, p.p5.v, p.p25.v, p.p50.v, p.p75.v, p.p95.v, p.p97_5.v])
    };
    let confere = |r: &ResultadoCalculo, md: [f64; 2], ps: [f64; 7], nome: &str| {
        let (a, b) = estat(r);
        assert!(perto(a[0], md[0], 1e-13) && perto(a[1], md[1], 1e-13), "{nome}: {a:?} × {md:?}");
        assert_eq!(b.map(f64::to_bits), ps.map(f64::to_bits), "{nome}: {b:?} × {ps:?}");
    };
    let sep = calcular(trechos::ID, &frenagens(&[20.0; 3], |k| uniforme("mu", k, 0.55, 0.7, ["a", "b", "c"][k as usize])), N_PADRAO, 77_001);
    confere(
        &sep,
        [97.632_155_530_567_33, 1.953_715_653_669_211_5],
        [93.783_632_691_765_56, 94.360_799_848_167_35, 96.267_837_857_080_68, 97.652_060_078_771_84, 99.026_495_315_600_85, 100.834_326_184_512_7, 101.342_319_110_672_73],
        "GT8 separado",
    );
    let com = calcular(trechos::ID, &frenagens(&[20.0; 3], |k| uniforme("mu", k, 0.55, 0.7, "tabela")), N_PADRAO, 77_001);
    confere(
        &com,
        [97.585_346_791_466_56, 3.384_550_669_617_669],
        [91.911_637_389_277_84, 92.223_797_363_183_86, 94.675_309_868_191_96, 97.634_620_166_545_76, 100.539_216_090_036_89, 102.784_381_412_003_34, 103.066_946_262_024_64],
        "GT8 comum",
    );
}

/// GUM com μ comum em conta fechada (2 × 20 m, μ U(0,55; 0,70), u = 0,15/√12): v = 3,6·√(2g·20·(μ₁ + μ₂)).
/// Comum: Z = (v(μ̄ + u, μ̄ + u) − v(μ̄ − u, μ̄ − u))/2 = 2,763 590 408 km/h, sensibilidade 63,822 386 6 km/h, toda no
/// μ do trecho 1. Separado: Z = (v(μ̄ + u, μ̄) − v(μ̄ − u, μ̄))/2 = 1,381 172 134 em cada, u_c = √2·Z = 1,953 272 363.
#[test]
fn gum_com_coeficiente_comum_em_conta_fechada() {
    let gum = |fontes: [&str; 2]| {
        let r = calcular(trechos::ID, &frenagens(&[20.0, 20.0], |k| uniforme("mu", k, 0.55, 0.7, fontes[k as usize])), N_MIN, 9);
        let s = calculo::saida_principal(&r.cenarios[0], &desc()).unwrap().clone();
        let sens: Vec<f64> = s.balanco.iter().filter(|l| l.chave == "mu").map(|l| l.sensibilidade.unwrap()).collect();
        (s.gum.unwrap().incerteza_combinada.v, sens, r.avisos.iter().any(|a| a.codigo == codigo::ENTRADAS_INDEPENDENTES))
    };
    let (uc, sens, independentes) = gum(["t", "t"]);
    assert!(perto(uc, 2.763_590_407_912_801, 1e-12), "{uc}");
    assert!(perto(sens[0], 63.822_386_637_532_94, 1e-12) && sens[1] == 0.0, "{sens:?}");
    // uma grandeza só: não se diz que as entradas foram tratadas como independentes
    assert!(!independentes);
    let (uc, sens, independentes) = gum(["a", "b"]);
    assert!(perto(uc, 1.953_272_363_358_056_9, 1e-12), "{uc}");
    assert!(sens.iter().all(|s| perto(*s, 31.896_804_126_049_446, 1e-12)), "{sens:?}");
    assert!(independentes);
}
