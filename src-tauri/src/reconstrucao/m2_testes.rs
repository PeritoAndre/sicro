//! Testes do pacote M2 da F2 (contrato-f2, (c) e (g)): o modelo `evitabilidade_parada` (casos de ouro com a fonte
//! citada, bits, memória, avisos), a frase da conclusão e o ponta a ponta por `calculo::calcular`. Dono: M2.
//!
//! Fontes abertas (dossiê, `pesquisa/fontes/`): Silva & Fernandes 2026, SciELO Preprints 16638 (preprint, sem revisão
//! por pares), eq. (2), (8), (10) e seção 4.2; Fambro et al. 1997, NCHRP Report 400, Tabela 57 (p. 74); Gurgel et al.
//! 2015, RBEF 37(4):4305, Eq. (10). Os números de ouro são os de (c), refeitos em `adendos/f2/abertura-referencia.py`
//! e `critica-referencia.py`; a conferência por fora do M2 está no relato (`adendos/f2/M2-construcao.md`).

use std::path::Path;

use serde_json::Value;

use crate::models::reconstrucao::*;
use crate::reconstrucao::avisos::{self, codigo, falha};
use crate::reconstrucao::biblioteca;
use crate::reconstrucao::calculo::{self, Contexto, PedidoCalculo, CONDICAO_EVITAVEL};
use crate::reconstrucao::conclusao;
use crate::reconstrucao::formato::{self, MENOS};
use crate::reconstrucao::grandeza;
use crate::reconstrucao::modelo::{ContextoAvisos, Falha, Forma, Modelo};
use crate::reconstrucao::modelos::evitabilidade::{self, conta, X_DR, X_ETA, X_G, X_MU, X_THETA, X_TR, X_VR, Y_DNE, Y_DR, Y_MARGEM};
use crate::reconstrucao::modelos::{self, frenagem};

const NE: usize = 7;

fn modelo() -> &'static dyn Modelo {
    modelos::achar(evitabilidade::ID, 1).expect("modelo de evitabilidade")
}

fn forma() -> Forma {
    Forma::nova(&modelo().descricao(), &[]).unwrap()
}

/// Entradas em SI: DR (m), v_reg (km/h), t_PR (s), μ; η = 1, θ = 0, g = 9,81 (os padrões do modelo).
fn x(dr: f64, v_kmh: f64, t: f64, mu: f64) -> [f64; NE] {
    let mut x = [f64::NAN; NE];
    x[X_DR] = dr;
    x[X_VR] = grandeza::para_si(Unidade::KmH, v_kmh);
    x[X_TR] = t;
    x[X_MU] = mu;
    x[X_ETA] = 1.0;
    x[X_THETA] = 0.0;
    x[X_G] = 9.81;
    x
}

fn e1() -> [f64; NE] {
    x(38.0, 60.0, 1.0, 0.85)
}

fn avaliar(x: &[f64; NE]) -> Result<[f64; 3], Falha> {
    let mut y = [f64::NAN; 3];
    modelo().avaliar(&forma(), x, &mut y).map(|()| y)
}

fn perto(a: f64, b: f64, rel: f64) -> bool {
    (a - b).abs() <= rel * b.abs()
}

fn raiz() -> std::path::PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/reconstrucao")
}

fn ler(nome: &str) -> Value {
    serde_json::from_str(&std::fs::read_to_string(raiz().join(nome)).unwrap()).unwrap()
}

// ---------------------------------------------------------------------------
// Casos de ouro, (c)

/// E1. Silva & Fernandes 2026, eq. (8): "DNE₆₀ = 33 ± 2 m"; seção 4.2: "DR − DNE₆₀ = 5 ± 3 m" (DR 38 m, 60 km/h,
/// Tpr 1,00 s, μ 0,85). O número do modelo é o da eq. (2); a fonte arredonda ao metro.
#[test]
fn e1_silva_e_fernandes_a_60_km_h() {
    let c = conta(&e1()).unwrap();
    for (obtido, esperado) in [(c.a, 8.3385), (c.d_pr, 16.6666666667), (c.d_f, 16.656339736), (c.dne, 33.3230064027), (c.margem, 4.6769935973)] {
        assert!(perto(obtido, esperado, 1e-10), "{obtido} × {esperado}");
    }
    // as contas da crítica, com 12 algarismos
    assert!(perto(c.dne, 33.323006402697, 1e-12) && perto(c.margem, 4.676993597303, 1e-12), "{c:?}");
    let y = avaliar(&e1()).unwrap();
    assert_eq!((y[Y_DR], y[Y_DNE].to_bits(), y[Y_MARGEM].to_bits()), (38.0, c.dne.to_bits(), c.margem.to_bits()));
    // a leitura da fonte: inteiro 33 e 5, margem positiva (pararia antes do ponto de impacto)
    assert_eq!((y[Y_DNE].round(), y[Y_MARGEM].round()), (33.0, 5.0));
    assert!(y[Y_MARGEM] > 0.0);
}

/// E2. A 70 km/h a fonte dá "DNE₇₀ = 45 ± 3 m" (eq. 10): não reproduz (a eq. 2 dá 42,12; registrado em P-F2-1).
/// O sinal da fonte se mantém: margem negativa, não pararia antes do ponto de impacto.
#[test]
fn e2_a_70_km_h_so_o_sinal_da_fonte() {
    let y = avaliar(&x(38.0, 70.0, 1.0, 0.85)).unwrap();
    assert!(perto(y[Y_DNE], 42.115573529597, 1e-12) && perto(y[Y_MARGEM], -4.115573529597, 1e-12), "{y:?}");
    assert!(y[Y_MARGEM] < 0.0);
    assert!((y[Y_DNE] - 45.0).abs() > 2.5, "a eq. (10) da fonte não reproduz");
}

/// N1 e N2. NCHRP Report 400 (Fambro et al. 1997), Tabela 57, p. 74 (2,5 s, a = 3,4 m/s²): 60 km/h → 41,7 + 40,8
/// = 82,5 m; 100 km/h → 182,9 m; 30 km/h → 31,0 m. μ = 3,4/9,81 dá a = 3,4 (com um ulp).
#[test]
fn n1_n2_nchrp_400_tabela_57() {
    for (v, reacao, frenagem, total, tabela) in [
        (60.0, 41.666667, 40.849673, 82.516340, [41.7, 40.8, 82.5]),
        (100.0, 69.444444, 113.471314, 182.915759, [69.4, 113.5, 182.9]),
        (30.0, 20.833333, 10.212418, 31.045752, [20.8, 10.2, 31.0]),
    ] {
        let c = conta(&x(1.0, v, 2.5, 3.4 / 9.81)).unwrap();
        assert!(perto(c.a, 3.4, 1e-15), "{}", c.a);
        let fechado = (v / 3.6 * 2.5, (v / 3.6) * (v / 3.6) / (2.0 * 3.4));
        assert!(perto(c.d_pr, fechado.0, 1e-12) && perto(c.d_f, fechado.1, 1e-12) && perto(c.dne, fechado.0 + fechado.1, 1e-12));
        // os seis decimais do contrato e a casa da tabela
        for (obtido, seis, tab) in [(c.d_pr, reacao, tabela[0]), (c.d_f, frenagem, tabela[1]), (c.dne, total, tabela[2])] {
            assert!((obtido - seis).abs() < 5e-7, "{v}: {obtido} × {seis}");
            assert_eq!(formato::arredondar(obtido, 1), formato::arredondar(tab, 1), "{v} km/h: {obtido} × tabela {tab}");
        }
    }
}

/// E3 (η 0,9, identidade: η multiplica o atrito) e E4 (aclive e declive de 5 %, Gurgel 2015, Eq. (10): a = g·(μ·cos θ
/// ± sen θ)). Aclive aumenta a margem; declive diminui.
#[test]
fn e3_e4_eficiencia_e_rampa() {
    let mut e3 = e1();
    e3[X_ETA] = 0.9;
    let y = avaliar(&e3).unwrap();
    assert!(perto(y[Y_DNE], 35.1737108178, 1e-11) && perto(y[Y_MARGEM], 2.82628918219, 1e-11), "{y:?}");
    for (rampa, margem) in [(5.0, 5.58269434495), (-5.0, 3.6138644714)] {
        let mut e4 = e1();
        e4[X_THETA] = grandeza::para_si(Unidade::RampaPct, rampa);
        let y = avaliar(&e4).unwrap();
        assert!(perto(y[Y_MARGEM], margem, 1e-11), "rampa {rampa} %: {}", y[Y_MARGEM]);
    }
}

/// E5. DR igual à DNE de E1, calculada na mesma ordem: margem exatamente 0.
#[test]
fn e5_empate_exato() {
    let mut x = e1();
    x[X_DR] = conta(&e1()).unwrap().dne;
    let y = avaliar(&x).unwrap();
    assert_eq!(y[Y_MARGEM].to_bits(), 0.0_f64.to_bits());
}

/// E8. Declive mais forte que o atrito: `arrasto_nao_positivo` (μ 0,1 em declive de 10°), em `avaliar` e `memoria`.
#[test]
fn e8_arrasto_nao_positivo() {
    let mut x = e1();
    x[X_MU] = 0.1;
    x[X_THETA] = grandeza::para_si(Unidade::Grau, -10.0);
    assert_eq!(avaliar(&x), Err(Falha(falha::ARRASTO_NAO_POSITIVO)));
    assert_eq!(modelo().memoria(&forma(), &x, &[2, 2, 3]), Err(Falha(falha::ARRASTO_NAO_POSITIVO)));
    // no limite: f = ARRASTO_MIN não freia; um pouco acima, sim
    let mut x = e1();
    x[X_MU] = frenagem::ARRASTO_MIN;
    assert_eq!(avaliar(&x), Err(Falha(falha::ARRASTO_NAO_POSITIVO)));
    x[X_MU] = 2.0 * frenagem::ARRASTO_MIN;
    assert!(avaliar(&x).is_ok());
}

// ---------------------------------------------------------------------------
// Bits e posições

/// `avaliar` pura: os mesmos `x` dão os mesmos bits, qualquer que seja o `y` de partida.
#[test]
fn avaliar_pura() {
    let mut casos = vec![e1(), x(38.0, 70.0, 1.51, 0.72)];
    casos[1][X_THETA] = grandeza::para_si(Unidade::RampaPct, -3.0);
    casos[1][X_ETA] = 0.87;
    for x in &casos {
        let mut y1 = [f64::NAN; 3];
        let mut y2 = [0.0; 3];
        modelo().avaliar(&forma(), x, &mut y1).unwrap();
        modelo().avaliar(&forma(), x, &mut y2).unwrap();
        assert_eq!(y1.map(f64::to_bits), y2.map(f64::to_bits));
    }
}

/// As posições `X_*` e `Y_*` são as de `forma.entrada`/`forma.saida`: cada entrada posta pela chave muda a saída
/// como a conta escrita por fora manda.
#[test]
fn posicoes_pela_forma() {
    let f = forma();
    let chaves = ["dr", "v_reg", "t_pr", "mu", "eta", "theta", "g"];
    for (c, i) in chaves.iter().zip([X_DR, X_VR, X_TR, X_MU, X_ETA, X_THETA, X_G]) {
        assert_eq!(f.entrada(c, 0), Some(i), "{c}");
    }
    assert_eq!((f.saida("dr", 0), f.saida("dne", 0), f.saida("margem", 0)), (Some(Y_DR), Some(Y_DNE), Some(Y_MARGEM)));
    // valores distintos em cada posição, pela chave
    let valores = [41.0, 50.0 / 3.6, 1.3, 0.7, 0.95, 0.02, 9.8];
    let mut x = [f64::NAN; NE];
    for (c, v) in chaves.iter().zip(valores) {
        x[f.entrada(c, 0).unwrap()] = v;
    }
    let y = avaliar(&x).unwrap();
    let [dr, v, t, mu, eta, th, g] = valores;
    let dne = v * t + v * v / (2.0 * g * (mu * eta * th.cos() + th.sin()));
    assert_eq!(y[f.saida("dr", 0).unwrap()], dr);
    assert!(perto(y[f.saida("dne", 0).unwrap()], dne, 1e-14) && perto(y[f.saida("margem", 0).unwrap()], dr - dne, 1e-13), "{y:?}");
}

/// O fator `f` e a desaceleração são, bit a bit, os da frenagem (`frenagem_trecho_unico`, saída `f`) na mesma grade
/// de μ, η e θ; e a margem é a conta de (c) escrita com esse `f`, na mesma ordem (bits).
#[test]
fn fator_igual_ao_da_frenagem_bit_a_bit() {
    let fr = modelos::achar(frenagem::ID, 1).unwrap();
    let forma_fr = Forma::nova(&fr.descricao(), &[]).unwrap();
    let mut casos = 0;
    for m in (30..=100).step_by(5) {
        for eta in [80.0, 87.5, 93.0, 100.0] {
            for rampa in [-10.0, -7.5, -2.5, 0.0, 1.0, 5.0, 10.0] {
                let (mu, eta, th) = (f64::from(m) / 100.0, grandeza::para_si(Unidade::Pct, eta), grandeza::para_si(Unidade::RampaPct, rampa));
                let mut xf = [0.0; 6];
                (xf[frenagem::X_D], xf[frenagem::X_MU], xf[frenagem::X_ETA], xf[frenagem::X_THETA], xf[frenagem::X_VF], xf[frenagem::X_G]) =
                    (10.0, mu, eta, th, 0.0, 9.81);
                let mut yf = [0.0; 2];
                fr.avaliar(&forma_fr, &xf, &mut yf).unwrap();
                let mut xe = x(30.0, 60.0, 1.2, mu);
                (xe[X_ETA], xe[X_THETA]) = (eta, th);
                let c = conta(&xe).unwrap();
                assert_eq!(c.f.to_bits(), yf[frenagem::Y_F].to_bits(), "μ {mu}, η {eta}, θ {th}");
                let f = yf[frenagem::Y_F];
                let (v, t) = (xe[X_VR], xe[X_TR]);
                let dne = v * t + v * v / (2.0 * (9.81 * f));
                let y = avaliar(&xe).unwrap();
                assert_eq!((y[Y_DNE].to_bits(), y[Y_MARGEM].to_bits()), (dne.to_bits(), (30.0 - dne).to_bits()));
                casos += 1;
            }
        }
    }
    assert_eq!(casos, 15 * 4 * 7);
}

// ---------------------------------------------------------------------------
// Memória

fn campos(p: &PassoMemoria) -> [&str; 6] {
    [&p.simbolo, &p.descricao, &p.expressao, &p.substituido, &p.resultado, &p.typst]
}

fn casas_fixas(x: &[f64; NE]) -> [i32; 3] {
    let y = avaliar(x).unwrap();
    y.map(|v| formato::casas_do_valor(v, 0.0))
}

/// Memória de E1 com os textos de (c), caractere a caractere (sem incerteza: a margem com 4 significativos).
#[test]
fn memoria_de_e1_com_os_textos_do_contrato() {
    let casas = casas_fixas(&e1());
    assert_eq!(casas[Y_MARGEM], 3);
    let passos = modelo().memoria(&forma(), &e1(), &casas).unwrap();
    let esperado: [[&str; 6]; 5] = [
        [
            "a",
            "Desaceleração",
            "a = g·(μ·η·cos θ + sen θ)",
            "a = 9,81 × (0,85 × 1 × cos(0°) + sen(0°))",
            "8,3385 m/s²",
            r#"a = g (mu eta cos theta + op("sen") theta) = "9,81" times ("0,85" times "1" times cos("0°") + op("sen")("0°")) = "8,3385 m/s²""#,
        ],
        [
            "d_PR",
            "Distância percorrida no tempo de percepção-reação",
            "d_PR = v_reg·t_PR",
            "d_PR = 16,6667 × 1",
            "16,6667 m",
            r#"d_"PR" = v_"reg" t_"PR" = "16,6667" times "1" = "16,6667 m""#,
        ],
        [
            "d_f",
            "Distância de frenagem até parar",
            "d_f = v_reg²/(2·a)",
            "d_f = 16,6667²/(2 × 8,3385)",
            "16,656 m",
            r#"d_f = v_"reg"^2 / (2 a) = "16,6667"^2 / (2 times "8,3385") = "16,656 m""#,
        ],
        [
            "D_NE",
            "Distância de não escapada",
            "D_NE = d_PR + d_f",
            "D_NE = 16,6667 + 16,656",
            "33,323 m",
            r#"D_"NE" = d_"PR" + d_f = "16,6667" + "16,656" = "33,323 m""#,
        ],
        ["Δ", "Margem (DR − DNE)", "Δ = D_R − D_NE", "Δ = 38 − 33,323", "4,677 m", r#"Δ = D_R - D_"NE" = "38" - "33,323" = "4,677 m""#],
    ];
    assert_eq!(passos.iter().map(campos).collect::<Vec<_>>(), esperado);
    // com as casas da incerteza (E6: u ≈ 1,2 m → uma casa), o último passo segue o destaque
    let passos = modelo().memoria(&forma(), &e1(), &[2, 2, 1]).unwrap();
    assert_eq!(passos[4].resultado, "4,7 m");
}

/// Margem negativa (E2) e declive: U+2212 no resultado e no ângulo, sem parêntese a mais.
#[test]
fn memoria_com_sinal_negativo() {
    let mut x = x(38.0, 70.0, 1.0, 0.85);
    x[X_THETA] = grandeza::para_si(Unidade::RampaPct, -5.0);
    let passos = modelo().memoria(&forma(), &x, &casas_fixas(&x)).unwrap();
    assert_eq!(passos[0].substituido, format!("a = 9,81 × (0,85 × 1 × cos({MENOS}2,86241°) + sen({MENOS}2,86241°))"));
    assert!(passos[0].typst.contains(&format!("cos(\"{MENOS}2,86241°\")")), "{}", passos[0].typst);
    assert!(passos[4].resultado.starts_with(MENOS) && !passos.iter().any(|p| p.substituido.contains('-') || p.resultado.contains('-')));
    assert!(passos[4].typst.ends_with(&format!("= \"{}\"", passos[4].resultado)));
}

/// Cada `typst` da memória (E1, E2, rampa, η, margem quase nula) e a fórmula do modelo compilam no gerador do
/// relatório, em PDF comum e em PDF/A-2b, sem aviso (o mesmo caminho de `contrato_testes::casca_do_relatorio_compila`).
#[test]
fn typst_da_memoria_compila_no_relatorio() {
    use crate::relatorio_pdf::{self, Entrada, Modelo as ModeloPdf};
    use chrono::TimeZone;
    let desc = modelo().descricao();
    let mut equacoes = vec![serde_json::json!({ "typst": desc.formula_typst, "alt": desc.formula })];
    let mut casos = vec![e1(), x(38.0, 70.0, 1.0, 0.85), x(5.0, 120.0, 2.5, 0.3)];
    let mut quase = e1();
    quase[X_DR] = 33.3231;
    casos.push(quase);
    let mut rampa = e1();
    (rampa[X_THETA], rampa[X_ETA]) = (grandeza::para_si(Unidade::RampaPct, -10.0), 0.875);
    casos.push(rampa);
    for x in &casos {
        for p in modelo().memoria(&forma(), x, &casas_fixas(x)).unwrap() {
            equacoes.push(serde_json::json!({ "typst": p.typst, "alt": format!("{} = {}", p.substituido, p.resultado) }));
        }
    }
    assert_eq!(equacoes.len(), 1 + 5 * casos.len());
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
    for t in ["8,3385 m/s²", "33,323 m", "4,677 m", &format!("{MENOS}4,116 m"), &format!("{MENOS}5,71059°")] {
        assert!(texto.contains(t), "{t}");
    }
}

/// Os números impressos num texto da memória, na ordem ("−2,86241", "9,81"…); "−" seguido de espaço é operador.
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

fn sem(t: &str, sufixo: &str) -> String {
    t.strip_suffix(sufixo).unwrap_or_else(|| panic!("{t} sem {sufixo}")).to_string()
}

/// Refaz os cinco passos só com os números impressos (confere a forma do texto e que o resultado de um passo é o
/// número substituído no seguinte): (refeito, impresso) de a, d_PR, d_f, D_NE e o valor refeito da margem.
fn refazer(passos: &[PassoMemoria]) -> ([(f64, String); 4], f64) {
    let [p1, p2, p3, p4, p5] = passos else { panic!("{} passos", passos.len()) };
    let [g, mu, eta, t1, t2] = numeros(&p1.substituido)[..] else { panic!("{}", p1.substituido) };
    assert_eq!(p1.substituido, format!("a = {g} × ({mu} × {eta} × cos({t1}°) + sen({t2}°))"));
    assert_eq!(t1, t2);
    let a_t = sem(&p1.resultado, " m/s²");
    let [v, t] = numeros(&p2.substituido)[..] else { panic!("{}", p2.substituido) };
    assert_eq!(p2.substituido, format!("d_PR = {v} × {t}"));
    let dpr_t = sem(&p2.resultado, " m");
    let [v3, dois, a3] = numeros(&p3.substituido)[..] else { panic!("{}", p3.substituido) };
    assert_eq!((p3.substituido.as_str(), v3, dois, a3), (format!("d_f = {v}²/(2 × {a_t})").as_str(), v, "2", a_t.as_str()));
    let df_t = sem(&p3.resultado, " m");
    assert_eq!(p4.substituido, format!("D_NE = {dpr_t} + {df_t}"));
    let dne_t = sem(&p4.resultado, " m");
    let [dr, dne5] = numeros(&p5.substituido)[..] else { panic!("{}", p5.substituido) };
    assert_eq!((p5.substituido.as_str(), dne5), (format!("Δ = {dr} − {dne_t}").as_str(), dne_t.as_str()));
    let th = le(t1).to_radians();
    let a = le(g) * (le(mu) * le(eta) * th.cos() + th.sin());
    (
        [
            (a, a_t),
            (le(v) * le(t), dpr_t),
            (le(v).powi(2) / (2.0 * le(&p1.resultado.replace(" m/s²", ""))), df_t),
            (le(&p2.resultado.replace(" m", "")) + le(&p3.resultado.replace(" m", "")), dne_t.clone()),
        ],
        le(dr) - le(&dne_t),
    )
}

/// Propriedade de D-R numa grade (v_reg 20–120 km/h, t 0,5–2,5 s, μ 0,3–1, θ ±10 %, η 100 e 87,5 %; DR 5–200 m e
/// DR perto da D_NE: ao centímetro dela, um centímetro acima e D_NE + 4 mm com todos os algarismos): refeito com os
/// impressos, a, d_f, D_NE e o último passo fecham a ±1 na última casa impressa (o d_PR, a até 2 unidades da sexta,
/// regra D-R da F0), com 0, 1, 2, 4 e 6 casas pedidas e as do destaque sem
/// incerteza. Sem exceção. Fecho da F2 (pendência 2, P-F2-7): o d_f sai com cinco significativos (o v_reg impresso
/// com seis entra ao quadrado), e a D_NE e a margem não passam das casas dos operandos impressos.
#[test]
fn memoria_fecha_na_calculadora() {
    let (mut casos, mut ultimo_difere, mut menos_casas, mut difere) = (0_u32, 0_u32, 0_u32, [0_u32; 4]);
    let cs = formato::casas_significativas;
    let (mut pior_dpr, mut dpr_acima_de_1, mut memorias_passos, mut zero_com_sinal) = (0_u32, 0_u32, 0_u32, 0_u32);
    for v in (20..=120).step_by(10) {
        for t4 in (2..=10).map(|k| f64::from(k) / 4.0) {
            for m in (3..=10).map(|k| f64::from(k) / 10.0) {
                for rampa in [-10.0, -5.0, 0.0, 5.0, 10.0] {
                    for eta in [1.0, 0.875] {
                        let mut xx = x(1.0, f64::from(v), t4, m);
                        (xx[X_THETA], xx[X_ETA]) = (grandeza::para_si(Unidade::RampaPct, rampa), eta);
                        let c = conta(&xx).unwrap();
                        let dne = c.dne;
                        // as casas de cada passo: a e d_PR com seis significativos, d_f com cinco, a D_NE sem passar
                        // das dos operandos
                        let casas_dne = cs(dne, 6).min(cs(c.d_pr, 6)).min(cs(c.d_f, 5));
                        let casas_inter = [cs(c.a, 6), cs(c.d_pr, 6), cs(c.d_f, 5), casas_dne];
                        let cm = (dne * 100.0).round() / 100.0;
                        for dr in [5.0, 20.0, 50.0, 100.0, 200.0, cm, cm + 0.01, dne + 0.004] {
                            xx[X_DR] = dr;
                            let margem = avaliar(&xx).unwrap()[Y_MARGEM];
                            let onde = format!("v {v}, t {t4}, μ {m}, rampa {rampa}, DR {dr}, η {eta}");
                            let c4 = formato::casas_do_valor(margem, 0.0);
                            for casas in [0, 1, 2, 4, 6, c4] {
                                let passos = modelo().memoria(&forma(), &xx, &[0, 0, casas]).unwrap();
                                let (inter, refeito) = refazer(&passos);
                                for (k, ((r, impresso), exato)) in inter.iter().zip([c.a, c.d_pr, c.d_f, dne]).enumerate() {
                                    let n = casas_inter[k];
                                    assert_eq!(le(impresso), le(&formato::arredondar(exato, n)), "{onde}: passo {} com {n} casas", k + 1);
                                    let feito = formato::arredondar(*r, n);
                                    let u = ((le(&feito) - le(impresso)).abs() * 10_f64.powi(n)).round() as u32;
                                    if k == 1 {
                                        // d_PR: a D-R da F0 (até 2 unidades da sexta casa; o v_reg impresso vem do passo de entrada)
                                        assert!(u <= 2, "{onde}: d_PR refeito {r} × {impresso}");
                                        pior_dpr = pior_dpr.max(u);
                                        dpr_acima_de_1 += u32::from(u > 1);
                                    } else {
                                        assert!(u <= 1, "{onde}: passo {} refeito {r} × {impresso}", k + 1);
                                    }
                                    memorias_passos += 1;
                                    difere[k] += u32::from(le(&feito) != le(impresso));
                                }
                                let impresso = sem(&passos[4].resultado, " m");
                                // as casas do último passo: as pedidas, sem passar das da D_R e da D_NE impressas
                                let teto = casas.min(casas_dne).min(cs(dr, 6));
                                // VF-1: negativa que arredonda a zero leva o sinal
                                let esperado = formato::arredondar(margem, teto);
                                let esperado = if margem < 0.0 && !esperado.starts_with(MENOS) { format!("{MENOS}{esperado}") } else { esperado };
                                zero_com_sinal += u32::from(margem < 0.0 && le(&esperado) == 0.0);
                                assert_eq!(impresso, esperado, "{onde}");
                                menos_casas += u32::from(teto < casas);
                                let feito = formato::arredondar(refeito, teto);
                                assert!((le(&feito) - le(&impresso)).abs() < 1.5 * 10_f64.powi(-teto), "{onde}, {casas} casas: refeito {refeito} × {impresso}");
                                ultimo_difere += u32::from(le(&feito) != le(&impresso));
                            }
                            casos += 1;
                        }
                    }
                }
            }
        }
    }
    assert_eq!(casos, 11 * 9 * 8 * 5 * 2 * 8);
    let medido = format!(
        "{casos} casos; refeito muda a última casa (a, d_PR, d_f, D_NE) em {difere:?}; último passo muda a última casa em {ultimo_difere}; \
         com menos casas que as pedidas em {menos_casas}; {memorias_passos} passos intermediários conferidos; d_PR a 2 unidades em \
         {dpr_acima_de_1}, pior {pior_dpr}; zero com o sinal da margem negativa em {zero_com_sinal}"
    );
    println!("memoria_fecha_na_calculadora: {medido}");
    // a grade passa pelo caso que a regra corta (a margem perto de zero)
    assert!(menos_casas > 1000, "{medido}");
    assert!(zero_com_sinal > 0, "{medido}");
}

/// Margem quase nula (marca `// CONTRATO:` em `memoria`): sem incerteza, as 4 significativas do destaque
/// ("0,006994 m") passam das casas da D_NE impressa; a memória para nas casas dela (três, desde o fecho: as do d_f de cinco significativos) e fecha (33,33 − 33,323 = 0,007).
/// Revisão do M2.
#[test]
fn memoria_com_margem_quase_nula_fecha() {
    let mut x = e1();
    x[X_DR] = 33.33;
    let casas = casas_fixas(&x);
    assert_eq!(formato::arredondar(avaliar(&x).unwrap()[Y_MARGEM], casas[Y_MARGEM]), "0,006994");
    let passos = modelo().memoria(&forma(), &x, &casas).unwrap();
    assert_eq!((passos[3].resultado.as_str(), passos[4].substituido.as_str(), passos[4].resultado.as_str()), ("33,323 m", "Δ = 33,33 − 33,323", "0,007 m"));
    assert!(passos[4].typst.ends_with(r#"= "33,33" - "33,323" = "0,007 m""#), "{}", passos[4].typst);
    // margem negativa quase nula e DR com mais de seis significativos (a DR impressa também limita). Desde o fecho
    // (D_NE com três casas), −0,000106 m sai com três casas. Verificação final (VF-1): o zero arredondado leva o sinal
    // da margem ("−0,000 m"), senão a memória dizia margem nula ao lado de "Não pararia antes do impacto"
    x[X_DR] = 33.3229;
    let p = modelo().memoria(&forma(), &x, &casas_fixas(&x)).unwrap();
    assert_eq!((p[4].substituido.as_str(), p[4].resultado.as_str()), ("Δ = 33,3229 − 33,323", "−0,000 m"));
    assert!(p[4].typst.ends_with(r#"= "33,3229" - "33,323" = "−0,000 m""#), "{}", p[4].typst);
    // positiva que arredonda a zero fica sem sinal (não contradiz "Pararia": 0,000 ≥ 0)
    x[X_DR] = 33.32301234;
    let p = modelo().memoria(&forma(), &x, &[0, 0, 12]).unwrap();
    assert_eq!((p[4].substituido.as_str(), p[4].resultado.as_str()), ("Δ = 33,323 − 33,323", "0,000 m"));
    // DR de três casas impressas e D_NE de três: as duas limitam (66,6782 não sai de 100,001 − 33,323)
    x[X_DR] = 100.0012345;
    let p = modelo().memoria(&forma(), &x, &[0, 0, 6]).unwrap();
    assert_eq!((p[4].substituido.as_str(), p[4].resultado.as_str()), ("Δ = 100,001 − 33,323", "66,678 m"));
}

// ---------------------------------------------------------------------------
// Avisos

/// As duas ressalvas, sempre e na ordem do catálogo; nunca `eta_sem_referencia` (nem com η fora do padrão).
#[test]
fn avisos_do_modelo() {
    let f = forma();
    let centrais = e1();
    for (no_padrao, sem_incerteza) in [([false, false, false, false, true, true, true], [false; NE]), ([false; NE], [true; NE])] {
        let ctx = ContextoAvisos { centrais: &centrais, sem_incerteza: &sem_incerteza, no_padrao: &no_padrao };
        let lista = modelo().avisos(&f, &ctx);
        let codigos: Vec<&str> = lista.iter().map(|a| a.codigo.as_str()).collect();
        assert_eq!(codigos, [codigo::PERCEPCAO_NO_MESMO_PONTO, codigo::SO_PARADA_ANTES_DO_IMPACTO]);
        assert!(avisos::ordem(codigos[0]) < avisos::ordem(codigos[1]));
        assert!(lista.iter().all(|a| a.nivel == Nivel::Ressalva && a.chave.is_none()));
    }
}

// ---------------------------------------------------------------------------
// Ponta a ponta por `calculo::calcular`

fn ctx() -> Contexto<'static> {
    Contexto { biblioteca: biblioteca::biblioteca(), versao_sicro: "6.4.0" }
}

/// O documento de E6 (a fixture da F2): DR U(37; 39) informada, v_reg 60 km/h, t U(0,9; 1,1), μ U(0,80; 0,90) da
/// entrada de Silva & Fernandes; N 200 000, semente 20261127.
fn doc_e6(v_kmh: f64) -> CalculoDoc {
    let mut v = ler("f2-evitabilidade-forma.json");
    v["entradas"][1]["distribuicao"] = serde_json::json!({ "tipo": "fixo", "valor": v_kmh });
    serde_json::from_value(v).unwrap()
}

/// Tudo fixo, μ informado: DR (m), v_reg (km/h), t (s), μ.
fn doc_fixo(dr: f64, v_kmh: f64, t: f64, mu: f64) -> CalculoDoc {
    let mut v = ler("f2-evitabilidade-forma.json");
    let informado = v["entradas"][0]["procedencia"].clone();
    for (i, valor) in [(0, dr), (1, v_kmh), (2, t), (3, mu)] {
        v["entradas"][i]["distribuicao"] = serde_json::json!({ "tipo": "fixo", "valor": valor });
    }
    v["entradas"][3]["procedencia"] = informado;
    serde_json::from_value(v).unwrap()
}

fn calcular(d: &CalculoDoc) -> ResultadoCalculo {
    let p = PedidoCalculo { modelo_id: &d.modelo_id, modelo_versao: d.modelo_versao, entradas: &d.entradas, cenarios: &d.cenarios, config: &d.config };
    let c = calculo::calcular(&p, &ctx()).unwrap();
    assert_eq!(c.estado, EstadoCalculo::Calculado, "{:?}", c.problemas);
    c.resultado.unwrap()
}

/// Erro-padrão de um percentil do Monte Carlo (densidade pela normal de mesmo desvio): √(p(1 − p)/N)/f(x_p).
fn erro_do_percentil(p: f64, n: f64, desvio: f64) -> f64 {
    let z: f64 = 1.959_963_984_540_054;
    let densidade = (-z * z / 2.0).exp() / (2.0 * std::f64::consts::PI).sqrt() / desvio;
    (p * (1.0 - p) / n).sqrt() / densidade
}

/// E6 e E7 (N 200 000, semente fixa). Referência por fora (`abertura-referencia.py`, item 7, outro gerador): 60 km/h,
/// 95 % [2,2689; 7,0497], P = 1; 70 km/h, [−6,9564; −1,3321], P ≈ 10⁻⁵. |z| < 3 nas pontas, com o erro-padrão das duas
/// estimativas. Central = f(x̄) = E1. Viradas de E1 pela conta fechada (as outras entradas no centro), a 10⁻⁹.
#[test]
fn e6_e7_ponta_a_ponta() {
    let desc = modelo().descricao();
    for (v_kmh, (lo, hi), texto, lado) in [
        (60.0, (2.2689, 7.0497), "> 99 %", calculo::LadoEvitabilidade::Para),
        (70.0, (-6.9564, -1.3321), "< 1 %", calculo::LadoEvitabilidade::NaoPara),
    ] {
        let d = doc_e6(v_kmh);
        assert_eq!((d.config.n, d.config.semente), (200_000, 20_261_127));
        let r = calcular(&d);
        let base = calculo::cenario_base(&r).unwrap();
        let s = calculo::saida_principal(base, &desc).unwrap();
        let central = avaliar(&x(38.0, v_kmh, 1.0, 0.85)).unwrap()[Y_MARGEM];
        // o centro de U(0,8; 0,9) é 0,8500000000000001 em f64: a margem central fica a alguns ulp de E1
        assert!(perto(s.central.v, central, 1e-12), "{} × {central}", s.central.v);
        let se = erro_do_percentil(0.025, 200_000.0, s.desvio.v) * 2_f64.sqrt();
        let (z_lo, z_hi) = ((s.percentis.p2_5.v - lo) / se, (s.percentis.p97_5.v - hi) / se);
        println!(
            "E6 {v_kmh} km/h: central {} ({}), 95 % [{:.4}; {:.4}] × ref [{lo}; {hi}], z {z_lo:.2} e {z_hi:.2}, desvio {:.4}, k {} de {}",
            s.central.v, s.central.t, s.percentis.p2_5.v, s.percentis.p97_5.v, s.desvio.v, base.probabilidades[0].favoraveis, base.probabilidades[0].validas
        );
        assert!(z_lo.abs() < 3.0 && z_hi.abs() < 3.0, "z {z_lo} e {z_hi}");
        assert_eq!(base.probabilidades.len(), 1);
        let p = &base.probabilidades[0];
        assert_eq!((p.chave.as_str(), p.texto.as_str(), p.validas), (CONDICAO_EVITAVEL, texto, 200_000));
        assert_eq!(calculo::lado_da_evitabilidade(p), lado);
        if v_kmh == 60.0 {
            assert_eq!(p.favoraveis, 200_000);
            assert!(r.conclusao.ends_with("é superior a 99 % (200.000 de 200.000 iterações)."), "{}", r.conclusao);
        } else {
            assert!(p.favoraveis < 20, "{}", p.favoraveis);
            assert!(r.conclusao.contains("é inferior a 1 % (") && r.conclusao.ends_with("deixaria de encontrar a outra parte."), "{}", r.conclusao);
        }
        assert!(r.conclusao.starts_with(&format!(
            "Admitidas as entradas e as distribuições do relatório de cálculo anexo, tratadas como independentes, e admitido que, na velocidade regulamentar de {} km/h,",
            v_kmh
        )));
        // as duas ressalvas e nenhuma do η
        let codigos: Vec<&str> = r.avisos.iter().map(|a| a.codigo.as_str()).collect();
        assert!(codigos.contains(&codigo::PERCEPCAO_NO_MESMO_PONTO) && codigos.contains(&codigo::SO_PARADA_ANTES_DO_IMPACTO), "{codigos:?}");
        assert!(!codigos.contains(&codigo::ETA_SEM_REFERENCIA));
        // memória: passos de entrada e os cinco do modelo, terminando no número do destaque
        assert_eq!(base.memoria.last().unwrap().resultado, formato::com_unidade(&s.central.t, Unidade::M));
    }

    // E7: viradas de E1, chave `evitavel`, uma por entrada na ordem canônica
    let r = calcular(&doc_e6(60.0));
    let base = calculo::cenario_base(&r).unwrap();
    let viradas = &base.viradas;
    assert_eq!(viradas.iter().map(|v| v.chave.as_str()).collect::<Vec<_>>(), ["dr", "v_reg", "t_pr", "mu", "eta", "theta", "g"]);
    assert!(viradas.iter().all(|v| v.condicao == CONDICAO_EVITAVEL));
    let (dr, v, t, mu, g): (f64, f64, f64, f64, f64) = (38.0, 60.0 / 3.6, 1.0, 0.85, 9.81);
    let a = g * mu;
    let a_virada = v * v / (2.0 * (dr - v * t));
    let f_virada = a_virada / g;
    let theta = (f_virada / (1.0 + mu * mu).sqrt()).asin() - mu.atan();
    let esperado = [
        Some(v * t + v * v / (2.0 * a)),
        Some((-a * t + ((a * t).powi(2) + 2.0 * a * dr).sqrt()) * 3.6),
        Some((dr - v * v / (2.0 * a)) / v),
        Some(a_virada / g),
        Some(a_virada / (g * mu) * 100.0),
        Some(theta.tan() * 100.0),
        None,
    ];
    for (vi, e) in viradas.iter().zip(esperado) {
        match (e, &vi.valor) {
            (Some(e), Some(n)) => assert!(perto(n.v, e, 1e-9), "{}: {} × {e}", vi.chave, n.v),
            (None, None) => assert_eq!(vi.estado, EstadoVirada::NaoVira, "{}", vi.chave),
            _ => panic!("{}: {:?} × {e:?}", vi.chave, vi.valor),
        }
        println!("E7 {}: {:?} {:?}", vi.chave, vi.valor, vi.estado);
    }
    // os números de (c): 65,449747 km/h; 1,280619616 s; 0,663651036; 33,323006403 m; 78,08 %; −17,6133 %
    let vals: Vec<f64> = viradas.iter().filter_map(|v| v.valor.as_ref().map(|n| n.v)).collect();
    for (obtido, c) in vals.iter().zip([33.323006403, 65.449747, 1.280619616, 0.663651036, 78.0766, -17.6133]) {
        assert!(perto(*obtido, c, 1e-5), "{obtido} × {c}");
    }
    assert!(perto(theta.to_degrees(), -9.98924, 1e-5), "{}", theta.to_degrees());
    // v_reg é fixa: a faixa é o próprio valor
    assert_eq!(viradas[1].estado, EstadoVirada::ForaDaFaixa);
}

/// E5 pela conta inteira: a margem exatamente 0 conta como favorável (`maior_igual`), e a frase E-B diz "pararia no".
#[test]
fn e5_empate_conta_como_favoravel() {
    let dne = conta(&e1()).unwrap().dne;
    let r = calcular(&doc_fixo(dne, 60.0, 1.0, 0.85));
    let base = calculo::cenario_base(&r).unwrap();
    let s = &base.saidas[Y_MARGEM];
    assert_eq!((s.central.v.to_bits(), s.desvio.v), (0.0_f64.to_bits(), 0.0));
    let p = &base.probabilidades[0];
    assert!(p.validas > 0 && p.favoraveis == p.validas, "{} de {}", p.favoraveis, p.validas);
    assert_eq!(calculo::lado_da_evitabilidade(p), calculo::LadoEvitabilidade::Para);
    assert!(r.conclusao.ends_with("na velocidade regulamentar, o veículo pararia no ponto de impacto."), "{}", r.conclusao);
}

/// E1 fixo pela conta inteira: destaque "4,677 m" e a frase E-B, com o texto inteiro.
#[test]
fn e1_fixo_frase_e_b() {
    let r = calcular(&doc_fixo(38.0, 60.0, 1.0, 0.85));
    let desc = modelo().descricao();
    assert_eq!(calculo::destaque(&r, &desc).as_deref(), Some("4,677 m"));
    let base = calculo::cenario_base(&r).unwrap();
    let central = |c: &str| base.entradas.iter().find(|e| e.chave == c).map(|e| formato::com_unidade(&e.central.t, e.unidade)).unwrap();
    assert_eq!(
        r.conclusao,
        format!(
            "Admitidos os valores do relatório de cálculo anexo, sem incerteza informada, e admitido que, na velocidade regulamentar de {}, \
             o condutor perceberia o perigo no mesmo ponto, reagiria no mesmo tempo e frearia no mesmo pavimento (distância retroagida {}, \
             tempo de percepção-reação {}, atrito pneu–pavimento {}), calcula-se a margem de parada, distância retroagida menos distância de \
             não escapada, em 4,677 m: na velocidade regulamentar, o veículo pararia antes de alcançar o ponto de impacto.",
            central("v_reg"),
            central("dr"),
            central("t_pr"),
            central("mu")
        )
    );
    assert!(r.conclusao.contains("na velocidade regulamentar de 60 km/h,") && r.conclusao.contains("(distância retroagida 38 m,"), "{}", r.conclusao);
}

// ---------------------------------------------------------------------------
// Frase (g), por resultado montado à mão

const NAO_EXAMINA: &str =
    " A conta não examina o desvio da trajetória nem se, chegando mais tarde ao ponto de impacto, o veículo deixaria de encontrar a outra parte.";
const INCLUI_O_ZERO: &str = " O intervalo de abrangência de 95 % da margem inclui o zero: o resultado não permite afirmar que o veículo pararia, nem que não pararia, antes de alcançar o ponto de impacto.";
/// Palavras que a frase não diz (g), inteiras ("incerteza" não é "certeza").
const PROIBIDAS: &[&str] = &["evitável", "inevitável", "evitabilidade", "confiança", "certeza", "culpa", "chance", "determinante"];

fn fixture() -> CalculoDoc {
    serde_json::from_value(ler("f2-evitabilidade-forma.json")).unwrap()
}

fn frase(d: &CalculoDoc, r: &ResultadoCenario, incertas: usize) -> String {
    let f = conclusao::frase_evitabilidade(&modelo().descricao(), &d.entradas, r, d.config.n, incertas);
    let minusculas = f.to_lowercase();
    let palavras: Vec<&str> = minusculas.split(|c: char| !c.is_alphabetic()).collect();
    for p in PROIBIDAS {
        assert!(!palavras.contains(p), "{p}: {f}");
    }
    assert!(!minusculas.contains("causa determinante"), "{f}");
    // e pelo despacho de `frase_com` sai a mesma
    assert_eq!(conclusao::frase_com(&modelo().descricao(), &d.entradas, r, &[], d.config.n, incertas), f);
    f
}

fn com_probabilidade(r: &ResultadoCenario, k: u32, m: u32, texto: &str) -> ResultadoCenario {
    let mut r = r.clone();
    let p = &mut r.probabilidades[0];
    (p.favoraveis, p.validas, p.texto) = (k, m, texto.to_string());
    r
}

/// A frase da fixture (E6) é, letra a letra, a que a abertura escreveu pelo (g).
#[test]
fn frase_e_a_da_fixture() {
    let d = fixture();
    let r = &d.resultado.as_ref().unwrap();
    assert_eq!(frase(&d, &r.cenarios[0], 3), r.conclusao);
}

/// Cada lado leva exatamente as orações de (g): k/M = 39/40 (para: nada), 38/40 e 20/40 (inconclusivo: as duas),
/// 1/40 (não para: só a do que não foi examinado); e os textos "> 99 %", "< 1 %", "52 %", "96 %", "98 %".
#[test]
fn frase_e_a_pelos_lados() {
    let d = fixture();
    let base = d.resultado.as_ref().unwrap().cenarios[0].clone();
    let corpo = frase(&d, &com_probabilidade(&base, 39, 40, "98 %"), 3);
    let inicio = "Admitidas as entradas e as distribuições do relatório de cálculo anexo, tratadas como independentes, e admitido que, na velocidade regulamentar de 60 km/h, o condutor perceberia o perigo no mesmo ponto, reagiria no mesmo tempo e frearia no mesmo pavimento (valores centrais: distância retroagida 38,00 m, tempo de percepção-reação 1,000 s, atrito pneu–pavimento 0,850), estima-se a margem de parada, distância retroagida menos distância de não escapada, em 4,7 m, com intervalo de abrangência de 95 % de 2,3 m a 7,0 m (simulação de Monte Carlo, 200.000 iterações).";
    let prob = |q: &str, k: &str, m: &str| {
        format!(" Nas mesmas condições, a probabilidade de o veículo, na velocidade regulamentar, parar antes de alcançar o ponto de impacto {q} ({k} de {m} iterações).")
    };
    assert_eq!(corpo, format!("{inicio}{}", prob("é de 98 %", "39", "40")));
    for (k, m, texto, q, fim) in [
        (38, 40, "95 %", "é de 95 %", format!("{INCLUI_O_ZERO}{NAO_EXAMINA}")),
        (20, 40, "50 %", "é de 50 %", format!("{INCLUI_O_ZERO}{NAO_EXAMINA}")),
        (1, 40, "2 %", "é de 2 %", NAO_EXAMINA.to_string()),
        (200_000, 200_000, "> 99 %", "é superior a 99 %", String::new()),
        (2, 200_000, "< 1 %", "é inferior a 1 %", NAO_EXAMINA.to_string()),
        (104_000, 200_000, "52 %", "é de 52 %", format!("{INCLUI_O_ZERO}{NAO_EXAMINA}")),
        (192_000, 200_000, "96 %", "é de 96 %", format!("{INCLUI_O_ZERO}{NAO_EXAMINA}")),
        (196_000, 200_000, "98 %", "é de 98 %", String::new()),
    ] {
        let f = frase(&d, &com_probabilidade(&base, k, m, texto), 3);
        let (ks, ms) = (formato::inteiro(u64::from(k)), formato::inteiro(u64::from(m)));
        assert_eq!(f, format!("{inicio}{}{fim}", prob(q, &ks, &ms)), "{k} de {m}");
    }
}

/// Com falhas, "M válidas"; com uma só grandeza incerta, sem "tratadas como independentes" (a regra `incertas`).
#[test]
fn frase_e_a_com_falhas_e_uma_incerta() {
    let d = fixture();
    let mut r = d.resultado.as_ref().unwrap().cenarios[0].clone();
    r.validas = 199_990;
    r.falhas = vec![ContagemFalha { codigo: falha::ARRASTO_NAO_POSITIVO.into(), n: 10 }];
    let r = com_probabilidade(&r, 199_990, 199_990, "> 99 %");
    let f = frase(&d, &r, 3);
    assert!(f.contains("(simulação de Monte Carlo, 200.000 iterações, 199.990 válidas). ") && f.ends_with("(199.990 de 199.990 iterações)."), "{f}");
    let f = frase(&d, &r, 1);
    assert!(f.starts_with("Admitidas as entradas e as distribuições do relatório de cálculo anexo, e admitido que,"), "{f}");
    assert!(!f.contains("independentes"));
}

/// E-B nos três sinais da margem; com margem negativa, mais a oração do que não foi examinado.
#[test]
fn frase_e_b_pelos_sinais() {
    let d = fixture();
    let mut r = d.resultado.as_ref().unwrap().cenarios[0].clone();
    r.saidas[Y_MARGEM].desvio = Numero { v: 0.0, t: "0".into() };
    let comeco = "Admitidos os valores do relatório de cálculo anexo, sem incerteza informada, e admitido que, na velocidade regulamentar de 60 km/h, o condutor perceberia o perigo no mesmo ponto, reagiria no mesmo tempo e frearia no mesmo pavimento (distância retroagida 38,00 m, tempo de percepção-reação 1,000 s, atrito pneu–pavimento 0,850), calcula-se a margem de parada, distância retroagida menos distância de não escapada, em ";
    for (v, t, fim) in [
        (4.677, "4,677", "pararia antes de alcançar o ponto de impacto.".to_string()),
        (0.0, "0,000", "pararia no ponto de impacto.".to_string()),
        (-4.116, "−4,116", format!("não pararia antes de alcançar o ponto de impacto.{NAO_EXAMINA}")),
    ] {
        r.saidas[Y_MARGEM].central = Numero { v, t: t.into() };
        let f = frase(&d, &r, 0);
        assert_eq!(f, format!("{comeco}{t} m: na velocidade regulamentar, o veículo {fim}"));
    }
}
