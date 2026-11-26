//! Biblioteca de coeficientes citáveis: recurso embutido e versionado (`biblioteca.json`). Cada entrada traz a
//! fonte completa, o nível de conferência e onde foi conferida. Contrato, (f). Dono: B1.
//! `faixas_de` já vem pronta da emenda da abertura (o aviso de tela `fora_da_biblioteca` depende dela): não muda.
//! Semente 2026.11: só o que o B1 leu em fonte aberta (decisão do dono, Q8); o trecho lido de cada número está em
//! `conferido_em` e em `adendos/f0/B1-construcao.md`. Entrada publicada não muda nem tem o `id` reaproveitado.

use std::sync::OnceLock;

use crate::models::reconstrucao::{Biblioteca, Distribuicao, EntradaBiblioteca, NivelConferencia, ResumoBiblioteca};

use super::distribuicao;
use super::formato;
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

/// Valor da entrada para a lista de escolha (F1, abertura): fixo "9,80665 m/s²"; faixa "0,8 – 1,2"; normal
/// "0,45 · u = 0,09" (média e incerteza-padrão, como digitadas; o corte da truncada fica no editor). Encadeada: vazio.
pub fn resumo_de(e: &EntradaBiblioteca) -> String {
    use formato::{com_unidade, curto};
    match e.distribuicao {
        Distribuicao::Fixo { valor } => com_unidade(&curto(valor), e.unidade),
        Distribuicao::Uniforme { min, max } | Distribuicao::Triangular { min, max, .. } => com_unidade(&formato::faixa(&curto(min), &curto(max)), e.unidade),
        Distribuicao::Normal { media, desvio, .. } => format!("{} · u = {}", com_unidade(&curto(media), e.unidade), com_unidade(&curto(desvio), e.unidade)),
        Distribuicao::Encadeada => String::new(),
    }
}

/// Os resumos de todas as entradas de `b`, na ordem delas (comando `reconstrucao_resumos_biblioteca`).
pub fn resumos(b: &Biblioteca) -> Vec<ResumoBiblioteca> {
    b.entradas.iter().map(|e| ResumoBiblioteca { id: e.id.clone(), texto: resumo_de(e) }).collect()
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

    // ------------------------------------------------------------------ B1: a semente contra as regras de (f)

    use crate::reconstrucao::modelos;

    /// "AAAA-MM-DD" de uma data que existe.
    fn data_iso(s: &str) -> bool {
        let b = s.as_bytes();
        b.len() == 10 && b[4] == b'-' && b[7] == b'-' && s.chars().filter(char::is_ascii_digit).count() == 8 && chrono::NaiveDate::parse_from_str(s, "%Y-%m-%d").is_ok()
    }

    fn snake_case(s: &str) -> bool {
        s.starts_with(|c: char| c.is_ascii_lowercase()) && s.split('_').all(|p| !p.is_empty() && p.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit()))
    }

    /// Fonte completa de (f), campo a campo: o nome de cada campo que falha.
    fn falhas_da_fonte(f: &FonteBibliografica) -> Vec<&'static str> {
        let cheio = |s: &str| !s.trim().is_empty();
        let tem = |o: &Option<String>| o.as_deref().is_some_and(cheio);
        let mut r = Vec::new();
        for (campo, texto) in [("autores", &f.autores), ("titulo", &f.titulo), ("veiculo", &f.veiculo), ("local", &f.local)] {
            if !cheio(texto) {
                r.push(campo);
            }
        }
        let ano_do_acesso = f.acessado_em.as_deref().and_then(|d| d.get(..4)?.parse::<u32>().ok()).unwrap_or(2100);
        if !(1800..=ano_do_acesso).contains(&f.ano) {
            r.push("ano");
        }
        if f.acesso == Acesso::Aberto && !tem(&f.doi) && !tem(&f.url) {
            r.push("doi_ou_url");
        }
        if f.doi.as_deref().is_some_and(|d| !d.starts_with("10.") || !d.contains('/')) {
            r.push("doi");
        }
        if f.url.as_deref().is_some_and(|u| !u.starts_with("https://") && !u.starts_with("http://")) {
            r.push("url");
        }
        // ABNT NBR 6023: documento em linha leva "Acesso em"
        if (tem(&f.url) && f.acessado_em.is_none()) || f.acessado_em.as_deref().is_some_and(|d| !data_iso(d)) {
            r.push("acessado_em");
        }
        r
    }

    /// Regras do aceite do B1 para uma entrada; vazio = cumpre. Unidade e domínio contra cada entrada de modelo que
    /// aceita a grandeza (regra das procedências: a unidade é a da cópia, e o suporte tem de caber no domínio).
    fn falhas(e: &EntradaBiblioteca) -> Vec<String> {
        let mut r: Vec<String> = falhas_da_fonte(&e.fonte).into_iter().map(|c| format!("fonte.{c}")).collect();
        if !snake_case(&e.id) {
            r.push("id".into());
        }
        if e.rotulo.trim().is_empty() {
            r.push("rotulo".into());
        }
        if e.condicao.iter().any(|c| !snake_case(&c.chave) || c.valor.trim().is_empty()) {
            r.push("condicao".into());
        }
        if e.conferencia == NivelConferencia::NaoConferida {
            r.push("conferencia".into());
        }
        // o trecho lido vai entre aspas
        if !e.conferido_em.find('“').zip(e.conferido_em.rfind('”')).is_some_and(|(a, b)| a < b) {
            r.push("conferido_em".into());
        }
        let forma = matches!(e.distribuicao, Distribuicao::Fixo { .. } | Distribuicao::Uniforme { .. } | Distribuicao::Normal { .. });
        let valida = forma && distribuicao::validar(&e.distribuicao).is_ok();
        if !valida {
            r.push("distribuicao".into());
        }
        let mut usos = 0;
        for m in modelos::registro() {
            let d = m.descricao();
            for de in d.entradas.iter().filter(|de| de.biblioteca.contains(&e.grandeza)) {
                usos += 1;
                if !de.unidades.contains(&e.unidade) || !grandeza::aceita(de.grandeza, e.unidade) {
                    r.push(format!("unidade em {}.{}", d.id, de.chave));
                    continue;
                }
                if !valida {
                    continue;
                }
                let (lo, hi) = distribuicao::faixa(&e.distribuicao);
                let dm = de.dominio;
                let dentro = |x: f64| {
                    let x = grandeza::para_si(e.unidade, x);
                    (x > dm.min || (x == dm.min && !dm.min_aberto)) && (x < dm.max || (x == dm.max && !dm.max_aberto))
                };
                if !(dentro(lo) && dentro(hi)) {
                    r.push(format!("dominio em {}.{}", d.id, de.chave));
                }
            }
        }
        if usos == 0 {
            r.push("grandeza".into());
        }
        r
    }

    /// Aceite do B1: toda entrada da biblioteca embutida cumpre (f); `id` único; a versão é a data da semente.
    #[test]
    fn semente_cumpre_as_regras_da_biblioteca() {
        let b = biblioteca();
        assert_ne!(b.versao, "0");
        // "AAAA.MM"
        let mes = b.versao.get(5..).and_then(|m| m.parse::<u32>().ok());
        assert!(b.versao.len() == 7 && &b.versao[4..5] == "." && b.versao[..4].parse::<u32>().is_ok() && mes.is_some_and(|m| (1..=12).contains(&m)), "versão {}", b.versao);
        assert!(!b.entradas.is_empty());
        for (i, e) in b.entradas.iter().enumerate() {
            assert!(b.entradas[..i].iter().all(|x| x.id != e.id), "id repetido: {}", e.id);
            // a tela lista pelo rótulo
            assert!(b.entradas[..i].iter().all(|x| x.rotulo != e.rotulo), "rótulo repetido: {}", e.rotulo);
            assert_eq!(falhas(e), Vec::<String>::new(), "{}", e.id);
        }
    }

    /// As regras de `falhas` recusam cada erro (o aceite acima mede o que diz medir).
    #[test]
    fn regras_recusam_entrada_errada() {
        let atrito = achar("atrito_asfalto_seco_automovel_silva_fernandes_2026").unwrap().clone();
        let g = achar("gravidade_normal_cgpm_1901").unwrap().clone();
        assert!(falhas(&atrito).is_empty() && falhas(&g).is_empty());
        // cada erro plantado numa cópia tem de aparecer na lista, com o nome da regra
        fn recusa(base: &EntradaBiblioteca, esperado: &str, erro: fn(&mut EntradaBiblioteca)) {
            let mut e = base.clone();
            erro(&mut e);
            let f = falhas(&e);
            assert!(f.iter().any(|x| x == esperado), "{esperado}: {f:?}");
        }
        recusa(&atrito, "fonte.autores", |e| e.fonte.autores = "  ".into());
        recusa(&atrito, "fonte.titulo", |e| e.fonte.titulo.clear());
        recusa(&atrito, "fonte.veiculo", |e| e.fonte.veiculo.clear());
        recusa(&atrito, "fonte.local", |e| e.fonte.local = " ".into());
        recusa(&atrito, "fonte.ano", |e| e.fonte.ano = 0);
        recusa(&atrito, "fonte.ano", |e| e.fonte.ano = 2027);
        recusa(&atrito, "fonte.doi_ou_url", |e| (e.fonte.doi, e.fonte.url, e.fonte.acessado_em) = (None, None, None));
        recusa(&atrito, "fonte.doi", |e| e.fonte.doi = Some("SciELOPreprints.16638".into()));
        recusa(&atrito, "fonte.url", |e| e.fonte.url = Some("preprints.scielo.org".into()));
        recusa(&atrito, "fonte.acessado_em", |e| e.fonte.acessado_em = None);
        recusa(&atrito, "fonte.acessado_em", |e| e.fonte.acessado_em = Some("25/11/2026".into()));
        recusa(&atrito, "fonte.acessado_em", |e| e.fonte.acessado_em = Some("2026-02-30".into()));
        recusa(&atrito, "fonte.acessado_em", |e| e.fonte.acessado_em = Some("2026-1-25".into()));
        recusa(&atrito, "id", |e| e.id = "Atrito-Seco".into());
        recusa(&atrito, "id", |e| e.id = "atrito__seco".into());
        recusa(&atrito, "id", |e| e.id = "1_atrito".into());
        recusa(&atrito, "rotulo", |e| e.rotulo = " ".into());
        recusa(&atrito, "condicao", |e| e.condicao[0].valor.clear());
        recusa(&atrito, "conferencia", |e| e.conferencia = NivelConferencia::NaoConferida);
        recusa(&atrito, "conferido_em", |e| e.conferido_em.clear());
        recusa(&atrito, "conferido_em", |e| e.conferido_em = "Tabela 1, p. 6".into());
        recusa(&atrito, "distribuicao", |e| e.distribuicao = Distribuicao::Triangular { min: 0.8, moda: 0.85, max: 0.9 });
        recusa(&atrito, "distribuicao", |e| e.distribuicao = Distribuicao::Encadeada);
        recusa(&atrito, "distribuicao", |e| e.distribuicao = Distribuicao::Uniforme { min: 0.9, max: 0.8 });
        recusa(&atrito, "distribuicao", |e| e.distribuicao = Distribuicao::Normal { media: 0.85, desvio: 0.0, min: None, max: None });
        recusa(&atrito, "grandeza", |e| e.grandeza = "atrito_pneu_gelo".into());
        recusa(&atrito, "unidade em frenagem_trecho_unico.mu", |e| e.unidade = Unidade::Pct);
        recusa(&atrito, "dominio em frenagem_trecho_unico.mu", |e| e.distribuicao = Distribuicao::Uniforme { min: 1.5, max: 2.5 });
        recusa(&atrito, "dominio em frenagem_trecho_unico.mu", |e| e.distribuicao = Distribuicao::Fixo { valor: 0.0 });
        recusa(&g, "unidade em frenagem_trecho_unico.g", |e| e.unidade = Unidade::KmH);
        recusa(&g, "dominio em frenagem_trecho_unico.g", |e| e.distribuicao = Distribuicao::Fixo { valor: 1.62 });
    }

    /// Referência lida: autores, ano, DOI, URL e local.
    type Referencia = (&'static str, u32, Option<&'static str>, Option<&'static str>, &'static str);
    const SILVA_FERNANDES: Referencia = (
        "Silva, I. N. L.; Fernandes, É.",
        2026,
        Some("10.1590/SciELOPreprints.16638"),
        Some("https://preprints.scielo.org/index.php/scielo/preprint/view/16638"),
        "Seção 3 e Tabela 1 (valor 0,85, incerteza ± 0,05); seção 2.3 (distribuição uniforme); p. 5–6 do PDF",
    );
    const MEIRA: Referencia = (
        "Meira, H. M.",
        2011,
        None,
        Some("https://bdta.abcd.usp.br/directbitstream/4e0c733c-cb11-4fda-8adb-f8e63bfca17c/"),
        "Tabela 2, Coeficientes de Fricção, adaptada de Dukkipati et al. (2008), p. 29",
    );
    const CGPM: Referencia = (
        "Conférence Générale des Poids et Mesures (CGPM)",
        1901,
        Some("10.59161/CGPM1901DECL2F"),
        Some("https://www.bipm.org/fr/committees/cg/cgpm/3-1901/resolution-2"),
        "Déclaration 2, item 3, p. 70",
    );

    /// A semente 2026.11 é o que foi lido nas fontes (relato `adendos/f0/B1-construcao.md`): número, referência e
    /// trecho citado. Entrada publicada não muda.
    #[test]
    fn semente_2026_11_e_a_lida_nas_fontes() {
        use NivelConferencia::{PrimariaAberta, SecundariaAberta};
        let virgula = |x: f64| format!("{x:.2}").replace('.', ",");
        // (id, conferência, distribuição, referência, número no trecho citado como a fonte o escreve)
        // Silva e Fernandes (2026), seção 3 e Tabela 1: "0,85 ± 0,05"; seção 2.3: "distribuição uniforme centrada no
        // valor nominal com semi-amplitude igual à incerteza declarada"
        let mut lidas = vec![(
            "atrito_asfalto_seco_automovel_silva_fernandes_2026".to_string(),
            SecundariaAberta,
            Distribuicao::Uniforme { min: 0.80, max: 0.90 },
            SILVA_FERNANDES,
            "adotado foi de 0,85 ± 0,05".to_string(),
        )];
        // Meira (2011), Tabela 2, p. 29 (mínimo, máximo): pista seca < 48, seca > 48, molhada < 48, molhada > 48 km/h
        let tabela = [
            ("asfalto_novo", [(0.80, 1.20), (0.65, 1.00), (0.50, 0.80), (0.45, 0.75)]),
            ("asfalto_antigo", [(0.60, 0.80), (0.55, 0.70), (0.45, 0.70), (0.40, 0.65)]),
            ("cimento_novo", [(0.80, 1.20), (0.70, 1.00), (0.50, 0.80), (0.40, 0.75)]),
            ("cimento_antigo", [(0.60, 0.80), (0.60, 0.75), (0.45, 0.70), (0.45, 0.65)]),
        ];
        for (linha, faixas) in tabela {
            for ((estado, lado), (min, max)) in [("seco", "abaixo"), ("seco", "acima"), ("molhado", "abaixo"), ("molhado", "acima")].into_iter().zip(faixas) {
                let trecho = format!("“Mínimo” {}, “Máximo” {}", virgula(min), virgula(max));
                lidas.push((format!("atrito_{linha}_{estado}_{lado}_48kmh_meira_2011"), SecundariaAberta, Distribuicao::Uniforme { min, max }, MEIRA, trecho));
            }
        }
        // 3ª CGPM (1901), Declaração 2, item 3: 980,665 cm/s²
        lidas.push(("gravidade_normal_cgpm_1901".to_string(), PrimariaAberta, Distribuicao::Fixo { valor: 9.80665 }, CGPM, "pesanteur est 980,665 cm/s²".to_string()));
        for (id, conferencia, distribuicao, referencia, trecho) in &lidas {
            let e = achar(id).unwrap_or_else(|| panic!("falta {id}"));
            assert_eq!((&e.conferencia, &e.distribuicao), (conferencia, distribuicao), "{id}");
            let f = &e.fonte;
            assert_eq!((f.autores.as_str(), f.ano, f.doi.as_deref(), f.url.as_deref(), f.local.as_str()), *referencia, "{id}");
            assert!(e.conferido_em.contains(trecho.as_str()), "{id}: o trecho citado não traz {trecho}");
        }
        if biblioteca().versao == "2026.11" {
            assert_eq!(biblioteca().entradas.len(), lidas.len(), "a semente 2026.11 tem só estas entradas");
        }
    }

    /// `faixas_de(biblioteca())`: a envoltória esperada de cada grandeza que os modelos pedem.
    #[test]
    fn faixas_da_semente() {
        use modelos::frenagem::{BIB_ATRITO, BIB_GRAVIDADE};
        let f = faixas_de(biblioteca());
        let resumo: Vec<(&str, f64, f64)> = f.iter().map(|x| (x.grandeza.as_str(), x.min, x.max)).collect();
        // atrito: de 0,40 (asfalto antigo molhado, acima de 48 km/h) a 1,20 (novo e seco, abaixo de 48 km/h), Meira (2011)
        assert_eq!(resumo, [(BIB_ATRITO, 0.40, 1.20), (BIB_GRAVIDADE, 9.80665, 9.80665)]);
    }

    #[test]
    fn resumo_de_cada_distribuicao() {
        let mut e = biblioteca().entradas[0].clone();
        let com = |e: &mut EntradaBiblioteca, d: Distribuicao, u: Unidade| {
            e.distribuicao = d;
            e.unidade = u;
            resumo_de(e)
        };
        assert_eq!(com(&mut e, Distribuicao::Uniforme { min: 0.8, max: 1.2 }, Unidade::Adim), "0,8 – 1,2");
        assert_eq!(com(&mut e, Distribuicao::Fixo { valor: 9.80665 }, Unidade::MS2), "9,80665 m/s²");
        assert_eq!(com(&mut e, Distribuicao::Normal { media: 0.45, desvio: 0.09, min: None, max: None }, Unidade::Adim), "0,45 · u = 0,09");
        assert_eq!(com(&mut e, Distribuicao::Triangular { min: -3.0, moda: -2.0, max: -1.0 }, Unidade::Pct), "−3 a −1 %");
        let r = resumos(biblioteca());
        assert_eq!(r.len(), biblioteca().entradas.len());
        assert!(r.iter().zip(&biblioteca().entradas).all(|(r, e)| r.id == e.id && !r.texto.is_empty()));
    }
}
