//! Testes do relatório de cálculo (R1): o documento da fixture `calculo-forma.json` num `CalculoAberto` com as
//! origens e os avisos de estado das fixtures, e a descrição de `modelos.json`. O relatório não calcula: os
//! números são os textos que vieram no resultado.

use std::path::Path;

use chrono::TimeZone;
use serde_json::Value;

use super::*;
use crate::models::reconstrucao::{CalculoAberto, EstadoOrigem, IntervaloVideo, CLASSES_HISTOGRAMA};
use crate::relatorio_pdf::testes::{abaixo_da_margem, contem, formas, transbordos};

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
