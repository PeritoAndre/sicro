// Testes do pacote M5 (contrato-f4, (d) e (n)): o modelo `velocidade_guinada`. Dono: M5.
//
// Fontes abertas (`pesquisa/fontes/`): McNally e Bartlett 2002, p. 19 (corda de 50 ft e flecha de 20 in: raio de
// 188,3 ft; 1 ft a menos na corda: 7,4 ft; 1 ft a menos na flecha: 280,8 ft); Zębala et al. 2018, Tab. 3 e 4
// (μ 0,69; raios 33, 31, 28, 27 e velocidades 54, 52, 50, 49 km/h; 45, 43, 41, 40 km/h); Lambourn et al. 2007 (TRL
// PPR223), Tab. 1, corrida 1 (R 51,0 m; μ 0,77 → 44 mph, 1,02 → 51 mph); NCHRP 774, eq. 6. Os números de ouro
// são os de contrato-f4, (d), refeitos em `adendos/f4/abertura-referencia.py` e `critica-referencia.py`; a
// conferência por fora do M5 (sistema de forças no plano inclinado, outro gerador) está em `adendos/f4/M5-construcao.md`.

use std::path::Path;

use chrono::TimeZone;
use serde_json::Value;

use crate::models::reconstrucao::*;
use crate::reconstrucao::avisos::{self, codigo, falha};
use crate::reconstrucao::biblioteca;
use crate::reconstrucao::calculo::{self, Contexto, PedidoCalculo};
use crate::reconstrucao::conclusao::PREMISSA_GUINADA;
use crate::reconstrucao::formato::{self, MENOS};
use crate::reconstrucao::grandeza;
use crate::reconstrucao::modelo::{ContextoAvisos, Falha, Forma, Modelo};
use crate::reconstrucao::modelos::guinada::{self, conta, GuinadaV1, GRUPO, SAIDA_RAIO, X_E, X_ESTACOES, X_G, X_MU, Y_ESTACOES, Y_V};

const G: f64 = 9.81;

fn forma(n: usize) -> Forma {
    Forma::nova(&GuinadaV1.descricao(), &[(GRUPO, n as u32)]).unwrap()
}

/// Entradas em SI: μ, e (rampa %, convertida como o programa converte), g e (C, M) por estação, em m.
fn x(mu: f64, e_pct: f64, g: f64, estacoes: &[(f64, f64)]) -> Vec<f64> {
    let mut x = vec![f64::NAN; X_ESTACOES + 2 * estacoes.len()];
    (x[X_MU], x[X_E], x[X_G]) = (mu, grandeza::para_si(Unidade::RampaPct, e_pct), g);
    for (k, (c, m)) in estacoes.iter().enumerate() {
        (x[X_ESTACOES + 2 * k], x[X_ESTACOES + 2 * k + 1]) = (*c, *m);
    }
    x
}

fn avaliar(x: &[f64]) -> Result<Vec<f64>, Falha> {
    let n = (x.len() - X_ESTACOES) / 2;
    let mut y = vec![f64::NAN; Y_ESTACOES + 2 * n];
    GuinadaV1.avaliar(&forma(n), x, &mut y).map(|()| y)
}

fn perto(a: f64, b: f64, rel: f64) -> bool {
    (a - b).abs() <= rel * b.abs()
}

fn kmh(v: f64) -> f64 {
    grandeza::de_si(Unidade::KmH, v)
}

/// Raios e velocidades (km/h) por estação.
fn por_estacao(y: &[f64]) -> (Vec<f64>, Vec<f64>) {
    let n = (y.len() - Y_ESTACOES) / 2;
    ((0..n).map(|k| y[Y_ESTACOES + 2 * k]).collect(), (0..n).map(|k| kmh(y[Y_ESTACOES + 2 * k + 1])).collect())
}

fn raiz_fixtures() -> std::path::PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/reconstrucao")
}

fn ler(nome: &str) -> Value {
    serde_json::from_str(&std::fs::read_to_string(raiz_fixtures().join(nome)).unwrap()).unwrap()
}

fn gg2() -> Vec<f64> {
    x(0.75, 4.0, G, &[(30.0, 1.2), (20.0, 0.6), (15.0, 0.45)])
}

// ---------------------------------------------------------------------------
// Casos de ouro, (d)

/// GG1: conta fechada, R = 20²/(8·0,5) + 0,25 = 100,25 m; v = √(9,81·100,25·0,7).
#[test]
fn gg1_conta_fechada() {
    let y = avaliar(&x(0.7, 0.0, G, &[(20.0, 0.5)])).unwrap();
    assert!(perto(y[Y_ESTACOES], 100.25, 1e-12), "{}", y[Y_ESTACOES]);
    assert!(perto(y[Y_V], 26.237_697_116_9, 1e-11) && perto(kmh(y[Y_V]), 94.455_709_62, 1e-10), "{}", y[Y_V]);
    assert_eq!(y[Y_V].to_bits(), y[Y_ESTACOES + 1].to_bits());
    // de cabeça: plana, μ 1, R 10,2 m (C² = 8·M·(R − M/2)) e g 9,80665 → 10,0014 m/s
    let m = 1.0;
    let c = (8.0 * m * (10.2 - m / 2.0_f64)).sqrt();
    assert!((avaliar(&x(1.0, 0.0, 9.806_65, &[(c, m)])).unwrap()[Y_V] - 10.001_4).abs() < 5e-5);
}

/// GG2: três estações, μ 0,75, e +4 %; a principal é a da estação 1 (início da marca).
#[test]
fn gg2_tres_estacoes() {
    let y = avaliar(&gg2()).unwrap();
    let (r, v) = por_estacao(&y);
    for (a, b) in r.iter().zip([94.35, 83.633_333_333_3, 62.725]) {
        assert!(perto(*a, b, 1e-12), "{r:?}");
    }
    for (a, b) in v.iter().zip([98.840_659_66, 93.058_143_95, 80.590_716_69]) {
        assert!(perto(*a, b, 1e-10), "{v:?}");
    }
    assert!(perto(kmh(y[Y_V]), 98.840_659_662_3, 1e-12), "{}", kmh(y[Y_V]));
    assert_eq!(y[Y_V].to_bits(), y[Y_ESTACOES + 1].to_bits());
}

/// GG3 e o sinal: e −4 % (caída para fora) dá menos que a plana; +4 % (caída para dentro) dá mais.
#[test]
fn gg3_sinal_da_superelevacao() {
    let v = |e: f64| kmh(avaliar(&x(0.7, e, G, &[(20.0, 0.5)])).unwrap()[Y_V]);
    assert!(perto(v(-4.0), 90.459_588_03, 1e-10), "{}", v(-4.0));
    assert!(v(-4.0) < v(0.0) && v(0.0) < v(4.0));
    // contrato (c): R 100,25, μ 0,7: ±5 % → 99,528 e 89,468 km/h
    assert!((v(5.0) - 99.528).abs() < 5e-4 && (v(-5.0) - 89.468).abs() < 5e-4, "{} {}", v(5.0), v(-5.0));
}

/// GG5: McNally e Bartlett 2002, p. 19, convertido para SI (C 15,24 m, M 0,508 m): R 57,404 m = 188,3333 ft
/// ("188.3 ft" na fonte); e as sensibilidades da fonte: 1 ft a menos na corda, 7,4 ft; na flecha, 280,8 ft.
#[test]
fn gg5_mcnally() {
    let y = avaliar(&x(0.7, 0.0, G, &[(15.24, 0.508)])).unwrap();
    assert!(perto(y[Y_ESTACOES], 57.404, 1e-12), "{}", y[Y_ESTACOES]);
    assert_eq!(format!("{:.1}", y[Y_ESTACOES] / 0.3048), "188.3");
    assert!(perto(kmh(y[Y_V]), 71.475_483_58, 1e-10));
    let raio_ft = |c_ft: f64, m_ft: f64| avaliar(&x(0.7, 0.0, G, &[(c_ft * 0.3048, m_ft * 0.3048)])).unwrap()[Y_ESTACOES] / 0.3048;
    let base = raio_ft(50.0, 20.0 / 12.0);
    assert_eq!(format!("{:.1}", base - raio_ft(49.0, 20.0 / 12.0)), "7.4");
    // 280,75 exato: a fonte imprime 280,8 (meia unidade para cima)
    assert!((raio_ft(50.0, 20.0 / 12.0 - 1.0) - base - 280.75).abs() < 1e-9);
}

/// ZB1 e ZB2: Zębala et al. 2018, Tab. 3 e 4 (μ 0,69, plana): a conta da fonte e os inteiros que ela imprime.
/// A fonte calcula a velocidade com o raio já arredondado ao inteiro (Tab. 3, estação 4: R 26,68 → 27 m → 48,67 →
/// 49 km/h; com o raio inteiro, 48,38 → 48): os inteiros de v saem do raio inteiro, pela mesma conta (C 20 e a flecha
/// que dá esse raio). Reprodução da conta, não validação do método (as velocidades medidas foram 47,8 e 40,1 km/h).
#[test]
fn zb_zebala_tabelas_3_e_4() {
    let casos: [(&[(f64, f64)], [f64; 4], [f64; 4], [f64; 4], [f64; 4]); 2] = [
        (
            &[(10.0, 0.38), (12.0, 0.59), (15.0, 1.02), (17.0, 1.39)],
            [33.084_736_842_1, 30.803_474_576_3, 28.083_529_411_8, 26.684_208_633_1],
            [53.873_524_91, 51.983_007_63, 49.634_927_67, 48.382_545_49],
            [33.0, 31.0, 28.0, 27.0],
            [54.0, 52.0, 50.0, 49.0],
        ),
        (
            &[(10.0, 0.54), (12.0, 0.88), (15.0, 1.54), (16.0, 1.87)],
            [23.418_148_148_1, 20.894_545_454_5, 19.032_987_013_0, 18.047_299_465_2],
            [45.325_001_21, 42.813_231_95, 40.861_567_76, 39.789_424_91],
            [23.0, 21.0, 19.0, 18.0],
            [45.0, 43.0, 41.0, 40.0],
        ),
    ];
    for (estacoes, r_ref, v_ref, r_fonte, v_fonte) in casos {
        let (r, v) = por_estacao(&avaliar(&x(0.69, 0.0, G, estacoes)).unwrap());
        for k in 0..4 {
            assert!(perto(r[k], r_ref[k], 1e-9) && perto(v[k], v_ref[k], 1e-9), "{k}: {r:?} {v:?}");
            assert_eq!(r[k].round(), r_fonte[k], "{k}");
            let m = r_fonte[k] - (r_fonte[k] * r_fonte[k] - 100.0).sqrt();
            let v_do_inteiro = kmh(avaliar(&x(0.69, 0.0, G, &[(20.0, m)])).unwrap()[Y_V]);
            assert_eq!(v_do_inteiro.round(), v_fonte[k], "{k}: {v_do_inteiro}");
        }
    }
}

/// TL: TRL PPR223, Tab. 1, corrida 1: R 51,0 m (C 20 e a flecha que dá 51,0), μ 0,77 → 44 mph; 1,02 → 51 mph.
#[test]
fn tl_trl_tabela_1() {
    let m = 51.0 - (51.0_f64 * 51.0 - 100.0).sqrt();
    for (mu, refe, fonte) in [(0.77, 43.905_464, 44.0), (1.02, 50.532_792, 51.0)] {
        let y = avaliar(&x(mu, 0.0, G, &[(20.0, m)])).unwrap();
        assert!(perto(y[Y_ESTACOES], 51.0, 1e-12));
        let mph = y[Y_V] / 0.447_04;
        assert!(perto(mph, refe, 1e-8), "{mph}");
        assert_eq!(mph.round(), fonte);
    }
}

/// GF1–GF3 e as mesmas falhas na memória.
#[test]
fn gf_falhas_e_limiar_da_flecha() {
    // GF1: μ 0,25 com −15° (μ + e < 0)
    let mut gf1 = x(0.25, 0.0, G, &[(20.0, 0.5)]);
    gf1[X_E] = -guinada::E_MAX_RAD;
    assert_eq!(avaliar(&gf1), Err(Falha(falha::ADERENCIA_NAO_POSITIVA)));
    assert_eq!(GuinadaV1.memoria(&forma(1), &gf1, &[2, 2, 2]), Err(Falha(falha::ADERENCIA_NAO_POSITIVA)));
    // 1 − μ·e ≤ 0: μ 2 com +15° (2·0,268 < 1: ainda aderente); μ 2 e e 26,8 % passa; o denominador só some com μ·e ≥ 1
    assert!(avaliar(&x(2.0, 26.79, G, &[(20.0, 0.5)])).is_ok());
    let mut den = x(4.0, 0.0, G, &[(20.0, 0.5)]);
    den[X_E] = guinada::E_MAX_RAD;
    assert_eq!(avaliar(&den), Err(Falha(falha::ADERENCIA_NAO_POSITIVA)));
    // GF2: flecha além de meia corda (na segunda estação também)
    assert_eq!(avaliar(&x(0.7, 0.0, G, &[(20.0, 11.0)])), Err(Falha(falha::FLECHA_ALEM_DA_MEIA_CORDA)));
    assert_eq!(avaliar(&x(0.7, 0.0, G, &[(20.0, 0.5), (20.0, 10.01)])), Err(Falha(falha::FLECHA_ALEM_DA_MEIA_CORDA)));
    assert!(avaliar(&x(0.7, 0.0, G, &[(20.0, 10.0)])).is_ok());
    // GF3: o limiar de `flecha_pequena` (C 20 m): 0,0999 avisa, 0,1001 não
    assert!(codigos(&x(0.7, 0.0, G, &[(20.0, 0.0999)])).contains(&codigo::FLECHA_PEQUENA.to_string()));
    assert!(!codigos(&x(0.7, 0.0, G, &[(20.0, 0.1001)])).contains(&codigo::FLECHA_PEQUENA.to_string()));
}

/// `avaliar` pura (bits iguais em duas chamadas, de qualquer `y` de partida); posições pela forma; tamanhos errados
/// recusados.
#[test]
fn avaliar_pura_e_posicoes() {
    for xx in [gg2(), x(0.69, 0.0, G, &[(10.0, 0.38)]), x(1.1, -8.0, 9.7, &[(50.0, 3.0), (5.0, 0.05), (33.3, 1.0), (14.0, 0.2), (20.0, 0.6), (25.0, 2.0)])] {
        let n = (xx.len() - X_ESTACOES) / 2;
        let (mut y1, mut y2) = (vec![f64::NAN; Y_ESTACOES + 2 * n], vec![0.0; Y_ESTACOES + 2 * n]);
        GuinadaV1.avaliar(&forma(n), &xx, &mut y1).unwrap();
        GuinadaV1.avaliar(&forma(n), &xx, &mut y2).unwrap();
        assert_eq!(y1.iter().map(|v| v.to_bits()).collect::<Vec<_>>(), y2.iter().map(|v| v.to_bits()).collect::<Vec<_>>());
    }
    let f = forma(2);
    let mut xx = vec![f64::NAN; 7];
    for ((c, i), v) in [("mu", 0), ("e", 0), ("g", 0), ("c", 0), ("m", 0), ("c", 1), ("m", 1)].into_iter().zip([0.6, 0.0, 9.8, 20.0, 0.5, 16.0, 0.32]) {
        xx[f.entrada(c, i).unwrap()] = v;
    }
    let mut y = vec![f64::NAN; 5];
    GuinadaV1.avaliar(&f, &xx, &mut y).unwrap();
    let r2: f64 = 16.0 * 16.0 / (8.0 * 0.32) + 0.32 / 2.0;
    assert_eq!(y[f.saida(SAIDA_RAIO, 1).unwrap()].to_bits(), r2.to_bits());
    assert_eq!(y[f.saida("v_e", 1).unwrap()].to_bits(), (9.8 * r2 * 0.6 / 1.0_f64).sqrt().to_bits());
    assert_eq!(y[f.saida("v", 0).unwrap()].to_bits(), (9.8 * 100.25 * 0.6 / 1.0_f64).sqrt().to_bits());
    assert_eq!(GuinadaV1.avaliar(&f, &xx[..5], &mut y), Err(Falha(codigo::ENTRADA_INVALIDA)));
    assert_eq!(GuinadaV1.avaliar(&f, &xx, &mut y[..4]), Err(Falha(codigo::ENTRADA_INVALIDA)));
}

/// Só `mat::tan` e `mat::raiz` no modelo (a regra geral da fachada está em `contrato_testes`).
#[test]
fn so_tan_e_raiz() {
    let fonte = include_str!("modelos/guinada.rs");
    let usados: Vec<&str> = fonte.match_indices("mat::").map(|(i, _)| fonte[i + 5..].split(|c: char| !c.is_alphanumeric() && c != '_').next().unwrap()).collect();
    assert!(usados.contains(&"tan") && usados.contains(&"raiz"), "{usados:?}");
    assert!(usados.iter().all(|u| ["tan", "raiz"].contains(u)), "{usados:?}");
}

// ---------------------------------------------------------------------------
// Avisos do modelo

fn ctx_de(xx: &[f64]) -> (Vec<bool>, Vec<bool>) {
    (vec![false; xx.len()], vec![false; xx.len()])
}

fn avisos_de(xx: &[f64]) -> Vec<Aviso> {
    let (sem, pad) = ctx_de(xx);
    GuinadaV1.avisos(&forma((xx.len() - X_ESTACOES) / 2), &ContextoAvisos { centrais: xx, sem_incerteza: &sem, no_padrao: &pad })
}

fn codigos(xx: &[f64]) -> Vec<String> {
    avisos_de(xx).into_iter().map(|a| a.codigo).collect()
}

const SEMPRE: [&str; 3] = [codigo::PREMISSAS_DA_GUINADA, codigo::RAIO_DA_MARCA, codigo::ATRITO_TRANSVERSAL];

/// `flecha_pequena` (M 0,0999 sim, 0,1001 não, C 20; e no limiar exato, ≥), `corda_curta` (14,99 sim, 15 não),
/// `uma_estacao` só com uma estação, as três ressalvas sempre; ordem do catálogo e, no código, a das estações.
#[test]
fn avisos_do_modelo() {
    assert_eq!(codigos(&gg2()), SEMPRE);
    let uma = x(0.7, 0.0, G, &[(20.0, 0.5)]);
    // a ordem do catálogo (a ressalva da estação única vem depois das três)
    assert_eq!(codigos(&uma), [&SEMPRE[..], &[codigo::UMA_ESTACAO]].concat());
    // o limiar exato: com C 20 e esta flecha, |∂R/∂M|·0,01/R dá 0,1 em ponto flutuante (achado por busca, `≥` avisa)
    let m_limiar = 0.099_980_009_993_404_98_f64;
    let (c, m) = (20.0_f64, m_limiar);
    assert_eq!((-(c * c) / (8.0 * m * m) + 0.5).abs() * 0.01 / (c * c / (8.0 * m) + m / 2.0), 0.1);
    assert!(codigos(&x(0.7, 0.0, G, &[(20.0, m_limiar), (30.0, 1.0)])).contains(&codigo::FLECHA_PEQUENA.to_string()));
    // a flecha da estação 2 e a corda da 3; a 1 sem aviso
    let lista = avisos_de(&x(0.7, 0.0, G, &[(20.0, 0.5), (20.0, 0.0999), (14.99, 0.5), (15.0, 0.1001)]));
    let resumo: Vec<(&str, Option<&str>, Option<u32>, Nivel)> = lista.iter().map(|a| (a.codigo.as_str(), a.chave.as_deref(), a.item, a.nivel)).collect();
    assert_eq!(
        resumo,
        [
            (codigo::FLECHA_PEQUENA, Some("m"), Some(1), Nivel::Pericial),
            (codigo::CORDA_CURTA, Some("c"), Some(2), Nivel::Aviso),
            (codigo::PREMISSAS_DA_GUINADA, None, None, Nivel::Ressalva),
            (codigo::RAIO_DA_MARCA, None, None, Nivel::Ressalva),
            (codigo::ATRITO_TRANSVERSAL, None, None, Nivel::Ressalva),
        ]
    );
    // duas flechas pequenas: na ordem das estações
    let duas = avisos_de(&x(0.7, 0.0, G, &[(10.0, 0.05), (20.0, 0.5), (12.0, 0.03)]));
    let fp: Vec<(Option<u32>, &str)> = duas.iter().filter(|a| a.chave.is_some()).map(|a| (a.item, a.codigo.as_str())).collect();
    assert_eq!(fp, [(Some(0), codigo::FLECHA_PEQUENA), (Some(2), codigo::FLECHA_PEQUENA), (Some(0), codigo::CORDA_CURTA), (Some(2), codigo::CORDA_CURTA)]);
    assert!(duas.windows(2).all(|w| avisos::ordem(&w[0].codigo) <= avisos::ordem(&w[1].codigo)));
    // contrato (d): 9,992 cm a 10 m de corda e 9,999 a 30 m; 5 cm avisa e 10 cm cala em toda corda de 10 a 30 m
    for c in [10.0, 15.0, 20.0, 30.0] {
        assert!(codigos(&x(0.7, 0.0, G, &[(c, 0.05)])).contains(&codigo::FLECHA_PEQUENA.to_string()), "{c}");
        assert!(!codigos(&x(0.7, 0.0, G, &[(c, 0.1)])).contains(&codigo::FLECHA_PEQUENA.to_string()), "{c}");
    }
    assert!(codigos(&x(0.7, 0.0, G, &[(10.0, 0.099_91)])).contains(&codigo::FLECHA_PEQUENA.to_string()));
    assert!(!codigos(&x(0.7, 0.0, G, &[(10.0, 0.099_93)])).contains(&codigo::FLECHA_PEQUENA.to_string()));
    // centro fora do domínio do modelo: os avisos do caso central seguem (o cálculo é recusado na memória)
    assert_eq!(codigos(&x(0.25, -30.0, G, &[(20.0, 0.5), (20.0, 0.4)])), SEMPRE);
}

/// `raios_nao_decrescem` pelo gancho das saídas, com desvios montados à mão (SI): u 3 e 4 → limiar 1,96·5 = 9,8 m
/// (sem a raiz seria 1,96·25); aumento de 10 m avisa, 9,7 não; desvios nulos: qualquer aumento avisa, igual não;
/// diminuir nunca avisa; a entrada citada é a corda da estação de raio maior.
#[test]
fn raios_nao_decrescem_pelo_gancho() {
    let f = forma(3);
    let xx = gg2();
    let (sem, pad) = ctx_de(&xx);
    let ctx = ContextoAvisos { centrais: &xx, sem_incerteza: &sem, no_padrao: &pad };
    let rodar = |r: [f64; 3], u: [f64; 3]| -> Vec<(String, Option<String>, Option<u32>)> {
        let mut c = vec![30.0; 7];
        let mut d = vec![0.5; 7];
        for k in 0..3 {
            (c[Y_ESTACOES + 2 * k], d[Y_ESTACOES + 2 * k]) = (r[k], u[k]);
        }
        GuinadaV1.avisos_das_saidas(&f, &ctx, &c, &d).into_iter().map(|a| (a.codigo, a.chave, a.item)).collect()
    };
    let aviso = |k: u32| (codigo::RAIOS_NAO_DECRESCEM.to_string(), Some("c".to_string()), Some(k));
    assert_eq!(rodar([100.0, 110.0, 90.0], [3.0, 4.0, 0.0]), [aviso(1)]);
    assert_eq!(rodar([100.0, 109.7, 90.0], [3.0, 4.0, 0.0]), []);
    assert_eq!(rodar([100.0, 90.0, 90.000_001], [0.0, 0.0, 0.0]), [aviso(2)]);
    assert_eq!(rodar([100.0, 100.0, 100.0], [0.0, 0.0, 0.0]), []);
    assert_eq!(rodar([120.0, 110.0, 100.0], [0.0, 0.0, 0.0]), []);
    assert_eq!(rodar([100.0, 125.2, 150.0], [0.0, 0.0, 0.0]), [aviso(1), aviso(2)]);
    assert_eq!(avisos::nivel(codigo::RAIOS_NAO_DECRESCEM), Nivel::Pericial);
    // uma estação: nada a comparar; vetores de tamanho errado: nada
    let f1 = forma(1);
    assert!(GuinadaV1.avisos_das_saidas(&f1, &ctx, &[1.0, 1.0, 1.0], &[0.0; 3]).is_empty());
    assert!(GuinadaV1.avisos_das_saidas(&f, &ctx, &[1.0, 1.0, 1.0], &[0.0; 3]).is_empty());
}

// ---------------------------------------------------------------------------
// Memória

fn campos(p: &PassoMemoria) -> [&str; 6] {
    [&p.simbolo, &p.descricao, &p.expressao, &p.substituido, &p.resultado, &p.typst]
}

/// Casas de cada saída sem incerteza (D-A, quatro significativos), na unidade de exibição.
fn casas_fixas(xx: &[f64]) -> Vec<i32> {
    let y = avaliar(xx).unwrap();
    y.iter()
        .enumerate()
        .map(|(j, v)| {
            let un = if j >= Y_ESTACOES && (j - Y_ESTACOES) % 2 == 0 { Unidade::M } else { Unidade::KmH };
            formato::casas_do_valor(grandeza::de_si(un, *v), 0.0)
        })
        .collect()
}

/// Memória de GG2 caractere a caractere: raio e velocidade de cada estação (m e m/s, seis significativos), depois a
/// principal em km/h com as casas da saída; `e` substituído pelo valor da tangente.
#[test]
fn memoria_de_gg2() {
    let xx = gg2();
    let casas = casas_fixas(&xx);
    assert_eq!(casas[Y_V], 2);
    let p = GuinadaV1.memoria(&forma(3), &xx, &casas).unwrap();
    let esperado: [[&str; 6]; 7] = [
        [
            "R₁",
            "Raio da trajetória · Estação 1",
            "R₁ = C₁²/(8·M₁) + M₁/2",
            "R₁ = 30²/(8 × 1,2) + 1,2/2",
            "94,35 m",
            r#"R_1 = C_1^2 / (8 M_1) + M_1 / 2 = "30"^2 / (8 times "1,2") + "1,2" / 2 = "94,35 m""#,
        ],
        [
            "v₁",
            "Velocidade na estação · Estação 1",
            "v₁ = √(g·R₁·(μ + e)/(1 − μ·e))",
            "v₁ = √(9,81 × 94,35 × (0,75 + 0,04)/(1 − 0,75 × 0,04))",
            "27,4557 m/s",
            r#"v_1 = sqrt(g R_1 (mu + e) / (1 - mu e)) = sqrt("9,81" times "94,35" times ("0,75" + "0,04") / (1 - "0,75" times "0,04")) = "27,4557 m/s""#,
        ],
        [
            "R₂",
            "Raio da trajetória · Estação 2",
            "R₂ = C₂²/(8·M₂) + M₂/2",
            "R₂ = 20²/(8 × 0,6) + 0,6/2",
            "83,6333 m",
            r#"R_2 = C_2^2 / (8 M_2) + M_2 / 2 = "20"^2 / (8 times "0,6") + "0,6" / 2 = "83,6333 m""#,
        ],
        [
            "v₂",
            "Velocidade na estação · Estação 2",
            "v₂ = √(g·R₂·(μ + e)/(1 − μ·e))",
            "v₂ = √(9,81 × 83,6333 × (0,75 + 0,04)/(1 − 0,75 × 0,04))",
            "25,8495 m/s",
            r#"v_2 = sqrt(g R_2 (mu + e) / (1 - mu e)) = sqrt("9,81" times "83,6333" times ("0,75" + "0,04") / (1 - "0,75" times "0,04")) = "25,8495 m/s""#,
        ],
        [
            "R₃",
            "Raio da trajetória · Estação 3",
            "R₃ = C₃²/(8·M₃) + M₃/2",
            "R₃ = 15²/(8 × 0,45) + 0,45/2",
            "62,725 m",
            r#"R_3 = C_3^2 / (8 M_3) + M_3 / 2 = "15"^2 / (8 times "0,45") + "0,45" / 2 = "62,725 m""#,
        ],
        [
            "v₃",
            "Velocidade na estação · Estação 3",
            "v₃ = √(g·R₃·(μ + e)/(1 − μ·e))",
            "v₃ = √(9,81 × 62,725 × (0,75 + 0,04)/(1 − 0,75 × 0,04))",
            "22,3863 m/s",
            r#"v_3 = sqrt(g R_3 (mu + e) / (1 - mu e)) = sqrt("9,81" times "62,725" times ("0,75" + "0,04") / (1 - "0,75" times "0,04")) = "22,3863 m/s""#,
        ],
        ["v", "Velocidade no início da marca", "v [km/h] = 3,6·v₁ [m/s]", "v = 3,6 × 27,4557", "98,84 km/h", r#"v = "3,6" times "27,4557" = "98,84 km/h""#],
    ];
    assert_eq!(p.iter().map(campos).collect::<Vec<_>>(), esperado);
    // com as casas da incerteza (uma casa), o último passo segue o destaque
    let mut uma = casas.clone();
    uma[Y_V] = 1;
    assert_eq!(GuinadaV1.memoria(&forma(3), &xx, &uma).unwrap()[6].resultado, "98,8 km/h");
}

/// Superelevação negativa entre parênteses, com U+2212, na soma e no produto; nenhum hífen.
#[test]
fn memoria_com_superelevacao_negativa() {
    let xx = x(0.7, -4.0, G, &[(20.0, 0.5)]);
    let p = GuinadaV1.memoria(&forma(1), &xx, &casas_fixas(&xx)).unwrap();
    assert_eq!(p[1].substituido, format!("v₁ = √(9,81 × 100,25 × (0,7 + ({MENOS}0,04))/(1 − 0,7 × ({MENOS}0,04)))"));
    assert!(p[1].typst.contains(r#"("0,7" + ("−0,04")) / (1 - "0,7" times ("−0,04"))"#), "{}", p[1].typst);
    assert!(p.iter().all(|q| !q.substituido.contains('-') && !q.resultado.contains('-')));
    assert_eq!(p[2].resultado, "90,46 km/h");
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

fn sem(t: &str, sufixo: &str) -> String {
    t.strip_suffix(sufixo).unwrap_or_else(|| panic!("{t} sem {sufixo}")).to_string()
}

/// Refaz cada passo só com os números impressos e devolve (refeito, impresso sem unidade); confere que os operandos
/// são os das entradas (`formato::memoria` do SI) e que o resultado de um passo é o número que o seguinte usa.
fn refazer(p: &[PassoMemoria], xx: &[f64]) -> Vec<(f64, String)> {
    let n = (p.len() - 1) / 2;
    let m = formato::memoria;
    let (mu, e, g) = (m(xx[X_MU]), m(xx[X_E].tan()), m(xx[X_G]));
    let mut saida = Vec::new();
    let mut v1 = String::new();
    for k in 0..n {
        let (pr, pv) = (&p[2 * k], &p[2 * k + 1]);
        let [c, oito, mm, mm2, dois] = numeros(&pr.substituido)[..] else { panic!("{}", pr.substituido) };
        assert_eq!((c, oito, mm, mm2, dois), (m(xx[X_ESTACOES + 2 * k]).as_str(), "8", m(xx[X_ESTACOES + 2 * k + 1]).as_str(), mm, "2"));
        let r = sem(&pr.resultado, " m");
        saida.push((le(c) * le(c) / (8.0 * le(mm)) + le(mm) / 2.0, r.clone()));
        let [gg, rr, mu1, e1, um, mu2, e2] = numeros(&pv.substituido)[..] else { panic!("{}", pv.substituido) };
        assert_eq!([gg, rr, mu1, e1, um, mu2, e2], [g.as_str(), r.as_str(), mu.as_str(), e.as_str(), "1", mu.as_str(), e.as_str()]);
        let v = sem(&pv.resultado, " m/s");
        saida.push(((le(gg) * le(rr) * (le(mu1) + le(e1)) / (1.0 - le(mu1) * le(e1))).sqrt(), v.clone()));
        if k == 0 {
            v1 = v;
        }
    }
    let [tres6, v1b] = numeros(&p[2 * n].substituido)[..] else { panic!("{}", p[2 * n].substituido) };
    assert_eq!((tres6, v1b), ("3,6", v1.as_str()));
    saida.push((3.6 * le(&v1), sem(&p[2 * n].resultado, " km/h")));
    saida
}

/// D-R numa grade (C 5–50 m, M 0,05–3 m, μ 0,3–1,1, e −8 % a +12 %, 1 a 6 estações; 0, 1, 2, 4 e 6 casas pedidas e
/// as do destaque sem incerteza): cada passo refeito com os operandos impressos, arredondado às casas impressas, fica a
/// ±1 na última; o impresso é o valor exato arredondado; os intermediários com no máximo seis significativos e o km/h
/// com no máximo as casas pedidas. Sem exceção.
#[test]
fn memoria_fecha_na_calculadora() {
    let pares: Vec<(f64, f64)> = [5.0, 10.0, 14.99, 20.0, 33.3, 50.0]
        .iter()
        .flat_map(|c| [0.05, 0.123_4, 0.5, 1.2, 3.0].iter().map(move |m| (*c, *m)))
        .filter(|(c, m)| *m <= c / 2.0)
        .collect();
    let (mut casos, mut passos_conferidos, mut diferem, mut menos_casas) = (0_u32, 0_u32, 0_u32, 0_u32);
    for mu in [0.3, 0.55, 0.7, 1.1] {
        for e in [-8.0, -2.5, 0.0, 4.0, 12.0] {
            for n in 1..=6_usize {
                for inicio in (0..pares.len()).step_by(3) {
                    let estacoes: Vec<(f64, f64)> = (0..n).map(|k| pares[(inicio + 5 * k) % pares.len()]).collect();
                    let xx = x(mu, e, G, &estacoes);
                    let Ok(c) = conta(&forma(n), &xx) else { continue };
                    let mut exatos = Vec::new();
                    for k in 0..n {
                        exatos.extend([c.r[k], c.v[k]]);
                    }
                    exatos.push(3.6 * c.v[0]);
                    let cf = casas_fixas(&xx);
                    for pedidas in [vec![0; cf.len()], vec![1; cf.len()], vec![2; cf.len()], vec![4; cf.len()], vec![6; cf.len()], cf] {
                        let p = GuinadaV1.memoria(&forma(n), &xx, &pedidas).unwrap();
                        assert_eq!(p.len(), 2 * n + 1);
                        let onde = format!("μ {mu}, e {e} %, {estacoes:?}, casas {:?}", pedidas[Y_V]);
                        for (k, ((refeito, impresso), exato)) in refazer(&p, &xx).iter().zip(&exatos).enumerate() {
                            let ultimo = k == 2 * n;
                            let teto = if ultimo { pedidas[Y_V] } else { formato::casas_significativas(*exato, 6) };
                            // sem vírgula (casas ≤ 0): a maior casa que dá esse texto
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
                            menos_casas += u32::from(ultimo && casas < teto);
                            passos_conferidos += 1;
                        }
                    }
                    casos += 1;
                }
            }
        }
    }
    let medido = format!("{casos} casos; {passos_conferidos} passos; última casa refeita difere em {diferem}; km/h com menos casas que as pedidas em {menos_casas}");
    println!("memoria_fecha_na_calculadora (guinada): {medido}");
    assert!(casos > 400 && passos_conferidos > 15_000, "{medido}");
}

/// Cada `typst` da memória (GG2, superelevação negativa, seis estações, flecha de 5 cm) e a fórmula do modelo
/// compilam no gerador do relatório, em PDF comum e em PDF/A-2b, sem aviso; os números aparecem no texto.
#[test]
fn typst_da_memoria_compila_no_relatorio() {
    use crate::relatorio_pdf::{self, Entrada, Modelo as ModeloPdf};
    let desc = GuinadaV1.descricao();
    let mut equacoes = vec![serde_json::json!({ "typst": desc.formula_typst, "alt": desc.formula })];
    let casos = [
        gg2(),
        x(0.7, -4.0, G, &[(20.0, 0.5)]),
        x(1.1, 12.0, 9.7, &[(50.0, 3.0), (5.0, 0.05), (33.3, 1.0), (14.0, 0.2), (20.0, 0.6), (25.0, 2.0)]),
        x(0.3, -8.0, G, &[(10.0, 0.05)]),
    ];
    for xx in &casos {
        let n = (xx.len() - X_ESTACOES) / 2;
        for p in GuinadaV1.memoria(&forma(n), xx, &casas_fixas(xx)).unwrap() {
            equacoes.push(serde_json::json!({ "typst": p.typst, "alt": format!("{} = {}", p.substituido, p.resultado) }));
        }
    }
    assert_eq!(equacoes.len(), 1 + 7 + 3 + 13 + 3);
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
    for t in ["94,35 m", "27,4557 m/s", "98,84 km/h", "83,6333", &format!("{MENOS}0,04"), "90,46 km/h"] {
        assert!(texto.contains(t), "{t}");
    }
}

// ---------------------------------------------------------------------------
// Ponta a ponta por `calculo::calcular`

fn ctx() -> Contexto<'static> {
    Contexto { biblioteca: biblioteca::biblioteca(), versao_sicro: "6.4.0" }
}

fn ev(chave: &str, item: u32, unidade: Unidade, distribuicao: Distribuicao, procedencia: Procedencia) -> EntradaVinculada {
    EntradaVinculada { chave: chave.into(), item, unidade, distribuicao, procedencia }
}

fn informado(fonte: &str) -> Procedencia {
    Procedencia::Informado(ProcInformado { fonte: fonte.into() })
}

fn normal(media: f64, desvio: f64) -> Distribuicao {
    Distribuicao::Normal { media, desvio, min: None, max: None }
}

fn fixo(valor: f64) -> Distribuicao {
    Distribuicao::Fixo { valor }
}

fn calcular(entradas: &[EntradaVinculada], n: u32, semente: u64) -> ResultadoCalculo {
    let cfg = ConfigCalculo { n, semente, condicoes: vec![], correlacoes: vec![] };
    let p = PedidoCalculo { modelo_id: guinada::ID, modelo_versao: 1, entradas, cenarios: &[], config: &cfg };
    let c = calculo::calcular(&p, &ctx()).unwrap();
    assert_eq!(c.estado, EstadoCalculo::Calculado, "{:?}", c.problemas);
    c.resultado.unwrap()
}

/// Documento com μ informado, e no padrão ou informado, g no padrão e as estações informadas (em m, desvio `u`).
fn doc(mu: Distribuicao, e: Option<f64>, estacoes: &[(f64, f64)], u: f64) -> Vec<EntradaVinculada> {
    let d = |v: f64| if u > 0.0 { normal(v, u) } else { fixo(v) };
    let mut v = vec![
        ev("mu", 0, Unidade::Adim, mu, informado("ensaio de frenagem")),
        match e {
            Some(e) => ev("e", 0, Unidade::RampaPct, fixo(e), informado("nível digital")),
            None => ev("e", 0, Unidade::RampaPct, fixo(0.0), Procedencia::Padrao),
        },
        ev("g", 0, Unidade::MS2, fixo(9.81), Procedencia::Padrao),
    ];
    for (k, (c, m)) in estacoes.iter().enumerate() {
        v.push(ev("c", k as u32, Unidade::M, d(*c), informado("trena")));
        v.push(ev("m", k as u32, Unidade::M, d(*m), informado("trena")));
    }
    v
}

fn tem(r: &ResultadoCalculo, codigo: &str, chave: Option<&str>, item: Option<u32>) -> bool {
    r.avisos.iter().any(|a| a.codigo == codigo && a.chave.as_deref() == chave && a.item == item)
}

/// GG4 pelos comandos: (20; 0,5) e (20; 0,4) fixos → raios 100,25 → 125,2: `raios_nao_decrescem` na estação 2.
/// Com incerteza (contrato (d), exemplo do MC): M 0,50 e 0,48 em 20 m, R₂ − R₁ = 4,16 m: com σ(M) 0,5 cm avisa
/// (limiar 3,21 m), com 2 cm não (11,7 m).
#[test]
fn gg4_raios_ponta_a_ponta() {
    let r = calcular(&doc(fixo(0.7), None, &[(20.0, 0.5), (20.0, 0.4)], 0.0), 1000, 7);
    let s = &calculo::cenario_base(&r).unwrap().saidas;
    assert!(perto(s[Y_ESTACOES].central.v, 100.25, 1e-12) && perto(s[Y_ESTACOES + 2].central.v, 125.2, 1e-12));
    assert!(tem(&r, codigo::RAIOS_NAO_DECRESCEM, Some("c"), Some(1)), "{:?}", r.avisos);
    let r = calcular(&doc(fixo(0.7), None, &[(20.0, 0.4), (20.0, 0.5)], 0.0), 1000, 7);
    assert!(!tem(&r, codigo::RAIOS_NAO_DECRESCEM, Some("c"), Some(1)));
    let com = |sigma: f64| {
        let mut d = doc(fixo(0.7), None, &[(20.0, 0.5), (20.0, 0.48)], 0.0);
        for e in d.iter_mut().filter(|e| e.chave == "m") {
            if let Distribuicao::Fixo { valor } = e.distribuicao {
                e.distribuicao = normal(valor, sigma);
            }
        }
        calcular(&d, 20_000, 20_261_127)
    };
    assert!(tem(&com(0.005), codigo::RAIOS_NAO_DECRESCEM, Some("c"), Some(1)));
    assert!(!tem(&com(0.02), codigo::RAIOS_NAO_DECRESCEM, Some("c"), Some(1)));
}

/// A fixture F4 (μ U(0,7; 0,8), e N(4 %, 0,5), estação 1 do croqui, estação 2 informada) com N 200 000 e a semente
/// dela: o central é a conta do centro (GG2, estação 1) e as pontas do intervalo batem com a referência por fora
/// (2·10⁶ sorteios, outro gerador, a física pelo sistema de forças) com |z| < 3. A frase com a premissa do método.
#[test]
fn fixture_ponta_a_ponta() {
    let d: CalculoDoc = serde_json::from_value(ler("f4-guinada-forma.json")).unwrap();
    assert_eq!(d.config.n, 200_000);
    let r = calcular(&d.entradas, d.config.n, d.config.semente);
    let base = calculo::cenario_base(&r).unwrap();
    assert_eq!((base.validas, base.falhas.len()), (200_000, 0));
    let s = calculo::saida_principal(base, &GuinadaV1.descricao()).unwrap();
    assert!(perto(s.central.v, 98.840_659_662_3, 1e-9), "{}", s.central.v);
    // referência (M5-construcao.md): p2,5 95,2651 e p97,5 102,3951 km/h; erro-padrão do percentil a 2·10⁵ (0,0068 e
    // 0,0071) somado ao da referência a 2·10⁶ (0,0022 e 0,0023)
    for (obtido, refe, ep) in [(s.percentis.p2_5.v, 95.265_1, 0.007_2), (s.percentis.p97_5.v, 102.395_1, 0.007_5)] {
        let z = (obtido - refe) / ep;
        assert!(z.abs() < 3.0, "{obtido} × {refe}: z {z}");
    }
    // a média: 98,8325 (erro-padrão 0,0045 a 2·10⁵ e 0,0014 na referência)
    assert!(((s.media.v - 98.832_52) / 0.004_7).abs() < 3.0, "{}", s.media.v);
    assert_eq!(calculo::destaque(&r, &GuinadaV1.descricao()).as_deref().map(|t| t.starts_with("98,8 km/h")), Some(true));
    let inicio = format!("Admitidas as entradas e as distribuições do relatório de cálculo anexo, tratadas como independentes, {PREMISSA_GUINADA}, estima-se a velocidade do veículo no início da marca em 98,8 km/h, com intervalo de abrangência de 95 % de ");
    assert!(r.conclusao.starts_with(&inicio), "{}", r.conclusao);
    assert!(r.conclusao.ends_with("(simulação de Monte Carlo, 200.000 iterações)."), "{}", r.conclusao);
    for proibida in ["confiança", "certeza", "comprovad", "impacto", "culpa", "causa"] {
        assert!(!r.conclusao.to_lowercase().contains(proibida), "{proibida}: {}", r.conclusao);
    }
    for c in SEMPRE {
        assert!(tem(&r, c, None, None), "{c}");
    }
    assert!(!tem(&r, codigo::UMA_ESTACAO, None, None) && !tem(&r, codigo::RAIOS_NAO_DECRESCEM, Some("c"), Some(1)));
}

/// Com `e` no padrão, a premissa da pista plana antes da do método; sem incerteza, a forma 4 da F0.
#[test]
fn frase_com_a_pista_plana() {
    let r = calcular(&doc(fixo(0.7), None, &[(20.0, 0.5)], 0.0), 1000, 7);
    assert_eq!(
        r.conclusao,
        format!("Admitidos os valores do relatório de cálculo anexo, sem incerteza informada, e {}, {PREMISSA_GUINADA}, calcula-se a velocidade do veículo no início da marca em 94,46 km/h.", guinada::PREMISSA_PLANA)
    );
    let r = calcular(&doc(normal(0.7, 0.03), Some(4.0), &[(20.0, 0.5), (18.0, 0.42)], 0.01), 5000, 3);
    assert!(!r.conclusao.contains(guinada::PREMISSA_PLANA) && r.conclusao.contains(PREMISSA_GUINADA), "{}", r.conclusao);
    for proibida in ["confiança", "certeza", "comprovad"] {
        assert!(!r.conclusao.contains(proibida));
    }
}

/// Crítica: a flecha em cm. 60 cm ≡ 0,60 m (mesmos bits nas saídas), com o passo "M₂ [m] = M₂ [cm] ÷ 100" na
/// memória e o raio com o valor em m; 0,35 digitado em cm (a flecha em m digitada no campo de cm) → `flecha_pequena`.
#[test]
fn flecha_em_centimetros() {
    let em_m = doc(fixo(0.75), Some(4.0), &[(30.0, 1.2), (20.0, 0.6)], 0.0);
    let mut em_cm = em_m.clone();
    let k = em_cm.iter().position(|e| e.chave == "m" && e.item == 1).unwrap();
    (em_cm[k].unidade, em_cm[k].distribuicao) = (Unidade::Cm, fixo(60.0));
    let (a, b) = (calcular(&em_m, 1000, 7), calcular(&em_cm, 1000, 7));
    let bits = |r: &ResultadoCalculo| calculo::cenario_base(r).unwrap().saidas.iter().map(|s| s.central.v.to_bits()).collect::<Vec<_>>();
    assert_eq!(bits(&a), bits(&b));
    let mem = &calculo::cenario_base(&b).unwrap().memoria;
    let passo = mem.iter().find(|p| p.expressao == "M₂ [m] = M₂ [cm] ÷ 100").expect("passo do cm");
    assert_eq!((passo.substituido.as_str(), passo.resultado.as_str()), ("M₂ = 60 ÷ 100", "0,6 m"));
    let r2 = mem.iter().find(|p| p.simbolo == "R₂").unwrap();
    assert_eq!(r2.substituido, "R₂ = 20²/(8 × 0,6) + 0,6/2");
    assert!(!calculo::cenario_base(&a).unwrap().memoria.iter().any(|p| p.expressao.contains("[cm]")));
    // 0,35 no campo de cm: 3,5 mm de flecha em 20 m de corda
    let mut errado = doc(fixo(0.75), Some(4.0), &[(20.0, 0.5)], 0.0);
    let k = errado.iter().position(|e| e.chave == "m").unwrap();
    (errado[k].unidade, errado[k].distribuicao) = (Unidade::Cm, fixo(0.35));
    let r = calcular(&errado, 1000, 7);
    assert!(tem(&r, codigo::FLECHA_PEQUENA, Some("m"), Some(0)), "{:?}", r.avisos);
    assert!(!tem(&calcular(&doc(fixo(0.75), Some(4.0), &[(20.0, 0.35)], 0.0), 1000, 7), codigo::FLECHA_PEQUENA, Some("m"), Some(0)));
}

// ---------------------------------------------------------------------------
// Revisão (adendos/f4/M5-revisao.md): casos do revisor, refeitos por fora pelo sistema de forças no plano inclinado

/// Casos do revisor: plana com μ 1 e R 10,2 m (g 9,81); ±12 % e ±15° (os dois sinais); flecha igual a meia corda
/// (semicírculo, R = C/2) e um passo além; corda e flecha em pés (50 ft e 20 in) com a saída em mph.
#[test]
fn revisao_casos_do_revisor() {
    let c = (8.0 * 1.0 * (10.2 - 0.5_f64)).sqrt();
    assert!(perto(avaliar(&x(1.0, 0.0, G, &[(c, 1.0)])).unwrap()[Y_V], 10.003_099_519_648_9, 1e-12));
    let v = |e: f64| kmh(avaliar(&x(0.7, e, G, &[(20.0, 0.5)])).unwrap()[Y_V]);
    assert!(perto(v(12.0), 106.816_510_06, 1e-10) && perto(v(-12.0), 82.580_698_27, 1e-10), "{} {}", v(12.0), v(-12.0));
    assert!(perto(v(26.79), 123.222_714_89, 1e-10));
    let mut borda = x(2.0, 0.0, G, &[(20.0, 0.5)]);
    borda[X_E] = guinada::E_MAX_RAD;
    assert!(avaliar(&borda).is_ok(), "1 − μ·e ≥ 0,464 em todo o domínio");
    let y = avaliar(&x(0.7, 0.0, G, &[(20.0, 10.0)])).unwrap();
    assert_eq!(y[Y_ESTACOES], 10.0);
    assert_eq!(avaliar(&x(0.7, 0.0, G, &[(20.0, 10.0 + 1e-12)])), Err(Falha(falha::FLECHA_ALEM_DA_MEIA_CORDA)));
    let y = avaliar(&x(0.7, 0.0, G, &[(50.0 * 0.3048, 20.0 * 0.0254)])).unwrap();
    assert!(perto(y[Y_ESTACOES] / 0.3048, 188.333_333_333_3, 1e-12) && perto(y[Y_V] / 0.447_04, 44.412_806, 1e-7), "{}", y[Y_V] / 0.447_04);
}

/// Flecha em normal com desvio grande (em cm, C 20 m fixa, μ 0,7): as iterações com M ≤ 0 saem como fora do domínio,
/// contadas e avisadas; as pontas do intervalo são as da distribuição sem essas iterações (conta do revisor pela
/// normal truncada: 10 ± 3 cm, 0,0429 % fora, p2,5 167,4150 e p97,5 327,7928 km/h; 5 ± 2 cm, 0,621 % fora, 223,2945
/// e 592,1704 km/h, contra 641,87 sem cortar). Tolerâncias de 3 erros-padrão do percentil a N 200 000.
#[test]
fn revisao_flecha_pequena_no_monte_carlo() {
    for (m, u, fora, p_lo, tol_lo, p_hi, tol_hi, pequena) in [
        (10.0, 3.0, 85.8, 167.4150, 0.3, 327.7928, 2.1, false),
        (5.0, 2.0, 1242.0, 223.2945, 0.45, 592.1704, 7.0, true),
    ] {
        let mut d = doc(fixo(0.7), None, &[(20.0, 0.1)], 0.0);
        let k = d.iter().position(|e| e.chave == "m").unwrap();
        (d[k].unidade, d[k].distribuicao) = (Unidade::Cm, normal(m, u));
        let r = calcular(&d, 200_000, 20_261_127);
        let base = calculo::cenario_base(&r).unwrap();
        let n_fora: u32 = base.falhas.iter().map(|f| f.n).sum();
        assert!(base.falhas.iter().all(|f| f.codigo == falha::ENTRADA_FORA_DO_DOMINIO), "{:?}", base.falhas);
        assert!((f64::from(n_fora) - fora).abs() < 3.0 * fora.sqrt(), "{m} cm: {n_fora}");
        assert!(r.avisos.iter().any(|a| a.codigo == codigo::SIMULACOES_FORA_DO_DOMINIO && a.n == Some(u64::from(n_fora))), "{:?}", r.avisos);
        assert_eq!(tem(&r, codigo::FLECHA_PEQUENA, Some("m"), Some(0)), pequena);
        let s = calculo::saida_principal(base, &GuinadaV1.descricao()).unwrap();
        let (lo, hi) = (s.percentis.p2_5.v, s.percentis.p97_5.v);
        println!("revisao {m} ± {u} cm: fora {n_fora}; p2,5 {lo}; p97,5 {hi}; avisos {:?}", r.avisos.iter().map(|a| &a.codigo).collect::<Vec<_>>());
        assert!((lo - p_lo).abs() < tol_lo && (hi - p_hi).abs() < tol_hi, "{m} cm: {lo} {hi}");
    }
}

/// Estações invertidas (GG2 de trás para a frente, σ(M) 1 cm): o aviso nas estações 2 e 3 (as de raio maior que a
/// anterior); na ordem, nenhum.
#[test]
fn revisao_raios_com_estacoes_invertidas() {
    let est = [(30.0, 1.2), (20.0, 0.6), (15.0, 0.45)];
    let inv: Vec<(f64, f64)> = est.iter().rev().copied().collect();
    let r = calcular(&doc(fixo(0.75), Some(4.0), &inv, 0.01), 20_000, 5);
    let itens: Vec<Option<u32>> = r.avisos.iter().filter(|a| a.codigo == codigo::RAIOS_NAO_DECRESCEM).map(|a| a.item).collect();
    assert_eq!(itens, [Some(1), Some(2)]);
    assert!(r.avisos.iter().all(|a| a.codigo != codigo::RAIOS_NAO_DECRESCEM || a.chave.as_deref() == Some("c")));
    let r = calcular(&doc(fixo(0.75), Some(4.0), &est, 0.01), 20_000, 5);
    assert!(!r.avisos.iter().any(|a| a.codigo == codigo::RAIOS_NAO_DECRESCEM));
}

/// A conclusão lida pela defesa: nada de impacto, excesso, culpa, causa, certeza; diz início da marca e a premissa.
#[test]
fn revisao_frase_sem_afirmar_o_que_a_conta_nao_prova() {
    let r = calcular(&doc(normal(0.7, 0.03), Some(-3.0), &[(20.0, 0.5), (18.0, 0.42)], 0.01), 5000, 3);
    let f = r.conclusao.to_lowercase();
    assert!(f.contains("no início da marca") && f.contains("limite de aderência lateral") && f.contains("sem frenagem nem aceleração"), "{f}");
    for p in ["impacto", "excesso", "culpa", "causa", "confiança", "certeza", "comprovad", "acima", "antes da marca", "deslizamento", "frenagem do veículo"] {
        assert!(!f.contains(p), "{p}: {f}");
    }
}
