// Testes da abertura da F1 (contrato-f1): compatibilidade com o cálculo gravado pela F0, a forma com tipos de item,
// os rótulos por item e a validação do modelo de vários trechos. Dono: abertura da F1.
use std::path::Path;

use crate::models::reconstrucao::*;
use crate::reconstrucao::avisos::codigo;
use crate::reconstrucao::calculo::{self, Contexto, PedidoCalculo};
use crate::reconstrucao::modelo::{rotulo_da_entrada, rotulo_da_saida, Forma};
use crate::reconstrucao::modelos::{self, frenagem, trechos};
use crate::reconstrucao::biblioteca;

fn raiz() -> std::path::PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/reconstrucao")
}

fn ler(nome: &str) -> serde_json::Value {
    serde_json::from_str(&std::fs::read_to_string(raiz().join(nome)).unwrap()).unwrap()
}

fn ctx() -> Contexto<'static> {
    Contexto { biblioteca: biblioteca::biblioteca(), versao_sicro: "6.4.0" }
}

/// `f0-gravado-frenagem.json` foi gravado pelo código da F0 (`f796d80`, motor 1, frenagem v1), com biblioteca,
/// normal truncada, triangular em rampa, padrões e um limite. O programa da F1 lê igual, regrava igual e, refazendo
/// do documento, chega ao mesmo resultado: números e textos (nenhum texto muda para modelo sem grupo).
#[test]
fn f0_gravado_abre_igual_e_refaz_igual() {
    let v = ler("f0-gravado-frenagem.json");
    let doc: CalculoDoc = serde_json::from_value(v.clone()).unwrap();
    assert_eq!(serde_json::to_value(&doc).unwrap(), v, "ida e volta");
    assert_eq!((doc.esquema, doc.modelo_id.as_str(), doc.modelo_versao, doc.versoes.motor), (1, frenagem::ID, 1, VERSAO_MOTOR));
    assert!(doc.esquema <= ESQUEMA);
    let pedido = PedidoCalculo { modelo_id: &doc.modelo_id, modelo_versao: doc.modelo_versao, entradas: &doc.entradas, cenarios: &doc.cenarios, config: &doc.config };
    let refeito = calculo::calcular(&pedido, &ctx()).unwrap();
    assert_eq!(refeito.estado, EstadoCalculo::Calculado);
    assert_eq!(refeito.versoes.motor, doc.versoes.motor);
    assert_eq!(serde_json::to_value(refeito.resultado.as_ref().unwrap()).unwrap(), serde_json::to_value(doc.resultado.as_ref().unwrap()).unwrap());
}

fn e(chave: &str, item: u32, unidade: Unidade, distribuicao: Distribuicao, procedencia: Procedencia) -> EntradaVinculada {
    EntradaVinculada { chave: chave.into(), item, unidade, distribuicao, procedencia }
}

fn inf(chave: &str, item: u32, valor: f64) -> EntradaVinculada {
    e(chave, item, if chave == "theta" { Unidade::RampaPct } else if chave == "d" { Unidade::M } else { Unidade::Adim }, Distribuicao::Fixo { valor }, Procedencia::Informado(ProcInformado { fonte: "x".into() }))
}

fn padrao(chave: &str, item: u32) -> EntradaVinculada {
    let d = trechos::TrechosV1.descricao();
    let p = d.entradas.iter().find(|x| x.chave == chave).unwrap().padrao.clone().unwrap();
    e(chave, item, p.unidade, p.distribuicao, Procedencia::Padrao)
}

use crate::reconstrucao::modelo::Modelo;

/// Trecho 1 de frenagem (η no padrão marca o tipo), trecho 2 de fator de arrasto (sem η).
fn misto() -> Vec<EntradaVinculada> {
    vec![padrao("v_f", 0), padrao("g", 0), inf("d", 0, 20.0), inf("mu", 0, 0.7), padrao("eta", 0), padrao("theta", 0), inf("d", 1, 15.0), inf("fa", 1, 0.45), padrao("theta", 1)]
}

#[test]
fn forma_com_tipos_de_item() {
    let d = trechos::TrechosV1.descricao();
    let f = Forma::com_tipos(&d, &[(trechos::GRUPO, vec![0, 1])]).unwrap();
    let nomes: Vec<String> = f.entradas().iter().map(|(c, i)| format!("{c}{i}")).collect();
    assert_eq!(nomes, ["v_f0", "g0", "d0", "mu0", "eta0", "theta0", "d1", "fa1", "theta1"]);
    let saidas: Vec<String> = f.saidas().iter().map(|(c, i)| format!("{c}{i}")).collect();
    assert_eq!(saidas, ["v0", "v_t0", "v_t1"]);
    assert_eq!((f.tipo(trechos::GRUPO, 0), f.tipo(trechos::GRUPO, 1), f.tipo(trechos::GRUPO, 2), f.tipo("outro", 0)), (Some("frenagem"), Some("arrasto"), None, None));
    assert_eq!((f.entrada("fa", 0), f.entrada("fa", 1), f.entrada("eta", 1)), (None, Some(7), None));
    // tipo fora da lista, contagem fora de min..=max
    assert!(Forma::com_tipos(&d, &[(trechos::GRUPO, vec![2])]).is_err());
    assert!(Forma::com_tipos(&d, &[(trechos::GRUPO, vec![])]).is_err());
    assert!(Forma::com_tipos(&d, &[(trechos::GRUPO, vec![0; 7])]).is_err());
    assert!(Forma::nova(&d, &[(trechos::GRUPO, 7)]).is_err());
    assert!(Forma::nova(&d, &[(trechos::GRUPO, u32::MAX)]).is_err());
    // `nova` continua a regra da F0: todo item com todas as entradas do grupo, sem tipo
    let f0 = Forma::nova(&d, &[]).unwrap();
    assert_eq!((f0.entradas().len(), f0.tipo(trechos::GRUPO, 0)), (d.entradas.len(), None));
}

#[test]
fn tipo_do_item_pelas_entradas_com_padrao() {
    let d = trechos::TrechosV1.descricao();
    let g = &d.grupos[0];
    let t = |p: &[&str]| crate::reconstrucao::modelo::tipo_do_item(&d, g, p);
    assert_eq!(t(&["eta", "theta"]), 0);
    assert_eq!(t(&["d", "mu", "eta", "theta"]), 0);
    assert_eq!(t(&["theta"]), 1);
    assert_eq!(t(&["d", "fa", "theta"]), 1);
    assert_eq!(t(&["d", "mu", "theta"]), 1, "sem η é fator de arrasto; o μ sobra e é recusado");
    assert_eq!(t(&[]), 0, "nenhum casa: o primeiro");
}

#[test]
fn rotulos_por_item() {
    let d = trechos::TrechosV1.descricao();
    assert_eq!(rotulo_da_entrada(&d, "d", 1), "Distância · Trecho 2");
    assert_eq!(rotulo_da_entrada(&d, "v_f", 0), "Velocidade no fim do último trecho");
    assert_eq!(rotulo_da_saida(&d, "v_t", 0), "Velocidade no início do trecho · Trecho 1");
    assert_eq!(rotulo_da_saida(&d, "v", 0), "Velocidade no início do primeiro trecho");
    assert_eq!(rotulo_da_entrada(&d, "nao_tem", 3), "nao_tem");
    let f = frenagem::FrenagemV1.descricao();
    assert_eq!(rotulo_da_entrada(&f, "d", 0), "Distância de frenagem");
}

fn problemas(entradas: &[EntradaVinculada]) -> Vec<(String, String, Option<u32>)> {
    let config = ConfigCalculo { n: N_PADRAO, semente: 1, condicoes: vec![], correlacoes: vec![] };
    let p = PedidoCalculo { modelo_id: trechos::ID, modelo_versao: 1, entradas, cenarios: &[], config: &config };
    calculo::validar(&p, &ctx()).into_iter().map(|a| (a.codigo, a.chave.unwrap_or_default(), a.item)).collect()
}

#[test]
fn validacao_do_modelo_de_trechos() {
    assert!(problemas(&misto()).is_empty(), "{:?}", problemas(&misto()));
    // trecho de arrasto recém-acrescentado: só a inclinação no padrão; faltam d e f_a
    let mut novo = misto();
    novo.push(padrao("theta", 2));
    let p = problemas(&novo);
    assert_eq!(p, [("falta_entrada".into(), "d".into(), Some(2)), ("falta_entrada".into(), "fa".into(), Some(2))]);
    // trecho de frenagem recém-acrescentado: η e θ no padrão; faltam d e μ
    let mut novo = misto();
    novo.extend([padrao("eta", 2), padrao("theta", 2)]);
    assert_eq!(problemas(&novo), [("falta_entrada".into(), "d".into(), Some(2)), ("falta_entrada".into(), "mu".into(), Some(2))]);
    // μ num trecho de fator de arrasto é recusado
    let mut errado = misto();
    errado.push(inf("mu", 1, 0.7));
    assert!(problemas(&errado).iter().any(|(c, k, i)| c == codigo::ENTRADA_INVALIDA && k == "mu" && *i == Some(1)));
    // além do teto de trechos: as entradas de fora são recusadas, sem alocar pelo item pedido
    let mut longe = misto();
    longe.push(inf("d", u32::MAX - 1, 5.0));
    assert!(problemas(&longe).iter().any(|(c, k, _)| c == codigo::ENTRADA_INVALIDA && k == "d"));
    // trecho único de frenagem da F0 continua válido no modelo dele
    assert!(modelos::achar(frenagem::ID, 1).is_some() && modelos::achar(trechos::ID, 1).is_some());
    assert_eq!(modelos::atual(frenagem::ID).unwrap().descricao().versao, 1);
}

/// A fixture de forma da F1 (um cálculo de dois trechos, frenagem e fator de arrasto): ida e volta igual, e a
/// forma do documento é a que o modelo dá às entradas dele.
#[test]
fn fixture_de_trechos_ida_e_volta() {
    let v = ler("f1-trechos-forma.json");
    let doc: CalculoDoc = serde_json::from_value(v.clone()).unwrap();
    assert_eq!(serde_json::to_value(&doc).unwrap(), v);
    assert_eq!(doc.modelo_id, trechos::ID);
    let r = doc.resultado.as_ref().unwrap();
    let base = &r.cenarios[0];
    let d = trechos::TrechosV1.descricao();
    let f = Forma::com_tipos(&d, &[(trechos::GRUPO, vec![0, 1])]).unwrap();
    let canon: Vec<(String, u32)> = base.entradas.iter().map(|e| (e.chave.clone(), e.item)).collect();
    assert_eq!(canon, f.entradas());
    let saidas: Vec<(String, u32)> = base.saidas.iter().map(|s| (s.chave.clone(), s.item)).collect();
    assert_eq!(saidas, f.saidas());
    assert!(problemas(&doc.entradas).is_empty(), "{:?}", problemas(&doc.entradas));
}

/// Resumos da biblioteca pelo comando.
#[test]
fn resumos_da_biblioteca_pela_ida_e_volta() {
    let r = biblioteca::resumos(biblioteca::biblioteca());
    let v = serde_json::to_value(&r).unwrap();
    let de_novo: Vec<ResumoBiblioteca> = serde_json::from_value(v).unwrap();
    assert_eq!(de_novo, r);
}

/// Coeficiente comum (crítica da F1): μ (ou f_a) igual, com incerteza, em dois trechos usa o sorteio do primeiro;
/// fixo, diferente, de outra procedência, ou fora de grandeza de biblioteca (d), não.
#[test]
fn coeficiente_comum_na_forma() {
    let faixa = |item: u32, fonte: &str| e("mu", item, Unidade::Adim, Distribuicao::Uniforme { min: 0.55, max: 0.7 }, Procedencia::Informado(ProcInformado { fonte: fonte.into() }));
    let bib = biblioteca::biblioteca().entradas.iter().find(|x| x.grandeza == frenagem::BIB_ATRITO).unwrap().clone();
    let da_bib = |item: u32| e("mu", item, bib.unidade, bib.distribuicao.clone(), Procedencia::Biblioteca(ProcBiblioteca { versao: biblioteca::biblioteca().versao.clone(), entrada: bib.clone() }));
    let tres = |mu: [EntradaVinculada; 3]| {
        let [a, b, c] = mu;
        let mut v = vec![padrao("v_f", 0), padrao("g", 0)];
        for (k, m) in [a, b, c].into_iter().enumerate() {
            let k = k as u32;
            v.extend([inf("d", k, 10.0), m, padrao("eta", k), padrao("theta", k)]);
        }
        let p = calculo::problema_de(trechos::ID, 1, &v, 1, modelos::achar, 0).unwrap();
        let f = &p.forma;
        let pos = |c: &str, i: u32| f.entrada(c, i).unwrap();
        ([0, 1, 2].map(|i| f.comum(pos("mu", i))), [0, 1, 2].map(|i| pos("mu", i)), [0, 1, 2].map(|i| f.comum(pos("d", i)) == pos("d", i)))
    };
    let (comuns, pos, d_proprio) = tres([faixa(0, "tabela"), faixa(1, "tabela"), faixa(2, "tabela")]);
    assert_eq!(comuns, [pos[0], pos[0], pos[0]], "os três usam o sorteio do trecho 1");
    assert_eq!(d_proprio, [true; 3], "distância nunca é comum");
    let (comuns, pos, _) = tres([faixa(0, "tabela"), faixa(1, "outra"), faixa(2, "tabela")]);
    assert_eq!(comuns, [pos[0], pos[1], pos[0]], "fonte diferente = outra grandeza");
    let (comuns, pos, _) = tres([inf("mu", 0, 0.7), inf("mu", 1, 0.7), faixa(2, "tabela")]);
    assert_eq!(comuns, pos, "fixo não precisa de sorteio comum");
    let (comuns, pos, _) = tres([da_bib(0), faixa(1, "tabela"), da_bib(2)]);
    assert_eq!(comuns, [pos[0], pos[1], pos[0]], "mesma entrada da biblioteca");
    // modelo sem grupo: identidade (nada muda na F0)
    let v = ler("f0-gravado-frenagem.json");
    let doc: CalculoDoc = serde_json::from_value(v).unwrap();
    let p = calculo::problema_de(&doc.modelo_id, 1, &doc.entradas, 1, modelos::achar, 0).unwrap();
    assert!((0..p.forma.entradas().len()).all(|i| p.forma.comum(i) == i));
    // com_comuns recusa o que não é coerente
    let d = trechos::TrechosV1.descricao();
    let f = Forma::com_tipos(&d, &[(trechos::GRUPO, vec![0, 0])]).unwrap();
    let n = f.entradas().len();
    let mut errado: Vec<usize> = (0..n).collect();
    errado[2] = 3; // aponta para frente
    assert!(f.clone().com_comuns(errado).is_err());
    let mut outra_chave: Vec<usize> = (0..n).collect();
    outra_chave[7] = 2; // μ do trecho 2 apontando para a distância do trecho 1
    assert!(f.clone().com_comuns(outra_chave).is_err());
    assert!(f.clone().com_comuns(vec![0; 1]).is_err());
}

#[test]
fn simbolo_no_item_texto_e_typst() {
    use crate::reconstrucao::modelo::simbolo_no_item;
    assert_eq!(simbolo_no_item("μ", Some(0)), ("μ₁".into(), "μ_1".into()));
    assert_eq!(simbolo_no_item("f_a", Some(1)), ("f_a₂".into(), "f_(a,2)".into()));
    assert_eq!(simbolo_no_item("v", Some(5)), ("v₆".into(), "v_6".into()));
    assert_eq!(simbolo_no_item("v_f", None), ("v_f".into(), "v_f".into()));
}

/// Fecho da F1, item 2: a moto deitada de Peck (pista, normal 0,45 / 0,09) truncada em média ± 4 desvios. Com a
/// normal sem corte, P(f_a ≤ 0) = 2,87·10⁻⁷ por amostra: em 2 000 sementes de 20 000 iterações esperam-se ~11
/// sementes com `simulacoes_fora_do_dominio` (aviso pericial nascido de uma cauda sem sentido físico). Com o corte,
/// nenhuma.
#[test]
fn moto_deitada_sem_falha_de_dominio_em_2000_sementes() {
    let id = "arrasto_motocicleta_pista_protetor_peck_2014";
    let bib = biblioteca::achar(id).unwrap().clone();
    let fa = e("fa", 0, bib.unidade, bib.distribuicao.clone(), Procedencia::Biblioteca(ProcBiblioteca { versao: biblioteca::biblioteca().versao.clone(), entrada: bib }));
    let entradas = vec![padrao("v_f", 0), padrao("g", 0), inf("d", 0, 15.0), fa, padrao("theta", 0)];
    let n = 20_000;
    let mut com_falha = Vec::new();
    for semente in 1..=2_000u64 {
        let config = ConfigCalculo { n, semente, condicoes: vec![], correlacoes: vec![] };
        let p = PedidoCalculo { modelo_id: trechos::ID, modelo_versao: 1, entradas: &entradas, cenarios: &[], config: &config };
        let c = calculo::calcular(&p, &ctx()).unwrap();
        assert_eq!(c.estado, EstadoCalculo::Calculado, "{:?}", c.problemas);
        let r = c.resultado.unwrap();
        if r.cenarios[0].validas < n || r.avisos.iter().any(|a| a.codigo == codigo::SIMULACOES_FORA_DO_DOMINIO) {
            com_falha.push(semente);
        }
    }
    assert!(com_falha.is_empty(), "{} sementes com falha de domínio: {com_falha:?}", com_falha.len());
}

/// Fecho da F1, item 4: a fixture de trechos traz a entrada de verdade da biblioteca (Peck, pista) e a memória que o
/// motor imprime para ela (v₂ 11,2483 m/s, v₁ 20,0301 m/s, v 72,1 km/h; símbolos de `simbolo_no_item`).
#[test]
fn fixture_de_trechos_com_a_memoria_do_motor() {
    let doc: CalculoDoc = serde_json::from_value(ler("f1-trechos-forma.json")).unwrap();
    let fa = doc.entradas.iter().find(|e| e.chave == "fa").unwrap();
    let Procedencia::Biblioteca(b) = &fa.procedencia else { panic!() };
    // CONTRATO: M-F2-6 (inventário): a fixture fica gravada na 2026.12; a entrada segue igual à da biblioteca atual
    assert_eq!((&b.entrada, b.versao.as_str()), (biblioteca::achar(&b.entrada.id).unwrap(), "2026.12"));
    assert_eq!(fa.distribuicao, b.entrada.distribuicao);
    let p = PedidoCalculo { modelo_id: &doc.modelo_id, modelo_versao: 1, entradas: &doc.entradas, cenarios: &doc.cenarios, config: &doc.config };
    let r = calculo::calcular(&p, &ctx()).unwrap().resultado.unwrap();
    let gravada = &doc.resultado.as_ref().unwrap().cenarios[0].memoria;
    assert_eq!(gravada, &r.cenarios[0].memoria);
    let fim: Vec<&str> = gravada.iter().rev().take(3).map(|x| x.resultado.as_str()).collect();
    assert_eq!(fim, ["72,1 km/h", "20,0301 m/s", "11,2483 m/s"]);
}

/// Verificação final da F1: a conclusão só diz "tratadas como independentes" quando há duas grandezas incertas
/// de fato. O mesmo μ incerto em três trechos (distâncias fixas) é uma grandeza só (coeficiente comum): a frase
/// não pode afirmar independência que a ressalva `coeficiente_comum` desmente, e a ressalva de independência
/// também não sai. Com fontes diferentes (três grandezas), as duas saem.
#[test]
fn conclusao_nao_diz_independentes_com_uma_grandeza_comum() {
    let mu = |k: u32, fonte: &str| e("mu", k, Unidade::Adim, Distribuicao::Uniforme { min: 0.55, max: 0.7 }, Procedencia::Informado(ProcInformado { fonte: fonte.into() }));
    let entradas = |fontes: [&str; 3]| {
        let mut v = vec![padrao("v_f", 0), padrao("g", 0)];
        for k in 0..3u32 {
            v.extend([inf("d", k, 20.0), mu(k, fontes[k as usize]), padrao("eta", k), padrao("theta", k)]);
        }
        v
    };
    let calc = |ents: &[EntradaVinculada]| {
        let config = ConfigCalculo { n: 20_000, semente: 7, condicoes: vec![], correlacoes: vec![] };
        let p = PedidoCalculo { modelo_id: trechos::ID, modelo_versao: 1, entradas: ents, cenarios: &[], config: &config };
        calculo::calcular(&p, &ctx()).unwrap().resultado.unwrap()
    };
    let tem = |r: &ResultadoCalculo, c: &str| r.avisos.iter().any(|a| a.codigo == c);
    let comum = calc(&entradas(["ensaio", "ensaio", "ensaio"]));
    assert!(tem(&comum, codigo::COEFICIENTE_COMUM) && !tem(&comum, codigo::ENTRADAS_INDEPENDENTES));
    assert!(!comum.conclusao.contains("tratadas como independentes"), "{}", comum.conclusao);
    let separados = calc(&entradas(["a", "b", "c"]));
    assert!(!tem(&separados, codigo::COEFICIENTE_COMUM) && tem(&separados, codigo::ENTRADAS_INDEPENDENTES));
    assert!(separados.conclusao.contains(", tratadas como independentes,"), "{}", separados.conclusao);
}
