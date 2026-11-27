//! Velocidade crítica da curva (contrato-f4, (d)): a mesma física da guinada com o raio da via informado,
//! `v_c = √(g·R·(μ + e)/(1 − μ·e))` (NCHRP 774, eq. 6). Responde "a que velocidade a curva comporta" no atrito
//! disponível informado (não o de projeto). Descrição pronta (abertura); `avaliar`, `memoria`, `avisos`: pacote M6.

use crate::models::reconstrucao::{
    Acesso, Aviso, DescricaoModelo, DescricaoSaida, Dominio, FonteBibliografica, Grandeza, IncertezaEsperada, NaturezaSaida, PapelSaida,
    PassoMemoria, TipoConclusao, TipoProcedencia, Unidade,
};

use crate::reconstrucao::avisos::codigo;
use crate::reconstrucao::modelo::{ContextoAvisos, Falha, Forma, Modelo};

use super::guinada::{entrada, entradas_da_pista, referencia_nchrp};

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
                frase: "a velocidade crítica da curva, a maior com que ela é percorrida sem derrapagem com esse atrito".into(),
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
            ],
            conclusao: TipoConclusao::ValorComIntervalo,
        }
    }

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
