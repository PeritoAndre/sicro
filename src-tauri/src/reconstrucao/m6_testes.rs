// Testes do pacote M6 (contrato-f4, (d), (f), (n)): o modelo `velocidade_critica_curva` e o sentido da mesma
// grandeza com guinada e curva (`calculo::passa_por_modelo_que_nao_cresce`). Dono: M6.
//
// Fontes abertas (dossiê, `pesquisa/fontes/`): LibreTexts 2.7.1 "Banking" (Duston), Example 1, eq. 8.61
// ("v_max = √(g r)·√((μ_s + tan θ)/(1 − μ_s tan θ))"; "radius of 20 m … μ_s = 0.7 … flat surface … v_max = 11.7 m/s,
// or about 26 mph, … bank angle of θ = 10° … v_max = 14 m/s, or about 31 mph"); NCHRP 774, eq. 6. Números de ouro:
// contrato-f4, (c) e (d), refeitos em `adendos/f4/abertura-referencia.py` e `critica-referencia.py`.

use std::path::Path;

use chrono::TimeZone;
use serde_json::Value;
use uuid::Uuid;

use crate::models::reconstrucao::*;
use crate::reconstrucao::avisos::{codigo, falha};
use crate::reconstrucao::biblioteca;
use crate::reconstrucao::calculo::{self, Achar, Contexto, PedidoCalculo};
use crate::reconstrucao::conclusao::{PREFIXO_MESMA_GRANDEZA, PREMISSA_CURVA};
use crate::reconstrucao::formato::{self, MENOS};
use crate::reconstrucao::grandeza;
use crate::reconstrucao::modelo::{ContextoAvisos, Falha, Forma, Modelo};
use crate::reconstrucao::modelos::curva::{self, conta, CurvaV1, X_E, X_G, X_MU, X_R, Y_V};
use crate::reconstrucao::modelos::{self, frenagem, guinada, momentum_colinear as col, trechos};
use crate::reconstrucao::{mat, motor, ponte};

const NE: usize = 4;

fn forma() -> Forma {
    Forma::nova(&CurvaV1.descricao(), &[]).unwrap()
}

/// Entradas em SI: R (m), μ, φ (rad), g (m/s²).
fn x(r: f64, mu: f64, phi: f64, g: f64) -> [f64; NE] {
    let mut x = [f64::NAN; NE];
    (x[X_R], x[X_MU], x[X_E], x[X_G]) = (r, mu, phi, g);
    x
}

fn avaliar(x: &[f64; NE]) -> Result<f64, Falha> {
    let mut y = [f64::NAN; 1];
    CurvaV1.avaliar(&forma(), x, &mut y).map(|()| y[Y_V])
}

fn perto(a: f64, b: f64, rel: f64) -> bool {
    (a - b).abs() <= rel * b.abs()
}

fn grau(g: f64) -> f64 {
    grandeza::para_si(Unidade::Grau, g)
}

fn rampa(p: f64) -> f64 {
    grandeza::para_si(Unidade::RampaPct, p)
}

fn raiz() -> std::path::PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/reconstrucao")
}

fn ler(nome: &str) -> Value {
    serde_json::from_str(&std::fs::read_to_string(raiz().join(nome)).unwrap()).unwrap()
}

// ---------------------------------------------------------------------------
// Casos de ouro, (d)

/// CV1 e CV2. LibreTexts 2.7.1, Example 1: r 20 m, μ 0,7, "11.7 m/s, or about 26 mph" na pista plana e "14 m/s, or
/// about 31 mph" com 10°. O g da fonte não é dito; 9,8 reproduz os dois (P-F4-4). A inclinação da fonte é para o
/// centro da curva (o atrito aponta "down the slope"): é o e positivo do contrato.
#[test]
fn cv1_cv2_libretexts_example_1() {
    let plana = avaliar(&x(20.0, 0.7, 0.0, 9.8)).unwrap();
    let dez = avaliar(&x(20.0, 0.7, grau(10.0), 9.8)).unwrap();
    assert!(perto(plana, 11.713_240_371_477_058, 1e-12), "{plana}");
    assert!(perto(dez, 13.998_050_302_425_547, 1e-12), "{dez}");
    // o arredondamento da fonte (m/s e mph; 1 mph = 0,44704 m/s)
    assert_eq!((formato::arredondar(plana, 1), formato::arredondar(dez, 0)), ("11,7".into(), "14".into()));
    assert_eq!((formato::arredondar(plana / 0.447_04, 0), formato::arredondar(dez / 0.447_04, 0)), ("26".into(), "31".into()));
}

/// CV3. A GG1 com o raio dado (R 100,25 m, μ 0,7, e 0, g 9,81): 26,2376971169 m/s, nos bits da conta do contrato
/// escrita na ordem da guinada (`raiz(g * R * num / den)`).
#[test]
fn cv3_raio_da_gg1() {
    let v = avaliar(&x(100.25, 0.7, 0.0, 9.81)).unwrap();
    assert!(perto(v, 26.237_697_116_934_633, 1e-12), "{v}");
    assert!(perto(3.6 * v, 94.455_709_62, 1e-10));
    let (mu, e, g, r) = (0.7_f64, mat::tan(0.0), 9.81_f64, 100.25_f64);
    let (num, den) = (mu + e, 1.0 - mu * e);
    assert_eq!(v.to_bits(), mat::raiz(g * r * num / den).to_bits());
}

/// CV3 contra a guinada de verdade: o `v` da GG1 (uma estação, C 20 m, M 0,5 m) e a `v_c` com R 100,25 m, nos bits.
#[test]
fn cv3_bit_a_bit_com_a_guinada() {
    let d = guinada::GuinadaV1.descricao();
    let f = Forma::nova(&d, &[(guinada::GRUPO, 1)]).unwrap();
    let mut xg = vec![f64::NAN; f.entradas().len()];
    (xg[guinada::X_MU], xg[guinada::X_E], xg[guinada::X_G], xg[guinada::X_ESTACOES], xg[guinada::X_ESTACOES + 1]) = (0.7, 0.0, 9.81, 20.0, 0.5);
    let mut yg = vec![f64::NAN; f.saidas().len()];
    guinada::GuinadaV1.avaliar(&f, &xg, &mut yg).unwrap();
    assert_eq!(yg[guinada::Y_V].to_bits(), avaliar(&x(100.25, 0.7, 0.0, 9.81)).unwrap().to_bits());
}

/// O sinal da superelevação (contrato-f4, (c), R 100,25 m, μ 0,7, g 9,81): plana 94,456 km/h; caída para dentro
/// (+5 %) 99,528, mais; caída para fora (−5 %) 89,468, menos. Em rampa e em grau, o mesmo sentido.
#[test]
fn sinal_da_superelevacao() {
    let kmh = |phi: f64| 3.6 * avaliar(&x(100.25, 0.7, phi, 9.81)).unwrap();
    let (plana, dentro, fora) = (kmh(0.0), kmh(rampa(5.0)), kmh(rampa(-5.0)));
    assert_eq!([plana, dentro, fora].map(|v| formato::arredondar(v, 3)), ["94,456", "99,528", "89,468"]);
    assert!(fora < plana && plana < dentro);
    assert!(kmh(grau(-3.0)) < plana && plana < kmh(grau(3.0)));
}

/// `μ + e ≤ 10⁻⁹` ou `1 − μ·e ≤ 10⁻⁹` → `aderencia_nao_positiva` (a mesma da guinada). O numerador cai no domínio
/// (μ 0,25 com −15°, GF1); o denominador só fora dele (μ 2 com 40°): `avaliar` não confere domínio, o motor sim.
#[test]
fn falha_sem_limite_de_aderencia() {
    assert_eq!(avaliar(&x(50.0, 0.25, -guinada::E_MAX_RAD, 9.81)), Err(Falha(falha::ADERENCIA_NAO_POSITIVA)));
    assert_eq!(avaliar(&x(50.0, 2.0, grau(40.0), 9.81)), Err(Falha(falha::ADERENCIA_NAO_POSITIVA)));
    assert!(avaliar(&x(50.0, 0.27, -guinada::E_MAX_RAD, 9.81)).is_ok());
    assert_eq!(CurvaV1.memoria(&forma(), &x(50.0, 0.25, -guinada::E_MAX_RAD, 9.81), &[1]), Err(Falha(falha::ADERENCIA_NAO_POSITIVA)));
}

/// `avaliar` pura (bits iguais em duas chamadas) e sem transcendente fora da fachada no arquivo do modelo.
#[test]
fn avaliar_pura_e_so_pela_fachada() {
    for xx in [x(20.0, 0.7, grau(10.0), 9.8), x(333.3, 1.02, rampa(-7.5), 9.80665)] {
        assert_eq!(avaliar(&xx).unwrap().to_bits(), avaliar(&xx).unwrap().to_bits());
    }
    let fonte = include_str!("modelos/curva.rs");
    for proibido in [".tan(", ".sqrt(", ".sin(", ".cos(", ".powf(", ".powi(", ".ln(", ".exp(", "libm::"] {
        assert!(!fonte.contains(proibido), "{proibido}");
    }
}

/// Sempre e só `atrito_transversal` e `curva_sem_tombamento` (fecho F4, pendência 6; os de C1 vêm do `calculo`).
#[test]
fn avisos_do_modelo() {
    for xx in [x(20.0, 0.7, 0.0, 9.8), x(5.0, 0.1, grau(15.0), 9.7), x(10_000.0, 2.0, -guinada::E_MAX_RAD, 9.9)] {
        let (c, b) = (xx.to_vec(), vec![false; NE]);
        let lista = CurvaV1.avisos(&forma(), &ContextoAvisos { centrais: &c, sem_incerteza: &b, no_padrao: &b });
        assert_eq!(lista.iter().map(|a| a.codigo.as_str()).collect::<Vec<_>>(), [codigo::ATRITO_TRANSVERSAL, codigo::CURVA_SEM_TOMBAMENTO]);
    }
}

/// Verificação final F4 (decisão 1): o texto da curva separa o que o TRL mediu (marcas de guinada) da curva, em que
/// o sentido do erro não foi medido; não afirma o sentido na curva.
#[test]
fn vf_atrito_transversal_na_curva_separa_fonte_de_extensao() {
    let t = crate::reconstrucao::avisos::texto_pdf_no_modelo(codigo::ATRITO_TRANSVERSAL, Some(curva::ID));
    assert_eq!(
        t,
        "A conta usa o coeficiente de atrito pneu–pavimento adotado como o atrito lateral disponível na curva. Os valores da biblioteca do programa vêm de tabelas de frenagem, que não dizem se o ensaio foi com as rodas travadas ou com ABS, e não medem a aderência lateral disponível. Nos ensaios de marcas de guinada do TRL, a velocidade calculada com o coeficiente de deslizamento medido em frenagem ficou abaixo da velocidade medida, muitas vezes em mais de 10 %, e com o de pico ficou acima, por menos (Lambourn et al., 2007, p. 20 e 38). Esses ensaios mediram a velocidade de veículos em marcas de guinada; para a velocidade crítica de uma curva, o sentido do erro não foi medido."
    );
    for proibido in ["tende a", "curva admite", "subestima a velocidade crítica"] {
        assert!(!t.contains(proibido), "{proibido}");
    }
}

// ---------------------------------------------------------------------------
// Memória (D-R)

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

/// CV1 com `casas` 2 (o L1: 42,17 km/h): os textos exatos dos dois passos; e com e negativo, o parêntese.
#[test]
fn memoria_de_cv1() {
    let p = CurvaV1.memoria(&forma(), &x(20.0, 0.7, 0.0, 9.8), &[2]).unwrap();
    let campos: Vec<[&str; 6]> = p.iter().map(|p| [&*p.simbolo, &*p.descricao, &*p.expressao, &*p.substituido, &*p.resultado, &*p.typst]).collect();
    assert_eq!(
        campos,
        [
            [
                "v_c",
                "Velocidade crítica da curva",
                "v_c = √(g·R·(μ + e)/(1 − μ·e))",
                "v_c = √(9,8 × 20 × (0,7 + 0)/(1 − 0,7 × 0))",
                "11,7132 m/s",
                r#"v_c = sqrt(g R (mu + e) / (1 - mu e)) = sqrt("9,8" times "20" times ("0,7" + "0") / (1 - "0,7" times "0")) = "11,7132 m/s""#,
            ],
            ["v_c", "Velocidade crítica da curva", "v_c [km/h] = 3,6·v_c [m/s]", "v_c = 3,6 × 11,7132", "42,17 km/h", r#"v_c = "3,6" times "11,7132" = "42,17 km/h""#],
        ]
    );
    let p = CurvaV1.memoria(&forma(), &x(100.25, 0.7, rampa(-4.0), 9.81), &[1]).unwrap();
    assert_eq!(p[0].substituido, format!("v_c = √(9,81 × 100,25 × (0,7 + ({MENOS}0,04))/(1 − 0,7 × ({MENOS}0,04)))"));
    assert!(p[0].typst.contains(&format!(r#"("0,7" + ("{MENOS}0,04")) / (1 - "0,7" times ("{MENOS}0,04"))"#)), "{}", p[0].typst);
    // GG3 da guinada com o raio dado: 90,45958803 km/h
    assert_eq!(p[1].resultado, "90,5 km/h");
}

/// D-R numa grade (R de 5 a 10 000 m, μ de 0,1 a 2, φ de −15° a 15°, g de 9,7 a 9,9, casas 0, 1, 2, 4 e 6): cada passo
/// refeito com os operandos impressos, arredondado às casas impressas, fica a ±1 na última; os operandos são os de
/// `formato::memoria` (e = tan φ com seis significativos); o resultado de um passo é o operando do seguinte; o
/// impresso é o valor exato arredondado; as casas nunca passam das pedidas.
#[test]
fn memoria_fecha_na_calculadora() {
    let raios = [5.0, 12.5, 20.0, 57.404, 100.25, 333.3, 1000.0, 10_000.0];
    let atritos = [0.1, 0.25, 0.5, 0.7, 0.75, 1.02, 1.5, 2.0];
    let graus = [-15.0, -10.0, -2.290_610_042_638_521, 0.0, 1.718, 5.0, 10.0, 15.0];
    let (mut casos, mut passos, mut diferem, mut menos_casas, mut recusados) = (0_u32, 0_u32, [0_u32; 2], [0_u32; 2], 0_u32);
    for r in raios {
        for mu in atritos {
            for gr in graus {
                for g in [9.7, 9.806_65, 9.81, 9.9] {
                    let xx = x(r, mu, grau(gr), g);
                    let Ok(c) = conta(&xx) else {
                        recusados += 1;
                        continue;
                    };
                    for pedidas in [0, 1, 2, 4, 6] {
                        let onde = format!("R {r}, μ {mu}, {gr}°, g {g}, casas {pedidas}");
                        let p = CurvaV1.memoria(&forma(), &xx, &[pedidas]).unwrap();
                        let [p1, p2] = &p[..] else { panic!("{onde}: {} passos", p.len()) };
                        let [ng, nr, nmu, ne, um, nmu2, ne2] = numeros(&p1.substituido)[..] else { panic!("{onde}: {}", p1.substituido) };
                        let impressos = [g, r, mu, c.e].map(formato::memoria);
                        assert_eq!([ng, nr, nmu, ne], [&impressos[0], &impressos[1], &impressos[2], &impressos[3]].map(String::as_str), "{onde}");
                        assert_eq!((um, nmu2, ne2), ("1", nmu, ne), "{onde}");
                        let v = sem(&p1.resultado, " m/s");
                        assert_eq!(numeros(&p2.substituido), ["3,6", v.as_str()], "{onde}");
                        let (g_, r_, mu_, e_) = (le(ng), le(nr), le(nmu), le(ne));
                        let refeitos = [(g_ * r_ * (mu_ + e_) / (1.0 - mu_ * e_)).sqrt(), 3.6 * le(&v)];
                        let impressos = [v.clone(), sem(&p2.resultado, " km/h")];
                        let exatos = [c.v, grandeza::de_si(Unidade::KmH, c.v)];
                        let tetos = [formato::casas_significativas(c.v, 6), pedidas];
                        for k in 0..2 {
                            let n = casas_de(&impressos[k]);
                            assert!(n <= tetos[k], "{onde}: passo {} com {n} casas", k + 1);
                            assert_eq!(le(&impressos[k]), le(&formato::arredondar(exatos[k], n)), "{onde}: passo {}", k + 1);
                            let u = ((le(&formato::arredondar(refeitos[k], n)) - le(&impressos[k])).abs() * 10_f64.powi(n)).round() as u32;
                            assert!(u <= 1, "{onde}: passo {} refeito {} × {}", k + 1, refeitos[k], impressos[k]);
                            diferem[k] += u32::from(u > 0);
                            menos_casas[k] += u32::from(k == 1 && n < tetos[k]);
                            passos += 1;
                        }
                    }
                    casos += 1;
                }
            }
        }
    }
    let medido = format!("{casos} casos ({recusados} sem aderência); {passos} passos; última casa refeita difere em {diferem:?}; com menos casas que as pedidas em {menos_casas:?}");
    println!("memoria_fecha_na_calculadora (curva): {medido}");
    assert!(casos > 1500 && recusados > 0, "{medido}");
    // a grade passa por casos que a regra corta (6 casas pedidas em km/h)
    assert!(menos_casas[1] > 100, "{medido}");
}

/// Cada `typst` da memória (CV1, CV2, e negativo, raio grande) e a fórmula do modelo compilam no gerador do relatório,
/// em PDF comum e em PDF/A-2b, sem aviso; os números aparecem no texto extraído.
#[test]
fn typst_da_memoria_compila_no_relatorio() {
    use crate::relatorio_pdf::{self, Entrada, Modelo as ModeloPdf};
    let desc = CurvaV1.descricao();
    let mut equacoes = vec![serde_json::json!({ "typst": desc.formula_typst, "alt": desc.formula })];
    let casos = [x(20.0, 0.7, 0.0, 9.8), x(20.0, 0.7, grau(10.0), 9.8), x(100.25, 0.7, rampa(-4.0), 9.81), x(10_000.0, 2.0, grau(15.0), 9.9)];
    for xx in &casos {
        for p in CurvaV1.memoria(&forma(), xx, &[1]).unwrap() {
            equacoes.push(serde_json::json!({ "typst": p.typst, "alt": format!("{} = {}", p.substituido, p.resultado) }));
        }
    }
    assert_eq!(equacoes.len(), 1 + 2 * casos.len());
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
    for t in ["11,7132 m/s", "42,2 km/h", "13,9981", "0,176327", &format!("{MENOS}0,04"), "90,5 km/h"] {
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

fn calcular_com(id: &str, entradas: &[EntradaVinculada], n: u32, semente: u64, achar: Achar) -> ResultadoCalculo {
    let cfg = ConfigCalculo { n, semente, condicoes: vec![], correlacoes: vec![] };
    let p = PedidoCalculo { modelo_id: id, modelo_versao: 1, entradas, cenarios: &[], config: &cfg };
    let c = calculo::calcular_com(&p, &ctx(), achar, motor::resolver).unwrap();
    assert_eq!(c.estado, EstadoCalculo::Calculado, "{id}: {:?}", c.problemas);
    c.resultado.unwrap()
}

fn calcular(id: &str, entradas: &[EntradaVinculada], n: u32, semente: u64) -> ResultadoCalculo {
    calcular_com(id, entradas, n, semente, modelos::achar)
}

/// μ da entrada de biblioteca da fixture (U(0,7; 0,8), "Fixture · asfalto seco", grandeza `atrito_pneu_pavimento`).
fn mu_da_biblioteca() -> (Distribuicao, Procedencia) {
    let e: EntradaVinculada = serde_json::from_value(ler("calculo-forma.json")["entradas"][1].clone()).unwrap();
    assert_eq!(e.chave, "mu");
    let Procedencia::Biblioteca(b) = &e.procedencia else { panic!() };
    assert_eq!(b.entrada.grandeza, frenagem::BIB_ATRITO);
    (e.distribuicao, e.procedencia)
}

/// A curva: R informado, μ da biblioteca, e no padrão (plana) ou informado em rampa, g no padrão.
fn curva_doc(r: Distribuicao, e: Option<Distribuicao>) -> Vec<EntradaVinculada> {
    let (mu_d, mu_p) = mu_da_biblioteca();
    vec![
        ev("r", 0, Unidade::M, r, informado("Projeto da via")),
        ev("mu", 0, Unidade::Adim, mu_d, mu_p),
        match e {
            Some(d) => ev("e", 0, Unidade::RampaPct, d, informado("Levantamento")),
            None => ev("e", 0, Unidade::RampaPct, fixo(0.0), Procedencia::Padrao),
        },
        ev("g", 0, Unidade::MS2, fixo(9.81), Procedencia::Padrao),
    ]
}

/// Gerador próprio do teste (splitmix64), independente do motor: uniforme em [0, 1) e normal por Box–Muller.
struct Sorteio(u64);

impl Sorteio {
    fn u(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        ((z ^ (z >> 31)) >> 11) as f64 / (1u64 << 53) as f64
    }
    fn normal(&mut self, m: f64, s: f64) -> f64 {
        let (a, b) = (1.0 - self.u(), self.u());
        m + s * (-2.0 * a.ln()).sqrt() * (2.0 * std::f64::consts::PI * b).cos()
    }
}

/// Percentil por posição na amostra ordenada e o erro-padrão dele, √(p(1 − p)/N)/f, com a densidade f contada numa
/// janela de ±0,1 desvio em volta.
fn percentil_e_erro(v: &[f64], p: f64) -> (f64, f64) {
    let n = v.len() as f64;
    let q = v[(p * n) as usize];
    let media = v.iter().sum::<f64>() / n;
    let desvio = (v.iter().map(|x| (x - media) * (x - media)).sum::<f64>() / n).sqrt();
    let h = 0.1 * desvio;
    let dentro = v.iter().filter(|x| (**x - q).abs() <= h).count() as f64;
    (q, (p * (1.0 - p) / n).sqrt() / (dentro / (2.0 * h * n)))
}

/// Ponta a ponta com incerteza (N 200 000, semente fixa): R N(100,25; 1) m, μ U(0,7; 0,8) da biblioteca, e N(4 %;
/// 0,5 %) informado. Central = f(x̄) nos bits da conta; percentis 2,5 e 97,5 contra um Monte Carlo por fora (outro
/// gerador), |z| < 4 com o erro-padrão dos dois percentis; destaque "crítica …" com e sem incerteza; frase com a
/// premissa do método e, com e no padrão, a da pista plana, sem "veículo" nem "acima" nem as palavras proibidas; os
/// avisos do modelo no resultado.
#[test]
fn ponta_a_ponta_com_incerteza() {
    const N: usize = 200_000;
    let desc = CurvaV1.descricao();
    let r = calcular(curva::ID, &curva_doc(normal(100.25, 1.0), Some(normal(4.0, 0.5))), N as u32, 20_261_127);
    let s = calculo::saida_principal(calculo::cenario_base(&r).unwrap(), &desc).unwrap();
    let central = grandeza::de_si(Unidade::KmH, conta(&x(100.25, 0.75, rampa(4.0), 9.81)).unwrap().v);
    assert_eq!(s.central.v.to_bits(), central.to_bits(), "{} × {central}", s.central.v);
    // por fora
    let mut sorteio = Sorteio(20_261_127);
    let mut v: Vec<f64> = (0..N)
        .map(|_| {
            let (rr, mu, e) = (sorteio.normal(100.25, 1.0), 0.7 + 0.1 * sorteio.u(), sorteio.normal(4.0, 0.5) / 100.0);
            3.6 * (9.81 * rr * (mu + e) / (1.0 - mu * e)).sqrt()
        })
        .collect();
    v.sort_by(f64::total_cmp);
    for (p, programa) in [(0.025, s.percentis.p2_5.v), (0.975, s.percentis.p97_5.v)] {
        let (q, se) = percentil_e_erro(&v, p);
        let z = (programa - q) / (se * 2.0_f64.sqrt());
        println!("curva p{p}: programa {programa:.4}, por fora {q:.4} km/h, z {z:.2}");
        assert!(z.abs() < 4.0, "p{p}: {programa} × {q} (z {z})");
    }
    let destaque = calculo::destaque(&r, &desc).unwrap();
    assert!(destaque.starts_with("crítica ") && destaque.contains(" km/h · "), "{destaque}");
    let inicio = format!("Admitidas as entradas e as distribuições do relatório de cálculo anexo, tratadas como independentes, {PREMISSA_CURVA}, estima-se a velocidade crítica da curva, a maior com que ela pode ser percorrida sem derrapagem com esse atrito");
    assert!(r.conclusao.starts_with(&inicio), "{}", r.conclusao);
    assert!(r.conclusao.ends_with("(simulação de Monte Carlo, 200.000 iterações)."), "{}", r.conclusao);
    let r_plana = calcular(curva::ID, &curva_doc(normal(100.25, 1.0), None), 20_000, 20_261_128);
    assert!(r_plana.conclusao.contains(&format!(", e {}, {PREMISSA_CURVA}, estima-se ", guinada::PREMISSA_PLANA)), "{}", r_plana.conclusao);
    for c in [&r.conclusao, &r_plana.conclusao] {
        let minusculo = c.to_lowercase();
        for proibida in ["veículo", "acima", "confiança", "certeza", "comprovad", "culpa", "causa"] {
            assert!(!minusculo.contains(proibida), "{proibida}: {c}");
        }
    }
    for res in [&r, &r_plana] {
        assert!(res.avisos.iter().any(|a| a.codigo == codigo::CURVA_SEM_TOMBAMENTO) && res.avisos.iter().any(|a| a.codigo == codigo::ATRITO_TRANSVERSAL));
        assert!(res.avisos.iter().all(|a| ![codigo::PREMISSAS_DA_GUINADA, codigo::RAIO_DA_MARCA].contains(&a.codigo.as_str())));
    }
    // sem incerteza: forma 4 e o destaque só com o central (CV1 é 42,17 km/h, L1)
    let fixos = vec![
        ev("r", 0, Unidade::M, fixo(20.0), informado("Projeto da via")),
        ev("mu", 0, Unidade::Adim, fixo(0.7), informado("Ensaio")),
        ev("e", 0, Unidade::RampaPct, fixo(0.0), Procedencia::Padrao),
        ev("g", 0, Unidade::MS2, fixo(9.8), informado("Fonte do caso")),
    ];
    let r0 = calcular(curva::ID, &fixos, 1000, 7);
    assert_eq!(calculo::destaque(&r0, &desc).as_deref(), Some("crítica 42,17 km/h"));
    let inicio0 = format!("Admitidos os valores do relatório de cálculo anexo, sem incerteza informada, e {}, {PREMISSA_CURVA}, calcula-se a velocidade crítica da curva, a maior com que ela pode ser percorrida sem derrapagem com esse atrito", guinada::PREMISSA_PLANA);
    assert!(r0.conclusao.starts_with(&inicio0) && r0.conclusao.ends_with(" em 42,17 km/h."), "{}", r0.conclusao);
    // a guinada (a fixture da F4) não leva o prefixo
    let g: CalculoDoc = serde_json::from_value(ler("f4-guinada-forma.json")).unwrap();
    let dg = calculo::destaque(g.resultado.as_ref().unwrap(), &guinada::GuinadaV1.descricao()).unwrap();
    assert!(!dg.contains(calculo::DESTAQUE_CURVA), "{dg}");
}

/// Contrato-f4, (i): "… sem derrapagem com esse atrito, em …" (com a vírgula; sem ela, "com esse atrito em 42,17 km/h"
/// lê-se como atrito a 42,17 km/h). `conclusao::frase_com_sentido` (compartilhado) escreve "{frase} em {valor}".
#[test]
fn frase_da_curva_com_a_virgula_do_contrato() {
    let fixos = vec![
        ev("r", 0, Unidade::M, fixo(20.0), informado("Projeto da via")),
        ev("mu", 0, Unidade::Adim, fixo(0.7), informado("Ensaio")),
        ev("e", 0, Unidade::RampaPct, fixo(0.0), Procedencia::Padrao),
        ev("g", 0, Unidade::MS2, fixo(9.8), informado("Fonte do caso")),
    ];
    let r0 = calcular(curva::ID, &fixos, 1000, 7);
    assert_eq!(
        r0.conclusao,
        format!("Admitidos os valores do relatório de cálculo anexo, sem incerteza informada, e {}, {PREMISSA_CURVA}, calcula-se a velocidade crítica da curva, a maior com que ela pode ser percorrida sem derrapagem com esse atrito, em 42,17 km/h.", guinada::PREMISSA_PLANA)
    );
}

/// A `v_c` não é oferecida a outro cálculo (`ponte::saidas_de`, que o `medidas_impl` usa, como o ΔV), a leitura dela é
/// recusada (`procedencia_invalida`), e um documento com a cópia dela como `v_f` de uma frenagem não calcula.
#[test]
fn velocidade_critica_fora_das_medidas_oferecidas() {
    let entradas = curva_doc(normal(100.25, 1.0), None);
    let r = calcular(curva::ID, &entradas, 2000, 11);
    let mut doc: CalculoDoc = serde_json::from_value(ler("f3-momentum-forma.json")).unwrap();
    (doc.modelo_id, doc.modelo_versao, doc.entradas, doc.resultado, doc.estado) = (curva::ID.into(), 1, entradas.clone(), Some(r.clone()), EstadoCalculo::Calculado);
    assert!(calculo::cenario_base(&r).unwrap().saidas.iter().any(|s| s.chave == "v_c"));
    assert!(ponte::saidas_de(&doc).is_empty());
    let agora = chrono::Utc.with_ymd_and_hms(2026, 11, 27, 6, 0, 0).unwrap();
    let erro = ponte::de_calculo(&doc, "v_c", 0, agora).err().expect("leitura da v_c recusada").to_string();
    assert!(erro.contains(codigo::PROCEDENCIA_INVALIDA), "{erro}");
    let mut c = copia("Curva", curva::ID, entradas, 12, modelos::achar);
    c.saida = "v_c".into();
    let (mu_d, mu_p) = mu_da_biblioteca();
    let f = vec![
        ev("d", 0, Unidade::M, normal(20.0, 0.2), informado("Trena")),
        ev("mu", 0, Unidade::Adim, mu_d, mu_p),
        ev("eta", 0, Unidade::Pct, fixo(100.0), Procedencia::Padrao),
        ev("theta", 0, Unidade::RampaPct, fixo(0.0), Procedencia::Padrao),
        ev("v_f", 0, Unidade::MS, Distribuicao::Encadeada, Procedencia::Calculo(c)),
        ev("g", 0, Unidade::MS2, fixo(9.81), Procedencia::Padrao),
    ];
    let cfg = ConfigCalculo { n: 1000, semente: 13, condicoes: vec![], correlacoes: vec![] };
    let p = calculo::validar(&PedidoCalculo { modelo_id: frenagem::ID, modelo_versao: 1, entradas: &f, cenarios: &[], config: &cfg }, &ctx());
    assert!(p.iter().any(|a| a.codigo == codigo::ORIGEM_INVALIDA && a.chave.as_deref() == Some("v_f")), "{p:?}");
}

// ---------------------------------------------------------------------------
// O sentido da mesma grandeza, (f)

/// A cópia de um cálculo de origem como a persistência a faz (como em `m4_testes`).
fn copia(titulo: &str, id: &str, entradas: Vec<EntradaVinculada>, semente: u64, achar: Achar) -> ProcCalculo {
    let r = calcular_com(id, &entradas, 1000, semente, achar);
    let base = calculo::cenario_base(&r).unwrap();
    let ciencias = r
        .avisos
        .iter()
        .filter(|a| a.nivel == Nivel::Pericial && a.origem.is_none())
        .map(|a| Ciencia { codigo: a.codigo.clone(), chave: a.chave.clone(), item: a.item, n: a.n, ciente_em: "2026-11-27T06:00:00Z".into() })
        .collect();
    ProcCalculo {
        calculo_id: Uuid::from_u128(u128::from(semente)),
        titulo: titulo.into(),
        saida: "v".into(),
        item: 0,
        revisao: 1,
        modelo_id: id.into(),
        modelo_versao: 1,
        semente,
        entradas,
        resumo: base.entradas.clone(),
        avisos: r.avisos.clone(),
        ciencias,
        lido_em: chrono::Utc.with_ymd_and_hms(2026, 11, 27, 6, 0, 0).unwrap(),
    }
}

/// Uma cópia de origem só com o modelo (para a função direta; as entradas dão a recursão).
fn so_modelo(id: &str, entradas: Vec<EntradaVinculada>) -> ProcCalculo {
    ProcCalculo {
        calculo_id: Uuid::nil(),
        titulo: id.into(),
        saida: "v".into(),
        item: 0,
        revisao: 1,
        modelo_id: id.into(),
        modelo_versao: 1,
        semente: 1,
        entradas,
        resumo: vec![],
        avisos: vec![],
        ciencias: vec![],
        lido_em: chrono::Utc.with_ymd_and_hms(2026, 11, 27, 6, 0, 0).unwrap(),
    }
}

fn de_calculo(chave: &str, item: u32, c: ProcCalculo) -> EntradaVinculada {
    ev(chave, item, Unidade::MS, Distribuicao::Encadeada, Procedencia::Calculo(c))
}

/// Guinada e curva crescem com a grandeza comum (`(1 + e²)/(1 − μ·e)² > 0`); o momentum não; a recursão continua:
/// uma frenagem cuja `v_f` vem de uma guinada cresce, a que vem de um momentum não.
#[test]
fn guinada_e_curva_crescem() {
    use calculo::passa_por_modelo_que_nao_cresce as nao_cresce;
    for id in [frenagem::ID, trechos::ID, guinada::ID, curva::ID] {
        assert!(!nao_cresce(&so_modelo(id, vec![])), "{id}");
    }
    assert!(nao_cresce(&so_modelo(col::ID, vec![])));
    let filho = |neto: &str| so_modelo(frenagem::ID, vec![de_calculo("v_f", 0, so_modelo(neto, vec![]))]);
    assert!(!nao_cresce(&filho(guinada::ID)));
    assert!(nao_cresce(&filho(col::ID)));
    // a derivada do contrato, em diferença finita, numa grade do domínio (μ 0,05–2, φ ±15°): sempre positiva
    for mu in [0.05, 0.3, 0.7, 1.0, 1.5, 2.0] {
        for gr in [-15.0, -5.0, 0.0, 5.0, 15.0] {
            let v = |m: f64| conta(&x(50.0, m, grau(gr), 9.81)).map(|c| c.v);
            if let (Ok(a), Ok(b)) = (v(mu), v(mu + 1e-6)) {
                assert!(b > a, "μ {mu}, {gr}°");
            }
        }
    }
}

/// A guinada de teste: a descrição de verdade e a conta de (d) (uma estação; o M5 constrói a de verdade). Só para o
/// sentido da mesma grandeza enquanto o `avaliar` da guinada não existe.
struct GuinadaDeTeste;

static GUINADA_DE_TESTE: GuinadaDeTeste = GuinadaDeTeste;

impl Modelo for GuinadaDeTeste {
    fn descricao(&self) -> DescricaoModelo {
        guinada::GuinadaV1.descricao()
    }
    fn avaliar(&self, _forma: &Forma, x: &[f64], y: &mut [f64]) -> Result<(), Falha> {
        let (mu, e, g, c, m) = (x[guinada::X_MU], mat::tan(x[guinada::X_E]), x[guinada::X_G], x[guinada::X_ESTACOES], x[guinada::X_ESTACOES + 1]);
        let r = c * c / (8.0 * m) + m / 2.0;
        let v = mat::raiz(g * r * (mu + e) / (1.0 - mu * e));
        (y[guinada::Y_V], y[guinada::Y_ESTACOES], y[guinada::Y_ESTACOES + 1]) = (v, r, v);
        Ok(())
    }
    fn memoria(&self, _forma: &Forma, _x: &[f64], _casas: &[i32]) -> Result<Vec<PassoMemoria>, Falha> {
        Ok(vec![])
    }
    fn avisos(&self, _forma: &Forma, _ctx: &ContextoAvisos) -> Vec<Aviso> {
        vec![]
    }
}

fn achar_com_guinada_de_teste(id: &str, versao: u32) -> Option<&'static dyn Modelo> {
    if id == guinada::ID && versao == 1 {
        Some(&GUINADA_DE_TESTE)
    } else {
        modelos::achar(id, versao)
    }
}

/// Uma estação (C 20 ± 0,05 m, M 50 ± 1,3 cm), μ da biblioteca, pista plana.
fn guinada_doc() -> Vec<EntradaVinculada> {
    let (mu_d, mu_p) = mu_da_biblioteca();
    vec![
        ev("mu", 0, Unidade::Adim, mu_d, mu_p),
        ev("e", 0, Unidade::RampaPct, fixo(0.0), Procedencia::Padrao),
        ev("g", 0, Unidade::MS2, fixo(9.81), Procedencia::Padrao),
        ev("c", 0, Unidade::M, normal(20.0, 0.05), informado("Trena")),
        ev("m", 0, Unidade::Cm, normal(50.0, 1.3), informado("Trena")),
    ]
}

fn frenagem_doc(d: f64) -> Vec<EntradaVinculada> {
    let (mu_d, mu_p) = mu_da_biblioteca();
    vec![
        ev("d", 0, Unidade::M, normal(d, 0.2), informado("Trena")),
        ev("mu", 0, Unidade::Adim, mu_d, mu_p),
        ev("eta", 0, Unidade::Pct, fixo(100.0), Procedencia::Padrao),
        ev("theta", 0, Unidade::RampaPct, fixo(0.0), Procedencia::Padrao),
        ev("v_f", 0, Unidade::KmH, fixo(0.0), Procedencia::Padrao),
        ev("g", 0, Unidade::MS2, fixo(9.81), Procedencia::Padrao),
    ]
}

/// (f): a velocidade de uma guinada e a de uma frenagem do mesmo pavimento (o mesmo μ da biblioteca) como `v_s` dos
/// dois veículos de um momentum alinhado → `mesma_grandeza_nas_origens` nos dois e a oração com o sentido pelos sinais
/// (os dois coeficientes positivos: mais estreito), não "indeterminado". Medido por fora: o v₁ com o μ sorteado uma vez
/// (o correto, se for o mesmo pavimento) tem intervalo mais largo que com o μ sorteado em cada origem (o que o
/// encadeamento faz), e a largura do programa é a do separado.
fn sentido_com_guinada_e_frenagem(achar: Achar) {
    const N: usize = 200_000;
    let g = 9.81;
    let mut s = Sorteio(20_261_129);
    let (mut comum, mut separado) = (Vec::with_capacity(N), Vec::with_capacity(N));
    for _ in 0..N {
        let (m1, m2) = (s.normal(1500.0, 15.0), s.normal(1200.0, 12.0));
        let (c, m, d) = (s.normal(20.0, 0.05), s.normal(0.5, 0.013), s.normal(17.0, 0.2));
        let (mu, mu_a, mu_b) = (0.7 + 0.1 * s.u(), 0.7 + 0.1 * s.u(), 0.7 + 0.1 * s.u());
        let r = c * c / (8.0 * m) + m / 2.0;
        let v1 = |ma: f64, mb: f64| 3.6 * (m1 * (g * r * ma).sqrt() + m2 * (2.0 * g * d * mb).sqrt()) / m1;
        comum.push(v1(mu, mu));
        separado.push(v1(mu_a, mu_b));
    }
    let largura = |mut v: Vec<f64>| {
        v.sort_by(f64::total_cmp);
        let n = v.len() as f64;
        v[(0.975 * n) as usize] - v[(0.025 * n) as usize]
    };
    let (lc, ls) = (largura(comum), largura(separado));
    let a = copia("Guinada do 1", guinada::ID, guinada_doc(), 901, achar);
    let b = copia("Frenagem do 2", frenagem::ID, frenagem_doc(17.0), 902, achar);
    let topo = vec![
        ev("v_2", 0, Unidade::KmH, fixo(0.0), Procedencia::Padrao),
        ev("m", 0, Unidade::Kg, normal(1500.0, 15.0), informado("Documento do veículo")),
        de_calculo("v_s", 0, a),
        ev("m", 1, Unidade::Kg, normal(1200.0, 12.0), informado("Documento do veículo")),
        de_calculo("v_s", 1, b),
    ];
    let r = calcular_com(col::ID, &topo, N as u32, 20_261_127, achar);
    let marcadas: Vec<(String, u32)> = r.avisos.iter().filter(|a| a.codigo == codigo::MESMA_GRANDEZA_NAS_ORIGENS).map(|a| (a.chave.clone().unwrap(), a.item.unwrap())).collect();
    assert_eq!(marcadas, [("v_s".to_string(), 0), ("v_s".to_string(), 1)]);
    let sp = calculo::saida_principal(calculo::cenario_base(&r).unwrap(), &col::MomentumColinearV1.descricao()).unwrap();
    let lp = sp.percentis.p97_5.v - sp.percentis.p2_5.v;
    println!("sentido guinada + frenagem: comum {lc:.4}, separado {ls:.4} km/h (razão {:.4}); programa {lp:.4} km/h", ls / lc);
    assert!(ls / lc < 0.95, "{lc} {ls}");
    assert!(perto(lp, ls, 0.02), "programa {lp} × separado {ls}");
    let oracao = format!("{PREFIXO_MESMA_GRANDEZA}o intervalo fica mais estreito que o correto (incerteza subestimada).");
    assert!(r.conclusao.ends_with(&oracao), "{}", r.conclusao);
}

#[test]
fn sentido_com_guinada_e_frenagem_nas_origens() {
    sentido_com_guinada_e_frenagem(achar_com_guinada_de_teste);
}

#[test]
fn sentido_com_a_guinada_de_verdade() {
    sentido_com_guinada_e_frenagem(modelos::achar);
}

// ---------------------------------------------------------------------------
// Revisão M6

/// Uma frenagem do mesmo μ da biblioteca com a `v_f` dada (padrão 0 ou de outro cálculo).
fn frenagem_com_vf(d: f64, vf: Option<ProcCalculo>) -> Vec<EntradaVinculada> {
    let mut f = frenagem_doc(d);
    if let Some(c) = vf {
        f[4] = de_calculo("v_f", 0, c);
    }
    f
}

/// Revisão: a `v_c` recusada também dois níveis abaixo (a cópia de uma frenagem cuja `v_f` foi trocada à mão pela
/// cópia de uma curva) e com o `modelo_id` da cópia trocado para a guinada (a saída `v_c` não existe lá). Controle:
/// a mesma árvore com a frenagem de verdade no fundo passa.
#[test]
fn revisao_vc_recusada_em_qualquer_nivel() {
    let validar = |f: &[EntradaVinculada]| {
        let cfg = ConfigCalculo { n: 1000, semente: 31, condicoes: vec![], correlacoes: vec![] };
        calculo::validar(&PedidoCalculo { modelo_id: frenagem::ID, modelo_versao: 1, entradas: f, cenarios: &[], config: &cfg }, &ctx())
    };
    let recusa = |p: &[Aviso]| p.iter().any(|a| a.codigo == codigo::ORIGEM_INVALIDA && a.chave.as_deref() == Some("v_f"));
    let fundo = copia("Frenagem anterior", frenagem::ID, frenagem_doc(9.0), 32, modelos::achar);
    let meio = copia("Frenagem do meio", frenagem::ID, frenagem_com_vf(12.0, Some(fundo)), 33, modelos::achar);
    let topo = frenagem_com_vf(17.0, Some(meio.clone()));
    assert!(!recusa(&validar(&topo)), "controle");
    let mut curva_copia = copia("Curva", curva::ID, curva_doc(normal(100.25, 1.0), None), 34, modelos::achar);
    curva_copia.saida = "v_c".into();
    let mut adulterado = meio.clone();
    adulterado.entradas[4] = de_calculo("v_f", 0, curva_copia.clone());
    assert!(recusa(&validar(&frenagem_com_vf(17.0, Some(adulterado)))));
    let mut outro_modelo = curva_copia;
    outro_modelo.modelo_id = guinada::ID.into();
    assert!(recusa(&validar(&frenagem_com_vf(17.0, Some(outro_modelo)))));
}

/// Revisão, (f): a guinada no NETO não deixa o sentido indeterminado (a frenagem do 1 com a `v_f` de uma guinada, ao
/// lado da frenagem do 2, as três com o mesmo μ); um momentum no neto, sim (o teste da F3 com a guinada no outro lado).
#[test]
fn revisao_sentido_com_guinada_ou_momentum_no_neto() {
    let achar = achar_com_guinada_de_teste;
    let topo = |vs0: ProcCalculo| {
        vec![
            ev("v_2", 0, Unidade::KmH, fixo(0.0), Procedencia::Padrao),
            ev("m", 0, Unidade::Kg, normal(1500.0, 15.0), informado("Documento do veículo")),
            de_calculo("v_s", 0, vs0),
            ev("m", 1, Unidade::Kg, normal(1200.0, 12.0), informado("Documento do veículo")),
            de_calculo("v_s", 1, copia("Frenagem do 2", frenagem::ID, frenagem_doc(17.0), 912, achar)),
        ]
    };
    let estreito = format!("{PREFIXO_MESMA_GRANDEZA}o intervalo fica mais estreito que o correto (incerteza subestimada).");
    let indeterminado = format!("{PREFIXO_MESMA_GRANDEZA}o intervalo pode ficar mais estreito ou mais largo que o correto.");
    let guinada = copia("Guinada do 1", guinada::ID, guinada_doc(), 910, achar);
    let filho = copia("Frenagem do 1 depois da guinada", frenagem::ID, frenagem_com_vf(8.0, Some(guinada)), 911, achar);
    let r = calcular_com(col::ID, &topo(filho), 20_000, 20_261_130, achar);
    assert!(r.conclusao.ends_with(&estreito), "{}", r.conclusao);
    let cl = vec![
        ev("v_2", 0, Unidade::KmH, fixo(0.0), Procedencia::Padrao),
        ev("m", 0, Unidade::Kg, normal(1500.0, 15.0), informado("Documento do veículo")),
        ev("v_s", 0, Unidade::KmH, normal(40.0, 1.0), informado("Vídeo")),
        ev("m", 1, Unidade::Kg, normal(1000.0, 10.0), informado("Documento do veículo")),
        ev("v_s", 1, Unidade::KmH, normal(60.0, 1.0), informado("Vídeo")),
    ];
    let mut neto = copia("Colisão alinhada anterior", col::ID, cl, 913, achar);
    neto.saida = "v_1".into();
    let filho = copia("Frenagem do 1 depois da colisão", frenagem::ID, frenagem_com_vf(8.0, Some(neto)), 914, achar);
    let r = calcular_com(col::ID, &topo(filho), 20_000, 20_261_130, achar);
    assert!(r.conclusao.ends_with(&indeterminado), "{}", r.conclusao);
}

/// Revisão: memória sem as casas da saída falha (como a guinada), não entra em pânico.
#[test]
fn revisao_memoria_sem_casas_falha() {
    assert_eq!(CurvaV1.memoria(&forma(), &x(20.0, 0.7, 0.0, 9.8), &[]), Err(Falha(codigo::ENTRADA_INVALIDA)));
}
