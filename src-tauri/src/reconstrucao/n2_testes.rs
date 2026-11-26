//! Testes do pacote N2 (modelo de referência) que não cabem em `modelos/frenagem.rs`: casos de ouro com a fonte
//! citada, memória, avisos. Aqui a conferência por fora pode usar as funções do `std`. Dono: N2.
//!
//! Fontes abertas (dossiê, `pesquisa/fontes/`): Gurgel et al. 2015, RBEF 37(4):4305 (`gurgel-2015-rbef-37-4-4305.pdf`);
//! Pedrosa & Mirad, repositório UNIUBE, apud Aragão 2016 (`pedrosa-mirad-uniube.pdf`). Os números de ouro são os
//! do contrato, (e), refeitos por fora em `adendos/f0/N2-referencia.py` (aritmética decimal de 60 algarismos).

use std::path::PathBuf;

use crate::models::reconstrucao::{Aviso, Distribuicao, Nivel, PassoMemoria, Unidade, N_PADRAO};

use super::avisos::{self, codigo, falha};
use super::formato::{self, MENOS};
use super::grandeza;
use super::modelo::{ContextoAvisos, Falha, Forma, Modelo};
use super::modelos::{
    self,
    frenagem::{self, X_D, X_ETA, X_G, X_MU, X_THETA, X_VF, Y_F, Y_V},
};

/// Tolerância dos casos G1–G4 contra os números do contrato (dados com oito algarismos).
const TOL_OURO: f64 = 5e-7;
/// Gravidade padrão do modelo.
const G: f64 = 9.81;

fn modelo() -> &'static dyn Modelo {
    modelos::achar(frenagem::ID, 1).expect("modelo de referência")
}

fn forma() -> Forma {
    Forma::nova(&modelo().descricao(), &[]).unwrap()
}

/// Entradas em SI na ordem canônica: `d` e `μ` dados; as demais no padrão do modelo (η = 1, θ = 0, v_f = 0,
/// g = 9,81), pela mesma conversão do motor.
fn padrao(d: f64, mu: f64) -> [f64; 6] {
    let mut x = [f64::NAN; 6];
    for (i, e) in modelo().descricao().entradas.iter().enumerate() {
        if let Some(p) = &e.padrao {
            let Distribuicao::Fixo { valor } = p.distribuicao else { panic!("{}: padrão não fixo", e.chave) };
            x[i] = grandeza::para_si(p.unidade, valor);
        }
    }
    x[X_D] = d;
    x[X_MU] = mu;
    assert_eq!((x[X_ETA], x[X_THETA], x[X_VF], x[X_G]), (1.0, 0.0, 0.0, G));
    x
}

/// `(v, f)` em SI.
fn avaliar(x: &[f64; 6]) -> Result<(f64, f64), Falha> {
    let mut y = [f64::NAN; 2];
    modelo().avaliar(&forma(), x, &mut y).map(|()| (y[Y_V], y[Y_F]))
}

fn memoria(x: &[f64; 6], casas_de_v: i32) -> Vec<PassoMemoria> {
    modelo().memoria(&forma(), x, &[casas_de_v, 3]).unwrap()
}

/// A equação de (e) escrita com as funções do `std`, por fora da fachada `mat`.
fn por_fora(x: &[f64; 6]) -> (f64, f64) {
    let f = x[X_MU] * x[X_ETA] * x[X_THETA].cos() + x[X_THETA].sin();
    ((x[X_VF].powi(2) + 2.0 * x[X_G] * x[X_D] * f).sqrt(), f)
}

fn kmh(v: f64) -> f64 {
    grandeza::de_si(Unidade::KmH, v)
}

fn graus(g: f64) -> f64 {
    grandeza::para_si(Unidade::Grau, g)
}

fn perto(a: f64, b: f64, relativo: f64) -> bool {
    (a - b).abs() <= relativo * b.abs()
}

/// Texto de número da memória de volta a f64 (vírgula decimal, sinal U+2212).
pub(super) fn le(t: &str) -> f64 {
    t.replace(MENOS, "-").replace(',', ".").parse().unwrap_or_else(|_| panic!("não é número: {t:?}"))
}

/// Com `N2_DESPEJO=<pasta>`, grava o arquivo que `adendos/f0/N2-referencia.py` confere por fora.
fn despejar(nome: &str, linhas: &[String]) {
    if let Ok(pasta) = std::env::var("N2_DESPEJO") {
        std::fs::write(PathBuf::from(pasta).join(nome), linhas.join("\n") + "\n").unwrap();
    }
}

// ---------------------------------------------------------------------------
// Casos de ouro, (e)

/// G1. Pedrosa & Mirad (UNIUBE), apud Aragão 2016: "o veículo imprimiu 63 metros de marcas de frenagem retilíneas
/// e contínuas, o pavimento é asfáltico, horizontal e seco (μ = 0,8) … O veículo imprimia uma velocidade de 113km/h."
#[test]
fn g1_pedrosa_e_mirad_63_m_de_marca() {
    let (v, f) = avaliar(&padrao(63.0, 0.8)).unwrap();
    assert!(perto(v, 31.445_953_6, TOL_OURO), "{v}");
    assert!(perto(kmh(v), 113.205_43, TOL_OURO), "{}", kmh(v));
    assert_eq!(formato::arredondar(kmh(v), 0), "113", "a fonte dá 113 km/h");
    // no plano e sem perda de eficiência o fator de arrasto é o atrito, exato
    assert_eq!(f, 0.8);
}

/// G2. Gurgel 2015, seção 3 (caso validado, PA 275, 03/08/2014): "o coeficiente de atrito entre os pneu do
/// caminhão e o solo é 0,49"; "ao longo do trecho total, que é dado por 52,5 m" (27,5 m + 25 m); "desprezando a
/// parcela de danos, encontramos uma velocidade de 81 km/h"; "o caminhão trafegava entre 73 km/h e 89 km/h";
/// tacógrafo: "aproximadamente 85 km/h".
#[test]
fn g2_gurgel_caso_validado() {
    let (v, _) = avaliar(&padrao(27.5 + 25.0, 0.49)).unwrap();
    assert!(perto(v, 22.466_074_4, TOL_OURO), "{v}");
    assert!(perto(kmh(v), 80.877_87, TOL_OURO), "{}", kmh(v));
    assert_eq!(formato::arredondar(kmh(v), 0), "81", "a fonte dá 81 km/h");
    assert!((73.0..=89.0).contains(&kmh(v)));
}

/// G3 e G4. Gurgel 2015, Eq. (11), aclive: `V = √(2g·d(μ cos θ + sin θ))`; Eq. (15), declive:
/// `V = √(2g·d(μ cos θ − sin θ) + V_d²)`. Com θ com sinal (aclive positivo) as duas são a expressão do modelo.
#[test]
fn g3_g4_gurgel_aclive_e_declive() {
    let (mu, d, t) = (0.7_f64, 30.0_f64, 5.0_f64.to_radians());
    let mut x = padrao(d, mu);
    x[X_THETA] = graus(5.0);
    let aclive = avaliar(&x).unwrap().0;
    x[X_THETA] = graus(-5.0);
    let declive = avaliar(&x).unwrap().0;
    assert!(perto(kmh(aclive), 77.358_30, TOL_OURO), "{}", kmh(aclive));
    assert!(perto(kmh(declive), 68.224_73, TOL_OURO), "{}", kmh(declive));
    // as duas equações da fonte, como escritas (ângulo positivo nas duas), com o `std`
    assert!(perto(aclive, (2.0 * G * d * (mu * t.cos() + t.sin())).sqrt(), 1e-14));
    assert!(perto(declive, (2.0 * G * d * (mu * t.cos() - t.sin())).sqrt(), 1e-14));
    // a rampa pesa: no plano o mesmo caso dá um valor entre os dois
    let plano = avaliar(&padrao(d, mu)).unwrap().0;
    assert!(declive < plano && plano < aclive);
}

/// G5. Propriedade da raiz: 10 % a mais em μ dão √1,1 na velocidade (4,88 %), em qualquer marca no plano.
#[test]
fn g5_dez_por_cento_em_mu() {
    for (d, mu) in [(63.0, 0.8), (52.5, 0.49), (1.0, 0.3), (80.0, 1.0), (12.3, 0.55)] {
        let v = avaliar(&padrao(d, mu)).unwrap().0;
        let v_mais = avaliar(&padrao(d, 1.1 * mu)).unwrap().0;
        assert!(perto(v_mais / v, 1.1_f64.sqrt(), 1e-15), "{d} {mu}: {}", v_mais / v);
        assert_eq!(formato::arredondar((v_mais / v - 1.0) * 100.0, 2), "4,88");
    }
}

/// G6. Gurgel 2015, Eq. (16): `V = √(2g(μ₁d₁ + μ₂d₂ + μ₃d₃) + V_d²)`. Dois trechos pelo modelo de trecho único:
/// a saída do trecho 2 (f₂ = 0,5; d₂ = 25) é o `v_f` do trecho 1 (f₁ = 0,75; d₁ = 27,5). Caso central.
#[test]
fn g6_dois_trechos_pelo_v_f() {
    let (f1, d1, f2, d2) = (0.75, 27.5, 0.5, 25.0);
    let v2 = avaliar(&padrao(d2, f2)).unwrap().0;
    let mut x = padrao(d1, f1);
    x[X_VF] = v2;
    let v1 = avaliar(&x).unwrap().0;
    let fechada = (2.0 * G * (f1 * d1 + f2 * d2)).sqrt();
    assert!(perto(v1, fechada, 1e-12), "{v1} × {fechada}");
    // o número do contrato tem onze algarismos
    assert!(perto(v1, 25.493_381_494, 1e-10), "{v1}");
}

/// G7. η multiplica só o atrito: μ = 0,8 com η = 0,7 dá f = 0,56 (identidade aritmética; o exemplo do NDAA 2003
/// não foi conferido na fonte). Na rampa a gravidade age inteira. η = 1 (o padrão) é neutro bit a bit.
#[test]
fn g7_eta_multiplica_so_o_atrito() {
    let mut x = padrao(40.0, 0.8);
    x[X_ETA] = grandeza::para_si(Unidade::Pct, 70.0);
    let f = avaliar(&x).unwrap().1;
    assert!((f - 0.56).abs() <= 2.0 * f64::EPSILON, "{f}");
    assert_eq!(formato::memoria(f), "0,56");
    // na rampa: f − sen θ = η·(μ·cos θ)
    let t = graus(5.0);
    x[X_THETA] = t;
    let com_eta = avaliar(&x).unwrap().1;
    x[X_ETA] = 1.0;
    let sem_eta = avaliar(&x).unwrap().1;
    assert!(perto(com_eta - t.sin(), 0.7 * (sem_eta - t.sin()), 1e-14));
    // η = 1 não muda um bit: a conta sem o fator, com o `std` (no plano, cos 0 = 1 e sen 0 = 0 são exatos)
    let (v, f) = avaliar(&padrao(63.0, 0.8)).unwrap();
    assert_eq!((v.to_bits(), f.to_bits()), ((2.0 * G * 63.0 * 0.8_f64).sqrt().to_bits(), 0.8_f64.to_bits()));
}

// ---------------------------------------------------------------------------
// Domínio, pureza e bits

/// `f ≤ 0` → `arrasto_nao_positivo`: o atrito não segura o veículo no declive e a marca não acaba.
#[test]
fn arrasto_nao_positivo_e_falha() {
    // μ = 0,1 em declive de 10°: f = 0,1·cos 10° − sen 10° = −0,0752
    let mut x = padrao(30.0, 0.1);
    x[X_THETA] = graus(-10.0);
    assert!(por_fora(&x).1 < -0.07);
    assert_eq!(avaliar(&x), Err(Falha(falha::ARRASTO_NAO_POSITIVO)));
    assert_eq!(modelo().memoria(&forma(), &x, &[1, 3]).unwrap_err(), Falha(falha::ARRASTO_NAO_POSITIVO));
    // f = 0 exato também é falha
    assert_eq!(avaliar(&padrao(30.0, 0.0)), Err(Falha(falha::ARRASTO_NAO_POSITIVO)));
    // pouco acima de zero passa: μ = 0,2 no mesmo declive, f = 0,0233
    x[X_MU] = 0.2;
    let (v, f) = avaliar(&x).unwrap();
    assert!(perto(f, 0.2 * 10.0_f64.to_radians().cos() - 10.0_f64.to_radians().sin(), 1e-13) && f > 0.02 && v > 0.0);
    // saída não finita quem conta é o motor (`nao_finito`, D-M); a memória não imprime "—"
    let mut x = padrao(f64::INFINITY, 0.8);
    assert_eq!(avaliar(&x).map(|(v, _)| v), Ok(f64::INFINITY));
    assert_eq!(modelo().memoria(&forma(), &x, &[1, 3]).unwrap_err(), Falha(falha::NAO_FINITO));
    x[X_D] = f64::NAN;
    assert!(avaliar(&x).unwrap().0.is_nan());
    assert_eq!(modelo().memoria(&forma(), &x, &[1, 3]).unwrap_err(), Falha(falha::NAO_FINITO));
}

/// Caso dos bits de ouro: todas as entradas fora do padrão, com rampa (cos, sen e atan da fachada), eficiência
/// em % e `v_f` em km/h, pelas conversões do motor.
fn caso_de_ouro() -> [f64; 6] {
    let mut x = padrao(27.5, 0.75);
    x[X_ETA] = grandeza::para_si(Unidade::Pct, 87.5);
    x[X_THETA] = grandeza::para_si(Unidade::RampaPct, -2.0);
    x[X_VF] = grandeza::para_si(Unidade::KmH, 56.4);
    x[X_G] = 9.806_65;
    x
}

/// `avaliar` é pura: os mesmos `x` dão os mesmos bits, com outra conta no meio. Bits gravados em 25/11/2026
/// (Linux x86-64, `libm` 0.2.16): v = 24,259 993 593 850 833 m/s e f = 0,636 122 788 162 279 5, conferidos por fora
/// (`N2-referencia.py`: v é o valor exato arredondado ao f64 mais próximo; f fica a 1 ulp). Falta rodar no Windows
/// (fecho, L8).
#[test]
fn avaliar_pura_com_bits_de_ouro() {
    let x = caso_de_ouro();
    let a = avaliar(&x).unwrap();
    let _ = avaliar(&padrao(63.0, 0.8)).unwrap();
    let b = avaliar(&x).unwrap();
    assert_eq!((a.0.to_bits(), a.1.to_bits()), (b.0.to_bits(), b.1.to_bits()));
    assert_eq!((a.0.to_bits(), a.1.to_bits()), (OURO_V, OURO_F), "v = {:#018x} ({:e}), f = {:#018x} ({:e})", a.0.to_bits(), a.0, a.1.to_bits(), a.1);
}

const OURO_V: u64 = 0x4038_428e_f0ae_c243;
const OURO_F: u64 = 0x3fe4_5b1e_2d6c_b6e6;

/// Grade com rampa, eficiência e `v_f`: 2700 casos, entradas em SI.
fn grade_de_avaliar() -> Vec<[f64; 6]> {
    let mut casos = Vec::new();
    for d in [1.0, 4.99, 27.5, 63.0, 80.0, 250.0] {
        for mu in [0.3, 0.49, 0.75, 1.0, 1.4] {
            for eta in [1.0, 0.875, 0.5] {
                for rampa in [0.0, -8.0, -2.0, 3.0, 20.0] {
                    for vf in [0.0, 20.0, 56.4] {
                        for g in [G, 9.806_65] {
                            let mut x = padrao(d, mu);
                            (x[X_ETA], x[X_THETA], x[X_VF], x[X_G]) =
                                (eta, grandeza::para_si(Unidade::RampaPct, rampa), grandeza::para_si(Unidade::KmH, vf), g);
                            casos.push(x);
                        }
                    }
                }
            }
        }
    }
    assert_eq!(casos.len(), 2700);
    casos
}

/// Numa grade com rampa, eficiência e `v_f`, `avaliar` dá a equação escrita com o `std` (as duas bibliotecas de
/// seno e cosseno diferem no último bit: 10⁻¹⁴ relativo).
#[test]
fn avaliar_e_a_equacao_escrita_por_fora() {
    for x in grade_de_avaliar() {
        let ((v, f), (v0, f0)) = (avaliar(&x).unwrap(), por_fora(&x));
        assert!(perto(v, v0, 1e-14) && perto(f, f0, 1e-14), "{x:?}: {v} × {v0}; {f} × {f0}");
    }
}

/// (e): "Ordem das operações como escrita (da esquerda para a direita)". O Refazer compara os números bit a bit e
/// o resultado tem de ser o mesmo nos dois sistemas: outra associação dos mesmos fatores (`μ·(η·cos θ)`,
/// `2·g·(d·f)`) muda o último bit em parte dos casos, e tolerância nenhuma enxerga (o caso de ouro acima também
/// não: as duas trocas passavam em todos os testes). Aqui a conta é reescrita pela fachada na ordem do contrato e
/// cobrada bit a bit na grade; o caso de ouro da ordem distingue as três associações. Os bits dele foram previstos
/// pela revisão antes de rodar o Rust (`adendos/f0/N2-revisao-conferencia/ordem.py`: a sequência em f64 com seno e
/// cosseno corretamente arredondados).
#[test]
fn avaliar_na_ordem_escrita() {
    use super::mat::{cos, raiz, sen};
    let partes = |x: &[f64; 6]| (x[X_D], x[X_MU], x[X_ETA], x[X_THETA], x[X_VF], x[X_G]);
    let (mut outra_f, mut outra_v) = (0_u32, 0_u32);
    for x in grade_de_avaliar() {
        let (d, mu, eta, t, vf, g) = partes(&x);
        let (v, f) = avaliar(&x).unwrap();
        let f0 = mu * eta * cos(t) + sen(t);
        let v0 = raiz(vf * vf + 2.0 * g * d * f0);
        assert_eq!((v.to_bits(), f.to_bits()), (v0.to_bits(), f0.to_bits()), "{x:?}");
        outra_f += u32::from((mu * (eta * cos(t)) + sen(t)).to_bits() != f.to_bits());
        outra_v += u32::from(raiz(vf * vf + 2.0 * g * (d * f)).to_bits() != v.to_bits());
    }
    // a grade enxerga a troca (medido em 25/11/2026: f muda em 72 e v em 343 dos 2700 casos)
    assert!(outra_f >= 50 && outra_v >= 200, "f muda em {outra_f}, v em {outra_v}");

    let mut x = padrao(12.3, 0.55);
    x[X_ETA] = grandeza::para_si(Unidade::Pct, 87.5);
    x[X_THETA] = grandeza::para_si(Unidade::RampaPct, -2.0);
    x[X_VF] = grandeza::para_si(Unidade::KmH, 35.0);
    let (d, mu, eta, t, vf, g) = partes(&x);
    let (v, f) = avaliar(&x).unwrap();
    assert_eq!((v.to_bits(), f.to_bits()), (ORDEM_V, ORDEM_F), "v = {:#018x} ({v:e}), f = {:#018x} ({f:e})", v.to_bits(), f.to_bits());
    assert_ne!((mu * (eta * cos(t)) + sen(t)).to_bits(), ORDEM_F);
    assert_ne!((mu * cos(t) * eta + sen(t)).to_bits(), ORDEM_F);
    assert_ne!(raiz(vf * vf + 2.0 * g * (d * f)).to_bits(), ORDEM_V);
}

/// v = 14,346 113 299 121 933 m/s e f = 0,461 157 777 665 778 26 (d = 12,3 m; μ = 0,55; η = 87,5 %; rampa −2 %;
/// v_f = 35 km/h; g = 9,81).
const ORDEM_V: u64 = 0x402c_b135_c328_e0f5;
const ORDEM_F: u64 = 0x3fdd_839b_e957_b734;

// ---------------------------------------------------------------------------
// Memória de cálculo, (e) e D-R

fn campos(p: &PassoMemoria) -> [&str; 6] {
    [&p.simbolo, &p.descricao, &p.expressao, &p.substituido, &p.resultado, &p.typst]
}

/// Memória do G1 com os textos de (e), caractere a caractere.
#[test]
fn memoria_do_g1_com_os_textos_do_contrato() {
    let passos = memoria(&padrao(63.0, 0.8), 1);
    let esperado: [[&str; 6]; 3] = [
        [
            "f",
            "Fator de arrasto efetivo",
            "f = μ·η·cos θ + sen θ",
            "f = 0,8 × 1 × cos(0°) + sen(0°)",
            "0,8",
            r#"f = mu eta cos theta + op("sen") theta = "0,8" times "1" times cos("0°") + op("sen")("0°") = "0,8""#,
        ],
        [
            "v",
            "Velocidade no início da marca",
            "v = √(v_f² + 2·g·d·f)",
            "v = √(0² + 2 × 9,81 × 63 × 0,8)",
            "31,446 m/s",
            r#"v = sqrt(v_f^2 + 2 g d f) = sqrt("0"^2 + 2 times "9,81" times "63" times "0,8") = "31,446 m/s""#,
        ],
        [
            "v",
            "Velocidade no início da marca",
            "v [km/h] = 3,6·v [m/s]",
            "v = 3,6 × 31,446",
            "113,2 km/h",
            r#"v = "3,6" times "31,446" = "113,2 km/h""#,
        ],
    ];
    assert_eq!(passos.iter().map(campos).collect::<Vec<_>>(), esperado);
    // símbolo e descrição são os da saída na descrição do modelo
    let d = modelo().descricao();
    for (p, j) in passos.iter().zip([Y_F, Y_V, Y_V]) {
        assert_eq!((&p.simbolo, &p.descricao), (&d.saidas[j].simbolo, &d.saidas[j].rotulo));
    }
}

/// O que sobra da linha em matemática Typst fora das aspas.
fn fora_das_aspas(typst: &str) -> String {
    assert_eq!(typst.matches('"').count() % 2, 0, "aspas sem par: {typst}");
    typst.split('"').step_by(2).collect()
}

/// Os números impressos num texto da memória, na ordem ("−1,14576", "0", "3,6"…).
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

/// Em matemática Typst todo número e toda unidade vão entre aspas (texto: a vírgula não vira pontuação). Fora
/// das aspas só sobra o 2 da fórmula; e cada número do `substituido` e o `resultado` estão na linha, entre aspas.
#[test]
fn typst_com_os_numeros_entre_aspas() {
    let mut casos = vec![padrao(63.0, 0.8), caso_de_ouro(), padrao(10.0, 0.5)];
    casos[2][X_ETA] = 0.875;
    for x in &casos {
        for p in memoria(x, 2) {
            let fora = fora_das_aspas(&p.typst);
            assert!(!fora.contains([',', '°', MENOS, '/', '-']), "{}", p.typst);
            assert!(fora.chars().filter(char::is_ascii_digit).all(|c| c == '2'), "{}", p.typst);
            assert_eq!(fora.matches('(').count(), fora.matches(')').count(), "{}", p.typst);
            for n in numeros(&p.substituido) {
                assert!(n == "2" || p.typst.contains(&format!("\"{n}\"")) || p.typst.contains(&format!("\"{n}°\"")), "{n} em {}", p.typst);
            }
            assert!(p.typst.ends_with(&format!("= \"{}\"", p.resultado)), "{}", p.typst);
            assert!(p.typst.starts_with(&format!("{} = ", p.simbolo)), "{}", p.typst);
        }
    }
}

/// Ângulo negativo com U+2212 (nunca o hífen), em graus, sem parêntese a mais dentro do `cos(…)`. O caso é o do
/// G6 com rampa de −2 % no trecho 1 (os números da fixture de forma `calculo-forma.json`).
#[test]
fn memoria_com_angulo_negativo() {
    let mut x = padrao(27.5, 0.75);
    x[X_THETA] = grandeza::para_si(Unidade::RampaPct, -2.0);
    x[X_VF] = avaliar(&padrao(25.0, 0.5)).unwrap().0;
    let passos = memoria(&x, 1);
    assert_eq!(passos[0].substituido, "f = 0,75 × 1 × cos(−1,14576°) + sen(−1,14576°)");
    assert_eq!(passos[0].resultado, "0,729854");
    assert_eq!(
        passos[0].typst,
        r#"f = mu eta cos theta + op("sen") theta = "0,75" times "1" times cos("−1,14576°") + op("sen")("−1,14576°") = "0,729854""#
    );
    assert_eq!(passos[1].substituido, "v = √(15,6605² + 2 × 9,81 × 27,5 × 0,729854)");
    assert_eq!(passos[1].resultado, "25,2793 m/s");
    assert_eq!(passos[2].substituido, "v = 3,6 × 25,2793");
    assert_eq!(passos[2].resultado, "91,0 km/h");
    for p in &passos {
        assert!(campos(p).iter().all(|t| !t.contains('-')), "hífen no lugar do sinal de menos: {p:?}");
    }
    assert!(passos[0].substituido.contains(MENOS) && passos[0].typst.contains(MENOS));
    // ângulo informado em graus sai como foi digitado
    x[X_THETA] = graus(-5.0);
    assert!(memoria(&x, 1)[0].substituido.ends_with("cos(−5°) + sen(−5°)"));
    // fora do domínio a função continua escrevendo a conta certa: fator e base de potência negativos entre parênteses
    (x[X_THETA], x[X_ETA], x[X_VF], x[X_MU]) = (graus(30.0), -0.5, -2.0, -0.8);
    let fora = memoria(&x, 1);
    assert_eq!(fora[0].substituido, "f = −0,8 × (−0,5) × cos(30°) + sen(30°)");
    assert!(fora[0].typst.contains(r#"= "−0,8" times ("−0,5") times cos("30°")"#), "{}", fora[0].typst);
    assert!(fora[1].substituido.starts_with("v = √((−2)² + 2 × 9,81 × 27,5 × 0,84641"), "{}", fora[1].substituido);
    assert!(fora[1].typst.contains(r#"sqrt(("−2")^2 + 2 times "9,81""#), "{}", fora[1].typst);
    (x[X_G], x[X_D]) = (-G, -27.5);
    let fora = memoria(&x, 1);
    assert!(fora[1].substituido.starts_with("v = √((−2)² + 2 × (−9,81) × (−27,5) × 0,84641"), "{}", fora[1].substituido);
    assert!(fora[1].typst.contains(r#"sqrt(("−2")^2 + 2 times ("−9,81") times ("−27,5") times "0,84641")"#), "{}", fora[1].typst);
}

/// O último passo sai com as casas pedidas (as do destaque); os outros não dependem delas.
#[test]
fn ultimo_passo_com_as_casas_do_destaque() {
    let x = padrao(63.0, 0.8);
    let com = |casas: i32| memoria(&x, casas);
    for (casas, texto) in [(0, "113 km/h"), (1, "113,2 km/h"), (2, "113,21 km/h"), (3, "113,205 km/h"), (-1, "110 km/h")] {
        let p = com(casas);
        assert_eq!(p[2].resultado, texto);
        assert_eq!(p[2].typst, format!(r#"v = "3,6" times "31,446" = "{texto}""#));
        assert_eq!(p[..2], com(1)[..2]);
        // o número do destaque: o valor inteiro arredondado, não o refeito com seis algarismos
        assert_eq!(texto, formato::com_unidade(&formato::arredondar(kmh(avaliar(&x).unwrap().0), casas), Unidade::KmH));
    }
}

/// O que a calculadora dá em cada passo, refeito só com os números impressos, e o que a memória imprimiu.
pub(super) struct Refeito {
    pub(super) f: (f64, f64),
    pub(super) v: (f64, f64),
    pub(super) kmh: (f64, f64),
}

/// Refaz os três passos a partir do texto `substituido` (confere a forma do texto e que o resultado de um passo
/// é o número substituído no seguinte).
pub(super) fn refazer(passos: &[PassoMemoria]) -> Refeito {
    let [p1, p2, p3] = passos else { panic!("{} passos", passos.len()) };
    let [mu, eta, t1, t2] = numeros(&p1.substituido)[..] else { panic!("{}", p1.substituido) };
    assert_eq!(p1.substituido, format!("f = {mu} × {eta} × cos({t1}°) + sen({t2}°)"));
    assert_eq!(t1, t2);
    let [vf, dois, g, d, f] = numeros(&p2.substituido)[..] else { panic!("{}", p2.substituido) };
    assert_eq!(p2.substituido, format!("v = √({vf}² + {dois} × {g} × {d} × {f})"));
    assert_eq!((dois, f), ("2", p1.resultado.as_str()), "o f do passo 1 entra no passo 2 com o mesmo texto");
    let v_ms = p2.resultado.strip_suffix(" m/s").unwrap_or_else(|| panic!("{}", p2.resultado));
    let [fator, v] = numeros(&p3.substituido)[..] else { panic!("{}", p3.substituido) };
    assert_eq!(p3.substituido, format!("v = {fator} × {v}"));
    assert_eq!((fator, v), ("3,6", v_ms), "o v do passo 2 entra no passo 3 com o mesmo texto");
    let v_kmh = p3.resultado.strip_suffix(" km/h").unwrap_or_else(|| panic!("{}", p3.resultado));
    let t = le(t1).to_radians();
    Refeito {
        f: (le(mu) * le(eta) * t.cos() + t.sin(), le(&p1.resultado)),
        v: ((le(vf).powi(2) + 2.0 * le(g) * le(d) * le(f)).sqrt(), le(v_ms)),
        kmh: (le(fator) * le(v), le(v_kmh)),
    }
}

/// Diferença entre dois números da memória, em unidades da sexta casa significativa.
pub(super) fn unidades_da_sexta_casa(refeito: &str, impresso: &str) -> u32 {
    let (a, b) = (le(refeito), le(impresso));
    let unidade = 10_f64.powi(a.abs().min(b.abs()).log10().floor() as i32 - 5);
    ((a - b).abs() / unidade).round() as u32
}

/// O caso que a memória de 2 e 3 casas errava (M20): d = 10 m, μ = 0,5 e η = 87,5 %.
#[test]
fn memoria_de_10_m_com_eficiencia_fecha() {
    let mut x = padrao(10.0, 0.5);
    x[X_ETA] = grandeza::para_si(Unidade::Pct, 87.5);
    let passos = memoria(&x, 1);
    assert_eq!(passos[0].substituido, "f = 0,5 × 0,875 × cos(0°) + sen(0°)");
    assert_eq!(passos[0].resultado, "0,4375");
    assert_eq!(passos[1].substituido, "v = √(0² + 2 × 9,81 × 10 × 0,4375)");
    assert_eq!(passos[1].resultado, "9,26485 m/s");
    assert_eq!(passos[2].substituido, "v = 3,6 × 9,26485");
    assert_eq!(passos[2].resultado, "33,4 km/h");
    let r = refazer(&passos);
    assert_eq!(formato::memoria(r.f.0), "0,4375");
    assert_eq!(formato::memoria(r.v.0), "9,26485");
    assert_eq!(formato::arredondar(r.kmh.0, 1), "33,4");
    // sem a eficiência (o exemplo de M20: a memória mostrava 3,6 × 9,90 = 35,7)
    let passos = memoria(&padrao(10.0, 0.5), 1);
    assert_eq!((passos[2].substituido.as_str(), passos[2].resultado.as_str()), ("v = 3,6 × 9,90454", "35,7 km/h"));
    assert_eq!(formato::arredondar(refazer(&passos).kmh.0, 1), "35,7");
}

/// Propriedade da memória (D-R): refeito na calculadora com os números impressos, cada passo dá o resultado
/// impresso. Grade: d de 1 a 80 m, μ de 0,3 a 1, com e sem perda de eficiência, com e sem rampa, com e sem `v_f`,
/// e 0, 1 e 2 casas no último passo.
// CONTRATO: D-R diz "cada linha reproduz o resultado impresso (a ±1 na última casa do último passo)", medido numa
// grade sem rampa nem `v_f`. Isso vale quando os números que entram no passo são os digitados. Com rampa ou
// `v_f`, o passo recebe um número já arredondado a seis algarismos (θ em graus, f, `v_f` em m/s) e o refeito
// difere do impresso na sexta casa em 1 de cada 8 casos (medido abaixo). O teste cobra: igualdade onde as
// entradas do passo são as digitadas; no resto, 10⁻⁵ relativo, que vale NESTA grade (f ≥ 0,18: seis algarismos
// dão a cada número impresso um erro de até 5·10⁻⁶ e nada o amplia; com declive que quase anula o atrito a
// subtração amplia o erro do ângulo: `memoria_com_declive_que_quase_anula_o_atrito`); e o último passo a ±1 na
// última casa, sempre.
#[test]
fn memoria_fecha_na_calculadora() {
    let base = padrao(1.0, 1.0);
    let (mut casos, mut f_difere, mut v_difere, mut kmh_difere) = (0_u32, 0_u32, 0_u32, [0_u32; 3]);
    let (mut f_pior, mut v_pior, mut f_unidades, mut v_unidades) = (0.0_f64, 0.0_f64, 0_u32, 0_u32);
    for d in 1..=80 {
        for m in (30..=100).step_by(2) {
            for eta in [100.0, 87.5] {
                for rampa in [0.0, -8.0, 3.0, 20.0] {
                    for vf in [0.0, 20.0, 56.4] {
                        let mut x = base;
                        (x[X_D], x[X_MU]) = (f64::from(d), f64::from(m) / 100.0);
                        x[X_ETA] = grandeza::para_si(Unidade::Pct, eta);
                        x[X_THETA] = grandeza::para_si(Unidade::RampaPct, rampa);
                        x[X_VF] = grandeza::para_si(Unidade::KmH, vf);
                        let (v, f) = avaliar(&x).unwrap();
                        let onde = format!("d = {d}, μ = {m} %, η = {eta} %, rampa {rampa} %, v_f = {vf} km/h");
                        let passos = memoria(&x, 1);
                        // o impresso é o valor inteiro, com seis algarismos
                        assert_eq!(passos[0].resultado, formato::memoria(f), "{onde}");
                        assert_eq!(passos[1].resultado, formato::com_unidade(&formato::memoria(v), Unidade::MS), "{onde}");
                        let r = refazer(&passos);
                        casos += 1;

                        // passo 1: sem rampa, μ e η são os digitados e a conta fecha exata
                        let igual = formato::memoria(r.f.0) == passos[0].resultado;
                        assert!(igual || rampa != 0.0, "{onde}: f refeito {} × impresso {}", r.f.0, passos[0].resultado);
                        assert!(perto(r.f.0, r.f.1, 1e-5), "{onde}: f refeito {} × impresso {}", r.f.0, r.f.1);
                        f_difere += u32::from(!igual);
                        f_pior = f_pior.max((r.f.0 - r.f.1).abs() / r.f.1);
                        f_unidades = f_unidades.max(unidades_da_sexta_casa(&formato::memoria(r.f.0), &passos[0].resultado));

                        // passo 2: sem rampa nem v_f, o f impresso é exato (μ·η com até cinco algarismos)
                        let igual = formato::memoria(r.v.0) == formato::memoria(v);
                        assert!(igual || rampa != 0.0 || vf != 0.0, "{onde}: v refeito {} × impresso {}", r.v.0, passos[1].resultado);
                        assert!(perto(r.v.0, r.v.1, 1e-5), "{onde}: v refeito {} × impresso {}", r.v.0, r.v.1);
                        v_difere += u32::from(!igual);
                        v_pior = v_pior.max((r.v.0 - r.v.1).abs() / r.v.1);
                        v_unidades = v_unidades.max(unidades_da_sexta_casa(&formato::memoria(r.v.0), &formato::memoria(v)));

                        // passo 3: a ±1 na última casa, com 0, 1 e 2 casas
                        for (k, casas) in [0, 1, 2].into_iter().enumerate() {
                            let ultimo = memoria(&x, casas).pop().unwrap();
                            let impresso = formato::arredondar(kmh(v), casas);
                            assert_eq!(ultimo.resultado, formato::com_unidade(&impresso, Unidade::KmH), "{onde}");
                            let refeito = formato::arredondar(r.kmh.0, casas);
                            if refeito != impresso {
                                kmh_difere[k] += 1;
                                let passo = [1.0, 0.1, 0.01][k];
                                assert!((le(&refeito) - le(&impresso)).abs() < 1.5 * passo, "{onde}: {refeito} × {impresso}");
                            }
                        }
                    }
                }
            }
        }
    }
    assert_eq!(casos, 69_120);
    let medido = format!(
        "{casos} casos; f difere em {f_difere} (até {f_unidades} na sexta casa; {f_pior:.2e}); \
         v em m/s difere em {v_difere} (até {v_unidades} na sexta casa; {v_pior:.2e}); km/h difere em {kmh_difere:?}"
    );
    println!("memoria_fecha_na_calculadora: {medido}");
    let [k0, k1, k2] = kmh_difere;
    despejar("n2-grade.txt", &[format!("{casos}\t{f_difere}\t{v_difere}\t{k0}\t{k1}\t{k2}\t{f_unidades}\t{v_unidades}")]);
    // medido em 25/11/2026: f difere em 7200 casos (10 %), por uma unidade da sexta casa (4,8·10⁻⁶); v em m/s em
    // 8851 (13 %), por uma ou duas (6,9·10⁻⁶); o último passo muda a última casa em 2, 57 e 614 casos (0, 1 e 2
    // casas), sempre por uma unidade. Os tetos dão folga ao último bit do seno e do cosseno da plataforma que
    // refaz a conta.
    assert!(f_difere <= 7300 && v_difere <= 8950 && f_unidades <= 1 && v_unidades <= 2, "{medido}");
    assert!(kmh_difere.iter().zip([4, 62, 640]).all(|(n, teto)| *n <= teto), "{medido}");
}

/// Fora da grade a sexta casa não é teto: com declive que quase anula o atrito (f pequeno), o passo 1 refeito
/// com o ângulo impresso difere do impresso em várias unidades da sexta casa, porque a subtração amplia o
/// arredondamento do ângulo (μ = 0,34 em declive de 26,6 %: f = 0,0715132, refeito 0,0715142). Os passos seguintes
/// partem do f impresso e fecham, e o número do destaque continua a ±1 na última casa. Medido pela revisão em
/// 400 000 casos sorteados no domínio (`adendos/f0/N2-revisao-conferencia/confere.py`): com f ≥ 0,2, até 2
/// unidades em f e 3 em v; com f entre 0,05 e 0,2, até 10 em f; o último passo sempre a ±1.
#[test]
fn memoria_com_declive_que_quase_anula_o_atrito() {
    for vf in [0.0, 30.0] {
        let mut x = padrao(40.0, 0.34);
        x[X_THETA] = grandeza::para_si(Unidade::RampaPct, -26.6);
        x[X_VF] = grandeza::para_si(Unidade::KmH, vf);
        let (v, f) = avaliar(&x).unwrap();
        let passos = memoria(&x, 1);
        assert_eq!(passos[0].substituido, "f = 0,34 × 1 × cos(−14,8957°) + sen(−14,8957°)");
        // o impresso é o valor inteiro, não o refeito
        assert_eq!((passos[0].resultado.as_str(), formato::memoria(f).as_str()), ("0,0715132", "0,0715132"));
        // dez unidades da sexta casa (1,3·10⁻⁵): é o que D-R dá com o ângulo em seis algarismos
        let r = refazer(&passos);
        assert_eq!(formato::memoria(r.f.0), "0,0715142");
        assert_eq!(unidades_da_sexta_casa(&formato::memoria(r.f.0), &passos[0].resultado), 10);
        assert!(!perto(r.f.0, r.f.1, 1e-5) && perto(r.f.0, r.f.1, 2e-5), "f refeito {} × impresso {}", r.f.0, r.f.1);
        // daqui em diante a conta parte do f impresso e fecha
        assert_eq!(formato::memoria(r.v.0), formato::memoria(v), "v_f = {vf} km/h");
        for casas in [0, 1, 2] {
            assert_eq!(formato::arredondar(r.kmh.0, casas), formato::arredondar(kmh(v), casas), "v_f = {vf} km/h, {casas} casas");
        }
    }
}

/// Casos avulsos para a conferência por fora: `avaliar` e a memória inteira (0, 1 e 2 casas). O script refaz os
/// números em aritmética decimal e os textos por outra implementação.
#[test]
fn casos_para_a_conferencia_por_fora() {
    let mut casos: Vec<(&str, [f64; 6])> = vec![
        ("g1", padrao(63.0, 0.8)),
        ("g2", padrao(52.5, 0.49)),
        ("g3", padrao(30.0, 0.7)),
        ("g4", padrao(30.0, 0.7)),
        ("g6_trecho_2", padrao(25.0, 0.5)),
        ("g6_trecho_1", padrao(27.5, 0.75)),
        ("g7", padrao(40.0, 0.8)),
        ("ouro", caso_de_ouro()),
        ("m20", padrao(10.0, 0.5)),
        ("marca_curta", padrao(4.99, 0.3)),
        ("aclive_forte", padrao(80.0, 1.0)),
        ("croqui", padrao(27.935_425_362_319_21, 0.729_850_4)),
    ];
    casos[2].1[X_THETA] = graus(5.0);
    casos[3].1[X_THETA] = graus(-5.0);
    casos[5].1[X_VF] = avaliar(&casos[4].1).unwrap().0;
    casos[6].1[X_ETA] = grandeza::para_si(Unidade::Pct, 70.0);
    casos[8].1[X_ETA] = grandeza::para_si(Unidade::Pct, 87.5);
    casos[10].1[X_THETA] = grandeza::para_si(Unidade::RampaPct, 20.0);
    casos[10].1[X_VF] = grandeza::para_si(Unidade::KmH, 99.9);
    casos[11].1[X_THETA] = grandeza::para_si(Unidade::RampaPct, -8.0);
    let hex = |v: f64| format!("{:016x}", v.to_bits());
    let mut linhas = Vec::new();
    for (nome, x) in &casos {
        let (v, f) = avaliar(x).unwrap();
        linhas.push(format!("caso\t{nome}\t{}\t{}\t{}", (*x).map(hex).join(" "), hex(v), hex(f)));
        for casas in [0, 1, 2] {
            let passos = memoria(x, casas);
            // a memória mostra a conta de `avaliar`
            assert_eq!(passos[0].resultado, formato::memoria(f), "{nome}");
            assert_eq!(passos[1].resultado, format!("{} m/s", formato::memoria(v)), "{nome}");
            assert_eq!(passos[2].resultado, format!("{} km/h", formato::arredondar(kmh(v), casas)), "{nome}");
            let r = refazer(&passos);
            assert!(perto(r.f.0, r.f.1, 1e-5) && perto(r.v.0, r.v.1, 1e-5), "{nome}");
            for (i, p) in passos.iter().enumerate() {
                linhas.push(format!("passo\t{nome}\t{casas}\t{i}\t{}", campos(p).join("\t")));
            }
        }
    }
    despejar("n2-casos.txt", &linhas);
}

// ---------------------------------------------------------------------------
// Avisos do modelo, (c) e (e)

/// Avisos do modelo com a distância `d` no centro, `v_f` e η no padrão ou fora dele.
fn avisos_com(d: f64, vf_no_padrao: bool, eta_no_padrao: bool) -> Vec<Aviso> {
    let centrais = padrao(d, 0.8);
    let mut no_padrao = [false, false, true, true, true, true];
    (no_padrao[X_VF], no_padrao[X_ETA]) = (vf_no_padrao, eta_no_padrao);
    modelo().avisos(&forma(), &ContextoAvisos { centrais: &centrais, sem_incerteza: &[false; 6], no_padrao: &no_padrao })
}

fn codigos(avisos: &[Aviso]) -> Vec<&str> {
    avisos.iter().map(|a| a.codigo.as_str()).collect()
}

#[test]
fn avisos_do_modelo() {
    use codigo::{ENERGIA_ANTES_DA_MARCA as ENERGIA, ETA_SEM_REFERENCIA as ETA, MARCA_CURTA, REPOUSO_NO_FIM_DA_MARCA as REPOUSO};
    // marca curta: abaixo de 5 m, não em 5 m
    assert_eq!(codigos(&avisos_com(4.99, true, true)), [MARCA_CURTA, ENERGIA, REPOUSO]);
    assert_eq!(codigos(&avisos_com(5.0, true, true)), [ENERGIA, REPOUSO]);
    assert_eq!(codigos(&avisos_com(5.0_f64.next_down(), true, true)), [MARCA_CURTA, ENERGIA, REPOUSO]);
    assert_eq!(codigos(&avisos_com(63.0, true, true)), [ENERGIA, REPOUSO]);
    // repouso no fim da marca: só com v_f no padrão; a energia antes da marca, sempre
    assert_eq!(codigos(&avisos_com(63.0, false, true)), [ENERGIA]);
    // η sem referência: só fora do padrão
    assert_eq!(codigos(&avisos_com(63.0, true, false)), [ENERGIA, REPOUSO, ETA]);
    assert_eq!(codigos(&avisos_com(63.0, false, false)), [ENERGIA, ETA]);

    // todos juntos: ordem do resultado (aviso antes de ressalva; no nível, a ordem do catálogo), textos do
    // catálogo, e a entrada citada só em `marca_curta` (d) e `eta_sem_referencia` (eta)
    let todos = avisos_com(4.99, true, false);
    assert_eq!(codigos(&todos), [MARCA_CURTA, ENERGIA, REPOUSO, ETA]);
    assert!(todos.windows(2).all(|p| avisos::ordem(&p[0].codigo) < avisos::ordem(&p[1].codigo)));
    assert_eq!(todos.iter().map(|a| a.nivel).collect::<Vec<_>>(), [Nivel::Aviso, Nivel::Ressalva, Nivel::Ressalva, Nivel::Ressalva]);
    let citadas: Vec<(Option<&str>, Option<u32>)> = todos.iter().map(|a| (a.chave.as_deref(), a.item)).collect();
    assert_eq!(citadas, [(Some("d"), Some(0)), (None, None), (None, None), (Some("eta"), Some(0))]);
    for a in &todos {
        assert_eq!((a.mensagem.as_str(), a.nivel), (avisos::mensagem(&a.codigo), avisos::nivel(&a.codigo)), "{}", a.codigo);
        assert_eq!((a.n, &a.origem), (None, &None), "{}", a.codigo);
    }
    assert_eq!(todos[0].mensagem, "Marca curta");

    // só o centro de d, v_f no padrão e η no padrão entram na regra: as outras entradas e a incerteza não mudam nada
    let centrais = padrao(4.99, 0.1);
    for sem_incerteza in [[true; 6], [false; 6]] {
        let ctx = ContextoAvisos { centrais: &centrais, sem_incerteza: &sem_incerteza, no_padrao: &[true, true, false, false, true, false] };
        assert_eq!(modelo().avisos(&forma(), &ctx), todos);
    }
}

// ---------------------------------------------------------------------------
// Fecho: G6 pelo motor, com incerteza

/// Trecho de frenagem como problema do motor: `d` fixo, μ uniforme, `v_f` dado; o resto no padrão do modelo.
fn trecho(semente: u64, d: f64, mu: (f64, f64), v_f: super::motor::Fonte) -> super::motor::Problema {
    use super::motor::{EntradaMotor, Fonte, Problema};
    let mut v_f = Some(v_f);
    let entradas = modelo()
        .descricao()
        .entradas
        .iter()
        .map(|e| {
            let (unidade, fonte) = match (e.chave.as_str(), &e.padrao) {
                ("d", _) => (Unidade::M, Fonte::Parametrica(Distribuicao::Fixo { valor: d })),
                ("mu", _) => (Unidade::Adim, Fonte::Parametrica(Distribuicao::Uniforme { min: mu.0, max: mu.1 })),
                // a encadeada entra em SI
                ("v_f", _) => (Unidade::MS, v_f.take().expect("v_f uma vez")),
                (_, Some(p)) => (p.unidade, Fonte::Parametrica(p.distribuicao.clone())),
                (chave, None) => panic!("{chave} sem padrão"),
            };
            EntradaMotor { chave: e.chave.clone(), item: 0, unidade, fonte, dominio: e.dominio }
        })
        .collect();
    Problema { modelo: modelo(), forma: forma(), entradas, semente }
}

/// G6 com incerteza (Gurgel 2015, Eq. (16)): o trecho 2 (depois do impacto; μ₂ uniforme de 0,45 a 0,55; 25 m) é
/// a origem do `v_f` do trecho 1 (μ₁ uniforme de 0,70 a 0,80; 27,5 m), com sementes diferentes.
#[test]
fn g6_pelo_motor_com_incerteza() {
    use super::montecarlo;
    use super::motor::{self, Fonte, Pedido};
    const N: u32 = N_PADRAO;
    let (d1, d2) = (27.5, 25.0);
    let parado = || Fonte::Parametrica(Distribuicao::Fixo { valor: 0.0 });
    let origem = || trecho(2, d2, (0.45, 0.55), parado());
    let destino = trecho(1, d1, (0.70, 0.80), Fonte::Encadeada { origem: Box::new(origem()), saida: Y_V });
    let b = motor::resolver(&Pedido { problema: &destino, n: N, condicoes: &[], principal: Y_V }).unwrap();
    assert_eq!((b.n, b.validas, b.falhas.len()), (N, N, 0));

    // caso central: a fórmula fechada da Eq. (16) e o número do contrato
    let fechada = |mu1: f64, mu2: f64| (2.0 * G * (mu1 * d1 + mu2 * d2)).sqrt();
    assert!(perto(b.saidas[Y_V].central, fechada(0.75, 0.5), 1e-12), "{}", b.saidas[Y_V].central);
    assert!(perto(b.saidas[Y_V].central, 25.493_381_494, 1e-10));
    assert_eq!(b.gum.central.to_bits(), b.saidas[Y_V].central.to_bits());

    // iteração a iteração: no plano e com η = 1, f = μ exato, e a saída `f` de cada trecho devolve o μ sorteado
    let (a1, a2) = (montecarlo::simular(&destino, N).unwrap(), montecarlo::simular(&origem(), N).unwrap());
    let (mu1, mu2, v) = (&a1.saidas[Y_F], &a2.saidas[Y_F], &a1.saidas[Y_V]);
    assert_eq!((mu1.len(), mu2.len(), v.len()), (N as usize, N as usize, N as usize));
    for i in 0..N as usize {
        assert!((0.70..=0.80).contains(&mu1[i]) && (0.45..=0.55).contains(&mu2[i]), "iteração {i}");
        // a conta do trecho 1 sobre a amostra do trecho 2, bit a bit; e a Eq. (16) com os dois μ da iteração
        let direto = (a2.saidas[Y_V][i] * a2.saidas[Y_V][i] + 2.0 * G * d1 * mu1[i]).sqrt();
        assert_eq!(v[i].to_bits(), direto.to_bits(), "iteração {i}");
        assert!(perto(v[i], fechada(mu1[i], mu2[i]), 1e-12), "iteração {i}");
    }
    // sementes diferentes: os μ dos dois trechos não andam juntos (|r| < 4/√N)
    let media = |xs: &[f64]| xs.iter().sum::<f64>() / xs.len() as f64;
    let (m1, m2) = (media(mu1), media(mu2));
    let soma = |f: &dyn Fn(usize) -> f64| (0..N as usize).map(f).sum::<f64>();
    let r = soma(&|i| (mu1[i] - m1) * (mu2[i] - m2)) / (soma(&|i| (mu1[i] - m1).powi(2)) * soma(&|i| (mu2[i] - m2).powi(2))).sqrt();
    assert!(r.abs() < 4.0 / f64::from(N).sqrt(), "r = {r}");

    // a distribuição inteira: S = μ₁d₁ + μ₂d₂ é a soma de duas uniformes (larguras l₁ = 2,75 e l₂ = 2,5) a partir
    // de 30,5. Acumulada de T = S − 30,5: t²/(2·l₁·l₂) até l₂; (t − l₂/2)/l₁ até l₁; 1 − (l₁ + l₂ − t)²/(2·l₁·l₂)
    // até l₁ + l₂. Os sete percentis saem da inversa (2,5 % fica em 30,5 + √0,34375). Erro-padrão de cada um com
    // N = 200 000: de 0,0012 a 0,0016 m/s; cobra seis.
    let (l1, l2, s_min) = (0.1 * d1, 0.1 * d2, 0.70 * d1 + 0.45 * d2);
    let quantil = |p: f64| {
        let t = if p <= l2 / (2.0 * l1) {
            (2.0 * l1 * l2 * p).sqrt()
        } else if p <= 1.0 - l2 / (2.0 * l1) {
            l1 * p + l2 / 2.0
        } else {
            l1 + l2 - (2.0 * l1 * l2 * (1.0 - p)).sqrt()
        };
        (2.0 * G * (s_min + t)).sqrt()
    };
    let resumo = &b.saidas[Y_V].resumo;
    println!("g6_pelo_motor_com_incerteza: média {} desvio {} percentis {:?} u_c {}", resumo.media, resumo.desvio, resumo.percentis, b.gum.incerteza_combinada);
    for (obtido, p) in resumo.percentis.iter().zip([0.025, 0.05, 0.25, 0.5, 0.75, 0.95, 0.975]) {
        assert!((obtido - quantil(p)).abs() < 0.01, "P{} = {obtido} × {}", p * 100.0, quantil(p));
    }
    assert!(perto(quantil(0.025), 24.696_422, 1e-7) && perto(quantil(0.975), 26.266_171, 1e-7) && perto(quantil(0.5), fechada(0.75, 0.5), 1e-15));
    // média e desvio de v por integração numérica (ponto médio, 3000 × 3000; `g6.py` da conferência da revisão):
    // 25,490 036 e 0,412 994 m/s. A média fica 0,0033 abaixo do caso central (a raiz é côncava). Erros-padrão:
    // 0,000 92 e 0,000 65; cobra seis.
    assert!((resumo.media - 25.490_036).abs() < 0.0055, "média {}", resumo.media);
    assert!((resumo.desvio - 0.412_994).abs() < 0.0039, "desvio {}", resumo.desvio);
    assert!(resumo.minimo >= quantil(0.0) && resumo.maximo <= quantil(1.0), "{} a {}", resumo.minimo, resumo.maximo);
    assert!(resumo.minimo < quantil(0.001) && resumo.maximo > quantil(0.999), "{} a {}", resumo.minimo, resumo.maximo);

    // GUM: u_c = (g/v)·u(μ)·√(d₁² + d₂²) em primeira ordem, com u(μ) = 0,1/√12; a diferença numérica do motor e a
    // curvatura da raiz ficam em 10⁻³; o desvio do Monte Carlo tem erro de 1/√(2N) = 0,16 %
    let u_c = G / fechada(0.75, 0.5) * (0.1 / 12.0_f64.sqrt()) * (d1 * d1 + d2 * d2).sqrt();
    assert!(perto(b.gum.incerteza_combinada, u_c, 5e-3), "{} × {u_c}", b.gum.incerteza_combinada);
    assert!(perto(b.saidas[Y_V].resumo.desvio, u_c, 1e-2), "{} × {u_c}", b.saidas[Y_V].resumo.desvio);
    // a entrada encadeada: centro e incerteza são o caso central e o u_c do trecho 2 sozinho
    let b2 = motor::resolver(&Pedido { problema: &origem(), n: N, condicoes: &[], principal: Y_V }).unwrap();
    assert_eq!(b.centrais_si[X_VF].to_bits(), b2.saidas[Y_V].central.to_bits());
    assert_eq!(b.gum.linhas[X_VF].incerteza.to_bits(), b2.gum.incerteza_combinada.to_bits());

    // C1: o mesmo problema montado do documento (`calculo::preparar`) dá o mesmo resultado bruto
    let do_documento = super::calculo::preparar(&pedido_do_g6().como_pedido()).unwrap();
    let b_doc = motor::resolver(&Pedido { problema: &do_documento, n: N, condicoes: &[], principal: Y_V }).unwrap();
    assert_eq!(b_doc, b);
}

/// O G6 como documento: o trecho 1 com `v_f` vindo do cálculo do trecho 2 (cópia em `Procedencia::Calculo`).
struct DocumentoG6 {
    entradas: Vec<crate::models::reconstrucao::EntradaVinculada>,
    config: crate::models::reconstrucao::ConfigCalculo,
}

impl DocumentoG6 {
    fn como_pedido(&self) -> super::calculo::PedidoCalculo<'_> {
        super::calculo::PedidoCalculo { modelo_id: frenagem::ID, modelo_versao: 1, entradas: &self.entradas, cenarios: &[], config: &self.config }
    }
}

fn pedido_do_g6() -> DocumentoG6 {
    use crate::models::reconstrucao::{ConfigCalculo, EntradaVinculada, ProcCalculo, ProcInformado, Procedencia};
    let informado = || Procedencia::Informado(ProcInformado { fonte: "teste".into() });
    let entradas_de = |d: f64, mu: (f64, f64), v_f: Option<EntradaVinculada>| -> Vec<EntradaVinculada> {
        let mut v_f = v_f;
        modelo()
            .descricao()
            .entradas
            .iter()
            .map(|e| {
                let entrada =
                    |unidade, distribuicao, procedencia| EntradaVinculada { chave: e.chave.clone(), item: 0, unidade, distribuicao, procedencia };
                match (e.chave.as_str(), &e.padrao) {
                    ("d", _) => entrada(Unidade::M, Distribuicao::Fixo { valor: d }, informado()),
                    ("mu", _) => entrada(Unidade::Adim, Distribuicao::Uniforme { min: mu.0, max: mu.1 }, informado()),
                    ("v_f", _) if v_f.is_some() => v_f.take().unwrap(),
                    (_, Some(p)) => entrada(p.unidade, p.distribuicao.clone(), Procedencia::Padrao),
                    (chave, None) => panic!("{chave} sem padrão"),
                }
            })
            .collect()
    };
    let copia = ProcCalculo {
        calculo_id: uuid::Uuid::nil(),
        titulo: "Trecho 2".into(),
        saida: "v".into(),
        item: 0,
        revisao: 1,
        modelo_id: frenagem::ID.into(),
        modelo_versao: 1,
        semente: 2,
        entradas: entradas_de(25.0, (0.45, 0.55), None),
        resumo: vec![],
        avisos: vec![],
        ciencias: vec![],
        lido_em: chrono::DateTime::UNIX_EPOCH,
    };
    let v_f = EntradaVinculada {
        chave: "v_f".into(),
        item: 0,
        unidade: Unidade::MS,
        distribuicao: Distribuicao::Encadeada,
        procedencia: Procedencia::Calculo(copia),
    };
    DocumentoG6 {
        entradas: entradas_de(27.5, (0.70, 0.80), Some(v_f)),
        config: ConfigCalculo { n: N_PADRAO, semente: 1, condicoes: vec![], correlacoes: vec![] },
    }
}

/// Pendência 6 do fecho: atrito que cancela o declive (μ·η·cos θ = −sen θ na matemática) deixa em f64 um resto da
/// ordem de 10⁻¹⁷; abaixo de `ARRASTO_MIN` (10⁻⁹) o fator não freia nada e é `arrasto_nao_positivo`. A revisão do
/// N2 achou 48 de 218 combinações com resto positivo; aqui, a grade inteira e o exemplo dela.
#[test]
fn arrasto_que_cancela_o_declive_nao_freia() {
    let mut casos = 0;
    for mu in (5..=40).map(|k| f64::from(k) / 100.0) {
        for eta in [70.0, 87.5, 100.0] {
            let mut x = padrao(50.0, mu);
            x[X_ETA] = grandeza::para_si(Unidade::Pct, eta);
            // tan θ = −μ·η: o declive que anula o atrito
            x[X_THETA] = -super::mat::atan(mu * x[X_ETA]);
            let f = mu * x[X_ETA] * super::mat::cos(x[X_THETA]) + super::mat::sen(x[X_THETA]);
            assert!(f.abs() < 1e-15, "μ = {mu}, η = {eta}: f = {f}");
            assert_eq!(avaliar(&x).unwrap_err().0, falha::ARRASTO_NAO_POSITIVO, "μ = {mu}, η = {eta}: f = {f}");
            casos += 1;
        }
    }
    assert_eq!(casos, 108);
    let mut x = padrao(87.0, 0.11);
    x[X_ETA] = grandeza::para_si(Unidade::Pct, 70.0);
    x[X_THETA] = grandeza::para_si(Unidade::RampaPct, -7.7);
    assert_eq!(avaliar(&x).unwrap_err().0, falha::ARRASTO_NAO_POSITIVO);
    // logo acima do limiar a conta segue
    let mut x = padrao(87.0, 0.11);
    x[X_ETA] = grandeza::para_si(Unidade::Pct, 70.0);
    x[X_THETA] = grandeza::para_si(Unidade::RampaPct, -7.69);
    assert!(avaliar(&x).is_ok());
}
