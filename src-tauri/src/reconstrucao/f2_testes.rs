// Testes da abertura da F2 (contrato-f2): a fixture da evitabilidade, o critério que o cálculo acrescenta, a
// validação do modelo novo e a compatibilidade com o cálculo gravado pela F0 e pela F1. Dono: abertura da F2.
use std::path::Path;

use crate::models::reconstrucao::*;
use crate::reconstrucao::avisos::codigo;
use crate::reconstrucao::biblioteca;
use crate::reconstrucao::calculo::{self, Contexto, PedidoCalculo, CONDICAO_EVITAVEL};
use crate::reconstrucao::modelo::{Forma, Modelo};
use crate::reconstrucao::modelos::{self, evitabilidade, frenagem, trechos};

fn raiz() -> std::path::PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/reconstrucao")
}

fn ler(nome: &str) -> serde_json::Value {
    serde_json::from_str(&std::fs::read_to_string(raiz().join(nome)).unwrap()).unwrap()
}

fn ctx() -> Contexto<'static> {
    Contexto { biblioteca: biblioteca::biblioteca(), versao_sicro: "6.4.0" }
}

fn doc() -> CalculoDoc {
    serde_json::from_value(ler("f2-evitabilidade-forma.json")).unwrap()
}

fn problemas(d: &CalculoDoc) -> Vec<(String, String)> {
    let p = PedidoCalculo { modelo_id: &d.modelo_id, modelo_versao: d.modelo_versao, entradas: &d.entradas, cenarios: &d.cenarios, config: &d.config };
    calculo::validar(&p, &ctx()).into_iter().map(|a| (a.codigo, a.chave.unwrap_or_default())).collect()
}

/// A fixture de forma da F2 (o caso de Silva e Fernandes com a DR dada): ida e volta igual, forma do modelo, o
/// critério nos lugares do resultado e nada no `config`.
#[test]
fn fixture_da_evitabilidade_ida_e_volta() {
    let v = ler("f2-evitabilidade-forma.json");
    let d: CalculoDoc = serde_json::from_value(v.clone()).unwrap();
    assert_eq!(serde_json::to_value(&d).unwrap(), v);
    assert_eq!((d.esquema, d.modelo_id.as_str(), d.modelo_versao), (1, evitabilidade::ID, 1));
    let desc = evitabilidade::EvitabilidadeV1.descricao();
    let forma = Forma::nova(&desc, &[]).unwrap();
    let base = &d.resultado.as_ref().unwrap().cenarios[0];
    let chaves = |v: &[(String, u32)]| v.iter().map(|(c, _)| c.clone()).collect::<Vec<_>>();
    assert_eq!(base.entradas.iter().map(|e| e.chave.clone()).collect::<Vec<_>>(), chaves(forma.entradas()));
    assert_eq!(base.saidas.iter().map(|s| s.chave.clone()).collect::<Vec<_>>(), chaves(forma.saidas()));
    assert_eq!(base.probabilidades.len(), 1);
    assert_eq!(base.probabilidades[0].chave, CONDICAO_EVITAVEL);
    assert!(base.viradas.iter().all(|x| x.condicao == CONDICAO_EVITAVEL) && base.viradas.len() == forma.entradas().len());
    assert!(d.config.condicoes.is_empty());
    // o documento é válido para o modelo (a biblioteca da cópia é a de verdade)
    assert!(problemas(&d).is_empty(), "{:?}", problemas(&d));
}

#[test]
fn criterio_so_no_modelo_de_evitabilidade() {
    let desc = evitabilidade::EvitabilidadeV1.descricao();
    let c = calculo::criterio(&desc).unwrap();
    assert_eq!(
        (c.chave.as_str(), c.saida.as_str(), c.item, c.operador, c.valor, c.unidade),
        (CONDICAO_EVITAVEL, "margem", 0, Operador::MaiorIgual, 0.0, Unidade::M)
    );
    for m in [frenagem::ID, trechos::ID] {
        let d = modelos::atual(m).unwrap().descricao();
        assert!(calculo::criterio(&d).is_none());
        // F0 e F1: as condições do cálculo são as do documento, na mesma ordem
        let config: ConfigCalculo = serde_json::from_value(ler("f0-gravado-frenagem.json")["config"].clone()).unwrap();
        assert_eq!(calculo::condicoes_do_calculo(&d, &config), config.condicoes);
    }
    let mut config = doc().config;
    assert_eq!(calculo::condicoes_do_calculo(&desc, &config), vec![c.clone()]);
    config.condicoes.push(Condicao { chave: "limite".into(), ..c });
    assert_eq!(calculo::condicoes_do_calculo(&desc, &config).len(), 2);
}

/// O modelo de evitabilidade recusa condição do perito (a dele é o critério); os outros, como antes.
#[test]
fn evitabilidade_sem_condicao_do_perito() {
    let mut d = doc();
    d.config.condicoes.push(Condicao { chave: "limite".into(), saida: "margem".into(), item: 0, operador: Operador::Maior, valor: 1.0, unidade: Unidade::M });
    assert!(problemas(&d).iter().any(|(c, _)| c == codigo::CONFIG_INVALIDA));
    // e as procedências do modelo: v_reg só informada; DR não vem de outro cálculo
    let mut d = doc();
    d.entradas[1].procedencia = Procedencia::Padrao;
    assert!(problemas(&d).iter().any(|(c, k)| (c == codigo::PROCEDENCIA_INVALIDA || c == codigo::VALOR_ALTERADO) && k == "v_reg"));
}

#[test]
fn modelo_registrado_e_descricao_coerente() {
    let m = modelos::achar(evitabilidade::ID, 1).unwrap();
    let d = m.descricao();
    assert_eq!((d.pergunta.as_str(), d.conclusao), (evitabilidade::PERGUNTA, TipoConclusao::Evitabilidade));
    let forma = Forma::nova(&d, &[]).unwrap();
    for (i, c) in ["dr", "v_reg", "t_pr", "mu", "eta", "theta", "g"].iter().enumerate() {
        assert_eq!(forma.entrada(c, 0), Some(i));
    }
    assert_eq!(
        (forma.saida("dr", 0), forma.saida("dne", 0), forma.saida("margem", 0)),
        (Some(evitabilidade::Y_DR), Some(evitabilidade::Y_DNE), Some(evitabilidade::Y_MARGEM))
    );
    assert_eq!(
        (evitabilidade::X_DR, evitabilidade::X_VR, evitabilidade::X_TR, evitabilidade::X_MU, evitabilidade::X_ETA, evitabilidade::X_THETA, evitabilidade::X_G),
        (0, 1, 2, 3, 4, 5, 6)
    );
    // os modelos publicados continuam com a mesma versão
    assert_eq!((modelos::atual(frenagem::ID).unwrap().descricao().versao, modelos::atual(trechos::ID).unwrap().descricao().versao), (1, 1));
}

/// Destaque da lista: probabilidade do critério e a margem; sem incerteza, só a margem.
#[test]
fn destaque_da_evitabilidade() {
    let d = doc();
    let desc = evitabilidade::EvitabilidadeV1.descricao();
    let r = d.resultado.clone().unwrap();
    assert_eq!(calculo::destaque(&r, &desc).as_deref(), Some("> 99 % · 4,7 m"));
    // sem incerteza o cálculo dá 4 significativos ao central (contrato (h): "4,677 m"; `m2_testes::e1_fixo_frase_e_b`
    // pelo cálculo inteiro); o destaque copia o texto do central
    let mut fixo = r;
    fixo.cenarios[0].saidas[2].desvio.v = 0.0;
    fixo.cenarios[0].saidas[2].central.t = "4,677".into();
    assert_eq!(calculo::destaque(&fixo, &desc).as_deref(), Some("4,677 m"));
}

/// Cálculo gravado pela F1 (fixture de trechos): lê e regrava igual (a F2 não acrescenta campo aos tipos de fio).
#[test]
fn f1_gravado_le_e_regrava_igual() {
    let v = ler("f1-trechos-forma.json");
    let d: CalculoDoc = serde_json::from_value(v.clone()).unwrap();
    assert_eq!(serde_json::to_value(&d).unwrap(), v);
}

/// Crítica da F2: índice de várias letras vai entre aspas no Typst (o 0.15 recusa `v_reg`); os de uma letra, como
/// na F0 e na F1 (bytes dos PDFs antigos iguais).
#[test]
fn simbolo_com_indice_de_varias_letras_no_typst() {
    use crate::reconstrucao::modelo::simbolo_no_item;
    assert_eq!(simbolo_no_item("v_reg", None), ("v_reg".to_string(), "v_\"reg\"".to_string()));
    assert_eq!(simbolo_no_item("D_NE", Some(1)), ("D_NE₂".to_string(), "D_(\"NE\",2)".to_string()));
    assert_eq!(simbolo_no_item("v_f", None), ("v_f".to_string(), "v_f".to_string()));
    assert_eq!(simbolo_no_item("f_a", Some(1)), ("f_a₂".to_string(), "f_(a,2)".to_string()));
    assert_eq!(simbolo_no_item("μ", Some(0)), ("μ₁".to_string(), "μ_1".to_string()));
}

/// Crítica da F2: o lado da resposta pela regra dos inteiros (97,5 % e 2,5 %), igual à de `documento.ladoDaResposta`.
#[test]
fn lado_da_evitabilidade_pela_regra_dos_inteiros() {
    use calculo::{lado_da_evitabilidade as lado, LadoEvitabilidade::*};
    let p = |favoraveis, validas| ResultadoCondicao { chave: CONDICAO_EVITAVEL.into(), favoraveis, validas, p: 0.0, erro_padrao: 0.0, texto: String::new(), erro_padrao_texto: String::new() };
    let casos = [(39, 40, Para), (38, 40, Indefinido), (20, 40, Indefinido), (2, 40, Indefinido), (1, 40, NaoPara), (0, 40, NaoPara), (0, 0, Indefinido)];
    for (k, m, esperado) in casos {
        assert_eq!(lado(&p(k, m)), esperado, "{k} de {m}");
    }
    assert_eq!(lado(&p(u32::MAX, u32::MAX)), Para);
    assert_eq!(lado(&doc().resultado.unwrap().cenarios[0].probabilidades[0]), Para);
}

/// Fecho da F2 (L6): a fixture é o documento de E6 com o resultado que o motor dá para ele (números de verdade,
/// passo d_f com `v_reg²`, θ de virada −17,6133 %) e a cópia de verdade da entrada de Silva & Fernandes, na versão
/// atual da biblioteca. Para regravar depois de uma mudança aprovada: `SICRO_RECONSTRUCAO_GRAVAR=1`.
#[test]
fn fixture_da_evitabilidade_com_o_resultado_do_motor() {
    let mut d = doc();
    if std::env::var("SICRO_RECONSTRUCAO_GRAVAR").is_ok() {
        let Procedencia::Biblioteca(b) = &mut d.entradas[evitabilidade::X_MU].procedencia else { panic!() };
        b.entrada = biblioteca::achar(&b.entrada.id).unwrap().clone();
        b.versao = biblioteca::biblioteca().versao.clone();
        let p = PedidoCalculo { modelo_id: &d.modelo_id, modelo_versao: d.modelo_versao, entradas: &d.entradas, cenarios: &d.cenarios, config: &d.config };
        d.resultado = calculo::calcular(&p, &ctx()).unwrap().resultado;
        std::fs::write(raiz().join("f2-evitabilidade-forma.json"), serde_json::to_string_pretty(&d).unwrap() + "\n").unwrap();
        d = doc();
    }
    let mu = &d.entradas[evitabilidade::X_MU];
    let Procedencia::Biblioteca(b) = &mu.procedencia else { panic!() };
    assert_eq!((&b.entrada, b.versao.as_str()), (biblioteca::achar(&b.entrada.id).unwrap(), "2027.01")); // CONTRATO: M-F5-12 (inventário): a versão gravada na fixture, como f1_testes.rs:255
    assert_eq!(mu.distribuicao, b.entrada.distribuicao);
    let p = PedidoCalculo { modelo_id: &d.modelo_id, modelo_versao: d.modelo_versao, entradas: &d.entradas, cenarios: &d.cenarios, config: &d.config };
    let r = calculo::calcular(&p, &ctx()).unwrap().resultado.unwrap();
    assert_eq!(d.resultado.as_ref(), Some(&r));
    let base = &r.cenarios[0];
    let df = base.memoria.iter().find(|m| m.simbolo == "d_f").unwrap();
    assert_eq!(df.expressao, "d_f = v_reg²/(2·a)");
    let theta = base.viradas.iter().find(|v| v.chave == "theta").unwrap();
    let x = theta.valor.as_ref().unwrap();
    assert!((x.v - -17.613_337_613_541).abs() < 1e-9 && x.t == "−17,61", "{x:?}");
}

/// Fecho da F2, pendência 1 (Q-F2-10, decisão provisória): sem incerteza na margem, o lado é o do sinal estrito
/// (zero → inconclusivo); com incerteza, a regra dos inteiros de sempre.
#[test]
fn lado_da_resposta_sem_incerteza_pelo_sinal_estrito() {
    use calculo::{lado_da_resposta as lado, LadoEvitabilidade::*};
    let r = doc().resultado.unwrap();
    let base = &r.cenarios[0];
    let p = |favoraveis, validas| ResultadoCondicao { favoraveis, validas, ..base.probabilidades[0].clone() };
    let margem = |central: f64, desvio: f64| {
        let mut s = base.saidas[evitabilidade::Y_MARGEM].clone();
        (s.central.v, s.desvio.v) = (central, desvio);
        s
    };
    // sem incerteza: k/M é 0 ou 1 (com 0 conta como favorável), o lado sai pelo sinal
    assert_eq!(lado(&p(10, 10), &margem(4.677, 0.0)), Para);
    assert_eq!(lado(&p(10, 10), &margem(0.0, 0.0)), Indefinido);
    assert_eq!(lado(&p(10, 10), &margem(-0.0, 0.0)), Indefinido);
    assert_eq!(lado(&p(0, 10), &margem(-4.116, 0.0)), NaoPara);
    // com incerteza, os inteiros (o central não decide)
    for (k, m, esperado) in [(39, 40, Para), (38, 40, Indefinido), (1, 40, NaoPara)] {
        assert_eq!(lado(&p(k, m), &margem(0.0, 1.0)), esperado, "{k} de {m}");
        assert_eq!(lado(&p(k, m), &margem(-3.0, 1.0)), esperado, "{k} de {m}");
    }
    // E5 pela conta inteira: margem exatamente 0, todas favoráveis, lado inconclusivo
    let mut d = doc();
    let dne = evitabilidade::conta(&[33.323_006_402_697, 60.0 / 3.6, 1.0, 0.85, 1.0, 0.0, 9.81]).unwrap().dne;
    for (i, valor) in [(0, dne), (2, 1.0), (3, 0.85)] {
        d.entradas[i].distribuicao = Distribuicao::Fixo { valor };
        d.entradas[i].procedencia = Procedencia::Informado(ProcInformado { fonte: "teste".into() });
    }
    let p = PedidoCalculo { modelo_id: &d.modelo_id, modelo_versao: d.modelo_versao, entradas: &d.entradas, cenarios: &d.cenarios, config: &d.config };
    let r = calculo::calcular(&p, &ctx()).unwrap().resultado.unwrap();
    let b = &r.cenarios[0];
    assert_eq!((b.saidas[evitabilidade::Y_MARGEM].central.v, b.probabilidades[0].favoraveis == b.probabilidades[0].validas), (0.0, true));
    assert_eq!(lado(&b.probabilidades[0], &b.saidas[evitabilidade::Y_MARGEM]), Indefinido);
}
