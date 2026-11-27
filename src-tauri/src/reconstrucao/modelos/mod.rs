//! Registro estático dos modelos. Modelo publicado não muda: comportamento novo entra como versão nova, e o
//! cálculo gravado com a v1 refaz com a v1 para sempre. Dono: N2 (a lista da F0 já está aqui).

pub mod curva;
pub mod evitabilidade;
pub mod frenagem;
pub mod guinada;
pub mod momentum_colinear;
pub mod momentum_plano;
pub mod trechos;
// F5 (contrato-f5): energia de deformação (dois modelos) e ΔV
pub mod delta_v;
pub mod energia;

use super::modelo::Modelo;
use crate::models::reconstrucao::MedidaCroqui;

// F3: os dois de momentum no fim (a tela agrupa por pergunta: ficam sob "Qual era a velocidade?", depois dos trechos)
static REGISTRO: &[&dyn Modelo] = &[
    &frenagem::FrenagemV1,
    &trechos::TrechosV1,
    &evitabilidade::EvitabilidadeV1,
    &momentum_plano::MomentumPlanoV1,
    &momentum_colinear::MomentumColinearV1,
    // F4: guinada e velocidade crítica da curva no fim, sob "Qual era a velocidade?"
    &guinada::GuinadaV1,
    &curva::CurvaV1,
    // F5: energia de deformação e ΔV no fim, sob "Qual foi a severidade do impacto?"
    &energia::EnergiaV1,
    &energia::EnergiaEnsaioV1,
    &delta_v::DeltaVV1,
];

/// F5 (contrato-f5, (g)): modelo da F5 (o documento dele grava `esquema` 3).
pub fn da_f5(modelo_id: &str) -> bool {
    energia::da_energia(modelo_id) || modelo_id == delta_v::ID
}

/// F4 (contrato-f4, (e)): a medida do croqui que a entrada `chave` do modelo `modelo_id` aceita. Corda e flecha só nas
/// entradas `c` e `m` da guinada, e essas só aceitam a sua; toda outra entrada de croqui, o traçado ou o descontado.
pub fn medida_aceita(modelo_id: &str, chave: &str, medida: &MedidaCroqui) -> bool {
    let pedida = match (modelo_id, chave) {
        (guinada::ID, "c") => Some(MedidaCroqui::Corda),
        (guinada::ID, "m") => Some(MedidaCroqui::Flecha),
        _ => None,
    };
    match pedida {
        Some(p) => *medida == p,
        None => !matches!(medida, MedidaCroqui::Corda | MedidaCroqui::Flecha),
    }
}

/// Todos os modelos, em ordem fixa (a da tela "Novo cálculo").
pub fn registro() -> &'static [&'static dyn Modelo] {
    REGISTRO
}

/// O modelo `id` na versão `versao`.
pub fn achar(id: &str, versao: u32) -> Option<&'static dyn Modelo> {
    registro().iter().copied().find(|m| {
        let d = m.descricao();
        d.id == id && d.versao == versao
    })
}

/// A versão mais nova do modelo `id` (a que um cálculo novo usa).
pub fn atual(id: &str) -> Option<&'static dyn Modelo> {
    registro().iter().copied().filter(|m| m.descricao().id == id).max_by_key(|m| m.descricao().versao)
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn registro_sem_repeticao() {
        let ds: Vec<_> = registro().iter().map(|m| m.descricao()).collect();
        for (i, d) in ds.iter().enumerate() {
            assert!(ds[..i].iter().all(|x| (x.id.as_str(), x.versao) != (d.id.as_str(), d.versao)), "{} v{}", d.id, d.versao);
        }
        assert!(achar(frenagem::ID, 1).is_some());
        assert!(achar(frenagem::ID, 99).is_none() && achar("nao_existe", 1).is_none());
        assert_eq!(atual(frenagem::ID).unwrap().descricao().versao, 1);
        assert!(atual("nao_existe").is_none());
    }
}
