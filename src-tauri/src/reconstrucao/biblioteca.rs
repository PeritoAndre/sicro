//! Biblioteca de coeficientes citáveis: recurso embutido e versionado (`biblioteca.json`). Cada entrada traz a
//! fonte completa, o nível de conferência e onde foi conferida. Contrato, (f). Dono: B1.

use std::sync::OnceLock;

use crate::models::reconstrucao::{Biblioteca, EntradaBiblioteca};

use super::modelo::FaixaBiblioteca;

const FONTE: &str = include_str!("biblioteca.json");

/// A biblioteca embutida (lida uma vez).
pub fn biblioteca() -> &'static Biblioteca {
    static B: OnceLock<Biblioteca> = OnceLock::new();
    B.get_or_init(|| serde_json::from_str(FONTE).expect("biblioteca.json embutida"))
}

pub fn achar(id: &str) -> Option<&'static EntradaBiblioteca> {
    biblioteca().entradas.iter().find(|e| e.id == id)
}

/// Faixa de cada grandeza (SI): envoltória das entradas conferidas na fonte (`primaria_aberta` e
/// `secundaria_aberta`), na ordem em que as grandezas aparecem na biblioteca.
pub fn faixas() -> Vec<FaixaBiblioteca> {
    todo!("fecho F0: B1 (biblioteca::faixas)")
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn biblioteca_embutida_le() {
        let b = biblioteca();
        assert!(!b.versao.is_empty());
        for (i, e) in b.entradas.iter().enumerate() {
            assert!(b.entradas[..i].iter().all(|x| x.id != e.id), "id repetido: {}", e.id);
            assert_eq!(achar(&e.id).map(|x| &x.id), Some(&e.id));
        }
        assert!(achar("nao_existe").is_none());
    }
}
