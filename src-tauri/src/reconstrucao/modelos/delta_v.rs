//! ΔV de dois veículos pela energia de deformação, colisão central (contrato-f5, (d)): `E = E₁ + E₂`,
//! `ΔV₁ = √(2·E·m₂/(m₁·(m₁ + m₂)))`, `ΔV₂ = √(2·E·m₁/(m₂·(m₁ + m₂)))` (CRASH3 Technical Manual, eqs. 2.18–2.19 e 2.30;
//! Johnson 2011, eq. 5 com γ = 1). Cada energia vem de um cálculo de energia (ou informada). Descrição pronta
//! (abertura); `avaliar`, `memoria` e `avisos`: pacote M8.

use crate::models::reconstrucao::{
    Aviso, DescricaoGrupo, DescricaoModelo, DescricaoSaida, Dominio, Grandeza, IncertezaEsperada, NaturezaSaida, PapelSaida, PassoMemoria, TipoConclusao,
    TipoProcedencia, Unidade,
};

use crate::reconstrucao::avisos::codigo;
use crate::reconstrucao::modelo::{ContextoAvisos, Falha, Forma, Modelo};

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
    fn avaliar(&self, _forma: &Forma, _x: &[f64], _y: &mut [f64]) -> Result<(), Falha> {
        Err(Falha(codigo::NAO_IMPLEMENTADO))
    }

    fn memoria(&self, _forma: &Forma, _x: &[f64], _casas: &[i32]) -> Result<Vec<PassoMemoria>, Falha> {
        Err(Falha(codigo::NAO_IMPLEMENTADO))
    }

    fn avisos(&self, _forma: &Forma, _ctx: &ContextoAvisos) -> Vec<Aviso> {
        Vec::new()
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
