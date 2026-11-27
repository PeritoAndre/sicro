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

use crate::reconstrucao::avisos::codigo;
use crate::reconstrucao::modelo::{ContextoAvisos, Falha, Forma, Modelo};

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
    fn avaliar(&self, _forma: &Forma, _x: &[f64], _y: &mut [f64]) -> Result<(), Falha> {
        Err(Falha(codigo::NAO_IMPLEMENTADO))
    }

    /// Contrato-f3, (d), passos da memória.
    fn memoria(&self, _forma: &Forma, _x: &[f64], _casas: &[i32]) -> Result<Vec<PassoMemoria>, Falha> {
        Err(Falha(codigo::NAO_IMPLEMENTADO))
    }

    /// Contrato-f3, (d): `aproximacao_quase_colinear` e `energia_cresce` pelo caso central; as três ressalvas sempre.
    fn avisos(&self, _forma: &Forma, _ctx: &ContextoAvisos) -> Vec<Aviso> {
        Vec::new()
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
