//! Biblioteca de coeficientes citáveis: recurso embutido e versionado (`biblioteca.json`). Cada entrada traz a
//! fonte completa, o nível de conferência e onde foi conferida. Contrato, (f). Dono: B1.
//! `faixas_de` já vem pronta da emenda da abertura (o aviso de tela `fora_da_biblioteca` depende dela): não muda.
//! Semente 2026.11: só o que o B1 leu em fonte aberta (decisão de projeto, Q8); o trecho lido de cada número está em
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
        // CONTRATO: M-F1-2 (inventário): a 2026.12 acrescenta arrasto_motocicleta (teste faixas_da_semente_2026_12)
        assert_eq!(resumo[..2], [(BIB_ATRITO, 0.40, 1.20), (BIB_GRAVIDADE, 9.80665, 9.80665)]);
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

    // ------------------------------------------------------------------ B2 (F1): motocicleta deitada, Peck et al. 2014

    use modelos::trechos;

    const PECK_PISTA: &str = "arrasto_motocicleta_pista_protetor_peck_2014";
    const PECK_ENSAIO: &str = "arrasto_motocicleta_ensaio_peck_2014";

    /// Fator de arrasto ("DRAG", em −g) por evento, lido na imagem das tabelas de Peck, Focha e Gloekler (2014):
    /// Tabela 1 (p. 70), eventos 1 a 15 (8A e 9A, só terra, ficam fora da média publicada); Tabela 2 (p. 72), "DRAG GPS"
    /// e "DRAG TRADITIONAL", eventos 16 a 29.
    const TABELA_1: [f64; 15] = [0.37, 0.49, 0.60, 0.45, 0.56, 0.23, 0.50, 0.33, 0.41, 0.52, 0.41, 0.52, 0.41, 0.44, 0.49];
    const TABELA_2_GPS: [f64; 14] = [0.50, 0.60, 0.45, 0.47, 0.66, 0.47, 0.54, 0.48, 0.41, 0.39, 0.42, 0.55, 0.43, 0.41];
    const TABELA_2_TRADICIONAL: [f64; 14] = [0.49, 0.60, 0.54, 0.47, 0.90, 0.48, 0.54, 0.55, 0.46, 0.37, 0.43, 0.47, 0.41, 0.41];
    /// Velocidade inicial "Vo (m/s)": Tabela 1 (eventos 1 a 15) e Tabela 2.
    const VO_TABELA_1: [f64; 15] = [22.0, 27.0, 23.0, 25.0, 25.0, 10.0, 19.0, 27.0, 24.0, 14.0, 20.0, 41.0, 19.0, 16.0, 30.0];
    const VO_TABELA_2: [f64; 14] = [13.0, 15.2, 16.1, 17.9, 9.4, 22.4, 19.2, 15.6, 12.5, 20.6, 22.4, 21.9, 21.0, 21.0];
    /// "WEIGHT (Kg)" do Apêndice (p. 78), eventos 16 a 29.
    const MASSA_APENDICE: [u32; 14] = [210, 164, 183, 242, 44, 193, 185, 80, 75, 326, 203, 215, 260, 260];

    /// Média e desvio-padrão amostral.
    fn media_desvio(x: &[f64]) -> (f64, f64) {
        let n = x.len() as f64;
        let m = x.iter().sum::<f64>() / n;
        (m, (x.iter().map(|v| (v - m) * (v - m)).sum::<f64>() / (n - 1.0)).sqrt())
    }

    fn com_virgula(x: f64, casas: usize) -> String {
        format!("{x:.casas$}").replace('.', ",")
    }

    /// As tabelas reproduzem o que o artigo publica (média e desvio com duas casas) e o que as entradas citam (quatro).
    #[test]
    fn tabelas_de_peck_reproduzem_o_publicado() {
        let duas = |x: f64| com_virgula(x, 2);
        let (m1, s1) = media_desvio(&TABELA_1);
        let (m2, s2) = media_desvio(&TABELA_2_GPS);
        let (mt, st) = media_desvio(&TABELA_2_TRADICIONAL);
        // p. 70: -0.45 (SD = 0.09); p. 71: GPS -0.48 (SD = 0.08), tradicional -0.51 (SD = 0.13)
        assert_eq!([duas(m1), duas(s1), duas(m2), duas(s2), duas(mt), duas(st)], ["0,45", "0,09", "0,48", "0,08", "0,51", "0,13"]);
        let pista = achar(PECK_PISTA).unwrap();
        let ensaio = achar(PECK_ENSAIO).unwrap();
        assert!(pista.conferido_em.contains(&format!("média {} e desvio {}", com_virgula(m1, 4), com_virgula(s1, 4))), "{}", pista.conferido_em);
        assert!(ensaio.conferido_em.contains(&format!("média {} e desvio {}", com_virgula(m2, 4), com_virgula(s2, 4))), "{}", ensaio.conferido_em);
        // sem o ciclomotor (evento 20, o 5º da Tabela 2): 0,47 pelo GPS e 0,48 pela distância
        let sem_20 = |t: &[f64; 14]| t.iter().enumerate().filter(|(i, _)| *i != 4).map(|(_, v)| *v).collect::<Vec<_>>();
        assert_eq!((duas(media_desvio(&sem_20(&TABELA_2_GPS)).0), duas(media_desvio(&sem_20(&TABELA_2_TRADICIONAL)).0)), ("0,47".into(), "0,48".into()));
        // velocidades das condições: 36 a 148 km/h (Tabela 1) e 34 a 81 km/h, 9,4 a 22,4 m/s (Tabela 2)
        let faixa_kmh = |v: &[f64]| {
            let (lo, hi) = v.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), x| (a.min(*x), b.max(*x)));
            ((lo * 3.6).round(), (hi * 3.6).round(), lo, hi)
        };
        assert_eq!(faixa_kmh(&VO_TABELA_1), (36.0, 148.0, 10.0, 41.0));
        assert_eq!(faixa_kmh(&VO_TABELA_2), (34.0, 81.0, 9.4, 22.4));
        // massas da observação do ensaio: 44 a 326 kg; abaixo de 100 kg, 44, 75 e 80
        let mut leves: Vec<u32> = MASSA_APENDICE.iter().copied().filter(|m| *m < 100).collect();
        leves.sort_unstable();
        let (lo, hi) = (MASSA_APENDICE.iter().min().unwrap(), MASSA_APENDICE.iter().max().unwrap());
        assert_eq!((*lo, *hi, leves), (44, 326, vec![44, 75, 80]));
        assert!(ensaio.observacao.contains(&format!("Massas de {lo} a {hi} kg; três abaixo de 100 kg (44, 75 e 80 kg")), "{}", ensaio.observacao);
    }

    fn peck(local: &str) -> FonteBibliografica {
        FonteBibliografica {
            autores: "Peck, L. R.; Focha, B.; Gloekler, T. L.".into(),
            ano: 2014,
            titulo: "Motorcycle Sliding Friction for Accident Investigation".into(),
            veiculo: "Proceedings of the 10th International Motorcycle Conference (Tagungsband der 10. Internationalen Motorradkonferenz), Institut für Zweiradsicherheit (ifz), Forschungshefte Zweiradsicherheit n. 16, p. 62–78".into(),
            local: local.into(),
            doi: None,
            url: Some("https://www.ifz.de/wordpress/wp-content/uploads/2020/10/ifz_Forschungsheft_16.pdf".into()),
            acesso: Acesso::Aberto,
            acessado_em: Some("2026-11-26".into()),
        }
    }

    fn condicoes(veiculo: &str, pavimento: &str, velocidade: &str) -> Vec<crate::models::reconstrucao::CondicaoBiblioteca> {
        [("veiculo", veiculo), ("pavimento", pavimento), ("velocidade", velocidade)]
            .into_iter()
            .map(|(chave, valor)| crate::models::reconstrucao::CondicaoBiblioteca { chave: chave.into(), valor: valor.into() })
            .collect()
    }

    /// Aceite do B2 (contrato da F1, (f)): as duas entradas de Peck, campo a campo, como lidas na fonte.
    #[test]
    fn semente_2026_12_motocicleta_deitada_de_peck() {
        let b = biblioteca();
        // CONTRATO: M-F2-6 (inventário): a 2027.01 acrescenta o TPR de Lerner depois destas (teste semente_2027_01_tpr_de_lerner)
        assert!(b.versao.as_str() >= "2026.12", "{}", b.versao);
        let esperadas = [
            EntradaBiblioteca {
                id: PECK_PISTA.into(),
                grandeza: trechos::BIB_ARRASTO_MOTOCICLETA.into(),
                rotulo: "Motocicleta deitada · asfalto de pista · esportiva com protetor".into(),
                condicao: condicoes("motocicleta esportiva com protetor de quadro de plástico", "asfalto de pista de corrida", "de 36 a 148 km/h no início do deslizamento"),
                unidade: Unidade::Adim,
                // fecho F1, item 2: truncada em média ± 4 desvios (o fator de arrasto não pode ser negativo)
                distribuicao: Distribuicao::Normal { media: 0.45, desvio: 0.09, min: Some(0.09), max: Some(0.81) },
                fonte: peck("p. 70, Tabela 1, e resumo (p. 63)"),
                conferencia: NivelConferencia::PrimariaAberta,
                conferido_em: "“The average sliding drag factor for the track crashes on asphalt was -0.45 g’s (SD = 0.09)” (p. 70); 15 quedas reais em pista, GPS; a Tabela 1 dá média 0,4487 e desvio 0,0942 (conferido)".into(),
                observacao: "Desvio-padrão entre os 15 eventos, não incerteza da média; para um evento novo, o intervalo de 95 % pela t de Student (14 graus de liberdade) é cerca de 13 % mais largo que o da normal com este desvio. Média no tempo (GPS), não pela distância, que é a que a conta usa; nos ensaios de queda da mesma fonte (Tabela 2), 0,48 pelo GPS e 0,51 pela distância. Pistas NJMP e NHMS; um evento em asfalto molhado (0,41) e um em asfalto e terra (0,45). A fonte mede a rampa (de −4,7 % a 4,3 %, média 0,9 %) e não diz se o fator foi corrigido por ela; corrigir ou não muda a média em cerca de 0,01. Para motocicleta carenada a fonte cita valores menores de outros trabalhos: 0,26, 0,29 e 0,36 em ensaios e média 0,37 (desvio 0,08) numa compilação de esportivas; nos ensaios dela, duas carenadas sem protetor deram 0,47 e 0,42. Normal truncada em média ± 4 desvios (de 0,09 a 0,81): o fator de arrasto não pode ser negativo, e sem o corte a normal sorteia valores negativos; o corte tira 6·10⁻⁵ da massa.".into(),
                conjunto: None,
            },
            EntradaBiblioteca {
                id: PECK_ENSAIO.into(),
                grandeza: trechos::BIB_ARRASTO_MOTOCICLETA.into(),
                rotulo: "Motocicleta deitada · asfalto · ensaio de queda".into(),
                condicao: condicoes("14 motocicletas de tipos variados sem protetor de quadro (uma é ciclomotor; duas, esportivas carenadas)", "asfalto", "de 34 a 81 km/h na queda"),
                unidade: Unidade::Adim,
                distribuicao: Distribuicao::Normal { media: 0.48, desvio: 0.08, min: Some(0.16), max: Some(0.8) },
                fonte: peck("p. 71–72, Tabela 2"),
                conferencia: NivelConferencia::PrimariaAberta,
                conferido_em: "“The average drag factor for the controlled tests calculated via GPS methodology was -0.48 g’s (SD = 0.08)” (p. 71); a Tabela 2 (GPS) dá média 0,4843 e desvio 0,0787 (conferido)".into(),
                observacao: "Desvio-padrão entre os 14 ensaios, não incerteza da média; para um ensaio novo, o intervalo de 95 % pela t de Student (13 graus de liberdade) é cerca de 14 % mais largo que o da normal com este desvio. Queda a partir da motocicleta em pé, de 9,4 a 22,4 m/s. Massas de 44 a 326 kg; três abaixo de 100 kg (44, 75 e 80 kg; Apêndice, p. 78). Média no tempo (GPS), não pela distância, que é a que a conta usa; pela distância (velocidade inicial e distância até o centro de massa em repouso) a média foi 0,51 (desvio 0,13); sem o ciclomotor, refeito da Tabela 2: 0,47 pelo GPS e 0,48 pela distância. Normal truncada em média ± 4 desvios (de 0,16 a 0,80): o fator de arrasto não pode ser negativo, e sem o corte a normal sorteia valores negativos; o corte tira 6·10⁻⁵ da massa.".into(),
                conjunto: None,
            },
        ];
        for e in &esperadas {
            assert_eq!(achar(&e.id), Some(e), "{}", e.id);
        }
        // a 2026.12 é a 2026.11 (18 entradas, intactas pelo teste da F0) e mais estas duas, no fim
        // CONTRATO: M-F2-6 (inventário): as 20 da 2026.12 continuam as primeiras, na mesma ordem
        let n = 20;
        assert!(b.entradas.len() >= n);
        assert_eq!(&b.entradas[n - 2..n], &esperadas[..]);
        assert!(b.entradas[..n - 2].iter().all(|e| e.grandeza != trechos::BIB_ARRASTO_MOTOCICLETA));
    }

    /// `arrasto_motocicleta` abastece só o fator de arrasto (`fa`) do modelo de trechos.
    #[test]
    fn arrasto_motocicleta_so_abastece_fa_dos_trechos() {
        let mut usos = Vec::new();
        for m in modelos::registro() {
            let d = m.descricao();
            for de in d.entradas.iter().filter(|de| de.biblioteca.iter().any(|g| g == trechos::BIB_ARRASTO_MOTOCICLETA)) {
                usos.push((d.id.clone(), de.chave.clone()));
            }
        }
        assert_eq!(usos, [(trechos::ID.to_string(), "fa".to_string())]);
    }

    /// `faixas_de` da 2026.12: a grandeza nova pela regra da F0 (normal: média ± Z_975·desvio), envoltória das duas
    /// entradas de Peck; as da 2026.11 não mudam.
    #[test]
    fn faixas_da_semente_2026_12() {
        use modelos::frenagem::{BIB_ATRITO, BIB_GRAVIDADE};
        let f = faixas_de(biblioteca());
        let resumo: Vec<(&str, f64, f64)> = f.iter().map(|x| (x.grandeza.as_str(), x.min, x.max)).collect();
        assert_eq!(resumo[..2], [(BIB_ATRITO, 0.40, 1.20), (BIB_GRAVIDADE, 9.80665, 9.80665)]);
        // CONTRATO: M-F2-6 (inventário): a 2027.01 acrescenta tempo_percepcao_reacao em 4º (teste faixas_da_semente_2027_01)
        assert!(resumo.len() >= 3);
        let (g, min, max) = resumo[2];
        assert_eq!(g, trechos::BIB_ARRASTO_MOTOCICLETA);
        // por fora: 0,45 − 1,959964 × 0,09 (pista) e 0,48 + 1,959964 × 0,08 (ensaio), refeitos em Python
        assert!((min - 0.273_603_241_4).abs() < 1e-9 && (max - 0.636_797_118_8).abs() < 1e-9, "{min} {max}");
    }

    #[test]
    fn resumos_de_peck() {
        let r = resumos(biblioteca());
        let texto = |id: &str| r.iter().find(|x| x.id == id).map(|x| x.texto.clone());
        assert_eq!((texto(PECK_PISTA), texto(PECK_ENSAIO)), (Some("0,45 · u = 0,09".into()), Some("0,48 · u = 0,08".into())));
    }

    // ------------------------------------------------------------------ B3 (F2): tempo de percepção-reação, Lerner et al. 1995

    use modelos::evitabilidade;

    const LERNER: &str = "tpr_surpresa_objeto_dia_lerner_1995";

    /// Tabela 7 (p. 37 do FHWA-RD-93-168, lida na imagem): "All (n=56)": média, desvio, mediana, percentil 85 (s).
    const TABELA_7_TODOS: (u32, f64, f64, f64, f64) = (56, 1.51, 0.39, 1.44, 1.91);
    /// Tabela 7, n por idade: 20–40, 65–69, 70 ou mais.
    const TABELA_7_IDADES: [u32; 3] = [14, 18, 24];
    /// Corte da truncada, em desvios (contrato (f)).
    const K_CORTE: f64 = 3.5;

    /// O que a normal da entrada reproduz da Tabela 7, e o corte que a observação declara.
    #[test]
    fn lerner_reproduz_o_publicado() {
        let (n, media, desvio, mediana, p85) = TABELA_7_TODOS;
        let e = achar(LERNER).unwrap();
        let Distribuicao::Normal { media: m, desvio: s, min: Some(lo), max: Some(hi) } = e.distribuicao else { panic!("{:?}", e.distribuicao) };
        assert_eq!((m, s), (media, desvio));
        // o trecho citado é a linha da tabela, como impressa
        let linha = format!("“All (n={n}) {media:.2} ({}) {mediana:.2} {p85:.2}”", format!("{desvio:.2}").trim_start_matches('0'));
        assert!(e.conferido_em.contains(&linha), "{linha} / {}", e.conferido_em);
        // a normal reproduz o percentil 85 publicado com as duas casas da tabela; a mediana não (1,51 × 1,44)
        let q85 = media + desvio * distribuicao::phi_inv(0.85);
        assert_eq!(com_virgula(q85, 2), com_virgula(p85, 2));
        assert_ne!(com_virgula(media, 2), com_virgula(mediana, 2));
        let obs = &e.observacao;
        assert!(obs.contains(&format!("Mediana {} s e percentil 85 {} s publicados (a normal dá {} e {})", com_virgula(mediana, 2), com_virgula(p85, 2), com_virgula(media, 2), com_virgula(q85, 2))), "{obs}");
        // corte em média ± 3,5 desvios; ± 4 sairia do domínio de t_pr, (0, 10]
        assert!((lo - (media - K_CORTE * desvio)).abs() < 1e-12 && (hi - (media + K_CORTE * desvio)).abs() < 1e-12, "{lo} {hi}");
        assert!(media - 4.0 * desvio <= 0.0 && lo > 0.0);
        let cortada = 2.0 * distribuicao::phi(-K_CORTE);
        // refeito em Python (statistics.NormalDist): 4,6526·10⁻⁴
        assert!((cortada - 4.652_581_580_7e-4).abs() < 1e-12, "{cortada}");
        assert!(obs.contains(&format!("Normal truncada em média ± 3,5 desvios ({} s a {} s; corta {} % da massa)", com_virgula(lo, 3), com_virgula(hi, 3), com_virgula(100.0 * cortada, 2))), "{obs}");
        // revisão B3: o corte de baixo fica bem abaixo do mais rápido observado (Figura 5, p. 38, ≈ 0,68 s no
        // gráfico); a massa da truncada abaixo de 0,7 s, refeita em Python: 1,868·10⁻²
        let abaixo = (distribuicao::phi((0.7 - media) / desvio) - distribuicao::phi(-K_CORTE)) / (1.0 - cortada);
        assert!((abaixo - 1.868_039_186e-2).abs() < 1e-9, "{abaixo}");
        assert!(obs.contains("o mais rápido, cerca de 0,7 s (Figura 5, p. 38, lido no gráfico)"), "{obs}");
        assert!(obs.contains(&format!("abaixo de 0,7 s fica {} % da massa sorteada", com_virgula(100.0 * abaixo, 1))), "{obs}");
        // a condição traz a amostra da tabela
        let [a, b, c] = TABELA_7_IDADES;
        assert_eq!(a + b + c, n);
        let condutores = e.condicao.iter().find(|x| x.chave == "condutores").map(|x| x.valor.as_str());
        assert_eq!(condutores, Some(format!("{n} que frearam: {a} de 20 a 40 anos, {b} de 65 a 69, {c} de 70 ou mais").as_str()));
    }

    fn lerner_fonte() -> FonteBibliografica {
        FonteBibliografica {
            autores: "Lerner, N. D.; Huey, R. W.; McGee, H. W.; Sullivan, A.".into(),
            ano: 1995,
            titulo: "Older Driver Perception-Reaction Time for Intersection Sight Distance and Object Detection. Volume I: Final Report".into(),
            veiculo: "Federal Highway Administration, relatório FHWA-RD-93-168".into(),
            local: "Tabela 7 e método (p. 33–37)".into(),
            doi: None,
            url: Some("https://rosap.ntl.bts.gov/view/dot/68123".into()),
            acesso: Acesso::Aberto,
            acessado_em: Some("2026-11-27".into()),
        }
    }

    /// Aceite do B3 (contrato da F2, (f)): a entrada de Lerner, campo a campo, como lida na fonte; a 2027.01 é a
    /// 2026.12 e mais ela, no fim.
    #[test]
    fn semente_2027_01_tpr_de_lerner() {
        let b = biblioteca();
        assert!(b.versao.as_str() >= "2027.01", "{}", b.versao); // CONTRATO: M-F5-12 (inventário): a 2027.02 acrescenta a rigidez de Hicks depois desta
        let condicao = [
            ("estimulo", "barril amarelo que surge de trás da vegetação rolando em direção à pista, cerca de 61 m à frente (tempo até a colisão ≈ 3,4 s), retido no acostamento"),
            ("expectativa", "surpresa"),
            ("luz", "dia, pista seca"),
            ("velocidade", "cerca de 64 km/h"),
            ("veiculo", "carro do próprio participante, via fechada ao tráfego"),
            ("medida", "do surgimento do objeto até o pé no freio (sensor no pedal na 1ª fase; luz de freio na 2ª)"),
            ("condutores", "56 que frearam: 14 de 20 a 40 anos, 18 de 65 a 69, 24 de 70 ou mais"),
        ]
        .into_iter()
        .map(|(chave, valor)| crate::models::reconstrucao::CondicaoBiblioteca { chave: chave.into(), valor: valor.into() })
        .collect();
        let esperada = EntradaBiblioteca {
            id: LERNER.into(),
            grandeza: evitabilidade::BIB_TPR.into(),
            rotulo: "Surpresa · objeto na via · dia".into(),
            condicao,
            unidade: Unidade::S,
            distribuicao: Distribuicao::Normal { media: 1.51, desvio: 0.39, min: Some(0.145), max: Some(2.875) },
            fonte: lerner_fonte(),
            conferencia: NivelConferencia::PrimariaAberta,
            conferido_em: "“All (n=56) 1.51 (.39) 1.44 1.91” (Tabela 7, p. 37: média (desvio), mediana e percentil 85); “All sessions for the SSD PRT study were conducted in daytime” (p. 34)".into(),
            observacao: "Só quem freou: dos 116 com registro válido (de 253 testados), 59 frearam (os outros só desviaram ou não fizeram manobra visível) e 56 tiveram o tempo medido. Os condutores julgavam que o estudo avaliava a qualidade da via (p. 34). Mediana 1,44 s e percentil 85 1,91 s publicados (a normal dá 1,51 e 1,91); o mais lento, 2,54 s; o mais rápido, cerca de 0,7 s (Figura 5, p. 38, lido no gráfico); sem diferença significativa por idade nem sexo; distribuição bimodal no grupo de 20 a 40 anos (p. 36–37). Normal truncada em média ± 3,5 desvios (0,145 s a 2,875 s; corta 0,05 % da massa); abaixo de 0,7 s fica 1,9 % da massa sorteada.".into(),
            conjunto: None,
        };
        assert_eq!(achar(LERNER), Some(&esperada));
        let n = 21; // CONTRATO: M-F5-12 (inventário): Lerner segue a 21ª entrada
        assert!(b.entradas.len() >= n); // CONTRATO: M-F5-12 (inventário): a contagem exata fica em entradas_publicadas_nao_mudam
        assert_eq!(b.entradas[n - 1], esperada);
        assert!(b.entradas.iter().enumerate().all(|(k, e)| k == n - 1 || e.grandeza != evitabilidade::BIB_TPR)); // CONTRATO: M-F5-12 (inventário): Lerner segue o único TPR da biblioteca inteira
    }

    /// `tempo_percepcao_reacao` abastece só o `t_pr` do modelo de evitabilidade.
    #[test]
    fn tempo_percepcao_reacao_so_abastece_t_pr_da_evitabilidade() {
        let mut usos = Vec::new();
        for m in modelos::registro() {
            let d = m.descricao();
            for de in d.entradas.iter().filter(|de| de.biblioteca.iter().any(|g| g == evitabilidade::BIB_TPR)) {
                usos.push((d.id.clone(), de.chave.clone()));
            }
        }
        assert_eq!(usos, [(evitabilidade::ID.to_string(), "t_pr".to_string())]);
    }

    /// `faixas_de` da 2027.01: a grandeza nova em 4º, pela regra da F0 (média ± Z_975·desvio, dentro do corte);
    /// as três de antes não mudam.
    #[test]
    fn faixas_da_semente_2027_01() {
        use modelos::frenagem::{BIB_ATRITO, BIB_GRAVIDADE};
        let f = faixas_de(biblioteca());
        let resumo: Vec<(&str, f64, f64)> = f.iter().map(|x| (x.grandeza.as_str(), x.min, x.max)).collect();
        assert!(resumo.len() >= 4); // CONTRATO: M-F5-12 (inventário): a 2027.02 acrescenta rigidez_a e rigidez_b em 5º e 6º (b4_testes::faixas_da_rigidez)
        assert_eq!(resumo[..2], [(BIB_ATRITO, 0.40, 1.20), (BIB_GRAVIDADE, 9.80665, 9.80665)]);
        assert_eq!(resumo[2].0, trechos::BIB_ARRASTO_MOTOCICLETA);
        assert!((resumo[2].1 - 0.273_603_241_4).abs() < 1e-9 && (resumo[2].2 - 0.636_797_118_8).abs() < 1e-9);
        let (g, min, max) = resumo[3];
        assert_eq!(g, evitabilidade::BIB_TPR);
        // por fora (Python): 1,51 ∓ 1,959963984540054 × 0,39
        assert!((min - 0.745_614_046_0).abs() < 1e-9 && (max - 2.274_385_954_0).abs() < 1e-9, "{min} {max}");
    }

    /// Revisão B3: entrada publicada não muda, campo nenhum (rótulo, condição e observação inclusive; o teste da
    /// F0 só prende número, referência e trecho). SHA-256 do JSON compacto de cada versão publicada, na ordem; o
    /// mesmo que o Python dá (`json.dumps(…, ensure_ascii=False, separators=(",", ":"))`) sobre o arquivo de `f3f8547`.
    #[test]
    fn entradas_publicadas_nao_mudam() {
        use sha2::{Digest, Sha256};
        let e = &biblioteca().entradas;
        let hash = |r: std::ops::Range<usize>| format!("{:x}", Sha256::digest(serde_json::to_vec(&e[r]).unwrap()));
        let publicadas = [
            ("2026.11", 0..18, "dc5285608120161b59c8efaa84a62cf937d3f62806a9ed4120e1aaa707b2d5c0"),
            ("2026.12", 18..20, "d1db4d3114e725965318045b7135c5953bd08f23012cdc3f6a42207b4f3f0488"),
            ("2027.01", 20..21, "2e9e44c8522b43831cdc5116d3775e704313b96d1363aa73fd79b85efa09d9ad"),
            ("2027.02", 21..89, "a18917a89fa4b9c72d0779553727699e3d4021df3abebc040a25499fa013dcc8"), // CONTRATO: M-F5-12 (inventário): a rigidez de Hicks (B4)
        ];
        assert_eq!(e.len(), 89); // CONTRATO: M-F5-12 (inventário): 21 + 68 da 2027.02
        for (versao, r, esperado) in publicadas {
            assert_eq!(hash(r.clone()), esperado, "{versao}");
        }
    }

    #[test]
    fn resumo_de_lerner() {
        let r = resumos(biblioteca());
        assert_eq!(r.iter().find(|x| x.id == LERNER).map(|x| x.texto.as_str()), Some("1,51 s · u = 0,39 s"));
    }
}
