// B4 (F5): biblioteca de rigidez A e B por classe, Hicks 1993, Tabelas 1 e 3 (contrato-f5, (h) e M-F5-18).
// Os números abaixo foram lidos nas páginas renderizadas do PDF (p. 57 e 58, 300 dpi) e da Tabela 1.2 do manual do
// CRASH3 (p. 1.56–1.57); relato em `adendos/f5/B4-construcao.md`, conta por fora em `B4-referencia.py`.
use crate::models::reconstrucao::*;
use crate::reconstrucao::avisos::codigo;
use crate::reconstrucao::biblioteca::{achar, biblioteca, faixas_de, resumo_de, resumos};
use crate::reconstrucao::calculo::{self, CENARIO_BASE};
use crate::reconstrucao::grandeza;
use crate::reconstrucao::modelo::Modelo;
use crate::reconstrucao::modelos::{self, energia};

/// Tabela 1 (p. 57), bloco "CRASH3 Crush Coefficients": (setor, classe, A lb/in, B lb/in², A e B da Tabela 1.2 do
/// manual, ao inteiro). As classes 5 e 6 dividem a coluna; a lateral não tem classe 7 ("–").
const TAB1: [(&str, u32, f64, f64, u32, u32); 20] = [
    ("frente", 1, 301.5, 47.0, 302, 47),
    ("frente", 2, 259.4, 43.2, 259, 43),
    ("frente", 3, 317.4, 55.9, 317, 56),
    ("frente", 4, 355.9, 33.8, 356, 34),
    ("frente", 5, 325.2, 37.0, 325, 37),
    ("frente", 6, 325.2, 37.0, 325, 37),
    ("frente", 7, 383.0, 125.0, 383, 126),
    ("lateral", 1, 77.2, 36.7, 77, 37),
    ("lateral", 2, 140.4, 66.7, 140, 67),
    ("lateral", 3, 173.3, 57.1, 173, 57),
    ("lateral", 4, 143.0, 50.4, 143, 50),
    ("lateral", 5, 176.5, 47.1, 177, 47),
    ("lateral", 6, 176.5, 47.1, 177, 47),
    ("traseira", 1, 365.7, 38.1, 366, 38),
    ("traseira", 2, 390.5, 40.7, 391, 41),
    ("traseira", 3, 410.3, 43.6, 410, 44),
    ("traseira", 4, 356.6, 12.8, 357, 13),
    ("traseira", 5, 296.8, 70.1, 297, 70),
    ("traseira", 6, 296.8, 70.1, 297, 70),
    ("traseira", 7, 300.0, 55.0, 300, 55),
];

/// Tabela 3 (p. 58): (setor, classe, A, B, "Count", "Avg Wb" em décimos de polegada). Fora a lateral da classe 2
/// (117,2 / 76,2, n = 2; M-F5-18).
const TAB3: [(&str, &str, f64, f64, u32, u32); 14] = [
    ("frente", "1", 244.6, 71.2, 75, 928),
    ("frente", "2", 257.8, 72.1, 121, 979),
    ("frente", "3", 276.2, 73.4, 80, 1062),
    ("frente", "4", 283.6, 69.1, 48, 1146),
    ("frente", "5", 293.7, 81.1, 23, 1200),
    ("frente", "6", 320.8, 69.1, 3, 1265),
    ("frente", "5e6", 296.8, 79.7, 26, 1208),
    ("lateral", "1", 152.9, 141.7, 3, 948),
    ("lateral", "3", 110.6, 56.2, 5, 1051),
    ("traseira", "1", 256.6, 80.0, 30, 919),
    ("traseira", "2", 286.7, 84.8, 28, 976),
    ("traseira", "3", 266.5, 68.1, 15, 1062),
    ("traseira", "4", 287.9, 68.8, 16, 1138),
    ("traseira", "5", 250.0, 47.2, 5, 1187),
];

/// Classes da Tabela 1 pelo entre-eixos, em décimos de polegada ("Wheel Base … to"), e o nome.
const CLASSES: [(u32, u32, &str); 7] =
    [(800, 948, "mini"), (948, 1016, "subcompacto"), (1016, 1104, "compacto"), (1104, 1175, "intermediário"), (1175, 1232, "grande"), (1232, 1500, "luxo"), (1090, 1300, "van")];

const ANTIGAS: usize = 21;

/// Décimos de polegada → "94,8".
fn pol(t: u32) -> String {
    format!("{},{}", t / 10, t % 10)
}

/// Décimos de polegada → mm, × 25,4 arredondado ao mm (meio para cima), em inteiros.
fn mm(t: u32) -> u32 {
    (t * 254 + 50) / 100
}

fn entre_eixos(lo: u32, hi: u32) -> String {
    format!("entre-eixos {}–{} in ({}–{} mm)", pol(lo), pol(hi), mm(lo), mm(hi))
}

fn cond<'a>(e: &'a EntradaBiblioteca, chave: &str) -> &'a str {
    e.condicao.iter().find(|c| c.chave == chave).map(|c| c.valor.as_str()).unwrap_or_else(|| panic!("{}: sem {chave}", e.id))
}

/// O par do conjunto, conferido nos campos comuns; devolve (A, B).
fn par(conjunto: &str) -> (&'static EntradaBiblioteca, &'static EntradaBiblioteca) {
    let a = achar(&format!("{conjunto}_a")).unwrap_or_else(|| panic!("falta {conjunto}_a"));
    let b = achar(&format!("{conjunto}_b")).unwrap_or_else(|| panic!("falta {conjunto}_b"));
    assert_eq!((a.grandeza.as_str(), a.unidade, b.grandeza.as_str(), b.unidade), (energia::BIB_RIGIDEZ_A, Unidade::LbIn, energia::BIB_RIGIDEZ_B, Unidade::LbIn2), "{conjunto}");
    assert_eq!((a.conjunto.as_deref(), b.conjunto.as_deref()), (Some(conjunto), Some(conjunto)));
    assert_eq!((&a.condicao, &a.fonte, &a.conferencia, &a.observacao), (&b.condicao, &b.fonte, &b.conferencia, &b.observacao), "{conjunto}");
    (a, b)
}

fn fixo(e: &EntradaBiblioteca) -> f64 {
    match e.distribuicao {
        Distribuicao::Fixo { valor } => valor,
        ref d => panic!("{}: {d:?}", e.id),
    }
}

/// A fonte é Hicks 1993, a mesma referência do modelo, com a página da tabela.
fn fonte_de_hicks(e: &EntradaBiblioteca, local: &str) {
    let r = energia::referencia_hicks();
    let f = &e.fonte;
    assert_eq!((&f.autores, f.ano, &f.titulo, &f.veiculo, &f.doi, &f.url, f.acesso, &f.acessado_em), (&r.autores, r.ano, &r.titulo, &r.veiculo, &r.doi, &r.url, r.acesso, &r.acessado_em), "{}", e.id);
    assert_eq!(f.local, local, "{}", e.id);
}

/// Aceite: Tabela 1, os 20 pares valor a valor, com a condição (tabela, setor, classe com o entre-eixos em in e mm),
/// o trecho lido, a conferência com o manual e a observação (frota, "b₀ não informado na fonte").
#[test]
fn tabela_1_valor_a_valor() {
    for (setor, k, a, b, ma, mb) in TAB1 {
        let conj = format!("hicks1993_t1_{setor}_c{k}");
        let (ea, eb) = par(&conj);
        assert_eq!((fixo(ea), fixo(eb)), (a, b), "{conj}");
        assert_eq!((ea.rotulo.as_str(), eb.rotulo.as_str()), (format!("Tab. 1 · {setor} · classe {k} · A").as_str(), format!("Tab. 1 · {setor} · classe {k} · B").as_str()));
        let (lo, hi, nome) = CLASSES[k as usize - 1];
        assert_eq!(cond(ea, "tabela"), "Hicks 1993, Tabela 1: padrões HCCI do CRASH3");
        assert_eq!(cond(ea, "setor"), setor);
        assert_eq!(cond(ea, "classe"), format!("{k} ({nome}) · {}", entre_eixos(lo, hi)), "{conj}");
        assert_eq!(ea.conferencia, NivelConferencia::SecundariaAberta);
        fonte_de_hicks(ea, "p. 57, Tabela 1 (“CRASH3 Crush Coefficients”)");
        // o número como impresso (ponto decimal), na linha da tabela; e o do manual
        let (la, lb, lm) = match setor {
            "frente" => ("Front Offset", "Front Slope", "FRONT"),
            "lateral" => ("Side Offset", "Side Slope", "SIDE"),
            _ => ("Back Offset", "Back Slope", "REAR"),
        };
        for (e, linha, v, m, letra) in [(ea, la, a, ma, "A"), (eb, lb, b, mb, "B")] {
            assert!(e.conferido_em.starts_with(&format!("Tabela 1 (p. 57), bloco “CRASH3 Crush Coefficients:”, linha “{linha}”,")), "{}", e.conferido_em);
            assert!(e.conferido_em.contains(&format!(": “{v:.1}”; lida na página renderizada do PDF (300 dpi).")), "{}", e.conferido_em);
            assert!(e.conferido_em.contains(&format!("“{lm}”, {letra}: “{m}”")), "{}", e.conferido_em);
        }
        let obs = &ea.observacao;
        for trecho in ["b₀ não informado na fonte.", "Número de ensaios não informado na fonte.", "“THE DATA INCLUDES VEHICLE MODEL YEARS FROM THE 1970'S”", "nenhum é da frota de hoje"] {
            assert!(obs.contains(trecho), "{conj}: {trecho}");
        }
        assert_eq!(obs.contains("dividem a coluna"), k == 5 || k == 6, "{conj}");
        assert_eq!(obs.contains("B = 126"), (setor, k) == ("frente", 7), "{conj}");
    }
    // a lateral não tem classe 7
    assert!(achar("hicks1993_t1_lateral_c7_a").is_none() && achar("hicks1993_t1_lateral_c7_b").is_none());
}

/// Os números da Tabela 1 arredondados ao inteiro (meio para cima) são os da Tabela 1.2 do manual, menos o B da van
/// na frente (126 no manual, 125,0 em Hicks): leitura conferida por uma segunda fonte.
#[test]
fn tabela_1_confere_com_o_manual() {
    let inteiro = |x: f64| (x + 0.5).floor() as u32;
    let mut diferentes = Vec::new();
    for (setor, k, a, b, ma, mb) in TAB1 {
        if (inteiro(a), inteiro(b)) != (ma, mb) {
            diferentes.push((setor, k, a, b, ma, mb));
        }
    }
    assert_eq!(diferentes, [("frente", 7, 383.0, 125.0, 383, 126)]);
}

/// Aceite: Tabela 3, os 14 pares valor a valor; a classe inferida pelo entre-eixos médio (dentro do intervalo da
/// Tabela 1); o n e o entre-eixos médio em in e mm na observação; o b₀ da lateral com a contradição da fonte.
#[test]
fn tabela_3_valor_a_valor() {
    for (setor, k, a, b, n, wb) in TAB3 {
        let conj = format!("hicks1993_t3_{setor}_c{k}");
        let (ea, eb) = par(&conj);
        assert_eq!((fixo(ea), fixo(eb)), (a, b), "{conj}");
        let nome_cl = if k == "5e6" { "5 e 6" } else { k };
        assert_eq!(ea.rotulo, format!("Tab. 3 · {setor} · classe {nome_cl} · A"));
        assert_eq!(eb.rotulo, format!("Tab. 3 · {setor} · classe {nome_cl} · B"));
        assert_eq!(cond(ea, "tabela"), "Hicks 1993, Tabela 3: coeficientes de pesquisa, só automóveis");
        assert_eq!(cond(ea, "setor"), setor);
        let classe = if k == "5e6" {
            format!("5 e 6 (grande e luxo, juntas) · {}", entre_eixos(CLASSES[4].0, CLASSES[5].1))
        } else {
            let (lo, hi, nome) = CLASSES[k.parse::<usize>().unwrap() - 1];
            // a classe inferida contém o entre-eixos médio da coluna
            assert!((lo..=hi).contains(&wb), "{conj}");
            format!("{k} ({nome}) · {}", entre_eixos(lo, hi))
        };
        assert_eq!(cond(ea, "classe"), classe, "{conj}");
        assert_eq!(ea.conferencia, NivelConferencia::PrimariaAberta);
        fonte_de_hicks(ea, "p. 58, Tabela 3; p. 54 (frota, b₀, médias)");
        let (la, lb, bloco) = match setor {
            "frente" => ("Front Offset", "Front Slope", "Count (350)"),
            "lateral" => ("Side Offset", "Side Slope", "Count (10)"),
            _ => ("Rear Offset", "Rear Slope", "Count (94)"),
        };
        for (e, linha, v) in [(ea, la, a), (eb, lb, b)] {
            assert!(e.conferido_em.contains(&format!("bloco “{bloco}”, linha “{linha}”,")), "{}", e.conferido_em);
            assert!(e.conferido_em.contains(&format!("(“Count” {n}, “Avg Wb” {}): “{v:.1}”; lida na página renderizada do PDF (300 dpi).", pol(wb).replace(',', "."))), "{}", e.conferido_em);
        }
        let obs = &ea.observacao;
        assert!(obs.contains(&format!("Ensaios na coluna: {n}")), "{conj}");
        assert!(obs.contains(&format!("{} in ({} mm)", pol(wb), mm(wb))), "{conj}");
        for trecho in ["“1970-1984 vehicles” (p. 54), da frota dos EUA", "nenhum é da frota de hoje", "“there is no particular technical basis for averaging them independently” (p. 54)", "Classe inferida"] {
            assert!(obs.contains(trecho), "{conj}: {trecho}");
        }
        assert_eq!(obs.contains("“2½ mph for side impacts”, p. 54"), setor == "lateral", "{conj}");
        assert!(obs.contains("5 mph (8,05 km/h"), "{conj}");
    }
}

/// Aceite (M-F5-18): a lateral da classe 2 da Tabela 3 (n = 2) não entra; 34 pares, 68 entradas, só de Hicks.
#[test]
fn trinta_e_quatro_pares_sem_a_lateral_2_da_tabela_3() {
    assert!(achar("hicks1993_t3_lateral_c2_a").is_none() && achar("hicks1993_t3_lateral_c2_b").is_none());
    let b = biblioteca();
    let novas = &b.entradas[ANTIGAS..];
    assert_eq!(novas.len(), 68);
    assert!(novas.iter().all(|e| e.conjunto.as_deref() != Some("hicks1993_t3_lateral_c2")));
    // na ordem: Tabela 1 e Tabela 3, cada par A e depois B
    let esperados: Vec<String> =
        TAB1.iter().map(|t| format!("hicks1993_t1_{}_c{}", t.0, t.1)).chain(TAB3.iter().map(|t| format!("hicks1993_t3_{}_c{}", t.0, t.1))).flat_map(|c| [format!("{c}_a"), format!("{c}_b")]).collect();
    assert_eq!(novas.iter().map(|e| e.id.clone()).collect::<Vec<_>>(), esperados);
    let de = |g: &str| b.entradas.iter().filter(|e| e.grandeza == g).count();
    assert_eq!((de(energia::BIB_RIGIDEZ_A), de(energia::BIB_RIGIDEZ_B)), (34, 34));
    assert!(b.entradas[..ANTIGAS].iter().all(|e| e.grandeza != energia::BIB_RIGIDEZ_A && e.grandeza != energia::BIB_RIGIDEZ_B));
}

/// Versão nova; as 21 entradas publicadas com os bytes de hoje (o mesmo SHA-256 de `entradas_publicadas_nao_mudam`)
/// e a 2027.02 presa do mesmo jeito (Python: `json.dumps(…, ensure_ascii=False, separators=(",", ":"))`).
#[test]
fn semente_2027_02_e_as_publicadas() {
    use sha2::{Digest, Sha256};
    let b = biblioteca();
    assert_eq!(b.versao, "2027.02");
    let hash = |r: std::ops::Range<usize>| format!("{:x}", Sha256::digest(serde_json::to_vec(&b.entradas[r]).unwrap()));
    let publicadas = [
        ("2026.11", 0..18, "dc5285608120161b59c8efaa84a62cf937d3f62806a9ed4120e1aaa707b2d5c0"),
        ("2026.12", 18..20, "d1db4d3114e725965318045b7135c5953bd08f23012cdc3f6a42207b4f3f0488"),
        ("2027.01", 20..21, "2e9e44c8522b43831cdc5116d3775e704313b96d1363aa73fd79b85efa09d9ad"),
        ("2027.02", 21..89, "a18917a89fa4b9c72d0779553727699e3d4021df3abebc040a25499fa013dcc8"),
    ];
    assert_eq!(b.entradas.len(), 89);
    for (versao, r, esperado) in publicadas {
        assert_eq!(hash(r), esperado, "{versao}");
    }
}

/// A conversão do programa (`grandeza::para_si`, 4,4482216152605 / 0,0254) contra um caminho meu: a libra-força pela
/// massa e pela gravidade normal e a polegada pelo pé; e seis valores do `B4-referencia.py` (frações exatas).
#[test]
fn conversao_para_o_si_por_outro_caminho() {
    let lbf = 0.453_592_37 * 9.806_65;
    let polegada = 0.3048 / 12.0;
    for e in &biblioteca().entradas[ANTIGAS..] {
        let v = fixo(e);
        let esperado = match e.unidade {
            Unidade::LbIn => v * lbf / polegada,
            Unidade::LbIn2 => v * lbf / (polegada * polegada),
            u => panic!("{}: {u:?}", e.id),
        };
        let si = grandeza::para_si(e.unidade, v);
        assert!(((si - esperado) / esperado).abs() < 1e-14, "{}: {si} {esperado}", e.id);
    }
    // kN/m e kN/m² com seis casas, de B4-referencia.py
    let kilo = |id: &str| grandeza::para_si(achar(id).unwrap().unidade, fixo(achar(id).unwrap())) / 1000.0;
    for (id, esperado) in [
        ("hicks1993_t1_frente_c2_a", 45.427_901),
        ("hicks1993_t1_frente_c2_b", 297.853_515),
        ("hicks1993_t1_traseira_c3_a", 71.854_541),
        ("hicks1993_t1_traseira_c4_b", 88.252_893),
        ("hicks1993_t3_lateral_c1_b", 976.987_108),
        ("hicks1993_t3_frente_c2_a", 45.147_698),
    ] {
        assert!((kilo(id) - esperado).abs() < 5e-7, "{id}: {}", kilo(id));
    }
}

/// Aceite: faixas por grandeza (SI): A de 77,2 lb/in (Tab. 1, lateral, 1) a 410,3 lb/in (Tab. 1, traseira, 3);
/// B de 12,8 lb/in² (Tab. 1, traseira, 4) a 141,7 lb/in² (Tab. 3, lateral, 1). As quatro de antes não mudam.
#[test]
fn faixas_da_rigidez() {
    let f = faixas_de(biblioteca());
    let resumo: Vec<(&str, f64, f64)> = f.iter().map(|x| (x.grandeza.as_str(), x.min, x.max)).collect();
    assert_eq!(resumo.len(), 6);
    assert_eq!(resumo[0], (modelos::frenagem::BIB_ATRITO, 0.40, 1.20));
    assert_eq!((resumo[4].0, resumo[5].0), (energia::BIB_RIGIDEZ_A, energia::BIB_RIGIDEZ_B));
    // B4-referencia.py, item 6
    let perto = |x: f64, y: f64| ((x - y) / y).abs() < 1e-12;
    assert!(perto(resumo[4].1, 13_519.791_681_027_977) && perto(resumo[4].2, 71_854.540_501_629_26), "{:?}", resumo[4]);
    assert!(perto(resumo[5].1, 88_252.893_352_555_02) && perto(resumo[5].2, 976_987.108_441_956_8), "{:?}", resumo[5]);
}

/// Aceite: o resumo da lista de escolha na unidade da fonte.
#[test]
fn resumos_da_rigidez() {
    let r = resumos(biblioteca());
    let texto = |id: &str| r.iter().find(|x| x.id == id).map(|x| x.texto.as_str()).unwrap();
    assert_eq!([texto("hicks1993_t1_frente_c2_a"), texto("hicks1993_t1_frente_c2_b")], ["259,4 lb/in", "43,2 lb/in²"]);
    // inteiro sai sem a casa: "383 lb/in" (a fonte imprime 383.0)
    assert_eq!([texto("hicks1993_t1_frente_c7_a"), texto("hicks1993_t1_frente_c7_b")], ["383 lb/in", "125 lb/in²"]);
    let mut e = achar("hicks1993_t1_frente_c2_a").unwrap().clone();
    e.distribuicao = Distribuicao::Fixo { valor: 288.2 };
    assert_eq!(resumo_de(&e), "288,2 lb/in");
}

/// As duas grandezas abastecem só A e B do modelo da energia pelos coeficientes dados (o do ensaio deriva A e B).
#[test]
fn rigidez_so_abastece_a_e_b_da_energia() {
    let mut usos = Vec::new();
    for m in modelos::registro() {
        let d = m.descricao();
        for de in &d.entradas {
            for g in de.biblioteca.iter().filter(|g| g.as_str() == energia::BIB_RIGIDEZ_A || g.as_str() == energia::BIB_RIGIDEZ_B) {
                usos.push((d.id.clone(), de.chave.clone(), g.clone()));
            }
        }
    }
    let s = |x: &str| x.to_string();
    assert_eq!(usos, [(s(energia::ID), s("a"), s(energia::BIB_RIGIDEZ_A)), (s(energia::ID), s("b"), s(energia::BIB_RIGIDEZ_B))]);
}

/// Aceite (crítica, C11): com a biblioteca nova, o número em lb/in digitado em kN/m (288,2) e o em lb/in² digitado em
/// kN/m² (66,3) acusam `fora_da_biblioteca`; 50,47 kN/m e 457,1 kN/m² (os mesmos em SI) não.
#[test]
fn fora_da_biblioteca_acusa_a_unidade_trocada() {
    let modelo = energia::EnergiaV1.descricao();
    let informado = |chave: &str, u: Unidade, v: f64| EntradaVinculada {
        chave: chave.into(),
        item: 0,
        unidade: u,
        distribuicao: Distribuicao::Fixo { valor: v },
        procedencia: Procedencia::Informado(ProcInformado { fonte: "Ensaio".into() }),
    };
    let numero = |v: f64| Numero { v, t: String::new() };
    let resumo = |e: &EntradaVinculada| {
        let Distribuicao::Fixo { valor } = e.distribuicao else { unreachable!() };
        EntradaResumo { chave: e.chave.clone(), item: 0, unidade: e.unidade, central: numero(valor), faixa: "fixo".into(), incerteza: OrigemIncerteza::Nenhuma, incerteza_padrao: numero(0.0) }
    };
    let acusa = |a: f64, b: f64| {
        let entradas = [informado("a", Unidade::KnM, a), informado("b", Unidade::KnM2, b)];
        let base = ResultadoCenario {
            chave: CENARIO_BASE.into(),
            validas: 1,
            falhas: vec![],
            entradas: entradas.iter().map(resumo).collect(),
            saidas: vec![],
            probabilidades: vec![],
            viradas: vec![],
            memoria: vec![],
            falhas_texto: String::new(),
        };
        let r = ResultadoCalculo { n: 1, cenarios: vec![base], avisos: vec![], conclusao: String::new() };
        let avisos = calculo::fora_da_biblioteca(&entradas, &r, &modelo, &faixas_de(biblioteca()));
        avisos.iter().map(|x| (x.codigo.clone(), x.chave.clone().unwrap_or_default())).collect::<Vec<_>>()
    };
    let fora = |k: &str| (codigo::FORA_DA_BIBLIOTECA.to_string(), k.to_string());
    assert_eq!(acusa(288.2, 66.3), [fora("a"), fora("b")]);
    assert_eq!(acusa(50.47, 457.1), Vec::<(String, String)>::new());
    assert_eq!(acusa(288.2, 457.1), [fora("a")]);
    assert_eq!(acusa(50.47, 66.3), [fora("b")]);
    // sem a biblioteca nova não há faixa de rigidez: nada acusa (a guarda vem destas entradas)
    let antigas = Biblioteca { versao: "2027.01".into(), entradas: biblioteca().entradas[..ANTIGAS].to_vec() };
    assert!(faixas_de(&antigas).iter().all(|f| f.grandeza != energia::BIB_RIGIDEZ_A && f.grandeza != energia::BIB_RIGIDEZ_B));
}

/// `fora_da_biblioteca` do modelo da energia com A e B informados (central = valor fixo); devolve as chaves acusadas.
fn acusadas(a: (Unidade, f64), b: (Unidade, f64)) -> Vec<String> {
    let modelo = energia::EnergiaV1.descricao();
    let entradas: Vec<EntradaVinculada> = [("a", a), ("b", b)]
        .into_iter()
        .map(|(chave, (unidade, v))| EntradaVinculada { chave: chave.into(), item: 0, unidade, distribuicao: Distribuicao::Fixo { valor: v }, procedencia: Procedencia::Informado(ProcInformado { fonte: "Ensaio".into() }) })
        .collect();
    let numero = |v: f64| Numero { v, t: String::new() };
    let resumos = entradas
        .iter()
        .map(|e| {
            let Distribuicao::Fixo { valor } = e.distribuicao else { unreachable!() };
            EntradaResumo { chave: e.chave.clone(), item: 0, unidade: e.unidade, central: numero(valor), faixa: "fixo".into(), incerteza: OrigemIncerteza::Nenhuma, incerteza_padrao: numero(0.0) }
        })
        .collect();
    let base = ResultadoCenario { chave: CENARIO_BASE.into(), validas: 1, falhas: vec![], entradas: resumos, saidas: vec![], probabilidades: vec![], viradas: vec![], memoria: vec![], falhas_texto: String::new() };
    let r = ResultadoCalculo { n: 1, cenarios: vec![base], avisos: vec![], conclusao: String::new() };
    calculo::fora_da_biblioteca(&entradas, &r, &modelo, &faixas_de(biblioteca())).into_iter().filter(|x| x.codigo == codigo::FORA_DA_BIBLIOTECA).map(|x| x.chave.unwrap_or_default()).collect()
}

/// Revisão B4: a guarda da unidade trocada em toda a tabela, não só no exemplo. Cada A da biblioteca, digitado em
/// kN/m com o número de lb/in, é acusado (o menor, 77,2 kN/m, passa do maior A, 71,85 kN/m). Cada B digitado em kN/m²
/// com o número de lb/in² é acusado, MENOS dois: 125,0 (Tab. 1, frente, van) e 141,7 (Tab. 3, lateral, classe 1)
/// caem dentro da envoltória de B (88,25 a 976,99 kN/m², o mínimo é a traseira da classe 4 da Tab. 1). A envoltória
/// não pode pegar esses dois; com o A também trocado, a linha da A acusa.
#[test]
fn unidade_trocada_em_toda_a_faixa() {
    let novas = &biblioteca().entradas[ANTIGAS..];
    let si = |e: &EntradaBiblioteca| grandeza::para_si(e.unidade, fixo(e));
    let (mut a_soltas, mut b_soltas) = (Vec::new(), Vec::new());
    for e in novas {
        let (a, b) = par(e.conjunto.as_deref().unwrap());
        let certo_a = (Unidade::NM, si(a));
        let certo_b = (Unidade::NM2, si(b));
        // o par certo não acusa
        assert!(acusadas(certo_a, certo_b).is_empty(), "{}", e.id);
        if e.grandeza == energia::BIB_RIGIDEZ_A {
            if acusadas((Unidade::KnM, fixo(a)), certo_b) != ["a"] {
                a_soltas.push(a.id.clone());
            }
        } else if acusadas(certo_a, (Unidade::KnM2, fixo(b))) != ["b"] {
            b_soltas.push(b.id.clone());
            // os dois trocados: a linha da A acusa
            assert_eq!(acusadas((Unidade::KnM, fixo(a)), (Unidade::KnM2, fixo(b))), ["a"], "{}", e.id);
        }
    }
    assert!(a_soltas.is_empty(), "{a_soltas:?}");
    assert_eq!(b_soltas, ["hicks1993_t1_frente_c7_b", "hicks1993_t3_lateral_c1_b"]);
}
