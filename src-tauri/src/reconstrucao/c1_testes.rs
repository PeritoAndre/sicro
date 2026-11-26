//! Testes do pacote C1 (do documento ao resultado): modelo de mentira, resultado bruto feito à mão, as regras das
//! procedências e as frases da conclusão. Dono: C1.
//!
//! O modelo de mentira tem a descrição do modelo de frenagem (pronta) e memória e avisos fixos: `montar` é função
//! pura do pedido, do problema e do `Bruto`, e não depende da entrega do motor (N1) nem do modelo (N2). Os números
//! da fixture `calculo-forma.json` são ilustrativos; o que se confere contra ela são as regras de texto (D-A, D-R,
//! H-C) e a ordem dos avisos.

use std::cell::RefCell;
use std::path::Path;

use chrono::{TimeZone, Utc};
use serde_json::Value;
use uuid::Uuid;

use crate::error::{Result, SicroError};
use crate::models::reconstrucao::{
    Aviso, CalculoDoc, Cenario, Ciencia, Condicao, ConfigCalculo, Correlacao, Distribuicao, EntradaVinculada, EstadoCalculo,
    EstadoVirada, IntervaloVideo, MedidaCroqui, Nivel, NivelConferencia, Numero, Operador, OrigemIncerteza, OrigemIntervalo, PassoMemoria,
    ProcCalculo, ProcCroqui, ProcInformado, ProcVideo, Procedencia, RefEntrada, ResultadoCalculo, ResultadoCenario, ResultadoSaida,
    TipoMedidaVideo, Unidade, VERSAO_MOTOR,
};

use super::avisos::{self, codigo};
use super::biblioteca;
use super::calculo::{self, Contexto, PedidoCalculo};
use super::conclusao;
use super::distribuicao;
use super::estatistica::Resumo;
use super::formato::MENOS;
use super::grandeza;
use super::medida::Z_975;
use super::modelo::{ContextoAvisos, Falha, Forma, Modelo};
use super::modelos::frenagem;
use super::motor::{self, Bruto, CondicaoSi, Fonte, GumBruto, LinhaGum, ProbBruta, SaidaBruta, ViradaBruta};

const X_D: usize = frenagem::X_D;
const X_MU: usize = frenagem::X_MU;
const X_ETA: usize = frenagem::X_ETA;
const X_THETA: usize = frenagem::X_THETA;
const X_VF: usize = frenagem::X_VF;
const X_G: usize = frenagem::X_G;

// ---------------------------------------------------------------------------
// Modelo de mentira, fixtures e construtores

/// A descrição do modelo de frenagem; a memória devolve `x` e `casas` como recebeu (para o teste ver o que a
/// montagem passou); os avisos seguem o contexto como as regras do N2 o leriam.
struct Mentira;
static MENTIRA: Mentira = Mentira;

impl Modelo for Mentira {
    fn descricao(&self) -> crate::models::reconstrucao::DescricaoModelo {
        frenagem::FrenagemV1.descricao()
    }
    fn avaliar(&self, _: &Forma, _: &[f64], _: &mut [f64]) -> std::result::Result<(), Falha> {
        Err(Falha(avisos::falha::NAO_FINITO))
    }
    fn memoria(&self, _: &Forma, x: &[f64], casas: &[i32]) -> std::result::Result<Vec<PassoMemoria>, Falha> {
        if x[X_D] < 0.0 {
            return Err(Falha(avisos::falha::ARRASTO_NAO_POSITIVO));
        }
        Ok(vec![PassoMemoria {
            simbolo: "v".into(),
            descricao: "passo do modelo".into(),
            expressao: format!("{x:?}"),
            substituido: format!("{casas:?}"),
            resultado: "fim".into(),
            typst: "v = \"fim\"".into(),
        }])
    }
    fn avisos(&self, _: &Forma, ctx: &ContextoAvisos) -> Vec<Aviso> {
        let mut v = vec![avisos::aviso(codigo::ENERGIA_ANTES_DA_MARCA)];
        if ctx.no_padrao[X_VF] {
            v.push(avisos::aviso(codigo::REPOUSO_NO_FIM_DA_MARCA));
        }
        if !ctx.no_padrao[X_ETA] {
            v.push(avisos::aviso_da_entrada(codigo::ETA_SEM_REFERENCIA, "eta", 0));
        }
        if ctx.centrais[X_D] < frenagem::MARCA_CURTA_M {
            v.push(avisos::aviso_da_entrada(codigo::MARCA_CURTA, "d", 0));
        }
        if ctx.sem_incerteza[X_MU] {
            // só para o teste ver o vetor: nenhum modelo de verdade faz isto
            v.push(Aviso { n: Some(7), ..avisos::aviso(codigo::POUCAS_ITERACOES) });
        }
        v
    }
}

fn achar_mentira(id: &str, versao: u32) -> Option<&'static dyn Modelo> {
    (id == frenagem::ID && versao == 1).then_some(&MENTIRA as &dyn Modelo)
}

fn fixture<T: serde::de::DeserializeOwned>(nome: &str) -> T {
    let p = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/reconstrucao").join(nome);
    serde_json::from_str(&std::fs::read_to_string(p).unwrap()).unwrap()
}

fn doc() -> CalculoDoc {
    fixture("calculo-forma.json")
}

fn ctx() -> Contexto<'static> {
    Contexto { biblioteca: biblioteca::biblioteca(), versao_sicro: "6.4.0" }
}

fn pedido<'a>(entradas: &'a [EntradaVinculada], cenarios: &'a [Cenario], config: &'a ConfigCalculo) -> PedidoCalculo<'a> {
    PedidoCalculo { modelo_id: frenagem::ID, modelo_versao: 1, entradas, cenarios, config }
}

fn pedido_do_doc(d: &CalculoDoc) -> PedidoCalculo<'_> {
    PedidoCalculo { modelo_id: &d.modelo_id, modelo_versao: d.modelo_versao, entradas: &d.entradas, cenarios: &d.cenarios, config: &d.config }
}

fn config(condicoes: Vec<Condicao>) -> ConfigCalculo {
    ConfigCalculo { n: 200_000, semente: 20_261_125, condicoes, correlacoes: vec![] }
}

fn limite(chave: &str, operador: Operador, valor: f64) -> Condicao {
    Condicao { chave: chave.into(), saida: "v".into(), item: 0, operador, valor, unidade: Unidade::KmH }
}

fn ev(chave: &str, unidade: Unidade, distribuicao: Distribuicao, procedencia: Procedencia) -> EntradaVinculada {
    EntradaVinculada { chave: chave.into(), item: 0, unidade, distribuicao, procedencia }
}

fn fixo(valor: f64) -> Distribuicao {
    Distribuicao::Fixo { valor }
}

fn uniforme(min: f64, max: f64) -> Distribuicao {
    Distribuicao::Uniforme { min, max }
}

fn normal(media: f64, desvio: f64) -> Distribuicao {
    Distribuicao::Normal { media, desvio, min: None, max: None }
}

fn truncada(media: f64, desvio: f64, min: Option<f64>, max: Option<f64>) -> Distribuicao {
    Distribuicao::Normal { media, desvio, min, max }
}

fn triangular(min: f64, moda: f64, max: f64) -> Distribuicao {
    Distribuicao::Triangular { min, moda, max }
}

fn informado(fonte: &str) -> Procedencia {
    Procedencia::Informado(ProcInformado { fonte: fonte.into() })
}

/// d = 63 m ± 0,5 e μ de 0,7 a 0,8 informados; o resto no padrão do modelo. Ordem canônica.
fn simples() -> Vec<EntradaVinculada> {
    vec![
        ev("d", Unidade::M, normal(63.0, 0.5), informado("Trena")),
        ev("mu", Unidade::Adim, uniforme(0.7, 0.8), informado("Ensaio")),
        ev("eta", Unidade::Pct, fixo(100.0), Procedencia::Padrao),
        ev("theta", Unidade::RampaPct, fixo(0.0), Procedencia::Padrao),
        ev("v_f", Unidade::KmH, fixo(0.0), Procedencia::Padrao),
        ev("g", Unidade::MS2, fixo(9.81), Procedencia::Padrao),
    ]
}

/// A cópia do croqui da fixture: vestígio de 4 marcas, traçado 30,1 m, descontado 2,6 m (padrão) = 27,5 m.
fn croqui() -> ProcCroqui {
    let Procedencia::Croqui(c) = doc().entradas[X_D].procedencia.clone() else { panic!() };
    c
}

/// A cópia do cálculo de origem da fixture ("Arrasto depois do impacto", semente 1357913579135791).
fn origem() -> ProcCalculo {
    let Procedencia::Calculo(c) = doc().entradas[X_VF].procedencia.clone() else { panic!() };
    c
}

/// Cópia de cálculo com a semente dada e, se houver, `v_f` vinda de outra cópia.
fn copia(semente: u64, de: Option<ProcCalculo>) -> ProcCalculo {
    let mut c = origem();
    c.semente = semente;
    if let Some(o) = de {
        c.entradas[X_VF] = ev("v_f", Unidade::MS, Distribuicao::Encadeada, Procedencia::Calculo(o));
    }
    c
}

/// `niveis` cálculos encadeados (a origem direta do topo é o nível 1), sementes 1, 2, …
fn cadeia(niveis: u64) -> ProcCalculo {
    let mut c = copia(niveis, None);
    for s in (1..niveis).rev() {
        c = copia(s, Some(c));
    }
    c
}

fn de_origem(c: ProcCalculo) -> EntradaVinculada {
    ev("v_f", Unidade::MS, Distribuicao::Encadeada, Procedencia::Calculo(c))
}

fn video(medida: TipoMedidaVideo, valor: f64, intervalo: Option<(f64, f64)>, ressalvas: &[&str]) -> ProcVideo {
    let t = Utc.with_ymd_and_hms(2026, 11, 25, 12, 0, 0).unwrap();
    ProcVideo {
        medida,
        id: Uuid::nil(),
        media_hash: "9f2c".into(),
        valor,
        intervalo: intervalo.map(|(min, max)| IntervaloVideo { min, max, origem: OrigemIntervalo::MonteCarlo }),
        ressalvas: ressalvas.iter().map(|s| s.to_string()).collect(),
        criado_em: t,
        lido_em: t,
    }
}

/// A entrada de biblioteca da fixture (μ de 0,7 a 0,8, não conferida), com outra distribuição e conferência.
fn biblioteca_com(distribuicao: Distribuicao, conferencia: NivelConferencia) -> Procedencia {
    let Procedencia::Biblioteca(mut b) = doc().entradas[X_MU].procedencia.clone() else { panic!() };
    b.entrada.distribuicao = distribuicao;
    b.entrada.conferencia = conferencia;
    Procedencia::Biblioteca(b)
}

fn kmh(v: f64) -> f64 {
    grandeza::para_si(Unidade::KmH, v)
}

/// Resumo de mentira em torno de `media` (os percentis só precisam ser distintos).
fn resumo(media: f64, desvio: f64) -> Resumo {
    let p = [-1.96, -1.645, -0.674, 0.0, 0.674, 1.645, 1.96].map(|z| media + z * desvio);
    Resumo { media, desvio, minimo: media - 4.0 * desvio, maximo: media + 4.0 * desvio, percentis: p }
}

/// Centro e incerteza-padrão pela fórmula fechada (GUM 4.3.7 e 4.3.9); a encadeada de mentira tem centro 15 m/s,
/// u = 0,5 m/s e faixa de 14 a 16 m/s (SI). A normal truncada entra pela média e o desvio digitados: o teste que
/// precisa do momento certo o escreve.
fn momentos(d: &Distribuicao) -> (f64, f64) {
    match *d {
        Distribuicao::Fixo { valor } => (valor, 0.0),
        Distribuicao::Uniforme { min, max } => ((min + max) / 2.0, (max - min) / 12f64.sqrt()),
        Distribuicao::Triangular { min: a, moda: c, max: b } => ((a + c + b) / 3.0, ((a * a + b * b + c * c - a * b - a * c - b * c) / 18.0).sqrt()),
        Distribuicao::Normal { media, desvio, .. } => (media, desvio),
        Distribuicao::Encadeada => (15.0, 0.5),
    }
}

/// Resultado bruto coerente com `entradas` (ordem canônica) e `condicoes` condições: v = 113,2 km/h com
/// desvio 4,41 km/h (o GUM igual, sem divergência), f = 0,8 ± 0,012; Zᵢ = 0,1·(i + 1) m/s nas entradas com
/// incerteza; nenhuma falha; nenhuma virada.
fn bruto_de(entradas: &[EntradaVinculada], condicoes: usize) -> Bruto {
    let (mut centrais, mut centrais_si, mut faixas, mut linhas) = (vec![], vec![], vec![], vec![]);
    for (i, e) in entradas.iter().enumerate() {
        let (x, u) = momentos(&e.distribuicao);
        let encadeada = e.distribuicao == Distribuicao::Encadeada;
        centrais.push(x);
        centrais_si.push(if encadeada { x } else { grandeza::para_si(e.unidade, x) });
        faixas.push(if encadeada { (14.0, 16.0) } else { distribuicao::faixa(&e.distribuicao) });
        linhas.push(LinhaGum { incerteza: u, z: (u > 0.0).then_some(0.1 * (i + 1) as f64) });
    }
    let (v, s) = (kmh(113.2), kmh(4.41));
    let contagens: Vec<u32> = (0..50_i32).map(|k| 4000 - (k - 25).unsigned_abs() * 10).collect();
    let validas = 200_000;
    Bruto {
        n: 200_000,
        validas,
        falhas: vec![],
        centrais,
        centrais_si,
        faixas,
        saidas: vec![
            SaidaBruta { central: v, resumo: resumo(v, s), histograma: (v - 4.0 * s, v + 4.0 * s, contagens.clone()) },
            SaidaBruta { central: 0.8, resumo: resumo(0.8, 0.012), histograma: (0.75, 0.85, contagens) },
        ],
        probabilidades: vec![ProbBruta { favoraveis: 124_318, validas }; condicoes],
        gum: GumBruto { central: v, incerteza_combinada: s, linhas },
        viradas: (0..condicoes)
            .flat_map(|c| (0..entradas.len()).map(move |i| ViradaBruta { condicao: c, entrada: i, estado: EstadoVirada::NaoVira, valor: None }))
            .collect(),
    }
}

/// `montar` com o modelo de mentira.
fn montar_com(entradas: &[EntradaVinculada], condicoes: &[Condicao], b: &Bruto) -> ResultadoCalculo {
    let c = config(condicoes.to_vec());
    let problema = calculo::problema_de(frenagem::ID, 1, entradas, c.semente, achar_mentira, 0).unwrap();
    calculo::montar(&pedido(entradas, &[], &c), &problema, b, &ctx()).unwrap()
}

fn montar(entradas: &[EntradaVinculada]) -> ResultadoCalculo {
    montar_com(entradas, &[], &bruto_de(entradas, 0))
}

fn entrada<'a>(r: &'a ResultadoCalculo, chave: &str) -> &'a crate::models::reconstrucao::EntradaResumo {
    r.cenarios[0].entradas.iter().find(|e| e.chave == chave).unwrap()
}

fn saida<'a>(r: &'a ResultadoCalculo, chave: &str) -> &'a ResultadoSaida {
    r.cenarios[0].saidas.iter().find(|s| s.chave == chave).unwrap()
}

/// Códigos (com a entrada citada) dos avisos.
fn codigos(lista: &[Aviso]) -> Vec<(String, Option<String>)> {
    lista.iter().map(|a| (a.codigo.clone(), a.chave.clone())).collect()
}

fn tem(r: &ResultadoCalculo, cod: &str) -> bool {
    r.avisos.iter().any(|a| a.codigo == cod && a.origem.is_none())
}

fn par(c: &str, chave: Option<&str>) -> (String, Option<String>) {
    (c.to_string(), chave.map(str::to_string))
}

// ---------------------------------------------------------------------------
// A fixture inteira

/// O resultado bruto com os números da fixture (em SI): `montar` tem de devolver o resultado da fixture, texto a
/// texto (os números conferem a 10⁻¹²; a sensibilidade da fixture foi escrita com três algarismos).
fn bruto_da_fixture(d: &CalculoDoc) -> Bruto {
    let r = &d.resultado.as_ref().unwrap().cenarios[0];
    let v = &r.saidas[0];
    let (mut centrais, mut centrais_si, mut faixas, mut linhas) = (vec![], vec![], vec![], vec![]);
    for (e, x) in d.entradas.iter().zip(&r.entradas) {
        let encadeada = e.distribuicao == Distribuicao::Encadeada;
        let c = if encadeada { grandeza::para_si(x.unidade, x.central.v) } else { x.central.v };
        centrais.push(c);
        centrais_si.push(if encadeada { c } else { grandeza::para_si(e.unidade, c) });
        faixas.push(if encadeada { (kmh(53.1), kmh(59.7)) } else { distribuicao::faixa(&e.distribuicao) });
        let u = if encadeada { grandeza::para_si(x.unidade, x.incerteza_padrao.v) } else { x.incerteza_padrao.v };
        let l = v.balanco.iter().find(|l| l.chave == e.chave).unwrap();
        linhas.push(LinhaGum { incerteza: u, z: l.sensibilidade.map(|_| grandeza::para_si(v.unidade, l.contribuicao.v)) });
    }
    let bruta = |s: &ResultadoSaida| {
        let x = |n: &Numero| grandeza::para_si(s.unidade, n.v);
        let p = &s.percentis;
        SaidaBruta {
            central: x(&s.central),
            resumo: Resumo {
                media: x(&s.media),
                desvio: x(&s.desvio),
                minimo: x(&s.minimo),
                maximo: x(&s.maximo),
                percentis: [x(&p.p2_5), x(&p.p5), x(&p.p25), x(&p.p50), x(&p.p75), x(&p.p95), x(&p.p97_5)],
            },
            histograma: (x(&s.minimo), x(&s.maximo), s.histograma.as_ref().map_or(vec![1; 50], |h| h.contagens.clone())),
        }
    };
    let viradas = r
        .viradas
        .iter()
        .enumerate()
        .map(|(i, p)| ViradaBruta {
            condicao: 0,
            entrada: i,
            estado: p.estado,
            valor: p.valor.as_ref().map(|n| if i == X_VF { kmh(n.v) } else { n.v }),
        })
        .collect();
    Bruto {
        n: 200_000,
        validas: r.validas,
        falhas: vec![],
        centrais,
        centrais_si,
        faixas,
        saidas: r.saidas.iter().map(bruta).collect(),
        probabilidades: r.probabilidades.iter().map(|p| ProbBruta { favoraveis: p.favoraveis, validas: p.validas }).collect(),
        gum: GumBruto { central: kmh(v.central.v), incerteza_combinada: kmh(v.gum.as_ref().unwrap().incerteza_combinada.v), linhas },
        viradas,
    }
}

/// Textos iguais; números a 10⁻¹² relativo (a `sensibilidade` da fixture, a 5·10⁻³: ela tem três algarismos).
fn confere(a: &Value, b: &Value, caminho: &str) {
    match (a, b) {
        (Value::Number(x), Value::Number(y)) => {
            let (x, y) = (x.as_f64().unwrap(), y.as_f64().unwrap());
            let tol = if caminho.ends_with(".sensibilidade") { 5e-3 } else { 1e-12 };
            assert!((x - y).abs() <= tol * x.abs().max(y.abs()), "{caminho}: {x} × {y}");
        }
        (Value::Array(x), Value::Array(y)) => {
            assert_eq!(x.len(), y.len(), "{caminho}");
            for (i, (p, q)) in x.iter().zip(y).enumerate() {
                confere(p, q, &format!("{caminho}[{i}]"));
            }
        }
        (Value::Object(x), Value::Object(y)) => {
            assert_eq!(x.keys().collect::<Vec<_>>(), y.keys().collect::<Vec<_>>(), "{caminho}");
            for (k, p) in x {
                confere(p, &y[k], &format!("{caminho}.{k}"));
            }
        }
        _ => assert_eq!(a, b, "{caminho}"),
    }
}

/// A montagem da fixture: cada texto de número, faixa, probabilidade, balanço, virada, os avisos (os próprios, na
/// ordem, e os da origem com o título dela), a conclusão (o exemplo do contrato, (h)) e os passos de entrada da
/// memória são os da fixture; depois vêm os passos do modelo, com `x` em SI e as casas das saídas.
#[test]
fn montar_reproduz_a_fixture() {
    let d = doc();
    let problema = calculo::problema_de(&d.modelo_id, 1, &d.entradas, d.config.semente, achar_mentira, 0).unwrap();
    let b = bruto_da_fixture(&d);
    let mut r = calculo::montar(&pedido_do_doc(&d), &problema, &b, &ctx()).unwrap();
    let mut f = d.resultado.clone().unwrap();
    let memoria = std::mem::take(&mut r.cenarios[0].memoria);
    let esperada = std::mem::take(&mut f.cenarios[0].memoria);
    confere(&serde_json::to_value(&r).unwrap(), &serde_json::to_value(&f).unwrap(), "resultado");
    assert_eq!(r.avisos, f.avisos);
    assert_eq!(r.conclusao, f.conclusao);
    assert_eq!(
        r.conclusao,
        "Admitidas as entradas e as distribuições do relatório de cálculo anexo, tratadas como independentes, estima-se a velocidade do veículo no \
         início da marca de frenagem em 91,0 km/h, com intervalo de abrangência de 95 % de 84,9 km/h a 97,1 km/h (simulação de Monte Carlo, 200.000 \
         iterações). Nas mesmas condições, a probabilidade de esse valor ser superior a 90 km/h é de 62 % (124.318 de 200.000 iterações)."
    );
    // passos de entrada: μ (uniforme), θ (triangular e rampa), v_f (outro cálculo); d é normal sem corte em m
    assert_eq!(memoria[..4], esperada[..4]);
    assert_eq!(memoria.len(), 5);
    assert_eq!((memoria[4].expressao.clone(), memoria[4].substituido.as_str()), (format!("{:?}", b.centrais_si), "[1, 3]"));
    // os avisos da origem não pedem ciência aqui
    assert_eq!(calculo::pendentes(&r, &d.ciencias), 0);
    assert_eq!(calculo::pendentes(&r, &[]), 2);
    assert_eq!(calculo::destaque(&r, &MENTIRA.descricao()).as_deref(), Some("91,0 km/h · 84,9–97,1"));
}

// ---------------------------------------------------------------------------
// validar: tabela das procedências

fn erros(entradas: &[EntradaVinculada]) -> Vec<(String, Option<String>)> {
    let c = config(vec![limite("limite", Operador::Maior, 90.0)]);
    codigos(&calculo::validar(&pedido(entradas, &[], &c), &ctx()))
}

/// O erro de `simples()` com a entrada `chave` trocada por `e` (nenhum, se vazio).
fn erro_com(e: EntradaVinculada) -> Vec<(String, Option<String>)> {
    let mut es = simples();
    let i = es.iter().position(|x| x.chave == e.chave).unwrap();
    es[i] = e;
    erros(&es)
}

fn so(cod: &str, chave: &str) -> Vec<(String, Option<String>)> {
    vec![par(cod, Some(chave))]
}

#[test]
fn fixture_e_pedido_simples_sem_erro() {
    let d = doc();
    assert!(calculo::validar(&pedido_do_doc(&d), &ctx()).is_empty());
    assert!(calculo::validar_com(&pedido_do_doc(&d), achar_mentira).is_empty());
    assert!(erros(&simples()).is_empty());
    // a ordem das entradas no documento não importa
    let mut ao_contrario = simples();
    ao_contrario.reverse();
    assert!(erros(&ao_contrario).is_empty());
}

#[test]
fn modelo_desconhecido() {
    let c = config(vec![]);
    let es = simples();
    for (id, versao) in [("nao_existe", 1), (frenagem::ID, 2)] {
        let p = PedidoCalculo { modelo_id: id, modelo_versao: versao, entradas: &es, cenarios: &[], config: &c };
        assert_eq!(codigos(&calculo::validar(&p, &ctx())), [par(codigo::MODELO_DESCONHECIDO, None)]);
    }
}

#[test]
fn procedencia_padrao() {
    // exatamente o padrão, na unidade do padrão
    assert!(erro_com(ev("eta", Unidade::Pct, fixo(100.0), Procedencia::Padrao)).is_empty());
    assert_eq!(erro_com(ev("eta", Unidade::Pct, fixo(90.0), Procedencia::Padrao)), so(codigo::VALOR_ALTERADO, "eta"));
    assert_eq!(erro_com(ev("eta", Unidade::Pct, uniforme(99.0, 100.0), Procedencia::Padrao)), so(codigo::VALOR_ALTERADO, "eta"));
    assert_eq!(erro_com(ev("eta", Unidade::Adim, fixo(1.0), Procedencia::Padrao)), so(codigo::UNIDADE_INVALIDA, "eta"));
    // entrada sem padrão
    assert_eq!(erro_com(ev("d", Unidade::M, fixo(63.0), Procedencia::Padrao)), so(codigo::PROCEDENCIA_INVALIDA, "d"));
}

#[test]
fn procedencia_informado() {
    for dist in [fixo(-2.0), uniforme(-3.0, -1.0), normal(-2.0, 0.5), triangular(-3.0, -2.0, -1.0), truncada(-2.0, 0.5, Some(-3.0), None)] {
        assert!(erro_com(ev("theta", Unidade::RampaPct, dist.clone(), informado("Nível"))).is_empty(), "{dist:?}");
        assert!(erro_com(ev("theta", Unidade::Grau, dist.clone(), informado("Nível"))).is_empty(), "{dist:?}");
    }
    // unidade fora das da entrada (θ aceita rampa % e °)
    assert_eq!(erro_com(ev("theta", Unidade::Rad, fixo(0.01), informado("f"))), so(codigo::UNIDADE_INVALIDA, "theta"));
    assert_eq!(erro_com(ev("d", Unidade::KmH, fixo(63.0), informado("f"))), so(codigo::UNIDADE_INVALIDA, "d"));
    // encadeada sem cálculo de origem
    assert_eq!(erro_com(ev("v_f", Unidade::MS, Distribuicao::Encadeada, informado("f"))), so(codigo::ENTRADA_INVALIDA, "v_f"));
    // distribuição inválida
    assert_eq!(erro_com(ev("mu", Unidade::Adim, uniforme(0.8, 0.7), informado("f"))), so(codigo::ENTRADA_INVALIDA, "mu"));
    assert_eq!(erro_com(ev("mu", Unidade::Adim, normal(0.8, 0.0), informado("f"))), so(codigo::ENTRADA_INVALIDA, "mu"));
}

#[test]
fn procedencia_biblioteca() {
    use NivelConferencia::{NaoConferida, SecundariaAberta};
    let mu = |dist: Distribuicao, copia: Distribuicao| ev("mu", Unidade::Adim, dist, biblioteca_com(copia, SecundariaAberta));
    // exatamente a da cópia
    assert!(erro_com(mu(uniforme(0.7, 0.8), uniforme(0.7, 0.8))).is_empty());
    assert!(erro_com(ev("mu", Unidade::Adim, uniforme(0.7, 0.8), biblioteca_com(uniforme(0.7, 0.8), NaoConferida))).is_empty());
    assert_eq!(erro_com(mu(uniforme(0.7, 0.81), uniforme(0.7, 0.8))), so(codigo::VALOR_ALTERADO, "mu"));
    assert_eq!(erro_com(mu(normal(0.75, 0.03), uniforme(0.7, 0.8))), so(codigo::VALOR_ALTERADO, "mu"));
    // cópia de valor fixo: a incerteza do perito em torno dele
    for dist in [fixo(0.8), normal(0.8, 0.05), uniforme(0.75, 0.85), uniforme(0.8, 0.9), triangular(0.7, 0.8, 0.8), truncada(0.8, 0.05, None, Some(0.85))] {
        assert!(erro_com(mu(dist.clone(), fixo(0.8))).is_empty(), "{dist:?}");
    }
    for dist in [fixo(0.81), normal(0.81, 0.05), uniforme(0.81, 0.9), triangular(0.6, 0.7, 0.79)] {
        assert_eq!(erro_com(mu(dist.clone(), fixo(0.8))), so(codigo::VALOR_ALTERADO, "mu"), "{dist:?}");
    }
    // grandeza da biblioteca que não abastece a entrada; unidade diferente da cópia; entrada que não aceita biblioteca
    let Procedencia::Biblioteca(mut b) = biblioteca_com(fixo(0.8), SecundariaAberta) else { panic!() };
    b.entrada.grandeza = frenagem::BIB_GRAVIDADE.into();
    assert_eq!(erro_com(ev("mu", Unidade::Adim, fixo(0.8), Procedencia::Biblioteca(b.clone()))), so(codigo::ORIGEM_INVALIDA, "mu"));
    b.entrada.grandeza = frenagem::BIB_ATRITO.into();
    b.entrada.unidade = Unidade::Pct;
    assert_eq!(erro_com(ev("mu", Unidade::Adim, fixo(0.8), Procedencia::Biblioteca(b))), so(codigo::UNIDADE_INVALIDA, "mu"));
    let Procedencia::Biblioteca(mut t) = biblioteca_com(fixo(1.0), SecundariaAberta) else { panic!() };
    t.entrada.unidade = Unidade::RampaPct;
    assert_eq!(erro_com(ev("theta", Unidade::RampaPct, fixo(1.0), Procedencia::Biblioteca(t))), so(codigo::PROCEDENCIA_INVALIDA, "theta"));
}

/// Croqui pelo traçado e descontado do entre-eixos (D-C): o centro tem de ser `T − e`, e o traçado o refeito.
#[test]
fn procedencia_croqui() {
    let d = |dist: Distribuicao, c: ProcCroqui| ev("d", Unidade::M, dist, Procedencia::Croqui(c));
    // descontado: 30,1 − 2,6 = 27,5
    for dist in [fixo(27.5), normal(27.5, 0.5), uniforme(27.0, 28.0), triangular(27.5, 27.5, 28.0), truncada(27.5, 0.5, Some(27.0), None)] {
        assert!(erro_com(d(dist.clone(), croqui())).is_empty(), "{dist:?}");
    }
    // o centro é o traçado, não o descontado
    assert_eq!(erro_com(d(fixo(30.1), croqui())), so(codigo::VALOR_ALTERADO, "d"));
    assert_eq!(erro_com(d(normal(27.4, 0.5), croqui())), so(codigo::VALOR_ALTERADO, "d"));
    assert_eq!(erro_com(d(uniforme(28.0, 29.0), croqui())), so(codigo::VALOR_ALTERADO, "d"));
    // normal truncada: o corte tem de conter o valor lido, como a faixa (pendência 4 do fecho)
    for dist in [truncada(27.5, 0.5, Some(28.0), Some(29.0)), truncada(27.5, 0.5, None, Some(27.4)), truncada(27.5, 0.5, Some(27.6), None)] {
        assert_eq!(erro_com(d(dist.clone(), croqui())), so(codigo::VALOR_ALTERADO, "d"), "{dist:?}");
    }
    for dist in [truncada(27.5, 0.5, Some(27.5), Some(29.0)), truncada(27.5, 0.5, None, Some(27.5))] {
        assert!(erro_com(d(dist.clone(), croqui())).is_empty(), "{dist:?}");
    }
    // `tracado_m` diferente do refeito dos pontos
    let mut c = croqui();
    c.tracado_m = 30.0;
    assert_eq!(erro_com(d(fixo(27.5), c)), so(codigo::VALOR_ALTERADO, "d"));
    // pelo traçado
    let mut c = croqui();
    c.medida = MedidaCroqui::Tracado;
    assert!(erro_com(d(fixo(30.1), c.clone())).is_empty());
    assert_eq!(erro_com(d(fixo(27.5), c)), so(codigo::VALOR_ALTERADO, "d"));
    // entre-eixos igual ou maior que o traçado: a medida recusa
    for e in [30.1, 31.0] {
        let mut c = croqui();
        c.medida = MedidaCroqui::Descontado { entre_eixos_m: e, padrao: false };
        assert_eq!(erro_com(d(fixo(0.5), c)), so(codigo::ORIGEM_INVALIDA, "d"));
    }
    // desconto em marca que não é de 4 rodas
    let mut c = croqui();
    c.marcas = Some(2);
    assert_eq!(erro_com(d(fixo(27.5), c)), so(codigo::ORIGEM_INVALIDA, "d"));
    // entre-eixos informado
    let mut c = croqui();
    c.medida = MedidaCroqui::Descontado { entre_eixos_m: 2.45, padrao: false };
    assert!(erro_com(d(fixo(30.1 - 2.45), c)).is_empty());
    // croqui é medida em metros: μ não aceita
    assert_eq!(erro_com(ev("mu", Unidade::Adim, fixo(0.8), Procedencia::Croqui(croqui()))), so(codigo::UNIDADE_INVALIDA, "mu"));
}

/// Vídeo com intervalo útil: exatamente a normal do intervalo; sem intervalo útil (inclusive com o valor fora do
/// próprio intervalo), como o croqui, em torno do valor.
#[test]
fn procedencia_video() {
    use TipoMedidaVideo::{Distancia, Velocidade};
    let v_f = |dist: Distribuicao, v: ProcVideo| ev("v_f", Unidade::KmH, dist, Procedencia::Video(v));
    let com = video(Velocidade, 68.0, Some((64.0, 72.0)), &[]);
    assert!(erro_com(v_f(medida_do(&com), com.clone())).is_empty());
    for dist in [fixo(68.0), normal(68.0, 2.0), uniforme(64.0, 72.0)] {
        assert_eq!(erro_com(v_f(dist.clone(), com.clone())), so(codigo::VALOR_ALTERADO, "v_f"), "{dist:?}");
    }
    let sem = video(Velocidade, 68.0, None, &[]);
    for dist in [fixo(68.0), normal(68.0, 2.0), uniforme(60.0, 70.0), triangular(68.0, 68.0, 70.0)] {
        assert!(erro_com(v_f(dist.clone(), sem.clone())).is_empty(), "{dist:?}");
    }
    assert_eq!(erro_com(v_f(fixo(68.1), sem.clone())), so(codigo::VALOR_ALTERADO, "v_f"));
    assert_eq!(erro_com(v_f(truncada(68.0, 2.0, Some(69.0), None), sem.clone())), so(codigo::VALOR_ALTERADO, "v_f"));
    assert!(erro_com(v_f(truncada(68.0, 2.0, Some(60.0), Some(70.0)), sem)).is_empty());
    // valor fora do próprio intervalo: o intervalo não serve; entra fixo ou com a incerteza do perito
    let fora = video(Velocidade, 73.0, Some((60.0, 70.0)), &[]);
    assert_eq!(medida_do(&fora), fixo(73.0));
    assert!(erro_com(v_f(fixo(73.0), fora.clone())).is_empty());
    assert!(erro_com(v_f(normal(73.0, 2.5), fora.clone())).is_empty());
    assert_eq!(erro_com(v_f(uniforme(60.0, 70.0), fora)), so(codigo::VALOR_ALTERADO, "v_f"));
    // unidade: velocidade em km/h, distância em m
    let dist = video(Distancia, 25.0, Some((24.2, 25.8)), &[]);
    assert!(erro_com(ev("d", Unidade::M, medida_do(&dist), Procedencia::Video(dist.clone()))).is_empty());
    assert_eq!(erro_com(ev("v_f", Unidade::MS, fixo(68.0 / 3.6), Procedencia::Video(video(Velocidade, 68.0, None, &[])))), so(codigo::UNIDADE_INVALIDA, "v_f"));
    assert_eq!(erro_com(ev("d", Unidade::M, fixo(68.0), Procedencia::Video(video(Velocidade, 68.0, None, &[])))), so(codigo::UNIDADE_INVALIDA, "d"));
}

fn medida_do(v: &ProcVideo) -> Distribuicao {
    super::medida::distribuicao_do_video(v)
}

/// Outro cálculo: encadeada, no SI da grandeza, saída que existe com a mesma grandeza, e a cópia coerente.
#[test]
fn procedencia_calculo() {
    assert!(erro_com(de_origem(origem())).is_empty());
    // a encadeada vem no SI (m/s), não na unidade de exibição
    assert_eq!(erro_com(ev("v_f", Unidade::KmH, Distribuicao::Encadeada, Procedencia::Calculo(origem()))), so(codigo::UNIDADE_INVALIDA, "v_f"));
    // procedência de cálculo com distribuição própria
    assert_eq!(erro_com(ev("v_f", Unidade::MS, fixo(15.0), Procedencia::Calculo(origem()))), so(codigo::ENTRADA_INVALIDA, "v_f"));
    // entrada que não aceita outro cálculo (d) recusa pela procedência
    assert_eq!(erro_com(ev("d", Unidade::M, Distribuicao::Encadeada, Procedencia::Calculo(origem()))), so(codigo::PROCEDENCIA_INVALIDA, "d"));
    let invalida = |mudar: &dyn Fn(&mut ProcCalculo)| {
        let mut c = origem();
        mudar(&mut c);
        erro_com(de_origem(c))
    };
    let origem_invalida = so(codigo::ORIGEM_INVALIDA, "v_f");
    assert_eq!(invalida(&|c| c.saida = "nao_existe".into()), origem_invalida, "saída que o modelo não tem");
    assert_eq!(invalida(&|c| c.saida = "f".into()), origem_invalida, "saída de outra grandeza");
    assert_eq!(invalida(&|c| c.item = 1), origem_invalida, "item da saída");
    assert_eq!(invalida(&|c| c.modelo_versao = 9), origem_invalida, "modelo desconhecido");
    assert_eq!(invalida(&|c| c.semente = 1 << 53), origem_invalida, "semente além de 2⁵³ − 1");
    // resumo de tamanho errado ou fora da ordem
    assert_eq!(invalida(&|c| { c.resumo.pop(); }), origem_invalida);
    assert_eq!(invalida(&|c| c.resumo.swap(0, 1)), origem_invalida);
    // entrada da cópia que falta, repetida ou inválida pela mesma tabela
    assert_eq!(invalida(&|c| { c.entradas.remove(X_G); }), origem_invalida);
    assert_eq!(invalida(&|c| { let g = c.entradas[X_G].clone(); c.entradas.push(g); }), origem_invalida);
    assert_eq!(invalida(&|c| c.entradas[X_D].distribuicao = fixo(25.0)), origem_invalida, "vídeo com intervalo útil fixado");
    assert_eq!(invalida(&|c| c.entradas[X_G].distribuicao = fixo(9.8)), origem_invalida, "padrão alterado");
    // aviso pericial da origem sem ciência; com ciência; o que veio de um neto já traz a dele
    let sem_fonte = avisos::aviso_da_entrada(codigo::SEM_FONTE, "mu", 0);
    assert_eq!(invalida(&|c| c.avisos.push(sem_fonte.clone())), origem_invalida);
    let ciencia = Ciencia { codigo: codigo::SEM_FONTE.into(), chave: Some("mu".into()), item: Some(0), n: None, ciente_em: "2026-11-25T14:00:00Z".into() };
    assert!(invalida(&|c| { c.avisos.push(sem_fonte.clone()); c.ciencias.push(ciencia.clone()); }).is_empty());
    assert!(invalida(&|c| c.avisos.push(Aviso { origem: Some("Neto".into()), ..sem_fonte.clone() })).is_empty());
    // ressalva e aviso não pedem ciência
    assert!(invalida(&|c| c.avisos.push(avisos::aviso(codigo::GUM_DIVERGE))).is_empty());
}

/// Profundidade de 4 níveis de origem passa; 5 não. Mais de 256 entradas na árvore, também não.
#[test]
fn encadeamento() {
    assert!(erro_com(de_origem(cadeia(4))).is_empty());
    assert_eq!(erro_com(de_origem(cadeia(5))), so(codigo::ENCADEAMENTO, "v_f"));
    // 6 do topo + 6 da origem + 245 a mais = 257
    let mut grande = origem();
    let g = grande.entradas[X_G].clone();
    grande.entradas.extend(std::iter::repeat_n(g, 244));
    assert_eq!(erro_com(de_origem(grande.clone())), so(codigo::ORIGEM_INVALIDA, "v_f"), "256 entradas: a árvore passa, a cópia não");
    grande.entradas.push(grande.entradas[X_G].clone());
    assert_eq!(erro_com(de_origem(grande)), so(codigo::ENCADEAMENTO, "v_f"));
}

/// A mesma semente em dois cálculos da árvore, contando o próprio: no topo e num neto; na origem e no neto.
#[test]
fn semente_repetida() {
    let topo = config(vec![]).semente;
    let neto = |s: u64| copia(2, Some(copia(s, None)));
    assert!(erro_com(de_origem(neto(3))).is_empty());
    assert_eq!(erro_com(de_origem(neto(topo))), so(codigo::SEMENTE_REPETIDA, "v_f"));
    assert_eq!(erro_com(de_origem(neto(2))), so(codigo::SEMENTE_REPETIDA, "v_f"));
    assert_eq!(erro_com(de_origem(copia(topo, None))), so(codigo::SEMENTE_REPETIDA, "v_f"));
    // na mesma entrada: encadeamento antes de semente repetida, semente repetida antes de cópia incoerente
    let mut fundo = cadeia(5);
    fundo.semente = topo;
    assert_eq!(erro_com(de_origem(fundo)), so(codigo::ENCADEAMENTO, "v_f"));
    let mut incoerente = copia(topo, None);
    incoerente.resumo.clear();
    assert_eq!(erro_com(de_origem(incoerente)), so(codigo::SEMENTE_REPETIDA, "v_f"));
}

/// Suporte limitado fora do domínio: η de 90 a 105 % passa de 1; d de 0 a 10 m toca a ponta aberta; θ de −60 %
/// sai de [−30°, 30°]; o corte da normal também conta.
#[test]
fn suporte_fora_do_dominio() {
    assert_eq!(erro_com(ev("eta", Unidade::Pct, uniforme(90.0, 105.0), informado("f"))), so(codigo::ENTRADA_INVALIDA, "eta"));
    assert!(erro_com(ev("eta", Unidade::Pct, uniforme(90.0, 100.0), informado("f"))).is_empty());
    assert!(erro_com(ev("eta", Unidade::Adim, triangular(0.9, 1.0, 1.0), informado("f"))).is_empty());
    assert_eq!(erro_com(ev("d", Unidade::M, uniforme(0.0, 10.0), informado("f"))), so(codigo::ENTRADA_INVALIDA, "d"));
    assert!(erro_com(ev("d", Unidade::M, uniforme(0.1, 10.0), informado("f"))).is_empty());
    assert_eq!(erro_com(ev("theta", Unidade::RampaPct, triangular(-60.0, -2.0, 0.0), informado("f"))), so(codigo::ENTRADA_INVALIDA, "theta"));
    assert!(erro_com(ev("theta", Unidade::RampaPct, triangular(-57.0, -2.0, 0.0), informado("f"))).is_empty());
    assert_eq!(erro_com(ev("eta", Unidade::Pct, truncada(95.0, 5.0, None, Some(101.0)), informado("f"))), so(codigo::ENTRADA_INVALIDA, "eta"));
    assert!(erro_com(ev("eta", Unidade::Pct, truncada(95.0, 5.0, None, Some(100.0)), informado("f"))).is_empty());
    assert_eq!(erro_com(ev("d", Unidade::M, truncada(5.0, 3.0, Some(0.0), None), informado("f"))), so(codigo::ENTRADA_INVALIDA, "d"));
    // o centro (normal sem corte, fixo) fora do domínio é do motor (`centro_fora_do_dominio`)
    assert!(erro_com(ev("eta", Unidade::Pct, fixo(120.0), informado("f"))).is_empty());
    assert!(erro_com(ev("eta", Unidade::Pct, normal(98.0, 5.0), informado("f"))).is_empty());
}

#[test]
fn configuracao() {
    let es = simples();
    let erros_de = |c: ConfigCalculo, cenarios: &[Cenario]| codigos(&calculo::validar(&pedido(&es, cenarios, &c), &ctx()));
    let config_invalida = vec![par(codigo::CONFIG_INVALIDA, None)];
    let com = |mudar: &dyn Fn(&mut ConfigCalculo)| {
        let mut c = config(vec![limite("limite", Operador::Maior, 90.0)]);
        mudar(&mut c);
        erros_de(c, &[])
    };
    assert!(com(&|_| ()).is_empty());
    assert!(com(&|c| c.n = 1_000).is_empty() && com(&|c| c.n = 1_000_000).is_empty());
    assert!(com(&|c| c.semente = (1 << 53) - 1).is_empty());
    assert_eq!(com(&|c| c.n = 999), config_invalida);
    assert_eq!(com(&|c| c.n = 1_000_001), config_invalida);
    assert_eq!(com(&|c| c.semente = 1 << 53), config_invalida);
    assert_eq!(com(&|c| c.condicoes[0].saida = "x".into()), config_invalida);
    assert_eq!(com(&|c| c.condicoes[0].item = 1), config_invalida);
    assert_eq!(com(&|c| c.condicoes[0].unidade = Unidade::M), config_invalida, "unidade de outra grandeza");
    assert_eq!(com(&|c| c.condicoes[0].valor = f64::NAN), config_invalida);
    assert_eq!(com(&|c| c.condicoes[0].valor = f64::INFINITY), config_invalida);
    // a condição pode ser na saída intermediária, em m/s, ou várias com chaves diferentes (até 4)
    assert!(com(&|c| c.condicoes[0].unidade = Unidade::MS).is_empty());
    assert!(com(&|c| c.condicoes[0] = Condicao { saida: "f".into(), unidade: Unidade::Adim, ..limite("f", Operador::Menor, 0.5) }).is_empty());
    let quatro = |c: &mut ConfigCalculo| c.condicoes = (0..4).map(|k| limite(&format!("c{k}"), Operador::Maior, 60.0 + f64::from(k))).collect();
    assert!(com(&quatro).is_empty());
    assert_eq!(com(&|c| { quatro(c); c.condicoes.push(limite("c4", Operador::Maior, 70.0)); }), config_invalida);
    assert_eq!(com(&|c| c.condicoes.push(limite("limite", Operador::Menor, 50.0))), config_invalida, "chave repetida");
    // unidade não proporcional (rampa) numa saída: só θ teria; a de velocidade já recusa pela grandeza
    let mut c = config(vec![limite("limite", Operador::Maior, 90.0)]);
    c.condicoes[0].unidade = Unidade::RampaPct;
    assert_eq!(erros_de(c, &[]), config_invalida);
    // cenários e correlações não são da F0
    let cenario = Cenario { chave: "limite".into(), rotulo: "60 km/h".into(), substituicoes: vec![] };
    assert_eq!(erros_de(config(vec![]), &[cenario]), [par(codigo::NAO_SUPORTADO, None)]);
    let mut c = config(vec![]);
    c.correlacoes.push(Correlacao { a: RefEntrada { chave: "d".into(), item: 0 }, b: RefEntrada { chave: "mu".into(), item: 0 }, r: 0.5 });
    assert_eq!(erros_de(c, &[]), [par(codigo::NAO_SUPORTADO, None)]);
}

/// A ordem dos erros de (c): modelo, configuração, não suportado; por entrada, na ordem em que vieram (cada uma com
/// o primeiro erro que tem); por fim o que falta, na ordem canônica.
#[test]
fn ordem_dos_erros() {
    let mut c = config(vec![]);
    c.n = 10;
    let cenario = Cenario { chave: "x".into(), rotulo: "x".into(), substituicoes: vec![] };
    let es = vec![
        ev("x", Unidade::M, fixo(1.0), informado("f")),
        ev("eta", Unidade::Pct, uniforme(90.0, 105.0), informado("f")),
        ev("d", Unidade::KmH, normal(63.0, 0.5), informado("f")),
        ev("mu", Unidade::Adim, fixo(0.8), Procedencia::Padrao),
        ev("g", Unidade::MS2, fixo(9.8), Procedencia::Padrao),
        de_origem(copia(c.semente, None)),
        ev("eta", Unidade::Pct, fixo(100.0), Procedencia::Padrao),
        EntradaVinculada { item: 1, ..ev("g", Unidade::MS2, fixo(9.81), Procedencia::Padrao) },
    ];
    let obtido = codigos(&calculo::validar(&pedido(&es, &[cenario], &c), &ctx()));
    assert_eq!(
        obtido,
        [
            par(codigo::CONFIG_INVALIDA, None),
            par(codigo::NAO_SUPORTADO, None),
            par(codigo::ENTRADA_DESCONHECIDA, Some("x")),
            par(codigo::ENTRADA_INVALIDA, Some("eta")),
            par(codigo::UNIDADE_INVALIDA, Some("d")),
            par(codigo::PROCEDENCIA_INVALIDA, Some("mu")),
            par(codigo::VALOR_ALTERADO, Some("g")),
            par(codigo::SEMENTE_REPETIDA, Some("v_f")),
            par(codigo::ENTRADA_INVALIDA, Some("eta")),
            par(codigo::ENTRADA_INVALIDA, Some("g")),
            par(codigo::FALTA_ENTRADA, Some("theta")),
        ]
    );
    // cada aviso cita a entrada com o item dela
    let todos = calculo::validar(&pedido(&es, &[], &c), &ctx());
    assert!(todos.iter().all(|a| a.nivel == Nivel::Erro && a.mensagem == avisos::mensagem(&a.codigo)));
    assert_eq!(todos.iter().find(|a| a.chave.as_deref() == Some("g") && a.codigo == codigo::ENTRADA_INVALIDA).unwrap().item, Some(1));
    // o que falta sai na ordem canônica
    let falta = erros(&simples()[X_THETA..]);
    assert_eq!(falta, [par(codigo::FALTA_ENTRADA, Some("d")), par(codigo::FALTA_ENTRADA, Some("mu")), par(codigo::FALTA_ENTRADA, Some("eta"))]);
}

// ---------------------------------------------------------------------------
// preparar

#[test]
fn preparar_na_ordem_canonica() {
    let mut es = simples();
    es.reverse();
    let c = config(vec![]);
    let p = calculo::preparar(&pedido(&es, &[], &c)).unwrap();
    let desc = frenagem::FrenagemV1.descricao();
    let nomes: Vec<&str> = p.entradas.iter().map(|e| e.chave.as_str()).collect();
    assert_eq!(nomes, ["d", "mu", "eta", "theta", "v_f", "g"]);
    assert_eq!((p.semente, p.modelo.descricao().id.as_str()), (c.semente, frenagem::ID));
    for (m, d) in p.entradas.iter().zip(&desc.entradas) {
        let e = simples().into_iter().find(|e| e.chave == m.chave).unwrap();
        assert_eq!((m.item, m.unidade, m.dominio), (0, e.unidade, d.dominio), "{}", m.chave);
        let Fonte::Parametrica(dist) = &m.fonte else { panic!("{}", m.chave) };
        assert_eq!(dist, &e.distribuicao);
    }
    assert_eq!(p.forma.entradas().len(), 6);
}

/// A entrada encadeada vira o problema da origem, com a semente e as entradas da cópia, recursivo.
#[test]
fn preparar_encadeada_com_a_semente_da_origem() {
    let d = doc();
    let p = calculo::preparar(&pedido_do_doc(&d)).unwrap();
    let Fonte::Encadeada { origem, saida } = &p.entradas[X_VF].fonte else { panic!() };
    assert_eq!((origem.semente, *saida, p.semente), (1_357_913_579_135_791, frenagem::Y_V, d.config.semente));
    assert_eq!(p.entradas[X_VF].unidade, Unidade::MS);
    let Fonte::Parametrica(dist) = &origem.entradas[X_D].fonte else { panic!() };
    assert_eq!(dist, &origem_doc_entrada(X_D).distribuicao);
    // dois níveis abaixo
    let es: Vec<EntradaVinculada> = simples().into_iter().map(|e| if e.chave == "v_f" { de_origem(copia(2, Some(copia(3, None)))) } else { e }).collect();
    let c = config(vec![]);
    let p = calculo::preparar(&pedido(&es, &[], &c)).unwrap();
    let Fonte::Encadeada { origem, .. } = &p.entradas[X_VF].fonte else { panic!() };
    let Fonte::Encadeada { origem: neto, .. } = &origem.entradas[X_VF].fonte else { panic!() };
    assert_eq!((origem.semente, neto.semente), (2, 3));
    // profundidade e entrada que falta
    let es = |c: ProcCalculo| -> Vec<EntradaVinculada> { simples().into_iter().map(|e| if e.chave == "v_f" { de_origem(c.clone()) } else { e }).collect() };
    assert!(calculo::preparar(&pedido(&es(cadeia(4)), &[], &c)).is_ok());
    let erro = calculo::preparar(&pedido(&es(cadeia(5)), &[], &c)).err().unwrap().to_string();
    assert!(erro.contains(codigo::ENCADEAMENTO), "{erro}");
    let erro = calculo::preparar(&pedido(&simples()[1..], &[], &c)).err().unwrap().to_string();
    assert_eq!(erro, "validation error: falta_entrada: d");
}

fn origem_doc_entrada(i: usize) -> EntradaVinculada {
    origem().entradas[i].clone()
}

// ---------------------------------------------------------------------------
// calcular: incompleto, inválido, calculado

/// O que o motor de mentira recebeu: N, condições, saída principal, semente.
type Visto = (u32, Vec<CondicaoSi>, usize, u64);

thread_local! {
    static VISTO: RefCell<Option<Visto>> = const { RefCell::new(None) };
}

fn resolver_da_fixture(p: &motor::Pedido) -> Result<Bruto> {
    VISTO.with(|v| *v.borrow_mut() = Some((p.n, p.condicoes.to_vec(), p.principal, p.problema.semente)));
    Ok(bruto_da_fixture(&doc()))
}

fn resolver_fora(_: &motor::Pedido) -> Result<Bruto> {
    Err(avisos::erro(codigo::CENTRO_FORA_DO_DOMINIO, "entrada d 0"))
}

fn resolver_poucas(_: &motor::Pedido) -> Result<Bruto> {
    Err(avisos::erro(codigo::AMOSTRAS_INSUFICIENTES, ""))
}

fn resolver_nao_implementado(_: &motor::Pedido) -> Result<Bruto> {
    Err(avisos::nao_implementado("motor::resolver"))
}

fn resolver_quebrado(_: &motor::Pedido) -> Result<Bruto> {
    Err(SicroError::Database("disco".into()))
}

fn resolver_incoerente(_: &motor::Pedido) -> Result<Bruto> {
    let mut b = bruto_da_fixture(&doc());
    b.centrais.pop();
    Ok(b)
}

#[test]
fn incompleto_invalido_e_calculado() {
    let versoes = |c: &calculo::Calculado| (c.versoes.sicro.clone(), c.versoes.motor, c.versoes.biblioteca.clone());
    let esperadas = ("6.4.0".to_string(), VERSAO_MOTOR, biblioteca::biblioteca().versao.clone());
    // só falta entrada: incompleto, com os problemas da fixture
    let inc: CalculoDoc = fixture("calculo-incompleto.json");
    let c = calculo::calcular_com(&pedido_do_doc(&inc), &ctx(), achar_mentira, resolver_da_fixture).unwrap();
    assert_eq!((c.estado, c.resultado.is_none(), &c.problemas), (EstadoCalculo::Incompleto, true, &inc.problemas));
    assert_eq!(versoes(&c), esperadas);
    // falta entrada e outro erro: inválido, com todos
    let mut es = inc.entradas.clone();
    es.push(ev("d", Unidade::KmH, fixo(63.0), informado("f")));
    let c = calculo::calcular_com(&pedido(&es, &[], &inc.config), &ctx(), achar_mentira, resolver_da_fixture).unwrap();
    assert_eq!(c.estado, EstadoCalculo::Invalido);
    assert_eq!(codigos(&c.problemas), [par(codigo::UNIDADE_INVALIDA, Some("d")), par(codigo::FALTA_ENTRADA, Some("mu"))]);
    // calculado: o motor recebe N, a semente, a condição em SI e a saída principal; o resultado é o da montagem
    let d = doc();
    let c = calculo::calcular_com(&pedido_do_doc(&d), &ctx(), achar_mentira, resolver_da_fixture).unwrap();
    assert_eq!((c.estado, c.problemas.len(), versoes(&c)), (EstadoCalculo::Calculado, 0, esperadas.clone()));
    let (n, condicoes, principal, semente) = VISTO.with(|v| v.borrow_mut().take()).unwrap();
    assert_eq!((n, principal, semente), (200_000, frenagem::Y_V, d.config.semente));
    assert_eq!(condicoes, [CondicaoSi { saida: frenagem::Y_V, operador: Operador::Maior, valor: 90.0 / 3.6 }]);
    let problema = calculo::problema_de(&d.modelo_id, 1, &d.entradas, d.config.semente, achar_mentira, 0).unwrap();
    let montado = calculo::montar(&pedido_do_doc(&d), &problema, &bruto_da_fixture(&d), &ctx()).unwrap();
    assert_eq!(c.resultado, Some(montado));
}

/// Erro do motor que é do pedido vira problema pelo código (com a entrada, se o detalhe a cita); o resto é `Err`.
#[test]
fn erros_do_motor() {
    let d = doc();
    let p = pedido_do_doc(&d);
    let c = calculo::calcular_com(&p, &ctx(), achar_mentira, resolver_fora).unwrap();
    assert_eq!((c.estado, codigos(&c.problemas)), (EstadoCalculo::Invalido, vec![par(codigo::CENTRO_FORA_DO_DOMINIO, Some("d"))]));
    assert_eq!((c.problemas[0].item, c.problemas[0].nivel), (Some(0), Nivel::Erro));
    let c = calculo::calcular_com(&p, &ctx(), achar_mentira, resolver_poucas).unwrap();
    assert_eq!((c.estado, codigos(&c.problemas)), (EstadoCalculo::Invalido, vec![par(codigo::AMOSTRAS_INSUFICIENTES, None)]));
    for r in [resolver_nao_implementado as calculo::Resolver, resolver_quebrado, resolver_incoerente] {
        assert!(calculo::calcular_com(&p, &ctx(), achar_mentira, r).is_err());
    }
    // a memória do modelo que falha no centro também é do pedido
    let mut b = bruto_da_fixture(&d);
    b.centrais_si[X_D] = -1.0;
    let problema = calculo::problema_de(&d.modelo_id, 1, &d.entradas, d.config.semente, achar_mentira, 0).unwrap();
    let e = calculo::montar(&p, &problema, &b, &ctx()).unwrap_err().to_string();
    assert_eq!(e, "validation error: centro_fora_do_dominio: modelo arrasto_nao_positivo");
}

// ---------------------------------------------------------------------------
// montar: unidades e casas (D-A)

/// Todo número da saída de velocidade sai em km/h (SI × 3,6), inclusive o GUM, o histograma, a contribuição; a
/// entrada encadeada também (central, incerteza, faixa, virada, sensibilidade).
#[test]
fn conversao_para_a_unidade_de_exibicao() {
    let mut es = simples();
    es[X_VF] = de_origem(origem());
    let condicoes = [limite("limite", Operador::Maior, 110.0)];
    let mut b = bruto_de(&es, 1);
    b.viradas[X_VF] = ViradaBruta { condicao: 0, entrada: X_VF, estado: EstadoVirada::NaFaixa, valor: Some(14.5) };
    let r = montar_com(&es, &condicoes, &b);
    let v = saida(&r, "v");
    let sb = &b.saidas[0];
    let pares = [
        (&v.central, sb.central),
        (&v.media, sb.resumo.media),
        (&v.desvio, sb.resumo.desvio),
        (&v.minimo, sb.resumo.minimo),
        (&v.maximo, sb.resumo.maximo),
        (&v.percentis.p2_5, sb.resumo.percentis[0]),
        (&v.percentis.p50, sb.resumo.percentis[3]),
        (&v.percentis.p97_5, sb.resumo.percentis[6]),
    ];
    for (n, si) in pares {
        assert_eq!(n.v, si * 3.6);
    }
    assert_eq!((v.central.t.as_str(), v.desvio.t.as_str(), v.unidade), ("113,2", "4,4", Unidade::KmH));
    let h = v.histograma.as_ref().unwrap();
    assert_eq!((h.min, h.max), (sb.histograma.0 * 3.6, sb.histograma.1 * 3.6));
    let g = v.gum.as_ref().unwrap();
    assert_eq!(g.incerteza_combinada.v, b.gum.incerteza_combinada * 3.6);
    assert_eq!(g.intervalo_min.v, (b.gum.central - Z_975 * b.gum.incerteza_combinada) * 3.6);
    assert_eq!(g.intervalo_max.v, (b.gum.central + Z_975 * b.gum.incerteza_combinada) * 3.6);
    assert_eq!((g.intervalo_min.t.as_str(), g.intervalo_max.t.as_str()), ("104,6", "121,8"));
    // contribuição |Z| em km/h; Z de d = 0,1 m/s
    assert_eq!(v.balanco[X_D].contribuicao.v, 0.1 * 3.6);
    // a entrada encadeada (15 m/s ± 0,5 m/s, faixa de 14 a 16 m/s) em km/h
    let vf = entrada(&r, "v_f");
    assert_eq!((vf.unidade, vf.central.v, vf.incerteza_padrao.v), (Unidade::KmH, 15.0 * 3.6, 0.5 * 3.6));
    assert_eq!((vf.central.t.as_str(), vf.incerteza_padrao.t.as_str(), vf.faixa.as_str()), ("54,0", "1,8", "50,4 – 57,6"));
    assert_eq!(vf.incerteza, OrigemIncerteza::DaFonte);
    let virada = r.cenarios[0].viradas.iter().find(|p| p.chave == "v_f").unwrap();
    assert_eq!((virada.unidade, virada.valor.as_ref().unwrap().t.as_str(), virada.condicao.as_str()), (Unidade::KmH, "52,2", "limite"));
    assert!((virada.valor.as_ref().unwrap().v - 52.2).abs() < 1e-12);
    // sensibilidade de v_f: Z = 0,5 m/s = 1,8 km/h sobre u = 1,8 km/h
    let l = &v.balanco[X_VF];
    assert!((l.sensibilidade.unwrap() - 1.0).abs() < 1e-12);
    assert_eq!(l.sensibilidade_texto.as_deref(), Some("1,00 km/h por km/h"));
    assert_eq!(l.incerteza_padrao, vf.incerteza_padrao);
    // a saída adimensional não converte
    let f = saida(&r, "f");
    assert_eq!((f.central.v, f.central.t.as_str(), f.desvio.t.as_str()), (0.8, "0,800", "0,012"));
}

/// Casas de D-A: incerteza 0 (quatro significativos), 9,96 (vira 10, sem casa) e valor negativo com U+2212.
#[test]
fn casas_de_cada_campo() {
    let es = simples();
    let mut b = bruto_de(&es, 0);
    // sem incerteza: 4 significativos do central
    b.saidas[0].resumo = resumo(kmh(113.205_43), 0.0);
    b.saidas[0].central = kmh(113.205_43);
    let v = saida(&montar_com(&es, &[], &b), "v").clone();
    assert_eq!((v.central.t.as_str(), v.desvio.t.as_str(), v.percentis.p97_5.t.as_str()), ("113,2", "0,0", "113,2"));
    // incerteza 9,96: casas 0
    b.saidas[0].resumo = resumo(kmh(113.205_43), kmh(9.96));
    let v = saida(&montar_com(&es, &[], &b), "v").clone();
    assert_eq!((v.central.t.as_str(), v.desvio.t.as_str(), v.media.t.as_str()), ("113", "10", "113"));
    assert_eq!(v.balanco[X_D].contribuicao.t, "0");
    // saída negativa
    b.saidas[1] = SaidaBruta { central: -0.25, resumo: resumo(-0.25, 0.012), histograma: (-0.3, -0.2, vec![1; 50]) };
    let f = saida(&montar_com(&es, &[], &b), "f").clone();
    assert_eq!((f.central.t.as_str(), f.percentis.p2_5.t.as_str()), ("−0,250", "−0,274"));
    assert!(!f.central.t.contains('-'));
    // entradas: u > 0 nas casas da incerteza; 9,96 m vira 10; negativa com U+2212; u = 0 digitada como digitada
    let es = vec![
        ev("d", Unidade::M, normal(63.0, 9.96), informado("f")),
        ev("mu", Unidade::Adim, uniforme(0.7, 0.8), informado("f")),
        ev("eta", Unidade::Pct, fixo(87.5), informado("f")),
        ev("theta", Unidade::RampaPct, triangular(-3.0, -2.0, -1.0), informado("f")),
        ev("v_f", Unidade::KmH, fixo(0.0), Procedencia::Padrao),
        ev("g", Unidade::MS2, fixo(9.80665), informado("f")),
    ];
    let r = montar(&es);
    let t = |c: &str| {
        let e = entrada(&r, c);
        (e.central.t.clone(), e.incerteza_padrao.t.clone(), e.faixa.clone())
    };
    assert_eq!(t("d"), ("63".into(), "10".into(), "u = 10".into()));
    assert_eq!(t("mu"), ("0,750".into(), "0,029".into(), "0,7 – 0,8".into()));
    assert_eq!(t("eta"), ("87,5".into(), "0".into(), "fixo".into()));
    assert_eq!(t("theta"), ("−2,00".into(), "0,41".into(), "−3 a −1".into()));
    assert_eq!(t("v_f"), ("0".into(), "0".into(), "fixo".into()));
    assert_eq!(t("g"), ("9,80665".into(), "0".into(), "fixo".into()));
    assert_eq!(entrada(&r, "eta").incerteza_padrao.v, 0.0);
}

/// Número calculado sem incerteza (croqui, vídeo, outro cálculo) nas casas da unidade; o digitado, como digitado.
#[test]
fn entrada_fixa_medida_e_digitada() {
    let l = 27.935_425_362_319_21;
    let mut c = croqui();
    c.medida = MedidaCroqui::Tracado;
    let mut es = simples();
    es[X_D] = ev("d", Unidade::M, fixo(l), Procedencia::Croqui(c));
    es[X_VF] = ev("v_f", Unidade::KmH, fixo(68.04), Procedencia::Video(video(TipoMedidaVideo::Velocidade, 68.04, None, &[])));
    let r = montar(&es);
    assert_eq!((entrada(&r, "d").central.t.as_str(), entrada(&r, "d").central.v), ("27,94", l));
    assert_eq!(entrada(&r, "v_f").central.t, "68,0");
    // o mesmo número digitado sai como foi digitado
    es[X_D] = ev("d", Unidade::M, fixo(l), informado("Trena"));
    es[X_VF] = ev("v_f", Unidade::KmH, fixo(68.04), informado("Tacógrafo"));
    let r = montar(&es);
    assert_eq!((entrada(&r, "d").central.t.as_str(), entrada(&r, "v_f").central.t.as_str()), ("27,93542536231921", "68,04"));
    // biblioteca de valor fixo: digitado
    es[X_MU] = ev("mu", Unidade::Adim, fixo(0.8), biblioteca_com(fixo(0.8), NivelConferencia::SecundariaAberta));
    assert_eq!(entrada(&montar(&es), "mu").central.t, "0,8");
    // outro cálculo sem incerteza: casas da unidade de exibição (km/h, 1)
    es[X_VF] = de_origem(origem());
    let mut b = bruto_de(&es, 0);
    b.gum.linhas[X_VF].incerteza = 0.0;
    b.gum.linhas[X_VF].z = None;
    b.centrais_si[X_VF] = 15.523_456;
    let r = montar_com(&es, &[], &b);
    assert_eq!((entrada(&r, "v_f").central.t.as_str(), entrada(&r, "v_f").incerteza_padrao.t.as_str()), ("55,9", "0"));
    // a faixa da origem (14 a 16 m/s) nas casas da unidade, como o central
    assert_eq!(entrada(&r, "v_f").faixa, "50,4 – 57,6");
}

/// Faixa de cada distribuição: fixo; uniforme e triangular como digitadas; normal (digitada, truncada, sobre uma
/// medida) pela incerteza-padrão; normal do vídeo pelo intervalo de 95 % adotado; encadeada pelo P2,5–P97,5 da origem.
#[test]
fn faixa_de_cada_distribuicao() {
    let mut c = croqui();
    c.medida = MedidaCroqui::Tracado;
    let com = video(TipoMedidaVideo::Velocidade, 68.0, Some((64.0, 72.0)), &[]);
    let es = vec![
        ev("d", Unidade::M, normal(30.1, 0.4), Procedencia::Croqui(c)),
        ev("mu", Unidade::Adim, truncada(0.8, 0.1, Some(0.75), Some(1.2)), informado("f")),
        ev("eta", Unidade::Pct, uniforme(90.0, 100.0), informado("f")),
        ev("theta", Unidade::RampaPct, triangular(-3.0, -2.0, -1.0), informado("f")),
        ev("v_f", Unidade::KmH, medida_do(&com), Procedencia::Video(com)),
        ev("g", Unidade::MS2, fixo(9.81), Procedencia::Padrao),
    ];
    let r = montar(&es);
    let faixas: Vec<&str> = r.cenarios[0].entradas.iter().map(|e| e.faixa.as_str()).collect();
    assert_eq!(faixas, ["u = 0,40", "u = 0,10", "90 – 100", "−3 a −1", "64,0 – 72,0", "fixo"]);
    // a do vídeo é o intervalo gravado quando ele é simétrico; o assimétrico mostra o adotado (68 ± 5 = 63 a 73)
    let assim = video(TipoMedidaVideo::Velocidade, 68.0, Some((60.0, 70.0)), &[]);
    let mut es2 = es.clone();
    es2[X_VF] = ev("v_f", Unidade::KmH, medida_do(&assim), Procedencia::Video(assim));
    assert_eq!(entrada(&montar(&es2), "v_f").faixa, "63,0 – 73,0");
    // encadeada: a faixa da origem no Bruto (SI), em km/h
    es2[X_VF] = de_origem(origem());
    let mut b = bruto_de(&es2, 0);
    b.faixas[X_VF] = (kmh(53.1), kmh(59.7));
    assert_eq!(entrada(&montar_com(&es2, &[], &b), "v_f").faixa, "53,1 – 59,7");
}

/// Histograma, GUM e balanço só na saída principal; o balanço com uma linha por entrada.
#[test]
fn so_a_principal_tem_histograma_gum_e_balanco() {
    let r = montar(&simples());
    let (v, f) = (saida(&r, "v"), saida(&r, "f"));
    assert!(v.histograma.is_some() && v.gum.is_some() && v.balanco.len() == 6);
    assert!(f.histograma.is_none() && f.gum.is_none() && f.balanco.is_empty());
    let h = v.histograma.as_ref().unwrap();
    assert_eq!(h.contagens, bruto_de(&simples(), 0).saidas[0].histograma.2);
}

/// Frações somam 1; entrada fixa com fração e contribuição zero e sem sensibilidade; soma zero dá fração 0;
/// sensibilidade com a unidade da linha.
#[test]
fn balanco_de_incerteza() {
    let mut es = simples();
    es[X_ETA] = ev("eta", Unidade::Pct, uniforme(90.0, 100.0), informado("f"));
    let r = montar(&es);
    let v = saida(&r, "v");
    let soma: f64 = v.balanco.iter().map(|l| l.fracao).sum();
    assert!((soma - 1.0).abs() < 1e-15);
    // Z = 0,1, 0,2 e 0,3 m/s: frações 1/14, 4/14, 9/14
    let fr: Vec<f64> = v.balanco.iter().map(|l| l.fracao).collect();
    for (obtido, esperado) in fr[..3].iter().zip([1.0 / 14.0, 4.0 / 14.0, 9.0 / 14.0]) {
        assert!((obtido - esperado).abs() < 1e-15);
    }
    let textos: Vec<&str> = v.balanco.iter().map(|l| l.fracao_texto.as_str()).collect();
    assert_eq!(textos, ["7 %", "29 %", "64 %", "0 %", "0 %", "0 %"]);
    let g = &v.balanco[X_G];
    assert_eq!((g.sensibilidade, g.sensibilidade_texto.as_deref(), g.contribuicao.t.as_str(), g.fracao), (None, None, "0,0", 0.0));
    // sensibilidade = Z(km/h)/u, na unidade da linha: d em m, μ adimensional, η em %
    let s = |c: usize| v.balanco[c].sensibilidade_texto.clone().unwrap();
    assert_eq!(s(X_D), "0,720 km/h por m");
    assert_eq!(s(X_MU), "24,9 km/h");
    assert_eq!(s(X_ETA), "0,374 km/h por %");
    assert!((v.balanco[X_D].sensibilidade.unwrap() - 0.36 / 0.5).abs() < 1e-12);
    // Z nulo (modelo insensível na faixa): soma 0 dá fração 0, não NaN
    let mut b = bruto_de(&es, 0);
    for l in &mut b.gum.linhas {
        l.z = l.z.map(|_| 0.0);
    }
    let r = montar_com(&es, &[], &b);
    assert!(saida(&r, "v").balanco.iter().all(|l| l.fracao == 0.0 && l.fracao_texto == "0 %"));
    assert_eq!(saida(&r, "v").balanco[X_D].sensibilidade_texto.as_deref(), Some("0,00 km/h por m"));
    // sem nenhum Z (o modelo falhou dos dois lados): sem sensibilidade
    for l in &mut b.gum.linhas {
        l.z = None;
    }
    let r = montar_com(&es, &[], &b);
    assert!(saida(&r, "v").balanco.iter().all(|l| l.fracao == 0.0 && l.sensibilidade.is_none() && l.contribuicao.v == 0.0));
}

/// Virada nos três estados, nas casas da entrada (com u = 0, quatro significativos).
#[test]
fn ponto_de_virada() {
    let es = simples();
    let condicoes = [limite("limite", Operador::Maior, 110.0), limite("lento", Operador::Menor, 60.0)];
    let mut b = bruto_de(&es, 2);
    b.viradas[X_D] = ViradaBruta { condicao: 0, entrada: X_D, estado: EstadoVirada::NaFaixa, valor: Some(61.234) };
    b.viradas[X_MU] = ViradaBruta { condicao: 0, entrada: X_MU, estado: EstadoVirada::ForaDaFaixa, valor: Some(0.912_34) };
    b.viradas[X_G] = ViradaBruta { condicao: 0, entrada: X_G, estado: EstadoVirada::ForaDaFaixa, valor: Some(9.783_21) };
    let r = montar_com(&es, &condicoes, &b);
    let vs = &r.cenarios[0].viradas;
    assert_eq!(vs.len(), 12);
    let vistas: Vec<(&str, &str, EstadoVirada, Option<&str>)> =
        vs[..6].iter().map(|p| (p.condicao.as_str(), p.chave.as_str(), p.estado, p.valor.as_ref().map(|n| n.t.as_str()))).collect();
    assert_eq!(vistas[X_D], ("limite", "d", EstadoVirada::NaFaixa, Some("61,23")));
    assert_eq!(vistas[X_MU], ("limite", "mu", EstadoVirada::ForaDaFaixa, Some("0,912")));
    assert_eq!(vistas[X_G], ("limite", "g", EstadoVirada::ForaDaFaixa, Some("9,783")));
    assert_eq!(vistas[X_ETA], ("limite", "eta", EstadoVirada::NaoVira, None));
    assert!(vs[6..].iter().all(|p| p.condicao == "lento"));
    assert_eq!((vs[X_MU].valor.as_ref().unwrap().v, vs[X_D].unidade), (0.912_34, Unidade::M));
}

/// Probabilidade: "< 1 %", "> 99 %"; erro-padrão √(p(1 − p)/M) em %, dois significativos; "—" com 0 e com M.
#[test]
fn probabilidade_e_erro_padrao() {
    let es = simples();
    let casos = [(124_318, "62 %", "0,11 %"), (0, "< 1 %", "—"), (200_000, "> 99 %", "—"), (1_000, "< 1 %", "0,016 %"), (199_990, "> 99 %", "0,0016 %")];
    let condicoes: Vec<Condicao> = (0..casos.len()).map(|k| limite(&format!("c{k}"), Operador::Maior, 100.0)).collect();
    let mut b = bruto_de(&es, casos.len());
    for (p, (k, _, _)) in b.probabilidades.iter_mut().zip(casos) {
        p.favoraveis = k;
    }
    // a montagem não confere o limite de 4 condições (é da validação)
    let r = montar_com(&es, &condicoes, &b);
    let todas = &r.cenarios[0].probabilidades;
    assert_eq!(todas.iter().map(|p| p.chave.as_str()).collect::<Vec<_>>(), ["c0", "c1", "c2", "c3", "c4"]);
    for (p, (k, texto, erro)) in todas.iter().zip(casos) {
        let m = 200_000.0;
        let esperado = (f64::from(k) / m * (1.0 - f64::from(k) / m) / m).sqrt();
        assert_eq!((p.favoraveis, p.validas, p.texto.as_str(), p.erro_padrao_texto.as_str()), (k, 200_000, texto, erro), "{k}");
        assert_eq!(p.p, f64::from(k) / m);
        assert!((p.erro_padrao - esperado).abs() <= 1e-15 * esperado.max(1e-300), "{k}");
    }
    assert_eq!(todas[0].erro_padrao, 0.001_084_471_926_561_494_7);
}

// ---------------------------------------------------------------------------
// montar: avisos do resultado (contrato, (c))

/// Cada regra dos dois lados.
#[test]
fn avisos_de_cada_regra() {
    let base = simples();
    let com = |mudar: &dyn Fn(&mut Vec<EntradaVinculada>)| {
        let mut es = base.clone();
        mudar(&mut es);
        montar(&es)
    };
    // sem_incerteza: d (sempre) fixo; η (fora do padrão) fixo e informado; g (nunca) fixo informado não
    let r = com(&|es| es[X_D].distribuicao = fixo(63.0));
    assert!(tem(&r, codigo::SEM_INCERTEZA));
    assert!(!tem(&com(&|_| ()), codigo::SEM_INCERTEZA));
    let r = com(&|es| es[X_ETA] = ev("eta", Unidade::Pct, fixo(90.0), informado("f")));
    assert_eq!(r.avisos.iter().filter(|a| a.codigo == codigo::SEM_INCERTEZA).map(|a| a.chave.as_deref()).collect::<Vec<_>>(), [Some("eta")]);
    assert!(!tem(&com(&|es| es[X_G] = ev("g", Unidade::MS2, fixo(9.8), informado("f"))), codigo::SEM_INCERTEZA));
    // sem_fonte: fonte só de espaços
    assert!(tem(&com(&|es| es[X_D].procedencia = informado(" \t \n")), codigo::SEM_FONTE));
    assert!(!tem(&com(&|es| es[X_D].procedencia = informado(" Trena ")), codigo::SEM_FONTE));
    // nao_conferida
    let mu = |c| ev("mu", Unidade::Adim, uniforme(0.7, 0.8), biblioteca_com(uniforme(0.7, 0.8), c));
    assert!(tem(&com(&|es| es[X_MU] = mu(NivelConferencia::NaoConferida)), codigo::NAO_CONFERIDA));
    assert!(!tem(&com(&|es| es[X_MU] = mu(NivelConferencia::PrimariaAberta)), codigo::NAO_CONFERIDA));
    // marca_sem_desconto e entre_eixos_padrao
    let marca = |marcas: Option<u32>, medida: MedidaCroqui| {
        let mut c = croqui();
        c.marcas = marcas;
        c.medida = medida;
        com(&move |es| es[X_D] = ev("d", Unidade::M, normal(30.0, 0.5), Procedencia::Croqui(c.clone())))
    };
    let r = marca(Some(4), MedidaCroqui::Tracado);
    assert!(tem(&r, codigo::MARCA_SEM_DESCONTO) && !tem(&r, codigo::ENTRE_EIXOS_PADRAO));
    assert!(!tem(&marca(Some(2), MedidaCroqui::Tracado), codigo::MARCA_SEM_DESCONTO));
    let r = marca(Some(4), MedidaCroqui::Descontado { entre_eixos_m: 2.6, padrao: true });
    assert!(!tem(&r, codigo::MARCA_SEM_DESCONTO) && tem(&r, codigo::ENTRE_EIXOS_PADRAO));
    assert!(!tem(&marca(Some(4), MedidaCroqui::Descontado { entre_eixos_m: 2.45, padrao: false }), codigo::ENTRE_EIXOS_PADRAO));
    // vídeo: assimetria 0,3 avisa, 0,2 não; normal aproximada com intervalo útil; ressalvas próprias
    let vf = |v: ProcVideo| com(&move |es| es[X_VF] = ev("v_f", Unidade::KmH, medida_do(&v), Procedencia::Video(v.clone())));
    let r = vf(video(TipoMedidaVideo::Velocidade, 66.5, Some((60.0, 70.0)), &[]));
    assert!(tem(&r, codigo::VIDEO_ASSIMETRICA) && tem(&r, codigo::VIDEO_NORMAL_APROXIMADA) && !tem(&r, codigo::VIDEO_COM_RESSALVAS));
    let r = vf(video(TipoMedidaVideo::Velocidade, 66.0, Some((60.0, 70.0)), &["Marcação manual."]));
    assert!(!tem(&r, codigo::VIDEO_ASSIMETRICA) && tem(&r, codigo::VIDEO_NORMAL_APROXIMADA) && tem(&r, codigo::VIDEO_COM_RESSALVAS));
    let r = vf(video(TipoMedidaVideo::Velocidade, 73.0, Some((60.0, 70.0)), &[]));
    assert!(!tem(&r, codigo::VIDEO_ASSIMETRICA) && !tem(&r, codigo::VIDEO_NORMAL_APROXIMADA) && tem(&r, codigo::SEM_INCERTEZA));
    // as ressalvas da medida valem também sem intervalo útil
    let r = vf(video(TipoMedidaVideo::Velocidade, 66.0, None, &["Marcação manual."]));
    assert!(tem(&r, codigo::VIDEO_COM_RESSALVAS) && !tem(&r, codigo::VIDEO_NORMAL_APROXIMADA));
    // entradas_independentes: duas com incerteza sim, uma não
    assert!(tem(&com(&|_| ()), codigo::ENTRADAS_INDEPENDENTES));
    assert!(!tem(&com(&|es| es[X_D].distribuicao = fixo(63.0)), codigo::ENTRADAS_INDEPENDENTES));
}

#[test]
fn falhas_e_poucas_iteracoes() {
    let es = simples();
    let mut b = bruto_de(&es, 0);
    assert!(!tem(&montar_com(&es, &[], &b), codigo::SIMULACOES_FORA_DO_DOMINIO));
    b.falhas = vec![(avisos::falha::ENTRADA_FORA_DO_DOMINIO.into(), 3), (avisos::falha::ARRASTO_NAO_POSITIVO.into(), 2)];
    b.validas = 199_995;
    let r = montar_com(&es, &[], &b);
    let a = r.avisos.iter().find(|a| a.codigo == codigo::SIMULACOES_FORA_DO_DOMINIO).unwrap();
    assert_eq!((a.n, a.nivel, a.chave.as_deref()), (Some(5), Nivel::Pericial, None));
    let falhas: Vec<(&str, u32)> = r.cenarios[0].falhas.iter().map(|f| (f.codigo.as_str(), f.n)).collect();
    assert_eq!(falhas, [(avisos::falha::ENTRADA_FORA_DO_DOMINIO, 3), (avisos::falha::ARRASTO_NAO_POSITIVO, 2)]);
    assert_eq!(r.cenarios[0].validas, 199_995);
    // o total em texto vem do Rust (pendência 10 do fecho)
    assert_eq!(r.cenarios[0].falhas_texto, "5");
    b.falhas = vec![(avisos::falha::ENTRADA_FORA_DO_DOMINIO.into(), 1_200), (avisos::falha::ARRASTO_NAO_POSITIVO.into(), 8_800)];
    b.validas = 190_000;
    assert_eq!(montar_com(&es, &[], &b).cenarios[0].falhas_texto, "10.000");
    // poucas iterações: 199 999 válidas avisam, 200 000 não; sem incerteza, nunca
    let mut b = bruto_de(&es, 0);
    b.validas = 199_999;
    assert!(tem(&montar_com(&es, &[], &b), codigo::POUCAS_ITERACOES));
    b.validas = 200_000;
    assert!(!tem(&montar_com(&es, &[], &b), codigo::POUCAS_ITERACOES));
    // uma só entrada com incerteza já basta
    let mut uma = es.clone();
    uma[X_D].distribuicao = fixo(63.0);
    let mut b = bruto_de(&uma, 0);
    b.validas = 199_999;
    let r = montar_com(&uma, &[], &b);
    assert!(tem(&r, codigo::POUCAS_ITERACOES) && !tem(&r, codigo::ENTRADAS_INDEPENDENTES));
    let mut fixas = es.clone();
    fixas[X_D].distribuicao = fixo(63.0);
    fixas[X_MU].distribuicao = fixo(0.8);
    let mut b = bruto_de(&fixas, 0);
    b.validas = 1_000;
    b.saidas[0].resumo = resumo(b.saidas[0].central, 0.0);
    let r = montar_com(&fixas, &[], &b);
    assert!(!r.avisos.iter().any(|a| a.codigo == codigo::POUCAS_ITERACOES && a.n.is_none()));
}

/// `gum_diverge`: média do Monte Carlo ou u_c do GUM a mais de 0,1·s; nos dois ramos, dos dois lados.
#[test]
fn gum_diverge_nos_dois_ramos() {
    let es = simples();
    let diverge = |media: f64, uc: f64| {
        let mut b = bruto_de(&es, 0);
        b.gum.central = 10.0;
        b.gum.incerteza_combinada = uc;
        b.saidas[0].resumo = resumo(media, 1.0);
        tem(&montar_com(&es, &[], &b), codigo::GUM_DIVERGE)
    };
    assert!(!diverge(10.0, 1.0));
    assert!(diverge(10.25, 1.0) && diverge(9.75, 1.0));
    assert!(!diverge(10.0625, 1.0) && !diverge(9.9375, 1.0));
    assert!(diverge(10.0, 1.125) && diverge(10.0, 0.875));
    assert!(!diverge(10.0, 1.0625) && !diverge(10.0, 0.9375));
    // sem desvio no Monte Carlo não há comparação
    let mut b = bruto_de(&es, 0);
    b.saidas[0].resumo = resumo(b.gum.central + 1.0, 0.0);
    assert!(!tem(&montar_com(&es, &[], &b), codigo::GUM_DIVERGE));
}

/// `grandeza_repetida`: μ com incerteza no topo e numa origem (em qualquer nível); calado com μ fixo de um dos lados.
#[test]
fn grandeza_repetida() {
    let com_origem = |c: ProcCalculo, mu_topo: Distribuicao| {
        let mut es = simples();
        es[X_MU].distribuicao = mu_topo;
        es[X_VF] = de_origem(c);
        montar(&es)
    };
    let r = com_origem(origem(), uniforme(0.7, 0.8));
    assert_eq!(r.avisos.iter().filter(|a| a.codigo == codigo::GRANDEZA_REPETIDA).map(|a| a.chave.as_deref()).collect::<Vec<_>>(), [Some("mu")]);
    // μ fixo no topo, ou na origem
    assert!(!tem(&com_origem(origem(), fixo(0.75)), codigo::GRANDEZA_REPETIDA));
    let mut fixa = origem();
    fixa.entradas[X_MU].distribuicao = fixo(0.5);
    assert!(!tem(&com_origem(fixa.clone(), uniforme(0.7, 0.8)), codigo::GRANDEZA_REPETIDA));
    // μ com incerteza só no neto
    let mut filho = fixa;
    filho.entradas[X_VF] = de_origem(copia(3, None));
    assert!(tem(&com_origem(filho, uniforme(0.7, 0.8)), codigo::GRANDEZA_REPETIDA));
    // d tem incerteza nos dois níveis, mas não tem grandeza de biblioteca
    assert!(com_origem(origem(), fixo(0.75)).avisos.iter().all(|a| a.codigo != codigo::GRANDEZA_REPETIDA));
}

/// Ordem: pericial, aviso, ressalva; no nível, a do catálogo; no código, a canônica; os do modelo entram na
/// ordem; o contexto do modelo traz os centrais em SI, quem está sem incerteza e quem está no padrão.
#[test]
fn ordem_dos_avisos_e_contexto_do_modelo() {
    let mut es = simples();
    es[X_D] = ev("d", Unidade::M, fixo(4.0), informado(""));
    es[X_MU] = ev("mu", Unidade::Adim, fixo(0.8), informado(""));
    es[X_ETA] = ev("eta", Unidade::Pct, uniforme(90.0, 100.0), informado("f"));
    let r = montar(&es);
    assert_eq!(
        codigos(&r.avisos),
        [
            par(codigo::SEM_INCERTEZA, Some("d")),
            par(codigo::SEM_INCERTEZA, Some("mu")),
            par(codigo::SEM_FONTE, Some("d")),
            par(codigo::SEM_FONTE, Some("mu")),
            par(codigo::MARCA_CURTA, Some("d")),
            par(codigo::POUCAS_ITERACOES, None),
            par(codigo::ENERGIA_ANTES_DA_MARCA, None),
            par(codigo::REPOUSO_NO_FIM_DA_MARCA, None),
            par(codigo::ETA_SEM_REFERENCIA, Some("eta")),
        ]
    );
    // o POUCAS_ITERACOES acima é o do modelo de mentira (n = 7), que vê μ sem incerteza
    assert_eq!(r.avisos[5].n, Some(7));
}

/// Os da origem vêm depois dos próprios, como vieram, com o título da origem (o que já tinha origem fica com a
/// dele) e não contam em `pendentes`.
#[test]
fn avisos_da_origem() {
    let mut c = origem();
    c.avisos.insert(0, avisos::aviso_da_entrada(codigo::SEM_FONTE, "mu", 0));
    c.avisos.push(Aviso { origem: Some("Neto".into()), ..avisos::aviso_da_entrada(codigo::SEM_INCERTEZA, "d", 0) });
    let mut es = simples();
    es[X_VF] = de_origem(c.clone());
    let r = montar(&es);
    let proprios = r.avisos.iter().take_while(|a| a.origem.is_none()).count();
    let deles: Vec<&Aviso> = r.avisos[proprios..].iter().collect();
    assert_eq!(deles.len(), c.avisos.len());
    for (a, b) in deles.iter().zip(&c.avisos) {
        assert_eq!((&a.codigo, &a.chave, a.nivel), (&b.codigo, &b.chave, b.nivel));
    }
    assert_eq!(deles[0].origem.as_deref(), Some("Arrasto depois do impacto"));
    assert_eq!(deles.last().unwrap().origem.as_deref(), Some("Neto"));
    // os dois periciais da origem não contam: só os próprios (aqui, `grandeza_repetida` em μ)
    assert_eq!(deles.iter().filter(|a| a.nivel == Nivel::Pericial).count(), 2);
    let proprios_periciais = r.avisos[..proprios].iter().filter(|a| a.nivel == Nivel::Pericial).count();
    assert_eq!((calculo::pendentes(&r, &[]), proprios_periciais), (1, 1));
}

// ---------------------------------------------------------------------------
// montar: memória de cálculo (D-R)

fn passos_de_entrada(r: &ResultadoCalculo) -> Vec<(String, String, String, String, String)> {
    let m = &r.cenarios[0].memoria;
    m[..m.len() - 1].iter().map(|p| (p.simbolo.clone(), p.expressao.clone(), p.substituido.clone(), p.resultado.clone(), p.typst.clone())).collect()
}

fn p5(s: &str, e: &str, sub: &str, r: &str, t: &str) -> (String, String, String, String, String) {
    (s.into(), e.into(), sub.into(), r.into(), t.into())
}

/// `simples()` com μ fixo: nenhuma entrada com passo (d é normal sem corte; o resto, padrão).
fn sem_passos() -> Vec<EntradaVinculada> {
    let mut es = simples();
    es[X_MU].distribuicao = fixo(0.8);
    es
}

/// Valor central de cada distribuição; nenhum passo para fixa, normal sem corte e padrão; o do modelo no fim.
#[test]
fn memoria_valor_central() {
    let mut es = simples();
    es[X_D] = ev("d", Unidade::M, truncada(63.0, 0.5, Some(62.0), Some(64.0)), informado("f"));
    es[X_MU] = ev("mu", Unidade::Adim, truncada(0.8, 0.1, Some(0.75), None), informado("f"));
    es[X_G] = ev("g", Unidade::MS2, truncada(9.81, 0.01, None, Some(9.82)), informado("f"));
    let mut b = bruto_de(&es, 0);
    b.centrais[X_MU] = 0.840_276_3;
    b.centrais_si[X_MU] = 0.840_276_3;
    b.centrais[X_G] = 9.804_3;
    b.centrais_si[X_G] = 9.804_3;
    let r = montar_com(&es, &[], &b);
    assert_eq!(
        passos_de_entrada(&r),
        [
            p5("d", "d = média da normal truncada", "normal de média 63 e desvio-padrão 0,5, truncada de 62 a 64", "63 m", "d = \"63 m\""),
            p5("μ", "μ = média da normal truncada", "normal de média 0,8 e desvio-padrão 0,1, truncada no mínimo 0,75", "0,840276", "μ = \"0,840276\""),
            p5("g", "g = média da normal truncada", "normal de média 9,81 e desvio-padrão 0,01, truncada no máximo 9,82", "9,8043 m/s²", "g = \"9,8043 m/s²\""),
        ]
    );
    assert_eq!(r.cenarios[0].memoria.last().unwrap().descricao, "passo do modelo");
    assert_eq!(r.cenarios[0].memoria[0].descricao, "Distância de frenagem");
    // uniforme e triangular com negativos entre parênteses (o primeiro abre o parêntese)
    let mut es = simples();
    es[X_MU] = ev("mu", Unidade::Adim, uniforme(0.7, 0.8), informado("f"));
    es[X_THETA] = ev("theta", Unidade::Grau, uniforme(-2.0, -1.0), informado("f"));
    es[X_G] = ev("g", Unidade::MS2, triangular(9.78, 9.8, 9.83), informado("f"));
    let r = montar(&es);
    assert_eq!(
        passos_de_entrada(&r),
        [
            p5("μ", "μ = (mín + máx)/2", "μ = (0,7 + 0,8)/2", "0,75", "μ = (\"0,7\" + \"0,8\") / 2 = \"0,75\""),
            p5("θ", "θ = (mín + máx)/2", "θ = (−2 + (−1))/2", "−1,5°", "θ = (\"−2\" + (\"−1\")) / 2 = \"−1,5°\""),
            p5("g", "g = (mín + mais provável + máx)/3", "g = (9,78 + 9,8 + 9,83)/3", "9,80333 m/s²", "g = (\"9,78\" + \"9,8\" + \"9,83\") / 3 = \"9,80333 m/s²\""),
        ]
    );
    // só fixas, normais sem corte e padrões: nenhum passo de entrada
    let r = montar(&sem_passos());
    assert!(passos_de_entrada(&r).is_empty());
    assert_eq!(r.cenarios[0].memoria.len(), 1);
}

/// Conversão de cada unidade que os passos do modelo não mostram: km/h, %, rampa % e rad; m/s e ° não têm passo.
#[test]
fn memoria_conversao_de_unidade() {
    let mut es = sem_passos();
    es[X_ETA] = ev("eta", Unidade::Pct, fixo(87.5), informado("f"));
    es[X_THETA] = ev("theta", Unidade::Rad, fixo(0.05), informado("f"));
    es[X_VF] = ev("v_f", Unidade::KmH, fixo(56.4), informado("f"));
    let r = montar(&es);
    assert_eq!(
        passos_de_entrada(&r),
        [
            p5("η", "η = η [%] ÷ 100", "η = 87,5 ÷ 100", "0,875", "η = \"87,5\" div 100 = \"0,875\""),
            p5("θ", "θ [°] = θ [rad] × 180 ÷ π", "θ = 0,05 × 180 ÷ π", "2,86479°", "θ = \"0,05\" times 180 div pi = \"2,86479°\""),
            p5("v_f", "v_f [m/s] = v_f [km/h] ÷ 3,6", "v_f = 56,4 ÷ 3,6", "15,6667 m/s", "v_f = \"56,4\" div \"3,6\" = \"15,6667 m/s\""),
        ]
    );
    // rampa: o exemplo do contrato, D-R
    es[X_THETA] = ev("theta", Unidade::RampaPct, fixo(-2.0), informado("f"));
    let p = &passos_de_entrada(&montar(&es))[1];
    assert_eq!(p, &p5("θ", "θ = arctan(rampa ÷ 100)", "θ = arctan(−2 ÷ 100)", "−1,14576°", "θ = arctan(\"−2\" div 100) = \"−1,14576°\""));
    // sem passo: m/s, °, η adimensional
    es[X_ETA] = ev("eta", Unidade::Adim, fixo(0.875), informado("f"));
    es[X_THETA] = ev("theta", Unidade::Grau, fixo(3.0), informado("f"));
    es[X_VF] = ev("v_f", Unidade::MS, fixo(15.0), informado("f"));
    assert!(passos_de_entrada(&montar(&es)).is_empty());
    // faixa em km/h: o valor central e depois a conversão do mesmo texto
    es[X_VF] = ev("v_f", Unidade::KmH, uniforme(50.0, 60.0), informado("f"));
    let ps = passos_de_entrada(&montar(&es));
    assert_eq!((ps[0].3.as_str(), ps[1].2.as_str(), ps[1].3.as_str()), ("55 km/h", "v_f = 55 ÷ 3,6", "15,2778 m/s"));
}

/// A memória passa ao modelo os centrais em SI e as casas das saídas (as do resultado): o último passo termina no
/// número do destaque.
#[test]
fn memoria_do_modelo_com_as_casas_das_saidas() {
    let es = simples();
    let mut b = bruto_de(&es, 0);
    let r = montar_com(&es, &[], &b);
    let ultimo = r.cenarios[0].memoria.last().unwrap().clone();
    assert_eq!((ultimo.expressao, ultimo.substituido.as_str()), (format!("{:?}", b.centrais_si), "[1, 3]"));
    b.saidas[0].resumo = resumo(b.saidas[0].central, kmh(9.96));
    b.saidas[1].resumo = resumo(0.8, 0.0);
    assert_eq!(montar_com(&es, &[], &b).cenarios[0].memoria.last().unwrap().substituido, "[0, 4]");
}

/// O passo de entrada refeito na calculadora com os números impressos: (refeito, impresso), pelo `memoria` de
/// cada um. `None` no passo sem conta (truncada, encadeada).
fn refeito(p: &PassoMemoria) -> Option<(String, String)> {
    let numero = |t: &str| -> f64 {
        let s: String = t.chars().take_while(|c| c.is_ascii_digit() || *c == ',' || *c == MENOS).collect();
        s.replace(MENOS, "-").replace(',', ".").parse().unwrap()
    };
    let (_, conta) = p.substituido.split_once(" = ")?;
    let y = if let Some(corpo) = conta.strip_prefix('(').and_then(|c| c.strip_suffix(")/2").or_else(|| c.strip_suffix(")/3"))) {
        let termos: Vec<f64> = corpo.split(" + ").map(|t| numero(t.trim_matches(|c| c == '(' || c == ')'))).collect();
        termos.iter().sum::<f64>() / termos.len() as f64
    } else if let Some(x) = conta.strip_prefix("arctan(").and_then(|c| c.strip_suffix(" ÷ 100)")) {
        (numero(x) / 100.0).atan().to_degrees()
    } else if let Some(x) = conta.strip_suffix(" × 180 ÷ π") {
        numero(x) * 180.0 / std::f64::consts::PI
    } else if let Some(x) = conta.strip_suffix(" ÷ 3,6") {
        numero(x) / 3.6
    } else if let Some(x) = conta.strip_suffix(" ÷ 100") {
        numero(x) / 100.0
    } else {
        return None;
    };
    Some((super::formato::memoria(y), super::formato::memoria(numero(&p.resultado))))
}

/// Linhas de entrada (sem o passo do modelo de mentira) de `simples()` com `v_f`, `θ` e `η` trocados.
fn linhas_refeitas(vf: Distribuicao, theta: (Unidade, Distribuicao), eta: Distribuicao) -> Vec<(String, String, String)> {
    let mut es = simples();
    es[X_VF] = ev("v_f", Unidade::KmH, vf, informado("f"));
    es[X_THETA] = ev("theta", theta.0, theta.1, informado("f"));
    es[X_ETA] = ev("eta", Unidade::Pct, eta, informado("f"));
    let r = montar(&es);
    let m = &r.cenarios[0].memoria;
    m[..m.len() - 1].iter().filter_map(|p| refeito(p).map(|(a, b)| (p.substituido.clone(), a, b))).collect()
}

/// Aceite de propriedade da memória (D-R, "N2 e C1"): cada passo de entrada refeito na calculadora com os números
/// impressos dá o resultado impresso. Grade de valores digitados (uma casa, como o perito digita): valor central da
/// uniforme e da triangular, e conversão de km/h, %, rampa % e rad de um valor digitado ou de um central exato.
#[test]
fn memoria_de_entrada_fecha_na_calculadora() {
    let mut linhas = 0;
    for k in 0..200 {
        let x = f64::from(k);
        let (a, b) = ((x * 0.3).round() / 10.0 + 0.5, (x * 0.7).round() / 10.0 + 25.5);
        let rampa = (x * 0.9).round() / 10.0 - 9.0;
        let casos = [
            linhas_refeitas(fixo(b), (Unidade::RampaPct, fixo(rampa)), fixo(70.0 + (x * 1.3).round() / 10.0)),
            linhas_refeitas(uniforme(a, b), (Unidade::RampaPct, uniforme(rampa, rampa + 3.0)), uniforme(80.0 + x / 10.0, 100.0)),
            linhas_refeitas(normal(b, 1.5), (Unidade::Rad, fixo(rampa / 100.0)), triangular(80.0, 90.0, 95.0 + x / 50.0)),
        ];
        for (sub, refeito, impresso) in casos.iter().flatten() {
            assert_eq!(refeito, impresso, "{sub}");
            linhas += 1;
        }
    }
    assert!(linhas > 1500, "{linhas}");
}

/// A mesma propriedade com o valor central calculado (a média da triangular tem infinitos algarismos): o central
/// impresso com seis significativos, dividido por 3,6 ou levado ao arco-tangente, muda a última casa da conversão.
/// Emenda do D-R no fecho: nesse passo o refeito fica a até duas unidades da sexta casa significativa do impresso.
#[test]
fn memoria_de_entrada_fecha_com_central_calculado() {
    let (mut linhas, mut fora, mut pior) = (0_u32, 0_u32, 0_u32);
    for k in 0..200 {
        let x = f64::from(k);
        let m = (x * 0.7).round() / 10.0 + 20.0;
        let rampa = (x * 0.9).round() / 10.0 - 9.0;
        for (sub, a, b) in linhas_refeitas(triangular(m - 5.0, m, m + 12.3), (Unidade::RampaPct, triangular(rampa - 1.5, rampa, rampa + 2.0)), fixo(100.0)) {
            linhas += 1;
            if a != b {
                fora += 1;
                let u = super::n2_testes::unidades_da_sexta_casa(&a, &b);
                pior = pior.max(u);
                assert!(u <= 2, "{sub}: refeito {a} × impresso {b}");
            }
        }
    }
    // medido no fecho: a última casa muda em parte da grade (o motivo da emenda), nunca por mais de duas unidades
    println!("memoria_de_entrada_fecha_com_central_calculado: {fora} de {linhas} linhas, até {pior}");
    assert!(linhas >= 800 && fora > 0 && pior <= 2, "{fora} de {linhas}, até {pior}");
}

/// Aceite de propriedade da memória inteira (D-R com a emenda do fecho), com o modelo de verdade: passos de entrada
/// (valor central da triangular em km/h e em rampa %, conversões) e os três do modelo. O resultado de cada passo é
/// o texto substituído no seguinte; refeito com os números impressos, cada passo fica a até duas unidades da sexta
/// casa significativa (igual quando os números são os digitados) e o último a ±1 na última casa do destaque.
#[test]
fn memoria_inteira_fecha_na_calculadora() {
    use super::formato;
    use super::n2_testes::{le, refazer, unidades_da_sexta_casa};
    let (mut casos, mut entrada_difere, mut kmh_difere) = (0_u32, 0_u32, 0_u32);
    for k in 0..60 {
        let x = f64::from(k);
        let vf = (x * 1.3).round() / 10.0 + 15.0;
        let rampa = (x * 0.7).round() / 10.0 - 4.0;
        let mut es = simples();
        es[X_D] = ev("d", Unidade::M, fixo((x * 3.7).round() / 10.0 + 8.0), informado("Trena"));
        es[X_MU] = ev("mu", Unidade::Adim, uniforme(0.55 + x / 1000.0, 0.8), informado("Ensaio"));
        es[X_VF] = ev("v_f", Unidade::KmH, triangular(vf - 5.0, vf, vf + 12.3), informado("f"));
        es[X_THETA] = ev("theta", Unidade::RampaPct, triangular(rampa - 1.5, rampa, rampa + 2.0), informado("f"));
        let c = ConfigCalculo { n: 1_000, ..config(vec![]) };
        let calc = calculo::calcular(&pedido(&es, &[], &c), &ctx()).unwrap();
        assert_eq!(calc.estado, EstadoCalculo::Calculado, "{:?}", calc.problemas);
        let r = calc.resultado.unwrap();
        let mem = &r.cenarios[0].memoria;
        let (entrada, modelo) = mem.split_at(mem.len() - 3);
        for p in entrada {
            if let Some((a, b)) = refeito(p) {
                let u = unidades_da_sexta_casa(&a, &b);
                entrada_difere += u32::from(u > 0);
                assert!(u <= 2, "{}: refeito {a} × impresso {b}", p.substituido);
            }
        }
        // a conversão de v_f e de θ termina no texto que o modelo substitui
        let conv = |sufixo: &str| entrada.iter().rev().find(|p| p.resultado.ends_with(sufixo)).unwrap().resultado.trim_end_matches(sufixo).to_string();
        assert!(modelo[0].substituido.contains(&format!("cos({}°)", conv("°"))), "{} × {}", modelo[0].substituido, conv("°"));
        assert!(modelo[1].substituido.starts_with(&format!("v = √({}²", conv(" m/s"))), "{} × {}", modelo[1].substituido, conv(" m/s"));
        let rf = refazer(modelo);
        for (refeito, impresso, nome) in [(rf.f.0, &modelo[0].resultado, "f"), (rf.v.0, &modelo[1].resultado, "v")] {
            let impresso = impresso.trim_end_matches(" m/s");
            let u = unidades_da_sexta_casa(&formato::memoria(refeito), impresso);
            assert!(u <= 2, "{nome}: refeito {refeito} × impresso {impresso}");
        }
        // último passo: a ±1 na última casa do destaque
        let impresso = modelo[2].resultado.trim_end_matches(" km/h");
        let casas = impresso.split_once(',').map_or(0, |(_, d)| d.len() as i32);
        let refeito = formato::arredondar(rf.kmh.0, casas);
        if refeito != impresso {
            kmh_difere += 1;
            assert!((le(&refeito) - le(impresso)).abs() < 1.5 * 10_f64.powi(-casas), "{refeito} × {impresso}");
        }
        assert_eq!(impresso, saida(&r, "v").central.t);
        casos += 1;
    }
    println!("memoria_inteira_fecha_na_calculadora: {casos} casos; entrada difere em {entrada_difere}; destaque em {kmh_difere}");
    assert_eq!(casos, 60);
}

// ---------------------------------------------------------------------------
// conclusão (H-C)

fn cenario_da_fixture() -> ResultadoCenario {
    doc().resultado.unwrap().cenarios.remove(0)
}

fn condicoes_da_fixture() -> Vec<Condicao> {
    doc().config.condicoes
}

/// Formas 1, 2 e 3, caractere a caractere; e a 5 com cada operador e as pontas "< 1 %" e "> 99 %".
#[test]
fn conclusao_com_incerteza() {
    let (desc, d) = (MENTIRA.descricao(), doc());
    let inicio = "Admitidas as entradas e as distribuições do relatório de cálculo anexo";
    let meio = "estima-se a velocidade do veículo no início da marca de frenagem em 91,0 km/h, com intervalo de abrangência de 95 % de 84,9 km/h a 97,1 km/h";
    let limite_62 = " Nas mesmas condições, a probabilidade de esse valor ser superior a 90 km/h é de 62 % (124.318 de 200.000 iterações).";
    // 1 (a fixture)
    let r = cenario_da_fixture();
    let f1 = conclusao::frase(&desc, &d.entradas, &r, &condicoes_da_fixture(), 200_000);
    assert_eq!(f1, format!("{inicio}, tratadas como independentes, {meio} (simulação de Monte Carlo, 200.000 iterações).{limite_62}"));
    // 2: uma entrada com incerteza
    let mut r2 = r.clone();
    for e in &mut r2.entradas {
        if e.chave != "mu" {
            e.incerteza = OrigemIncerteza::Nenhuma;
        }
    }
    let f2 = conclusao::frase(&desc, &d.entradas, &r2, &[], 200_000);
    assert_eq!(f2, format!("{inicio}, {meio} (simulação de Monte Carlo, 200.000 iterações)."));
    // 3: com falhas, as válidas
    let mut r3 = r.clone();
    r3.falhas = vec![crate::models::reconstrucao::ContagemFalha { codigo: avisos::falha::NAO_FINITO.into(), n: 1_000 }];
    r3.validas = 199_000;
    let f3 = conclusao::frase(&desc, &d.entradas, &r3, &[], 200_000);
    assert_eq!(f3, format!("{inicio}, tratadas como independentes, {meio} (simulação de Monte Carlo, 200.000 iterações, 199.000 válidas)."));
    // 5: cada operador; o limite com o valor digitado e a unidade da condição
    let ops = [
        (Operador::Maior, "superior a"),
        (Operador::MaiorIgual, "igual ou superior a"),
        (Operador::Menor, "inferior a"),
        (Operador::MenorIgual, "igual ou inferior a"),
    ];
    for (op, texto) in ops {
        let c = [Condicao { operador: op, valor: 87.5, ..limite("limite", op, 0.0) }];
        let f = conclusao::frase(&desc, &d.entradas, &r, &c, 200_000);
        assert!(f.ends_with(&format!(" Nas mesmas condições, a probabilidade de esse valor ser {texto} 87,5 km/h é de 62 % (124.318 de 200.000 iterações).")), "{f}");
    }
    // o limite sai na unidade em que foi gravado, não na da saída
    let c = [Condicao { unidade: Unidade::MS, valor: 25.0, ..limite("limite", Operador::Maior, 0.0) }];
    let f = conclusao::frase(&desc, &d.entradas, &r, &c, 200_000);
    assert!(f.ends_with(" ser superior a 25 m/s é de 62 % (124.318 de 200.000 iterações)."), "{f}");
    // pontas: "> 99 %" e "< 1 %"; duas condições na ordem da configuração
    let mut r5 = r.clone();
    r5.probabilidades[0].texto = "> 99 %".into();
    r5.probabilidades[0].favoraveis = 199_990;
    let mut baixa = r5.probabilidades[0].clone();
    (baixa.chave, baixa.texto, baixa.favoraveis) = ("baixa".into(), "< 1 %".into(), 3);
    r5.probabilidades.push(baixa);
    let c = [limite("limite", Operador::Maior, 90.0), limite("baixa", Operador::Menor, 60.0)];
    let f5 = conclusao::frase(&desc, &d.entradas, &r5, &c, 200_000);
    assert_eq!(
        f5,
        format!(
            "{inicio}, tratadas como independentes, {meio} (simulação de Monte Carlo, 200.000 iterações). Nas mesmas condições, a probabilidade de \
             esse valor ser superior a 90 km/h é superior a 99 % (199.990 de 200.000 iterações). Nas mesmas condições, a probabilidade de esse \
             valor ser inferior a 60 km/h é inferior a 1 % (3 de 200.000 iterações)."
        )
    );
    // nada de confiança, certeza, culpa, comprovado
    for f in [&f1, &f2, &f3, &f5] {
        for proibida in ["confiança", "certeza", "culpa", "comprovad"] {
            assert!(!f.contains(proibida), "{proibida}");
        }
    }
}

/// Forma 4 (sem incerteza, sem frase de probabilidade) e a premissa (forma 6) nas formas 1, 2 e 4; e o segundo
/// exemplo do contrato (G1 com μ em faixa e v_f no padrão).
#[test]
fn conclusao_sem_incerteza_e_premissa() {
    let (desc, d) = (MENTIRA.descricao(), doc());
    let mut r = cenario_da_fixture();
    r.saidas[0].desvio.v = 0.0;
    let f4 = conclusao::frase(&desc, &d.entradas, &r, &condicoes_da_fixture(), 200_000);
    assert_eq!(f4, "Admitidos os valores do relatório de cálculo anexo, sem incerteza informada, calcula-se a velocidade do veículo no início da marca de frenagem em 91,0 km/h.");
    // v_f no padrão: a premissa da descrição
    let mut padrao = d.entradas.clone();
    padrao[X_VF] = ev("v_f", Unidade::KmH, fixo(0.0), Procedencia::Padrao);
    let f4p = conclusao::frase(&desc, &padrao, &r, &[], 200_000);
    assert_eq!(
        f4p,
        "Admitidos os valores do relatório de cálculo anexo, sem incerteza informada, e admitida velocidade nula no fim da marca, calcula-se a \
         velocidade do veículo no início da marca de frenagem em 91,0 km/h."
    );
    let r1 = cenario_da_fixture();
    let f1p = conclusao::frase(&desc, &padrao, &r1, &[], 200_000);
    assert!(f1p.starts_with(
        "Admitidas as entradas e as distribuições do relatório de cálculo anexo, tratadas como independentes, e admitida velocidade nula no fim \
         da marca, estima-se a velocidade"
    ));
    // v_f informado como zero não é premissa: é dado
    let mut zero = padrao.clone();
    zero[X_VF].procedencia = informado("Repouso observado");
    assert!(!conclusao::frase(&desc, &zero, &r1, &[], 200_000).contains("admitida velocidade nula"));
    // o segundo exemplo, (h): d = 63 m fixo, μ de 0,7 a 0,8, o resto no padrão
    let es = vec![
        ev("d", Unidade::M, fixo(63.0), informado("Trena")),
        ev("mu", Unidade::Adim, uniforme(0.7, 0.8), informado("Ensaio")),
        ev("eta", Unidade::Pct, fixo(100.0), Procedencia::Padrao),
        ev("theta", Unidade::RampaPct, fixo(0.0), Procedencia::Padrao),
        ev("v_f", Unidade::KmH, fixo(0.0), Procedencia::Padrao),
        ev("g", Unidade::MS2, fixo(9.81), Procedencia::Padrao),
    ];
    let mut r2 = r1.clone();
    for e in &mut r2.entradas {
        e.incerteza = if e.chave == "mu" { OrigemIncerteza::Informada } else { OrigemIncerteza::Nenhuma };
    }
    let v = &mut r2.saidas[0];
    (v.central.t, v.percentis.p2_5.t, v.percentis.p97_5.t) = ("109,6".into(), "106,1".into(), "113,0".into());
    assert_eq!(
        conclusao::frase(&desc, &es, &r2, &[], 200_000),
        "Admitidas as entradas e as distribuições do relatório de cálculo anexo, e admitida velocidade nula no fim da marca, estima-se a \
         velocidade do veículo no início da marca de frenagem em 109,6 km/h, com intervalo de abrangência de 95 % de 106,1 km/h a 113,0 km/h \
         (simulação de Monte Carlo, 200.000 iterações)."
    );
}

/// "Esse valor" é o da saída principal: condição sobre a intermediária não entra na frase.
#[test]
fn conclusao_so_com_condicao_da_principal() {
    let (desc, d) = (MENTIRA.descricao(), doc());
    let mut r = cenario_da_fixture();
    r.probabilidades[0].chave = "f".into();
    let c = [Condicao { saida: "f".into(), unidade: Unidade::Adim, ..limite("f", Operador::Menor, 0.7) }];
    assert!(!conclusao::frase(&desc, &d.entradas, &r, &c, 200_000).contains("Nas mesmas condições"));
}

/// Sem a saída principal no cenário não há frase (e a montagem não chega a isso: o motor sempre a traz).
#[test]
fn conclusao_sem_saida_principal() {
    let mut r = cenario_da_fixture();
    r.saidas.retain(|s| s.chave != "v");
    assert_eq!(conclusao::frase(&MENTIRA.descricao(), &doc().entradas, &r, &[], 200_000), "");
}

// ---------------------------------------------------------------------------
// Fecho (dependem da entrega de N1 e N2)

/// O erro-padrão da montagem é o do motor (D-E), bit a bit.
#[test]
fn erro_padrao_igual_ao_do_motor() {
    for (k, m) in [(124_318, 200_000), (1, 1_000), (999, 1_000), (0, 5), (5, 5), (3, 7)] {
        let r = montar_com(&simples(), &[limite("l", Operador::Maior, 1.0)], &{
            let mut b = bruto_de(&simples(), 1);
            b.probabilidades[0] = ProbBruta { favoraveis: k, validas: m };
            b
        });
        let e = r.cenarios[0].probabilidades[0].erro_padrao;
        assert_eq!(e.to_bits(), super::estatistica::erro_padrao_da_proporcao(k, m).to_bits(), "{k} de {m}");
    }
}

/// Ponta a ponta com o motor e o modelo de verdade: G1 fixo dá 113,2 km/h; com μ de 0,7 a 0,8, o segundo
/// exemplo de (h) (os percentis analíticos 106,083 e 113,028, L1).
#[test]
fn calcular_de_ponta_a_ponta() {
    let mut es = vec![
        ev("d", Unidade::M, fixo(63.0), informado("Trena")),
        ev("mu", Unidade::Adim, fixo(0.8), informado("Ensaio")),
        ev("eta", Unidade::Pct, fixo(100.0), Procedencia::Padrao),
        ev("theta", Unidade::RampaPct, fixo(0.0), Procedencia::Padrao),
        ev("v_f", Unidade::KmH, fixo(0.0), Procedencia::Padrao),
        ev("g", Unidade::MS2, fixo(9.81), Procedencia::Padrao),
    ];
    let c = config(vec![]);
    let desc = frenagem::FrenagemV1.descricao();
    let calc = calculo::calcular(&pedido(&es, &[], &c), &ctx()).unwrap();
    assert_eq!(calc.estado, EstadoCalculo::Calculado);
    let r = calc.resultado.unwrap();
    assert_eq!(calculo::destaque(&r, &desc).as_deref(), Some("113,2 km/h"));
    assert_eq!(r.cenarios[0].memoria.last().unwrap().resultado, "113,2 km/h");
    es[X_MU].distribuicao = uniforme(0.7, 0.8);
    let r = calculo::calcular(&pedido(&es, &[], &c), &ctx()).unwrap().resultado.unwrap();
    let v = saida(&r, "v");
    assert_eq!(v.central.t, "109,6");
    assert!((v.percentis.p2_5.v - 106.083).abs() < 0.02 && (v.percentis.p97_5.v - 113.028).abs() < 0.02);
    assert!(r.conclusao.starts_with("Admitidas as entradas e as distribuições do relatório de cálculo anexo, e admitida velocidade nula no fim da marca, estima-se"));
    assert!(tem(&r, codigo::SEM_INCERTEZA) && tem(&r, codigo::REPOUSO_NO_FIM_DA_MARCA) && tem(&r, codigo::ENERGIA_ANTES_DA_MARCA));
    // a fixture inteira (com a origem encadeada) calcula
    let d = doc();
    assert_eq!(calculo::calcular(&pedido_do_doc(&d), &ctx()).unwrap().estado, EstadoCalculo::Calculado);
}

// ---------------------------------------------------------------------------
// Conferência por fora (`adendos/f0/C1-referencia.py`)

/// xorshift64*: só para variar os casos da conferência; semente fixa.
struct Sorteio(u64);

impl Sorteio {
    fn u(&mut self) -> f64 {
        self.0 ^= self.0 >> 12;
        self.0 ^= self.0 << 25;
        self.0 ^= self.0 >> 27;
        (self.0.wrapping_mul(0x2545_f491_4f6c_dd1d) >> 11) as f64 / (1u64 << 53) as f64
    }
    fn entre(&mut self, a: f64, b: f64) -> f64 {
        a + (b - a) * self.u()
    }
    /// Com `c` casas, como o perito digitaria.
    fn digitado(&mut self, a: f64, b: f64, c: i32) -> f64 {
        let p = 10f64.powi(c);
        (self.entre(a, b) * p).round() / p
    }
}

/// Um caso sorteado: entradas de cada forma (padrão, faixa, triangular negativa, encadeada, fixa e truncada em
/// km/h), condições e um `Bruto` de números quaisquer (com sinal, com zero, com falhas, com 0 e M favoráveis).
fn caso_sorteado(s: &mut Sorteio, k: usize) -> (Vec<EntradaVinculada>, Vec<Condicao>, Bruto) {
    let mut es = simples();
    es[X_D].distribuicao = normal(s.digitado(2.0, 80.0, 2), s.digitado(0.01, 3.0, 2));
    let a = s.digitado(0.3, 0.8, 2);
    es[X_MU].distribuicao = uniforme(a, a + s.digitado(0.01, 0.3, 2));
    if k % 3 != 0 {
        es[X_ETA] = ev("eta", Unidade::Pct, uniforme(s.digitado(70.0, 95.0, 1), 100.0), informado("f"));
    }
    if k % 2 == 1 {
        let m = s.digitado(-8.0, 8.0, 1);
        es[X_THETA] = ev("theta", Unidade::RampaPct, triangular(m - 1.5, m, m + 2.0), informado("f"));
    }
    es[X_VF] = match k % 4 {
        0 => es[X_VF].clone(),
        1 => de_origem(origem()),
        2 => ev("v_f", Unidade::KmH, fixo(s.digitado(0.0, 60.0, 1)), informado("f")),
        _ => ev("v_f", Unidade::KmH, truncada(s.digitado(20.0, 60.0, 1), s.digitado(0.5, 5.0, 1), Some(10.0), None), informado("f")),
    };
    let condicoes: Vec<Condicao> = (0..k % 3).map(|c| limite(&format!("c{c}"), [Operador::Maior, Operador::MenorIgual][c], s.digitado(30.0, 150.0, 1))).collect();
    let mut b = bruto_de(&es, condicoes.len());
    for l in &mut b.gum.linhas {
        if l.z.is_some() {
            l.z = Some(if k % 7 == 0 { 0.0 } else { s.entre(-3.0, 3.0) });
        }
    }
    if k % 4 == 1 {
        b.centrais_si[X_VF] = s.entre(5.0, 25.0);
        b.centrais[X_VF] = b.centrais_si[X_VF];
        b.gum.linhas[X_VF].incerteza = if k % 8 == 5 { 0.0 } else { s.entre(0.01, 2.0) };
        b.faixas[X_VF] = (b.centrais_si[X_VF] - s.entre(0.0, 3.0), b.centrais_si[X_VF] + s.entre(0.0, 3.0));
    }
    if k % 4 == 3 {
        b.centrais[X_VF] = s.entre(20.0, 60.0);
        b.centrais_si[X_VF] = kmh(b.centrais[X_VF]);
    }
    for (j, (c, d)) in [(s.entre(3.0, 60.0), s.entre(0.001, 8.0)), (s.entre(-0.3, 1.2), s.entre(0.0001, 0.2))].into_iter().enumerate() {
        let d = if k % 5 == 0 { 0.0 } else { d };
        let mut p: Vec<f64> = (0..7).map(|_| c + d * s.entre(-2.5, 2.5)).collect();
        p.sort_by(f64::total_cmp);
        let r = Resumo { media: c + d * s.entre(-0.3, 0.3), desvio: d, minimo: p[0] - d, maximo: p[6] + d, percentis: p.try_into().unwrap() };
        b.saidas[j] = SaidaBruta { central: c, histograma: (r.minimo, r.maximo, vec![k as u32; 50]), resumo: r };
    }
    b.gum.central = b.saidas[0].central;
    b.gum.incerteza_combinada = b.saidas[0].resumo.desvio * s.entre(0.7, 1.3);
    b.validas = if k % 6 == 0 { 199_000 + (s.u() * 1000.0) as u32 } else { 200_000 };
    if k % 6 == 0 {
        b.falhas = vec![(avisos::falha::ENTRADA_FORA_DO_DOMINIO.into(), 200_000 - b.validas)];
    }
    for (c, p) in b.probabilidades.iter_mut().enumerate() {
        p.validas = b.validas;
        p.favoraveis = match (k + c) % 5 {
            0 => 0,
            1 => b.validas,
            _ => (s.u() * f64::from(b.validas)) as u32,
        };
    }
    for v in &mut b.viradas {
        let e = &es[v.entrada];
        let (lo, hi) = if e.distribuicao == Distribuicao::Encadeada { b.faixas[v.entrada] } else { distribuicao::faixa(&e.distribuicao) };
        (v.estado, v.valor) = match s.u() {
            u if u < 0.3 => (EstadoVirada::NaoVira, None),
            u if u < 0.6 => (EstadoVirada::NaFaixa, Some(lo + (hi - lo) * s.u())),
            _ => (EstadoVirada::ForaDaFaixa, Some(hi + 1.0 + s.entre(0.0, 10.0))),
        };
    }
    (es, condicoes, b)
}

fn bruto_em_json(b: &Bruto) -> Value {
    let resumo = |r: &Resumo| serde_json::json!({"media": r.media, "desvio": r.desvio, "minimo": r.minimo, "maximo": r.maximo, "percentis": r.percentis});
    serde_json::json!({
        "n": b.n, "validas": b.validas, "falhas": b.falhas, "centrais": b.centrais, "centrais_si": b.centrais_si, "faixas": b.faixas,
        "saidas": b.saidas.iter().map(|s| serde_json::json!({"central": s.central, "resumo": resumo(&s.resumo), "histograma": [s.histograma.0, s.histograma.1]})).collect::<Vec<_>>(),
        "probabilidades": b.probabilidades.iter().map(|p| [p.favoraveis, p.validas]).collect::<Vec<_>>(),
        "gum": {"central": b.gum.central, "incerteza_combinada": b.gum.incerteza_combinada, "linhas": b.gum.linhas.iter().map(|l| serde_json::json!({"incerteza": l.incerteza, "z": l.z})).collect::<Vec<_>>()},
        "viradas": b.viradas.iter().map(|v| serde_json::json!({"condicao": v.condicao, "entrada": v.entrada, "estado": v.estado, "valor": v.valor})).collect::<Vec<_>>(),
    })
}

/// 400 casos sorteados montados; com `C1_DESPEJO=<pasta>`, grava pedido, bruto e resultado para o script de
/// referência refazer cada texto e cada número pelo contrato. Sem a variável, confere o que não depende de regra
/// de texto: tamanhos, frações que somam 1 (ou 0) e nenhum hífen.
#[test]
fn casos_sorteados_para_a_conferencia_por_fora() {
    let mut s = Sorteio(20_261_125);
    let mut despejo = Vec::new();
    for k in 0..400 {
        let (es, condicoes, b) = caso_sorteado(&mut s, k);
        let r = montar_com(&es, &condicoes, &b);
        let base = &r.cenarios[0];
        assert_eq!((base.entradas.len(), base.saidas.len(), base.probabilidades.len(), base.viradas.len()), (6, 2, condicoes.len(), 6 * condicoes.len()));
        let soma: f64 = base.saidas[0].balanco.iter().map(|l| l.fracao).sum();
        assert!(soma == 0.0 || (soma - 1.0).abs() < 1e-12, "{k}: {soma}");
        // o último passo é o do modelo de mentira (traz `x` em notação do Rust)
        assert!(!hifen_como_menos(&serde_json::to_string(&base.memoria[..base.memoria.len() - 1]).unwrap()), "{k}");
        despejo.push(serde_json::json!({"entradas": es, "condicoes": condicoes, "bruto": bruto_em_json(&b), "resultado": r}));
    }
    if let Ok(pasta) = std::env::var("C1_DESPEJO") {
        let doc = serde_json::json!({"descricao": MENTIRA.descricao(), "casos": despejo});
        std::fs::write(Path::new(&pasta).join("c1-casos.json"), serde_json::to_string(&doc).unwrap()).unwrap();
    }
}

/// Nenhum texto de número do resultado montado usa o hífen como sinal de menos.
#[test]
fn sinal_de_menos_em_todo_texto() {
    let mut es = simples();
    es[X_THETA] = ev("theta", Unidade::RampaPct, triangular(-3.0, -2.0, -1.0), informado("f"));
    let mut b = bruto_de(&es, 1);
    b.saidas[1] = SaidaBruta { central: -0.25, resumo: resumo(-0.25, 0.012), histograma: (-0.3, -0.2, vec![1; 50]) };
    b.viradas[X_THETA] = ViradaBruta { condicao: 0, entrada: X_THETA, estado: EstadoVirada::NaFaixa, valor: Some(-4.58) };
    let r = montar_com(&es, &[limite("limite", Operador::Maior, 110.0)], &b);
    let json = serde_json::to_value(&r).unwrap();
    let mut textos = Vec::new();
    fn coletar(v: &Value, chave: &str, saida: &mut Vec<String>) {
        match v {
            Value::String(s) if ["t", "faixa", "substituido", "resultado", "typst", "sensibilidade_texto"].contains(&chave) => saida.push(s.clone()),
            Value::Array(a) => a.iter().for_each(|x| coletar(x, chave, saida)),
            Value::Object(o) => o.iter().for_each(|(k, x)| coletar(x, k, saida)),
            _ => {}
        }
    }
    coletar(&json, "", &mut textos);
    assert!(textos.iter().any(|t| t.contains(MENOS)));
    assert!(textos.iter().all(|t| !hifen_como_menos(t)), "{textos:?}");
    assert!(!hifen_como_menos("normal de média 9,81 e desvio-padrão 0,01") && hifen_como_menos("θ = -2"));
}

/// Hífen antes de algarismo (sinal de menos errado); o de "desvio-padrão" é da palavra.
fn hifen_como_menos(t: &str) -> bool {
    t.as_bytes().windows(2).any(|p| p[0] == b'-' && p[1].is_ascii_digit())
}

