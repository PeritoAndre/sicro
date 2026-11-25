//! Biblioteca de coeficientes citáveis: recurso embutido e versionado (`biblioteca.json`). Cada entrada traz a
//! fonte completa, o nível de conferência e onde foi conferida. Contrato, (f). Dono: B1.
//! `faixas_de` já vem pronta da emenda da abertura (o aviso de tela `fora_da_biblioteca` depende dela): não muda.

use std::sync::OnceLock;

use crate::models::reconstrucao::{Biblioteca, Distribuicao, EntradaBiblioteca, NivelConferencia};

use super::distribuicao;
use super::grandeza;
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

/// Faixa de cada grandeza de `b` (SI): envoltória de `distribuicao::faixa` das entradas conferidas na fonte
/// (`primaria_aberta` e `secundaria_aberta`; fixo conta como ponto), na ordem em que as grandezas aparecem.
/// Entrada com distribuição inválida ou encadeada fica de fora. Pura: quem chama passa a biblioteca.
pub fn faixas_de(b: &Biblioteca) -> Vec<FaixaBiblioteca> {
    let mut faixas: Vec<FaixaBiblioteca> = Vec::new();
    for e in &b.entradas {
        if e.conferencia == NivelConferencia::NaoConferida || matches!(e.distribuicao, Distribuicao::Encadeada) || distribuicao::validar(&e.distribuicao).is_err() {
            continue;
        }
        let (lo, hi) = distribuicao::faixa(&e.distribuicao);
        // a conversão para o SI é crescente em toda unidade
        let (min, max) = (grandeza::para_si(e.unidade, lo), grandeza::para_si(e.unidade, hi));
        match faixas.iter_mut().find(|f| f.grandeza == e.grandeza) {
            Some(f) => {
                if min < f.min {
                    f.min = min;
                }
                if max > f.max {
                    f.max = max;
                }
            }
            None => faixas.push(FaixaBiblioteca { grandeza: e.grandeza.clone(), min, max }),
        }
    }
    faixas
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::models::reconstrucao::{Acesso, FonteBibliografica, Unidade};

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

    fn entrada(id: &str, grandeza: &str, unidade: Unidade, distribuicao: Distribuicao, conferencia: NivelConferencia) -> EntradaBiblioteca {
        EntradaBiblioteca {
            id: id.into(),
            grandeza: grandeza.into(),
            rotulo: id.into(),
            condicao: vec![],
            unidade,
            distribuicao,
            fonte: FonteBibliografica {
                autores: "Teste".into(),
                ano: 2026,
                titulo: "Teste".into(),
                veiculo: "Teste".into(),
                local: "—".into(),
                doi: None,
                url: None,
                acesso: Acesso::Aberto,
                acessado_em: None,
            },
            conferencia,
            conferido_em: String::new(),
            observacao: String::new(),
            conjunto: None,
        }
    }

    /// Envoltória por grandeza, só das entradas conferidas, em SI; fixo conta como ponto.
    #[test]
    fn faixas_sao_a_envoltoria_das_entradas_conferidas() {
        use NivelConferencia::{NaoConferida, PrimariaAberta, SecundariaAberta};
        let b = Biblioteca {
            versao: "teste".into(),
            entradas: vec![
                entrada("seco", "atrito", Unidade::Adim, Distribuicao::Uniforme { min: 0.7, max: 0.8 }, SecundariaAberta),
                entrada("g", "gravidade", Unidade::MS2, Distribuicao::Fixo { valor: 9.80665 }, PrimariaAberta),
                entrada("molhado", "atrito", Unidade::Adim, Distribuicao::Uniforme { min: 0.4, max: 0.5 }, PrimariaAberta),
                entrada("exemplo", "atrito", Unidade::Adim, Distribuicao::Fixo { valor: 0.85 }, SecundariaAberta),
                // fora: não conferida, inválida e encadeada
                entrada("duvidosa", "atrito", Unidade::Adim, Distribuicao::Uniforme { min: 0.1, max: 1.5 }, NaoConferida),
                entrada("quebrada", "atrito", Unidade::Adim, Distribuicao::Uniforme { min: 1.9, max: 1.0 }, PrimariaAberta),
                entrada("origem", "atrito", Unidade::Adim, Distribuicao::Encadeada, PrimariaAberta),
                // outra unidade: 50 a 90 % viram 0,5 a 0,9
                entrada("eficiencia", "eficiencia", Unidade::Pct, Distribuicao::Uniforme { min: 50.0, max: 90.0 }, PrimariaAberta),
                // só não conferida: a grandeza não ganha faixa
                entrada("sozinha", "arrasto", Unidade::Adim, Distribuicao::Fixo { valor: 0.5 }, NaoConferida),
            ],
        };
        let f = faixas_de(&b);
        let resumo: Vec<(&str, f64, f64)> = f.iter().map(|x| (x.grandeza.as_str(), x.min, x.max)).collect();
        assert_eq!(resumo, [("atrito", 0.4, 0.85), ("gravidade", 9.80665, 9.80665), ("eficiencia", 0.5, 0.9)]);
        // normal entra pela faixa de 95 %
        let n = Biblioteca {
            versao: "t".into(),
            entradas: vec![entrada("n", "atrito", Unidade::Adim, Distribuicao::Normal { media: 0.85, desvio: 0.05, min: None, max: None }, SecundariaAberta)],
        };
        let f = faixas_de(&n);
        assert!((f[0].min - 0.752).abs() < 1e-3 && (f[0].max - 0.948).abs() < 1e-3);
        assert!(faixas_de(&Biblioteca { versao: "0".into(), entradas: vec![] }).is_empty());
    }
}
