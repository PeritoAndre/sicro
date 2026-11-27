//! Testes do relatório de cálculo (R1): o documento da fixture `calculo-forma.json` num `CalculoAberto` com as
//! origens e os avisos de estado das fixtures, e a descrição de `modelos.json`. O relatório não calcula: os
//! números são os textos que vieram no resultado.

use std::path::Path;

use chrono::TimeZone;
use serde_json::Value;

use super::*;
use crate::models::reconstrucao::{CalculoAberto, EstadoOrigem, IntervaloVideo, CLASSES_HISTOGRAMA};
use crate::relatorio_pdf::testes::{abaixo_da_margem, contem, formas, linhas, transbordos};

fn fixture<T: serde::de::DeserializeOwned>(nome: &str) -> T {
    let p = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/reconstrucao").join(nome);
    serde_json::from_str(&std::fs::read_to_string(p).unwrap()).unwrap()
}

fn modelo() -> DescricaoModelo {
    fixture::<Vec<DescricaoModelo>>("modelos.json").remove(0)
}

/// O documento da fixture com as origens e os avisos de estado das fixtures; a origem alterada tem ciência
/// (sem ela o comando não emite).
fn aberto() -> CalculoAberto {
    let mut doc: CalculoDoc = fixture("calculo-forma.json");
    doc.ciencias.push(Ciencia {
        codigo: codigo::ORIGEM_DESATUALIZADA.into(),
        chave: Some("d".into()),
        item: Some(0),
        n: None,
        ciente_em: "2026-11-25T14:32:00Z".into(),
    });
    CalculoAberto { doc, origens: fixture("origens-forma.json"), avisos: fixture("avisos-de-estado-forma.json") }
}

fn ident() -> Identificacao {
    Identificacao {
        perito: AutorCalculo { nome: "Fulano de Tal".into(), matricula: "12345".into(), cargo: "Perito Criminal".into() },
        caso: CasoCalculo {
            numero: "BO 123/2026".into(),
            referencia: "Colisão na rodovia".into(),
            orgao: "Polícia Científica".into(),
            requisitante: "1ª Delegacia".into(),
        },
        sicro_versao: "6.4.0".into(),
        sicro_commit: "3910b52".into(),
    }
}

fn momento() -> DateTime<Utc> {
    Utc.with_ymd_and_hms(2026, 11, 25, 15, 0, 0).unwrap()
}

fn dados_de(a: &CalculoAberto) -> Value {
    dados(a, &modelo(), &ident(), momento()).unwrap()
}

/// Texto corrido do PDF (o comum: o texto é o mesmo).
fn texto_de(a: &CalculoAberto) -> String {
    relatorio_pdf::texto(&entrada(a, &modelo(), &ident(), momento(), false).unwrap()).unwrap()
}

/// `t` aparece inteiro: nem colado a algarismo, vírgula ou sinal antes, nem a algarismo ou vírgula depois
/// ("0,5" não casa dentro de "0,50"; "1,0" não casa dentro de "91,0").
pub(crate) fn aparece(texto: &str, t: &str) -> bool {
    texto.match_indices(t).any(|(i, _)| {
        let antes = texto[..i].chars().next_back();
        let depois = texto[i + t.len()..].chars().next();
        !antes.is_some_and(|c| c.is_ascii_digit() || c == ',' || c == formato::MENOS || c == '-')
            && !depois.is_some_and(|c| c.is_ascii_digit() || (c == ',' && texto[i + t.len() + 1..].starts_with(|x: char| x.is_ascii_digit())))
    })
}

fn sem_espacos(s: &str) -> String {
    s.chars().filter(|c| !c.is_whitespace()).collect()
}

/// Chaves de texto de número do resultado (contrato, (j) R1).
const CHAVES_DE_NUMERO: [&str; 6] = ["t", "texto", "fracao_texto", "erro_padrao_texto", "sensibilidade_texto", "faixa"];

/// Cada texto de número do resultado, com o caminho; `trocar` substitui o texto no lugar.
pub(crate) fn textos_de_numero(v: &mut Value, caminho: &str, saida: &mut Vec<(String, String)>, trocar: &mut dyn FnMut(&str, &str) -> Option<String>) {
    match v {
        Value::Object(o) => {
            for (k, x) in o.iter_mut() {
                let c = format!("{caminho}.{k}");
                match x {
                    Value::String(s) if CHAVES_DE_NUMERO.contains(&k.as_str()) => {
                        if let Some(novo) = trocar(&c, s) {
                            *s = novo;
                        }
                        saida.push((c, s.clone()));
                    }
                    _ => textos_de_numero(x, &c, saida, trocar),
                }
            }
        }
        Value::Array(a) => a.iter_mut().enumerate().for_each(|(i, x)| textos_de_numero(x, &format!("{caminho}[{i}]"), saida, trocar)),
        _ => {}
    }
}

/// A incerteza-padrão de entrada fixa não sai: o PDF diz "—" (contrato, (i)).
pub(crate) fn nao_sai(caminho: &str, doc: &CalculoDoc) -> bool {
    let fixas: Vec<usize> = doc
        .resultado
        .as_ref()
        .unwrap()
        .cenarios[0]
        .entradas
        .iter()
        .enumerate()
        .filter(|(_, r)| doc.entradas.iter().any(|e| e.chave == r.chave && matches!(e.distribuicao, Distribuicao::Fixo { .. })))
        .map(|(i, _)| i)
        .collect();
    fixas.iter().any(|i| caminho == format!(".cenarios[0].entradas[{i}].incerteza_padrao.t"))
}

const SECOES: [&str; 7] = ["Pergunta e conclusão", "Entradas", "Método", "Memória de cálculo", "Incerteza", "Avisos e ressalvas", "Identificação"];

/// Posição de cada título de seção ("<n> <título> ", com o número), conferindo que aparece uma vez só.
fn secoes_em_ordem(texto: &str) {
    let mut antes = 0;
    for (i, s) in SECOES.iter().enumerate() {
        let alvo = format!(" {} {s} ", i + 1);
        assert_eq!(texto.matches(&alvo).count(), 1, "{alvo:?}: {texto}");
        let p = texto.find(&alvo).unwrap();
        assert!(p > antes, "{s} fora de ordem");
        antes = p;
    }
}

#[test]
fn gera_pdf_a_e_pdf_comum_sem_aviso() {
    let a = aberto();
    let s = gerar(&a, &modelo(), &ident(), momento()).unwrap();
    assert!(s.pdf.starts_with(b"%PDF-") && s.paginas >= 3, "{} páginas", s.paginas);
    assert!(s.avisos.is_empty(), "{:?}", s.avisos);
    assert!(contem(&s.pdf, b"<pdfaid:part>2</pdfaid:part>") && contem(&s.pdf, b"<pdfaid:conformance>B</pdfaid:conformance>"));
    assert!(contem(&s.pdf, b"<pdfuaid:part>1</pdfuaid:part>"));
    let comum = relatorio_pdf::gerar(&entrada(&a, &modelo(), &ident(), momento(), false).unwrap()).unwrap();
    assert!(comum.avisos.is_empty(), "{:?}", comum.avisos);
    assert!(comum.pdf.starts_with(b"%PDF-") && !contem(&comum.pdf, b"pdfaid:part"));
}

#[test]
fn secoes_na_ordem_cada_titulo_uma_vez() {
    secoes_em_ordem(&texto_de(&aberto()));
}

#[test]
fn cada_texto_de_numero_aparece_como_veio() {
    let a = aberto();
    let texto = texto_de(&a);
    let mut r = serde_json::to_value(a.doc.resultado.as_ref().unwrap()).unwrap();
    let mut todos = Vec::new();
    textos_de_numero(&mut r, "", &mut todos, &mut |_: &str, _: &str| None);
    assert!(todos.len() > 60, "{}", todos.len());
    for (c, t) in &todos {
        assert!(aparece(&texto, t), "{c} = {t:?} não aparece");
    }
    // e vem do texto, não do número: trocado o texto, o PDF mostra o trocado (menos a incerteza da entrada fixa)
    let mut b = aberto();
    let mut r = serde_json::to_value(b.doc.resultado.as_ref().unwrap()).unwrap();
    let mut n = 0;
    let mut trocados = Vec::new();
    let doc = b.doc.clone();
    textos_de_numero(&mut r, "", &mut trocados, &mut |c: &str, _: &str| {
        n += 1;
        (!nao_sai(c, &doc)).then(|| format!("Q{n}Z"))
    });
    b.doc.resultado = Some(serde_json::from_value(r).unwrap());
    let texto = texto_de(&b);
    let marcados: Vec<_> = trocados.iter().filter(|(_, t)| t.starts_with('Q')).collect();
    assert_eq!(marcados.len() + 2, trocados.len(), "η e g: as duas entradas fixas da fixture");
    for (c, t) in marcados {
        assert!(aparece(&texto, t), "{c} = {t:?} não aparece");
    }
}

#[test]
fn conclusao_e_textos_fixos() {
    let a = aberto();
    let texto = texto_de(&a);
    let r = a.doc.resultado.as_ref().unwrap();
    for t in [
        r.conclusao.as_str(),
        "Qual era a velocidade?",
        "91,0 km/h · 84,9–97,1",
        "Frenagem · trecho único, versão 1",
        "Propagação de distribuições pelo método de Monte Carlo (JCGM 101:2008); conferência pela lei de propagação de incertezas (JCGM 100:2008).",
        "Os valores aparecem com seis algarismos significativos; a conta foi feita com a precisão inteira.",
        "Iterações 200.000 Válidas 200.000 Semente 4242424242424242",
        "Gerador ChaCha20 (RFC 8439), um subfluxo por entrada",
        "Motor de incerteza versão 1",
        "Média 91,0 P2,5 84,9 Incerteza-padrão 3,1 P5 85,9 Mediana 91,0 P25 88,8 Mínimo 80,9 P75 93,1 Máximo 101,2 P95 96,1 P97,5 97,1",
        "Intervalo de abrangência de 95 %, probabilisticamente simétrico (JCGM 101:2008, 7.7.2): de 84,9 km/h a 97,1 km/h",
        "Balanço de incerteza",
        "Entrada Incerteza-padrão Coeficiente de sensibilidade Contribuição Fração",
        "Propagação analítica (GUM)",
        "= 3,1 km/h; incerteza expandida U = k·u",
        "com fator de abrangência k = 1,96 (distribuição normal admitida): de 84,9 km/h a 97,1 km/h.",
        "Probabilidade de a velocidade do veículo no início da marca de frenagem ser superior a 90 km/h: 62 % (124.318 de 200.000 iterações); erro-padrão da simulação 0,11 %",
        "Ponto de virada",
        "Velocidade no início da marca superior a 90 km/h",
        "26,53 m (dentro da faixa)",
        "96,56 % (fora da faixa)",
        "não vira",
        "Valor central (esperança) 27,50 m Incerteza-padrão 0,50 m Faixa u = 0,50 Distribuição normal, incerteza-padrão 0,50",
        "uniforme de 0,7 a 0,8",
        "triangular de −3 a −1, mais provável −2",
        "distribuição da saída do cálculo de origem",
        "padrão do modelo",
        "informado pelo perito",
        "Nível digital no local, três leituras",
        "biblioteca fixture, Fixture · asfalto seco",
        "não conferido na fonte",
        "cálculo Arrasto depois do impacto (revisão 3), saída Velocidade no início da marca",
        "Acesso em 25/11/2026.",
    ] {
        assert!(texto.contains(t), "{t:?} não está em: {texto}");
    }
    // a semente é identificador: sem ponto de milhar
    assert!(!texto.contains("4.242.424"));
}

#[test]
fn memoria_com_formulas_e_texto_alternativo() {
    let a = aberto();
    let d = dados_de(&a);
    let base = &a.doc.resultado.as_ref().unwrap().cenarios[0];
    let passos = d["memoria"].as_array().unwrap();
    assert_eq!(passos.len(), base.memoria.len());
    for (p, m) in passos.iter().zip(&base.memoria) {
        assert_eq!(p["typst"], m.typst);
        assert_eq!(p["alt"], format!("{} = {}", m.substituido, m.resultado));
    }
    assert_eq!(d["metodo"]["formula"]["alt"], modelo().formula);
    let texto = texto_de(&a);
    // o texto se parte onde muda a escrita (grego, latim): compara sem os espaços
    let corrido = sem_espacos(&texto);
    for m in &base.memoria {
        assert!(texto.contains(&m.descricao) && corrido.contains(&sem_espacos(&m.expressao)), "{m:?}");
    }
    // o último passo termina no número do destaque
    assert!(texto.contains("91,0 km/h"));
    // sem o texto alternativo numa equação, o PDF/UA-1 recusa e sai o PDF comum com aviso: o alt é o que segura o PDF/A
    let mut e = entrada(&a, &modelo(), &ident(), momento(), true).unwrap();
    e.dados["memoria"][0]["alt"] = Value::Null;
    let s = relatorio_pdf::gerar(&e).unwrap();
    assert!(s.avisos.len() == 1 && s.avisos[0].contains("PDF comum"), "{:?}", s.avisos);
}

#[test]
fn avisos_com_texto_do_pdf_ciencia_e_origem() {
    let a = aberto();
    let d = dados_de(&a);
    let lista = d["avisos"].as_array().unwrap();
    // os do cálculo (10 do resultado, menos os 5 de origem) + 1 de estado; fora_da_biblioteca fica só na tela
    let codigos: Vec<(&str, Option<&str>)> = lista.iter().map(|x| (x["texto"].as_str().unwrap(), x["origem"].as_str())).collect();
    assert_eq!(lista.len(), 11, "{codigos:?}");
    let periciais: Vec<_> = lista.iter().filter(|x| x["nivel"] == "Aviso pericial").collect();
    assert_eq!(periciais.len(), 3);
    // ordem: periciais pelo catálogo (nao_conferida, grandeza_repetida, origem_desatualizada), depois as ressalvas; os de origem no fim
    assert_eq!(lista[0]["texto"], avisos::texto_pdf(codigo::NAO_CONFERIDA));
    assert_eq!(lista[1]["texto"], avisos::texto_pdf(codigo::GRANDEZA_REPETIDA));
    assert_eq!(lista[2]["texto"], avisos::texto_pdf(codigo::ORIGEM_DESATUALIZADA));
    assert!(lista[3..].iter().all(|x| x["nivel"] == "Ressalva"));
    assert!(lista[..6].iter().all(|x| x["origem"].is_null()) && lista[6..].iter().all(|x| x["origem"] == "Arrasto depois do impacto"));
    assert_eq!(lista[0]["ciente_em"], "25/11/2026 11:31");
    assert_eq!(lista[1]["ciente_em"], "25/11/2026 11:31");
    assert_eq!(lista[2]["ciente_em"], "25/11/2026 11:32");
    assert!(lista[3..].iter().all(|x| x["ciente_em"].is_null()));
    assert_eq!(lista[0]["entrada"], "Atrito pneu–pavimento");
    assert_eq!(lista[2]["entrada"], "Distância de frenagem");

    let texto = texto_de(&a);
    for x in lista {
        assert!(texto.contains(x["texto"].as_str().unwrap()), "{x}");
    }
    assert!(!texto.contains(avisos::mensagem(codigo::FORA_DA_BIBLIOTECA)));
    for c in ["ciente em 25/11/2026 11:31", "ciente em 25/11/2026 11:32"] {
        assert!(texto.contains(c), "{c}");
    }
    assert_eq!(texto.matches("ciente em").count(), 3);
    assert_eq!(texto.matches("Cálculo de origem: Arrasto depois do impacto").count(), 5);
    assert!(texto.contains("Aviso pericial") && texto.contains("Ressalva"));
}

#[test]
fn linha_do_croqui_e_do_video() {
    let a = aberto();
    let texto = texto_de(&a);
    for t in [
        "croqui Croqui do local, vestígio F1 (4 marcas): traçado 30,10 m − entre-eixos 2,60 m (padrão) = 27,50 m, lido em 25/11/2026 11:30",
        "vídeo, distância de 25/11/2026 11:00, mídia 9f2c9f2c: 25,00 m, intervalo de 95 % gravado de 24,20 a 25,80 m (Monte Carlo); usado: normal de mesma largura centrada no valor, desvio-padrão = largura/3,92",
        "Marcação manual dos dois pontos (sem detecção automática).",
        "Possível erro de paralaxe: os pontos devem estar SOBRE o plano calibrado (ex.: no solo); pontos fora do plano introduzem viés.",
    ] {
        assert!(texto.contains(t), "{t:?} não está em: {texto}");
    }

    // as outras formas da linha do croqui
    let Procedencia::Croqui(mut c) = a.doc.entradas[0].procedencia.clone() else { panic!() };
    c.medida = MedidaCroqui::Descontado { entre_eixos_m: 2.95, padrao: false };
    assert_eq!(texto_do_croqui(&c), "croqui Croqui do local, vestígio F1 (4 marcas): traçado 30,10 m − entre-eixos 2,95 m (informado) = 27,15 m, lido em 25/11/2026 11:30");
    c.medida = MedidaCroqui::Tracado;
    assert_eq!(texto_do_croqui(&c), "croqui Croqui do local, vestígio F1 (4 marcas): traçado 30,10 m, sem desconto do entre-eixos, lido em 25/11/2026 11:30");
    c.marcas = Some(2);
    assert_eq!(texto_do_croqui(&c), "croqui Croqui do local, vestígio F1: traçado 30,10 m, lido em 25/11/2026 11:30");
    (c.marcas, c.objeto_tipo, c.objeto_rotulo) = (None, TipoObjetoCroqui::Cota, "C3".into());
    assert_eq!(texto_do_croqui(&c), "croqui Croqui do local, cota C3: traçado 30,10 m, lido em 25/11/2026 11:30");
    // o comprimento não redondo sai com duas casas; a distância descontada é a da `medida`
    c.pontos[1].x = 100.0 + 558.70850724638;
    c.tracado_m = medida::distancia_da_copia(&c).unwrap().tracado_m;
    (c.marcas, c.objeto_tipo, c.objeto_rotulo, c.medida) = (Some(4), TipoObjetoCroqui::Vestigio, "F1".into(), MedidaCroqui::Descontado { entre_eixos_m: 2.6, padrao: true });
    assert_eq!(texto_do_croqui(&c), "croqui Croqui do local, vestígio F1 (4 marcas): traçado 27,94 m − entre-eixos 2,60 m (padrão) = 25,34 m, lido em 25/11/2026 11:30");

    // as outras formas da linha do vídeo
    let Procedencia::Calculo(p) = &a.doc.entradas[4].procedencia else { panic!() };
    let Procedencia::Video(mut v) = p.entradas[0].procedencia.clone() else { panic!() };
    (v.medida, v.valor, v.intervalo) = (TipoMedidaVideo::Velocidade, 68.0, Some(IntervaloVideo { min: 64.0, max: 72.0, origem: OrigemIntervalo::Regressao }));
    let base = "vídeo, velocidade de 25/11/2026 11:00, mídia 9f2c9f2c: 68,0 km/h, intervalo de 95 % gravado de 64,0 a 72,0 km/h (ajuste)";
    assert_eq!(texto_do_video(&v), format!("{base}; usado: normal de mesma largura centrada no valor, desvio-padrão = largura/3,92"));
    v.valor = 73.0;
    assert_eq!(
        texto_do_video(&v),
        "vídeo, velocidade de 25/11/2026 11:00, mídia 9f2c9f2c: 73,0 km/h, intervalo de 95 % gravado de 64,0 a 72,0 km/h (ajuste); não usado (o valor está fora dele)"
    );
    v.intervalo = None;
    assert_eq!(texto_do_video(&v), "vídeo, velocidade de 25/11/2026 11:00, mídia 9f2c9f2c: 73,0 km/h");
}

#[test]
fn estado_das_origens_na_emissao() {
    let a = aberto();
    let d = dados_de(&a);
    let e = d["entradas"].as_array().unwrap();
    let estado = |chave: &str| e.iter().find(|l| l["simbolo"] == chave).unwrap()["estado"].as_str().unwrap().to_string();
    assert_eq!(estado("d"), "Origem alterada depois da leitura");
    assert_eq!(estado("v_f"), "origem conferida na emissão");
    // só croqui, vídeo e cálculo têm estado
    assert_eq!(estado("μ"), "");
    assert_eq!(estado("g"), "");
    let texto = texto_de(&a);
    assert!(texto.contains("Estado da origem Origem alterada depois da leitura"));
    assert!(texto.contains("Estado da origem origem conferida na emissão"));
    // origem ausente
    let mut b = aberto();
    b.origens = vec![EstadoOrigem { chave: "d".into(), item: 0, situacao: SituacaoOrigem::Ausente, valor_texto: String::new() }];
    let d = dados_de(&b);
    let e = d["entradas"].as_array().unwrap();
    assert_eq!(e[0]["estado"], "Origem não encontrada");
}

#[test]
fn subtabela_do_calculo_de_origem_por_nivel() {
    let a = aberto();
    let d = dados_de(&a);
    let o = d["origens"].as_array().unwrap();
    assert_eq!(o.len(), 1);
    assert_eq!((o[0]["nivel"].as_u64(), o[0]["titulo"].as_str(), o[0]["revisao"].as_str()), (Some(1), Some("Arrasto depois do impacto"), Some("3")));
    let linhas = o[0]["entradas"].as_array().unwrap();
    assert_eq!(linhas.len(), 6);
    assert_eq!(linhas[1]["valor"], "0,500");
    assert_eq!(linhas[1]["fonte"], "Ensaio de arrasto no local, três passagens");
    assert_eq!(linhas[4]["procedencia"], "padrão do modelo (admitida velocidade nula no fim da marca)");
    assert_eq!(linhas[0]["ressalvas"].as_array().unwrap().len(), 2);
    let texto = texto_de(&a);
    assert!(texto.contains("Cálculo de origem · nível 1 Arrasto depois do impacto (revisão 3), saída Velocidade no início da marca"), "{texto}");
    assert!(texto.contains("Ensaio de arrasto no local, três passagens"));
    // neto: a origem da origem sai depois, no nível 2
    let mut b = aberto();
    let Procedencia::Calculo(mut filho) = b.doc.entradas[4].procedencia.clone() else { panic!() };
    let mut neto = filho.clone();
    neto.titulo = "Trecho anterior".into();
    filho.entradas[4] = EntradaVinculada { chave: "v_f".into(), item: 0, unidade: Unidade::MS, distribuicao: Distribuicao::Encadeada, procedencia: Procedencia::Calculo(neto) };
    b.doc.entradas[4].procedencia = Procedencia::Calculo(filho);
    let d = dados_de(&b);
    let niveis: Vec<_> = d["origens"].as_array().unwrap().iter().map(|o| (o["nivel"].as_u64().unwrap(), o["titulo"].as_str().unwrap().to_string())).collect();
    assert_eq!(niveis, [(1, "Arrasto depois do impacto".to_string()), (2, "Trecho anterior".to_string())]);
    assert!(texto_de(&b).contains("Cálculo de origem · nível 2 Trecho anterior (revisão 3)"));
}

#[test]
fn histograma_com_50_barras_e_as_marcas() {
    let a = aberto();
    let e = entrada(&a, &modelo(), &ident(), momento(), false).unwrap();
    let f = formas(&e);
    let barra = 2.6 * 72.0 / 25.4;
    let barras: Vec<_> = f.iter().filter(|(_, largura, _)| (largura - barra).abs() < 0.01).collect();
    assert_eq!(barras.len(), CLASSES_HISTOGRAMA, "{f:?}");
    assert!(barras.iter().all(|b| b.0 == barras[0].0 && b.2 > 0.0));
    // a barra mais alta tem a altura do gráfico (3,2 cm): a contagem máxima da fixture está no meio
    let alto = 3.2 * 72.0 / 2.54;
    assert!(barras.iter().any(|b| (b.2 - alto).abs() < 0.01) && barras.iter().all(|b| b.2 <= alto + 0.01));
    // três percentis e o limite: linhas verticais com a altura do gráfico
    let verticais = f.iter().filter(|(p, largura, altura)| *p == barras[0].0 && *largura < 0.01 && (altura - alto).abs() < 0.01).count();
    assert_eq!(verticais, 4, "{f:?}");
    let d = dados_de(&a);
    let m = d["incerteza"]["histograma"]["marcas"].as_array().unwrap();
    let rotulos: Vec<_> = m.iter().map(|x| x["rotulo"].as_str().unwrap()).collect();
    assert_eq!(rotulos, ["2,5 %", "50 %", "97,5 %", "Limite"]);
    let h = a.doc.resultado.as_ref().unwrap().cenarios[0].saidas[0].histograma.clone().unwrap();
    let pos = |i: usize| m[i]["pos"].as_f64().unwrap();
    // o limite vem em km/h e volta do SI: até um ulp de diferença
    assert!((pos(3) - (90.0 - h.min) / (h.max - h.min)).abs() < 1e-12);
    assert_eq!(pos(0), (84.9105 - h.min) / (h.max - h.min));
    assert_eq!(m[3]["texto"], "90 km/h");
    // limite fora do histograma não vira marca
    let mut b = aberto();
    b.doc.config.condicoes[0].valor = 120.0;
    assert_eq!(dados_de(&b)["incerteza"]["histograma"]["marcas"].as_array().unwrap().len(), 3);
}

#[test]
fn texto_hostil_do_perito_sai_como_texto() {
    let hostil = "#import \"x.typ\": * #eval(\"1+1\") \" \\ $x^2$ *negrito* _ital_ <rotulo> @ref 😀 \u{5e9}\u{5dc}\u{5d5}\u{5dd} \u{645}\u{631}\u{62d}\u{628}\u{627} \u{202E}fim";
    let mut a = aberto();
    a.doc.titulo = hostil.into();
    let Procedencia::Informado(p) = &mut a.doc.entradas[3].procedencia else { panic!() };
    p.fonte = hostil.into();
    let Procedencia::Calculo(c) = &mut a.doc.entradas[4].procedencia else { panic!() };
    let Procedencia::Video(v) = &mut c.entradas[0].procedencia else { panic!() };
    v.ressalvas[0] = hostil.into();
    let s = gerar(&a, &modelo(), &ident(), momento()).unwrap();
    // só o emoji e o que as fontes não desenham viram □, com aviso; o PDF/A continua
    assert!(s.avisos.len() == 1 && s.avisos[0].contains('😀'), "{:?}", s.avisos);
    assert!(contem(&s.pdf, b"<pdfaid:part>2</pdfaid:part>"));
    let texto = texto_de(&a);
    secoes_em_ordem(&texto);
    let visivel = "#import \"x.typ\": * #eval(\"1+1\") \" \\ $x^2$ *negrito* _ital_ <rotulo> @ref □";
    // título (abertura e rodapé), fonte e ressalva
    assert!(texto.matches(visivel).count() >= 3, "{texto}");
}

#[test]
fn mesmo_documento_e_momento_mesmos_bytes() {
    let a = aberto();
    let x = gerar(&a, &modelo(), &ident(), momento()).unwrap().pdf;
    let y = gerar(&a, &modelo(), &ident(), momento()).unwrap().pdf;
    assert!(x == y);
    let z = gerar(&a, &modelo(), &ident(), Utc.with_ymd_and_hms(2026, 11, 26, 9, 0, 0).unwrap()).unwrap().pdf;
    assert!(z != x);
}

#[test]
fn sem_resultado_para_documento_incompleto() {
    let doc: CalculoDoc = fixture("calculo-incompleto.json");
    let a = CalculoAberto { doc, origens: vec![], avisos: vec![] };
    let erro = gerar(&a, &modelo(), &ident(), momento()).unwrap_err().to_string();
    assert!(erro.contains(codigo::SEM_RESULTADO), "{erro}");
    // resultado presente mas o estado não é "calculado": também não emite
    let mut b = aberto();
    b.doc.estado = EstadoCalculo::Invalido;
    assert!(dados(&b, &modelo(), &ident(), momento()).unwrap_err().to_string().contains(codigo::SEM_RESULTADO));
    let mut c = aberto();
    c.doc.esquema = ESQUEMA + 1;
    assert!(dados(&c, &modelo(), &ident(), momento()).unwrap_err().to_string().contains(codigo::ESQUEMA));
}

#[test]
fn nada_passa_da_margem() {
    let mut a = aberto();
    assert_eq!(transbordos(&entrada(&a, &modelo(), &ident(), momento(), false).unwrap()), vec![]);
    let longo = format!("Velocidade_do_veiculo_1_antes_da_colisao_com_o_poste_{}", "x".repeat(120));
    a.doc.titulo = longo.clone();
    let Procedencia::Informado(p) = &mut a.doc.entradas[3].procedencia else { panic!() };
    p.fonte = format!("https://exemplo.org/{}", "caminho/".repeat(30));
    let Procedencia::Croqui(c) = &mut a.doc.entradas[0].procedencia else { panic!() };
    c.croqui_titulo = longo;
    let t = transbordos(&entrada(&a, &modelo(), &ident(), momento(), false).unwrap());
    assert_eq!(t, vec![], "{t:?}");
}

#[test]
fn distribuicoes_em_texto() {
    let n = |media, desvio, min, max| Distribuicao::Normal { media, desvio, min, max };
    assert_eq!(texto_da_distribuicao(&Distribuicao::Fixo { valor: 1.0 }, None), "fixo");
    assert_eq!(texto_da_distribuicao(&Distribuicao::Uniforme { min: 0.7, max: 0.8 }, None), "uniforme de 0,7 a 0,8");
    assert_eq!(texto_da_distribuicao(&n(0.8, 0.1, Some(0.75), Some(1.2)), None), "normal de média 0,8 e desvio-padrão 0,1, truncada de 0,75 a 1,2");
    assert_eq!(texto_da_distribuicao(&n(0.8, 0.1, Some(0.75), None), None), "normal de média 0,8 e desvio-padrão 0,1, truncada no mínimo 0,75");
    assert_eq!(texto_da_distribuicao(&n(0.8, 0.1, None, Some(1.2)), None), "normal de média 0,8 e desvio-padrão 0,1, truncada no máximo 1,2");
    assert_eq!(texto_da_distribuicao(&Distribuicao::Triangular { min: -3.0, moda: -2.0, max: -1.0 }, None), "triangular de −3 a −1, mais provável −2");
    assert_eq!(texto_da_distribuicao(&Distribuicao::Encadeada, None), "distribuição da saída do cálculo de origem");
    let doc = aberto().doc;
    let r = &doc.resultado.as_ref().unwrap().cenarios[0].entradas[0];
    assert_eq!(texto_da_distribuicao(&n(27.5, 0.5, None, None), Some(r)), "normal, incerteza-padrão 0,50");
}

#[test]
fn procedencia_biblioteca_e_referencia() {
    let doc = aberto().doc;
    let mut mu = doc.entradas[1].clone();
    assert_eq!(texto_da_procedencia(&mu, None), "biblioteca fixture, Fixture · asfalto seco");
    mu.distribuicao = Distribuicao::Normal { media: 0.75, desvio: 0.02, min: None, max: None };
    assert_eq!(texto_da_procedencia(&mu, None), "biblioteca fixture, Fixture · asfalto seco, incerteza informada pelo perito");
    let Procedencia::Biblioteca(b) = &mut mu.procedencia else { panic!() };
    b.entrada.conferencia = NivelConferencia::PrimariaAberta;
    b.entrada.fonte.url = Some("https://exemplo.org/a.pdf".into());
    b.entrada.fonte.acessado_em = Some("2026-11-20".into());
    b.entrada.fonte.doi = Some("10.1000/xyz".into());
    assert_eq!(
        texto_da_fonte(&mu),
        "Fixture (2026). Fixture de forma (não é fonte). Testes do SICRO. —. DOI 10.1000/xyz. Disponível em https://exemplo.org/a.pdf. Acesso em 20/11/2026. (conferido na fonte primária)"
    );
    // referências do modelo: "Acesso em" com a data do acesso
    let refs: Vec<String> = modelo().referencias.iter().map(referencia).collect();
    assert!(refs.iter().all(|r| r.contains("Acesso em 25/11/2026.")), "{refs:?}");
}

/// Abaixo da área útil só o rodapé, numa linha (a mesma altura em todas as páginas): nada vazou da folha.
fn so_o_rodape(e: &Entrada) {
    let baixo = abaixo_da_margem(e, typst::layout::Abs::cm(2.4));
    let alturas: std::collections::BTreeSet<i64> = baixo.iter().map(|x| x.1).collect();
    assert_eq!(alturas.len(), 1, "{baixo:?}");
}

#[test]
fn texto_longo_do_perito_nao_sai_da_folha() {
    let a = aberto();
    so_o_rodape(&entrada(&a, &modelo(), &ident(), momento(), false).unwrap());
    // linha da tabela de avisos inteira numa página: o texto e a entrada citada juntos
    let alvo = sem_espacos(avisos::texto_pdf(codigo::VIDEO_NORMAL_APROXIMADA));
    let pagina = texto_de(&a).split('\n').map(sem_espacos).find(|p| p.contains(&alvo)).unwrap();
    let fim = pagina.split(&alvo).nth(1).unwrap().to_string();
    assert!(fim.starts_with("Entrada:Distânciadefrenagem"), "{fim}");

    // 5 000 caracteres com quebras de linha e marcação no título, no croqui, na fonte, na origem e na ressalva
    let pedaco = "#set text(red) \"a\" \\ $x$ *b* _c_ <d> @e\r\nlinha\n\n= Título falso\n- item\n";
    let longo: String = pedaco.repeat(5000 / pedaco.chars().count() + 1).chars().take(5000).collect();
    let mut b = aberto();
    b.doc.titulo = longo.clone();
    let Procedencia::Croqui(c) = &mut b.doc.entradas[0].procedencia else { panic!() };
    c.croqui_titulo = longo.clone();
    let Procedencia::Informado(p) = &mut b.doc.entradas[3].procedencia else { panic!() };
    p.fonte = longo.clone();
    let Procedencia::Calculo(c) = &mut b.doc.entradas[4].procedencia else { panic!() };
    c.titulo = longo.clone();
    let Procedencia::Video(v) = &mut c.entradas[0].procedencia else { panic!() };
    v.ressalvas[0] = longo.clone();
    let r = b.doc.resultado.as_mut().unwrap();
    for x in r.avisos.iter_mut().filter(|x| x.origem.is_some()) {
        x.origem = Some(longo.clone());
    }
    let mut id = ident();
    id.caso.referencia = longo.chars().take(600).collect();
    let s = gerar(&b, &modelo(), &id, momento()).unwrap();
    assert!(s.avisos.is_empty() && contem(&s.pdf, b"<pdfaid:part>2</pdfaid:part>"), "{:?}", s.avisos);
    let e = entrada(&b, &modelo(), &id, momento(), false).unwrap();
    secoes_em_ordem(&relatorio_pdf::texto(&e).unwrap());
    assert_eq!(transbordos(&e), vec![]);
    so_o_rodape(&e);
}

/// Aviso pericial de origem: "ciente em" com a ciência da cópia; com origem e neto de mesmo título (o título
/// padrão é o do modelo), vale a cópia que tem a ciência.
#[test]
fn ciencia_do_aviso_pericial_de_origem() {
    let pericial = |origem: &str| Aviso {
        nivel: Nivel::Pericial,
        codigo: codigo::SEM_FONTE.into(),
        mensagem: avisos::mensagem(codigo::SEM_FONTE).into(),
        chave: Some("mu".into()),
        item: Some(0),
        n: None,
        origem: Some(origem.into()),
    };
    let ciencia = |quando: &str| Ciencia { codigo: codigo::SEM_FONTE.into(), chave: Some("mu".into()), item: Some(0), n: None, ciente_em: quando.into() };
    let ultimo = |a: &CalculoAberto| dados_de(a)["avisos"].as_array().unwrap().last().unwrap().clone();

    let mut a = aberto();
    let Procedencia::Calculo(filho) = &mut a.doc.entradas[4].procedencia else { panic!() };
    filho.ciencias.push(ciencia("2026-11-20T13:00:00Z"));
    let titulo = filho.titulo.clone();
    a.doc.resultado.as_mut().unwrap().avisos.push(pericial(&titulo));
    let x = ultimo(&a);
    assert_eq!((x["nivel"].as_str(), x["ciente_em"].as_str(), x["origem"].as_str()), (Some("Aviso pericial"), Some("20/11/2026 10:00"), Some(titulo.as_str())));

    // neto com o mesmo título da origem: a ciência está só no neto
    let mut b = aberto();
    let Procedencia::Calculo(mut filho) = b.doc.entradas[4].procedencia.clone() else { panic!() };
    let mut neto = filho.clone();
    neto.ciencias = vec![ciencia("2026-11-19T13:00:00Z")];
    filho.entradas[4] = EntradaVinculada { chave: "v_f".into(), item: 0, unidade: Unidade::MS, distribuicao: Distribuicao::Encadeada, procedencia: Procedencia::Calculo(neto) };
    b.doc.entradas[4].procedencia = Procedencia::Calculo(filho);
    b.doc.resultado.as_mut().unwrap().avisos.push(pericial(&titulo));
    assert_eq!(ultimo(&b)["ciente_em"], "19/11/2026 10:00");
}

/// Entrada sem descrição no modelo (origem de modelo que o programa não tem): o símbolo sai como texto, nunca
/// como código Typst.
#[test]
fn simbolo_sem_descricao_sai_como_texto() {
    let mut a = aberto();
    let Procedencia::Calculo(c) = &mut a.doc.entradas[4].procedencia else { panic!() };
    c.modelo_id = "modelo_que_nao_existe".into();
    let chave = "k\") #panic(\"x\") \\ $";
    c.entradas[1].chave = chave.into();
    c.resumo[1].chave = chave.into();
    let texto = texto_de(&a);
    assert!(texto.contains("k\") #panic(\"x\") \\ $"), "{texto}");
}

/// Sem caso, sem perito, sem órgão; e um resultado sem histograma, GUM, balanço, condição nem aviso: compila em
/// PDF/A sem aviso e com as sete seções.
#[test]
fn sem_identificacao_e_sem_partes_opcionais() {
    let mut a = aberto();
    a.doc.config.condicoes.clear();
    a.avisos.clear();
    a.origens.clear();
    let r = a.doc.resultado.as_mut().unwrap();
    r.avisos.clear();
    let c = &mut r.cenarios[0];
    (c.probabilidades, c.viradas, c.falhas) = (vec![], vec![], vec![]);
    let s = &mut c.saidas[0];
    (s.histograma, s.gum, s.balanco) = (None, None, vec![]);
    let vazio = Identificacao::default();
    let pdf = gerar(&a, &modelo(), &vazio, momento()).unwrap();
    assert!(pdf.avisos.is_empty() && contem(&pdf.pdf, b"<pdfaid:part>2</pdfaid:part>"), "{:?}", pdf.avisos);
    let e = entrada(&a, &modelo(), &vazio, momento(), false).unwrap();
    let texto = relatorio_pdf::texto(&e).unwrap();
    secoes_em_ordem(&texto);
    assert!(texto.contains("Nenhum aviso."));
    so_o_rodape(&e);
}

/// A pergunta do PDF é a da tela (`rotulos.PERGUNTA`).
#[test]
fn pergunta_igual_a_da_tela() {
    let ts = std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("../src/modules/reconstrucao/rotulos.ts")).unwrap();
    for m in modelos::registro() {
        let p = m.descricao().pergunta;
        assert!(ts.contains(&format!("{p}: \"{}\"", pergunta(&p))), "{p}");
    }
}

/// Fecho: os números do PDF contra um resultado de verdade (G1 com μ em faixa; contrato, (k) L1).
#[test]
fn fecho_numeros_de_um_resultado_de_verdade() {
    use crate::models::reconstrucao::{Biblioteca, ProcInformado};
    let mut a = aberto();
    let informado = |fonte: &str| Procedencia::Informado(ProcInformado { fonte: fonte.into() });
    let padroes: Vec<EntradaVinculada> = modelo()
        .entradas
        .iter()
        .filter_map(|d| d.padrao.as_ref().map(|p| EntradaVinculada { chave: d.chave.clone(), item: 0, unidade: p.unidade, distribuicao: p.distribuicao.clone(), procedencia: Procedencia::Padrao }))
        .collect();
    a.doc.entradas = vec![
        EntradaVinculada { chave: "d".into(), item: 0, unidade: Unidade::M, distribuicao: Distribuicao::Fixo { valor: 63.0 }, procedencia: informado("Pedrosa & Mirad") },
        EntradaVinculada {
            chave: "mu".into(),
            item: 0,
            unidade: Unidade::Adim,
            distribuicao: Distribuicao::Uniforme { min: 0.7, max: 0.8 },
            procedencia: informado("faixa de teste"),
        },
    ];
    a.doc.entradas.extend(padroes);
    let bib = Biblioteca { versao: "teste".into(), entradas: vec![] };
    let ctx = calculo::Contexto { biblioteca: &bib, versao_sicro: "6.4.0" };
    let pedido = calculo::PedidoCalculo {
        modelo_id: &a.doc.modelo_id,
        modelo_versao: a.doc.modelo_versao,
        entradas: &a.doc.entradas,
        cenarios: &[],
        config: &a.doc.config,
    };
    let c = calculo::calcular(&pedido, &ctx).unwrap();
    assert_eq!(c.estado, EstadoCalculo::Calculado);
    a.doc.resultado = c.resultado;
    a.doc.ciencias.clear();
    a.origens.clear();
    a.avisos.clear();
    let desc = modelos::atual(&a.doc.modelo_id).unwrap().descricao();
    let texto = relatorio_pdf::texto(&entrada(&a, &desc, &ident(), momento(), false).unwrap()).unwrap();
    let mut r = serde_json::to_value(a.doc.resultado.as_ref().unwrap()).unwrap();
    let mut todos = Vec::new();
    textos_de_numero(&mut r, "", &mut todos, &mut |_: &str, _: &str| None);
    for (caminho, t) in &todos {
        assert!(nao_sai(caminho, &a.doc) || aparece(&texto, t), "{caminho} = {t:?}");
    }
    assert!(texto.contains("109,6 km/h"));
}

/// SHA-256 do PDF (PDF/A) com o mesmo documento, identificação e momento, com o `creator` "SICRO 6.4.0" (a versão do
/// pacote). `_SEM_VERSAO`: o mesmo PDF sem o que depende dela (ver `sha256_sem_versao`).
/// As duas fixtures da F0 têm entrada de biblioteca: desde o fecho da F1 (item 1) o PDF delas traz a condição e a
/// observação da fonte, e os hashes foram regerados (antes, gerados pelos fontes de `de5dd72`: forma `aae1d4fd…`,
/// gravado `48a8f45f…`). O texto novo difere do de `de5dd72` só pelas linhas "Condição" e "Observação" e pela
/// paginação que elas empurram (conferido pelo integrador, palavra a palavra, nos dois documentos sem os avisos de
/// estado).
const PDF_F0_VERSAO: &str = "6.4.0";
const PDF_F0_FORMA: &str = "279208232b176b56f291fe1931b92cd9229714d1286ba1416e5175fcc0adb43a";
const PDF_F0_GRAVADO: &str = "72f163a902d3db0825e15254cd1139e6eeb8d20bbcf61bccb6beee14be56997b";
const PDF_F0_FORMA_SEM_VERSAO: &str = "cca5e29f109694007698ebb81f38a32b804edb05f835ca78834ac7aab23714cb";
const PDF_F0_GRAVADO_SEM_VERSAO: &str = "5c269fc1f0f655ae05fb707867ce12b89e8a6b4069a4a498ba464f919d745783";
/// Os mesmos dois documentos com toda entrada de biblioteca trocada por informada (`sem_biblioteca`), gerados pelos
/// fontes de `de5dd72`: o PDF sem biblioteca continua com os bytes da F0.
const PDF_F0_FORMA_SEM_BIB: &str = "0aab2c822fd34d6e19c12ff56b42b39c8d79cde8cf76db4bcfcf2c9f3b8c29dd";
const PDF_F0_GRAVADO_SEM_BIB: &str = "ba4b1ee71fe93526d422986f4fd9df57b5dfe5599cd7ff2348664a96b485868b";
const PDF_F0_FORMA_SEM_BIB_SEM_VERSAO: &str = "8f827655dd3f2f5cd30fb55fe022adc754e6b6fd4e27a291885c86642bbe0ed0";
const PDF_F0_GRAVADO_SEM_BIB_SEM_VERSAO: &str = "f8a54b4ce4bdf317a9d77ade4a7994132758882a699aafb378b5557770f59c83";

/// Toda procedência de biblioteca (também nas cópias das origens) vira informada.
fn sem_biblioteca(doc: &CalculoDoc) -> CalculoDoc {
    fn trocar(v: &mut Value) {
        match v {
            Value::Object(o) => {
                if let Some(p) = o.get_mut("procedencia") {
                    if p.get("tipo").and_then(Value::as_str) == Some("biblioteca") {
                        *p = serde_json::json!({"tipo": "informado", "fonte": "Silva e Fernandes (2026), Tabela 2"});
                    }
                }
                o.values_mut().for_each(trocar);
            }
            Value::Array(a) => a.iter_mut().for_each(trocar),
            _ => {}
        }
    }
    let mut v = serde_json::to_value(doc).unwrap();
    trocar(&mut v);
    serde_json::from_value(v).unwrap()
}

fn sha256(b: &[u8]) -> String {
    use sha2::{Digest, Sha256};
    Sha256::digest(b).iter().map(|x| format!("{x:02x}")).collect()
}

/// SHA-256 do PDF sem o que muda com a versão do pacote: o `creator` está no dicionário de informações e no XMP, e o
/// XMP leva o InstanceID (hash do corpo com o `creator`); a tabela `xref` e o trailer levam posições e o /ID. Fica o
/// corpo até a `xref`, sem esses dois objetos.
fn sha256_sem_versao(pdf: &[u8]) -> String {
    fn achar(h: &[u8], a: &[u8], de: usize) -> Option<usize> {
        h[de..].windows(a.len()).position(|w| w == a).map(|i| i + de)
    }
    fn antes(h: &[u8], a: &[u8], ate: usize) -> Option<usize> {
        h[..ate].windows(a.len()).rposition(|w| w == a)
    }
    let fim = antes(pdf, b"\nxref\n", pdf.len()).unwrap();
    let mut corpo = pdf[..fim].to_vec();
    for marca in [&b"/Creator("[..], &b"/Type/Metadata"[..]] {
        let i = achar(&corpo, marca, 0).unwrap();
        assert!(achar(&corpo, marca, i + 1).is_none());
        let ini = antes(&corpo, b"\n", antes(&corpo, b" 0 obj", i).unwrap()).unwrap();
        let fim = achar(&corpo, b"endobj", i).unwrap() + "endobj".len();
        corpo.drain(ini..fim);
    }
    sha256(&corpo)
}

/// F1 (j): nada muda no PDF de um cálculo sem grupo além da condição e da observação da biblioteca (fecho F1, item 1):
/// sem entrada de biblioteca, os bytes de `de5dd72` (na versão 6.4.0) e, em qualquer versão, o mesmo corpo.
#[test]
fn pdf_sem_grupo_igual_ao_da_f0() {
    let pdf = |doc: CalculoDoc| {
        let s = gerar(&CalculoAberto { doc, origens: vec![], avisos: vec![] }, &modelo(), &ident(), momento()).unwrap();
        assert!(s.avisos.is_empty(), "{:?}", s.avisos);
        s.pdf
    };
    let forma = gerar(&aberto(), &modelo(), &ident(), momento()).unwrap();
    assert!(forma.avisos.is_empty());
    let gravado_doc: CalculoDoc = fixture("f0-gravado-frenagem.json");
    let gravado = pdf(gravado_doc.clone());
    let forma_sem = pdf(sem_biblioteca(&fixture("calculo-forma.json")));
    let gravado_sem = pdf(sem_biblioteca(&gravado_doc));
    assert_eq!(
        [&forma.pdf, &gravado, &forma_sem, &gravado_sem].map(|p| sha256_sem_versao(p)),
        [PDF_F0_FORMA_SEM_VERSAO, PDF_F0_GRAVADO_SEM_VERSAO, PDF_F0_FORMA_SEM_BIB_SEM_VERSAO, PDF_F0_GRAVADO_SEM_BIB_SEM_VERSAO].map(String::from)
    );
    if env!("CARGO_PKG_VERSION") == PDF_F0_VERSAO {
        assert_eq!(
            [&forma.pdf, &gravado, &forma_sem, &gravado_sem].map(|p| sha256(p)),
            [PDF_F0_FORMA, PDF_F0_GRAVADO, PDF_F0_FORMA_SEM_BIB, PDF_F0_GRAVADO_SEM_BIB].map(String::from)
        );
    }
}

/// Fecho F1, item 1: a condição e a observação de cada entrada de biblioteca chegam ao PDF, da cópia gravada no
/// documento (nenhum campo novo no documento), na linha da entrada e na subtabela da origem; sem biblioteca, não há
/// "Condição" nem "Observação".
#[test]
fn biblioteca_condicao_e_observacao_no_pdf() {
    let gravado: CalculoDoc = fixture("f0-gravado-frenagem.json");
    let copia = |doc: &CalculoDoc, chave: &str| match &doc.entradas.iter().find(|e| e.chave == chave).unwrap().procedencia {
        Procedencia::Biblioteca(b) => b.entrada.clone(),
        _ => unreachable!(),
    };
    let mu = copia(&gravado, "mu");
    let a = CalculoAberto { doc: gravado.clone(), origens: vec![], avisos: vec![] };
    let texto = texto_de(&a);
    assert!(texto.contains("Condição asfalto; seco; automóvel leve"), "{texto}");
    assert!(sem_espacos(&texto).contains(&sem_espacos(&format!("Observação {}", mu.observacao))), "{texto}");
    let d = dados(&a, &modelo(), &ident(), momento()).unwrap();
    let linha_mu = d["entradas"].as_array().unwrap().iter().find(|l| l["rotulo"] == "Atrito pneu–pavimento").unwrap();
    assert_eq!((linha_mu["condicao"].as_str(), linha_mu["observacao"].as_str()), (Some("asfalto; seco; automóvel leve"), Some(mu.observacao.as_str())));
    assert!(d["entradas"].as_array().unwrap().iter().filter(|l| l["rotulo"] != "Atrito pneu–pavimento").all(|l| l["condicao"] == "" && l["observacao"] == ""));
    // trechos: a moto deitada de Peck
    let t = aberto_trechos();
    let fa = copia(&t.doc, "fa");
    let texto = texto_t(&t);
    let condicao = fa.condicao.iter().map(|c| c.valor.as_str()).collect::<Vec<_>>().join("; ");
    assert!(sem_espacos(&texto).contains(&sem_espacos(&format!("Condição {condicao}"))), "{texto}");
    assert!(sem_espacos(&texto).contains(&sem_espacos(&fa.observacao)), "{texto}");
    // subtabela da origem (trecho único lendo de trechos): a condição e a observação da origem
    let texto = texto_de(&trecho_unico_com_origem_trechos());
    assert!(sem_espacos(&texto).contains(&sem_espacos(&condicao)), "{texto}");
    // sem biblioteca: nada disso
    let texto = texto_de(&CalculoAberto { doc: sem_biblioteca(&gravado), origens: vec![], avisos: vec![] });
    assert!(!texto.contains("Condição") && !texto.contains("Observação"), "{texto}");
}

// ---------- F1: trechos (contrato-f1 (j)); fixture `f1-trechos-forma.json` (forma: as saídas não são de conta; a memória é a do motor) ----------

fn modelo_trechos() -> DescricaoModelo {
    fixture::<Vec<DescricaoModelo>>("modelos.json").into_iter().find(|d| d.id == "velocidade_trechos").unwrap()
}

fn aberto_trechos() -> CalculoAberto {
    CalculoAberto { doc: fixture("f1-trechos-forma.json"), origens: vec![], avisos: vec![] }
}

fn entrada_t(a: &CalculoAberto, pdf_a: bool) -> Entrada {
    entrada(a, &modelo_trechos(), &ident(), momento(), pdf_a).unwrap()
}

fn texto_t(a: &CalculoAberto) -> String {
    relatorio_pdf::texto(&entrada_t(a, false)).unwrap()
}

/// O texto de cada página: o rodapé ("Página k de n") fecha a página no texto corrido; o resto depois do último
/// rodapé é vazio.
fn paginas(texto: &str) -> Vec<String> {
    let mut v: Vec<String> = Vec::new();
    let mut resto = texto;
    while let Some(i) = resto.find("Página ") {
        let depois = &resto[i + "Página ".len()..];
        let n: String = depois.chars().take_while(|c| c.is_ascii_digit() || *c == ' ' || "de".contains(*c)).collect();
        v.push(resto[..i].to_string());
        resto = &depois[n.len()..];
    }
    assert!(resto.trim().is_empty(), "{resto}");
    v
}

/// Entrada fixa (com o item): a incerteza-padrão dela sai "—".
pub(crate) fn nao_sai_t(caminho: &str, doc: &CalculoDoc) -> bool {
    let base = &doc.resultado.as_ref().unwrap().cenarios[0];
    base.entradas.iter().enumerate().any(|(i, r)| {
        doc.entradas.iter().any(|e| e.chave == r.chave && e.item == r.item && matches!(e.distribuicao, Distribuicao::Fixo { .. }))
            && caminho == format!(".cenarios[0].entradas[{i}].incerteza_padrao.t")
    })
}

#[test]
fn trechos_cabecalho_por_item() {
    let a = aberto_trechos();
    let d = dados(&a, &modelo_trechos(), &ident(), momento()).unwrap();
    let cab: Vec<(String, Option<String>)> =
        d["entradas"].as_array().unwrap().iter().map(|l| (l["rotulo"].as_str().unwrap().to_string(), l["cabecalho"].as_str().map(String::from))).collect();
    let com: Vec<_> = cab.iter().filter(|(_, c)| c.is_some()).map(|(r, c)| (r.as_str(), c.as_deref().unwrap())).collect();
    assert_eq!(com, [("Distância · Trecho 1", "Trecho 1 · Frenagem"), ("Distância · Trecho 2", "Trecho 2 · Arrasto")], "{cab:?}");
    // no PDF: cada cabeçalho uma vez, antes das linhas do item dele e depois das do item anterior
    let texto = texto_t(&a);
    secoes_em_ordem(&texto);
    let pos = |t: &str| {
        assert_eq!(texto.matches(t).count(), 1, "{t}");
        texto.find(t).unwrap()
    };
    let (t1, t2) = (pos("Trecho 1 · Frenagem"), pos("Trecho 2 · Arrasto"));
    let entrada = |r: &str| texto.find(&format!("Entrada {r} (")).unwrap_or_else(|| panic!("{r}"));
    assert!(entrada("Velocidade no fim do último trecho") < t1 && entrada("Gravidade") < t1);
    assert!(t1 < entrada("Distância · Trecho 1") && entrada("Inclinação da via · Trecho 1") < t2);
    assert!(t2 < entrada("Distância · Trecho 2") && entrada("Inclinação da via · Trecho 2") < texto.find(" 3 Método ").unwrap());
    // o cabeçalho é título sem número (os das seções seguem 1 a 7)
    assert!(!texto.contains("2.1 Trecho"));
}

/// Tipo do item pelo `Forma::tipo` (regra de `tipo_do_item`), inclusive no documento malformado (contrato-f1 (e)).
#[test]
fn trechos_tipo_do_cabecalho() {
    let m = modelo_trechos();
    let e = |chave: &str, item: u32| EntradaVinculada { chave: chave.into(), item, unidade: Unidade::Adim, distribuicao: Distribuicao::Fixo { valor: 1.0 }, procedencia: Procedencia::Padrao };
    let rot = |es: &[EntradaVinculada]| cabecalhos(&m, es).into_iter().map(|(_, _, t)| t).collect::<Vec<_>>();
    assert_eq!(rot(&[e("v_f", 0), e("d", 0), e("fa", 0), e("theta", 0), e("d", 1), e("mu", 1), e("eta", 1), e("theta", 1)]), ["Trecho 1 · Arrasto", "Trecho 2 · Frenagem"]);
    // η presente e fa: frenagem; sem θ e sem η: frenagem
    assert_eq!(rot(&[e("eta", 0), e("fa", 0), e("theta", 0), e("d", 1)]), ["Trecho 1 · Frenagem", "Trecho 2 · Frenagem"]);
    // fora de grupo só: nenhum cabeçalho; acima do teto: sem tipo e sem alocar pelo item pedido
    assert!(rot(&[e("v_f", 0), e("g", 0)]).is_empty());
    let alem = rot(&[e("d", u32::MAX), e("theta", 0)]);
    assert_eq!(alem.len(), 7);
    assert!(alem.iter().all(|t| !t.contains('·')), "{alem:?}");
}

#[test]
fn trechos_rotulos_e_simbolos_com_item() {
    let a = aberto_trechos();
    let d = dados(&a, &modelo_trechos(), &ident(), momento()).unwrap();
    let linhas: Vec<(&str, &str, &str)> =
        d["entradas"].as_array().unwrap().iter().map(|l| (l["rotulo"].as_str().unwrap(), l["simbolo"].as_str().unwrap(), l["simbolo_texto"].as_str().unwrap())).collect();
    assert_eq!(
        linhas,
        [
            ("Velocidade no fim do último trecho", "v_f", "v_f"),
            ("Gravidade", "g", "g"),
            ("Distância · Trecho 1", "d_1", "d₁"),
            ("Atrito pneu–pavimento · Trecho 1", "μ_1", "μ₁"),
            ("Eficiência de frenagem · Trecho 1", "η_1", "η₁"),
            ("Inclinação da via · Trecho 1", "θ_1", "θ₁"),
            ("Distância · Trecho 2", "d_2", "d₂"),
            ("Fator de arrasto · Trecho 2", "f_(a,2)", "f_a₂"),
            ("Inclinação da via · Trecho 2", "θ_2", "θ₂"),
        ]
    );
    let inc = &d["incerteza"];
    let bal: Vec<(&str, &str)> = inc["balanco"].as_array().unwrap().iter().map(|b| (b["rotulo"].as_str().unwrap(), b["simbolo_texto"].as_str().unwrap())).collect();
    assert_eq!(bal[3], ("Atrito pneu–pavimento · Trecho 1", "μ₁"));
    assert_eq!(bal[7], ("Fator de arrasto · Trecho 2", "f_a₂"));
    let vir: Vec<(&str, &str)> = inc["viradas"][0]["linhas"].as_array().unwrap().iter().map(|l| (l["rotulo"].as_str().unwrap(), l["simbolo"].as_str().unwrap())).collect();
    assert_eq!(vir, [("Atrito pneu–pavimento · Trecho 1", "μ_1"), ("Fator de arrasto · Trecho 2", "f_(a,2)")]);
    assert_eq!(inc["viradas"][0]["condicao"], "Velocidade no início do primeiro trecho superior a 60 km/h");
    // aviso que cita entrada em grupo: com o item
    let av = d["avisos"].as_array().unwrap();
    let curto = av.iter().find(|x| x["texto"] == avisos::texto_pdf(codigo::ARRASTO_CURTO)).unwrap();
    assert_eq!(curto["entrada"], "Distância · Trecho 2");

    let texto = texto_t(&a);
    for t in ["Entrada Fator de arrasto · Trecho 2", "Fator de arrasto · Trecho 2", "Entrada: Distância · Trecho 2", "Atrito pneu–pavimento · Trecho 1"] {
        assert!(texto.contains(t), "{t:?} não está em: {texto}");
    }
    // PDF/A-2b + PDF/UA-1 sem aviso: todo símbolo com o texto alternativo
    let s = gerar(&a, &modelo_trechos(), &ident(), momento()).unwrap();
    assert!(s.avisos.is_empty(), "{:?}", s.avisos);
    assert!(contem(&s.pdf, b"<pdfaid:part>2</pdfaid:part>") && contem(&s.pdf, b"<pdfaid:conformance>B</pdfaid:conformance>") && contem(&s.pdf, b"<pdfuaid:part>1</pdfuaid:part>"));
}

#[test]
fn trechos_uma_linha_por_v_t() {
    let a = aberto_trechos();
    let d = dados(&a, &modelo_trechos(), &ident(), momento()).unwrap();
    let inc = &d["incerteza"];
    // a principal tem a tabela dela; as v_t vão juntas, uma linha por item
    let saidas: Vec<&str> = inc["saidas"].as_array().unwrap().iter().map(|s| s["rotulo"].as_str().unwrap()).collect();
    assert_eq!(saidas, ["Velocidade no início do primeiro trecho"]);
    let g = inc["grupos_de_saidas"].as_array().unwrap();
    assert_eq!(g.len(), 1);
    assert_eq!((g[0]["rotulo"].as_str(), g[0]["unidade"].as_str()), (Some("Velocidade no início do trecho"), Some("km/h")));
    let linhas: Vec<&str> = g[0]["linhas"].as_array().unwrap().iter().map(|s| s["rotulo"].as_str().unwrap()).collect();
    assert_eq!(linhas, ["Velocidade no início do trecho · Trecho 1", "Velocidade no início do trecho · Trecho 2"]);

    let texto = texto_t(&a);
    assert_eq!(texto.matches("Monte Carlo · Velocidade no início do trecho (km/h)").count(), 1);
    assert_eq!(texto.matches("Caso central Média Incerteza-padrão Mediana Mínimo Máximo").count(), 1);
    assert_eq!(texto.matches("P2,5 P5 P25 P75 P95 P97,5").count(), 1);
    // cada linha: o rótulo e os números da saída, na ordem das colunas
    let base = &a.doc.resultado.as_ref().unwrap().cenarios[0];
    for s in base.saidas.iter().filter(|s| s.chave == "v_t") {
        let r = format!("Velocidade no início do trecho · Trecho {}", s.item + 1);
        let p = &s.percentis;
        let a1 = format!("{r} {} {} {} {} {} {}", formato::com_unidade(&s.central.t, s.unidade), s.media.t, s.desvio.t, p.p50.t, s.minimo.t, s.maximo.t);
        let a2 = format!("{r} {} {} {} {} {} {}", p.p2_5.t, p.p5.t, p.p25.t, p.p75.t, p.p95.t, p.p97_5.t);
        assert!(texto.contains(&a1) && texto.contains(&a2), "{a1:?} / {a2:?}: {texto}");
    }
}

#[test]
fn trechos_formula_em_tres_linhas() {
    let a = aberto_trechos();
    let m = modelo_trechos();
    let d = dados(&a, &m, &ident(), momento()).unwrap();
    assert_eq!(d["metodo"]["formula"]["typst"], m.formula_typst);
    assert_eq!(d["metodo"]["formula"]["alt"], m.formula);
    assert_eq!(m.formula_typst.matches(" \\ ").count(), 2, "três linhas");
    let texto = texto_t(&a);
    let metodo = &texto[texto.find(" 3 Método ").unwrap()..texto.find(" 4 Memória de cálculo ").unwrap()];
    // a soma, a definição de f na frenagem e a do arrasto, nessa ordem
    let (soma, fren, arr) = (metodo.find('∑').expect("soma"), metodo.find("(frenagem)").expect("frenagem"), metodo.find("(arrasto)").expect("arrasto"));
    assert!(soma < fren && fren < arr, "{metodo}");
    assert!(metodo.contains("Frenagem e arrasto · trechos, versão 1"));
    // as referências (o endereço longo se parte na margem: compara sem os espaços)
    for r in m.referencias.iter().map(referencia) {
        assert!(r.contains("Acesso em") && sem_espacos(metodo).contains(&sem_espacos(&r)), "{r}");
    }
}

#[test]
fn trechos_memoria_uma_linha_por_trecho() {
    let a = aberto_trechos();
    let texto = texto_t(&a);
    let corrido = sem_espacos(&texto);
    let base = &a.doc.resultado.as_ref().unwrap().cenarios[0];
    let mut antes = 0;
    for p in &base.memoria {
        let alvo = sem_espacos(&format!("{} {}", p.descricao, p.expressao));
        let i = corrido[antes..].find(&alvo).unwrap_or_else(|| panic!("{alvo}")) + antes;
        antes = i;
    }
    for t in ["Fator de arrasto efetivo · Trecho 1", "Fator de arrasto efetivo · Trecho 2", "Velocidade no início do trecho · Trecho 2", "Velocidade no início do trecho · Trecho 1"] {
        assert_eq!(base.memoria.iter().filter(|p| p.descricao == t).count(), 1, "{t}");
    }
}

#[test]
fn trechos_cada_texto_de_numero_aparece() {
    let a = aberto_trechos();
    let texto = texto_t(&a);
    let mut r = serde_json::to_value(a.doc.resultado.as_ref().unwrap()).unwrap();
    let mut todos = Vec::new();
    textos_de_numero(&mut r, "", &mut todos, &mut |_: &str, _: &str| None);
    assert!(todos.len() > 80, "{}", todos.len());
    for (c, t) in &todos {
        assert!(aparece(&texto, t), "{c} = {t:?} não aparece");
    }
    // trocado o texto, o PDF mostra o trocado (menos a incerteza das entradas fixas, que sai "—")
    let mut b = aberto_trechos();
    let mut r = serde_json::to_value(b.doc.resultado.as_ref().unwrap()).unwrap();
    let doc = b.doc.clone();
    let mut n = 0;
    let mut trocados = Vec::new();
    textos_de_numero(&mut r, "", &mut trocados, &mut |c: &str, _: &str| {
        n += 1;
        (!nao_sai_t(c, &doc)).then(|| format!("Q{n}Z"))
    });
    b.doc.resultado = Some(serde_json::from_value(r).unwrap());
    let texto = texto_t(&b);
    let marcados: Vec<_> = trocados.iter().filter(|(_, t)| t.starts_with('Q')).collect();
    assert_eq!(marcados.len() + 4, trocados.len(), "v_f, g, η·0 e θ·0: as entradas fixas da fixture");
    for (c, t) in marcados {
        assert!(aparece(&texto, t), "{c} = {t:?} não aparece");
    }
}

#[test]
fn trechos_texto_hostil_sai_como_texto() {
    let hostil = "#import \"x.typ\": * #eval(\"1+1\") \" \\ $x^2$ *negrito* _ital_ <rotulo> @ref 😀 \u{5e9}\u{5dc}\u{5d5}\u{5dd} \u{645}\u{631}\u{62d}\u{628}\u{627} \u{202E}fim\n\n= Trecho 9 · Falso\n";
    let mut a = aberto_trechos();
    a.doc.titulo = hostil.into();
    for e in a.doc.entradas.iter_mut() {
        if let Procedencia::Informado(p) = &mut e.procedencia {
            p.fonte = hostil.into();
        }
    }
    let s = gerar(&a, &modelo_trechos(), &ident(), momento()).unwrap();
    assert!(s.avisos.len() == 1 && s.avisos[0].contains('😀'), "{:?}", s.avisos);
    assert!(contem(&s.pdf, b"<pdfaid:part>2</pdfaid:part>"));
    let texto = texto_t(&a);
    secoes_em_ordem(&texto);
    let visivel = "#import \"x.typ\": * #eval(\"1+1\") \" \\ $x^2$ *negrito* _ital_ <rotulo> @ref □";
    // título (na abertura; o rodapé corta em 60 caracteres) e a fonte de d·0, μ·0, d·1 e θ·1
    assert_eq!(texto.matches(visivel).count(), 5, "{texto}");
    assert_eq!(texto.matches("= Trecho 9 · Falso").count(), 5);
    assert_eq!((texto.matches("Trecho 1 · Frenagem").count(), texto.matches("Trecho 2 · Arrasto").count()), (1, 1));
}

/// O máximo de trechos (6, frenagem e arrasto alternados), montado a partir da fixture: textos de número distintos
/// por item, memória com os passos de cada trecho, balanço e viradas por item.
fn seis_trechos() -> CalculoAberto {
    let a = aberto_trechos();
    let mut doc = a.doc.clone();
    let r = doc.resultado.as_mut().unwrap();
    let base = &mut r.cenarios[0];
    let sub = |k: u32| char::from_u32(0x2080 + k).unwrap();
    let modelo_e: Vec<EntradaVinculada> = a.doc.entradas.clone();
    let modelo_r = base.entradas.clone();
    let tipo = |k: u32| if k % 2 == 0 { 0 } else { 1 };
    let (mut es, mut rs) = (modelo_e[..2].to_vec(), modelo_r[..2].to_vec());
    for k in 0..6u32 {
        for (e, x) in modelo_e.iter().zip(&modelo_r).filter(|(e, _)| e.item == tipo(k) && e.chave != "v_f" && e.chave != "g") {
            let (mut e, mut x) = (e.clone(), x.clone());
            (e.item, x.item) = (k, k);
            if e.chave == "d" {
                e.distribuicao = Distribuicao::Normal { media: 10.0 + f64::from(k), desvio: 0.3, min: None, max: None };
                x.central.t = format!("{},00", 10 + k);
            }
            es.push(e);
            rs.push(x);
        }
    }
    let saidas = base.saidas.clone();
    let mut novas = vec![saidas[0].clone()];
    for k in 0..6u32 {
        let mut s = saidas[1 + tipo(k) as usize].clone();
        s.item = k;
        s.media.t = format!("{},{}", 70 - 5 * k, k);
        s.maximo.t = format!("{},{}", 90 - 5 * k, k);
        novas.push(s);
    }
    let bal0 = novas[0].balanco.clone();
    novas[0].balanco = rs
        .iter()
        .enumerate()
        .map(|(i, x)| {
            let mut b = bal0.iter().find(|b| b.chave == x.chave).unwrap().clone();
            b.item = x.item;
            b.fracao_texto = format!("{} %", 40 + i);
            b
        })
        .collect();
    let virada0 = base.viradas.clone();
    base.viradas = (0..6u32).map(|k| {
        let mut v = virada0[tipo(k) as usize].clone();
        v.item = k;
        v
    }).collect();
    // passos pela descrição, não pela posição: a memória da fixture vai ser regravada pelo motor (fecho)
    let mem = base.memoria.clone();
    let passo = |d: &str| mem.iter().find(|p| p.descricao == d).unwrap_or_else(|| panic!("{d}"));
    let (f_fren, f_arr, v_ult, v_meio, v_fim) = (
        passo("Fator de arrasto efetivo · Trecho 1"),
        passo("Fator de arrasto efetivo · Trecho 2"),
        passo("Velocidade no início do trecho · Trecho 2"),
        passo("Velocidade no início do trecho · Trecho 1"),
        passo("Velocidade no início do primeiro trecho"),
    );
    let mut passos = Vec::new();
    for k in 1..=6u32 {
        let mut p = if k % 2 == 1 { f_fren.clone() } else { f_arr.clone() };
        let de = if k % 2 == 1 { 1 } else { 2 };
        p.descricao = format!("Fator de arrasto efetivo · Trecho {k}");
        p.expressao = p.expressao.replace(&format!("f{}", sub(de)), &format!("f{}", sub(k)));
        p.typst = p.typst.replace(&format!("f_{de}"), &format!("f_{k}"));
        passos.push(p);
    }
    for k in (1..=6u32).rev() {
        let mut p = if k == 6 { v_ult.clone() } else { v_meio.clone() };
        p.descricao = format!("Velocidade no início do trecho · Trecho {k}");
        p.expressao = if k == 6 { "v₆ = √(v_f² + 2·g·d₆·f₆)".into() } else { format!("v{} = √(v{}² + 2·g·d{}·f{})", sub(k), sub(k + 1), sub(k), sub(k)) };
        p.resultado = format!("{},{} m/s", 10 + k, k);
        passos.push(p);
    }
    passos.push(v_fim.clone());
    base.memoria = passos;
    base.entradas = rs;
    base.saidas = novas;
    let curto = r.avisos[0].clone();
    r.avisos.extend((1..6u32).filter(|k| k % 2 == 1 && *k != 1).map(|k| Aviso { item: Some(k), ..curto.clone() }));
    doc.entradas = es;
    CalculoAberto { doc, origens: vec![], avisos: vec![] }
}

/// Com 6 trechos: PDF/A sem aviso, nada passa da margem nem vaza da folha; cada cabeçalho na página da primeira
/// entrada do item; as tabelas das v_t inteiras numa página; cada passo da memória e cada linha do balanço numa página.
#[test]
fn trechos_seis_sem_tabela_cortada() {
    let a = seis_trechos();
    let m = modelo_trechos();
    let s = gerar(&a, &m, &ident(), momento()).unwrap();
    assert!(s.avisos.is_empty() && contem(&s.pdf, b"<pdfaid:part>2</pdfaid:part>"), "{:?}", s.avisos);
    let e = entrada_t(&a, false);
    assert_eq!(transbordos(&e), vec![]);
    so_o_rodape(&e);
    let texto = relatorio_pdf::texto(&e).unwrap();
    secoes_em_ordem(&texto);
    let pags = paginas(&texto);
    assert_eq!(pags.len(), s.paginas);
    assert!(pags[0].contains(" 1 Pergunta e conclusão "));
    let na_mesma = |partes: &[String]| pags.iter().any(|p| partes.iter().all(|x| p.contains(x.as_str())));
    // cada cabeçalho com a primeira entrada do item; o modelo do método com a fórmula de três linhas
    let juntos: Vec<Vec<String>> = (1..=6)
        .map(|k| {
            let tipo = if k % 2 == 1 { "Frenagem" } else { "Arrasto" };
            vec![format!("Trecho {k} · {tipo}"), format!("Entrada Distância · Trecho {k} (")]
        })
        .chain([vec![" 3 Método ".to_string(), "Frenagem e arrasto · trechos, versão 1".to_string(), "∑".to_string(), "(frenagem)".to_string(), "(arrasto)".to_string()]])
        .collect();
    for j in &juntos {
        assert_eq!(texto.matches(j[0].as_str()).count(), 1, "{j:?}");
        assert!(na_mesma(j), "{j:?} em páginas diferentes");
    }
    // as duas tabelas das v_t, inteiras na página do título delas
    let mut v_t = vec!["Monte Carlo · Velocidade no início do trecho (km/h)".to_string(), "P2,5 P5 P25 P75 P95 P97,5".to_string()];
    let base = &a.doc.resultado.as_ref().unwrap().cenarios[0];
    for x in base.saidas.iter().filter(|x| x.chave == "v_t") {
        v_t.push(format!("Velocidade no início do trecho · Trecho {} {}", x.item + 1, formato::com_unidade(&x.central.t, x.unidade)));
        v_t.push(format!("Velocidade no início do trecho · Trecho {} {}", x.item + 1, x.percentis.p2_5.t));
    }
    assert_eq!(v_t.len(), 14);
    assert!(na_mesma(&v_t), "tabela das v_t partida");
    // o mesmo em toda altura da página: a conclusão mais longa, ~3 linhas por passo, empurra tudo para baixo (medido na
    // revisão: sem o título preso, algum cabeçalho sai longe da entrada em 18 das 19 alturas; com a tabela das v_t
    // partível, ela se parte em 11 das 19)
    for i in 1..=18 {
        let mut b = a.clone();
        let r = b.doc.resultado.as_mut().unwrap();
        r.conclusao = format!("{} {}", r.conclusao, "acréscimo ".repeat(30 * i));
        let pags = paginas(&relatorio_pdf::texto(&entrada_t(&b, false)).unwrap());
        let na_mesma = |partes: &[String]| pags.iter().any(|p| partes.iter().all(|x| p.contains(x.as_str())));
        assert!(na_mesma(&v_t), "tabela das v_t partida com {i} passos");
        for j in &juntos {
            assert!(na_mesma(j), "{j:?} em páginas diferentes com {i} passos");
        }
    }
    // memória: descrição e expressão juntas, uma vez por trecho
    let corridas: Vec<String> = pags.iter().map(|p| sem_espacos(p)).collect();
    assert_eq!(base.memoria.len(), 13);
    for p in &base.memoria {
        let alvo = sem_espacos(&format!("{} {}", p.descricao, p.expressao));
        assert!(corridas.iter().any(|c| c.contains(&alvo)), "{alvo}");
    }
    // balanço: o rótulo e a fração da linha na mesma página
    let bal = &base.saidas[0].balanco;
    assert_eq!(bal.len(), 2 + 3 * 4 + 3 * 3);
    for b in bal {
        let rotulo = m::rotulo_da_entrada(&m, &b.chave, b.item);
        assert!(pags.iter().any(|p| p.contains(&rotulo) && aparece(p, &b.fracao_texto)), "{rotulo} {}", b.fracao_texto);
    }
    // e cada número continua lá
    let mut r = serde_json::to_value(a.doc.resultado.as_ref().unwrap()).unwrap();
    let mut todos = Vec::new();
    textos_de_numero(&mut r, "", &mut todos, &mut |_: &str, _: &str| None);
    for (c, t) in &todos {
        assert!(aparece(&texto, t), "{c} = {t:?} não aparece");
    }
}

/// Fecho: GT1 (Gurgel 2015, Fig. 5) pelo modelo de verdade, μ₁ uniforme 0,65–0,75; cada texto de número do resultado
/// no PDF, os cabeçalhos e as linhas das v_t.
#[test]
fn fecho_trechos_numeros_de_um_resultado_de_verdade() {
    use crate::models::reconstrucao::{Biblioteca, ProcInformado};
    let m = modelo_trechos();
    let inf = |chave: &str, item: u32, unidade: Unidade, d: Distribuicao| EntradaVinculada {
        chave: chave.into(),
        item,
        unidade,
        distribuicao: d,
        procedencia: Procedencia::Informado(ProcInformado { fonte: "Gurgel 2015, Fig. 5".into() }),
    };
    let padrao = |chave: &str, item: u32| {
        let p = m.entradas.iter().find(|x| x.chave == chave).unwrap().padrao.clone().unwrap();
        EntradaVinculada { chave: chave.into(), item, unidade: p.unidade, distribuicao: p.distribuicao, procedencia: Procedencia::Padrao }
    };
    let mut a = aberto_trechos();
    a.doc.entradas = vec![
        inf("v_f", 0, Unidade::KmH, Distribuicao::Fixo { valor: 50.0 }),
        padrao("g", 0),
        inf("d", 0, Unidade::M, Distribuicao::Fixo { valor: 20.0 }),
        inf("mu", 0, Unidade::Adim, Distribuicao::Uniforme { min: 0.65, max: 0.75 }),
        padrao("eta", 0),
        padrao("theta", 0),
        inf("d", 1, Unidade::M, Distribuicao::Fixo { valor: 30.0 }),
        inf("mu", 1, Unidade::Adim, Distribuicao::Fixo { valor: 0.5 }),
        padrao("eta", 1),
        padrao("theta", 1),
    ];
    let bib = Biblioteca { versao: "teste".into(), entradas: vec![] };
    let ctx = calculo::Contexto { biblioteca: &bib, versao_sicro: "6.4.0" };
    let pedido = calculo::PedidoCalculo { modelo_id: &a.doc.modelo_id, modelo_versao: 1, entradas: &a.doc.entradas, cenarios: &[], config: &a.doc.config };
    let c = calculo::calcular(&pedido, &ctx).unwrap();
    assert_eq!(c.estado, EstadoCalculo::Calculado);
    a.doc.resultado = c.resultado;
    let desc = modelos::atual(&a.doc.modelo_id).unwrap().descricao();
    let s = gerar(&a, &desc, &ident(), momento()).unwrap();
    assert!(s.avisos.is_empty(), "{:?}", s.avisos);
    let texto = relatorio_pdf::texto(&entrada(&a, &desc, &ident(), momento(), false).unwrap()).unwrap();
    let mut r = serde_json::to_value(a.doc.resultado.as_ref().unwrap()).unwrap();
    let mut todos = Vec::new();
    textos_de_numero(&mut r, "", &mut todos, &mut |_: &str, _: &str| None);
    for (caminho, t) in &todos {
        assert!(nao_sai_t(caminho, &a.doc) || aparece(&texto, t), "{caminho} = {t:?}");
    }
    for t in ["Trecho 1 · Frenagem", "Trecho 2 · Frenagem", "Velocidade no início do trecho · Trecho 2", "Atrito pneu–pavimento · Trecho 1"] {
        assert!(texto.contains(t), "{t}");
    }
    // destaque de GT1: u ≈ 0,74 km/h dá duas casas (D-A; contrato-f1 (k) M1 e L1: "99,37")
    assert!(aparece(&texto, "99,37 km/h"), "{texto}");
}

/// Um trecho só: o primeiro da fixture; o que é do trecho 2 (entradas, `v_t`, balanço, virada, aviso, passos) sai.
fn um_trecho() -> CalculoAberto {
    let mut a = aberto_trechos();
    a.doc.entradas.retain(|e| e.item == 0);
    let r = a.doc.resultado.as_mut().unwrap();
    r.avisos.retain(|x| x.codigo != codigo::ARRASTO_CURTO);
    let b = &mut r.cenarios[0];
    b.entradas.retain(|e| e.item == 0);
    b.saidas.retain(|s| s.item == 0);
    for s in b.saidas.iter_mut() {
        s.balanco.retain(|x| x.item == 0);
    }
    b.viradas.retain(|v| v.item == 0);
    b.memoria.retain(|p| !p.descricao.ends_with("· Trecho 2"));
    a
}

/// Cálculo de trechos com `v_f` de um cálculo "Frenagem · trecho único" (a origem da fixture da F0) e os avisos dela.
fn trechos_com_origem_trecho_unico() -> CalculoAberto {
    let mut a = aberto_trechos();
    let f0: CalculoDoc = fixture("calculo-forma.json");
    let vf = f0.entradas.iter().find(|e| e.chave == "v_f").unwrap().clone();
    let titulo = match &vf.procedencia { Procedencia::Calculo(p) => p.titulo.clone(), _ => unreachable!() };
    let alvo = a.doc.entradas.iter_mut().find(|e| e.chave == "v_f").unwrap();
    alvo.procedencia = vf.procedencia.clone();
    alvo.distribuicao = vf.distribuicao.clone();
    let herdados: Vec<Aviso> = f0.resultado.as_ref().unwrap().avisos.iter().filter(|x| x.origem.as_deref() == Some(titulo.as_str())).cloned().collect();
    a.doc.resultado.as_mut().unwrap().avisos.extend(herdados);
    a
}

/// Cálculo de trecho único (a fixture da F0) com `v_f` da `v_t` do trecho 2 de um cálculo de trechos e os avisos dele.
fn trecho_unico_com_origem_trechos() -> CalculoAberto {
    let mut a = aberto();
    let t: CalculoDoc = fixture("f1-trechos-forma.json");
    let titulo = "Arrasto depois do impacto".to_string();
    let e = a.doc.entradas.iter_mut().find(|e| e.chave == "v_f").unwrap();
    if let Procedencia::Calculo(p) = &mut e.procedencia {
        p.modelo_id = "velocidade_trechos".into();
        p.saida = "v_t".into();
        p.item = 1;
        p.entradas = t.entradas.clone();
        p.resumo = t.resultado.as_ref().unwrap().cenarios[0].entradas.clone();
        p.avisos = t.resultado.as_ref().unwrap().avisos.clone();
        p.ciencias = vec![];
    }
    let r = a.doc.resultado.as_mut().unwrap();
    r.avisos.retain(|x| x.origem.is_none());
    r.avisos.extend(t.resultado.as_ref().unwrap().avisos.iter().map(|x| Aviso { origem: Some(titulo.clone()), ..x.clone() }));
    a
}

#[test]
fn trechos_um_so() {
    let a = um_trecho();
    let s = gerar(&a, &modelo_trechos(), &ident(), momento()).unwrap();
    assert!(s.avisos.is_empty() && contem(&s.pdf, b"<pdfaid:part>2</pdfaid:part>"), "{:?}", s.avisos);
    let texto = texto_t(&a);
    secoes_em_ordem(&texto);
    assert_eq!(texto.matches("Trecho 1 · Frenagem").count(), 1);
    assert!(!texto.contains("· Trecho 2 ("), "{texto}");
    let d = dados(&a, &modelo_trechos(), &ident(), momento()).unwrap();
    let g = d["incerteza"]["grupos_de_saidas"].as_array().unwrap();
    assert_eq!(g.len(), 1);
    assert_eq!(g[0]["linhas"].as_array().unwrap().len(), 1);
    assert_eq!(texto.matches("Monte Carlo · Velocidade no início do trecho (km/h)").count(), 1);
}

/// Aviso herdado de um cálculo de origem: a entrada citada é a da origem, com o rótulo pelo modelo DA ORIGEM e o item
/// dela (como a tela, revisão do T5), nos dois sentidos.
#[test]
fn trechos_aviso_de_origem_pelo_modelo_da_origem() {
    let entradas_de_origem = |d: &Value| -> Vec<String> {
        d["avisos"].as_array().unwrap().iter().filter(|a| a["origem"].is_string()).filter_map(|a| a["entrada"].as_str().map(String::from)).collect()
    };
    // trechos <- trecho único: "Distância de frenagem" da origem, não "Distância · Trecho 1" deste cálculo
    let a = trechos_com_origem_trecho_unico();
    let d = dados(&a, &modelo_trechos(), &ident(), momento()).unwrap();
    assert_eq!(entradas_de_origem(&d), ["Distância de frenagem", "Distância de frenagem"]);
    let texto = texto_t(&a);
    assert!(texto.contains("Entrada: Distância de frenagem Cálculo de origem: Arrasto depois do impacto"), "{texto}");
    assert!(texto.contains("saída Velocidade no início da marca"));
    // trecho único <- trechos: "Distância · Trecho 2" da origem, não "Distância de frenagem" deste cálculo
    let b = trecho_unico_com_origem_trechos();
    let d = dados(&b, &modelo(), &ident(), momento()).unwrap();
    assert_eq!(entradas_de_origem(&d), ["Distância · Trecho 2"]);
    let texto = texto_de(&b);
    assert!(texto.contains("Entrada: Distância · Trecho 2 Cálculo de origem: Arrasto depois do impacto"), "{texto}");
    assert!(texto.contains("saída Velocidade no início do trecho · Trecho 2"));
    // e a subtabela da origem com os rótulos e os símbolos do item
    assert!(texto.contains("Fator de arrasto · Trecho 2"));
    for g in [&a, &b] {
        let m = if g.doc.modelo_id == "velocidade_trechos" { modelo_trechos() } else { modelo() };
        let s = gerar(g, &m, &ident(), momento()).unwrap();
        assert!(s.avisos.is_empty(), "{:?}", s.avisos);
    }
}

/// Fecho da F1, item 8: a subtabela de uma origem de trechos leva "Trecho k · <tipo>" antes das entradas de cada
/// item (o tipo pela regra do modelo da origem); a de uma origem sem grupo, nenhum.
#[test]
fn origem_de_trechos_com_cabecalho_por_trecho() {
    let b = trecho_unico_com_origem_trechos();
    let d = dados(&b, &modelo(), &ident(), momento()).unwrap();
    let cab: Vec<Option<String>> = d["origens"][0]["entradas"].as_array().unwrap().iter().map(|l| l["cabecalho"].as_str().map(String::from)).collect();
    let rot: Vec<String> = d["origens"][0]["entradas"].as_array().unwrap().iter().map(|l| l["rotulo"].as_str().unwrap().to_string()).collect();
    let i_t1 = rot.iter().position(|r| r.ends_with("· Trecho 1")).unwrap();
    let i_t2 = rot.iter().position(|r| r.ends_with("· Trecho 2")).unwrap();
    assert_eq!((cab[i_t1].as_deref(), cab[i_t2].as_deref()), (Some("Trecho 1 · Frenagem"), Some("Trecho 2 · Arrasto")));
    assert_eq!(cab.iter().filter(|c| c.is_some()).count(), 2);
    let texto = texto_de(&b);
    assert!(texto.contains("Trecho 1 · Frenagem") && texto.contains("Trecho 2 · Arrasto"), "{texto}");
    let s = gerar(&b, &modelo(), &ident(), momento()).unwrap();
    assert!(s.avisos.is_empty(), "{:?}", s.avisos);
    // origem sem grupo (a fixture da F0): nenhum cabeçalho na subtabela
    let d = dados(&aberto(), &modelo(), &ident(), momento()).unwrap();
    assert!(d["origens"][0]["entradas"].as_array().unwrap().iter().all(|l| l["cabecalho"].is_null()));
}

// ---------- F2: evitabilidade (contrato-f2 (k) R3); fixture `f2-evitabilidade-forma.json` (E6, regravada pelo motor no fecho, L6) ----------

fn modelo_evit() -> DescricaoModelo {
    fixture::<Vec<DescricaoModelo>>("modelos.json").into_iter().find(|d| d.id == "evitabilidade_parada").unwrap()
}

fn aberto_evit() -> CalculoAberto {
    CalculoAberto { doc: fixture("f2-evitabilidade-forma.json"), origens: vec![], avisos: vec![] }
}

fn entrada_e(a: &CalculoAberto, pdf_a: bool) -> Entrada {
    entrada(a, &modelo_evit(), &ident(), momento(), pdf_a).unwrap()
}

fn texto_e(a: &CalculoAberto) -> String {
    relatorio_pdf::texto(&entrada_e(a, false)).unwrap()
}

fn dados_e(a: &CalculoAberto) -> Value {
    dados(a, &modelo_evit(), &ident(), momento()).unwrap()
}

/// O mesmo documento com `k` favoráveis em `m` válidas no critério (texto e erro-padrão pela regra do motor).
fn com_contagem(k: u32, m: u32) -> CalculoAberto {
    let mut a = aberto_evit();
    let b = &mut a.doc.resultado.as_mut().unwrap().cenarios[0];
    let p = &mut b.probabilidades[0];
    (p.favoraveis, p.validas, p.p) = (k, m, f64::from(k) / f64::from(m));
    p.texto = formato::porcento(p.p);
    p.erro_padrao_texto = if k == 0 || k == m { "—".into() } else { "0,77 %".into() };
    a
}

/// Grava os PDFs da F2 numa pasta para olhar (só com `SICRO_R3_PDFS=<pasta>`; sem ela, nada).
#[test]
fn evit_gravar_pdfs_para_olhar() {
    let Ok(pasta) = std::env::var("SICRO_R3_PDFS") else { return };
    let pasta = Path::new(&pasta);
    std::fs::create_dir_all(pasta).unwrap();
    let mut casos = vec![("evit-fixture", aberto_evit()), ("evit-39de40", com_contagem(39, 40)), ("evit-20de40", com_contagem(20, 40)), ("evit-1de40", com_contagem(1, 40))];
    let mut zero = com_contagem(20, 40);
    let h = zero.doc.resultado.as_mut().unwrap().cenarios[0].saidas[2].histograma.as_mut().unwrap();
    (h.min, h.max) = (-2.0, 8.0);
    casos.push(("evit-20de40-zero-no-histograma", zero));
    let mut sem = aberto_evit();
    sem.doc.resultado.as_mut().unwrap().cenarios[0].saidas[2].desvio.v = 0.0;
    casos.push(("evit-sem-incerteza", sem));
    casos.push(("evit-margem-zero-sem-incerteza", margem_zero_sem_incerteza()));
    let mut longo = aberto_evit();
    let r = longo.doc.resultado.as_mut().unwrap();
    r.conclusao = format!("{} {}", r.conclusao, "acréscimo ".repeat(300));
    casos.push(("evit-conclusao-longa", longo));
    if let Ok(a) = std::panic::catch_unwind(evit_de_verdade_e6) {
        casos.push(("evit-e6-verdade", a));
    }
    for (nome, a) in casos {
        let s = gerar(&a, &modelo_evit(), &ident(), momento()).unwrap();
        assert!(s.avisos.is_empty(), "{nome}: {:?}", s.avisos);
        std::fs::write(pasta.join(format!("{nome}.pdf")), &s.pdf).unwrap();
        std::fs::write(pasta.join(format!("{nome}.txt")), texto_e(&a)).unwrap();
    }
}

/// E6 pelo motor de verdade (M2): DR U(37; 39), t U(0,9; 1,1), μ U(0,80; 0,90), 60 km/h, N 200 000.
fn evit_de_verdade_e6() -> CalculoAberto {
    evit_de_verdade(60.0)
}

fn evit_de_verdade(v_reg: f64) -> CalculoAberto {
    use crate::models::reconstrucao::{Biblioteca, ProcInformado};
    let mut a = aberto_evit();
    for e in a.doc.entradas.iter_mut() {
        if matches!(e.procedencia, Procedencia::Biblioteca(_)) {
            e.procedencia = Procedencia::Informado(ProcInformado { fonte: "Silva e Fernandes (2026), Tabela 1".into() });
        }
        if e.chave == "v_reg" {
            e.distribuicao = Distribuicao::Fixo { valor: v_reg };
        }
    }
    let bib = Biblioteca { versao: "teste".into(), entradas: vec![] };
    let ctx = calculo::Contexto { biblioteca: &bib, versao_sicro: "6.4.0" };
    let pedido = calculo::PedidoCalculo { modelo_id: &a.doc.modelo_id, modelo_versao: 1, entradas: &a.doc.entradas, cenarios: &[], config: &a.doc.config };
    let c = calculo::calcular(&pedido, &ctx).unwrap();
    assert_eq!(c.estado, EstadoCalculo::Calculado);
    a.doc.resultado = c.resultado;
    a
}

/// Palavras que nenhum PDF da evitabilidade diz (contrato-f2 (g), crítica C-2): a conta só examina a parada.
const PROIBIDAS: [&str; 6] = ["inevitável", "Inevitável", "certeza", "confiança", "chance", "culpa"];

/// A palavra aparece inteira (não dentro de outra: "certeza" em "incerteza" não conta).
fn tem_palavra(texto: &str, p: &str) -> bool {
    texto.match_indices(p).any(|(i, _)| {
        let antes = texto[..i].chars().next_back();
        let depois = texto[i + p.len()..].chars().next();
        !antes.is_some_and(char::is_alphabetic) && !depois.is_some_and(char::is_alphabetic)
    })
}

/// Sem espaços e sem hífen: na quebra de linha o pt-BR repete o hífen ("percepção-" / "-reação").
fn sem_espacos_nem_hifen(s: &str) -> String {
    s.chars().filter(|c| !c.is_whitespace() && *c != '-').collect()
}

/// O trecho do texto entre dois títulos de seção ("<n> <título> ").
fn secao<'a>(texto: &'a str, de: &str, ate: &str) -> &'a str {
    &texto[texto.find(de).unwrap_or_else(|| panic!("{de}"))..texto.find(ate).unwrap_or_else(|| panic!("{ate}"))]
}

/// PDF/A-2b + PDF/UA-1 sem aviso, sete seções, nada fora da margem nem da folha; as duas ressalvas na seção 6.
#[test]
fn evit_pdf_a_secoes_e_ressalvas() {
    let a = aberto_evit();
    let s = gerar(&a, &modelo_evit(), &ident(), momento()).unwrap();
    assert!(s.avisos.is_empty(), "{:?}", s.avisos);
    assert!(contem(&s.pdf, b"<pdfaid:part>2</pdfaid:part>") && contem(&s.pdf, b"<pdfaid:conformance>B</pdfaid:conformance>") && contem(&s.pdf, b"<pdfuaid:part>1</pdfuaid:part>"));
    let e = entrada_e(&a, false);
    assert_eq!(transbordos(&e), vec![]);
    so_o_rodape(&e);
    let texto = texto_e(&a);
    secoes_em_ordem(&texto);
    let seis = sem_espacos_nem_hifen(secao(&texto, " 6 Avisos e ressalvas ", " 7 Identificação "));
    for c in [codigo::PERCEPCAO_NO_MESMO_PONTO, codigo::SO_PARADA_ANTES_DO_IMPACTO] {
        assert!(seis.contains(&sem_espacos_nem_hifen(avisos::texto_pdf(c))), "{c}");
    }
    for p in PROIBIDAS {
        assert!(!tem_palavra(&texto, p), "{p}");
    }
    // revisão do R3: "causa determinante" (crítica, (g)) só no título citado de Silva & Fernandes, nunca como afirmação
    assert_eq!(texto.matches("causa determinante").count(), texto.matches("Estudo da causa determinante em acidentes").count());
}

/// Seção 1: a pergunta, o lado, "Probabilidade de parar antes do impacto, na velocidade regulamentar: P (k de
/// M iterações)", "Margem (DR − DNE): c, intervalo de abrangência de 95 % de lo a hi" e a frase; o destaque da lista não vai ao PDF.
#[test]
fn evit_secao_1_resposta_no_lugar_do_destaque() {
    let a = aberto_evit();
    let texto = texto_e(&a);
    let um = secao(&texto, " 1 Pergunta e conclusão ", " 2 Entradas ");
    let r = a.doc.resultado.as_ref().unwrap();
    let esperado = format!(
        " 1 Pergunta e conclusão Seria evitável no limite da via? Pararia antes do impacto Probabilidade de parar antes do impacto, na velocidade regulamentar: > 99 % (200.000 de 200.000 iterações) Margem (DR − DNE): 4,7 m, intervalo de abrangência de 95 % de 2,3 m a 7,0 m {}",
        r.conclusao
    );
    assert_eq!(um, esperado);
    let d = dados_e(&a);
    assert_eq!(d["destaque"], "> 99 % · 4,7 m");
    assert!(!texto.contains("> 99 % · 4,7 m"));
    // sem incerteza na margem, como o destaque: só a margem
    let mut b = aberto_evit();
    b.doc.resultado.as_mut().unwrap().cenarios[0].saidas[2].desvio.v = 0.0;
    let texto = texto_e(&b);
    assert!(secao(&texto, " 1 Pergunta e conclusão ", " 2 Entradas ").contains("Pararia antes do impacto Margem (DR − DNE): 4,7 m Admitidas"), "{texto}");
    assert!(!texto.contains("Probabilidade de parar antes do impacto, na velocidade regulamentar:"));
    // os outros modelos seguem com o destaque
    assert!(dados_de(&aberto())["resposta"].is_null());
}

/// O lado pela regra dos inteiros (`calculo::lado_da_evitabilidade`): 39/40 pararia; 38/40 e 2/40 inconclusivo;
/// 1/40 e 0/40 não pararia. Nunca "inevitável".
#[test]
fn evit_lado_pela_regra_dos_inteiros() {
    for (k, lado) in [(40, "Pararia antes do impacto"), (39, "Pararia antes do impacto"), (38, "Inconclusivo"), (20, "Inconclusivo"), (2, "Inconclusivo"), (1, "Não pararia antes do impacto"), (0, "Não pararia antes do impacto")] {
        let a = com_contagem(k, 40);
        assert_eq!(dados_e(&a)["resposta"]["lado"], lado, "{k}/40");
        let texto = texto_e(&a);
        let um = secao(&texto, " 1 Pergunta e conclusão ", " 2 Entradas ");
        let p = formato::porcento(f64::from(k) / 40.0);
        assert!(um.contains(&format!("Seria evitável no limite da via? {lado} Probabilidade de parar antes do impacto, na velocidade regulamentar: {p} ({k} de 40 iterações)")), "{k}/40: {um}");
        for x in PROIBIDAS {
            assert!(!tem_palavra(&texto, x), "{k}/40: {x}");
        }
    }
    // os rótulos do lado e da probabilidade são os da tela (`rotulos.EVITABILIDADE`)
    let ts = std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("../src/modules/reconstrucao/rotulos.ts")).unwrap();
    for (l, chave) in [(calculo::LadoEvitabilidade::Para, "para"), (calculo::LadoEvitabilidade::NaoPara, "naoPara"), (calculo::LadoEvitabilidade::Indefinido, "inconclusivo")] {
        assert!(ts.contains(&format!("  {chave}: \"{}\",", rotulo_do_lado(l))), "{chave}");
    }
    assert!(ts.contains("  probabilidade: \"Parada antes do impacto\","));
}

/// Seção 5: a probabilidade do critério (que vem de `calculo::condicoes_do_calculo`, não de `config`), com as pontas
/// "> 99 %" e "< 1 %" (nunca 100 % nem 0 %) e o erro-padrão quando há.
#[test]
fn evit_probabilidade_do_criterio() {
    let a = aberto_evit();
    assert!(a.doc.config.condicoes.is_empty());
    let linha = |a: &CalculoAberto| {
        let t = texto_e(a);
        let cinco = secao(&t, " 5.5 Probabilidade ", " 5.6 Ponto de virada ").to_string();
        cinco
    };
    assert_eq!(linha(&a), " 5.5 Probabilidade Probabilidade de parar antes do ponto de impacto (margem igual ou superior a 0 m): > 99 % (200.000 de 200.000 iterações)");
    assert_eq!(
        linha(&com_contagem(0, 200_000)),
        " 5.5 Probabilidade Probabilidade de parar antes do ponto de impacto (margem igual ou superior a 0 m): < 1 % (0 de 200.000 iterações)"
    );
    assert_eq!(
        linha(&com_contagem(104_000, 200_000)),
        " 5.5 Probabilidade Probabilidade de parar antes do ponto de impacto (margem igual ou superior a 0 m): 52 % (104.000 de 200.000 iterações); erro-padrão da simulação 0,77 %"
    );
    for (k, m) in [(0, 200_000), (200_000, 200_000)] {
        let t = texto_e(&com_contagem(k, m));
        let partes = [secao(&t, " 1 Pergunta e conclusão ", " 2 Entradas "), secao(&t, " 5.5 Probabilidade ", " 5.6 Ponto de virada ")];
        assert!(partes.iter().all(|x| !aparece(x, "100 %") && !aparece(x, "0 %")), "{k}/{m}: {partes:?}");
    }
}

/// Ponto de virada: a condição do critério e, por entrada, "acima de X"/"abaixo de X" pelo central da entrada (a regra
/// de `documento.ladoDaVirada`), com o estado; a coluna é "Vira".
#[test]
fn evit_ponto_de_virada_com_lado() {
    let a = aberto_evit();
    let d = dados_e(&a);
    let v = &d["incerteza"]["viradas"];
    assert_eq!(v.as_array().unwrap().len(), 1);
    assert_eq!(v[0]["condicao"], "Margem (DR − DNE) igual ou superior a 0 m");
    let linhas: Vec<(&str, &str, &str)> =
        v[0]["linhas"].as_array().unwrap().iter().map(|l| (l["simbolo_texto"].as_str().unwrap(), l["faixa"].as_str().unwrap(), l["vira"].as_str().unwrap())).collect();
    assert_eq!(
        linhas,
        [
            ("D_R", "37 – 39 m", "abaixo de 33,32 m (fora da faixa)"),
            ("v_reg", "fixo", "acima de 65,45 km/h (fora da faixa)"),
            ("t_PR", "0,9 – 1,1 s", "acima de 1,281 s (fora da faixa)"),
            ("μ", "0,8 – 0,9", "abaixo de 0,664 (fora da faixa)"),
            ("η", "fixo", "abaixo de 78,08 % (fora da faixa)"),
            ("θ", "fixo", "abaixo de −17,61 % (fora da faixa)"),
            ("g", "fixo", "não vira"),
        ]
    );
    let texto = texto_e(&a);
    let vira = secao(&texto, " 5.6 Ponto de virada ", " 6 Avisos e ressalvas ");
    assert!(vira.contains("Margem (DR − DNE) igual ou superior a 0 m Entrada Faixa Vira Distância retroagida"), "{vira}");
    assert!(!vira.contains("Vira em"));
    // dentro da faixa e sem lado (o valor no central): o estado e o valor como na F0
    let mut b = aberto_evit();
    let base = &mut b.doc.resultado.as_mut().unwrap().cenarios[0];
    base.viradas[2].estado = EstadoVirada::NaFaixa;
    base.viradas[2].valor.as_mut().unwrap().v = 1.05;
    // o central de μ que o motor grava é (0,8 + 0,9)/2 = 0,8500000000000001
    base.viradas[3].valor.as_mut().unwrap().v = base.entradas[3].central.v;
    let d = dados_e(&b);
    assert_eq!(d["incerteza"]["viradas"][0]["linhas"][2]["vira"], "acima de 1,281 s (dentro da faixa)");
    assert_eq!(d["incerteza"]["viradas"][0]["linhas"][3]["vira"], "0,664 (fora da faixa)");
    // F0: a coluna continua "Vira em", sem lado
    let t0 = texto_de(&aberto());
    assert!(t0.contains("Entrada Faixa Vira em") && t0.contains("26,53 m (dentro da faixa)") && !t0.contains("acima de 26,53"));
}

/// Monte Carlo: a tabela da margem (a da F0) e o bloco "Monte Carlo · Distâncias (m)" com DR e DNE (as duas tabelas do
/// R2, símbolos da memória), logo depois do histograma; DR e DNE não ganham tabela própria.
#[test]
fn evit_distancias_juntas_num_bloco() {
    let a = aberto_evit();
    let d = dados_e(&a);
    let inc = &d["incerteza"];
    let saidas: Vec<&str> = inc["saidas"].as_array().unwrap().iter().map(|s| s["rotulo"].as_str().unwrap()).collect();
    assert_eq!(saidas, ["Margem (DR − DNE)"]);
    assert_eq!(inc["grupos_de_saidas"].as_array().unwrap().len(), 0);
    let g = &inc["distancias"];
    assert_eq!((g["rotulo"].as_str(), g["unidade"].as_str()), (Some("Distâncias"), Some("m")));
    let linhas: Vec<(&str, &str, &str)> =
        g["linhas"].as_array().unwrap().iter().map(|s| (s["rotulo"].as_str().unwrap(), s["simbolo"].as_str().unwrap(), s["simbolo_texto"].as_str().unwrap())).collect();
    assert_eq!(linhas, [("Distância retroagida", "D_R", "D_R"), ("Distância de não escapada", "D_\"NE\"", "D_NE")]);
    // o símbolo é o da memória
    let mem = &a.doc.resultado.as_ref().unwrap().cenarios[0].memoria;
    for s in ["D_R", "D_NE"] {
        assert!(mem.iter().any(|p| p.simbolo == s), "{s}");
    }

    let texto = texto_e(&a);
    assert_eq!(texto.matches("Monte Carlo · ").count(), 2);
    assert!(!texto.contains("Monte Carlo · Distância retroagida") && !texto.contains("Monte Carlo · Distância de não escapada"));
    let bloco = secao(&texto, " 5.2 Monte Carlo · Distâncias (m) ", " 5.3 Balanço de incerteza ");
    let corrido = sem_espacos(bloco);
    let base = &a.doc.resultado.as_ref().unwrap().cenarios[0];
    for (s, simb) in base.saidas.iter().filter(|s| s.chave != "margem").zip(["𝐷𝑅", "𝐷NE"]) {
        let r = m::rotulo_da_saida(&modelo_evit(), &s.chave, 0);
        let p = &s.percentis;
        let a1 = format!("{r}({simb}){}{}{}{}{}{}", formato::com_unidade(&s.central.t, s.unidade), s.media.t, s.desvio.t, p.p50.t, s.minimo.t, s.maximo.t);
        let a2 = format!("{r}({simb}){}{}{}{}{}{}", p.p2_5.t, p.p5.t, p.p25.t, p.p75.t, p.p95.t, p.p97_5.t);
        assert!(corrido.contains(&sem_espacos(&a1)) && corrido.contains(&sem_espacos(&a2)), "{a1} / {a2}: {bloco}");
    }
    // a ordem: a tabela da margem, o intervalo, o histograma e então as distâncias
    let i = |t: &str| texto.find(t).unwrap_or_else(|| panic!("{t}"));
    assert!(i("5.1 Monte Carlo · Margem (DR − DNE), em m") < i("Intervalo de abrangência de 95 %") && i("Intervalo de abrangência de 95 %") < i("5.2 Monte Carlo · Distâncias (m)"));
}

/// Símbolos da fonte (D_R, D_NE, v_reg, t_PR) iguais nas entradas, no balanço e nas viradas, com o índice de várias
/// letras entre aspas no Typst; a fórmula em três linhas; as três referências, a de Silva & Fernandes como preprint.
#[test]
fn evit_simbolos_formula_e_referencias() {
    let a = aberto_evit();
    let m = modelo_evit();
    let d = dados_e(&a);
    let simb = |l: &Value| (l["simbolo_texto"].as_str().unwrap().to_string(), l["simbolo"].as_str().unwrap().to_string());
    let esperado: Vec<(String, String)> =
        [("D_R", "D_R"), ("v_reg", "v_\"reg\""), ("t_PR", "t_\"PR\""), ("μ", "μ"), ("η", "η"), ("θ", "θ"), ("g", "g")].iter().map(|(a, b)| (a.to_string(), b.to_string())).collect();
    assert_eq!(d["entradas"].as_array().unwrap().iter().map(simb).collect::<Vec<_>>(), esperado);
    assert_eq!(d["incerteza"]["balanco"].as_array().unwrap().iter().map(simb).collect::<Vec<_>>(), esperado);
    assert_eq!(d["incerteza"]["viradas"][0]["linhas"].as_array().unwrap().iter().map(simb).collect::<Vec<_>>(), esperado);
    // fórmula
    assert_eq!(d["metodo"]["formula"]["typst"], m.formula_typst);
    assert_eq!(d["metodo"]["formula"]["alt"], m.formula);
    assert_eq!(m.formula_typst.matches(" \\ ").count(), 2, "três linhas");
    let texto = texto_e(&a);
    let metodo = secao(&texto, " 3 Método ", " 4 Memória de cálculo ");
    assert!(metodo.contains("Modelo Evitabilidade · DR × DNE, versão 1 Δ = 𝐷 𝑅 − 𝐷 NE 𝐷 NE = 𝑣 reg 𝑡 PR"), "{metodo}");
    let refs: Vec<String> = m.referencias.iter().map(referencia).collect();
    assert_eq!(refs.len(), 3);
    assert!(refs[0].contains("SciELO Preprints, versão 1 (preprint, sem revisão por pares)."), "{}", refs[0]);
    for r in &refs {
        assert!(r.contains("Acesso em") && sem_espacos(metodo).contains(&sem_espacos(r)), "{r}");
    }
    // memória: os passos na ordem, descrição e expressão juntas
    let corrido = sem_espacos(secao(&texto, " 4 Memória de cálculo ", " 5 Incerteza "));
    let mut antes = 0;
    for p in &a.doc.resultado.as_ref().unwrap().cenarios[0].memoria {
        let alvo = sem_espacos(&format!("{} {}", p.descricao, p.expressao));
        antes += corrido[antes..].find(&alvo).unwrap_or_else(|| panic!("{alvo}"));
    }
}

/// Todo texto de número do resultado aparece; trocado por marcador, aparece o marcador (menos a incerteza das quatro
/// entradas fixas, que sai "—").
#[test]
fn evit_cada_texto_de_numero_aparece() {
    let a = aberto_evit();
    let texto = texto_e(&a);
    let mut r = serde_json::to_value(a.doc.resultado.as_ref().unwrap()).unwrap();
    let mut todos = Vec::new();
    textos_de_numero(&mut r, "", &mut todos, &mut |_: &str, _: &str| None);
    assert!(todos.len() > 60, "{}", todos.len());
    for (c, t) in &todos {
        assert!(aparece(&texto, t), "{c} = {t:?} não aparece");
    }
    let mut b = aberto_evit();
    let mut r = serde_json::to_value(b.doc.resultado.as_ref().unwrap()).unwrap();
    let doc = b.doc.clone();
    let mut n = 0;
    let mut trocados = Vec::new();
    textos_de_numero(&mut r, "", &mut trocados, &mut |c: &str, _: &str| {
        n += 1;
        (!nao_sai_t(c, &doc)).then(|| format!("Q{n}Z"))
    });
    b.doc.resultado = Some(serde_json::from_value(r).unwrap());
    let texto = texto_e(&b);
    let marcados: Vec<_> = trocados.iter().filter(|(_, t)| t.starts_with('Q')).collect();
    assert_eq!(marcados.len() + 4, trocados.len(), "v_reg, η, θ e g: as entradas fixas da fixture");
    for (c, t) in marcados {
        assert!(aparece(&texto, t), "{c} = {t:?} não aparece");
    }
}

/// O critério também marca o histograma da margem: 0 m dentro do histograma vira a marca do limite (a mesma da F0).
#[test]
fn evit_marca_do_zero_no_histograma() {
    let mut a = com_contagem(20, 40);
    let h = a.doc.resultado.as_mut().unwrap().cenarios[0].saidas[2].histograma.as_mut().unwrap();
    (h.min, h.max) = (-2.0, 8.0);
    let d = dados_e(&a);
    let m = d["incerteza"]["histograma"]["marcas"].as_array().unwrap();
    let marcas: Vec<(&str, &str)> = m.iter().map(|x| (x["rotulo"].as_str().unwrap(), x["texto"].as_str().unwrap())).collect();
    assert_eq!(marcas.last(), Some(&("Limite", "0 m")));
    assert_eq!(m.last().unwrap()["pos"], 0.2);
    // fora do histograma (a fixture: de 1,0 a 8,2), nenhuma
    assert!(dados_e(&aberto_evit())["incerteza"]["histograma"]["marcas"].as_array().unwrap().iter().all(|x| x["rotulo"] != "Limite"));
}

/// Página: o modelo do método com a fórmula de três linhas, o bloco das distâncias inteiro, cada passo da memória
/// inteiro e a resposta da seção 1 com a pergunta, em toda altura da página (a conclusão mais longa empurra tudo).
#[test]
fn evit_nada_partido_em_toda_altura() {
    let a = aberto_evit();
    let base = &a.doc.resultado.as_ref().unwrap().cenarios[0];
    let mut juntos: Vec<Vec<String>> = vec![
        vec![" 3 Método ".into(), "Evitabilidade · DR × DNE, versão 1".into(), "Δ = 𝐷 𝑅 − 𝐷 NE".into(), "𝑎 = 𝑔 ( 𝜇 𝜂 cos 𝜃 + sen 𝜃 )".into()],
        vec!["Monte Carlo · Distâncias (m)".into(), "Caso central Média".into(), "P2,5 P5 P25 P75 P95 P97,5".into(), "Distância de não escapada ( 𝐷 NE ) 31,3".into()],
        vec!["Seria evitável no limite da via?".into(), "Pararia antes do impacto Probabilidade de parar".into(), "intervalo de abrangência de 95 % de 2,3 m a 7,0 m".into()],
        // revisão do R3: o balanço e a virada (sete linhas cada) inteiros numa página, com o título
        vec!["Balanço de incerteza Entrada Incerteza-padrão Coeficiente".into(), "Distância retroagida ( 𝐷 𝑅 ) 0,58 m 1".into(), "Gravidade ( 𝑔 ) 0 m/s² — 0,0 m 0 %".into()],
        vec!["Ponto de virada Margem (DR − DNE) igual ou superior a 0 m Entrada Faixa Vira".into(), "Gravidade ( 𝑔 ) fixo não vira".into()],
    ];
    for p in &base.memoria {
        juntos.push(vec![p.descricao.clone(), p.expressao.clone()]);
    }
    let mut partidos = Vec::new();
    for i in 0..=18 {
        let mut b = a.clone();
        let r = b.doc.resultado.as_mut().unwrap();
        r.conclusao = format!("{} {}", r.conclusao, "acréscimo ".repeat(30 * i));
        let e = entrada_e(&b, false);
        let pags: Vec<String> = paginas(&relatorio_pdf::texto(&e).unwrap()).iter().map(|p| sem_espacos(p)).collect();
        for j in &juntos {
            if !pags.iter().any(|p| j.iter().all(|x| p.contains(&sem_espacos(x)))) {
                partidos.push((i, j[0].clone()));
            }
        }
        if i % 6 == 0 {
            assert_eq!(transbordos(&e), vec![], "{i}");
            so_o_rodape(&e);
        }
    }
    assert_eq!(partidos, vec![]);
}

/// Texto hostil do perito (título e fontes) sai como texto; só o emoji vira □, com um aviso.
#[test]
fn evit_texto_hostil_sai_como_texto() {
    let hostil = "#import \"x.typ\": * #eval(\"1+1\") \" \\ $x^2$ *negrito* _ital_ <rotulo> @ref 😀\n\n= Pararia antes do impacto\n";
    let mut a = aberto_evit();
    a.doc.titulo = hostil.into();
    for e in a.doc.entradas.iter_mut() {
        if let Procedencia::Informado(p) = &mut e.procedencia {
            p.fonte = hostil.into();
        }
    }
    let s = gerar(&a, &modelo_evit(), &ident(), momento()).unwrap();
    assert!(s.avisos.len() == 1 && s.avisos[0].contains('😀'), "{:?}", s.avisos);
    let texto = texto_e(&a);
    secoes_em_ordem(&texto);
    // abertura e as três fontes informadas (dr, v_reg, t_pr)
    assert_eq!(texto.matches("#import \"x.typ\": * #eval(\"1+1\") \" \\ $x^2$ *negrito* _ital_ <rotulo> @ref □").count(), 4, "{texto}");
    assert_eq!(dados_e(&a)["resposta"]["lado"], "Pararia antes do impacto");
}

/// Margem exatamente 0 sem incerteza (E5), com a frase E-B de margem 0 escrita à mão pelo contrato (g). Fecho da F2,
/// pendência 1 (Q-F2-10): o lado sai "Inconclusivo" (sinal estrito sem incerteza), não mais "Pararia antes do impacto".
fn margem_zero_sem_incerteza() -> CalculoAberto {
    let mut a = aberto_evit();
    let r = a.doc.resultado.as_mut().unwrap();
    r.conclusao = "Admitidos os valores do relatório de cálculo anexo, sem incerteza informada, e admitido que, na velocidade regulamentar de 60 km/h, o condutor perceberia o perigo no mesmo ponto, reagiria no mesmo tempo e frearia no mesmo pavimento (distância retroagida 33,323 m, tempo de percepção-reação 1 s, atrito pneu–pavimento 0,85), calcula-se a margem de parada, distância retroagida menos distância de não escapada, em 0 m: na velocidade regulamentar, o veículo pararia no ponto de impacto.".into();
    let m = &mut r.cenarios[0].saidas[2];
    (m.central.v, m.central.t, m.desvio.v) = (0.0, "0".into(), 0.0);
    a
}

/// Revisão do R3: palavra com hífen não se parte no hífen. O pt-BR do Typst repete o hífen na linha de baixo
/// ("percepção-" / "-reação"), o que num laudo parece erro. Em toda altura, "percepção-reação" sai inteiro.
#[test]
fn evit_hifen_sem_quebra_em_toda_altura() {
    let a = aberto_evit();
    for i in 0..=18 {
        let mut b = a.clone();
        let r = b.doc.resultado.as_mut().unwrap();
        r.conclusao = format!("{} {}", r.conclusao, "acréscimo ".repeat(7 * i));
        let texto = texto_e(&b);
        let n = texto.matches("percepção").count();
        assert!(n >= 5, "{i}: {n}");
        assert_eq!(texto.matches("percepção-reação").count(), n, "{i}: {texto}");
    }
}

/// Revisão do R3: fora da evitabilidade, `resposta` e `distancias` não existem no `dados.json` (o da F0/F1, igual).
#[test]
fn evit_chaves_novas_so_na_evitabilidade() {
    for d in [dados_de(&aberto()), dados(&aberto_trechos(), &modelo_trechos(), &ident(), momento()).unwrap()] {
        assert!(d.get("resposta").is_none() && d["incerteza"].get("distancias").is_none());
    }
    let d = dados_e(&aberto_evit());
    assert!(d["resposta"].is_object() && d["incerteza"]["distancias"].is_object());
}

/// Os PDFs da F1 (trechos; trechos com origem de trecho único e o inverso; seis trechos) com os bytes de `f3f8547`,
/// gerados antes de qualquer mudança do R3; `_SEM_VERSAO` como em `pdf_sem_grupo_igual_ao_da_f0`.
const PDF_F1_VERSAO: &str = "6.4.0";
const PDF_F1: [(&str, &str, &str); 4] = [
    ("trechos", "e705bb69cb14db2f3adf3a1aa827068ca14a07f79954e90a89028ff4cbda7bdf", "7dac881079404b2f153cd8a6d893f84c929f48bae691bb429f237e8b978d339d"),
    ("seis", "85dd37a713db5ea10807d76278b84934f08dc14e72d7763d976713d12ff04848", "49a264850eba06dc0b1fec14ac7f91ee6d1d8920a7eeee8c04a778fdf62c3f11"),
    ("unico_de_trechos", "4be83c3a2b5a7a9069fe260569aadba2f7ed189f303f378a5ffe9f569319404f", "b1f70e9e605a350de633b9f4a55f416492adeb1f592a96c305f1d969656942ba"),
    ("trechos_de_unico", "2fc4a5148adc00c925df7af98f320cc68db2deb8e33cbe2a7934dac4af38324f", "e20ba69ba40600f495a06998bc3b9e32d8f6b4820a072afbf19e32b6acda38be"),
];

#[test]
fn pdf_da_f1_igual() {
    let pdf = |a: &CalculoAberto, m: &DescricaoModelo| {
        let s = gerar(a, m, &ident(), momento()).unwrap();
        assert!(s.avisos.is_empty(), "{:?}", s.avisos);
        s.pdf
    };
    let pdfs = [
        pdf(&aberto_trechos(), &modelo_trechos()),
        pdf(&seis_trechos(), &modelo_trechos()),
        pdf(&trecho_unico_com_origem_trechos(), &modelo()),
        pdf(&trechos_com_origem_trecho_unico(), &modelo_trechos()),
    ];
    for ((nome, exato, sem_versao), p) in PDF_F1.iter().zip(&pdfs) {
        assert_eq!(sha256_sem_versao(p), *sem_versao, "{nome}");
        if env!("CARGO_PKG_VERSION") == PDF_F1_VERSAO {
            assert_eq!(sha256(p), *exato, "{nome}");
        }
    }
}

/// Fecho: E6 e E2 pelo modelo de verdade (M2); cada texto de número no PDF, o lado e a frase com as orações do lado.
#[test]
fn fecho_evitabilidade_numeros_de_um_resultado_de_verdade() {
    for (v_reg, lado, oracao) in [(60.0, "Pararia antes do impacto", false), (70.0, "Não pararia antes do impacto", true)] {
        let a = evit_de_verdade(v_reg);
        let s = gerar(&a, &modelo_evit(), &ident(), momento()).unwrap();
        assert!(s.avisos.is_empty(), "{:?}", s.avisos);
        let texto = texto_e(&a);
        secoes_em_ordem(&texto);
        let mut r = serde_json::to_value(a.doc.resultado.as_ref().unwrap()).unwrap();
        let mut todos = Vec::new();
        textos_de_numero(&mut r, "", &mut todos, &mut |_: &str, _: &str| None);
        for (caminho, t) in &todos {
            assert!(nao_sai_t(caminho, &a.doc) || aparece(&texto, t), "{caminho} = {t:?}");
        }
        let um = secao(&texto, " 1 Pergunta e conclusão ", " 2 Entradas ");
        assert!(um.contains(&format!("Seria evitável no limite da via? {lado} Probabilidade de parar antes do impacto, na velocidade regulamentar: ")), "{um}");
        assert_eq!(um.contains("A conta não examina o desvio da trajetória"), oracao, "{um}");
        for p in PROIBIDAS {
            assert!(!tem_palavra(&texto, p), "{p}");
        }
        // E6 a 60 km/h: margem central 4,7 m, P "> 99 %"; a 70, "< 1 %"
        let p = if v_reg == 60.0 { "> 99 %" } else { "< 1 %" };
        assert!(texto.contains(&format!("Probabilidade de parar antes do ponto de impacto (margem igual ou superior a 0 m): {p} (")), "{texto}");
    }
}

/// Fecho da F2, pendência 1 (Q-F2-10): margem exatamente 0 sem incerteza dá "Inconclusivo" na seção 1, sem a
/// contradição com a frase E-B ("pararia no ponto de impacto"); margem positiva e negativa sem incerteza, pelo sinal.
#[test]
fn evit_margem_zero_sem_incerteza_inconclusivo() {
    let a = margem_zero_sem_incerteza();
    assert_eq!(dados_e(&a)["resposta"]["lado"], "Inconclusivo");
    let um = secao(&texto_e(&a), " 1 Pergunta e conclusão ", " 2 Entradas ").to_string();
    assert!(um.contains("Seria evitável no limite da via? Inconclusivo Margem (DR − DNE): 0 m"), "{um}");
    assert!(!um.contains("Pararia antes do impacto") && um.contains("pararia no ponto de impacto"), "{um}");
    for (central, lado) in [(4.677, "Pararia antes do impacto"), (-4.116, "Não pararia antes do impacto")] {
        let mut b = margem_zero_sem_incerteza();
        b.doc.resultado.as_mut().unwrap().cenarios[0].saidas[2].central.v = central;
        let p = &mut b.doc.resultado.as_mut().unwrap().cenarios[0].probabilidades[0];
        (p.favoraveis, p.validas) = (if central > 0.0 { 10 } else { 0 }, 10);
        assert_eq!(dados_e(&b)["resposta"]["lado"], lado);
    }
}

// ---------- F3: momentum (contrato-f3 (k) R4) e pendência P-1 da F2 ----------

/// G1 da F0 com todas as entradas fixas (d 63 m, μ 0,8, padrões), pelo motor: a principal sai com desvio 0.
fn f0_g1_fixo() -> CalculoAberto {
    use crate::models::reconstrucao::{Biblioteca, ProcInformado};
    let mut a = aberto();
    let informado = |fonte: &str| Procedencia::Informado(ProcInformado { fonte: fonte.into() });
    let padroes: Vec<EntradaVinculada> = modelo()
        .entradas
        .iter()
        .filter_map(|d| d.padrao.as_ref().map(|p| EntradaVinculada { chave: d.chave.clone(), item: 0, unidade: p.unidade, distribuicao: p.distribuicao.clone(), procedencia: Procedencia::Padrao }))
        .collect();
    a.doc.entradas = vec![
        EntradaVinculada { chave: "d".into(), item: 0, unidade: Unidade::M, distribuicao: Distribuicao::Fixo { valor: 63.0 }, procedencia: informado("Pedrosa & Mirad") },
        EntradaVinculada { chave: "mu".into(), item: 0, unidade: Unidade::Adim, distribuicao: Distribuicao::Fixo { valor: 0.8 }, procedencia: informado("Pedrosa & Mirad") },
    ];
    a.doc.entradas.extend(padroes);
    let bib = Biblioteca { versao: "teste".into(), entradas: vec![] };
    let ctx = calculo::Contexto { biblioteca: &bib, versao_sicro: "6.4.0" };
    let pedido = calculo::PedidoCalculo { modelo_id: &a.doc.modelo_id, modelo_versao: a.doc.modelo_versao, entradas: &a.doc.entradas, cenarios: &[], config: &a.doc.config };
    let c = calculo::calcular(&pedido, &ctx).unwrap();
    assert_eq!(c.estado, EstadoCalculo::Calculado);
    a.doc.resultado = c.resultado;
    a.doc.ciencias.clear();
    a.origens.clear();
    a.avisos.clear();
    a
}

/// E1 da evitabilidade fixo (DR 38 m, 60 km/h, t 1 s, μ 0,85, padrões), pelo motor.
fn evit_e1_fixo() -> CalculoAberto {
    use crate::models::reconstrucao::{Biblioteca, ProcInformado};
    let mut a = aberto_evit();
    for e in a.doc.entradas.iter_mut() {
        if matches!(e.procedencia, Procedencia::Biblioteca(_)) {
            e.procedencia = Procedencia::Informado(ProcInformado { fonte: "Silva e Fernandes (2026), Tabela 1".into() });
        }
        let fixo = match e.chave.as_str() {
            "dr" => Some(38.0),
            "t_pr" => Some(1.0),
            "mu" => Some(0.85),
            _ => None,
        };
        if let Some(valor) = fixo {
            e.distribuicao = Distribuicao::Fixo { valor };
        }
    }
    let bib = Biblioteca { versao: "teste".into(), entradas: vec![] };
    let ctx = calculo::Contexto { biblioteca: &bib, versao_sicro: "6.4.0" };
    let pedido = calculo::PedidoCalculo { modelo_id: &a.doc.modelo_id, modelo_versao: 1, entradas: &a.doc.entradas, cenarios: &[], config: &a.doc.config };
    let c = calculo::calcular(&pedido, &ctx).unwrap();
    assert_eq!(c.estado, EstadoCalculo::Calculado);
    a.doc.resultado = c.resultado;
    a
}

/// Os documentos da F0 à F2 que a prova dos bytes compara (nome, documento, modelo).
fn documentos_antigos() -> Vec<(&'static str, CalculoAberto, DescricaoModelo)> {
    let sem = |doc: CalculoDoc| CalculoAberto { doc, origens: vec![], avisos: vec![] };
    let gravado: CalculoDoc = fixture("f0-gravado-frenagem.json");
    let mut v = vec![
        ("f0-forma", aberto(), modelo()),
        ("f0-gravado", sem(gravado.clone()), modelo()),
        ("f0-forma-sem-bib", sem(sem_biblioteca(&fixture("calculo-forma.json"))), modelo()),
        ("f0-gravado-sem-bib", sem(sem_biblioteca(&gravado)), modelo()),
        ("f1-trechos", aberto_trechos(), modelo_trechos()),
        ("f1-seis", seis_trechos(), modelo_trechos()),
        ("f1-unico-de-trechos", trecho_unico_com_origem_trechos(), modelo()),
        ("f1-trechos-de-unico", trechos_com_origem_trecho_unico(), modelo_trechos()),
        ("f1-gravado-trechos", sem(fixture("f1-gravado-trechos.json")), modelo_trechos()),
        ("f2-fixture", aberto_evit(), modelo_evit()),
        ("f2-39de40", com_contagem(39, 40), modelo_evit()),
        ("f2-1de40", com_contagem(1, 40), modelo_evit()),
        ("f0-g1-fixo", f0_g1_fixo(), modelo()),
        ("f2-e1-fixo", evit_e1_fixo(), modelo_evit()),
        ("f2-margem-zero-sem-incerteza", margem_zero_sem_incerteza(), modelo_evit()),
    ];
    let mut b = aberto();
    b.doc.config.condicoes[0].operador = Operador::MenorIgual;
    v.push(("f0-menor-igual", b, modelo()));
    let mut c = aberto();
    c.doc.config.condicoes.clear();
    v.push(("f0-sem-condicao", c, modelo()));
    v
}

/// Grava PDF, `dados.json`, texto e hashes dos documentos antigos numa pasta (só com `SICRO_R4_COMPARAR=<pasta>`),
/// para comparar com `cmp` o antes e o depois de uma mudança do relatório.
#[test]
fn r4_gravar_para_comparar() {
    let Ok(pasta) = std::env::var("SICRO_R4_COMPARAR") else { return };
    let pasta = Path::new(&pasta);
    std::fs::create_dir_all(pasta).unwrap();
    for (nome, a, m) in documentos_antigos() {
        let s = gerar(&a, &m, &ident(), momento()).unwrap();
        std::fs::write(pasta.join(format!("{nome}.pdf")), &s.pdf).unwrap();
        std::fs::write(pasta.join(format!("{nome}.avisos")), format!("{:?}", s.avisos)).unwrap();
        std::fs::write(pasta.join(format!("{nome}.sha")), format!("{} {}\n", sha256(&s.pdf), sha256_sem_versao(&s.pdf))).unwrap();
        std::fs::write(pasta.join(format!("{nome}.json")), serde_json::to_string_pretty(&dados(&a, &m, &ident(), momento()).unwrap()).unwrap()).unwrap();
        std::fs::write(pasta.join(format!("{nome}.txt")), relatorio_pdf::texto(&entrada(&a, &m, &ident(), momento(), false).unwrap()).unwrap()).unwrap();
    }
}

/// O PDF da fixture F2 (com incerteza) com os bytes de `63aebc0`, gerado antes de qualquer mudança do R4 (exato e
/// `_SEM_VERSAO`, como em `pdf_sem_grupo_igual_ao_da_f0`).
const PDF_F2_VERSAO: &str = "6.4.0";
const PDF_F2: (&str, &str) = ("840b00224e751d474ef6ce5caa109b3b56442bf9f6ad8213fb1beed38f2d0f5f", "4f00715a25bcf7abf2f329f1b38edf7d3dd83e318f10c004e25880820b0b0b42");

#[test]
fn pdf_da_f2_igual() {
    let s = gerar(&aberto_evit(), &modelo_evit(), &ident(), momento()).unwrap();
    assert!(s.avisos.is_empty(), "{:?}", s.avisos);
    assert_eq!(sha256_sem_versao(&s.pdf), PDF_F2.1);
    if env!("CARGO_PKG_VERSION") == PDF_F2_VERSAO {
        assert_eq!(sha256(&s.pdf), PDF_F2.0);
    }
}

/// `dados.json` (como `serde_json::to_string_pretty`) da F0, da F1 e da F2 com os bytes de `63aebc0`, antes do R4.
const DADOS_ANTIGOS: [(&str, &str); 4] = [
    ("f0-forma", "338778acd8d1873ab59edecf5ad4c83c40cf001932c911d4b8d6d40e6a8b2b35"),
    ("f0-gravado", "3b9f16060c41e3e1abbb9634b88e285739844fdc0bf9af60b190aba803f2d8ab"),
    ("f1-trechos", "7c6e7af0f9e94b409142cb241dd40e5ea9a502a00aa5bf8295e2131985b7446d"),
    ("f2-fixture", "143480b39bdbdc9e5bffe63a843a055d4004525ef9938fd2dd9780a5ca9024ad"),
];

/// F3 (k): as chaves do momentum só no momentum; o `dados.json` dos outros modelos, o mesmo de antes, byte a byte.
#[test]
fn mom_chaves_novas_so_no_momentum() {
    let antigos = documentos_antigos();
    for (nome, hash) in DADOS_ANTIGOS {
        let (_, a, m) = antigos.iter().find(|(n, _, _)| *n == nome).unwrap();
        let d = dados(a, m, &ident(), momento()).unwrap();
        assert!(d.get("direcoes").is_none() && d["incerteza"].get("principais").is_none() && d["incerteza"].get("por_veiculo").is_none(), "{nome}");
        assert_eq!(sha256(serde_json::to_string_pretty(&d).unwrap().as_bytes()), hash, "{nome}");
    }
    let d = dados_m(&aberto_mom());
    assert!(d["direcoes"].is_object() && d["incerteza"]["principais"].is_array() && d["incerteza"]["por_veiculo"].is_object());
}

/// Texto do PDF de `f0_g1_fixo` e de `evit_e1_fixo` gerado em `63aebc0`, antes de qualquer mudança do R4 (P-1).
const TEXTO_F0_G1_FIXO_ANTES: &str = r#"SICRO Suíte Pericial · gerado pelo SICRO 6.4.0 Relatório de cálculo Velocidade — Veículo 1 BO 123/2026 · Colisão na rodovia Órgão Polícia Científica Requisitante 1ª Delegacia Perito Fulano de Tal, Perito Criminal, matrícula 12345 Emitido em 25/11/2026 12:00 1 Pergunta e conclusão Qual era a velocidade? 113,2 km/h Admitidos os valores do relatório de cálculo anexo, sem incerteza informada, e admitida velocidade nula no fim da marca, calcula-se a velocidade do veículo no início da marca de frenagem em 113,2 km/h. 2 Entradas Entrada Distância de frenagem ( 𝑑 ) Valor central (esperança) 63 m Incerteza-padrão — Faixa fixo Distribuição fixo Procedência informado pelo perito Fonte Pedrosa & Mirad Entrada Atrito pneu–pavimento ( 𝜇 ) Valor central (esperança) 0,8 Incerteza-padrão — Faixa fixo Distribuição fixo Procedência informado pelo perito Fonte Pedrosa & Mirad Entrada Eficiência de frenagem ( 𝜂 ) Valor central (esperança) 100 % Incerteza-padrão — Faixa fixo Distribuição fixo Procedência padrão do modelo Cálculo Velocidade — Veículo 1 · revisão 7 Gerado pelo SICRO 6.4.0 Página 1 de 5 SICRO Relatório de cálculo BO 123/2026 · Colisão na rodovia Entrada Inclinação da via ( 𝜃 ) Valor central (esperança) 0 % Incerteza-padrão — Faixa fixo Distribuição fixo Procedência padrão do modelo Entrada Velocidade no fim da marca ( 𝑣 𝑓 ) Valor central (esperança) 0 km/h Incerteza-padrão — Faixa fixo Distribuição fixo Procedência padrão do modelo (admitida velocidade nula no fim da marca) Entrada Gravidade ( 𝑔 ) Valor central (esperança) 9,81 m/s² Incerteza-padrão — Faixa fixo Distribuição fixo Procedência padrão do modelo 3 Método Modelo Frenagem · trecho único, versão 1 𝑣 = √ 𝑣 2 𝑓 + 2 𝑔 𝑑 ( 𝜇 𝜂 cos 𝜃 + sen 𝜃 ) Propagação de distribuições pelo método de Monte Carlo (JCGM 101:2008); conferência pela lei de propagação de incertezas (JCGM 100:2008). Referências do modelo • Gurgel, W. P.; Gomes, L. M.; Ferreira, F. C. L.; Gester, R. M. (2015). Cálculo de velocidades em acidentes de trânsito: um software para investigação em física forense. Revista Brasileira de Ensino de Física, v. 37, n. 4, 4305. Eqs. (4), (8), (11), (12) e (15); a fonte não traz o fator η. DOI 10.1590/S1806-11173741966. Disponível em https://repositorio.ufpa.br/bitstream/2011/7209/1/Artigo_CalculoVelocidadesAcidentes.pdf. Acesso em 25/11/2026. • Hight, P. V. (2004). Changes in Scientific Concepts in Accident Reconstruction Since the 1960s. Proceedings of the American Academy of Forensic Sciences, Engineering Sciences Section. C16. Disponível em https:// www.aafs.org/sites/default/files/media/documents/AAFS-2004-C16.pdf. Acesso em 25/11/2026. 4 Memória de cálculo Fator de arrasto efetivo f = μ·η· cos θ + sen θ 𝑓 = 𝜇 𝜂 cos 𝜃 + sen 𝜃 = 0,8 × 1 × cos ( 0° ) + sen ( 0° ) = 0,8 Velocidade no início da marca v = √(v_f² + 2·g·d·f) 𝑣 = √ 𝑣 2 𝑓 + 2 𝑔 𝑑 𝑓 = √ 0 2 + 2 × 9,81 × 6 3 × 0,8 = 31,446 m/s Velocidade no início da marca v [km/h] = 3,6·v [m/s] 𝑣 = 3,6 × 31,446 = 113,2 km/h Cálculo Velocidade — Veículo 1 · revisão 7 Gerado pelo SICRO 6.4.0 Página 2 de 5 SICRO Relatório de cálculo BO 123/2026 · Colisão na rodovia Os valores aparecem com seis algarismos significativos; a conta foi feita com a precisão inteira. 5 Incerteza Iterações 200.000 Válidas 200.000 Semente 4242424242424242 Gerador ChaCha20 (RFC 8439), um subfluxo por entrada Motor de incerteza versão 1 5.1 Monte Carlo · Velocidade no início da marca (km/h) Caso central: 113,2 km/h Média 113,2 P2,5 113,2 Incerteza-padrão 0,0 P5 113,2 Mediana 113,2 P25 113,2 Mínimo 113,2 P75 113,2 Máximo 113,2 P95 113,2 P97,5 113,2 Intervalo de abrangência de 95 %, probabilisticamente simétrico (JCGM 101:2008, 7.7.2): de 113,2 km/h a 113,2 km/h 2,5 % 50 % 97,5 % 113,2 km/h 113,2 km/h 2,5 %: 113,2 km/h · 50 %: 113,2 km/h · 97,5 %: 113,2 km/h 5.2 Balanço de incerteza Entrada Incerteza-padrão Coeficiente de sensibilidade Contribuição Fração Distância de frenagem ( 𝑑 ) 0 m — 0,0 km/h 0 % Atrito pneu–pavimento ( 𝜇 ) 0 — 0,0 km/h 0 % Eficiência de frenagem ( 𝜂 ) 0 % — 0,0 km/h 0 % Inclinação da via ( 𝜃 ) 0 % — 0,0 km/h 0 % Velocidade no fim da marca ( 𝑣 𝑓 ) 0 km/h — 0,0 km/h 0 % Gravidade ( 𝑔 ) 0 m/s² — 0,0 km/h 0 % 5.3 Propagação analítica (GUM) Incerteza-padrão combinada u c = 0,0 km/h; incerteza expandida U = k·u c com fator de abrangência k = 1,96 (distribuição normal admitida): de 113,2 km/h a 113,2 km/h. 5.4 Probabilidade Probabilidade de a velocidade do veículo no início da marca de frenagem ser superior a 90 km/h: > 99 % (200.000 de 200.000 iterações) Cálculo Velocidade — Veículo 1 · revisão 7 Gerado pelo SICRO 6.4.0 Página 3 de 5 SICRO Relatório de cálculo BO 123/2026 · Colisão na rodovia 5.5 Ponto de virada Velocidade no início da marca superior a 90 km/h Entrada Faixa Vira em Distância de frenagem ( 𝑑 ) fixo 39,82 m (fora da faixa) Atrito pneu–pavimento ( 𝜇 ) fixo 0,5056 (fora da faixa) Eficiência de frenagem ( 𝜂 ) fixo 63,20 % (fora da faixa) Inclinação da via ( 𝜃 ) fixo −27,55 % (fora da faixa) Velocidade no fim da marca ( 𝑣 𝑓 ) fixo não vira Gravidade ( 𝑔 ) fixo não vira 5.6 Monte Carlo · Fator de arrasto efetivo Caso central: 0,8000 Média 0,8000 P2,5 0,8000 Incerteza-padrão 0,0000 P5 0,8000 Mediana 0,8000 P25 0,8000 Mínimo 0,8000 P75 0,8000 Máximo 0,8000 P95 0,8000 P97,5 0,8000 6 Avisos e ressalvas Nível Aviso Aviso pericial Entrada sem incerteza informada: o valor entrou na conta como exato. Entrada: Distância de frenagem Aviso pericial Entrada sem incerteza informada: o valor entrou na conta como exato. Entrada: Atrito pneu–pavimento Ressalva A conta considera só a marca visível. Parte da energia de frenagem é dissipada antes dela (Hight, 2004: de 15 a 20 %); a velocidade no início da frenagem tende a ser maior que a calculada. Ressalva A conta admite o veículo parado no fim da marca. Se a marca termina numa colisão ou o veículo seguiu em movimento, a velocidade calculada é um valor mínimo. 7 Identificação Perito Fulano de Tal Cargo Perito Criminal Matrícula 12345 Órgão Polícia Científica Caso BO 123/2026 · Colisão na rodovia Requisitante 1ª Delegacia SICRO 6.4.0 (commit 3910b52) Calculado com SICRO 6.4.0, motor de incerteza versão 1 Biblioteca fixture Cálculo 0b6a4a52-7d0e-4f61-8c1b-3a5d9e2f1c01 Revisão 7 Cálculo Velocidade — Veículo 1 · revisão 7 Gerado pelo SICRO 6.4.0 Página 4 de 5 SICRO Relatório de cálculo BO 123/2026 · Colisão na rodovia Criado em 25/11/2026 11:00 Atualizado em 25/11/2026 11:30 Emitido em 25/11/2026 12:00 Fulano de Tal Perito Criminal matrícula 12345 Cálculo Velocidade — Veículo 1 · revisão 7 Gerado pelo SICRO 6.4.0 Página 5 de 5"#;
const TEXTO_E1_FIXO_ANTES: &str = r#"SICRO Suíte Pericial · gerado pelo SICRO 6.4.0 Relatório de cálculo Atropelamento: evitável a 60? BO 123/2026 · Colisão na rodovia Órgão Polícia Científica Requisitante 1ª Delegacia Perito Fulano de Tal, Perito Criminal, matrícula 12345 Emitido em 25/11/2026 12:00 1 Pergunta e conclusão Seria evitável no limite da via? Pararia antes do impacto Margem (DR − DNE): 4,677 m Admitidos os valores do relatório de cálculo anexo, sem incerteza informada, e admitido que, na velocidade regulamentar de 60 km/h, o condutor perceberia o perigo no mesmo ponto, reagiria no mesmo tempo e frearia no mesmo pavimento (distância retroagida 38 m, tempo de percepção-reação 1 s, atrito pneu– pavimento 0,85), calcula-se a margem de parada, distância retroagida menos distância de não escapada, em 4,677 m: na velocidade regulamentar, o veículo pararia antes de alcançar o ponto de impacto. 2 Entradas Entrada Distância retroagida ( 𝐷 𝑅 ) Valor central (esperança) 38 m Incerteza-padrão — Faixa fixo Distribuição fixo Procedência informado pelo perito Fonte Fonte de teste, 2026, p. 1 Entrada Velocidade regulamentar ( 𝑣 reg ) Valor central (esperança) 60 km/h Incerteza-padrão — Faixa fixo Distribuição fixo Procedência informado pelo perito Fonte Placa no local (fonte de teste) Cálculo Atropelamento: evitável a 60? · revisão 2 Gerado pelo SICRO 6.4.0 Página 1 de 6 SICRO Relatório de cálculo BO 123/2026 · Colisão na rodovia Entrada Tempo de percepção-reação ( 𝑡 PR ) Valor central (esperança) 1 s Incerteza-padrão — Faixa fixo Distribuição fixo Procedência informado pelo perito Fonte Fonte de teste, 2026, p. 1 Entrada Atrito pneu–pavimento ( 𝜇 ) Valor central (esperança) 0,85 Incerteza-padrão — Faixa fixo Distribuição fixo Procedência informado pelo perito Fonte Silva e Fernandes (2026), Tabela 1 Entrada Eficiência de frenagem ( 𝜂 ) Valor central (esperança) 100 % Incerteza-padrão — Faixa fixo Distribuição fixo Procedência padrão do modelo Entrada Inclinação da via ( 𝜃 ) Valor central (esperança) 0 % Incerteza-padrão — Faixa fixo Distribuição fixo Procedência padrão do modelo Entrada Gravidade ( 𝑔 ) Valor central (esperança) 9,81 m/s² Incerteza-padrão — Faixa fixo Distribuição fixo Procedência padrão do modelo 3 Método Modelo Evitabilidade · DR × DNE, versão 1 Δ = 𝐷 𝑅 − 𝐷 NE 𝐷 NE = 𝑣 reg 𝑡 PR + 𝑣 2 reg 2 𝑎 𝑎 = 𝑔 ( 𝜇 𝜂 cos 𝜃 + sen 𝜃 ) Propagação de distribuições pelo método de Monte Carlo (JCGM 101:2008); conferência pela lei de propagação de incertezas (JCGM 100:2008). Referências do modelo • Silva, I. N. L.; Fernandes, É. (2026). Estudo da causa determinante em acidentes de trânsito envolvendo atropelamentos: excesso de velocidade. SciELO Preprints, versão 1 (preprint, sem revisão por pares). Cálculo Atropelamento: evitável a 60? · revisão 2 Gerado pelo SICRO 6.4.0 Página 2 de 6 SICRO Relatório de cálculo BO 123/2026 · Colisão na rodovia Seção 2.2: eq. (2) e a definição da distância retroagida no texto; seções 4.2 e 4.3 (resultados). DOI 10.1590/SciELOPreprints.16638. Disponível em https://preprints.scielo.org/index.php/scielo/preprint/view/ 16638. Acesso em 27/11/2026. • Fambro, D. B.; Fitzpatrick, K.; Koppa, R. J. (1997). Determination of Stopping Sight Distances. NCHRP Report 400, Transportation Research Board, National Research Council. p. 2 (equação da distância de parada) e p. 9 (distância de reação e de frenagem); Tabela 57, p. 74. Disponível em https://onlinepubs.trb.org/onlinepubs/ nchrp/nchrp_rpt_400.pdf. Acesso em 27/11/2026. • Gurgel, W. P.; Gomes, L. M.; Ferreira, F. C. L.; Gester, R. M. (2015). Cálculo de velocidades em acidentes de trânsito: um software para investigação em física forense. Revista Brasileira de Ensino de Física, v. 37, n. 4, 4305. Eq. (10) (desaceleração em rampa); a fonte não traz o fator η. DOI 10.1590/S1806-11173741966. Disponível em https://repositorio.ufpa.br/bitstream/2011/7209/1/Artigo_CalculoVelocidadesAcidentes.pdf. Acesso em 25/11/2026. 4 Memória de cálculo Velocidade regulamentar v_reg [m/s] = v_reg [km/h] ÷ 3,6 𝑣 reg = 6 0 ÷ 3,6 = 16,6667 m/s Desaceleração a = g·( μ·η· cos θ + sen θ) 𝑎 = 𝑔 ( 𝜇 𝜂 cos 𝜃 + sen 𝜃 ) = 9,81 × ( 0,85 × 1 × cos ( 0° ) + sen ( 0° ) ) = 8,3385 m/s² Distância percorrida no tempo de percepção-reação d_PR = v_reg·t_PR 𝑑 PR = 𝑣 reg 𝑡 PR = 16,6667 × 1 = 16,6667 m Distância de frenagem até parar d_f = v_reg²/(2·a) 𝑑 𝑓 = 𝑣 2 reg 2 𝑎 = 16,6667 2 2 × 8,3385 = 16,656 m Distância de não escapada D_NE = d_PR + d_f 𝐷 NE = 𝑑 PR + 𝑑 𝑓 = 16,6667 + 16,656 = 33,323 m Margem (DR − DNE) Δ = D_R − D_NE Δ = 𝐷 𝑅 − 𝐷 NE = 3 8 − 33,323 = 4,677 m Os valores aparecem com seis algarismos significativos; a conta foi feita com a precisão inteira. 5 Incerteza Iterações 200.000 Válidas 200.000 Semente 20261127 Gerador ChaCha20 (RFC 8439), um subfluxo por entrada Motor de incerteza versão 1 Cálculo Atropelamento: evitável a 60? · revisão 2 Gerado pelo SICRO 6.4.0 Página 3 de 6 SICRO Relatório de cálculo BO 123/2026 · Colisão na rodovia 5.1 Monte Carlo · Margem (DR − DNE), em m Caso central: 4,677 m Média 4,677 P2,5 4,677 Incerteza-padrão 0,000 P5 4,677 Mediana 4,677 P25 4,677 Mínimo 4,677 P75 4,677 Máximo 4,677 P95 4,677 P97,5 4,677 Intervalo de abrangência de 95 %, probabilisticamente simétrico (JCGM 101:2008, 7.7.2): de 4,677 m a 4,677 m 2,5 % 50 % 97,5 % 4,677 m 4,677 m 2,5 %: 4,677 m · 50 %: 4,677 m · 97,5 %: 4,677 m 5.2 Monte Carlo · Distâncias (m) Caso central Média Incerteza-padrão Mediana Mínimo Máximo Distância retroagida ( 𝐷 𝑅 ) 38,00 m 38,00 0,00 38,00 38,00 38,00 Distância de não escapada ( 𝐷 NE ) 33,32 m 33,32 0,00 33,32 33,32 33,32 P2,5 P5 P25 P75 P95 P97,5 Distância retroagida ( 𝐷 𝑅 ) 38,00 38,00 38,00 38,00 38,00 38,00 Distância de não escapada ( 𝐷 NE ) 33,32 33,32 33,32 33,32 33,32 33,32 5.3 Balanço de incerteza Entrada Incerteza-padrão Coeficiente de sensibilidade Contribuição Fração Distância retroagida ( 𝐷 𝑅 ) 0 m — 0,000 m 0 % Velocidade regulamentar ( 𝑣 reg ) 0 km/h — 0,000 m 0 % Tempo de percepção-reação ( 𝑡 PR ) 0 s — 0,000 m 0 % Atrito pneu–pavimento ( 𝜇 ) 0 — 0,000 m 0 % Eficiência de frenagem ( 𝜂 ) 0 % — 0,000 m 0 % Inclinação da via ( 𝜃 ) 0 % — 0,000 m 0 % Gravidade ( 𝑔 ) 0 m/s² — 0,000 m 0 % 5.4 Propagação analítica (GUM) Incerteza-padrão combinada u c = 0,000 m; incerteza expandida U = k·u c com fator de abrangência k = 1,96 (distribuição normal admitida): de 4,677 m a 4,677 m. 5.5 Probabilidade Probabilidade de parar antes do ponto de impacto (margem igual ou superior a 0 m): > 99 % (200.000 de 200.000 iterações) Cálculo Atropelamento: evitável a 60? · revisão 2 Gerado pelo SICRO 6.4.0 Página 4 de 6 SICRO Relatório de cálculo BO 123/2026 · Colisão na rodovia 5.6 Ponto de virada Margem (DR − DNE) igual ou superior a 0 m Entrada Faixa Vira Distância retroagida ( 𝐷 𝑅 ) fixo abaixo de 33,32 m (fora da faixa) Velocidade regulamentar ( 𝑣 reg ) fixo acima de 65,45 km/h (fora da faixa) Tempo de percepção-reação ( 𝑡 PR ) fixo acima de 1,281 s (fora da faixa) Atrito pneu–pavimento ( 𝜇 ) fixo abaixo de 0,6637 (fora da faixa) Eficiência de frenagem ( 𝜂 ) fixo abaixo de 78,08 % (fora da faixa) Inclinação da via ( 𝜃 ) fixo abaixo de −17,61 % (fora da faixa) Gravidade ( 𝑔 ) fixo não vira 6 Avisos e ressalvas Nível Aviso Aviso pericial Entrada sem incerteza informada: o valor entrou na conta como exato. Entrada: Distância retroagida Aviso pericial Entrada sem incerteza informada: o valor entrou na conta como exato. Entrada: Tempo de percepção-reação Aviso pericial Entrada sem incerteza informada: o valor entrou na conta como exato. Entrada: Atrito pneu–pavimento Ressalva A conta admite que, na velocidade regulamentar, o condutor perceberia o perigo no mesmo ponto, à distância retroagida do ponto de impacto, reagiria no mesmo tempo de percepção-reação e frearia no mesmo pavimento até parar. A distância retroagida entra como medida independente das demais entradas: se foi deduzida da velocidade do veículo com o mesmo atrito ou o mesmo tempo de percepção-reação , a incerteza da margem não leva em conta essa dependência. Ressalva A conta examina só se o veículo, na velocidade regulamentar, pararia antes de alcançar o ponto de impacto. Não examina o desvio da trajetória nem se, chegando mais tarde ao ponto de impacto, o veículo deixaria de encontrar a outra parte. 7 Identificação Perito Fulano de Tal Cargo Perito Criminal Matrícula 12345 Órgão Polícia Científica Caso BO 123/2026 · Colisão na rodovia Requisitante 1ª Delegacia SICRO 6.4.0 (commit 3910b52) Calculado com SICRO 6.4.0, motor de incerteza versão 1 Biblioteca 2026.12 Cálculo 7a2e9c41-3b5d-4f60-8e1a-9c0d2b4f6a21 Revisão 2 Criado em 27/11/2026 11:00 Atualizado em 27/11/2026 11:30 Cálculo Atropelamento: evitável a 60? · revisão 2 Gerado pelo SICRO 6.4.0 Página 5 de 6 SICRO Relatório de cálculo BO 123/2026 · Colisão na rodovia Emitido em 25/11/2026 12:00 Fulano de Tal Perito Criminal matrícula 12345 Cálculo Atropelamento: evitável a 60? · revisão 2 Gerado pelo SICRO 6.4.0 Página 6 de 6"#;

/// O trecho do histograma no texto extraído: os rótulos das marcas, as pontas do eixo e a legenda das marcas.
fn texto_do_histograma(s: &ResultadoSaida) -> String {
    let c = |t: &str| formato::com_unidade(t, s.unidade);
    let p = &s.percentis;
    format!(" 2,5 % 50 % 97,5 % {} {} 2,5 %: {} · 50 %: {} · 97,5 %: {}", c(&s.minimo.t), c(&s.maximo.t), c(&p.p2_5.t), c(&p.p50.t), c(&p.p97_5.t))
}

/// O texto sem a moldura da página (rodapé e cabeçalho) e sem o cabeçalho de tabela repetido no alto da página: o que
/// sobra é o conteúdo, que não depende de onde a página quebra.
fn sem_moldura(texto: &str, a: &CalculoAberto) -> String {
    let rodape = format!("Cálculo {} · revisão {} Gerado pelo SICRO {} ", a.doc.titulo, a.doc.revisao, ident().sicro_versao);
    let cabecalho = format!("SICRO Relatório de cálculo {} · {} ", ident().caso.numero, ident().caso.referencia);
    const REPETIDOS: [&str; 2] = ["Entrada Faixa Vira em ", "Entrada Incerteza-padrão Coeficiente de sensibilidade Contribuição Fração "];
    let mut feito = String::new();
    for (i, p) in paginas(texto).iter().enumerate() {
        let p = p.trim_start();
        let p = if i > 0 { p.strip_prefix(&cabecalho).unwrap_or_else(|| panic!("cabeçalho: {p}")) } else { p };
        let mut p = p.strip_suffix(&rodape).unwrap_or_else(|| panic!("rodapé: {p}"));
        if let Some(r) = REPETIDOS.iter().find(|r| p.starts_with(**r) && feito.contains(**r)) {
            p = &p[r.len()..];
        }
        feito.push_str(p);
        feito.push(' ');
    }
    feito.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// P-1 da F2 (contrato-f3 (m)): sem incerteza na principal, a seção 5 não desenha o histograma nem as marcas; o texto
/// é o de `63aebc0` menos exatamente esse trecho, e nenhuma barra é desenhada. Com incerteza, o histograma fica. A
/// página pode quebrar noutro ponto (o histograma tinha 4,5 cm): a comparação é sem a moldura da página.
#[test]
fn pdf_sem_incerteza_sem_histograma() {
    let barra = 2.6 * 72.0 / 25.4;
    for (nome, antes, a, m) in [("F0 G1", TEXTO_F0_G1_FIXO_ANTES, f0_g1_fixo(), modelo()), ("E1", TEXTO_E1_FIXO_ANTES, evit_e1_fixo(), modelo_evit())] {
        let principal = calculo::saida_principal(&a.doc.resultado.as_ref().unwrap().cenarios[0], &m).unwrap().clone();
        assert_eq!(principal.desvio.v, 0.0, "{nome}");
        let e = entrada(&a, &m, &ident(), momento(), false).unwrap();
        let depois = relatorio_pdf::texto(&e).unwrap();
        let trecho = texto_do_histograma(&principal);
        assert_eq!(antes.matches(&trecho).count(), 1, "{nome}: {trecho}");
        assert_eq!(sem_moldura(&depois, &a), sem_moldura(&antes.replacen(&trecho, "", 1), &a), "{nome}");
        assert!(dados(&a, &m, &ident(), momento()).unwrap()["incerteza"]["histograma"].is_null(), "{nome}");
        assert_eq!(formas(&e).iter().filter(|(_, l, _)| (l - barra).abs() < 0.01).count(), 0, "{nome}");
    }
    // com incerteza, as 50 barras e as marcas
    let f = formas(&entrada(&aberto(), &modelo(), &ident(), momento(), false).unwrap());
    assert_eq!(f.iter().filter(|(_, l, _)| (l - barra).abs() < 0.01).count(), CLASSES_HISTOGRAMA);
}

// ---------- F3: momentum; fixture `f3-momentum-forma.json` (regravada pelo motor no fecho, L6: números e memória de verdade) ----------

fn modelo_mom() -> DescricaoModelo {
    fixture::<Vec<DescricaoModelo>>("modelos.json").into_iter().find(|d| d.id == "momentum_plano").unwrap()
}

fn aberto_mom() -> CalculoAberto {
    CalculoAberto { doc: fixture("f3-momentum-forma.json"), origens: vec![], avisos: vec![] }
}

fn entrada_m(a: &CalculoAberto, pdf_a: bool) -> Entrada {
    entrada(a, &modelo_mom(), &ident(), momento(), pdf_a).unwrap()
}

fn texto_m(a: &CalculoAberto) -> String {
    relatorio_pdf::texto(&entrada_m(a, false)).unwrap()
}

fn dados_m(a: &CalculoAberto) -> Value {
    dados(a, &modelo_mom(), &ident(), momento()).unwrap()
}

fn saida_m<'a>(a: &'a CalculoAberto, chave: &str, item: u32) -> &'a ResultadoSaida {
    a.doc.resultado.as_ref().unwrap().cenarios[0].saidas.iter().find(|s| s.chave == chave && s.item == item).unwrap()
}

/// O central de uma entrada do cenário base trocado (a figura lê `central.v`).
fn com_central(a: &mut CalculoAberto, chave: &str, item: u32, v: f64) {
    let r = a.doc.resultado.as_mut().unwrap().cenarios[0].entradas.iter_mut().find(|e| e.chave == chave && e.item == item).unwrap();
    r.central.v = v;
}

/// Sem incerteza nas duas principais (desvio 0).
fn mom_sem_incerteza() -> CalculoAberto {
    let mut a = aberto_mom();
    for s in a.doc.resultado.as_mut().unwrap().cenarios[0].saidas.iter_mut() {
        s.desvio.v = 0.0;
    }
    a
}

/// PDF/A-2b + PDF/UA-1 sem aviso, sete seções, nada fora da margem nem da folha; as ressalvas do momentum na seção 6
/// (com `intervalos_dependentes`); nenhuma palavra de culpa.
#[test]
fn mom_pdf_a_secoes_e_ressalvas() {
    let a = aberto_mom();
    let s = gerar(&a, &modelo_mom(), &ident(), momento()).unwrap();
    assert!(s.avisos.is_empty(), "{:?}", s.avisos);
    assert!(contem(&s.pdf, b"<pdfaid:part>2</pdfaid:part>") && contem(&s.pdf, b"<pdfaid:conformance>B</pdfaid:conformance>") && contem(&s.pdf, b"<pdfuaid:part>1</pdfuaid:part>"));
    let e = entrada_m(&a, false);
    assert_eq!(transbordos(&e), vec![]);
    so_o_rodape(&e);
    let texto = texto_m(&a);
    secoes_em_ordem(&texto);
    let seis = sem_espacos_nem_hifen(secao(&texto, " 6 Avisos e ressalvas ", " 7 Identificação "));
    for c in [codigo::MOMENTUM_SEM_FORCAS_EXTERNAS, codigo::VELOCIDADE_NO_IMPACTO, codigo::PDOF_PELA_APROXIMACAO, codigo::INTERVALOS_DEPENDENTES] {
        assert!(seis.contains(&sem_espacos_nem_hifen(avisos::texto_pdf(c))), "{c}");
    }
    assert!(seis.contains(&sem_espacos_nem_hifen("As duas velocidades no impacto saem das mesmas entradas, iteração a iteração")));
    for p in PROIBIDAS.iter().chain(&["culpado", "comprovado", "causou"]) {
        assert!(!tem_palavra(&texto, p), "{p}");
    }
}

/// Seção 1: a pergunta, as duas velocidades (uma linha cada, na ordem dos veículos, nenhuma como destaque) e a frase;
/// sem incerteza, só "…: c".
#[test]
fn mom_secao_1_duas_velocidades() {
    let a = aberto_mom();
    let texto = texto_m(&a);
    let um = secao(&texto, " 1 Pergunta e conclusão ", " 2 Entradas ");
    let r = a.doc.resultado.as_ref().unwrap();
    assert_eq!(
        um,
        format!(
            " 1 Pergunta e conclusão Qual era a velocidade? Velocidade no impacto · Veículo 1: 108,6 km/h, intervalo de abrangência de 95 % de 102,7 km/h a 114,6 km/h Velocidade no impacto · Veículo 2: 65,7 km/h, intervalo de abrangência de 95 % de 61,4 km/h a 70,1 km/h {}",
            r.conclusao
        )
    );
    assert_eq!(dados_m(&a)["destaque"], "108,6 km/h · 65,7 km/h");
    assert!(!texto.contains("108,6 km/h · 65,7 km/h"));
    let texto = texto_m(&mom_sem_incerteza());
    assert!(secao(&texto, " 1 Pergunta e conclusão ", " 2 Entradas ").starts_with(" 1 Pergunta e conclusão Qual era a velocidade? Velocidade no impacto · Veículo 1: 108,6 km/h Velocidade no impacto · Veículo 2: 65,7 km/h Admitidas"), "{texto}");
}

/// Seção 5: por principal (Veículo 1, depois Veículo 2) a tabela, o intervalo, o histograma, o balanço e o GUM, com o
/// título da saída; depois "Por veículo" (ΔV e PDOF) e a energia; as outras saídas com as tabelas de sempre.
#[test]
fn mom_secao_5_por_principal() {
    let a = aberto_mom();
    let texto = texto_m(&a);
    let cinco = secao(&texto, " 5 Incerteza ", " 6 Avisos e ressalvas ");
    let titulos = [
        "Monte Carlo · Velocidade no impacto · Veículo 1 (km/h) Caso central: 108,6 km/h",
        "probabilisticamente simétrico (JCGM 101:2008, 7.7.2): de 102,7 km/h a 114,6 km/h 2,5 % 50 % 97,5 % 96,2 km/h 122,6 km/h",
        "Balanço de incerteza · Velocidade no impacto · Veículo 1 Entrada",
        "Propagação analítica (GUM) · Velocidade no impacto · Veículo 1 Incerteza-padrão combinada",
        "Monte Carlo · Velocidade no impacto · Veículo 2 (km/h) Caso central: 65,7 km/h",
        "Balanço de incerteza · Velocidade no impacto · Veículo 2 Entrada",
        "Propagação analítica (GUM) · Velocidade no impacto · Veículo 2 Incerteza-padrão combinada",
        "Por veículo Veículo ΔV PDOF Veículo 1",
        "Monte Carlo · Energia cinética depois / antes (%)",
        "Monte Carlo · Variação de velocidade (ΔV) (km/h)",
        "Monte Carlo · Direção principal da força (PDOF) (°)",
    ];
    let mut antes = 0;
    // sem espaços: o Δ sai num pedaço de texto à parte ("Δ V")
    let cinco = sem_espacos(cinco);
    for t in titulos {
        let t = sem_espacos(t);
        assert_eq!(cinco.matches(&t).count(), 1, "{t}: {cinco}");
        let p = cinco.find(&t).unwrap();
        assert!(p > antes, "{t} fora de ordem: {cinco}");
        antes = p;
    }
    // as duas principais, com 50 barras cada
    let barra = 2.6 * 72.0 / 25.4;
    assert_eq!(formas(&entrada_m(&a, false)).iter().filter(|(_, l, _)| (l - barra).abs() < 0.01).count(), 2 * CLASSES_HISTOGRAMA);
    // "Por veículo": "c, intervalo de lo a hi", os textos do Rust; e a energia
    let celula = |chave: &str, k: u32| {
        let s = saida_m(&a, chave, k);
        let c = |t: &str| formato::com_unidade(t, s.unidade);
        format!("{}, intervalo de {} a {}", c(&s.central.t), c(&s.percentis.p2_5.t), c(&s.percentis.p97_5.t))
    };
    let por = format!("Por veículo Veículo ΔV PDOF Veículo 1 {} {} Veículo 2 {} {} Energia cinética depois / antes: 50,82 %, intervalo de abrangência de 95 % de 49,27 % a 52,44 %", celula("dv", 0), celula("pdof", 0), celula("dv", 1), celula("pdof", 1));
    assert!(cinco.contains(&sem_espacos(&por)), "{por}\n{cinco}");
    assert!(por.contains("Veículo 2 68,0 km/h, intervalo de") && por.contains("−58,1°, intervalo de −"), "{por}");
    // a principal não se repete nas tabelas de grupo
    assert!(!cinco.contains(&sem_espacos("Monte Carlo · Velocidade no impacto (km/h)")));
    // sem incerteza: nenhum histograma (P-1, por principal)
    assert_eq!(formas(&entrada_m(&mom_sem_incerteza(), false)).iter().filter(|(_, l, _)| (l - barra).abs() < 0.01).count(), 0);
    let d = dados_m(&mom_sem_incerteza());
    assert!(d["incerteza"]["principais"].as_array().unwrap().iter().all(|b| b["histograma"].is_null()));
}

/// Iterações fora do domínio com as três falhas novas, pelo texto de `FALHAS`.
#[test]
fn mom_falhas_com_o_texto_do_catalogo() {
    use crate::models::reconstrucao::ContagemFalha;
    let mut a = aberto_mom();
    a.doc.resultado.as_mut().unwrap().cenarios[0].falhas = [(avisos::falha::QUASE_COLINEAR, 1234), (avisos::falha::VELOCIDADE_NEGATIVA, 56), (avisos::falha::SEM_APROXIMACAO, 7)]
        .map(|(c, n)| ContagemFalha { codigo: c.into(), n })
        .to_vec();
    let texto = texto_m(&a);
    let cinco = secao(&texto, " 5 Incerteza ", " 6 Avisos e ressalvas ");
    assert!(cinco.contains("Iterações fora do domínio Motivo Iterações direções de aproximação quase alinhadas 1.234 velocidade de impacto negativa 56 veículo 1 sem velocidade para alcançar o veículo 2 7"), "{cinco}");
}

/// Os avisos novos na seção 6, com o texto do PDF do catálogo e a entrada: o da singularidade com os números da
/// sensibilidade e o da mesma grandeza com os dois sentidos.
#[test]
fn mom_avisos_novos_no_pdf() {
    let mut a = aberto_mom();
    let r = a.doc.resultado.as_mut().unwrap();
    let pericial = |c: &str, chave: Option<&str>, item: Option<u32>| Aviso { nivel: Nivel::Pericial, codigo: c.into(), mensagem: avisos::mensagem(c).into(), chave: chave.map(Into::into), item, n: None, origem: None };
    r.avisos.push(pericial(codigo::APROXIMACAO_QUASE_COLINEAR, None, None));
    r.avisos.push(pericial(codigo::ENERGIA_CRESCE, None, None));
    r.avisos.push(pericial(codigo::MESMA_GRANDEZA_NAS_ORIGENS, Some("v_s"), Some(0)));
    r.avisos.push(pericial(codigo::MESMA_GRANDEZA_NAS_ORIGENS, Some("v_s"), Some(1)));
    let texto = texto_m(&a);
    let seis = sem_espacos_nem_hifen(secao(&texto, " 6 Avisos e ressalvas ", " 7 Identificação "));
    for c in [codigo::APROXIMACAO_QUASE_COLINEAR, codigo::ENERGIA_CRESCE, codigo::MESMA_GRANDEZA_NAS_ORIGENS] {
        assert!(seis.contains(&sem_espacos_nem_hifen(avisos::texto_pdf(c))), "{c}");
    }
    let quase = avisos::texto_pdf(codigo::APROXIMACAO_QUASE_COLINEAR);
    assert!(quase.contains("10 %") && quase.contains("50 %"), "{quase}");
    let mesma = avisos::texto_pdf(codigo::MESMA_GRANDEZA_NAS_ORIGENS);
    assert!(mesma.contains("estreito") && mesma.contains("largo"), "{mesma}");
    for k in ["Entrada:VelocidadedesaídaVeículo1", "Entrada:VelocidadedesaídaVeículo2"] {
        assert!(seis.replace('·', "").contains(k), "{k}: {seis}");
    }
}

/// Cada texto de número do resultado aparece; trocado por marcador, aparece o marcador.
#[test]
fn mom_cada_texto_de_numero_aparece() {
    let a = aberto_mom();
    let texto = texto_m(&a);
    let mut r = serde_json::to_value(a.doc.resultado.as_ref().unwrap()).unwrap();
    let mut todos = Vec::new();
    textos_de_numero(&mut r, "", &mut todos, &mut |_: &str, _: &str| None);
    assert!(todos.len() > 150, "{}", todos.len());
    for (c, t) in &todos {
        assert!(nao_sai_t(c, &a.doc) || aparece(&texto, t), "{c} = {t:?} não aparece");
    }
    let mut b = aberto_mom();
    let mut r = serde_json::to_value(b.doc.resultado.as_ref().unwrap()).unwrap();
    let mut n = 0;
    let mut trocados = Vec::new();
    let doc = b.doc.clone();
    textos_de_numero(&mut r, "", &mut trocados, &mut |c: &str, _: &str| {
        n += 1;
        (!nao_sai_t(c, &doc)).then(|| format!("Q{n}Z"))
    });
    b.doc.resultado = Some(serde_json::from_value(r).unwrap());
    let texto = texto_m(&b);
    for (c, t) in trocados.iter().filter(|(_, t)| t.starts_with('Q')) {
        assert!(aparece(&texto, t), "{c} = {t:?} não aparece");
    }
}

/// Seção 3: as duas linhas da fórmula com o modelo, e o texto fixo da convenção (PDOF positiva para a direita).
#[test]
fn mom_metodo_formula_e_convencao() {
    let texto = texto_m(&aberto_mom());
    let tres = secao(&texto, " 3 Método ", " 4 Memória de cálculo ");
    assert!(tres.starts_with(" 3 Método Modelo Momentum · colisão em ângulo, versão 1 𝑣 1 ="), "{tres}");
    assert_eq!(tres.matches(" = ").count(), 2, "{tres}");
    let convencao = "Direções medidas a partir da direção de aproximação do veículo 1, positivas no sentido anti-horário (vista de cima). PDOF: direção de onde vem a força sobre o veículo, a partir da direção de aproximação dele, positiva para a direita, como no relógio (0° de frente, 90° pela direita, −90° pela esquerda; 30° por hora).";
    assert!(tres.contains(convencao), "{tres}");
    assert!(tres.contains("Referências do modelo") && tres.contains("Acesso em"), "{tres}");
}

/// Altura (pt, linha de base) de cada texto da figura de direções, na ordem do desenho: aproximação 1, aproximação 2,
/// saída 1, saída 2. Pela diferença entre duas figuras que só mudam num ângulo (o resto da página é igual).
fn alturas_do_texto(a: &CalculoAberto) -> Vec<(usize, i64)> {
    abaixo_da_margem(&entrada_m(a, false), typst::layout::Abs::cm(29.0))
}

/// Seção 2: a figura de direções com a legenda de (h), dos centrais informados (`dados.json.direcoes`, em graus; rad
/// convertido), só "1" e "2" como texto; o y do desenho não inverte o sentido anti-horário: θ₂ = +90° põe o
/// começo da aproximação do veículo 2 abaixo do ponto de impacto (ele vai para cima, à esquerda de quem vinha no 1)
/// e −90° acima; φ₂ = +27,3° põe a ponta da saída do 2 acima, −27,3° abaixo.
#[test]
fn mom_figura_de_direcoes() {
    let a = aberto_mom();
    let d = dados_m(&a);
    assert_eq!((&d["direcoes"]["theta_2"], &d["direcoes"]["phi_1"], &d["direcoes"]["phi_2"]), (&serde_json::json!(90.0), &serde_json::json!(31.9), &serde_json::json!(27.3)));
    let texto = texto_m(&a);
    let dois = secao(&texto, " 2 Entradas ", " 3 Método ");
    let legenda = "Direções informadas, vista de cima, a partir da aproximação do veículo 1 (setas sem escala; tracejado: aproximação; cheio: saída)";
    assert!(sem_moldura(&texto, &a).contains(&format!("Fonte de teste, 2026, p. 1 1 2 1 2 {legenda} 3 Método ")), "{dois}");
    // rad: o Rust converte
    let mut b = aberto_mom();
    let e = b.doc.resultado.as_mut().unwrap().cenarios[0].entradas.iter_mut().find(|e| e.chave == "theta_2").unwrap();
    (e.unidade, e.central.v) = (Unidade::Rad, -std::f64::consts::FRAC_PI_2);
    assert!((dados_m(&b)["direcoes"]["theta_2"].as_f64().unwrap() + 90.0).abs() < 1e-12);
    // sentido: a altura do texto que muda entre duas figuras
    let diferenca = |x: &CalculoAberto, y: &CalculoAberto| {
        let (ax, ay) = (alturas_do_texto(x), alturas_do_texto(y));
        let so = |p: &Vec<(usize, i64)>, q: &Vec<(usize, i64)>| p.iter().filter(|v| !q.contains(v)).copied().collect::<Vec<_>>();
        (so(&ax, &ay), so(&ay, &ax))
    };
    let mut menos = aberto_mom();
    com_central(&mut menos, "theta_2", 0, -90.0);
    let (mais90, menos90) = diferenca(&a, &menos);
    assert!(mais90.len() == 1 && menos90.len() == 1 && mais90[0].0 == menos90[0].0, "{mais90:?} {menos90:?}");
    // 2 × 0,8 × 2,5 cm de uma ponta à outra, mais o afastamento do número (8 pt de cada lado)
    let vertical = (2.0_f64 * (0.8 * 2.5 / 2.54 * 72.0) + 16.0).round() as i64;
    assert!((mais90[0].1 - menos90[0].1 - vertical).abs() <= 1, "{mais90:?} {menos90:?} {vertical}");
    // φ₁ longe (120°): os números das saídas não se afastam um do outro, só o do 2 muda de lugar
    let mut base = aberto_mom();
    com_central(&mut base, "phi", 0, 120.0);
    let mut phi = base.clone();
    com_central(&mut phi, "phi", 1, -27.3);
    let (mais, menos) = diferenca(&base, &phi);
    assert!(mais.len() == 1 && menos.len() == 1, "{mais:?} {menos:?}");
    assert!(mais[0].1 < menos[0].1, "φ₂ +27,3° deveria ficar acima: {mais:?} {menos:?}");
    // saídas quase juntas (31,9° e 27,3°): os números "1" e "2" das pontas se afastam (sem isso, 4,5 pt de altura
    // entre eles, um sobre o outro); referência: as duas saídas levadas para longe (−150° e −120°)
    let mut longe = aberto_mom();
    com_central(&mut longe, "phi", 0, -150.0);
    com_central(&mut longe, "phi", 1, -120.0);
    let (pontas, _) = diferenca(&a, &longe);
    assert!(pontas.len() == 2 && (pontas[0].1 - pontas[1].1).abs() >= 15, "{pontas:?}");
    // só no momentum
    for t in [texto_de(&aberto()), texto_e(&aberto_evit())] {
        assert!(!t.contains("Direções informadas"));
    }
}

/// Página: cada principal com o balanço e o GUM inteiros; "Por veículo" com a energia; a figura com a legenda; a
/// seção 1 com a pergunta; em toda altura (a conclusão mais longa empurra tudo).
#[test]
fn mom_nada_partido_em_toda_altura() {
    let a = aberto_mom();
    let juntos: Vec<Vec<&str>> = vec![
        vec!["Qual era a velocidade?", "Velocidade no impacto · Veículo 1: 108,6 km/h", "Velocidade no impacto · Veículo 2: 65,7 km/h"],
        vec!["1 2 1 2 Direções informadas", "cheio: saída)"],
        vec!["Balanço de incerteza · Velocidade no impacto · Veículo 1", "Velocidade de saída · Veículo 2"],
        vec!["Balanço de incerteza · Velocidade no impacto · Veículo 2", "Velocidade de saída · Veículo 2 ( 𝑣 𝑠,2 )"],
        vec!["Propagação analítica (GUM) · Velocidade no impacto · Veículo 1", "distribuição normal admitida"],
        vec!["Por veículo Veículo ΔV PDOF", "Energia cinética depois / antes: 50,82 %"],
        vec!["Monte Carlo · Velocidade no impacto · Veículo 2 (km/h)", "P97,5 70,1"],
    ];
    let mut partidos = Vec::new();
    for i in 0..=18 {
        let mut b = a.clone();
        let r = b.doc.resultado.as_mut().unwrap();
        r.conclusao = format!("{} {}", r.conclusao, "acréscimo ".repeat(30 * i));
        let e = entrada_m(&b, false);
        let pags: Vec<String> = paginas(&relatorio_pdf::texto(&e).unwrap()).iter().map(|p| sem_espacos(p)).collect();
        for j in &juntos {
            if !pags.iter().any(|p| j.iter().all(|x| p.contains(&sem_espacos(x)))) {
                partidos.push((i, j[0]));
            }
        }
        if i % 6 == 0 {
            assert_eq!(transbordos(&e), vec![], "{i}");
            so_o_rodape(&e);
        }
    }
    assert_eq!(partidos, vec![]);
}

/// Grava os PDFs do momentum (e os sem incerteza da P-1) para olhar (só com `SICRO_R4_PDFS=<pasta>`; sem ela, nada).
#[test]
fn mom_gravar_pdfs_para_olhar() {
    let Ok(pasta) = std::env::var("SICRO_R4_PDFS") else { return };
    let pasta = Path::new(&pasta);
    std::fs::create_dir_all(pasta).unwrap();
    let mut casos: Vec<(&str, CalculoAberto, DescricaoModelo)> = vec![("mom-fixture", aberto_mom(), modelo_mom())];
    let mut menos = aberto_mom();
    com_central(&mut menos, "theta_2", 0, -90.0);
    casos.push(("mom-theta-menos-90", menos, modelo_mom()));
    let mut g8 = aberto_mom();
    com_central(&mut g8, "phi", 1, -27.3);
    casos.push(("mom-phi2-menos-27", g8, modelo_mom()));
    let mut g9 = aberto_mom();
    for (k, i, v) in [("theta_2", 0, 135.0), ("phi", 0, -20.0), ("phi", 1, 100.0)] {
        com_central(&mut g9, k, i, v);
    }
    casos.push(("mom-g9-quadrantes", g9, modelo_mom()));
    casos.push(("mom-sem-incerteza", mom_sem_incerteza(), modelo_mom()));
    let mut avisos_falhas = aberto_mom();
    let r = avisos_falhas.doc.resultado.as_mut().unwrap();
    for (c, chave, item) in [(codigo::APROXIMACAO_QUASE_COLINEAR, None, None), (codigo::MESMA_GRANDEZA_NAS_ORIGENS, Some("v_s"), Some(0)), (codigo::MESMA_GRANDEZA_NAS_ORIGENS, Some("v_s"), Some(1))] {
        r.avisos.push(Aviso { nivel: Nivel::Pericial, codigo: c.into(), mensagem: avisos::mensagem(c).into(), chave: chave.map(Into::into), item, n: None, origem: None });
    }
    r.cenarios[0].falhas = vec![crate::models::reconstrucao::ContagemFalha { codigo: avisos::falha::QUASE_COLINEAR.into(), n: 1234 }];
    casos.push(("mom-avisos-e-falhas", avisos_falhas, modelo_mom()));
    let mut longo = aberto_mom();
    let r = longo.doc.resultado.as_mut().unwrap();
    r.conclusao = format!("{} {}", r.conclusao, "acréscimo ".repeat(300));
    casos.push(("mom-conclusao-longa", longo, modelo_mom()));
    casos.push(("p1-f0-g1-fixo", f0_g1_fixo(), modelo()));
    casos.push(("p1-e1-fixo", evit_e1_fixo(), modelo_evit()));
    for (nome, a, m) in casos {
        let s = gerar(&a, &m, &ident(), momento()).unwrap();
        assert!(s.avisos.is_empty(), "{nome}: {:?}", s.avisos);
        std::fs::write(pasta.join(format!("{nome}.pdf")), &s.pdf).unwrap();
        std::fs::write(pasta.join(format!("{nome}.txt")), relatorio_pdf::texto(&entrada(&a, &m, &ident(), momento(), false).unwrap()).unwrap()).unwrap();
    }
}

/// Fecho F3 (L3): a fixture pelo motor de verdade (M3): PDF/A sem aviso, seções, cada texto de número no PDF, os dois
/// blocos e cada passo da memória (descrição e resultado), sem nada fora da margem.
#[test]
fn fecho_momentum_numeros_de_um_resultado_de_verdade() {
    use crate::models::reconstrucao::Biblioteca;
    let mut a = aberto_mom();
    let bib = Biblioteca { versao: "teste".into(), entradas: vec![] };
    let ctx = calculo::Contexto { biblioteca: &bib, versao_sicro: "6.4.0" };
    let pedido = calculo::PedidoCalculo { modelo_id: &a.doc.modelo_id, modelo_versao: 1, entradas: &a.doc.entradas, cenarios: &[], config: &a.doc.config };
    let c = calculo::calcular(&pedido, &ctx).unwrap();
    assert_eq!(c.estado, EstadoCalculo::Calculado);
    a.doc.resultado = c.resultado;
    let desc = modelos::atual("momentum_plano").unwrap().descricao();
    let s = gerar(&a, &desc, &ident(), momento()).unwrap();
    assert!(s.avisos.is_empty(), "{:?}", s.avisos);
    let texto = relatorio_pdf::texto(&entrada(&a, &desc, &ident(), momento(), false).unwrap()).unwrap();
    secoes_em_ordem(&texto);
    let mut r = serde_json::to_value(a.doc.resultado.as_ref().unwrap()).unwrap();
    let mut todos = Vec::new();
    textos_de_numero(&mut r, "", &mut todos, &mut |_: &str, _: &str| None);
    for (caminho, t) in &todos {
        assert!(nao_sai_t(caminho, &a.doc) || aparece(&texto, t), "{caminho} = {t:?}");
    }
    let base = &a.doc.resultado.as_ref().unwrap().cenarios[0];
    assert!(base.memoria.len() >= 7);
    for p in &base.memoria {
        assert!(sem_espacos(&texto).contains(&sem_espacos(&p.descricao)), "{}", p.descricao);
        assert!(sem_espacos(&texto).contains(&sem_espacos(&p.resultado)), "{}", p.resultado);
    }
    let e = entrada(&a, &desc, &ident(), momento(), false).unwrap();
    assert_eq!(transbordos(&e), vec![]);
    for k in ["Monte Carlo · Velocidade no impacto · Veículo 1 (km/h)", "Monte Carlo · Velocidade no impacto · Veículo 2 (km/h)", "Por veículo", "Direções informadas"] {
        assert_eq!(texto.matches(k).count(), 1, "{k}");
    }
    assert!(secao(&texto, " 1 Pergunta e conclusão ", " 2 Entradas ").contains("Velocidade no impacto · Veículo 2: "));
}

/// Revisão R4: os rótulos "1"/"2" da figura se afastam sem trocar a ordem em volta do centro. Com três pontas juntas
/// (θ₂ −168°, φ₁ −179°, φ₂ −177°: as setas em 180°, 181° e 183°), o afastamento par a par punha o "2" entre os dois
/// "1", ao lado da seta do veículo 1. Grade de 4° nas três direções: a ordem circular dos rótulos é a das pontas e
/// dois rótulos ficam a pelo menos 20° um do outro.
#[test]
fn mom_rotulos_da_figura_sem_trocar_a_ordem() {
    let ordem = |a: [f64; 4]| {
        let mut i = [0usize, 1, 2, 3];
        i.sort_by(|&x, &y| a[x].rem_euclid(360.0).total_cmp(&a[y].rem_euclid(360.0)));
        let z = i.iter().position(|&k| k == 0).unwrap();
        [i[z], i[(z + 1) % 4], i[(z + 2) % 4], i[(z + 3) % 4]]
    };
    let distancia = |x: f64, y: f64| {
        let d = (x - y).rem_euclid(360.0);
        d.min(360.0 - d)
    };
    let mut casos = vec![[-168.0, -179.0, -177.0], [90.0, 31.9, 27.3], [60.0, 170.0, -170.0]];
    for t in (-180..180).step_by(4) {
        for p in (-180..180).step_by(4) {
            for q in (-180..180).step_by(4) {
                casos.push([t as f64 + 0.5, p as f64 + 0.25, q as f64 + 0.75]);
            }
        }
    }
    let mut ruins = Vec::new();
    for [t, p, q] in casos {
        let fora = [180.0, t + 180.0, p, q];
        let r = rotulos_afastados(fora);
        let separados = (0..4).all(|i| (i + 1..4).all(|j| distancia(r[i], r[j]) >= 20.0 - 1e-9));
        if ordem(r) != ordem(fora) || !separados {
            ruins.push((t, p, q, r));
        }
    }
    assert_eq!(ruins.len(), 0, "{:?}", &ruins[..ruins.len().min(5)]);
    // o caso da tela: o "2" (saída 2, a 183°) fica do lado de fora dos dois "1"
    let r = rotulos_afastados([180.0, 12.0, -179.0, -177.0]);
    assert!(r[3].rem_euclid(360.0) > r[2].rem_euclid(360.0) && r[2].rem_euclid(360.0) > r[0].rem_euclid(360.0), "{r:?}");
    // longe uns dos outros, os rótulos ficam na ponta da seta; e vão no `dados.json`
    assert_eq!(rotulos_afastados([180.0, 270.0, 45.0, -60.0]).map(|x| x.rem_euclid(360.0)), [180.0, 270.0, 45.0, 300.0]);
    let d = dados_m(&aberto_mom());
    let r: Vec<f64> = d["direcoes"]["rotulos"].as_array().unwrap().iter().map(|x| x.as_f64().unwrap()).collect();
    assert_eq!(r, rotulos_afastados([180.0, 270.0, 31.9, 27.3]).to_vec());
}

/// Revisão R4 (P-1): sem histograma, a página quebra noutro ponto; o ponto de virada sai inteiro (título, condição e
/// todas as linhas na mesma página, sem cabeçalho repetido) em toda altura. Antes: o título e a condição sozinhos no
/// pé da página (F0 fixo) e uma linha só da tabela antes da quebra (trechos fixos).
#[test]
fn p1_ponto_de_virada_inteiro_sem_histograma() {
    use crate::models::reconstrucao::{Biblioteca, ProcInformado};
    let mut trechos = aberto_trechos();
    for e in trechos.doc.entradas.iter_mut() {
        let c = match &e.distribuicao {
            Distribuicao::Fixo { valor } => *valor,
            Distribuicao::Uniforme { min, max } => (min + max) / 2.0,
            Distribuicao::Normal { media, .. } => *media,
            Distribuicao::Triangular { moda, .. } => *moda,
            Distribuicao::Encadeada => unreachable!(),
        };
        e.distribuicao = Distribuicao::Fixo { valor: c };
        if matches!(e.procedencia, Procedencia::Biblioteca(_)) {
            e.procedencia = Procedencia::Informado(ProcInformado { fonte: "Fonte de teste, 2026, p. 1".into() });
        }
    }
    let bib = Biblioteca { versao: "teste".into(), entradas: vec![] };
    let ctx = calculo::Contexto { biblioteca: &bib, versao_sicro: "6.4.0" };
    let t = &trechos.doc;
    let c = calculo::calcular(&calculo::PedidoCalculo { modelo_id: &t.modelo_id, modelo_versao: t.modelo_versao, entradas: &t.entradas, cenarios: &[], config: &t.config }, &ctx).unwrap();
    assert_eq!(c.estado, EstadoCalculo::Calculado);
    trechos.doc.resultado = c.resultado;
    trechos.doc.ciencias.clear();
    trechos.origens.clear();
    trechos.avisos.clear();
    let mut partidos = Vec::new();
    for (nome, a, m) in [("F0 G1", f0_g1_fixo(), modelo()), ("trechos", trechos, modelo_trechos())] {
        let d = dados(&a, &m, &ident(), momento()).unwrap();
        assert!(d["incerteza"]["histograma"].is_null(), "{nome}");
        let v = &d["incerteza"]["viradas"][0];
        let (condicao, linhas) = (sem_espacos(v["condicao"].as_str().unwrap()), v["linhas"].as_array().unwrap().len());
        assert!(linhas >= 6, "{nome}");
        for i in 0..=12 {
            let mut b = a.clone();
            let r = b.doc.resultado.as_mut().unwrap();
            r.conclusao = format!("{} {}", r.conclusao, "acréscimo ".repeat(25 * i));
            let texto = relatorio_pdf::texto(&entrada(&b, &m, &ident(), momento(), false).unwrap()).unwrap();
            let pags: Vec<String> = paginas(&texto).iter().map(|p| sem_espacos(p)).collect();
            let inteira = pags.iter().any(|p| {
                p.find(&condicao).is_some_and(|k| p[..k].ends_with("Pontodevirada") && p[k..].matches("fixo").count() >= linhas)
            });
            if !inteira || sem_espacos(&texto).matches("EntradaFaixaViraem").count() != 1 {
                partidos.push((nome, i));
            }
        }
    }
    assert_eq!(partidos, vec![]);
}

// ---------- F4: guinada e velocidade crítica da curva (R5); fixture `f4-guinada-forma.json` (regravada pelo motor no
// fecho, L6: números e memória de verdade) ----------

fn modelo_guin() -> DescricaoModelo {
    fixture::<Vec<DescricaoModelo>>("modelos.json").into_iter().find(|d| d.id == modelos::guinada::ID).unwrap()
}

fn modelo_curva() -> DescricaoModelo {
    fixture::<Vec<DescricaoModelo>>("modelos.json").into_iter().find(|d| d.id == modelos::curva::ID).unwrap()
}

fn aberto_guin() -> CalculoAberto {
    CalculoAberto { doc: fixture("f4-guinada-forma.json"), origens: vec![], avisos: vec![] }
}

fn entrada_g(a: &CalculoAberto, m: &DescricaoModelo) -> Entrada {
    entrada(a, m, &ident(), momento(), false).unwrap()
}

fn texto_g(a: &CalculoAberto) -> String {
    relatorio_pdf::texto(&entrada_g(a, &modelo_guin())).unwrap()
}

/// O resumo de uma entrada do cenário base.
fn resumo_mut<'a>(a: &'a mut CalculoAberto, chave: &str, item: u32) -> &'a mut EntradaResumo {
    a.doc.resultado.as_mut().unwrap().cenarios[0].entradas.iter_mut().find(|e| e.chave == chave && e.item == item).unwrap()
}

/// A superelevação do cenário base com outro central (valor e texto) e outra unidade.
fn com_superelevacao(mut a: CalculoAberto, unidade: Unidade, v: f64, t: &str) -> CalculoAberto {
    let r = resumo_mut(&mut a, "e", 0);
    (r.unidade, r.central.v, r.central.t) = (unidade, v, t.into());
    let e = a.doc.entradas.iter_mut().find(|e| e.chave == "e").unwrap();
    e.unidade = unidade;
    a
}

/// Passos da memória na forma de (d) (uma linha por passo, números entre aspas), por estação: (C, M, R, v em m/s).
/// A memória de verdade é do M5; esta serve para ver o tamanho dos passos na página.
fn memoria_guin(estacoes: &[(&str, &str, &str, &str)], v_kmh: &str) -> Vec<crate::models::reconstrucao::PassoMemoria> {
    use crate::models::reconstrucao::PassoMemoria;
    let sub = |k: usize| char::from_u32(0x2080 + k as u32).unwrap();
    let mut v = Vec::new();
    for (i, (c, m, r, vel)) in estacoes.iter().enumerate() {
        let k = i + 1;
        let s = sub(k);
        v.push(PassoMemoria {
            simbolo: format!("R{s}"),
            descricao: format!("Raio da trajetória · Estação {k}"),
            expressao: format!("R{s} = C{s}²/(8·M{s}) + M{s}/2"),
            substituido: format!("R{s} = {c}² / (8 × {m}) + {m}/2"),
            resultado: format!("{r} m"),
            typst: format!("R_{k} = C_{k}^2 / (8 M_{k}) + M_{k} / 2 = \"{c}\"^2 / (8 times \"{m}\") + \"{m}\" / 2 = \"{r} m\""),
        });
        v.push(PassoMemoria {
            simbolo: format!("v{s}"),
            descricao: format!("Velocidade na estação · Estação {k}"),
            expressao: format!("v{s} = √(g·R{s}·(μ + e)/(1 − μ·e))"),
            substituido: format!("v{s} = √(9,81 × {r} × (0,75 + 0,04) / (1 − 0,75 × 0,04))"),
            resultado: format!("{vel} m/s"),
            typst: format!(
                "v_{k} = sqrt(g R_{k} (mu + e) / (1 - mu e)) = sqrt(\"9,81\" times \"{r}\" times (\"0,75\" + \"0,04\") / (1 - \"0,75\" times \"0,04\")) = \"{vel} m/s\""
            ),
        });
    }
    let v1 = estacoes[0].3;
    v.push(PassoMemoria {
        simbolo: "v".into(),
        descricao: "Velocidade no início da marca".into(),
        expressao: "v [km/h] = 3,6·v₁ [m/s]".into(),
        substituido: format!("v = 3,6 × {v1}"),
        resultado: format!("{v_kmh} km/h"),
        typst: format!("v = \"3,6\" times \"{v1}\" = \"{v_kmh} km/h\""),
    });
    v
}

/// A fixture com a memória das duas estações.
fn guin_com_memoria() -> CalculoAberto {
    let mut a = aberto_guin();
    a.doc.resultado.as_mut().unwrap().cenarios[0].memoria = memoria_guin(&[("30", "1,2", "94,35", "27,4557"), ("20", "0,6", "83,6333", "25,8495")], "98,8");
    a
}

/// `n` estações (1 a 6) montadas da fixture: entradas, resumos, saídas, balanço e memória com textos distintos por
/// estação; a estação 1 do croqui, as outras informadas.
fn guin_estacoes(n: u32) -> CalculoAberto {
    let mut a = guin_com_memoria();
    let doc = &mut a.doc;
    let modelo_e = doc.entradas.clone();
    let r = doc.resultado.as_mut().unwrap();
    let base = &mut r.cenarios[0];
    let modelo_r = base.entradas.clone();
    let fora = |chave: &str| chave != "c" && chave != "m";
    let (mut es, mut rs): (Vec<_>, Vec<_>) = (modelo_e.iter().filter(|e| fora(&e.chave)).cloned().collect(), modelo_r.iter().filter(|e| fora(&e.chave)).cloned().collect());
    let mut estacoes = Vec::new();
    for k in 0..n {
        let de = k.min(1);
        let (c, m) = (30.0 - 2.0 * f64::from(k), 1.2 - 0.1 * f64::from(k));
        for chave in ["c", "m"] {
            let mut e = modelo_e.iter().find(|e| e.chave == chave && e.item == de).unwrap().clone();
            let mut x = modelo_r.iter().find(|e| e.chave == chave && e.item == de).unwrap().clone();
            (e.item, x.item) = (k, k);
            let valor = if chave == "c" { c } else { m };
            if k > 0 {
                e.distribuicao = Distribuicao::Normal { media: valor, desvio: if chave == "c" { 0.05 } else { 0.013 }, min: None, max: None };
            }
            x.central.v = valor;
            x.central.t = if chave == "c" { formato::arredondar(valor, 2) } else { formato::arredondar(valor, 3) };
            es.push(e);
            rs.push(x);
        }
        estacoes.push((formato::curto(c), formato::arredondar(m, 1), format!("{},{}", 94 - 3 * k, 35 + k), format!("{},{}", 27 - k, 4557 + k)));
    }
    let saidas = base.saidas.clone();
    let mut novas = vec![saidas[0].clone()];
    for k in 0..n {
        for chave in ["r", "v_e"] {
            let mut s = saidas.iter().find(|s| s.chave == chave && s.item == k.min(1)).unwrap().clone();
            s.item = k;
            s.central.t = format!("{},{}", if chave == "r" { 94 - 3 * k } else { 98 - 2 * k }, k);
            s.media.t = format!("{},{}", if chave == "r" { 194 - 3 * k } else { 198 - 2 * k }, k);
            s.maximo.t = format!("{},{}", if chave == "r" { 294 - 3 * k } else { 298 - 2 * k }, k);
            s.percentis.p2_5.t = format!("{},{}", if chave == "r" { 394 - 3 * k } else { 398 - 2 * k }, k);
            novas.push(s);
        }
    }
    let bal0 = novas[0].balanco.clone();
    novas[0].balanco = rs
        .iter()
        .enumerate()
        .filter_map(|(i, x)| {
            let mut b = bal0.iter().find(|b| b.chave == x.chave)?.clone();
            b.item = x.item;
            b.fracao_texto = format!("{} %", 40 + i);
            Some(b)
        })
        .collect();
    let refs: Vec<(&str, &str, &str, &str)> = estacoes.iter().map(|(a, b, c, d)| (a.as_str(), b.as_str(), c.as_str(), d.as_str())).collect();
    base.memoria = memoria_guin(&refs, "98,8");
    base.entradas = rs;
    base.saidas = novas;
    if n == 1 {
        let c = codigo::UMA_ESTACAO;
        r.avisos.push(Aviso { nivel: Nivel::Ressalva, codigo: c.into(), mensagem: avisos::mensagem(c).into(), chave: None, item: None, n: None, origem: None });
    }
    doc.entradas = es;
    a
}

/// A velocidade crítica da curva montada da fixture da guinada: raio informado (100 ± 2 m), a mesma pista, uma saída.
fn aberto_curva() -> CalculoAberto {
    use crate::models::reconstrucao::{PassoMemoria, ProcInformado};
    let mut a = aberto_guin();
    let doc = &mut a.doc;
    doc.modelo_id = modelos::curva::ID.into();
    doc.titulo = "Curva do km 12".into();
    let mut r_e = doc.entradas.iter().find(|e| e.chave == "c" && e.item == 1).unwrap().clone();
    (r_e.chave, r_e.item, r_e.distribuicao) = ("r".into(), 0, Distribuicao::Normal { media: 100.0, desvio: 2.0, min: None, max: None });
    r_e.procedencia = Procedencia::Informado(ProcInformado { fonte: "projeto geométrico da via, folha 3".into() });
    let pista: Vec<EntradaVinculada> = doc.entradas.iter().filter(|e| ["mu", "e", "g"].contains(&e.chave.as_str())).cloned().collect();
    doc.entradas = std::iter::once(r_e).chain(pista).collect();
    let res = doc.resultado.as_mut().unwrap();
    let base = &mut res.cenarios[0];
    let mut r_r = base.entradas.iter().find(|e| e.chave == "c" && e.item == 1).unwrap().clone();
    (r_r.chave, r_r.item, r_r.central.v, r_r.central.t, r_r.incerteza_padrao.t) = ("r".into(), 0, 100.0, "100,0".into(), "2,0".into());
    let pista_r: Vec<EntradaResumo> = base.entradas.iter().filter(|e| ["mu", "e", "g"].contains(&e.chave.as_str())).cloned().collect();
    base.entradas = std::iter::once(r_r).chain(pista_r).collect();
    let mut v_c = base.saidas[0].clone();
    v_c.chave = "v_c".into();
    v_c.balanco.retain(|b| ["mu", "e", "g"].contains(&b.chave.as_str()));
    base.saidas = vec![v_c];
    base.memoria = vec![
        PassoMemoria {
            simbolo: "v_c".into(),
            descricao: "Velocidade crítica da curva".into(),
            expressao: "v_c = √(g·R·(μ + e)/(1 − μ·e))".into(),
            substituido: "v_c = √(9,81 × 100 × (0,75 + 0,04) / (1 − 0,75 × 0,04))".into(),
            resultado: "28,2627 m/s".into(),
            typst: "v_c = sqrt(g R (mu + e) / (1 - mu e)) = sqrt(\"9,81\" times \"100\" times (\"0,75\" + \"0,04\") / (1 - \"0,75\" times \"0,04\")) = \"28,2627 m/s\"".into(),
        },
        PassoMemoria {
            simbolo: "v_c".into(),
            descricao: "Velocidade crítica da curva".into(),
            expressao: "v_c [km/h] = 3,6·v_c [m/s]".into(),
            substituido: "v_c = 3,6 × 28,2627".into(),
            resultado: "101,7 km/h".into(),
            typst: "v_c = \"3,6\" times \"28,2627\" = \"101,7 km/h\"".into(),
        },
    ];
    // as ressalvas que o motor dá à curva (fecho F4, pendência 6: também `atrito_transversal`)
    let ressalva = |c: &str| Aviso { nivel: Nivel::Ressalva, codigo: c.into(), mensagem: avisos::mensagem(c).into(), chave: None, item: None, n: None, origem: None };
    res.avisos = vec![res.avisos[0].clone(), ressalva(codigo::ATRITO_TRANSVERSAL), ressalva(codigo::CURVA_SEM_TOMBAMENTO)];
    res.conclusao = "Admitidas as entradas e as distribuições do relatório de cálculo anexo, tratadas como independentes, e admitido o atrito pneu–pavimento adotado como o disponível na curva, estima-se a velocidade crítica da curva, a maior com que ela pode ser percorrida sem derrapagem com esse atrito, em 98,8 km/h, com intervalo de abrangência de 95 % de 95,3 km/h a 102,4 km/h (simulação de Monte Carlo, 200.000 iterações).".into();
    a
}

/// Seção 2: "Estação k" antes das linhas de cada estação, a 1 com "início da marca" (o texto de
/// `rotulos.ESTACOES.inicio`); título sem número; os trechos seguem sem o "início".
#[test]
fn guin_cabecalho_por_estacao() {
    let a = aberto_guin();
    let d = dados(&a, &modelo_guin(), &ident(), momento()).unwrap();
    let com: Vec<(String, String)> = d["entradas"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|l| Some((l["rotulo"].as_str()?.to_string(), l["cabecalho"].as_str()?.to_string())))
        .collect();
    assert_eq!(com, [("Corda · Estação 1".to_string(), "Estação 1 · início da marca".to_string()), ("Corda · Estação 2".into(), "Estação 2".into())]);
    let texto = texto_g(&a);
    secoes_em_ordem(&texto);
    let pos = |t: &str| {
        assert_eq!(texto.matches(t).count(), 1, "{t}");
        texto.find(t).unwrap()
    };
    let (e1, e2) = (pos("Estação 1 · início da marca Entrada Corda · Estação 1"), pos("Estação 2 Entrada Corda · Estação 2"));
    let entrada = |r: &str| texto.find(&format!("Entrada {r} (")).unwrap_or_else(|| panic!("{r}"));
    assert!(entrada("Gravidade") < e1 && entrada("Flecha · Estação 1") < e2 && e2 < texto.find(" 3 Método ").unwrap());
    assert!(!texto.contains("2.1 Estação"));
    // 6 estações: só a 1 com o "início"
    let seis = dados(&guin_estacoes(6), &modelo_guin(), &ident(), momento()).unwrap();
    let cab: Vec<&str> = seis["entradas"].as_array().unwrap().iter().filter_map(|l| l["cabecalho"].as_str()).collect();
    assert_eq!(cab, ["Estação 1 · início da marca", "Estação 2", "Estação 3", "Estação 4", "Estação 5", "Estação 6"]);
    // trechos e grupo sem modelo conhecido: sem o "início"
    for t in cabecalhos(&modelo_trechos(), &aberto_trechos().doc.entradas) {
        assert!(!t.2.contains(INICIO_DA_MARCA), "{t:?}");
    }
}

/// Seção 2: a flecha em cm sai em cm ("120,0 cm", a unidade da entrada); em m, em m.
#[test]
fn guin_flecha_na_unidade_informada() {
    let texto = sem_espacos(&texto_g(&aberto_guin()));
    assert!(texto.contains(&sem_espacos("Valor central (esperança) 1,200 m Incerteza-padrão 0,013 m")), "{texto}");
    let mut a = aberto_guin();
    for k in 0..2u32 {
        let r = resumo_mut(&mut a, "m", k);
        let cm = r.central.v * 100.0;
        (r.unidade, r.central.v, r.central.t, r.incerteza_padrao.t) = (Unidade::Cm, cm, formato::arredondar(cm, 1), "1,3".into());
        let e = a.doc.entradas.iter_mut().find(|e| e.chave == "m" && e.item == k).unwrap();
        e.unidade = Unidade::Cm;
        if k == 1 {
            e.distribuicao = Distribuicao::Normal { media: 60.0, desvio: 1.3, min: None, max: None };
        }
    }
    let texto = sem_espacos(&texto_g(&a));
    for t in ["Flecha · Estação 1 ( 𝑀 1 ) Valor central (esperança) 120,0 cm Incerteza-padrão 1,3 cm", "Flecha · Estação 2 ( 𝑀 2 ) Valor central (esperança) 60,0 cm Incerteza-padrão 1,3 cm"] {
        assert!(texto.contains(&sem_espacos(t)), "{t}: {texto}");
    }
    // a corda continua em m
    assert!(texto.contains(&sem_espacos("Corda · Estação 2 ( 𝐶 2 ) Valor central (esperança) 20,000 m")), "{texto}");
}

/// Seção 2: a superelevação com o sentido, pelo sinal do central ("4,0 % (caída para dentro da curva)"; negativa,
/// "para fora"; zero, nada), em % e em grau, na guinada e na curva; nenhum outro modelo nem outra entrada.
#[test]
fn guin_sentido_da_superelevacao() {
    let linha = |a: &CalculoAberto, m: &DescricaoModelo| {
        let d = dados(a, m, &ident(), momento()).unwrap();
        d["entradas"].as_array().unwrap().iter().find(|l| l["rotulo"] == "Superelevação").unwrap()["valor"].as_str().unwrap().to_string()
    };
    let (g, c) = (modelo_guin(), modelo_curva());
    for (a, m) in [(aberto_guin(), &g), (aberto_curva(), &c)] {
        // fecho F4 (L6): o central da fixture regravada pelo motor sai com as casas da incerteza (u 0,50 %)
        assert_eq!(linha(&a, m), "4,00 % (caída para dentro da curva)");
        let menos = com_superelevacao(a.clone(), Unidade::RampaPct, -4.0, "−4,0");
        assert_eq!(linha(&menos, m), "−4,0 % (caída para fora da curva)");
        assert_eq!(linha(&com_superelevacao(a.clone(), Unidade::RampaPct, 0.0, "0"), m), "0 %");
        assert_eq!(linha(&com_superelevacao(a.clone(), Unidade::Grau, 2.0, "2,0"), m), "2,0° (caída para dentro da curva)");
        assert_eq!(linha(&com_superelevacao(a.clone(), Unidade::Grau, -2.0, "−2,0"), m), "−2,0° (caída para fora da curva)");
        let texto = relatorio_pdf::texto(&entrada_g(&menos, m)).unwrap();
        assert!(texto.contains("Superelevação ( 𝑒 ) Valor central (esperança) −4,0 % (caída para fora da curva) Incerteza-padrão"), "{texto}");
        assert_eq!(texto.matches("caída para").count(), 1);
    }
    // só a superelevação: nenhuma outra linha nem outro modelo
    let d = dados(&aberto_guin(), &g, &ident(), momento()).unwrap();
    assert_eq!(d["entradas"].as_array().unwrap().iter().filter(|l| l["valor"].as_str().unwrap().contains("caída")).count(), 1);
    for t in [texto_de(&aberto()), texto_t(&aberto_trechos()), texto_e(&aberto_evit()), texto_m(&aberto_mom())] {
        assert!(!t.contains("caída para"));
    }
}

/// Seção 2: as linhas do croqui com corda e flecha (conferidas à parte nos pontos da fixture: 30,00 m e 1,20 m).
#[test]
fn guin_linhas_do_croqui() {
    let texto = texto_g(&aberto_guin());
    let dois = sem_espacos(secao(&texto, " 2 Entradas ", " 3 Método "));
    for t in [
        "Procedência croqui Croqui do local, vestígio D1: corda 30,00 m (reta entre as pontas do traçado), lido em",
        "Procedência croqui Croqui do local, vestígio D1: flecha 1,20 m (ordenada média da corda de 30,00 m), lido em",
    ] {
        assert_eq!(dois.matches(&sem_espacos(t)).count(), 1, "{t}: {dois}");
    }
}

/// Seção 3: o modelo e a fórmula em duas linhas juntos; as referências completas, com "Acesso em". Curva: uma linha.
#[test]
fn guin_metodo_formula_e_referencias() {
    for (a, m, inicio) in [(aberto_guin(), modelo_guin(), " 3 Método Modelo Guinada · marca de pneu, versão 1 𝑅 𝑘 ="), (aberto_curva(), modelo_curva(), " 3 Método Modelo Velocidade crítica da curva, versão 1 𝑣 𝑐 =")] {
        let texto = relatorio_pdf::texto(&entrada_g(&a, &m)).unwrap();
        let tres = secao(&texto, " 3 Método ", " 4 Memória de cálculo ");
        assert!(tres.starts_with(inicio), "{tres}");
        let linhas = m.formula_typst.matches(" \\ ").count() + 1;
        assert_eq!((m.id == modelos::guinada::ID, linhas), (m.id == modelos::guinada::ID, if m.id == modelos::guinada::ID { 2 } else { 1 }));
        assert_eq!(tres.matches(" = ").count(), if linhas == 2 { 3 } else { 1 }, "{tres}");
        for r in m.referencias.iter().map(referencia) {
            assert!(r.contains("Acesso em 27/11/2026") && sem_espacos(&sem_moldura(&texto, &a)).contains(&sem_espacos(&r)), "{r}");
        }
    }
}

/// Seção 5: a tabela da principal (F0) e os blocos por item da F1, "Monte Carlo · Raio da trajetória (m)" e
/// "Monte Carlo · Velocidade na estação (km/h)", uma linha por estação; a principal não se repete.
#[test]
fn guin_secao_5_blocos_por_estacao() {
    let a = aberto_guin();
    let texto = texto_g(&a);
    let cinco = secao(&texto, " 5 Incerteza ", " 6 Avisos e ressalvas ");
    let mut antes = 0;
    for t in ["Monte Carlo · Velocidade no início da marca (km/h) Caso central: 98,8 km/h", "Monte Carlo · Raio da trajetória (m)", "Monte Carlo · Velocidade na estação (km/h)"] {
        assert_eq!(cinco.matches(t).count(), 1, "{t}: {cinco}");
        let p = cinco.find(t).unwrap();
        assert!(p > antes, "{t}");
        antes = p;
    }
    let base = &a.doc.resultado.as_ref().unwrap().cenarios[0];
    for s in base.saidas.iter().filter(|s| s.chave != "v") {
        let r = format!("{} · Estação {}", if s.chave == "r" { "Raio da trajetória" } else { "Velocidade na estação" }, s.item + 1);
        let p = &s.percentis;
        let a1 = format!("{r} {} {} {} {} {} {}", formato::com_unidade(&s.central.t, s.unidade), s.media.t, s.desvio.t, p.p50.t, s.minimo.t, s.maximo.t);
        let a2 = format!("{r} {} {} {} {} {} {}", p.p2_5.t, p.p5.t, p.p25.t, p.p75.t, p.p95.t, p.p97_5.t);
        assert!(cinco.contains(&a1) && cinco.contains(&a2), "{a1:?} / {a2:?}: {cinco}");
    }
    assert!(!cinco.contains("Monte Carlo · Velocidade no início da marca (km/h) Caso central: 98,8 km/h Média 98,8 P2,5 95,3 Monte Carlo"));
    let barra = 2.6 * 72.0 / 25.4;
    assert_eq!(formas(&entrada_g(&a, &modelo_guin())).iter().filter(|(_, l, _)| (l - barra).abs() < 0.01).count(), CLASSES_HISTOGRAMA);
}

/// `dados.json`: nada novo além do grupo da F1 (as chaves do topo, da incerteza e de cada linha de entrada e de
/// saída de grupo são as de um cálculo de trechos).
#[test]
fn guin_dados_com_as_chaves_dos_trechos() {
    let chaves = |v: &Value| v.as_object().unwrap().keys().cloned().collect::<Vec<_>>();
    let g = dados(&aberto_guin(), &modelo_guin(), &ident(), momento()).unwrap();
    let t = dados(&aberto_trechos(), &modelo_trechos(), &ident(), momento()).unwrap();
    let c = dados(&aberto_curva(), &modelo_curva(), &ident(), momento()).unwrap();
    for d in [&g, &c] {
        assert_eq!(chaves(d), chaves(&t));
        assert_eq!(chaves(&d["incerteza"]), chaves(&t["incerteza"]));
        assert_eq!(chaves(&d["entradas"][0]), chaves(&t["entradas"][0]));
        assert_eq!(chaves(&d["incerteza"]["saidas"][0]), chaves(&t["incerteza"]["saidas"][0]));
    }
    assert_eq!(chaves(&g["incerteza"]["grupos_de_saidas"][0]), chaves(&t["incerteza"]["grupos_de_saidas"][0]));
    assert_eq!(chaves(&g["incerteza"]["grupos_de_saidas"][0]["linhas"][0]), chaves(&t["incerteza"]["grupos_de_saidas"][0]["linhas"][0]));
    let grupos: Vec<&str> = g["incerteza"]["grupos_de_saidas"].as_array().unwrap().iter().map(|x| x["rotulo"].as_str().unwrap()).collect();
    assert_eq!(grupos, ["Raio da trajetória", "Velocidade na estação"]);
    assert!(c["incerteza"]["grupos_de_saidas"].as_array().unwrap().is_empty());
}

/// PDF/A-2b + PDF/UA-1 sem aviso (guinada e curva), sete seções, nada fora da margem nem da folha, cada texto de
/// número do resultado, as ressalvas do catálogo na seção 6, nenhuma palavra de culpa.
#[test]
fn guin_pdf_a_secoes_e_numeros() {
    for (nome, a, m, codigos) in [
        ("guinada", guin_com_memoria(), modelo_guin(), vec![codigo::PREMISSAS_DA_GUINADA, codigo::RAIO_DA_MARCA, codigo::ATRITO_TRANSVERSAL]),
        ("curva", aberto_curva(), modelo_curva(), vec![codigo::ATRITO_TRANSVERSAL, codigo::CURVA_SEM_TOMBAMENTO]),
    ] {
        let s = gerar(&a, &m, &ident(), momento()).unwrap();
        assert!(s.avisos.is_empty(), "{nome}: {:?}", s.avisos);
        assert!(contem(&s.pdf, b"<pdfaid:part>2</pdfaid:part>") && contem(&s.pdf, b"<pdfaid:conformance>B</pdfaid:conformance>") && contem(&s.pdf, b"<pdfuaid:part>1</pdfuaid:part>"), "{nome}");
        let e = entrada_g(&a, &m);
        assert_eq!(transbordos(&e), vec![], "{nome}");
        so_o_rodape(&e);
        let texto = relatorio_pdf::texto(&e).unwrap();
        secoes_em_ordem(&texto);
        let mut r = serde_json::to_value(a.doc.resultado.as_ref().unwrap()).unwrap();
        let mut todos = Vec::new();
        textos_de_numero(&mut r, "", &mut todos, &mut |_: &str, _: &str| None);
        assert!(todos.len() > 30, "{nome}: {}", todos.len());
        for (c, t) in &todos {
            assert!(nao_sai_t(c, &a.doc) || aparece(&texto, t), "{nome}: {c} = {t:?} não aparece");
        }
        let seis = sem_espacos_nem_hifen(secao(&texto, " 6 Avisos e ressalvas ", " 7 Identificação "));
        for c in codigos {
            assert!(seis.contains(&sem_espacos_nem_hifen(avisos::texto_pdf_no_modelo(c, Some(&m.id)))), "{nome}: {c}");
        }
        // fecho F4 (pendência 6): cada modelo com o seu texto de `atrito_transversal`
        let (deste, do_outro) = if m.id == modelos::curva::ID { (avisos::ATRITO_TRANSVERSAL_NA_CURVA, avisos::texto_pdf(codigo::ATRITO_TRANSVERSAL)) } else { (avisos::texto_pdf(codigo::ATRITO_TRANSVERSAL), avisos::ATRITO_TRANSVERSAL_NA_CURVA) };
        assert!(seis.contains(&sem_espacos_nem_hifen(deste)) && !seis.contains(&sem_espacos_nem_hifen(do_outro)), "{nome}");
        // fecho F4 (leve 10): o "v_c" da curva com o índice composto (no texto do PDF, "vc")
        for p in &a.doc.resultado.as_ref().unwrap().cenarios[0].memoria {
            assert!(sem_espacos(&texto).contains(&sem_espacos(&format!("{} {}", p.descricao, p.expressao.replace("v_c", "vc")))), "{nome}: {}", p.descricao);
        }
        let quatro = secao(&texto, " 4 Memória de cálculo ", " 5 Incerteza ");
        assert!(!quatro.contains("v_c"), "{nome}: {quatro}");
        if m.id == modelos::curva::ID {
            assert!(sem_espacos(quatro).contains(&sem_espacos("vc [km/h] = 3,6·vc [m/s]")), "{quatro}");
        }
        assert!(texto.contains(&a.doc.resultado.as_ref().unwrap().conclusao));
        for p in PROIBIDAS.iter().chain(&["culpado", "comprovado", "causou"]) {
            assert!(!tem_palavra(&texto, p), "{nome}: {p}");
        }
    }
    // a curva: sem tabela por estação (a seção 1: `guin_secao_1_nome_da_saida_por_extenso`)
    let texto = relatorio_pdf::texto(&entrada_g(&aberto_curva(), &modelo_curva())).unwrap();
    assert!(!texto.contains("Estação"));
}

/// Revisão R5: na guinada e na curva o endereço de cada referência é um link para o endereço inteiro (o texto
/// partido em linhas continua apontando para o mesmo endereço); os outros modelos seguem sem link.
#[test]
fn guin_referencias_com_link() {
    for (a, m) in [(guin_com_memoria(), modelo_guin()), (aberto_curva(), modelo_curva())] {
        let s = gerar(&a, &m, &ident(), momento()).unwrap();
        assert!(s.avisos.is_empty(), "{:?}", s.avisos);
        let urls: Vec<&str> = m.referencias.iter().filter_map(|r| r.url.as_deref()).collect();
        assert!(!urls.is_empty());
        for u in urls {
            // a cadeia do PDF escapa os parênteses
            let u_pdf = u.replace('(', "\\(").replace(')', "\\)");
            assert!(contem(&s.pdf, format!("/URI/URI({u_pdf})").as_bytes()), "{u}");
        }
    }
    for (a, m) in [(aberto(), modelo()), (aberto_trechos(), modelo_trechos()), (aberto_mom(), modelo_mom())] {
        assert!(!contem(&gerar(&a, &m, &ident(), momento()).unwrap().pdf, b"/URI"), "{}", m.id);
    }
}

/// Revisão R5: a seção 1 da guinada e da curva dá o nome da saída por extenso, com o intervalo de abrangência ("crítica
/// 98,8 km/h · 95,3–102,4", o destaque da lista, se leria como a velocidade do veículo); sem incerteza, só o valor. A
/// lista segue com o seu destaque; nos outros modelos a seção 1 é a da lista.
#[test]
fn guin_secao_1_nome_da_saida_por_extenso() {
    let um = |a: &CalculoAberto, m: &DescricaoModelo| {
        let t = relatorio_pdf::texto(&entrada_g(a, m)).unwrap();
        sem_espacos(secao(&t, " 1 Pergunta e conclusão ", " 2 Entradas "))
    };
    let intervalo = ": 98,8 km/h, intervalo de abrangência de 95 % de 95,3 km/h a 102,4 km/h";
    let sem_inc = |mut a: CalculoAberto| {
        for s in a.doc.resultado.as_mut().unwrap().cenarios[0].saidas.iter_mut() {
            s.desvio.v = 0.0;
        }
        a
    };
    for (a, m, rotulo) in [(aberto_curva(), modelo_curva(), "Velocidade crítica da curva"), (guin_com_memoria(), modelo_guin(), "Velocidade no início da marca")] {
        let d = dados(&a, &m, &ident(), momento()).unwrap();
        assert_eq!(d["destaque"], format!("{rotulo}{intervalo}"));
        assert!(um(&a, &m).starts_with(&sem_espacos(&format!("1 Pergunta e conclusão Qual era a velocidade? {rotulo}{intervalo} Admitidas"))), "{}", um(&a, &m));
        assert!(!um(&a, &m).contains(&sem_espacos("98,8 km/h · 95,3–102,4")));
        let fixo = sem_inc(a.clone());
        assert_eq!(dados(&fixo, &m, &ident(), momento()).unwrap()["destaque"], format!("{rotulo}: 98,8 km/h"));
        assert!(um(&fixo, &m).starts_with(&sem_espacos(&format!("1 Pergunta e conclusão Qual era a velocidade? {rotulo}: 98,8 km/h Admitidas"))));
    }
    // a lista não muda (calculo::destaque é de outro pacote)
    assert_eq!(calculo::destaque(aberto_curva().doc.resultado.as_ref().unwrap(), &modelo_curva()).unwrap(), "crítica 98,8 km/h · 95,3–102,4");
    // os outros modelos: o destaque da lista
    for (a, m) in [(aberto(), modelo()), (aberto_trechos(), modelo_trechos())] {
        let d = dados(&a, &m, &ident(), momento()).unwrap();
        assert_eq!(d["destaque"], calculo::destaque(a.doc.resultado.as_ref().unwrap(), &m).unwrap());
    }
}

/// Página, com 1 e com 6 estações, em toda altura (a conclusão mais longa empurra tudo): nada fora da margem nem da
/// folha; cada cabeçalho de estação na página da primeira entrada dela (nenhum título sozinho no pé da página); as
/// duas tabelas por estação inteiras na página do título; cada passo da memória com a descrição e a fórmula juntas.
#[test]
fn guin_uma_e_seis_estacoes_sem_nada_partido() {
    let m = modelo_guin();
    let mut partidos = Vec::new();
    for n in [1u32, 6] {
        let a = guin_estacoes(n);
        let base = &a.doc.resultado.as_ref().unwrap().cenarios[0];
        assert_eq!(base.saidas.len(), 1 + 2 * n as usize);
        let cab = |k: u32| if k == 1 { "Estação 1 · início da marca".to_string() } else { format!("Estação {k}") };
        let mut juntos: Vec<Vec<String>> = (1..=n).map(|k| vec![cab(k), format!("Entrada Corda · Estação {k} (")]).collect();
        for (rotulo, chave) in [("Raio da trajetória", "r"), ("Velocidade na estação", "v_e")] {
            let mut t = vec![format!("Monte Carlo · {rotulo} ("), "P2,5 P5 P25 P75 P95 P97,5".to_string()];
            for s in base.saidas.iter().filter(|s| s.chave == chave) {
                t.push(format!("{rotulo} · Estação {} {}", s.item + 1, formato::com_unidade(&s.central.t, s.unidade)));
                t.push(format!("{rotulo} · Estação {} {}", s.item + 1, s.percentis.p2_5.t));
            }
            juntos.push(t);
        }
        juntos.push(vec![" 3 Método ".into(), "Guinada · marca de pneu, versão 1".into(), "𝑣 = 𝑣 1".into()]);
        let s = gerar(&a, &m, &ident(), momento()).unwrap();
        assert!(s.avisos.is_empty(), "{n}: {:?}", s.avisos);
        let texto = relatorio_pdf::texto(&entrada_g(&a, &m)).unwrap();
        assert_eq!(texto.matches("Estação 1 · início da marca").count(), 1);
        if n == 1 {
            assert!(sem_espacos_nem_hifen(&texto).contains(&sem_espacos_nem_hifen(avisos::texto_pdf(codigo::UMA_ESTACAO))));
        }
        for i in 0..=12 {
            let mut b = a.clone();
            let r = b.doc.resultado.as_mut().unwrap();
            r.conclusao = format!("{} {}", r.conclusao, "acréscimo ".repeat(25 * i));
            let e = entrada_g(&b, &m);
            let pags: Vec<String> = paginas(&relatorio_pdf::texto(&e).unwrap()).iter().map(|p| sem_espacos(p)).collect();
            for j in &juntos {
                if !pags.iter().any(|p| j.iter().all(|x| p.contains(&sem_espacos(x)))) {
                    partidos.push((n, i, j[0].clone()));
                }
            }
            for p in &base.memoria {
                let alvo = sem_espacos(&format!("{} {}", p.descricao, p.expressao));
                if !pags.iter().any(|x| x.contains(&alvo)) {
                    partidos.push((n, i, p.descricao.clone()));
                }
            }
            if i % 4 == 0 {
                assert_eq!(transbordos(&e), vec![], "{n} estações, {i}");
                so_o_rodape(&e);
            }
        }
    }
    assert_eq!(partidos, vec![]);
}

/// Grava os PDFs da F4 para olhar (só com `SICRO_R5_PDFS=<pasta>`; sem ela, nada).
#[test]
fn guin_gravar_pdfs_para_olhar() {
    let Ok(pasta) = std::env::var("SICRO_R5_PDFS") else { return };
    let pasta = Path::new(&pasta);
    std::fs::create_dir_all(pasta).unwrap();
    let mut cm = guin_com_memoria();
    let r = resumo_mut(&mut cm, "m", 1);
    (r.unidade, r.central.v, r.central.t, r.incerteza_padrao.t) = (Unidade::Cm, 60.0, "60,0".into(), "1,3".into());
    cm.doc.entradas.iter_mut().find(|e| e.chave == "m" && e.item == 1).unwrap().unidade = Unidade::Cm;
    let casos: Vec<(&str, CalculoAberto, DescricaoModelo)> = vec![
        ("guin-fixture", guin_com_memoria(), modelo_guin()),
        ("guin-1-estacao", guin_estacoes(1), modelo_guin()),
        ("guin-6-estacoes", guin_estacoes(6), modelo_guin()),
        ("guin-flecha-cm-para-fora", com_superelevacao(cm, Unidade::RampaPct, -4.0, "−4,0"), modelo_guin()),
        ("curva", aberto_curva(), modelo_curva()),
    ];
    for (nome, a, m) in casos {
        let s = gerar(&a, &m, &ident(), momento()).unwrap();
        assert!(s.avisos.is_empty(), "{nome}: {:?}", s.avisos);
        std::fs::write(pasta.join(format!("{nome}.pdf")), &s.pdf).unwrap();
        std::fs::write(pasta.join(format!("{nome}.txt")), relatorio_pdf::texto(&entrada_g(&a, &m)).unwrap()).unwrap();
    }
}

/// Fecho F4 (L3): a fixture pelo motor de verdade (M5): PDF/A sem aviso, seções, cada texto de número, cada passo da
/// memória (descrição e resultado) e nada fora da margem; os cabeçalhos das estações e os dois blocos por estação.
#[test]
fn fecho_guinada_numeros_de_um_resultado_de_verdade() {
    fecho_f4_pelo_motor(aberto_guin(), &["Estação 1 · início da marca", "Estação 2", "Monte Carlo · Raio da trajetória (m)", "Monte Carlo · Velocidade na estação (km/h)"]);
}

/// Fecho F4 (L3): a curva montada da fixture pelo motor de verdade (M6), com o mesmo conferido.
#[test]
fn fecho_curva_numeros_de_um_resultado_de_verdade() {
    fecho_f4_pelo_motor(aberto_curva(), &["Velocidade crítica da curva"]);
}

fn fecho_f4_pelo_motor(mut a: CalculoAberto, uma_vez: &[&str]) {
    use crate::models::reconstrucao::Biblioteca;
    let bib = Biblioteca { versao: "teste".into(), entradas: vec![] };
    let ctx = calculo::Contexto { biblioteca: &bib, versao_sicro: "6.4.0" };
    let pedido = calculo::PedidoCalculo { modelo_id: &a.doc.modelo_id, modelo_versao: 1, entradas: &a.doc.entradas, cenarios: &[], config: &a.doc.config };
    let c = calculo::calcular(&pedido, &ctx).unwrap();
    assert_eq!(c.estado, EstadoCalculo::Calculado);
    a.doc.resultado = c.resultado;
    let desc = modelos::atual(&a.doc.modelo_id).unwrap().descricao();
    let s = gerar(&a, &desc, &ident(), momento()).unwrap();
    assert!(s.avisos.is_empty(), "{:?}", s.avisos);
    let e = entrada(&a, &desc, &ident(), momento(), false).unwrap();
    let texto = relatorio_pdf::texto(&e).unwrap();
    secoes_em_ordem(&texto);
    let mut r = serde_json::to_value(a.doc.resultado.as_ref().unwrap()).unwrap();
    let mut todos = Vec::new();
    textos_de_numero(&mut r, "", &mut todos, &mut |_: &str, _: &str| None);
    for (caminho, t) in &todos {
        assert!(nao_sai_t(caminho, &a.doc) || aparece(&texto, t), "{caminho} = {t:?}");
    }
    let base = &a.doc.resultado.as_ref().unwrap().cenarios[0];
    assert!(!base.memoria.is_empty());
    for p in &base.memoria {
        assert!(sem_espacos(&texto).contains(&sem_espacos(&p.descricao)), "{}", p.descricao);
        assert!(sem_espacos(&texto).contains(&sem_espacos(&p.resultado)), "{}", p.resultado);
    }
    assert_eq!(transbordos(&e), vec![]);
    so_o_rodape(&e);
    for k in uma_vez {
        assert!(texto.contains(k), "{k}");
    }
    assert!(texto.contains("(caída para dentro da curva)"));
}

/// Verificação final F4 (leve 11): na seção 1 da guinada e da curva, "km/h" não fica sozinho numa linha (o número e a
/// unidade quebram juntos). Na fixture, sem a caixa, a linha do destaque quebrava antes de "km/h".
#[test]
fn vf_secao_1_sem_km_h_sozinho_na_linha() {
    for (a, m) in [(aberto_guin(), modelo_guin()), (aberto_curva(), modelo_curva())] {
        let e = entrada_g(&a, &m);
        let ls = linhas(&e);
        let p1: Vec<String> = ls.iter().filter(|l| l.0 == 1).map(|l| l.2.split_whitespace().collect::<Vec<_>>().join(" ")).collect();
        assert!(!p1.iter().any(|t| t == "km/h" || t.starts_with("km/h ")), "{p1:?}");
        let fim = a.doc.resultado.as_ref().unwrap().cenarios[0].saidas[0].percentis.p97_5.t.clone();
        assert!(p1.iter().any(|t| t.ends_with(&format!("{fim} km/h"))), "{fim}: {p1:?}");
    }
}

/// Seção 5: o rótulo da linha das tabelas por estação cabe numa linha (com a folga de 6 pt da F1, "Velocidade na
/// estação · Estação" e o "1" na linha de baixo). Prova pela página: com os rótulos das saídas de grupo trocados por
/// um curto, as linhas de texto ficam nas mesmas alturas (nenhuma linha a mais), com 1, 2 e 6 estações.
#[test]
fn guin_rotulo_da_estacao_inteiro_nas_tabelas() {
    let m = modelo_guin();
    let mut curto = m.clone();
    for s in curto.saidas.iter_mut().filter(|s| s.grupo.is_some()) {
        s.rotulo = "X".into();
    }
    let alturas = |a: &CalculoAberto, m: &DescricaoModelo| abaixo_da_margem(&entrada_g(a, m), typst::layout::Abs::cm(29.0));
    for (n, a) in [(1, guin_estacoes(1)), (2, guin_com_memoria()), (6, guin_estacoes(6))] {
        let texto = relatorio_pdf::texto(&entrada_g(&a, &curto)).unwrap();
        assert!(texto.contains("X · Estação 1 ") && !texto.contains("Monte Carlo · Velocidade na estação"), "{n}");
        assert_eq!(alturas(&a, &m), alturas(&a, &curto), "{n} estações");
    }
}

// ---------- F5: energia de deformação e ΔV (R6) ----------

/// Grava PDF, `dados.json`, texto e avisos de cada documento da F0 à F4 numa pasta (só com `SICRO_R6_COMPARAR=<pasta>`;
/// sem ela, nada): a prova dos bytes do R6 compara com `cmp` a pasta gravada com os fontes da base e a de agora.
#[test]
fn r6_gravar_para_comparar() {
    let Ok(pasta) = std::env::var("SICRO_R6_COMPARAR") else { return };
    let pasta = Path::new(&pasta);
    std::fs::create_dir_all(pasta).unwrap();
    let mut docs = documentos_antigos();
    docs.push(("f3-mom-fixture", aberto_mom(), modelo_mom()));
    docs.push(("f3-mom-sem-incerteza", mom_sem_incerteza(), modelo_mom()));
    let mut g9 = aberto_mom();
    for (k, i, v) in [("theta_2", 0, 135.0), ("phi", 0, -20.0), ("phi", 1, 100.0)] {
        com_central(&mut g9, k, i, v);
    }
    docs.push(("f3-mom-g9", g9, modelo_mom()));
    docs.push(("f4-guin-fixture", aberto_guin(), modelo_guin()));
    docs.push(("f4-guin-memoria", guin_com_memoria(), modelo_guin()));
    docs.push(("f4-guin-1", guin_estacoes(1), modelo_guin()));
    docs.push(("f4-guin-6", guin_estacoes(6), modelo_guin()));
    docs.push(("f4-guin-menos-4", com_superelevacao(guin_com_memoria(), Unidade::RampaPct, -4.0, "−4,0"), modelo_guin()));
    docs.push(("f4-curva", aberto_curva(), modelo_curva()));
    for (nome, a, m) in docs {
        let s = gerar(&a, &m, &ident(), momento()).unwrap();
        std::fs::write(pasta.join(format!("{nome}.pdf")), &s.pdf).unwrap();
        std::fs::write(pasta.join(format!("{nome}.avisos")), format!("{:?}", s.avisos)).unwrap();
        std::fs::write(pasta.join(format!("{nome}.json")), serde_json::to_string_pretty(&dados(&a, &m, &ident(), momento()).unwrap()).unwrap()).unwrap();
        std::fs::write(pasta.join(format!("{nome}.txt")), relatorio_pdf::texto(&entrada(&a, &m, &ident(), momento(), false).unwrap()).unwrap()).unwrap();
    }
}

// Bancada: os três modelos da F5 com a conta, a memória e os avisos de (d), só para o relatório ter números de um
// motor de verdade (os modelos de verdade são do M7 e do M8; os testes `fecho_f5_*` usam os deles). A frase da energia
// é a de `conclusao` (pronta); a do ΔV (corpo do M8) é montada aqui na forma de (i).

use crate::models::reconstrucao::{CondicaoBiblioteca, EntradaBiblioteca, PassoMemoria, ProcBiblioteca, ResultadoCenario};
use crate::reconstrucao::{conclusao, mat};
use crate::reconstrucao::modelo::{ContextoAvisos, Falha, Modelo};
use crate::reconstrucao::modelos::{delta_v, energia};

struct EnergiaBancada;
struct EnsaioBancada;
struct DeltaVBancada;

/// E = (1 + tan²α)·Σ Δw·[A·(Cₖ + Cₖ₊₁)/2 + B·(Cₖ² + Cₖ·Cₖ₊₁ + Cₖ₊₁²)/6 + A²/(2B)] (contrato-f5, (c)); `cs` em m.
fn bancada_perfil(l: f64, a: f64, b: f64, alfa: f64, cs: &[f64]) -> f64 {
    let dw = l / (cs.len() - 1) as f64;
    let g = a * a / (2.0 * b);
    let mut s = 0.0;
    for k in 0..cs.len() - 1 {
        let (c0, c1) = (cs[k], cs[k + 1]);
        s += dw * (a * (c0 + c1) / 2.0 + b * (c0 * c0 + c0 * c1 + c1 * c1) / 6.0 + g);
    }
    let t = mat::tan(alfa);
    (1.0 + t * t) * s
}

fn bancada_estacoes(forma: &Forma, x: &[f64], de: usize) -> Vec<f64> {
    (0..forma.itens(energia::GRUPO) as usize).map(|k| x[forma.comum(de + k)]).collect()
}

fn passo(simbolo: &str, descricao: &str, expressao: &str, substituido: String, resultado: String, typst: String) -> PassoMemoria {
    PassoMemoria { simbolo: simbolo.into(), descricao: descricao.into(), expressao: expressao.into(), substituido, resultado, typst }
}

/// Os passos da energia de (d), com os números por `formato::memoria` entre aspas no Typst.
fn bancada_memoria_da_energia(l: f64, a: f64, b: f64, alfa: f64, m: f64, cs: &[f64], casas: &[i32]) -> Vec<PassoMemoria> {
    let f = formato::memoria;
    let sub = |k: usize| char::from_u32(0x2080 + k as u32).unwrap();
    let n = cs.len();
    let dw = l / (n - 1) as f64;
    let g = a * a / (2.0 * b);
    let mut v = vec![
        passo("Δw", "Espaçamento das estações", "Δw = L/(n − 1)", format!("Δw = {} ÷ ({n} − 1)", f(l)), format!("{} m", f(dw)), format!("Delta w = L / (n - 1) = \"{}\" / (\"{n}\" - 1) = \"{} m\"", f(l), f(dw))),
        passo("G", "Energia do limiar por largura", "G = A²/(2B)", format!("G = {}² ÷ (2 × {})", f(a), f(b)), format!("{} J/m", f(g)), format!("G = A^2 / (2 B) = \"{}\"^2 / (2 times \"{}\") = \"{} J/m\"", f(a), f(b), f(g))),
    ];
    let mut soma = 0.0;
    let (mut termos, mut termos_t, mut parcelas) = (Vec::new(), Vec::new(), Vec::new());
    for k in 0..n - 1 {
        let (c0, c1) = (cs[k], cs[k + 1]);
        let e = dw * (a * (c0 + c1) / 2.0 + b * (c0 * c0 + c0 * c1 + c1 * c1) / 6.0 + g);
        soma += e;
        let (i, j) = (sub(k + 1), sub(k + 2));
        termos.push(format!("E{i}{j}"));
        termos_t.push(format!("E_({} {})", k + 1, k + 2));
        parcelas.push(f(e));
        v.push(passo(
            &format!("E{i}{j}"),
            &format!("Energia entre as estações {} e {}", k + 1, k + 2),
            &format!("E{i}{j} = Δw·[A·(C{i} + C{j})/2 + B·(C{i}² + C{i}·C{j} + C{j}²)/6 + G]"),
            format!("E{i}{j} = {} × [{} × ({} + {})/2 + {} × ({}² + {} × {} + {}²)/6 + {}]", f(dw), f(a), f(c0), f(c1), f(b), f(c0), f(c0), f(c1), f(c1), f(g)),
            format!("{} J", f(e)),
            format!(
                "E_({} {}) = Delta w [A (C_{} + C_{}) / 2 + B (C_{}^2 + C_{} C_{} + C_{}^2) / 6 + G] = \"{}\" [\"{}\" (\"{}\" + \"{}\") / 2 + \"{}\" (\"{}\"^2 + \"{}\" times \"{}\" + \"{}\"^2) / 6 + \"{}\"] = \"{} J\"",
                k + 1, k + 2, k + 1, k + 2, k + 1, k + 1, k + 2, k + 2, f(dw), f(a), f(c0), f(c1), f(b), f(c0), f(c0), f(c1), f(c1), f(g), f(e)
            ),
        ));
    }
    let t = mat::tan(alfa);
    let e = (1.0 + t * t) * soma;
    let aspas = |xs: &[String]| xs.iter().map(|x| format!("\"{x}\"")).collect::<Vec<_>>().join(" + ");
    let (expr, sub_e, typst) = if alfa == 0.0 {
        (format!("E = {}", termos.join(" + ")), format!("E = {}", parcelas.join(" + ")), format!("E = {} = {} = \"{} J\"", termos_t.join(" + "), aspas(&parcelas), f(e)))
    } else {
        (
            format!("E = (1 + tan²α)·({})", termos.join(" + ")),
            format!("E = (1 + tan²{}) × ({})", f(alfa), parcelas.join(" + ")),
            format!("E = (1 + tan^2 alpha) ({}) = (1 + tan^2 \"{}\") ({}) = \"{} J\"", termos_t.join(" + "), f(alfa), aspas(&parcelas), f(e)),
        )
    };
    v.push(passo("E", "Energia de deformação", &expr, sub_e, format!("{} J", f(e)), typst));
    let kj = formato::arredondar(e / 1000.0, casas[energia::Y_E]);
    v.push(passo("E", "Energia de deformação", "E [kJ] = E [J] ÷ 1000", format!("E = {} ÷ 1000", f(e)), format!("{kj} kJ"), format!("E = \"{}\" / 1000 = \"{kj} kJ\"", f(e))));
    let ebs = mat::raiz(2.0 * e / m);
    v.push(passo("v_EBS", "Velocidade equivalente de barreira (EBS)", "v_EBS = √(2E/m)", format!("v_EBS = √(2 × {} ÷ {})", f(e), f(m)), format!("{} m/s", f(ebs)), format!("v_\"EBS\" = sqrt(2 E / m) = sqrt(2 times \"{}\" / \"{}\") = \"{} m/s\"", f(e), f(m), f(ebs))));
    let kmh = formato::arredondar(3.6 * ebs, casas[energia::Y_EBS]);
    v.push(passo("v_EBS", "Velocidade equivalente de barreira (EBS)", "v_EBS [km/h] = 3,6·v_EBS [m/s]", format!("v_EBS = 3,6 × {}", f(ebs)), format!("{kmh} km/h"), format!("v_\"EBS\" = \"3,6\" times \"{}\" = \"{kmh} km/h\"", f(ebs))));
    v
}

fn bancada_avisos_da_energia(forma: &Forma, alfa: f64, mais: &[&'static str]) -> Vec<Aviso> {
    let mut v: Vec<Aviso> = mais.iter().map(|c| if *c == codigo::RIGIDEZ_SEM_INCERTEZA { avisos::aviso_da_entrada(c, "a", 0) } else { avisos::aviso(c) }).collect();
    if matches!(forma.itens(energia::GRUPO), 3 | 5) {
        v.push(avisos::aviso(codigo::PERFIL_FORA_DO_PROTOCOLO));
    }
    for c in [codigo::PREMISSAS_DA_ENERGIA, codigo::EBS_NAO_E_VELOCIDADE, codigo::RESTITUICAO_IGNORADA, codigo::EXATIDAO_DO_METODO] {
        v.push(avisos::aviso(c));
    }
    if alfa != 0.0 {
        v.push(avisos::aviso(codigo::FORCA_OBLIQUA));
    }
    v
}

impl Modelo for EnergiaBancada {
    fn descricao(&self) -> DescricaoModelo {
        energia::EnergiaV1.descricao()
    }
    fn avaliar(&self, forma: &Forma, x: &[f64], y: &mut [f64]) -> std::result::Result<(), Falha> {
        use energia::*;
        let r = |i: usize| x[forma.comum(i)];
        let e = bancada_perfil(r(X_L), r(X_A), r(X_B), r(X_ALFA), &bancada_estacoes(forma, x, X_ESTACOES));
        let ebs = mat::raiz(2.0 * e / r(X_M));
        if !e.is_finite() || !ebs.is_finite() {
            return Err(Falha(avisos::falha::NAO_FINITO));
        }
        (y[Y_EBS], y[Y_E]) = (ebs, e);
        Ok(())
    }
    fn memoria(&self, forma: &Forma, x: &[f64], casas: &[i32]) -> std::result::Result<Vec<PassoMemoria>, Falha> {
        use energia::*;
        let r = |i: usize| x[forma.comum(i)];
        Ok(bancada_memoria_da_energia(r(X_L), r(X_A), r(X_B), r(X_ALFA), r(X_M), &bancada_estacoes(forma, x, X_ESTACOES), casas))
    }
    fn avisos(&self, forma: &Forma, ctx: &ContextoAvisos) -> Vec<Aviso> {
        bancada_avisos_da_energia(forma, ctx.centrais[energia::X_ALFA], &[codigo::RIGIDEZ_SEM_INCERTEZA])
    }
    fn entradas_sem_incerteza(&self) -> &'static [&'static str] {
        &["a", "b"]
    }
}

/// A e B do ensaio, na mesma avaliação (`None`: b₀ não menor que a velocidade do ensaio).
fn bancada_ensaio(forma: &Forma, x: &[f64]) -> Option<(f64, f64, f64)> {
    use energia::*;
    let r = |i: usize| x[forma.comum(i)];
    let b1 = (r(XE_VT) - r(XE_B0)) / r(XE_CT);
    (b1 > 0.0).then(|| (b1, r(XE_MT) * r(XE_B0) * b1 / r(XE_LT), r(XE_MT) * b1 * b1 / r(XE_LT)))
}

impl Modelo for EnsaioBancada {
    fn descricao(&self) -> DescricaoModelo {
        energia::EnergiaEnsaioV1.descricao()
    }
    fn avaliar(&self, forma: &Forma, x: &[f64], y: &mut [f64]) -> std::result::Result<(), Falha> {
        use energia::*;
        let r = |i: usize| x[forma.comum(i)];
        let (_, a, b) = bancada_ensaio(forma, x).ok_or(Falha(avisos::falha::LIMIAR_ACIMA_DO_ENSAIO))?;
        let e = bancada_perfil(r(XE_L), a, b, r(XE_ALFA), &bancada_estacoes(forma, x, XE_ESTACOES));
        let ebs = mat::raiz(2.0 * e / r(XE_M));
        if !e.is_finite() || !ebs.is_finite() {
            return Err(Falha(avisos::falha::NAO_FINITO));
        }
        (y[Y_EBS], y[Y_E], y[Y_A], y[Y_B]) = (ebs, e, a, b);
        Ok(())
    }
    fn memoria(&self, forma: &Forma, x: &[f64], casas: &[i32]) -> std::result::Result<Vec<PassoMemoria>, Falha> {
        use energia::*;
        let f = formato::memoria;
        let r = |i: usize| x[forma.comum(i)];
        let (b1, a, b) = bancada_ensaio(forma, x).ok_or(Falha(avisos::falha::LIMIAR_ACIMA_DO_ENSAIO))?;
        let mut v = vec![
            passo("b₁", "Inclinação da reta de Campbell", "b₁ = (v_t − b₀)/C_t", format!("b₁ = ({} − {}) ÷ {}", f(r(XE_VT)), f(r(XE_B0)), f(r(XE_CT))), format!("{} 1/s", f(b1)), format!("b_1 = (v_t - b_0) / C_t = (\"{}\" - \"{}\") / \"{}\" = \"{} 1/s\"", f(r(XE_VT)), f(r(XE_B0)), f(r(XE_CT)), f(b1))),
            passo("A", "Rigidez A", "A = m_t·b₀·b₁/L_t", format!("A = {} × {} × {} ÷ {}", f(r(XE_MT)), f(r(XE_B0)), f(b1), f(r(XE_LT))), format!("{} N/m", f(a)), format!("A = m_t b_0 b_1 / L_t = \"{}\" times \"{}\" times \"{}\" / \"{}\" = \"{} N/m\"", f(r(XE_MT)), f(r(XE_B0)), f(b1), f(r(XE_LT)), f(a))),
            passo("B", "Rigidez B", "B = m_t·b₁²/L_t", format!("B = {} × {}² ÷ {}", f(r(XE_MT)), f(b1), f(r(XE_LT))), format!("{} N/m²", f(b)), format!("B = m_t b_1^2 / L_t = \"{}\" times \"{}\"^2 / \"{}\" = \"{} N/m²\"", f(r(XE_MT)), f(b1), f(r(XE_LT)), f(b))),
        ];
        v.extend(bancada_memoria_da_energia(r(XE_L), a, b, r(XE_ALFA), r(XE_M), &bancada_estacoes(forma, x, XE_ESTACOES), casas));
        Ok(v)
    }
    fn avisos(&self, forma: &Forma, ctx: &ContextoAvisos) -> Vec<Aviso> {
        bancada_avisos_da_energia(forma, ctx.centrais[energia::XE_ALFA], &[codigo::RIGIDEZ_DO_ENSAIO])
    }
}

impl Modelo for DeltaVBancada {
    fn descricao(&self) -> DescricaoModelo {
        delta_v::DeltaVV1.descricao()
    }
    fn avaliar(&self, forma: &Forma, x: &[f64], y: &mut [f64]) -> std::result::Result<(), Falha> {
        use delta_v::*;
        let r = |i: usize| x[forma.comum(i)];
        let et = r(X_E1) + r(X_E2);
        if et <= 0.0 {
            return Err(Falha(avisos::falha::ENERGIA_NAO_POSITIVA));
        }
        let s = r(X_M1) + r(X_M2);
        y[Y_DV1] = mat::raiz(2.0 * et * r(X_M2) / (r(X_M1) * s));
        y[Y_DV2] = mat::raiz(2.0 * et * r(X_M1) / (r(X_M2) * s));
        Ok(())
    }
    fn memoria(&self, forma: &Forma, x: &[f64], casas: &[i32]) -> std::result::Result<Vec<PassoMemoria>, Falha> {
        use delta_v::*;
        let f = formato::memoria;
        let r = |i: usize| x[forma.comum(i)];
        let (e1, m1, e2, m2) = (r(X_E1), r(X_M1), r(X_E2), r(X_M2));
        let et = e1 + e2;
        let mut v = vec![passo("E", "Energia de deformação total", "E = E₁ + E₂", format!("E = {} + {}", f(e1), f(e2)), format!("{} J", f(et)), format!("E = E_1 + E_2 = \"{}\" + \"{}\" = \"{} J\"", f(e1), f(e2), f(et)))];
        for (k, (ma, mb)) in [(m1, m2), (m2, m1)].into_iter().enumerate() {
            let i = k + 1;
            let s = char::from_u32(0x2080 + i as u32).unwrap();
            let (sa, sb) = (i, 3 - i);
            let dv = mat::raiz(2.0 * et * mb / (ma * (m1 + m2)));
            let rotulo = format!("Variação de velocidade (ΔV) · Veículo {i}");
            v.push(passo(
                &format!("ΔV{s}"),
                &rotulo,
                &format!("ΔV{s} = √(2·E·m{}/(m{s}·(m₁ + m₂)))", char::from_u32(0x2080 + sb as u32).unwrap()),
                format!("ΔV{s} = √(2 × {} × {} ÷ ({} × ({} + {})))", f(et), f(mb), f(ma), f(m1), f(m2)),
                format!("{} m/s", f(dv)),
                format!("Delta V_{sa} = sqrt((2 E m_{sb}) / (m_{sa} (m_1 + m_2))) = sqrt((2 times \"{}\" times \"{}\") / (\"{}\" times (\"{}\" + \"{}\"))) = \"{} m/s\"", f(et), f(mb), f(ma), f(m1), f(m2), f(dv)),
            ));
            let kmh = formato::arredondar(3.6 * dv, casas[forma.saida("dv", k as u32).unwrap()]);
            v.push(passo(&format!("ΔV{s}"), &rotulo, &format!("ΔV{s} [km/h] = 3,6·ΔV{s} [m/s]"), format!("ΔV{s} = 3,6 × {}", f(dv)), format!("{kmh} km/h"), format!("Delta V_{sa} = \"3,6\" times \"{}\" = \"{kmh} km/h\"", f(dv))));
        }
        Ok(v)
    }
    fn avisos(&self, _forma: &Forma, _ctx: &ContextoAvisos) -> Vec<Aviso> {
        [codigo::COLISAO_CENTRAL, codigo::RESTITUICAO_IGNORADA, codigo::DV_NAO_E_VELOCIDADE, codigo::EXATIDAO_DO_METODO].into_iter().map(avisos::aviso).collect()
    }
}

fn achar_bancada(id: &str, versao: u32) -> Option<&'static dyn Modelo> {
    match id {
        energia::ID => Some(&EnergiaBancada),
        energia::ID_ENSAIO => Some(&EnsaioBancada),
        delta_v::ID => Some(&DeltaVBancada),
        _ => modelos::achar(id, versao),
    }
}

/// O documento calculado pelo motor com `achar` (a bancada ou o registro de verdade); sem as orações do M8, a frase
/// do ΔV montada na forma de (i).
fn calculado_com(mut doc: CalculoDoc, achar: calculo::Achar) -> CalculoAberto {
    use crate::models::reconstrucao::Biblioteca;
    let bib = Biblioteca { versao: "teste".into(), entradas: vec![] };
    let ctx = calculo::Contexto { biblioteca: &bib, versao_sicro: "6.4.0" };
    let pedido = calculo::PedidoCalculo { modelo_id: &doc.modelo_id, modelo_versao: doc.modelo_versao, entradas: &doc.entradas, cenarios: &[], config: &doc.config };
    let c = calculo::calcular_com(&pedido, &ctx, achar, crate::reconstrucao::motor::resolver).unwrap();
    assert_eq!(c.estado, EstadoCalculo::Calculado, "{:?}", c.problemas);
    (doc.estado, doc.resultado) = (c.estado, c.resultado);
    let r = doc.resultado.as_mut().unwrap();
    if doc.modelo_id == delta_v::ID && r.conclusao.is_empty() {
        r.conclusao = frase_dv_bancada(&r.cenarios[0], r.n);
    }
    // F5 (M7): `rigidez_da_frota` vem de `calculo::avisos_do_resultado` quando A ou B é da biblioteca
    if doc.modelo_id == energia::ID && doc.entradas.iter().any(|e| matches!(e.procedencia, Procedencia::Biblioteca(_))) && !r.avisos.iter().any(|a| a.codigo == codigo::RIGIDEZ_DA_FROTA) {
        r.avisos.push(avisos::aviso(codigo::RIGIDEZ_DA_FROTA));
    }
    CalculoAberto { doc, origens: vec![], avisos: vec![] }
}

/// A frase do ΔV de (i) (formas 3 e 4), com as orações da crítica, para a bancada.
fn frase_dv_bancada(base: &ResultadoCenario, n: u32) -> String {
    let dv: Vec<&ResultadoSaida> = base.saidas.iter().filter(|s| s.chave == "dv").collect();
    let c = |s: &ResultadoSaida| formato::com_unidade(&s.central.t, s.unidade);
    let lo = |s: &ResultadoSaida| formato::com_unidade(&s.percentis.p2_5.t, s.unidade);
    let hi = |s: &ResultadoSaida| formato::com_unidade(&s.percentis.p97_5.t, s.unidade);
    let mut f = if dv[0].desvio.v > 0.0 {
        format!(
            "Admitidas as entradas e as distribuições do relatório de cálculo anexo, tratadas como independentes, {}, estima-se a variação de velocidade do veículo 1 na colisão em {}, com intervalo de abrangência de 95 % de {} a {}, e a do veículo 2 em {}, com intervalo de {} a {} (simulação de Monte Carlo, {} iterações).",
            conclusao::PREMISSA_DELTA_V,
            c(dv[0]),
            lo(dv[0]),
            hi(dv[0]),
            c(dv[1]),
            lo(dv[1]),
            hi(dv[1]),
            formato::inteiro(u64::from(n))
        )
    } else {
        format!(
            "Admitidos os valores do relatório de cálculo anexo, sem incerteza informada, {}, calcula-se a variação de velocidade do veículo 1 na colisão em {}, e a do veículo 2 em {}.",
            conclusao::PREMISSA_DELTA_V,
            c(dv[0]),
            c(dv[1])
        )
    };
    f.push_str(conclusao::DELTA_V_NAO_E_VELOCIDADE);
    if dv[0].desvio.v > 0.0 {
        f.push_str(conclusao::INTERVALOS_DEPENDENTES);
    }
    f.push_str(conclusao::RESULTADOS_SEM_METODO);
    f
}

fn modelo_f5(id: &str) -> DescricaoModelo {
    modelos::atual(id).unwrap().descricao()
}

fn entrada_f5(a: &CalculoAberto) -> Entrada {
    entrada(a, &modelo_f5(&a.doc.modelo_id), &ident(), momento(), false).unwrap()
}

fn texto_f5(a: &CalculoAberto) -> String {
    relatorio_pdf::texto(&entrada_f5(a)).unwrap()
}

fn dados_f5(a: &CalculoAberto) -> Value {
    dados(a, &modelo_f5(&a.doc.modelo_id), &ident(), momento()).unwrap()
}

/// Os esmagamentos de EN1 (cm), os primeiros `n`; com 2, as pontas 10 e 30 cm.
fn esmagamentos(n: usize) -> Vec<f64> {
    let en1 = [10.0, 20.0, 30.0, 25.0, 15.0, 5.0];
    if n == 2 { vec![10.0, 30.0] } else { en1[..n].to_vec() }
}

/// As estações do documento trocadas por `cs` (normais de desvio 1 na unidade `u`; a fonte da fixture).
fn com_estacoes(mut d: CalculoDoc, cs: &[f64], u: Unidade) -> CalculoDoc {
    let molde = d.entradas.iter().find(|e| e.chave == "c").unwrap().clone();
    d.entradas.retain(|e| e.chave != "c");
    let desvio = if u == Unidade::M { 0.01 } else { 1.0 };
    for (k, c) in cs.iter().enumerate() {
        let mut e = molde.clone();
        (e.item, e.unidade, e.distribuicao) = (k as u32, u, Distribuicao::Normal { media: *c, desvio, min: None, max: None });
        d.entradas.push(e);
    }
    d
}

/// A energia da fixture (EN1: A 50 kN/m e B 500 kN/m² informados, 1,60 m, 1300 kg) com `n` estações.
fn en_doc(n: usize) -> CalculoDoc {
    com_estacoes(fixture("f5-energia-forma.json"), &esmagamentos(n), Unidade::Cm)
}

fn en(n: usize) -> CalculoAberto {
    calculado_com(en_doc(n), achar_bancada)
}

/// A e B de outra unidade, informados.
fn com_rigidez(mut d: CalculoDoc, (ua, a): (Unidade, f64), (ub, b): (Unidade, f64)) -> CalculoDoc {
    for e in d.entradas.iter_mut() {
        match e.chave.as_str() {
            "a" => (e.unidade, e.distribuicao) = (ua, Distribuicao::Fixo { valor: a }),
            "b" => (e.unidade, e.distribuicao) = (ub, Distribuicao::Fixo { valor: b }),
            _ => {}
        }
    }
    d
}

/// O caso de Hicks (1993, p. 64) em lb/in e lb/in² (EHf: 288,2 e 66,3).
fn en_lb() -> CalculoAberto {
    calculado_com(com_rigidez(en_doc(6), (Unidade::LbIn, 288.2), (Unidade::LbIn2, 66.3)), achar_bancada)
}

/// Um par da biblioteca (Hicks 1993, Tab. 1, frente, classe 2: 259,4 lb/in e 43,2 lb/in²), na forma de (h); a biblioteca
/// de verdade é do B4.
fn par_da_biblioteca() -> [ProcBiblioteca; 2] {
    let entrada_bib = |sufixo: &str, grandeza: &str, rotulo: &str, unidade: Unidade, valor: f64| ProcBiblioteca {
        versao: "2027.02".into(),
        entrada: EntradaBiblioteca {
            id: format!("hicks1993_t1_frente_c2_{sufixo}"),
            grandeza: grandeza.into(),
            rotulo: rotulo.into(),
            condicao: vec![
                CondicaoBiblioteca { chave: "tabela".into(), valor: "Tab. 1 (Hicks, 1993, p. 57)".into() },
                CondicaoBiblioteca { chave: "setor".into(), valor: "frente".into() },
                CondicaoBiblioteca { chave: "classe".into(), valor: "classe 2 · entre-eixos 94,8–101,6 in (2408–2581 mm)".into() },
            ],
            unidade,
            distribuicao: Distribuicao::Fixo { valor },
            fonte: energia::referencia_hicks(),
            conferencia: NivelConferencia::SecundariaAberta,
            conferido_em: "p. 57, Tabela 1, linha A (B), coluna da classe 2; lida na página renderizada do PDF".into(),
            observacao: "Veículos americanos de 1970 a 1984; b₀ não informado na fonte; A e B promediados em separado (Hicks, 1993, p. 54).".into(),
            conjunto: Some("hicks1993_t1_frente_c2".into()),
        },
    };
    [
        entrada_bib("a", energia::BIB_RIGIDEZ_A, "Tab. 1 · frente · classe 2 · A", Unidade::LbIn, 259.4),
        entrada_bib("b", energia::BIB_RIGIDEZ_B, "Tab. 1 · frente · classe 2 · B", Unidade::LbIn2, 43.2),
    ]
}

fn en_bib_doc(n: usize, alfa_grau: f64) -> CalculoDoc {
    let [pa, pb] = par_da_biblioteca();
    let mut d = com_rigidez(en_doc(n), (Unidade::LbIn, 259.4), (Unidade::LbIn2, 43.2));
    for e in d.entradas.iter_mut() {
        match e.chave.as_str() {
            "a" => e.procedencia = Procedencia::Biblioteca(pa.clone()),
            "b" => e.procedencia = Procedencia::Biblioteca(pb.clone()),
            "alfa" if alfa_grau != 0.0 => {
                e.distribuicao = Distribuicao::Fixo { valor: alfa_grau };
                e.procedencia = Procedencia::Informado(crate::models::reconstrucao::ProcInformado { fonte: "direção do dano no croqui".into() });
            }
            _ => {}
        }
    }
    d
}

fn en_bib(n: usize, alfa_grau: f64) -> CalculoAberto {
    calculado_com(en_bib_doc(n, alfa_grau), achar_bancada)
}

fn ensaio_doc(n: usize) -> CalculoDoc {
    let d: CalculoDoc = fixture("f5-energia-ensaio-forma.json");
    if n == 4 { d } else { com_estacoes(d, &[30.0, 35.0, 40.0, 30.0, 35.0, 30.0][..n], Unidade::Cm) }
}

fn ensaio() -> CalculoAberto {
    calculado_com(ensaio_doc(4), achar_bancada)
}

fn dv() -> CalculoAberto {
    calculado_com(fixture("f5-delta-v-forma.json"), achar_bancada)
}

/// Toda entrada no central, fixa (o documento sem incerteza: forma 4 da frase).
fn sem_incerteza_doc(mut d: CalculoDoc) -> CalculoDoc {
    for e in d.entradas.iter_mut() {
        let c = match e.distribuicao {
            Distribuicao::Normal { media, .. } => media,
            Distribuicao::Uniforme { min, max } => (min + max) / 2.0,
            _ => continue,
        };
        e.distribuicao = Distribuicao::Fixo { valor: c };
    }
    d
}

fn principal_de<'a>(a: &'a CalculoAberto, chave: &str, item: u32) -> &'a ResultadoSaida {
    a.doc.resultado.as_ref().unwrap().cenarios[0].saidas.iter().find(|s| s.chave == chave && s.item == item).unwrap()
}

/// A bancada confere com os casos de (d) (contrato-f5): EN1 (E 36 733,3333333 J; EBS 27,0630034151 km/h), EHf em lb/in
/// (E 271 744,30 J com o perfil de Hicks; aqui com o perfil de EN1: a conta por fora, abaixo) e o ΔV da fixture (DV com
/// 87,6 e 36,7 kJ, 1250 e 1300 kg: ΔV₁ = √(2·124 300·1300/(1250·2550)) m/s). O relatório não calcula: isto só prova que
/// os números dos PDFs abaixo são os de (d).
#[test]
fn r6_bancada_confere_com_os_casos_de_ouro() {
    let a = en(6);
    let (ebs, e) = (principal_de(&a, "ebs", 0), principal_de(&a, "e", 0));
    assert!((ebs.central.v - 27.0630034151).abs() < 1e-9 && (e.central.v - 36.7333333333).abs() < 1e-9, "{} {}", ebs.central.v, e.central.v);
    // casas pela incerteza: a EBS e a energia de EN1 com as incertezas da fixture
    assert_eq!((ebs.central.t.as_str(), e.central.t.as_str()), ("27,06", "36,7"));
    // EN1 em lb/in: A 288,2 lb/in = 50 471,554 N/m, B 66,3 lb/in² = 457 122,408 N/m² (fatores exatos de (c))
    let (a_si, b_si) = (288.2 * 4.4482216152605 / 0.0254, 66.3 * 4.4482216152605 / 0.0254 / 0.0254);
    let cs = [0.10, 0.20, 0.30, 0.25, 0.15, 0.05];
    let dw = 1.6 / 5.0;
    let e_lb: f64 = (0..5).map(|k| dw * (a_si * (cs[k] + cs[k + 1]) / 2.0 + b_si * (cs[k] * cs[k] + cs[k] * cs[k + 1] + cs[k + 1] * cs[k + 1]) / 6.0 + a_si * a_si / (2.0 * b_si))).sum();
    let lb = en_lb();
    assert!((principal_de(&lb, "e", 0).central.v - e_lb / 1000.0).abs() < 1e-9);
    let d = dv();
    let dv1 = (2.0 * 124_300.0 * 1300.0 / (1250.0 * 2550.0f64)).sqrt() * 3.6;
    let dv2 = (2.0 * 124_300.0 * 1250.0 / (1300.0 * 2550.0f64)).sqrt() * 3.6;
    assert!((principal_de(&d, "dv", 0).central.v - dv1).abs() < 1e-9 && (principal_de(&d, "dv", 1).central.v - dv2).abs() < 1e-9);
    // o ensaio da fixture: b₀ central 8,5 km/h; EBS 42,7778 km/h (contrato-f5 (d), "ponta a ponta", script 10)
    assert!((principal_de(&ensaio(), "ebs", 0).central.v - 42.7778).abs() < 5e-5);
}

/// Aceite (k): a seção 1 diz o nome da saída por extenso, com o intervalo ("Velocidade equivalente de barreira (EBS): …",
/// e no ΔV as duas linhas "Variação de velocidade (ΔV) · Veículo k: …", como o momentum), nunca só o número (o destaque da
/// lista, "EBS 27,1 km/h · …"); depois, a frase inteira, que termina com a oração do que o resultado não inclui; sem
/// incerteza, só o valor.
#[test]
fn r6_secao_1_nome_por_extenso_e_frase_inteira() {
    let um = |a: &CalculoAberto| sem_espacos(secao(&texto_f5(a), " 1 Pergunta e conclusão ", " 2 Entradas ")).to_string();
    let pergunta = "1 Pergunta e conclusão Qual foi a severidade do impacto?";
    let com_intervalo = |s: &ResultadoSaida| format!(
        "{}, intervalo de abrangência de 95 % de {} a {}",
        formato::com_unidade(&s.central.t, s.unidade),
        formato::com_unidade(&s.percentis.p2_5.t, s.unidade),
        formato::com_unidade(&s.percentis.p97_5.t, s.unidade)
    );
    for (a, oracao) in [(en(6), conclusao::RESULTADO_SEM_RIGIDEZ), (en_bib(6, 0.0), conclusao::RESULTADO_SEM_RIGIDEZ), (ensaio(), conclusao::RESULTADO_SEM_ENSAIO)] {
        let s = principal_de(&a, "ebs", 0);
        let linha = format!("Velocidade equivalente de barreira (EBS): {}", com_intervalo(s));
        assert_eq!(dados_f5(&a)["destaque"], linha.as_str());
        let conc = &a.doc.resultado.as_ref().unwrap().conclusao;
        assert!(conc.ends_with(oracao) && conc.contains(conclusao::PREMISSA_ENERGIA), "{conc}");
        assert_eq!(um(&a), sem_espacos(&format!("{pergunta} {linha} {conc}")), "{}", a.doc.modelo_id);
        // a lista segue com o destaque curto, que a seção 1 não usa
        let lista = calculo::destaque(a.doc.resultado.as_ref().unwrap(), &modelo_f5(&a.doc.modelo_id)).unwrap();
        assert!(lista.starts_with("EBS ") && !um(&a).contains(&sem_espacos(&lista)), "{lista}");
        // sem incerteza: o valor só; a oração segue no fim da frase (forma 4)
        let fixo = calculado_com(sem_incerteza_doc(a.doc.clone()), achar_bancada);
        let s = principal_de(&fixo, "ebs", 0);
        let conc = &fixo.doc.resultado.as_ref().unwrap().conclusao;
        assert!(conc.starts_with("Admitidos") && conc.ends_with(oracao), "{conc}");
        assert_eq!(um(&fixo), sem_espacos(&format!("{pergunta} Velocidade equivalente de barreira (EBS): {} {conc}", formato::com_unidade(&s.central.t, s.unidade))));
    }
    let d = dv();
    let linhas: Vec<String> = (0..2).map(|k| format!("Variação de velocidade (ΔV) · Veículo {}: {}", k + 1, com_intervalo(principal_de(&d, "dv", k)))).collect();
    let conc = &d.doc.resultado.as_ref().unwrap().conclusao;
    assert!(conc.ends_with(conclusao::RESULTADOS_SEM_METODO) && conc.contains(conclusao::DELTA_V_NAO_E_VELOCIDADE));
    assert_eq!(um(&d), sem_espacos(&format!("{pergunta} {} {} {conc}", linhas[0], linhas[1])));
    let fixo = calculado_com(sem_incerteza_doc(d.doc.clone()), achar_bancada);
    let so: Vec<String> = (0..2).map(|k| {
        let s = principal_de(&fixo, "dv", k);
        format!("Variação de velocidade (ΔV) · Veículo {}: {}", k + 1, formato::com_unidade(&s.central.t, s.unidade))
    }).collect();
    assert!(um(&fixo).starts_with(&sem_espacos(&format!("{pergunta} {} {} Admitidos", so[0], so[1]))), "{}", um(&fixo));
}

/// Aceite (k): "Estação k" antes do esmagamento de cada estação (título sem número, preso à primeira entrada), sem
/// "início da marca" (o da guinada); o esmagamento na unidade que o perito informou (cm ou m).
#[test]
fn r6_estacao_k_e_esmagamento_na_unidade_informada() {
    for (a, n) in [(en(2), 2), (en(3), 3), (en(6), 6), (ensaio(), 4)] {
        let d = dados_f5(&a);
        let cab: Vec<&str> = d["entradas"].as_array().unwrap().iter().filter_map(|l| l["cabecalho"].as_str()).collect();
        let esperado: Vec<String> = (1..=n).map(|k| format!("Estação {k}")).collect();
        assert_eq!(cab, esperado, "{}", a.doc.modelo_id);
        let texto = texto_f5(&a);
        assert!(!texto.contains(INICIO_DA_MARCA) && !texto.contains("2.1 Estação"));
        let cs = a.doc.resultado.as_ref().unwrap().cenarios[0].entradas.iter().filter(|r| r.chave == "c").collect::<Vec<_>>();
        assert_eq!(cs.len(), n);
        for r in cs {
            let k = r.item + 1;
            let alvo = format!("Estação {k} Entrada Esmagamento · Estação {k} ( 𝐶 {k} ) Valor central (esperança) {}", formato::com_unidade(&r.central.t, Unidade::Cm));
            assert_eq!(texto.matches(&alvo).count(), 1, "{alvo}");
        }
    }
    // em m: sai em m
    let m = calculado_com(com_estacoes(en_doc(6), &[0.10, 0.20, 0.30, 0.25, 0.15, 0.05], Unidade::M), achar_bancada);
    let texto = texto_f5(&m);
    for r in m.doc.resultado.as_ref().unwrap().cenarios[0].entradas.iter().filter(|r| r.chave == "c") {
        assert_eq!(r.unidade, Unidade::M);
        assert!(texto.contains(&format!("Esmagamento · Estação {} ( 𝐶 {} ) Valor central (esperança) {} m ", r.item + 1, r.item + 1, r.central.t)), "{}", r.central.t);
    }
    assert!(!texto.contains(" cm "));
}

/// Aceite (k): A e B na unidade gravada; em lb/in (e em N/m), o valor na unidade de tela entre parênteses ("288,2 lb/in
/// (50,47 kN/m)", "66,3 lb/in² (457,1 kN/m²)"; os fatores exatos de (c)); em kN/m, sem parêntese. A mesma linha na
/// subtabela de um cálculo de origem.
#[test]
fn r6_rigidez_na_unidade_gravada_com_a_de_tela() {
    let valor = |a: &CalculoAberto, chave: &str| -> String {
        dados_f5(a)["entradas"].as_array().unwrap().iter().find(|l| l["rotulo"] == if chave == "a" { "Rigidez A" } else { "Rigidez B" }).unwrap()["valor"].as_str().unwrap().to_string()
    };
    let lb = en_lb();
    assert_eq!((valor(&lb, "a"), valor(&lb, "b")), ("288,2 lb/in (50,47 kN/m)".into(), "66,3 lb/in² (457,1 kN/m²)".into()));
    let texto = texto_f5(&lb);
    assert!(texto.contains("Valor central (esperança) 288,2 lb/in (50,47 kN/m) Incerteza-padrão —") && texto.contains("Valor central (esperança) 66,3 lb/in² (457,1 kN/m²) Incerteza-padrão —"));
    let kn = en(6);
    assert_eq!((valor(&kn, "a"), valor(&kn, "b")), ("50 kN/m".into(), "500 kN/m²".into()));
    let si = calculado_com(com_rigidez(en_doc(6), (Unidade::NM, 50_471.55), (Unidade::NM2, 457_122.4)), achar_bancada);
    let (va, vb) = (valor(&si, "a"), valor(&si, "b"));
    assert!(va.ends_with(" N/m (50,47 kN/m)") && vb.ends_with(" N/m² (457,1 kN/m²)"), "{va} {vb}");
    // as linhas de outra grandeza não levam parêntese (a massa, a largura, o ângulo)
    for l in dados_f5(&lb)["entradas"].as_array().unwrap() {
        let v = l["valor"].as_str().unwrap();
        assert_eq!(v.contains('('), l["rotulo"] == "Rigidez A" || l["rotulo"] == "Rigidez B", "{v}");
    }
    // ΔV com a energia de um cálculo em lb/in: a subtabela da origem leva o mesmo texto
    let origem = sem_espacos(&texto_dv_com_origem(&lb));
    assert!(origem.contains(&sem_espacos("Rigidez A ( 𝐴 ) 288,2 lb/in (50,47 kN/m)")) && origem.contains(&sem_espacos("Rigidez B ( 𝐵 ) 66,3 lb/in² (457,1 kN/m²)")), "{origem}");
}

/// O texto do PDF de um ΔV cuja energia do veículo 1 vem do cálculo `origem` (`Procedencia::Calculo`, saída `e`).
fn texto_dv_com_origem(origem: &CalculoAberto) -> String {
    texto_f5(&dv_com_origem(origem))
}

fn dv_com_origem(origem: &CalculoAberto) -> CalculoAberto {
    let mut d: CalculoDoc = fixture("f5-delta-v-forma.json");
    let o = &origem.doc;
    let r = o.resultado.as_ref().unwrap();
    let copia = ProcCalculo {
        calculo_id: o.id,
        titulo: o.titulo.clone(),
        saida: "e".into(),
        item: 0,
        revisao: o.revisao,
        modelo_id: o.modelo_id.clone(),
        modelo_versao: o.modelo_versao,
        semente: o.config.semente,
        entradas: o.entradas.clone(),
        resumo: r.cenarios[0].entradas.clone(),
        avisos: r.avisos.clone(),
        // o perito ciente dos periciais da origem (sem isso a cópia não é aceita)
        ciencias: r
            .avisos
            .iter()
            .filter(|x| x.nivel == Nivel::Pericial)
            .map(|x| Ciencia { codigo: x.codigo.clone(), chave: x.chave.clone(), item: x.item, n: x.n, ciente_em: "2026-11-27T14:20:00Z".into() })
            .collect(),
        lido_em: o.atualizado_em,
    };
    let e1 = d.entradas.iter_mut().find(|e| e.chave == "e" && e.item == 0).unwrap();
    (e1.unidade, e1.distribuicao, e1.procedencia) = (Unidade::J, Distribuicao::Encadeada, Procedencia::Calculo(copia));
    calculado_com(d, achar_bancada)
}

/// Aceite (k): o par da biblioteca na seção 2, nas linhas de A e de B: a procedência com a versão e o rótulo, a condição
/// (tabela com a página, setor, classe com o entre-eixos em in e mm), a fonte com "Acesso em" e a observação; a ressalva
/// da frota na seção 6.
#[test]
fn r6_par_da_biblioteca_com_tabela_classe_e_pagina() {
    let a = en_bib(6, 0.0);
    let texto = texto_f5(&a);
    let dois = sem_espacos_nem_hifen(secao(&texto, " 2 Entradas ", " 3 Método "));
    for (rotulo, simbolo, valor, p) in [("Rigidez A", "𝐴", "259,4 lb/in (45,43 kN/m)", &par_da_biblioteca()[0]), ("Rigidez B", "𝐵", "43,2 lb/in² (297,9 kN/m²)", &par_da_biblioteca()[1])] {
        let e = &p.entrada;
        let linha = format!(
            "Entrada {rotulo} ( {simbolo} ) Valor central (esperança) {valor} Incerteza-padrão — Faixa fixo Distribuição fixo Procedência biblioteca {}, {} Fonte {} (conferido em fonte secundária) Condição {} Observação {}",
            p.versao,
            e.rotulo,
            referencia(&e.fonte),
            e.condicao.iter().map(|c| c.valor.as_str()).collect::<Vec<_>>().join("; "),
            e.observacao
        );
        assert!(dois.contains(&sem_espacos_nem_hifen(&linha)), "{linha}\n{dois}");
    }
    assert!(dois.contains(&sem_espacos_nem_hifen("Tab. 1 (Hicks, 1993, p. 57); frente; classe 2 · entre-eixos 94,8–101,6 in (2408–2581 mm)")));
    assert!(sem_espacos_nem_hifen(secao(&texto, " 6 Avisos e ressalvas ", " 7 Identificação ")).contains(&sem_espacos_nem_hifen(avisos::texto_pdf(codigo::RIGIDEZ_DA_FROTA))));
}

/// Os documentos da F5 que os testes de página percorrem (nome, documento).
fn documentos_f5() -> Vec<(&'static str, CalculoAberto)> {
    vec![
        ("energia-2-estacoes", en(2)),
        ("energia-6-estacoes", en(6)),
        ("energia-lb-in", en_lb()),
        ("energia-biblioteca-3-estacoes-alfa-30", en_bib(3, 30.0)),
        ("energia-sem-incerteza", calculado_com(sem_incerteza_doc(en_doc(6)), achar_bancada)),
        ("ensaio", ensaio()),
        ("ensaio-6-estacoes", calculado_com(ensaio_doc(6), achar_bancada)),
        ("delta-v", dv()),
        ("delta-v-sem-incerteza", calculado_com(sem_incerteza_doc(fixture("f5-delta-v-forma.json")), achar_bancada)),
        ("delta-v-com-origem", dv_com_origem(&en_lb())),
    ]
}

/// As onze mensagens da F5 (um pericial, um aviso, nove ressalvas) que os modelos dão.
const CODIGOS_F5: [&str; 11] = [
    codigo::RIGIDEZ_SEM_INCERTEZA,
    codigo::PERFIL_FORA_DO_PROTOCOLO,
    codigo::PREMISSAS_DA_ENERGIA,
    codigo::EBS_NAO_E_VELOCIDADE,
    codigo::RIGIDEZ_DA_FROTA,
    codigo::RIGIDEZ_DO_ENSAIO,
    codigo::FORCA_OBLIQUA,
    codigo::RESTITUICAO_IGNORADA,
    codigo::COLISAO_CENTRAL,
    codigo::DV_NAO_E_VELOCIDADE,
    codigo::EXATIDAO_DO_METODO,
];

/// Aceite (k): cada aviso e ressalva da F5 na seção 6 com o nível e o texto do catálogo (o do PDF, com a fonte), na
/// ordem do catálogo; o pericial com a entrada citada. Os onze aparecem em algum dos documentos.
#[test]
fn r6_avisos_e_ressalvas_com_o_texto_do_catalogo() {
    let mut vistos = std::collections::BTreeSet::new();
    for (nome, a) in [("biblioteca", en_bib(3, 30.0)), ("ensaio", ensaio()), ("dv", dv())] {
        let texto = texto_f5(&a);
        let seis = sem_espacos_nem_hifen(secao(&texto, " 6 Avisos e ressalvas ", " 7 Identificação "));
        let r = a.doc.resultado.as_ref().unwrap();
        let mut antes = 0;
        let mut nivel = 0;
        let ordenados = {
            let mut v: Vec<&Aviso> = r.avisos.iter().filter(|x| CODIGOS_F5.contains(&x.codigo.as_str())).collect();
            v.sort_by_key(|x| (posto(x.nivel), avisos::ordem(&x.codigo)));
            v
        };
        assert!(!ordenados.is_empty(), "{nome}");
        for x in ordenados {
            let alvo = sem_espacos_nem_hifen(&format!("{} {}", avisos::nome_do_nivel(x.nivel), avisos::texto_pdf(&x.codigo)));
            let p = seis.find(&alvo).unwrap_or_else(|| panic!("{nome}: {} não está na seção 6", x.codigo));
            assert!(posto(x.nivel) >= nivel && p >= antes, "{nome}: {} fora de ordem", x.codigo);
            (antes, nivel) = (p, posto(x.nivel));
            if x.codigo == codigo::RIGIDEZ_SEM_INCERTEZA {
                assert!(seis[p..].starts_with(&format!("{alvo}{}", sem_espacos("Entrada: Rigidez A"))), "{nome}");
            }
            vistos.insert(x.codigo.clone());
        }
    }
    assert_eq!(vistos.len(), CODIGOS_F5.len(), "{vistos:?}");
}

/// Aceite (k): seção 3 com o modelo, a fórmula (texto alternativo para o PDF/UA) e as referências inteiras com "Acesso
/// em", cada endereço um link para o endereço inteiro (como a F4: os da F5 são longos e partem em linhas).
#[test]
fn r6_metodo_formula_e_referencias() {
    for a in [en(6), ensaio(), dv()] {
        let m = modelo_f5(&a.doc.modelo_id);
        let texto = texto_f5(&a);
        let tres = sem_espacos_nem_hifen(secao(&texto, " 3 Método ", " 4 Memória de cálculo "));
        assert!(tres.starts_with(&sem_espacos(&format!("3 Método Modelo {}, versão 1", m.titulo))), "{tres}");
        assert!(!m.referencias.is_empty());
        for r in &m.referencias {
            let t = referencia(r);
            assert!(t.contains("Acesso em 27/11/2026."), "{t}");
            assert!(tres.contains(&sem_espacos_nem_hifen(&t)), "{}: {t}", m.id);
        }
        let s = gerar(&a, &m, &ident(), momento()).unwrap();
        assert!(s.avisos.is_empty(), "{:?}", s.avisos);
        assert!(contem(&s.pdf, m.formula.as_bytes()) || contem(&s.pdf, b"/Alt"), "{}", m.id);
        for u in m.referencias.iter().filter_map(|r| r.url.as_deref()) {
            assert!(contem(&s.pdf, format!("/URI/URI({})", u.replace('(', "\\(").replace(')', "\\)")).as_bytes()), "{u}");
        }
        // a convenção das direções é só do momentum
        assert!(!tres.contains(&sem_espacos("Direções medidas")));
    }
}

/// Aceite (k): seção 5 com a tabela e o bloco da principal (EBS: Monte Carlo, intervalo, histograma, balanço, GUM) e os
/// blocos das intermediárias (energia; no ensaio, A e B); no ΔV, o bloco de cada principal (o do momentum), sem "Por
/// veículo", sem PDOF, sem figura de direções.
#[test]
fn r6_secao_5_principal_e_intermediarias() {
    let cinco = |a: &CalculoAberto| sem_espacos(secao(&texto_f5(a), " 5 Incerteza ", " 6 Avisos e ressalvas ")).to_string();
    for (a, intermediarias) in [(en(6), vec!["Energia de deformação (kJ)"]), (ensaio(), vec!["Energia de deformação (kJ)", "Rigidez A (kN/m)", "Rigidez B (kN/m²)"])] {
        let s = principal_de(&a, "ebs", 0);
        let c = cinco(&a);
        let ordem = [
            "5.1 Monte Carlo · Velocidade equivalente de barreira (EBS), em km/h".to_string(),
            format!("Caso central: {} km/h", s.central.t),
            format!("Intervalo de abrangência de 95 %, probabilisticamente simétrico (JCGM 101:2008, 7.7.2): de {} km/h a {} km/h", s.percentis.p2_5.t, s.percentis.p97_5.t),
            "Balanço de incerteza".to_string(),
            "Propagação analítica (GUM)".to_string(),
        ];
        let mut antes = 0;
        for t in ordem.iter().map(String::as_str).chain(intermediarias.iter().map(|i| *i)) {
            let p = c.find(&sem_espacos(t)).unwrap_or_else(|| panic!("{}: {t}\n{c}", a.doc.modelo_id));
            assert!(p >= antes, "{t}");
            antes = p;
        }
        assert!(!c.contains(&sem_espacos("(EBS) (km/h)")));
        assert!(dados_f5(&a)["incerteza"].get("principais").is_none());
    }
    let d = dv();
    let c = cinco(&d);
    let mut antes = 0;
    for k in 1..=2 {
        let s = principal_de(&d, "dv", k - 1);
        for t in [
            format!("Monte Carlo · Variação de velocidade (ΔV) · Veículo {k} (km/h)"),
            format!("Caso central: {} km/h", s.central.t),
            format!("de {} km/h a {} km/h", s.percentis.p2_5.t, s.percentis.p97_5.t),
            format!("Balanço de incerteza · Variação de velocidade (ΔV) · Veículo {k}"),
            format!("Propagação analítica (GUM) · Variação de velocidade (ΔV) · Veículo {k}"),
        ] {
            let p = c.find(&sem_espacos(&t)).unwrap_or_else(|| panic!("{t}\n{c}"));
            assert!(p >= antes, "{t}");
            antes = p;
        }
    }
    let texto = texto_f5(&d);
    for nao in ["Por veículo", "PDOF", "Direções informadas", "Direções medidas"] {
        assert!(!texto.contains(nao), "{nao}");
    }
    let dd = dados_f5(&d);
    assert_eq!(dd["incerteza"]["principais"].as_array().unwrap().len(), 2);
    assert!(dd.get("direcoes").is_none() && dd["incerteza"].get("por_veiculo").is_none() && dd["incerteza"]["grupos_de_saidas"].as_array().unwrap().is_empty());
}

/// Quantas vezes o texto fala de "tráfego": só nas frases que dizem que EBS e ΔV não são a velocidade de tráfego (a da
/// conclusão e as das ressalvas). Nada no PDF deixa ler EBS ou ΔV como velocidade de tráfego.
fn trafego_so_negado(texto: &str, a: &CalculoAberto) {
    let r = a.doc.resultado.as_ref().unwrap();
    // cada aviso sai uma vez com o texto do PDF (os do próprio cálculo e os de origem)
    let negados = r.conclusao.matches("tráfego").count() + r.avisos.iter().filter(|x| x.nivel != Nivel::Erro).map(|x| avisos::texto_pdf(&x.codigo).matches("tráfego").count()).sum::<usize>();
    assert_eq!(texto.matches("tráfego").count(), negados, "{}", a.doc.modelo_id);
    assert!(negados >= 2, "{}", a.doc.modelo_id);
    for p in ["velocidade de impacto", "velocidade no impacto", "Qual era a velocidade?", "culpado", "comprovado", "causou"].iter().chain(PROIBIDAS.iter()) {
        assert!(!tem_palavra(texto, p), "{}: {p}", a.doc.modelo_id);
    }
}

/// PDF/A-2b + PDF/UA-1 sem aviso, com os documentos da F5; sete seções; cada texto de número do resultado no PDF; cada
/// passo da memória (descrição, expressão e resultado); nada fora da margem nem da folha; "tráfego" só negado.
#[test]
fn r6_pdf_a_secoes_e_numeros() {
    for (nome, a) in documentos_f5() {
        let m = modelo_f5(&a.doc.modelo_id);
        let s = gerar(&a, &m, &ident(), momento()).unwrap();
        assert!(s.avisos.is_empty(), "{nome}: {:?}", s.avisos);
        assert!(contem(&s.pdf, b"<pdfaid:part>2</pdfaid:part>") && contem(&s.pdf, b"<pdfaid:conformance>B</pdfaid:conformance>") && contem(&s.pdf, b"<pdfuaid:part>1</pdfuaid:part>"), "{nome}");
        let e = entrada_f5(&a);
        assert_eq!(transbordos(&e), vec![], "{nome}");
        so_o_rodape(&e);
        let texto = relatorio_pdf::texto(&e).unwrap();
        secoes_em_ordem(&texto);
        let mut r = serde_json::to_value(a.doc.resultado.as_ref().unwrap()).unwrap();
        let mut todos = Vec::new();
        textos_de_numero(&mut r, "", &mut todos, &mut |_: &str, _: &str| None);
        assert!(todos.len() > 30, "{nome}: {}", todos.len());
        for (c, t) in &todos {
            assert!(nao_sai_t(c, &a.doc) || aparece(&texto, t), "{nome}: {c} = {t:?} não aparece");
        }
        let quatro = sem_espacos(secao(&texto, " 4 Memória de cálculo ", " 5 Incerteza "));
        for p in &a.doc.resultado.as_ref().unwrap().cenarios[0].memoria {
            // o "v_EBS" da expressão sai com o índice composto ("vEBS" no texto do PDF), como o "v_c" da F4
            let expressao = p.expressao.replace("v_EBS", "vEBS");
            assert!(quatro.contains(&sem_espacos(&format!("{} {expressao}", p.descricao))) && quatro.contains(&sem_espacos(&p.resultado)), "{nome}: {}", p.descricao);
        }
        assert!(!quatro.contains("v_EBS"), "{nome}");
        assert!(texto.contains(&a.doc.resultado.as_ref().unwrap().conclusao), "{nome}");
        // o número e a unidade numa linha só (antes, "28,43 km/" e "h" na linha de baixo, dentro da frase)
        for partida in ["km/ h", "kN/ m", "lb/ in", "m/ s", "N/ m"] {
            assert!(!texto.contains(partida), "{nome}: {partida}");
        }
        trafego_so_negado(&texto, &a);
    }
}

/// O perfil com 2 e com 6 estações (e o ensaio com 6, e o ΔV com a energia de 6 estações como origem) em toda altura (a
/// conclusão mais longa empurra tudo): cada "Estação k" na página da primeira entrada dela (também na subtabela da
/// origem); o modelo e a fórmula juntos; o título das referências com a primeira; cada passo da memória com a descrição e
/// a fórmula juntas; nada fora da margem nem da folha.
#[test]
fn r6_duas_e_seis_estacoes_sem_nada_partido() {
    let mut partidos = Vec::new();
    for a in [en(2), en(6), calculado_com(ensaio_doc(6), achar_bancada), dv_com_origem(&en(6))] {
        let m = modelo_f5(&a.doc.modelo_id);
        // no ΔV, as estações estão na subtabela da origem (sem "Entrada" antes do rótulo)
        let (n, prefixo) = match a.doc.entradas.iter().find_map(|e| if let Procedencia::Calculo(p) = &e.procedencia { Some(p) } else { None }) {
            Some(p) => (p.entradas.iter().filter(|e| e.chave == "c").count(), ""),
            None => (a.doc.entradas.iter().filter(|e| e.chave == "c").count(), "Entrada "),
        };
        let mut juntos: Vec<Vec<String>> = (1..=n).map(|k| vec![format!("Estação {k} {prefixo}Esmagamento · Estação {k} (")]).collect();
        juntos.push(vec![" 3 Método ".into(), format!("{}, versão 1", m.titulo)]);
        juntos.push(vec!["Referências do modelo".into(), "National Highway Traffic Safety Administration (1986)".into()]);
        let base = &a.doc.resultado.as_ref().unwrap().cenarios[0];
        for i in 0..=12 {
            let mut b = a.clone();
            let r = b.doc.resultado.as_mut().unwrap();
            r.conclusao = format!("{} {}", r.conclusao, "acréscimo ".repeat(25 * i));
            let e = entrada(&b, &m, &ident(), momento(), false).unwrap();
            let pags: Vec<String> = paginas(&relatorio_pdf::texto(&e).unwrap()).iter().map(|p| sem_espacos(p)).collect();
            for j in &juntos {
                if !pags.iter().any(|p| j.iter().all(|x| p.contains(&sem_espacos(x)))) {
                    partidos.push((m.id.clone(), n, i, j[0].clone()));
                }
            }
            for p in &base.memoria {
                if !pags.iter().any(|x| x.contains(&sem_espacos(&format!("{} {}", p.descricao, p.expressao.replace("v_EBS", "vEBS"))))) {
                    partidos.push((m.id.clone(), n, i, p.descricao.clone()));
                }
            }
            if i % 4 == 0 {
                assert_eq!(transbordos(&e), vec![], "{} {n} estações, {i}", m.id);
                so_o_rodape(&e);
            }
        }
    }
    assert_eq!(partidos, vec![]);
}

/// Revisão R6: o passo de memória largo demais encolhe no máximo a 70 % (corpo de 7,35 pt); mais largo que isso não
/// some da vista encolhido: passa da margem e o transbordo acusa (o passo tem de quebrar em linhas). Um passo um pouco
/// mais largo que a linha continua reduzido até caber.
#[test]
fn r6_passo_largo_nao_encolhe_abaixo_de_7_pt() {
    let largo = |termos: usize| {
        let mut a = en(6);
        let p = &mut a.doc.resultado.as_mut().unwrap().cenarios[0].memoria[0];
        p.typst = format!("E = {}\"12345,6\"", "\"12345,6\" + ".repeat(termos - 1));
        transbordos(&entrada_f5(&a))
    };
    assert_eq!(largo(11), vec![], "um pouco mais largo: reduzido até caber");
    assert!(!largo(24).is_empty(), "largo demais: não pode encolher abaixo de 70 %");
}

/// Grava os PDFs da F5 para olhar (só com `SICRO_R6_PDFS=<pasta>`; sem ela, nada).
#[test]
fn r6_gravar_pdfs_para_olhar() {
    let Ok(pasta) = std::env::var("SICRO_R6_PDFS") else { return };
    let pasta = Path::new(&pasta);
    std::fs::create_dir_all(pasta).unwrap();
    for (nome, a) in documentos_f5() {
        let s = gerar(&a, &modelo_f5(&a.doc.modelo_id), &ident(), momento()).unwrap();
        assert!(s.avisos.is_empty(), "{nome}: {:?}", s.avisos);
        std::fs::write(pasta.join(format!("{nome}.pdf")), &s.pdf).unwrap();
        std::fs::write(pasta.join(format!("{nome}.txt")), texto_f5(&a)).unwrap();
    }
}

/// Fecho F5 (L3): os três documentos pelos modelos de verdade (M7 e M8, no registro): PDF/A sem aviso, seções, cada texto
/// de número, cada passo da memória, nada fora da margem; a seção 1 com o nome por extenso e a frase inteira, com a
/// oração do que o resultado não inclui; as ressalvas do catálogo; "tráfego" só negado.
#[test]
#[ignore = "fecho F5: M7/M8 (números, memória, frase e avisos de verdade)"]
fn fecho_f5_numeros_de_um_resultado_de_verdade() {
    for (doc, oracao) in [
        (en_bib_doc(6, 0.0), conclusao::RESULTADO_SEM_RIGIDEZ),
        (com_rigidez(en_doc(6), (Unidade::LbIn, 288.2), (Unidade::LbIn2, 66.3)), conclusao::RESULTADO_SEM_RIGIDEZ),
        (en_doc(3), conclusao::RESULTADO_SEM_RIGIDEZ),
        (ensaio_doc(4), conclusao::RESULTADO_SEM_ENSAIO),
        (fixture("f5-delta-v-forma.json"), conclusao::RESULTADOS_SEM_METODO),
    ] {
        let a = calculado_com(doc, modelos::achar);
        let m = modelo_f5(&a.doc.modelo_id);
        let s = gerar(&a, &m, &ident(), momento()).unwrap();
        assert!(s.avisos.is_empty(), "{:?}", s.avisos);
        let e = entrada_f5(&a);
        assert_eq!(transbordos(&e), vec![]);
        so_o_rodape(&e);
        let texto = relatorio_pdf::texto(&e).unwrap();
        secoes_em_ordem(&texto);
        let r = a.doc.resultado.as_ref().unwrap();
        let mut v = serde_json::to_value(r).unwrap();
        let mut todos = Vec::new();
        textos_de_numero(&mut v, "", &mut todos, &mut |_: &str, _: &str| None);
        for (c, t) in &todos {
            assert!(nao_sai_t(c, &a.doc) || aparece(&texto, t), "{c} = {t:?}");
        }
        let um = sem_espacos(secao(&texto, " 1 Pergunta e conclusão ", " 2 Entradas "));
        assert!(r.conclusao.ends_with(oracao) && um.ends_with(&sem_espacos(&r.conclusao)), "{}", r.conclusao);
        let rotulo = if m.id == modelos::delta_v::ID { "Variação de velocidade (ΔV) · Veículo 1: " } else { "Velocidade equivalente de barreira (EBS): " };
        assert!(um.starts_with(&sem_espacos(&format!("1 Pergunta e conclusão Qual foi a severidade do impacto? {rotulo}"))), "{um}");
        assert!(!r.cenarios[0].memoria.is_empty());
        for p in &r.cenarios[0].memoria {
            assert!(sem_espacos(&texto).contains(&sem_espacos(&p.descricao)) && sem_espacos(&texto).contains(&sem_espacos(&p.resultado)), "{}", p.descricao);
        }
        let seis = sem_espacos_nem_hifen(secao(&texto, " 6 Avisos e ressalvas ", " 7 Identificação "));
        for x in r.avisos.iter().filter(|x| CODIGOS_F5.contains(&x.codigo.as_str())) {
            assert!(seis.contains(&sem_espacos_nem_hifen(avisos::texto_pdf(&x.codigo))), "{}", x.codigo);
        }
        assert!(r.avisos.iter().any(|x| x.codigo == codigo::EXATIDAO_DO_METODO));
        trafego_so_negado(&texto, &a);
    }
}
