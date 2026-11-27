//! Momentum em duas dimensões (contrato-f3, (d)): as velocidades de impacto de dois veículos pela conservação da
//! quantidade de movimento, a partir das massas, das direções de aproximação e de saída e das velocidades de saída.
//! Convenção de ângulos (contrato-f3, (c)): direções de movimento, a partir da aproximação do veículo 1 (θ₁ ≡ 0),
//! positivas no sentido anti-horário vistas de cima. A PDOF é a exceção: no referencial do veículo, positiva para a
//! direita, como no relógio (Johnson 2011, Fig. 2 e eq. 7; crítica da F3). Krzemień et al. 2026, eqs. (1) e (2); Gloekler 2022, eqs. 1 a
//! 5; McNally e Bartlett 2002, eqs. 3 e 4. Dono: abertura (a descrição e as constantes); M3 (`avaliar`, `memoria`,
//! `avisos`).

use std::f64::consts::PI;

use crate::models::reconstrucao::{
    Acesso, Aviso, DescricaoEntrada, DescricaoGrupo, DescricaoModelo, DescricaoSaida, Dominio, FonteBibliografica, Grandeza, IncertezaEsperada,
    NaturezaSaida, PapelSaida, PassoMemoria, TipoConclusao, TipoProcedencia, Unidade,
};

use crate::reconstrucao::avisos::{self, codigo, falha};
use crate::reconstrucao::modelo::{rotulo_da_saida, simbolo_no_item, ContextoAvisos, Falha, Forma, Modelo};
use crate::reconstrucao::{formato, grandeza, mat};

pub const ID: &str = "momentum_plano";
/// A mesma pergunta da frenagem: "Qual era a velocidade?" (contrato-f3, (a) M-F3-2).
pub const PERGUNTA: &str = "velocidade";
pub const GRUPO: &str = "veiculo";

/// Posições na ordem canônica (fora de grupo primeiro; depois item 0 e item 1, na ordem da descrição).
pub const X_THETA2: usize = 0;
pub const X_M1: usize = 1;
pub const X_PHI1: usize = 2;
pub const X_VS1: usize = 3;
pub const X_M2: usize = 4;
pub const X_PHI2: usize = 5;
pub const X_VS2: usize = 6;
pub const Y_EC: usize = 0;
pub const Y_V1: usize = 1;
pub const Y_DV1: usize = 2;
pub const Y_PDOF1: usize = 3;
pub const Y_V2: usize = 4;
pub const Y_DV2: usize = 5;
pub const Y_PDOF2: usize = 6;

/// Iteração com |sen(θ₂ − θ₁)| abaixo de sen 10° falha (`falha::QUASE_COLINEAR`): 1° de erro na direção de saída
/// muda as velocidades em cerca de 20 % (contrato-f3, (e), conta de sensibilidade). O f64 mais próximo de sen 10°.
pub const SEN_DELTA_FALHA: f64 = 0.173_648_177_666_930_33;
/// Caso central com |sen(θ₂ − θ₁)| abaixo de sen 20° dá o aviso pericial `aproximacao_quase_colinear` (1° na saída
/// muda as velocidades em 10 % ou mais). O f64 mais próximo de sen 20°.
pub const SEN_DELTA_AVISO: f64 = 0.342_020_143_325_668_7;

/// Dia em que a abertura leu as referências na fonte (`pesquisa/fontes/`).
const ACESSO: &str = "2026-11-27";

pub struct MomentumPlanoV1;

fn angulo(chave: &str, simbolo: &str, rotulo: &str, grupo: Option<&str>) -> DescricaoEntrada {
    DescricaoEntrada {
        chave: chave.into(),
        simbolo: simbolo.into(),
        rotulo: rotulo.into(),
        grandeza: Grandeza::Angulo,
        unidades: vec![Unidade::Grau, Unidade::Rad],
        // a convenção pede (−180°, 180°]; o domínio vai a ±360° para a incerteza em torno de ±180° não falhar
        dominio: Dominio { min: -2.0 * PI, max: 2.0 * PI, min_aberto: false, max_aberto: false },
        padrao: None,
        biblioteca: vec![],
        procedencias: vec![TipoProcedencia::Informado],
        incerteza_esperada: IncertezaEsperada::Sempre,
        premissa: None,
        grupo: grupo.map(Into::into),
    }
}

/// Massa de um veículo (com ocupantes e carga): só informada, de 0 a 100 t.
pub(crate) fn massa() -> DescricaoEntrada {
    DescricaoEntrada {
        chave: "m".into(),
        simbolo: "m".into(),
        rotulo: "Massa".into(),
        grandeza: Grandeza::Massa,
        unidades: vec![Unidade::Kg],
        dominio: Dominio { min: 0.0, max: 100_000.0, min_aberto: true, max_aberto: false },
        padrao: None,
        biblioteca: vec![],
        procedencias: vec![TipoProcedencia::Informado],
        incerteza_esperada: IncertezaEsperada::Sempre,
        premissa: None,
        grupo: Some(GRUPO.into()),
    }
}

/// Velocidade logo depois do impacto: de outro cálculo (frenagem ou trechos do pós-impacto), do vídeo ou informada.
pub(crate) fn velocidade_de_saida() -> DescricaoEntrada {
    DescricaoEntrada {
        chave: "v_s".into(),
        simbolo: "v_s".into(),
        rotulo: "Velocidade de saída".into(),
        grandeza: Grandeza::Velocidade,
        unidades: vec![Unidade::KmH, Unidade::MS],
        dominio: Dominio { min: 0.0, max: 100.0, min_aberto: false, max_aberto: false },
        padrao: None,
        biblioteca: vec![],
        procedencias: vec![TipoProcedencia::Video, TipoProcedencia::Calculo, TipoProcedencia::Informado],
        incerteza_esperada: IncertezaEsperada::Sempre,
        premissa: None,
        grupo: Some(GRUPO.into()),
    }
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn saida(chave: &str, simbolo: &str, rotulo: &str, grandeza: Grandeza, unidade: Unidade, papel: PapelSaida, frase: &str, grupo: Option<&str>) -> DescricaoSaida {
    DescricaoSaida {
        chave: chave.into(),
        simbolo: simbolo.into(),
        rotulo: rotulo.into(),
        grandeza,
        unidade,
        papel,
        natureza: NaturezaSaida::Estimativa,
        frase: frase.into(),
        grupo: grupo.map(Into::into),
    }
}

/// O grupo de dois veículos (fixo: nem mais, nem menos).
pub(crate) fn grupo_veiculos() -> DescricaoGrupo {
    DescricaoGrupo { chave: GRUPO.into(), rotulo: "Veículo".into(), min: 2, max: 2, tipos: vec![] }
}

/// Referências comuns aos dois modelos de momentum.
pub(crate) fn openstax(local: &str, pagina: &str) -> FonteBibliografica {
    FonteBibliografica {
        autores: "Ling, S. J.; Sanny, J.; Moebs, W.".into(),
        ano: 2016,
        titulo: "University Physics, Volume 1".into(),
        veiculo: "OpenStax, Rice University, Houston".into(),
        local: local.into(),
        doi: None,
        url: Some(format!("https://openstax.org/books/university-physics-volume-1/pages/{pagina}")),
        acesso: Acesso::Aberto,
        acessado_em: Some(ACESSO.into()),
    }
}

pub(crate) fn mcnally_bartlett(local: &str) -> FonteBibliografica {
    FonteBibliografica {
        autores: "McNally, B. F.; Bartlett, W.".into(),
        ano: 2002,
        titulo: "Motorcycle Speed Estimates Using Conservation of Linear and Rotational Momentum".into(),
        veiculo: "20th Annual Special Problems in Traffic Crash Reconstruction, Institute of Police Technology and Management, University of North Florida".into(),
        local: local.into(),
        doi: None,
        url: Some("https://mcnallyassociates.com/wp-content/uploads/TechnicalPapers/MCMomentum.pdf".into()),
        acesso: Acesso::Aberto,
        acessado_em: Some(ACESSO.into()),
    }
}

impl Modelo for MomentumPlanoV1 {
    fn descricao(&self) -> DescricaoModelo {
        DescricaoModelo {
            id: ID.into(),
            versao: 1,
            pergunta: PERGUNTA.into(),
            titulo: "Momentum · colisão em ângulo".into(),
            formula: "v₁ = [m₁·v_s₁·sen(θ₂ − φ₁) + m₂·v_s₂·sen(θ₂ − φ₂)] / (m₁·sen θ₂); v₂ = (m₁·v_s₁·sen φ₁ + m₂·v_s₂·sen φ₂) / (m₂·sen θ₂)".into(),
            formula_typst: r#"v_1 = (m_1 v_(s,1) op("sen")(theta_2 - phi_1) + m_2 v_(s,2) op("sen")(theta_2 - phi_2)) / (m_1 op("sen") theta_2) \ v_2 = (m_1 v_(s,1) op("sen") phi_1 + m_2 v_(s,2) op("sen") phi_2) / (m_2 op("sen") theta_2)"#.into(),
            entradas: vec![
                angulo("theta_2", "θ_2", "Aproximação do veículo 2", None),
                massa(),
                angulo("phi", "φ", "Direção de saída", Some(GRUPO)),
                velocidade_de_saida(),
            ],
            grupos: vec![grupo_veiculos()],
            saidas: vec![
                saida("v", "v", "Velocidade no impacto", Grandeza::Velocidade, Unidade::KmH, PapelSaida::Principal, "a velocidade do veículo no impacto", Some(GRUPO)),
                saida("dv", "Δv", "Variação de velocidade (ΔV)", Grandeza::Velocidade, Unidade::KmH, PapelSaida::Intermediaria, "a variação de velocidade do veículo no impacto", Some(GRUPO)),
                saida("pdof", "α", "Direção principal da força (PDOF)", Grandeza::Angulo, Unidade::Grau, PapelSaida::Intermediaria, "a direção principal da força sobre o veículo", Some(GRUPO)),
                saida("ec", "r_K", "Energia cinética depois / antes", Grandeza::Fracao, Unidade::Pct, PapelSaida::Intermediaria, "a razão entre a energia cinética depois e antes do impacto", None),
            ],
            referencias: vec![
                FonteBibliografica {
                    autores: "Krzemień, P.; Okuniewski, M.; Murzyński, D.; Piątkowski, P.".into(),
                    ano: 2026,
                    titulo: "Analysis of uncertainty in vehicle collision calculation methods".into(),
                    veiculo: "Combustion Engines, v. 207, n. 4, p. 85-92".into(),
                    local: "Seção 4: eqs. (1) e (2) e Fig. 8 (velocidades de impacto pelos ângulos de aproximação e de saída); conclusão 4 (sensibilidade aos ângulos)".into(),
                    doi: Some("10.19206/CE-221177".into()),
                    url: Some("https://www.combustion-engines.eu/Analysis-of-uncertainty-a-vehicle-collision-calculation-methods,221177,0,2.html".into()),
                    acesso: Acesso::Aberto,
                    acessado_em: Some(ACESSO.into()),
                },
                FonteBibliografica {
                    autores: "Gloekler, T. L.".into(),
                    ano: 2022,
                    titulo: "Force Deflection and Energy Dissipation Characteristics of Motorcycle Wheels".into(),
                    veiculo: "Dissertação (Mestrado em Engenharia Mecânica), California State University, Sacramento".into(),
                    local: "Seção 1.4.1, p. 20-25: eqs. 1 a 5, Figs. 12 e 13 (caso resolvido)".into(),
                    doi: None,
                    url: Some("https://scholars.csus.edu/esploro/outputs/graduate/Force-deflection-and-energy-dissipation-characteristics/99258023263901671".into()),
                    acesso: Acesso::Aberto,
                    acessado_em: Some(ACESSO.into()),
                },
                mcnally_bartlett("Eqs. 1, 3 e 4 e Exemplo I, p. 2-6"),
                openstax("Seção 9.5, exemplo \"Traffic Collision\"; seção 9.3 (impulso e variação da quantidade de movimento)", "9-5-collisions-in-multiple-dimensions"),
                FonteBibliografica {
                    autores: "Johnson, N.".into(),
                    ano: 2011,
                    titulo: "Assessment of Crash Energy-Based Side Impact Reconstruction Accuracy".into(),
                    veiculo: "Dissertação (Mestrado em Engenharia Mecânica), Virginia Polytechnic Institute and State University".into(),
                    local: "p. 1 (ΔV como variação vetorial da velocidade); p. 11-14, Fig. 2 e eq. 7 (PDOF: linha do impulso, apontando para o centro de massa, medida a partir da frente do veículo)".into(),
                    doi: None,
                    url: Some("https://vtechworks.lib.vt.edu/handle/10919/76999".into()),
                    acesso: Acesso::Aberto,
                    acessado_em: Some(ACESSO.into()),
                },
            ],
            conclusao: TipoConclusao::Momentum,
        }
    }

    /// Contrato-f3, (d): `y[Y_V*]`, `y[Y_DV*]`, `y[Y_PDOF*]` e `y[Y_EC]` pela ordem de operações escrita lá.
    fn avaliar(&self, forma: &Forma, x: &[f64], y: &mut [f64]) -> Result<(), Falha> {
        let c = conta(&ler(forma, x))?;
        y[Y_EC] = c.ec;
        y[Y_V1] = c.v1;
        y[Y_DV1] = c.dv1;
        y[Y_PDOF1] = c.pdof1;
        y[Y_V2] = c.v2;
        y[Y_DV2] = c.dv2;
        y[Y_PDOF2] = c.pdof2;
        Ok(())
    }

    /// Contrato-f3, (d), os sete passos: v₁ e v₂ em m/s, os dois em km/h (casas da saída), ΔV₁, ΔV₂ e r_K.
    fn memoria(&self, forma: &Forma, x: &[f64], casas: &[i32]) -> Result<Vec<PassoMemoria>, Falha> {
        let x = ler(forma, x);
        let c = conta(&x)?;
        let m = formato::memoria;
        let graus = |v: f64| m(grandeza::de_si(Unidade::Grau, v));
        // operandos impressos: o texto e o valor que a calculadora lê
        let (m1, m2, vs1, vs2) = (m(x[X_M1]), m(x[X_M2]), m(x[X_VS1]), m(x[X_VS2]));
        let (th, p1, p2) = (graus(x[X_THETA2]), graus(x[X_PHI1]), graus(x[X_PHI2]));
        let [m1v, m2v, vs1v, vs2v, thv, p1v, p2v] = [&m1, &m2, &vs1, &vs2, &th, &p1, &p2].map(|t| le(t));
        let sen = |g: f64| mat::sen(g * mat::PI / 180.0);
        let cos = |g: f64| mat::cos(g * mat::PI / 180.0);

        // CONTRATO: teto de casas (contrato-f3 (d), regra do M2-R1/Fecho-5 da F2): cada resultado sai com seis
        // significativos (o km/h, com as casas da saída), menos as casas em que o refeito pelos operandos impressos não
        // fecha a ±1 na última casa (cancelamento entre as parcelas, razão de massas grande).
        let v1_e = c.v1;
        let v1_r = (m1v * vs1v * sen(thv - p1v) + m2v * vs2v * sen(thv - p2v)) / (m1v * sen(thv));
        let v1_t = arredondado(v1_e, fecham(v1_e, v1_r, formato::casas_significativas(v1_e, 6)));
        let v2_e = c.v2;
        let v2_r = (m1v * vs1v * sen(p1v) + m2v * vs2v * sen(p2v)) / (m2v * sen(thv));
        let v2_t = arredondado(v2_e, fecham(v2_e, v2_r, formato::casas_significativas(v2_e, 6)));
        let (v1v, v2v) = (le(&v1_t), le(&v2_t));
        let kmh = |e: f64, t: &str, j: usize| {
            let e = grandeza::de_si(Unidade::KmH, e);
            formato::arredondar(e, fecham(e, 3.6 * le(t), casas[j]))
        };
        let (v1_k, v2_k) = (kmh(v1_e, &v1_t, Y_V1), kmh(v2_e, &v2_t, Y_V2));
        let dv1_e = grandeza::de_si(Unidade::KmH, c.dv1);
        let (a, b) = (vs1v * cos(p1v) - v1v, vs1v * sen(p1v));
        let dv1_t = arredondado(dv1_e, fecham(dv1_e, 3.6 * mat::raiz(a * a + b * b), formato::casas_significativas(dv1_e, 6)));
        let dv2_e = grandeza::de_si(Unidade::KmH, c.dv2);
        let (a, b) = (vs2v * cos(p2v) - v2v * cos(thv), vs2v * sen(p2v) - v2v * sen(thv));
        let dv2_t = arredondado(dv2_e, fecham(dv2_e, 3.6 * mat::raiz(a * a + b * b), formato::casas_significativas(dv2_e, 6)));
        let ec_e = grandeza::de_si(Unidade::Pct, c.ec);
        let ec_r = 100.0 * (m1v * vs1v * vs1v + m2v * vs2v * vs2v) / (m1v * v1v * v1v + m2v * v2v * v2v);
        let ec_t = arredondado(ec_e, fecham(ec_e, ec_r, formato::casas_significativas(ec_e, 6)));

        let desc = self.descricao();
        let ms = |t: &str| formato::com_unidade(t, Unidade::MS);
        let km = |t: &str| formato::com_unidade(t, Unidade::KmH);
        // fecho F3: com fórmula e substituição, uma linha para cada e outra para o resultado (alinhadas no "="); numa
        // linha só, os passos do v e do ΔV passavam da margem do PDF
        let em_linhas = |s: &str, typst: &str, resultado: &str| match typst.split_once(" = ") {
            Some((formula, substituido)) => format!("{s} &= {formula} \\ &= {substituido} \\ &= \"{resultado}\""),
            None => format!("{s} = {typst} = \"{resultado}\""),
        };
        let passo = |simbolo: (String, String), descricao: String, expressao: &str, substituido: String, resultado: String, typst: String| PassoMemoria {
            typst: em_linhas(&simbolo.1, &typst, &resultado),
            simbolo: simbolo.0,
            descricao,
            expressao: expressao.to_string(),
            substituido,
            resultado,
        };
        let v = |i: u32| simbolo_no_item("v", Some(i));
        let dv = |i: u32| (format!("ΔV{}", simbolo_no_item("v", Some(i)).0.trim_start_matches('v')), format!("Δ V_{}", i + 1));
        let rotulo = |chave: &str, i: u32| rotulo_da_saida(&desc, chave, i);
        let q = |t: &str| format!("\"{t}\"");
        Ok(vec![
            passo(
                v(0),
                rotulo("v", 0),
                "v₁ = [m₁·v_s₁·sen(θ₂ − φ₁) + m₂·v_s₂·sen(θ₂ − φ₂)] / (m₁·sen θ₂)",
                format!("v₁ = [{m1} × {vs1} × sen{} + {m2} × {vs2} × sen{}] / ({m1} × {})", dif(&th, &p1), dif(&th, &p2), trig("sen", &th)),
                ms(&v1_t),
                format!(
                    r#"[m_1 v_(s,1) op("sen")(theta_2 - phi_1) + m_2 v_(s,2) op("sen")(theta_2 - phi_2)] / (m_1 op("sen") theta_2) = [{} times {} times op("sen"){} + {} times {} times op("sen"){}] / ({} times op("sen")({}))"#,
                    q(&m1),
                    q(&vs1),
                    dif_typst(&th, &p1),
                    q(&m2),
                    q(&vs2),
                    dif_typst(&th, &p2),
                    q(&m1),
                    grau_typst(&th)
                ),
            ),
            passo(
                v(1),
                rotulo("v", 1),
                "v₂ = (m₁·v_s₁·sen φ₁ + m₂·v_s₂·sen φ₂) / (m₂·sen θ₂)",
                format!("v₂ = ({m1} × {vs1} × {} + {m2} × {vs2} × {}) / ({m2} × {})", trig("sen", &p1), trig("sen", &p2), trig("sen", &th)),
                ms(&v2_t),
                format!(
                    r#"(m_1 v_(s,1) op("sen") phi_1 + m_2 v_(s,2) op("sen") phi_2) / (m_2 op("sen") theta_2) = ({} times {} times op("sen")({}) + {} times {} times op("sen")({})) / ({} times op("sen")({}))"#,
                    q(&m1),
                    q(&vs1),
                    grau_typst(&p1),
                    q(&m2),
                    q(&vs2),
                    grau_typst(&p2),
                    q(&m2),
                    grau_typst(&th)
                ),
            ),
            passo(v(0), rotulo("v", 0), "v₁ [km/h] = 3,6·v₁ [m/s]", format!("v₁ = 3,6 × {v1_t}"), km(&v1_k), format!(r#""3,6" times {}"#, q(&v1_t))),
            passo(v(1), rotulo("v", 1), "v₂ [km/h] = 3,6·v₂ [m/s]", format!("v₂ = 3,6 × {v2_t}"), km(&v2_k), format!(r#""3,6" times {}"#, q(&v2_t))),
            // CONTRATO: o ΔV com "3,6·" na expressão (os operandos estão em m/s e o resultado em km/h, como pede (d)):
            // sem o fator, a conta da linha não dá o número impresso.
            passo(
                dv(0),
                rotulo("dv", 0),
                "ΔV₁ [km/h] = 3,6·√[(v_s₁·cos φ₁ − v₁)² + (v_s₁·sen φ₁)²]",
                format!("ΔV₁ = 3,6 × √[({vs1} × {} − {v1_t})² + ({vs1} × {})²]", trig("cos", &p1), trig("sen", &p1)),
                km(&dv1_t),
                format!(
                    r#""3,6" sqrt((v_(s,1) cos phi_1 - v_1)^2 + (v_(s,1) op("sen") phi_1)^2) = "3,6" times sqrt(({} times cos({}) - {})^2 + ({} times op("sen")({}))^2)"#,
                    q(&vs1),
                    grau_typst(&p1),
                    q(&v1_t),
                    q(&vs1),
                    grau_typst(&p1)
                ),
            ),
            passo(
                dv(1),
                rotulo("dv", 1),
                "ΔV₂ [km/h] = 3,6·√[(v_s₂·cos φ₂ − v₂·cos θ₂)² + (v_s₂·sen φ₂ − v₂·sen θ₂)²]",
                format!(
                    "ΔV₂ = 3,6 × √[({vs2} × {} − {v2_t} × {})² + ({vs2} × {} − {v2_t} × {})²]",
                    trig("cos", &p2),
                    trig("cos", &th),
                    trig("sen", &p2),
                    trig("sen", &th)
                ),
                km(&dv2_t),
                format!(
                    r#""3,6" sqrt((v_(s,2) cos phi_2 - v_2 cos theta_2)^2 + (v_(s,2) op("sen") phi_2 - v_2 op("sen") theta_2)^2) = "3,6" times sqrt(({} times cos({}) - {} times cos({}))^2 + ({} times op("sen")({}) - {} times op("sen")({}))^2)"#,
                    q(&vs2),
                    grau_typst(&p2),
                    q(&v2_t),
                    grau_typst(&th),
                    q(&vs2),
                    grau_typst(&p2),
                    q(&v2_t),
                    grau_typst(&th)
                ),
            ),
            passo(
                simbolo_no_item(&desc.saidas.iter().find(|s| s.chave == "ec").map_or_else(|| "r_K".to_string(), |s| s.simbolo.clone()), None),
                rotulo("ec", 0),
                "r_K = (m₁·v_s₁² + m₂·v_s₂²)/(m₁·v₁² + m₂·v₂²)",
                format!("r_K = ({m1} × {vs1}² + {m2} × {vs2}²)/({m1} × {v1_t}² + {m2} × {v2_t}²)"),
                formato::com_unidade(&ec_t, Unidade::Pct),
                format!(
                    r#"(m_1 v_(s,1)^2 + m_2 v_(s,2)^2) / (m_1 v_1^2 + m_2 v_2^2) = ({} times {}^2 + {} times {}^2) / ({} times {}^2 + {} times {}^2)"#,
                    q(&m1),
                    q(&vs1),
                    q(&m2),
                    q(&vs2),
                    q(&m1),
                    q(&v1_t),
                    q(&m2),
                    q(&v2_t)
                ),
            ),
        ])
    }

    /// Contrato-f3, (d), pelo caso central: `aproximacao_quase_colinear` e `energia_cresce` (periciais, sem entrada);
    /// as quatro ressalvas sempre. Na ordem do catálogo.
    fn avisos(&self, forma: &Forma, ctx: &ContextoAvisos) -> Vec<Aviso> {
        let x = ler(forma, ctx.centrais);
        let mut lista = Vec::new();
        if mat::sen(x[X_THETA2]).abs() < SEN_DELTA_AVISO {
            lista.push(avisos::aviso(codigo::APROXIMACAO_QUASE_COLINEAR));
        }
        if conta(&x).is_ok_and(|c| c.ec > 1.0) {
            lista.push(avisos::aviso(codigo::ENERGIA_CRESCE));
        }
        for c in [codigo::MOMENTUM_SEM_FORCAS_EXTERNAS, codigo::VELOCIDADE_NO_IMPACTO, codigo::PDOF_PELA_APROXIMACAO, codigo::INTERVALOS_DEPENDENTES] {
            lista.push(avisos::aviso(c));
        }
        lista
    }
}

/// Número de entradas do modelo (a forma tem sempre dois veículos).
pub(crate) const NE: usize = 7;

/// As entradas na ordem `X_*`, cada uma lida por `forma.comum` (o coeficiente comum da F1; aqui nenhuma entrada é de
/// biblioteca, então é a própria posição).
fn ler(forma: &Forma, x: &[f64]) -> [f64; NE] {
    std::array::from_fn(|i| x.get(forma.comum(i)).copied().unwrap_or(f64::NAN))
}

/// Os números da conta, em SI.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Conta {
    pub v1: f64,
    pub v2: f64,
    pub dv1: f64,
    pub dv2: f64,
    pub pdof1: f64,
    pub pdof2: f64,
    pub ec: f64,
}

/// A conta de (d), da esquerda para a direita; transcendentes só pela fachada.
pub(crate) fn conta(x: &[f64; NE]) -> Result<Conta, Falha> {
    let (t2, m1, p1, vs1, m2, p2, vs2) = (x[X_THETA2], x[X_M1], x[X_PHI1], x[X_VS1], x[X_M2], x[X_PHI2], x[X_VS2]);
    let s = mat::sen(t2);
    if s.abs() < SEN_DELTA_FALHA {
        return Err(Falha(falha::QUASE_COLINEAR));
    }
    let v1 = (m1 * vs1 * mat::sen(t2 - p1) + m2 * vs2 * mat::sen(t2 - p2)) / (m1 * s);
    let v2 = (m1 * vs1 * mat::sen(p1) + m2 * vs2 * mat::sen(p2)) / (m2 * s);
    if v1 < 0.0 || v2 < 0.0 {
        return Err(Falha(falha::VELOCIDADE_NEGATIVA));
    }
    let (dx1, dy1) = (vs1 * mat::cos(p1) - v1, vs1 * mat::sen(p1));
    let (dx2, dy2) = (vs2 * mat::cos(p2) - v2 * mat::cos(t2), vs2 * mat::sen(p2) - v2 * mat::sen(t2));
    let dv1 = mat::raiz(dx1 * dx1 + dy1 * dy1);
    let dv2 = mat::raiz(dx2 * dx2 + dy2 * dy2);
    let pdof1 = pdof(0.0, dx1, dy1);
    let pdof2 = pdof(t2, dx2, dy2);
    let antes = m1 * v1 * v1 + m2 * v2 * v2;
    if antes == 0.0 {
        return Err(Falha(falha::NAO_FINITO));
    }
    let ec = (m1 * vs1 * vs1 + m2 * vs2 * vs2) / antes;
    let c = Conta { v1, v2, dv1, dv2, pdof1, pdof2, ec };
    if ![v1, v2, dv1, dv2, pdof1, pdof2, ec].iter().all(|v| v.is_finite()) {
        return Err(Falha(falha::NAO_FINITO));
    }
    Ok(c)
}

/// PDOF (rad, em (−π, π]): de onde vem a força (−ΔV) a partir da aproximação θ do próprio veículo, positiva para a
/// direita (Johnson 2011, Fig. 2 e eq. 7). Sem troca de quantidade de movimento, 0.
fn pdof(theta: f64, dx: f64, dy: f64) -> f64 {
    if dx == 0.0 && dy == 0.0 {
        return 0.0;
    }
    let volta = 2.0 * mat::PI;
    let d = theta - mat::atan2(-dy, -dx);
    let a = d - volta * (d / volta).round();
    // θ₂ vai a ±2π: uma soma só depois do arredondamento
    if a <= -mat::PI {
        a + volta
    } else {
        a
    }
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

/// De `casas` para baixo (até um algarismo significativo), as primeiras casas em que o exato e o refeito pelos
/// impressos arredondam a no máximo uma unidade da última casa um do outro.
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

/// "sen 31,9°", "sen(−20°)".
fn trig(f: &str, graus: &str) -> String {
    if graus.starts_with(formato::MENOS) {
        format!("{f}({graus}°)")
    } else {
        format!("{f} {graus}°")
    }
}

/// "(90° − 31,9°)", "(135° − (−20°))".
fn dif(a: &str, b: &str) -> String {
    if b.starts_with(formato::MENOS) {
        format!("({a}° − ({b}°))")
    } else {
        format!("({a}° − {b}°)")
    }
}

/// O ângulo em Typst, entre aspas: "\"31,9°\"".
fn grau_typst(graus: &str) -> String {
    format!("\"{graus}°\"")
}

/// `(a − b)` em Typst, o negativo entre parênteses.
fn dif_typst(a: &str, b: &str) -> String {
    if b.starts_with(formato::MENOS) {
        format!("({} - ({}))", grau_typst(a), grau_typst(b))
    } else {
        format!("({} - {})", grau_typst(a), grau_typst(b))
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    /// As constantes de limiar são os f64 mais próximos de sen 10° e sen 20° (calculados em Python, `math.sin`).
    #[test]
    fn limiares_sao_os_senos() {
        use crate::reconstrucao::mat;
        for (c, graus) in [(SEN_DELTA_FALHA, 10.0_f64), (SEN_DELTA_AVISO, 20.0)] {
            let s = mat::sen(graus * PI / 180.0);
            assert!((s - c).abs() <= f64::EPSILON * c, "{graus}°: {s} × {c}");
        }
        assert_eq!(SEN_DELTA_FALHA.to_bits(), 0.173_648_177_666_930_33_f64.to_bits());
    }
}
