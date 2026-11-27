//! Momentum alinhado, com a velocidade do veículo 2 conhecida (contrato-f3, (d)): m₁·v₁ + m₂·v₂ = m₁·v_s₁ + m₂·v_s₂,
//! velocidades com sinal sobre a reta, positivas no sentido de marcha do veículo 1. Padrão: veículo 2 parado.
//! OpenStax, University Physics v. 1, exemplo 9.13; McNally e Bartlett 2002, eq. 1. Dono: abertura (a descrição e
//! as constantes); M4 (`avaliar`, `memoria`, `avisos`).

use crate::models::reconstrucao::{
    Aviso, DescricaoEntrada, DescricaoModelo, Distribuicao, Dominio, Grandeza, IncertezaEsperada, PapelSaida, PassoMemoria, TipoConclusao,
    TipoProcedencia, Unidade, ValorPadrao,
};

use crate::reconstrucao::avisos::codigo;
use crate::reconstrucao::modelo::{ContextoAvisos, Falha, Forma, Modelo};
use crate::reconstrucao::modelos::momentum_plano::{grupo_veiculos, massa, mcnally_bartlett, openstax, saida, velocidade_de_saida, GRUPO};

pub const ID: &str = "momentum_colinear";
pub const PERGUNTA: &str = "velocidade";
/// Premissa da velocidade do veículo 2 no padrão (entra na frase de conclusão).
pub const PREMISSA_PARADO: &str = "admitido o veículo 2 parado no impacto";

pub const X_V2: usize = 0;
pub const X_M1: usize = 1;
pub const X_VS1: usize = 2;
pub const X_M2: usize = 3;
pub const X_VS2: usize = 4;
pub const Y_V1: usize = 0;
pub const Y_EC: usize = 1;
pub const Y_DV1: usize = 2;
pub const Y_DV2: usize = 3;

pub struct MomentumColinearV1;

impl Modelo for MomentumColinearV1 {
    fn descricao(&self) -> DescricaoModelo {
        DescricaoModelo {
            id: ID.into(),
            versao: 1,
            pergunta: PERGUNTA.into(),
            titulo: "Momentum · colisão alinhada".into(),
            formula: "v₁ = (m₁·v_s₁ + m₂·v_s₂ − m₂·v₂) / m₁".into(),
            formula_typst: r#"v_1 = (m_1 v_(s,1) + m_2 v_(s,2) - m_2 v_2) / m_1"#.into(),
            entradas: vec![
                DescricaoEntrada {
                    chave: "v_2".into(),
                    simbolo: "v_2".into(),
                    rotulo: "Velocidade do veículo 2 no impacto".into(),
                    grandeza: Grandeza::Velocidade,
                    unidades: vec![Unidade::KmH, Unidade::MS],
                    dominio: Dominio { min: -100.0, max: 100.0, min_aberto: false, max_aberto: false },
                    padrao: Some(ValorPadrao { unidade: Unidade::KmH, distribuicao: Distribuicao::Fixo { valor: 0.0 } }),
                    biblioteca: vec![],
                    procedencias: vec![TipoProcedencia::Padrao, TipoProcedencia::Video, TipoProcedencia::Calculo, TipoProcedencia::Informado],
                    incerteza_esperada: IncertezaEsperada::ForaDoPadrao,
                    premissa: Some(PREMISSA_PARADO.into()),
                    grupo: None,
                },
                massa(),
                velocidade_de_saida(),
            ],
            grupos: vec![grupo_veiculos()],
            saidas: vec![
                saida("v_1", "v_1", "Velocidade do veículo 1 no impacto", Grandeza::Velocidade, Unidade::KmH, PapelSaida::Principal, "a velocidade do veículo 1 no impacto", None),
                saida("ec", "r_K", "Energia cinética depois / antes", Grandeza::Fracao, Unidade::Pct, PapelSaida::Intermediaria, "a razão entre a energia cinética depois e antes do impacto", None),
                saida("dv", "Δv", "Variação de velocidade (ΔV)", Grandeza::Velocidade, Unidade::KmH, PapelSaida::Intermediaria, "a variação de velocidade do veículo no impacto", Some(GRUPO)),
            ],
            referencias: vec![
                openstax("Seção 9.4, exemplo 9.13 (veículo parado atingido; velocidade de saída pelo arrasto)", "9-4-types-of-collisions"),
                mcnally_bartlett("Eq. 1, p. 2"),
            ],
            conclusao: TipoConclusao::ValorComIntervalo,
        }
    }

    /// Contrato-f3, (d): `y[Y_V1]`, `y[Y_EC]`, `y[Y_DV*]` pela ordem de operações escrita lá.
    fn avaliar(&self, _forma: &Forma, _x: &[f64], _y: &mut [f64]) -> Result<(), Falha> {
        Err(Falha(codigo::NAO_IMPLEMENTADO))
    }

    fn memoria(&self, _forma: &Forma, _x: &[f64], _casas: &[i32]) -> Result<Vec<PassoMemoria>, Falha> {
        Err(Falha(codigo::NAO_IMPLEMENTADO))
    }

    /// Contrato-f3, (d): `energia_cresce` pelo caso central; as três ressalvas sempre.
    fn avisos(&self, _forma: &Forma, _ctx: &ContextoAvisos) -> Vec<Aviso> {
        Vec::new()
    }
}
