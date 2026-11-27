//! Velocidade pela marca de guinada (contrato-f4, (d)): por estação k, `Rₖ = Cₖ²/(8·Mₖ) + Mₖ/2` (corda e flecha) e
//! `vₖ = √(g·Rₖ·(μ + e)/(1 − μ·e))`, com `e = tan φ` (φ = inclinação transversal, positiva com a pista caída para o
//! centro da curva). A principal é a velocidade na estação 1 (o início da marca). Descrição pronta (abertura);
//! `avaliar`, `memoria`, `avisos` e `avisos_das_saidas`: pacote M5.

use std::f64::consts::PI;

use crate::models::reconstrucao::{
    Acesso, Aviso, DescricaoEntrada, DescricaoGrupo, DescricaoModelo, DescricaoSaida, Distribuicao, Dominio, FonteBibliografica, Grandeza,
    IncertezaEsperada, NaturezaSaida, PapelSaida, PassoMemoria, TipoConclusao, TipoProcedencia, Unidade, ValorPadrao,
};

use crate::reconstrucao::avisos::codigo;
use crate::reconstrucao::modelo::{ContextoAvisos, Falha, Forma, Modelo};

use super::frenagem::{BIB_ATRITO, BIB_GRAVIDADE};

pub const ID: &str = "velocidade_guinada";
pub const GRUPO: &str = "estacao";
/// Teto de estações num cálculo (`DescricaoGrupo.max`).
pub const ESTACOES_MAX: u32 = 6;
/// Chave da saída do raio (não encadeável: `ponte::encadeavel`).
pub const SAIDA_RAIO: &str = "r";

/// Entradas fora de grupo na ordem canônica (vêm antes das estações); cada estação tem `c` e `m`, nesta ordem.
pub const X_MU: usize = 0;
pub const X_E: usize = 1;
pub const X_G: usize = 2;
pub const X_ESTACOES: usize = 3;
/// Saídas: a principal e, a partir de `Y_ESTACOES`, por estação `r` e `v_e`, nesta ordem.
pub const Y_V: usize = 0;
pub const Y_ESTACOES: usize = 1;

/// `μ + e` e `1 − μ·e` abaixo disto: `Falha(aderencia_nao_positiva)` (sem limite de aderência a modelar).
pub const ADERENCIA_MIN: f64 = 1e-9;
/// Aviso `flecha_pequena`: 1 cm de erro na flecha (`ERRO_FLECHA_M`) muda o raio em `SENSIBILIDADE_FLECHA_AVISO`
/// (10 %) ou mais, pela derivada no caso central: `|∂R/∂M|·ERRO_FLECHA_M / R ≥ 0,10` (≈ flecha até 10 cm).
pub const ERRO_FLECHA_M: f64 = 0.01;
pub const SENSIBILIDADE_FLECHA_AVISO: f64 = 0.10;
/// Aviso `raios_nao_decrescem`: `R_{k+1} − R_k > RAIO_CRESCE_Z·√(u_k² + u_{k+1}²)` (u = desvio do Monte Carlo de cada
/// raio; as estações são medidas independentes). `Z_975` de `medida`.
pub const RAIO_CRESCE_Z: f64 = crate::reconstrucao::medida::Z_975;
/// Aviso `corda_curta`: corda central abaixo disto (m). Lambourn et al. 2007, p. 38 (10 m insuficiente; 15 e 20 m).
pub const CORDA_CURTA_M: f64 = 15.0;
/// Oração da conclusão quando `e` fica no padrão (0 %).
pub const PREMISSA_PLANA: &str = "admitida a pista sem superelevação";
/// Superelevação aceita: ±15° (±26,8 %).
pub const E_MAX_RAD: f64 = PI / 12.0;
/// Dia em que a abertura da F4 leu as referências na fonte (`pesquisa/fontes/`).
const ACESSO: &str = "2026-11-27";

pub struct GuinadaV1;

fn fixo(valor: f64, unidade: Unidade) -> Option<ValorPadrao> {
    Some(ValorPadrao { unidade, distribuicao: Distribuicao::Fixo { valor } })
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn entrada(
    chave: &str,
    simbolo: &str,
    rotulo: &str,
    grandeza: Grandeza,
    unidades: &[Unidade],
    dominio: Dominio,
    padrao: Option<ValorPadrao>,
    biblioteca: &[&str],
    procedencias: &[TipoProcedencia],
    incerteza_esperada: IncertezaEsperada,
    grupo: Option<&str>,
) -> DescricaoEntrada {
    DescricaoEntrada {
        chave: chave.into(),
        simbolo: simbolo.into(),
        rotulo: rotulo.into(),
        grandeza,
        unidades: unidades.to_vec(),
        dominio,
        padrao,
        biblioteca: biblioteca.iter().map(|b| b.to_string()).collect(),
        procedencias: procedencias.to_vec(),
        incerteza_esperada,
        premissa: None,
        grupo: grupo.map(str::to_string),
    }
}

/// As três entradas fora de grupo, as mesmas na velocidade crítica da curva (`curva.rs`).
pub(crate) fn entradas_da_pista() -> Vec<DescricaoEntrada> {
    use TipoProcedencia::{Biblioteca, Informado, Padrao};
    vec![
        entrada(
            "mu",
            "μ",
            "Atrito pneu–pavimento",
            Grandeza::Coeficiente,
            &[Unidade::Adim],
            Dominio { min: 0.0, max: 2.0, min_aberto: true, max_aberto: false },
            None,
            &[BIB_ATRITO],
            &[Biblioteca, Informado],
            IncertezaEsperada::Sempre,
            None,
        ),
        DescricaoEntrada {
            premissa: Some(PREMISSA_PLANA.into()),
            ..entrada(
                "e",
                "e",
                "Superelevação",
                Grandeza::Inclinacao,
                &[Unidade::RampaPct, Unidade::Grau],
                Dominio { min: -E_MAX_RAD, max: E_MAX_RAD, min_aberto: false, max_aberto: false },
                fixo(0.0, Unidade::RampaPct),
                &[],
                &[Padrao, Informado],
                IncertezaEsperada::ForaDoPadrao,
                None,
            )
        },
        entrada(
            "g",
            "g",
            "Gravidade",
            Grandeza::Aceleracao,
            &[Unidade::MS2],
            Dominio { min: 9.7, max: 9.9, min_aberto: false, max_aberto: false },
            fixo(9.81, Unidade::MS2),
            &[BIB_GRAVIDADE],
            &[Padrao, Biblioteca, Informado],
            IncertezaEsperada::Nunca,
            None,
        ),
    ]
}

/// NCHRP 774 (Torbic et al. 2014), eq. 6: a velocidade no limite da aderência lateral com superelevação.
pub(crate) fn referencia_nchrp() -> FonteBibliografica {
    FonteBibliografica {
        autores: "Torbic, D. J.; O'Laughlin, M. K.; Harwood, D. W.; Bauer, K. M.; Bokenkroger, C. D.; Lucas, L. M.; Ronchetto, J. R.; Brennan, S.; Donnell, E.; Brown, A.; Varunjikar, T.".into(),
        ano: 2014,
        titulo: "Superelevation Criteria for Sharp Horizontal Curves on Steep Grades".into(),
        veiculo: "NCHRP Report 774, Transportation Research Board, Washington".into(),
        local: "seção 2.1, p. 10–11, eqs. 5 a 7 (ponto material na curva com superelevação)".into(),
        doi: None,
        url: Some("https://www.me.psu.edu/toboldlygo/Publications/Reports/nchrp_rpt_774.pdf".into()),
        acesso: Acesso::Aberto,
        acessado_em: Some(ACESSO.into()),
    }
}

impl Modelo for GuinadaV1 {
    fn descricao(&self) -> DescricaoModelo {
        use TipoProcedencia::{Croqui, Informado};
        let est = Some(GRUPO);
        let comprimento = |max: f64| Dominio { min: 0.0, max, min_aberto: true, max_aberto: false };
        let mut entradas = vec![
            entrada("c", "C", "Corda", Grandeza::Comprimento, &[Unidade::M], comprimento(100.0), None, &[], &[Croqui, Informado], IncertezaEsperada::Sempre, est),
            entrada("m", "M", "Flecha", Grandeza::Comprimento, &[Unidade::Cm, Unidade::M], comprimento(10.0), None, &[], &[Croqui, Informado], IncertezaEsperada::Sempre, est),
        ];
        entradas.extend(entradas_da_pista());
        DescricaoModelo {
            id: ID.into(),
            versao: 1,
            pergunta: "velocidade".into(),
            titulo: "Guinada · marca de pneu".into(),
            formula: "Rₖ = Cₖ²/(8·Mₖ) + Mₖ/2; vₖ = √(g·Rₖ·(μ + e)/(1 − μ·e)); v = v₁".into(),
            formula_typst: r#"R_k = C_k^2 / (8 M_k) + M_k / 2 \ v_k = sqrt(g R_k (mu + e) / (1 - mu e)) quad v = v_1"#.into(),
            entradas,
            grupos: vec![DescricaoGrupo { chave: GRUPO.into(), rotulo: "Estação".into(), min: 1, max: ESTACOES_MAX, tipos: vec![] }],
            saidas: vec![
                DescricaoSaida {
                    chave: "v".into(),
                    simbolo: "v".into(),
                    rotulo: "Velocidade no início da marca".into(),
                    grandeza: Grandeza::Velocidade,
                    unidade: Unidade::KmH,
                    papel: PapelSaida::Principal,
                    natureza: NaturezaSaida::Estimativa,
                    frase: "a velocidade do veículo no início da marca".into(),
                    grupo: None,
                },
                DescricaoSaida {
                    chave: SAIDA_RAIO.into(),
                    simbolo: "R".into(),
                    rotulo: "Raio da trajetória".into(),
                    grandeza: Grandeza::Comprimento,
                    unidade: Unidade::M,
                    papel: PapelSaida::Intermediaria,
                    natureza: NaturezaSaida::Estimativa,
                    frase: "o raio da trajetória na estação".into(),
                    grupo: est.map(str::to_string),
                },
                DescricaoSaida {
                    chave: "v_e".into(),
                    simbolo: "v_e".into(),
                    rotulo: "Velocidade na estação".into(),
                    grandeza: Grandeza::Velocidade,
                    unidade: Unidade::KmH,
                    papel: PapelSaida::Intermediaria,
                    natureza: NaturezaSaida::Estimativa,
                    frase: "a velocidade do veículo na estação".into(),
                    grupo: est.map(str::to_string),
                },
            ],
            referencias: vec![
                FonteBibliografica {
                    autores: "McNally, B. F.; Bartlett, W.".into(),
                    ano: 2002,
                    titulo: "Motorcycle Speed Estimates Using Conservation of Linear and Rotational Momentum".into(),
                    veiculo: "20th Annual Special Problems in Traffic Crash Reconstruction, Institute of Police Technology and Management, University of North Florida".into(),
                    local: "p. 15–16 (18 medidas de corda e flecha do mesmo arco) e p. 19 (corda de 50 ft, flecha de 20 in: raio de 188,3 ft)".into(),
                    doi: None,
                    url: Some("https://mcnallyassociates.com/wp-content/uploads/TechnicalPapers/MCMomentum.pdf".into()),
                    acesso: Acesso::Aberto,
                    acessado_em: Some(ACESSO.into()),
                },
                FonteBibliografica {
                    autores: "Royal Society; Royal Society of Edinburgh".into(),
                    ano: 2022,
                    titulo: "Forensic collision investigation: a primer for courts".into(),
                    veiculo: "The Royal Society, Londres (CC BY)".into(),
                    local: "p. 17–18 (raio da marca do pneu dianteiro externo, coeficiente de deslizamento, faixa de erro)".into(),
                    doi: None,
                    url: Some("https://royalsociety.org/-/media/about-us/programmes/science-and-law/des7309science-and-the-law-primercollision63101.pdf".into()),
                    acesso: Acesso::Aberto,
                    acessado_em: Some(ACESSO.into()),
                },
                FonteBibliografica {
                    autores: "Lambourn, R. F.; Jennings, P. W.; Knight, I.; Brightman, T.".into(),
                    ano: 2007,
                    titulo: "New and improved accident reconstruction techniques for modern vehicles equipped with ESC systems".into(),
                    veiculo: "TRL Published Project Report PPR223, Transport Research Laboratory".into(),
                    local: "p. 13 (atrito de pico e de deslizamento), p. 19–20 e 38 (raios, corda, viés do coeficiente), Tabela 1".into(),
                    doi: None,
                    url: Some("https://www.trl.co.uk/uploads/trl/documents/PPR223.pdf".into()),
                    acesso: Acesso::Aberto,
                    acessado_em: Some(ACESSO.into()),
                },
                FonteBibliografica {
                    autores: "Zębala, J.; Wach, W.; Ciępka, P.; Janczur, R.".into(),
                    ano: 2018,
                    titulo: "Critical Speed Calculations Based on the Yaw Marks Deposited by the Wheel with Zero Tyre Pressure".into(),
                    veiculo: "Soudní inženýrství, v. 29, n. 3, p. 13–20".into(),
                    local: "eqs. (1) e (2); Tab. 3 e 4 (cordas de 10 a 17 m, μ 0,69)".into(),
                    doi: Some("10.13164/SI.2018.3.13".into()),
                    url: Some("https://dspace.vut.cz/server/api/core/bitstreams/8bfac273-adb9-40cb-a114-2d014714731a/content".into()),
                    acesso: Acesso::Aberto,
                    acessado_em: Some(ACESSO.into()),
                },
                referencia_nchrp(),
            ],
            conclusao: TipoConclusao::ValorComIntervalo,
        }
    }

    /// `y[Y_V] = v₁`; `y[Y_ESTACOES + 2k] = R_{k+1}`; `y[Y_ESTACOES + 2k + 1] = v_{k+1}` (M5).
    fn avaliar(&self, _forma: &Forma, _x: &[f64], _y: &mut [f64]) -> Result<(), Falha> {
        Err(Falha(codigo::NAO_IMPLEMENTADO))
    }

    fn memoria(&self, _forma: &Forma, _x: &[f64], _casas: &[i32]) -> Result<Vec<PassoMemoria>, Falha> {
        Err(Falha(codigo::NAO_IMPLEMENTADO))
    }

    fn avisos(&self, _forma: &Forma, _ctx: &ContextoAvisos) -> Vec<Aviso> {
        Vec::new()
    }

    fn avisos_das_saidas(&self, _forma: &Forma, _ctx: &ContextoAvisos, _centrais: &[f64], _desvios: &[f64]) -> Vec<Aviso> {
        Vec::new()
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::reconstrucao::modelo::Forma;

    /// Ordem canônica do contrato: μ, e, g, depois C e M de cada estação; saídas v, depois R e v_e de cada estação.
    #[test]
    fn posicoes_do_contrato() {
        let d = GuinadaV1.descricao();
        let f = Forma::nova(&d, &[(GRUPO, 3)]).unwrap();
        assert_eq!((f.entrada("mu", 0), f.entrada("e", 0), f.entrada("g", 0)), (Some(X_MU), Some(X_E), Some(X_G)));
        assert_eq!((f.entrada("c", 0), f.entrada("m", 0), f.entrada("m", 2)), (Some(X_ESTACOES), Some(X_ESTACOES + 1), Some(X_ESTACOES + 5)));
        assert_eq!((f.saida("v", 0), f.saida(SAIDA_RAIO, 0), f.saida("v_e", 0), f.saida("v_e", 2)), (Some(Y_V), Some(Y_ESTACOES), Some(Y_ESTACOES + 1), Some(Y_ESTACOES + 5)));
        assert!(Forma::nova(&d, &[(GRUPO, ESTACOES_MAX + 1)]).is_err());
    }
}
