//! ΔV de dois veículos pela energia de deformação, colisão central (contrato-f5, (d)): `E = E₁ + E₂`,
//! `ΔV₁ = √(2·E·m₂/(m₁·(m₁ + m₂)))`, `ΔV₂ = √(2·E·m₁/(m₂·(m₁ + m₂)))` (CRASH3 Technical Manual, eqs. 2.18–2.19 e 2.30;
//! Johnson 2011, eq. 5 com γ = 1). Cada energia vem de um cálculo de energia (ou informada). Descrição pronta
//! (abertura); `avaliar`, `memoria`, `avisos` e `conta`: pacote M8.

use crate::models::reconstrucao::{
    Aviso, DescricaoGrupo, DescricaoModelo, DescricaoSaida, Dominio, Grandeza, IncertezaEsperada, NaturezaSaida, PapelSaida, PassoMemoria, TipoConclusao,
    TipoProcedencia, Unidade,
};

use crate::reconstrucao::avisos::{self, codigo, falha};
use crate::reconstrucao::modelo::{rotulo_da_saida, ContextoAvisos, Falha, Forma, Modelo};
use crate::reconstrucao::{formato, grandeza, mat};

use super::energia::{referencia_crash3, referencia_hicks};
use super::guinada::entrada;

pub const ID: &str = "delta_v_energia";
/// O mesmo grupo do momentum (a tela mostra "Veículo 1" e "Veículo 2").
pub const GRUPO: &str = "veiculo";
/// Entradas: `e` e `m` de cada veículo, nesta ordem (e₁, m₁, e₂, m₂). Saídas: ΔV₁ e ΔV₂.
pub const X_E1: usize = 0;
pub const X_M1: usize = 1;
pub const X_E2: usize = 2;
pub const X_M2: usize = 3;
pub const Y_DV1: usize = 0;
pub const Y_DV2: usize = 1;

pub struct DeltaVV1;

impl Modelo for DeltaVV1 {
    fn descricao(&self) -> DescricaoModelo {
        use TipoProcedencia::{Calculo, Informado};
        let v = Some(GRUPO);
        DescricaoModelo {
            id: ID.into(),
            versao: 1,
            pergunta: "severidade".into(),
            titulo: "Variação de velocidade · energia de deformação".into(),
            formula: "E = E₁ + E₂; ΔV₁ = √(2·E·m₂/(m₁·(m₁ + m₂))); ΔV₂ = √(2·E·m₁/(m₂·(m₁ + m₂)))".into(),
            formula_typst: r#"E = E_1 + E_2 \ Delta V_1 = sqrt((2 E m_2) / (m_1 (m_1 + m_2))) quad Delta V_2 = sqrt((2 E m_1) / (m_2 (m_1 + m_2)))"#.into(),
            entradas: vec![
                entrada(
                    "e",
                    "E",
                    "Energia de deformação",
                    Grandeza::Energia,
                    &[Unidade::Kj, Unidade::J],
                    Dominio { min: 0.0, max: 1.0e9, min_aberto: false, max_aberto: false },
                    None,
                    &[],
                    &[Calculo, Informado],
                    IncertezaEsperada::Sempre,
                    v,
                ),
                entrada(
                    "m",
                    "m",
                    "Massa",
                    Grandeza::Massa,
                    &[Unidade::Kg],
                    Dominio { min: 0.0, max: 60_000.0, min_aberto: true, max_aberto: false },
                    None,
                    &[],
                    &[Informado],
                    IncertezaEsperada::Sempre,
                    v,
                ),
            ],
            grupos: vec![DescricaoGrupo { chave: GRUPO.into(), rotulo: "Veículo".into(), min: 2, max: 2, tipos: vec![] }],
            saidas: vec![DescricaoSaida {
                chave: "dv".into(),
                simbolo: "Δv".into(),
                rotulo: "Variação de velocidade (ΔV)".into(),
                grandeza: Grandeza::Velocidade,
                unidade: Unidade::KmH,
                papel: PapelSaida::Principal,
                natureza: NaturezaSaida::Estimativa,
                frase: "a variação de velocidade do veículo na colisão".into(),
                grupo: Some(GRUPO.into()),
            }],
            referencias: vec![referencia_crash3(), referencia_hicks()],
            conclusao: TipoConclusao::DeltaV,
        }
    }

    /// `y[Y_DV1]`, `y[Y_DV2]`; `E₁ + E₂ ≤ 0` → `Falha(energia_nao_positiva)` (M8).
    fn avaliar(&self, forma: &Forma, x: &[f64], y: &mut [f64]) -> Result<(), Falha> {
        let c = conta(forma, x)?;
        y[Y_DV1] = c.dv1;
        y[Y_DV2] = c.dv2;
        Ok(())
    }

    /// Os cinco passos de (d): E (J), ΔV₁ e ΔV₂ em m/s, os dois em km/h. Cada resultado com seis significativos (o
    /// km/h com `casas[Y_DV*]`), menos as casas que a conta refeita com os operandos impressos não sustenta (a regra
    /// do momentum: fecha na calculadora a ±1 na última casa).
    fn memoria(&self, forma: &Forma, x: &[f64], casas: &[i32]) -> Result<Vec<PassoMemoria>, Falha> {
        let c = conta(forma, x)?;
        let ler = |i: usize| x[forma.comum(i)];
        let m = formato::memoria;
        let (e1, m1, e2, m2) = (m(ler(X_E1)), m(ler(X_M1)), m(ler(X_E2)), m(ler(X_M2)));
        let [e1v, m1v, e2v, m2v] = [&e1, &m1, &e2, &m2].map(|t| le(t));

        let et = arredondado(c.et, fecham(c.et, e1v + e2v, formato::casas_significativas(c.et, 6)));
        let etv = le(&et);
        let s = m1v + m2v;
        let dv1 = arredondado(c.dv1, fecham(c.dv1, mat::raiz(2.0 * etv * m2v / (m1v * s)), formato::casas_significativas(c.dv1, 6)));
        let dv2 = arredondado(c.dv2, fecham(c.dv2, mat::raiz(2.0 * etv * m1v / (m2v * s)), formato::casas_significativas(c.dv2, 6)));
        let kmh = |e: f64, t: &str, j: usize| {
            let e = grandeza::de_si(Unidade::KmH, e);
            formato::arredondar(e, fecham(e, 3.6 * le(t), casas[j]))
        };
        let (dv1_k, dv2_k) = (kmh(c.dv1, &dv1, Y_DV1), kmh(c.dv2, &dv2, Y_DV2));

        let d = self.descricao();
        let ms = |t: &str| formato::com_unidade(t, Unidade::MS);
        let km = |t: &str| formato::com_unidade(t, Unidade::KmH);
        let q = |t: &str| format!("\"{t}\"");
        // uma linha para a fórmula, outra para a substituição e outra para o resultado (alinhadas no "="), como no momentum
        let em_linhas = |s: &str, typst: &str, resultado: &str| match typst.split_once(" = ") {
            Some((formula, substituido)) => format!("{s} &= {formula} \\ &= {substituido} \\ &= \"{resultado}\""),
            None => format!("{s} = {typst} = \"{resultado}\""),
        };
        let passo = |simbolo: (&str, &str), descricao: String, expressao: &str, substituido: String, resultado: String, typst: String| PassoMemoria {
            typst: em_linhas(simbolo.1, &typst, &resultado),
            simbolo: simbolo.0.to_string(),
            descricao,
            expressao: expressao.to_string(),
            substituido,
            resultado,
        };
        let rotulo_e = d.entradas.iter().find(|x| x.chave == "e").map_or_else(String::new, |x| x.rotulo.clone());
        Ok(vec![
            // CONTRATO: a energia total não é saída; o passo leva o rótulo da entrada ("Energia de deformação")
            passo(("E", "E"), rotulo_e, "E = E₁ + E₂", format!("E = {e1} + {e2}"), formato::com_unidade(&et, Unidade::J), format!("E_1 + E_2 = {} + {}", q(&e1), q(&e2))),
            passo(
                ("ΔV₁", "Delta V_1"),
                rotulo_da_saida(&d, "dv", 0),
                "ΔV₁ = √(2·E·m₂/(m₁·(m₁ + m₂)))",
                format!("ΔV₁ = √(2 × {et} × {m2}/({m1} × ({m1} + {m2})))"),
                ms(&dv1),
                format!(r#"sqrt((2 E m_2) / (m_1 (m_1 + m_2))) = sqrt((2 times {} times {}) / ({} times ({} + {})))"#, q(&et), q(&m2), q(&m1), q(&m1), q(&m2)),
            ),
            passo(
                ("ΔV₂", "Delta V_2"),
                rotulo_da_saida(&d, "dv", 1),
                "ΔV₂ = √(2·E·m₁/(m₂·(m₁ + m₂)))",
                format!("ΔV₂ = √(2 × {et} × {m1}/({m2} × ({m1} + {m2})))"),
                ms(&dv2),
                format!(r#"sqrt((2 E m_1) / (m_2 (m_1 + m_2))) = sqrt((2 times {} times {}) / ({} times ({} + {})))"#, q(&et), q(&m1), q(&m2), q(&m1), q(&m2)),
            ),
            passo(("ΔV₁", "Delta V_1"), rotulo_da_saida(&d, "dv", 0), "ΔV₁ [km/h] = 3,6·ΔV₁ [m/s]", format!("ΔV₁ = 3,6 × {dv1}"), km(&dv1_k), format!(r#""3,6" times {}"#, q(&dv1))),
            passo(("ΔV₂", "Delta V_2"), rotulo_da_saida(&d, "dv", 1), "ΔV₂ [km/h] = 3,6·ΔV₂ [m/s]", format!("ΔV₂ = 3,6 × {dv2}"), km(&dv2_k), format!(r#""3,6" times {}"#, q(&dv2))),
        ])
    }

    /// Contrato-f5, (d): as quatro ressalvas, sempre, na ordem do catálogo.
    fn avisos(&self, _forma: &Forma, _ctx: &ContextoAvisos) -> Vec<Aviso> {
        [codigo::RESTITUICAO_IGNORADA, codigo::COLISAO_CENTRAL, codigo::DV_NAO_E_VELOCIDADE, codigo::EXATIDAO_DO_METODO].into_iter().map(avisos::aviso).collect()
    }
}

/// O resultado de `conta`, em SI: a energia total (J) e as duas variações (m/s).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Conta {
    pub et: f64,
    pub dv1: f64,
    pub dv2: f64,
}

/// A conta de (d), na ordem escrita; só `mat::raiz` (as quatro operações e a raiz são exatas em toda plataforma).
pub fn conta(forma: &Forma, x: &[f64]) -> Result<Conta, Falha> {
    let ler = |i: usize| x[forma.comum(i)];
    let (e1, m1, e2, m2) = (ler(X_E1), ler(X_M1), ler(X_E2), ler(X_M2));
    let et = e1 + e2;
    if et <= 0.0 {
        return Err(Falha(falha::ENERGIA_NAO_POSITIVA));
    }
    let s = m1 + m2;
    let dv1 = mat::raiz(2.0 * et * m2 / (m1 * s));
    let dv2 = mat::raiz(2.0 * et * m1 / (m2 * s));
    if !(dv1.is_finite() && dv2.is_finite()) {
        return Err(Falha(falha::NAO_FINITO));
    }
    Ok(Conta { et, dv1, dv2 })
}

/// Valor de um número da memória ("−20", "1695,53").
fn le(t: &str) -> f64 {
    t.replace(formato::MENOS, "-").replace(',', ".").parse().unwrap_or(f64::NAN)
}

/// `x` com `casas` decimais, sem zeros à direita (como `formato::memoria`).
fn arredondado(x: f64, casas: i32) -> String {
    let t = formato::arredondar(x, casas);
    if t.contains(',') {
        t.trim_end_matches('0').trim_end_matches(',').to_string()
    } else {
        t
    }
}

/// De `casas` para baixo (até um significativo), as primeiras em que o exato e o refeito pelos impressos arredondam a
/// no máximo uma unidade da última casa um do outro (a regra do momentum, `momentum_plano::fecham`).
fn fecham(exato: f64, refeito: f64, casas: i32) -> i32 {
    let piso = formato::casas_significativas(exato, 1).min(casas);
    let mut k = casas;
    while k > piso && unidades(&formato::arredondar(exato, k), &formato::arredondar(refeito, k), k) > 1 {
        k -= 1;
    }
    k
}

/// Distância, em unidades da última casa, entre dois textos de `formato::arredondar` com as mesmas `casas`.
fn unidades(a: &str, b: &str, casas: i32) -> u128 {
    let inteiro = |t: &str| -> Option<i128> { t.replace(formato::MENOS, "-").replace(',', "").parse().ok() };
    match (inteiro(a), inteiro(b)) {
        (Some(x), Some(y)) => x.abs_diff(y) / 10_u128.pow(casas.min(0).unsigned_abs()),
        _ => u128::MAX,
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn posicoes_do_contrato() {
        let d = DeltaVV1.descricao();
        let f = Forma::nova(&d, &[(GRUPO, 2)]).unwrap();
        assert_eq!((f.entrada("e", 0), f.entrada("m", 0), f.entrada("e", 1), f.entrada("m", 1)), (Some(X_E1), Some(X_M1), Some(X_E2), Some(X_M2)));
        assert_eq!((f.saida("dv", 0), f.saida("dv", 1)), (Some(Y_DV1), Some(Y_DV2)));
        assert!(Forma::nova(&d, &[(GRUPO, 1)]).is_err() && Forma::nova(&d, &[(GRUPO, 3)]).is_err());
    }
}
