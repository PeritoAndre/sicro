//! Velocidade crítica da curva (contrato-f4, (d)): a mesma física da guinada com o raio da via informado,
//! `v_c = √(g·R·(μ + e)/(1 − μ·e))` (NCHRP 774, eq. 6). Responde "a que velocidade a curva comporta" no atrito
//! disponível informado (não o de projeto). Descrição pronta (abertura); `avaliar`, `memoria`, `avisos`: pacote M6.
//! Conta na mesma ordem de operações da guinada (CV3: bit a bit com o `v` da GG1).

use crate::models::reconstrucao::{
    Acesso, Aviso, DescricaoModelo, DescricaoSaida, Dominio, FonteBibliografica, Grandeza, IncertezaEsperada, NaturezaSaida, PapelSaida,
    PassoMemoria, TipoConclusao, TipoProcedencia, Unidade,
};

use crate::reconstrucao::avisos::{self, codigo, falha};
use crate::reconstrucao::modelo::{ContextoAvisos, Falha, Forma, Modelo};
use crate::reconstrucao::{formato, grandeza, mat};

use super::guinada::{entrada, entradas_da_pista, referencia_nchrp, referencia_trl, ADERENCIA_MIN};

pub const ID: &str = "velocidade_critica_curva";
/// Entradas na ordem canônica (sem grupo).
pub const X_R: usize = 0;
pub const X_MU: usize = 1;
pub const X_E: usize = 2;
pub const X_G: usize = 3;
pub const Y_V: usize = 0;
const ACESSO: &str = "2026-11-27";

pub struct CurvaV1;

impl Modelo for CurvaV1 {
    fn descricao(&self) -> DescricaoModelo {
        let mut entradas = vec![entrada(
            "r",
            "R",
            "Raio da curva",
            Grandeza::Comprimento,
            &[Unidade::M],
            Dominio { min: 0.0, max: 10_000.0, min_aberto: true, max_aberto: false },
            None,
            &[],
            &[TipoProcedencia::Informado],
            IncertezaEsperada::Sempre,
            None,
        )];
        entradas.extend(entradas_da_pista());
        DescricaoModelo {
            id: ID.into(),
            versao: 1,
            pergunta: "velocidade".into(),
            titulo: "Velocidade crítica da curva".into(),
            formula: "v_c = √(g·R·(μ + e)/(1 − μ·e))".into(),
            formula_typst: r#"v_c = sqrt(g R (mu + e) / (1 - mu e))"#.into(),
            entradas,
            grupos: vec![],
            saidas: vec![DescricaoSaida {
                chave: "v_c".into(),
                simbolo: "v_c".into(),
                rotulo: "Velocidade crítica da curva".into(),
                grandeza: Grandeza::Velocidade,
                unidade: Unidade::KmH,
                papel: PapelSaida::Principal,
                natureza: NaturezaSaida::Estimativa,
                frase: "a velocidade crítica da curva, a maior com que ela pode ser percorrida sem derrapagem com esse atrito".into(),
                grupo: None,
            }],
            referencias: vec![
                referencia_nchrp(),
                FonteBibliografica {
                    autores: "Duston, C.".into(),
                    ano: 2025,
                    titulo: "2.7.1 Banking".into(),
                    veiculo: "Phys 111: Physics, symmetry and conservation, Gettysburg College, LibreTexts Physics (CC BY-SA 4.0)".into(),
                    local: "Example 1 (raio 20 m, μ 0,7: 11,7 m/s na pista plana e 14 m/s com 10°)".into(),
                    doi: None,
                    url: Some("https://phys.libretexts.org/Courses/Gettysburg_College/Phys_111%3A_Physics_symmetry_and_conservation/02%3A_Forces_and_Kinematics/2.07%3A_N7)_Circular_Motion/2.7.01%3A_Banking".into()),
                    acesso: Acesso::Aberto,
                    acessado_em: Some(ACESSO.into()),
                },
                // fecho F4 (pendência 6): a fonte do viés do coeficiente (ressalva `atrito_transversal`)
                referencia_trl(),
            ],
            conclusao: TipoConclusao::ValorComIntervalo,
        }
    }

    fn avaliar(&self, _forma: &Forma, x: &[f64], y: &mut [f64]) -> Result<(), Falha> {
        y[Y_V] = conta(x)?.v;
        Ok(())
    }

    /// Dois passos: `v_c` em m/s (com `e = tan φ` substituído pelo valor, seis significativos) e a conversão para
    /// km/h com `casas[Y_V]`. Cada resultado só com as casas que a conta refeita com os operandos impressos sustenta.
    fn memoria(&self, _forma: &Forma, x: &[f64], casas: &[i32]) -> Result<Vec<PassoMemoria>, Falha> {
        let c = conta(x)?;
        // como a guinada: sem as casas da saída, falha em vez de pânico
        let Some(&casas_v) = casas.get(Y_V) else { return Err(Falha(codigo::ENTRADA_INVALIDA)) };
        let m = formato::memoria;
        let (g, r, mu, e) = (m(x[X_G]), m(x[X_R]), m(x[X_MU]), m(c.e));
        let (n_g, n_r, n_mu, n_e) = (le(&g), le(&r), le(&mu), le(&e));
        let refeito = mat::raiz(n_g * n_r * (n_mu + n_e) / (1.0 - n_mu * n_e));
        let v = sem_zeros(ate(c.v, refeito, formato::casas_significativas(c.v, 6)));
        let v_ms = formato::com_unidade(&v, Unidade::MS);
        let v_kmh = formato::com_unidade(&ate(grandeza::de_si(Unidade::KmH, c.v), 3.6 * le(&v), casas_v), Unidade::KmH);
        let fe = fator(&e);
        let s = &self.descricao().saidas[Y_V];
        let passo = |expressao: &str, substituido: String, resultado: &str, typst: String| PassoMemoria {
            simbolo: s.simbolo.clone(),
            descricao: s.rotulo.clone(),
            expressao: expressao.to_string(),
            substituido,
            resultado: resultado.to_string(),
            typst,
        };
        Ok(vec![
            passo(
                "v_c = √(g·R·(μ + e)/(1 − μ·e))",
                format!("v_c = √({g} × {r} × ({mu} + {fe})/(1 − {mu} × {fe}))"),
                &v_ms,
                format!(
                    r#"v_c = sqrt(g R (mu + e) / (1 - mu e)) = sqrt({} times {} times ({} + {}) / (1 - {} times {})) = "{v_ms}""#,
                    typst(&g),
                    typst(&r),
                    typst(&mu),
                    typst(&fe),
                    typst(&mu),
                    typst(&fe)
                ),
            ),
            passo("v_c [km/h] = 3,6·v_c [m/s]", format!("v_c = 3,6 × {v}"), &v_kmh, format!(r#"v_c = "3,6" times "{v}" = "{v_kmh}""#)),
        ])
    }

    /// Sempre `curva_sem_tombamento` (o atrito é o disponível informado; o tombamento não é examinado).
    fn avisos(&self, _forma: &Forma, _ctx: &ContextoAvisos) -> Vec<Aviso> {
        // fecho F4 (pendência 6): a ressalva do coeficiente, como na guinada (texto da curva no PDF)
        vec![avisos::aviso(codigo::ATRITO_TRANSVERSAL), avisos::aviso(codigo::CURVA_SEM_TOMBAMENTO)]
    }
}

/// O caso central em SI: `e = tan φ` e `v_c`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Conta {
    pub e: f64,
    pub v: f64,
}

/// A conta de (d), na ordem escrita, a mesma da guinada com o raio dado.
pub fn conta(x: &[f64]) -> Result<Conta, Falha> {
    let e = mat::tan(x[X_E]);
    let mu = x[X_MU];
    let num = mu + e;
    let den = 1.0 - mu * e;
    if num <= ADERENCIA_MIN || den <= ADERENCIA_MIN {
        return Err(Falha(falha::ADERENCIA_NAO_POSITIVA));
    }
    let v = mat::raiz(x[X_G] * x[X_R] * num / den);
    if !v.is_finite() {
        return Err(Falha(falha::NAO_FINITO));
    }
    Ok(Conta { e, v })
}

/// Casa mais alta que se procura (nenhum número da memória pede menos que a centena).
const CASAS_MIN: i32 = -2;

/// `exato` com `casas` decimais, ou menos: as que a conta `refeita` com os operandos impressos sustenta (com
/// |refeita − exato| < 10^−k os dois, arredondados a k casas, diferem em no máximo uma unidade da última).
fn ate(exato: f64, refeita: f64, casas: i32) -> String {
    let erro = (refeita - exato).abs();
    let mut k = casas;
    while k > CASAS_MIN && !(erro < unidade_da_casa(k)) {
        k -= 1;
    }
    formato::arredondar(exato, k)
}

/// 10^−k sem potência de ponto flutuante.
fn unidade_da_casa(k: i32) -> f64 {
    let mut p = 1.0_f64;
    for _ in 0..k.unsigned_abs() {
        p *= 10.0;
    }
    if k > 0 {
        1.0 / p
    } else {
        p
    }
}

fn sem_zeros(s: String) -> String {
    if s.contains(',') {
        s.trim_end_matches('0').trim_end_matches(',').to_string()
    } else {
        s
    }
}

/// O número impresso de volta a f64 ("−0,04" → −0.04).
fn le(texto: &str) -> f64 {
    texto.replace(formato::MENOS, "-").replace(',', ".").parse().unwrap_or(f64::NAN)
}

/// Negativo como fator ou parcela vai entre parênteses (D-R).
fn fator(texto: &str) -> String {
    if texto.starts_with(formato::MENOS) {
        format!("({texto})")
    } else {
        texto.to_string()
    }
}

/// O número em matemática Typst: entre aspas, por dentro do parêntese.
fn typst(texto: &str) -> String {
    match texto.strip_prefix('(').and_then(|t| t.strip_suffix(')')) {
        Some(dentro) => format!(r#"("{dentro}")"#),
        None => format!(r#""{texto}""#),
    }
}
