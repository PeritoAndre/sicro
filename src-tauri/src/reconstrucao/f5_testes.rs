// Testes da abertura da F5 (contrato-f5): as fixtures da energia e do ΔV, os três modelos no registro, as unidades
// novas, o esquema 3, A e B dados só fixos, o encadeamento e o catálogo. Dono: abertura da F5.
use std::path::Path;

use crate::models::reconstrucao::*;
use crate::reconstrucao::avisos::{self, codigo, falha};
use crate::reconstrucao::biblioteca;
use crate::reconstrucao::calculo::{self, Contexto, PedidoCalculo};
use crate::reconstrucao::grandeza::{self, IN_M, LBF_N};
use crate::reconstrucao::modelo::Modelo;
use crate::reconstrucao::modelos::{self, delta_v, energia, frenagem, guinada};
use crate::reconstrucao::ponte;

fn raiz() -> std::path::PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/reconstrucao")
}

fn ler(nome: &str) -> serde_json::Value {
    serde_json::from_str(&std::fs::read_to_string(raiz().join(nome)).unwrap()).unwrap()
}

fn doc(nome: &str) -> CalculoDoc {
    serde_json::from_value(ler(nome)).unwrap()
}

fn ctx() -> Contexto<'static> {
    Contexto { biblioteca: biblioteca::biblioteca(), versao_sicro: "6.4.0" }
}

fn validar(d: &CalculoDoc) -> Vec<Aviso> {
    let p = PedidoCalculo { modelo_id: &d.modelo_id, modelo_versao: d.modelo_versao, entradas: &d.entradas, cenarios: &d.cenarios, config: &d.config };
    calculo::validar(&p, &ctx())
}

const FIXTURES: [(&str, &str); 3] =
    [("f5-energia-forma.json", energia::ID), ("f5-energia-ensaio-forma.json", energia::ID_ENSAIO), ("f5-delta-v-forma.json", delta_v::ID)];

/// As três fixtures de forma: ida e volta igual, esquema 3, documento válido para o modelo.
#[test]
fn fixtures_da_f5_ida_e_volta() {
    for (nome, id) in FIXTURES {
        let v = ler(nome);
        let d: CalculoDoc = serde_json::from_value(v.clone()).unwrap();
        assert_eq!(serde_json::to_value(&d).unwrap(), v, "{nome}");
        assert_eq!((d.esquema, d.modelo_id.as_str(), d.modelo_versao), (3, id, 1), "{nome}");
        assert_eq!(calculo::esquema_do(&d.modelo_id, &d.entradas), 3, "{nome}");
        assert!(validar(&d).is_empty(), "{nome}: {:?}", validar(&d));
    }
}

/// Os três no fim do registro, sob a pergunta nova; a EBS e o ΔV como principais; referências abertas.
#[test]
fn modelos_registrados() {
    let ids: Vec<String> = modelos::registro().iter().map(|m| m.descricao().id).collect();
    // crítica: posições fixas (o fim do registro muda na F6)
    assert_eq!(ids[7..10], [energia::ID, energia::ID_ENSAIO, delta_v::ID]);
    for m in [&energia::EnergiaV1 as &dyn Modelo, &energia::EnergiaEnsaioV1, &delta_v::DeltaVV1] {
        let d = m.descricao();
        assert_eq!((d.versao, d.pergunta.as_str()), (1, "severidade"), "{}", d.id);
        assert!(d.referencias.iter().all(|r| r.acesso == Acesso::Aberto && r.acessado_em.is_some()), "{}", d.id);
        assert!(modelos::da_f5(&d.id));
    }
    for m in modelos::registro().iter().take(7) {
        assert!(!modelos::da_f5(&m.descricao().id));
    }
    let e = energia::EnergiaV1.descricao();
    assert_eq!(e.conclusao, TipoConclusao::ValorComIntervalo);
    assert_eq!((e.grupos[0].chave.as_str(), e.grupos[0].min, e.grupos[0].max), (energia::GRUPO, 2, 6));
    assert_ne!(energia::GRUPO, guinada::GRUPO, "a tela põe \"início da marca\" no grupo da guinada");
    let principais = |d: &DescricaoModelo| d.saidas.iter().filter(|s| s.papel == PapelSaida::Principal).map(|s| s.chave.clone()).collect::<Vec<_>>();
    assert_eq!(principais(&e), ["ebs"]);
    assert_eq!(principais(&energia::EnergiaEnsaioV1.descricao()), ["ebs"]);
    let dv = delta_v::DeltaVV1.descricao();
    assert_eq!((dv.conclusao, principais(&dv)), (TipoConclusao::DeltaV, vec!["dv".to_string()]));
    // a frase da EBS diz o que ela não é; a pergunta da tela e do PDF não é a da velocidade
    assert!(e.saidas[0].frase.contains("que não é a velocidade de tráfego nem a de impacto"));
    for (chave, un) in [("c", [Unidade::Cm, Unidade::M]), ("l", [Unidade::M, Unidade::Cm])] {
        assert_eq!(e.entradas.iter().find(|x| x.chave == chave).unwrap().unidades, un, "{chave}");
    }
}

/// Unidades novas (contrato-f5, (c)): fatores exatos, ida e volta, símbolos, casas, nomes no fio, a primeira
/// unidade de cada grandeza; um caso da fonte em lb/in convertido (Hicks 1993, p. 64: A 288,2 lb/in, B 66,3 lb/in²).
#[test]
fn unidades_da_f5() {
    assert_eq!(LBF_N, 0.453_592_37 * 9.806_65);
    assert_eq!(grandeza::para_si(Unidade::LbIn, 1.0).to_bits(), (1.0 * LBF_N / IN_M).to_bits());
    assert!((grandeza::para_si(Unidade::LbIn, 1.0) - 175.126_835_246_476_36).abs() < 1e-10);
    assert!((grandeza::para_si(Unidade::LbIn2, 1.0) - 6_894.757_293_168_361).abs() < 1e-8);
    assert!((grandeza::para_si(Unidade::LbIn, 288.2) / 1000.0 - 50.471_553_918).abs() < 1e-8);
    assert!((grandeza::para_si(Unidade::LbIn2, 66.3) / 1000.0 - 457.122_408_537).abs() < 1e-8);
    assert_eq!(grandeza::para_si(Unidade::KnM, 50.0), 50_000.0);
    assert_eq!(grandeza::para_si(Unidade::Kj, 87.6), 87_600.0);
    let todas = [
        (Unidade::KnM, "kn_m", "kN/m", 2),
        (Unidade::LbIn, "lb_in", "lb/in", 1),
        (Unidade::NM, "n_m", "N/m", 0),
        (Unidade::KnM2, "kn_m2", "kN/m²", 1),
        (Unidade::LbIn2, "lb_in2", "lb/in²", 1),
        (Unidade::NM2, "n_m2", "N/m²", 0),
        (Unidade::Kj, "kj", "kJ", 2),
        (Unidade::J, "j", "J", 0),
    ];
    for (u, fio, simbolo, casas) in todas {
        assert_eq!(serde_json::to_value(u).unwrap(), serde_json::json!(fio));
        assert_eq!((grandeza::simbolo(u), grandeza::casas(u), grandeza::linear(u)), (simbolo, casas, true), "{fio}");
        for x in [0.0, 1.0, 288.2, 66.3, 1.0e5] {
            let ida = grandeza::de_si(u, grandeza::para_si(u, x));
            assert!((ida - x).abs() <= 1e-12 * x.abs().max(1.0), "{fio} {x}: {ida}");
        }
    }
    assert_eq!(grandeza::unidades_de(Grandeza::RigidezA), [Unidade::KnM, Unidade::LbIn, Unidade::NM]);
    assert_eq!(grandeza::unidades_de(Grandeza::RigidezB), [Unidade::KnM2, Unidade::LbIn2, Unidade::NM2]);
    assert_eq!(grandeza::unidades_de(Grandeza::Energia), [Unidade::Kj, Unidade::J]);
    assert_eq!(
        (grandeza::si_de(Grandeza::RigidezA), grandeza::si_de(Grandeza::RigidezB), grandeza::si_de(Grandeza::Energia)),
        (Unidade::NM, Unidade::NM2, Unidade::J)
    );
}

/// Esquema 3 no documento de modelo da F5 ou com unidade nova, também numa cópia de origem; F0 a F4 como antes.
#[test]
fn esquema_da_f5() {
    for (nome, esquema) in [
        ("calculo-forma.json", 1),
        ("f0-gravado-frenagem.json", 1),
        ("f1-trechos-forma.json", 1),
        ("f1-gravado-trechos.json", 1),
        ("f2-evitabilidade-forma.json", 1),
        ("f3-momentum-forma.json", 1),
        ("f4-guinada-forma.json", 2),
    ] {
        let d = doc(nome);
        assert_eq!((d.esquema, calculo::esquema_do(&d.modelo_id, &d.entradas)), (esquema, esquema), "{nome}");
    }
    assert!(ESQUEMA >= 3);
    // a frenagem que lê de um cálculo da F5 (o caso não existe na tela; a regra é pela cópia) grava 3
    let e = doc("f5-energia-forma.json");
    let mut topo = doc("f1-trechos-forma.json");
    let origem = ProcCalculo {
        calculo_id: e.id,
        titulo: e.titulo.clone(),
        saida: energia::SAIDA_E.into(),
        item: 0,
        revisao: e.revisao,
        modelo_id: e.modelo_id.clone(),
        modelo_versao: 1,
        semente: e.config.semente,
        entradas: e.entradas.clone(),
        resumo: vec![],
        avisos: vec![],
        ciencias: vec![],
        lido_em: e.criado_em,
    };
    let k = topo.entradas.iter().position(|x| x.chave == "v_f").unwrap();
    topo.entradas[k].procedencia = Procedencia::Calculo(origem);
    // pela regra da F4 seria 2 (o esmagamento em cm da cópia); pela da F5, 3
    assert_eq!((calculo::esquema_do_documento(&topo.entradas), calculo::esquema_do(&topo.modelo_id, &topo.entradas)), (2, 3));
    // o ΔV sem entrada nenhuma (recém-criado) já é 3, pelo modelo
    assert_eq!(calculo::esquema_do(delta_v::ID, &[]), 3);
    assert_eq!(calculo::esquema_do(frenagem::ID, &[]), 1);
}

/// A e B dados entram só fixos (contrato-f5, (d)): com incerteza, `entrada_invalida` na própria entrada; o modelo do
/// ensaio e os da F0 à F4 não têm a regra.
#[test]
fn rigidez_dada_so_fixa() {
    assert_eq!(energia::EnergiaV1.entradas_sem_incerteza(), ["a", "b"]);
    // CONTRATO: VF5-1 (verificação final): os dados do ensaio também só fixos (o teste próprio está logo abaixo)
    for m in modelos::registro().iter().filter(|m| m.descricao().id != energia::ID && m.descricao().id != energia::ID_ENSAIO) {
        assert!(m.entradas_sem_incerteza().is_empty(), "{}", m.descricao().id);
    }
    for chave in ["a", "b"] {
        let mut d = doc("f5-energia-forma.json");
        let k = d.entradas.iter().position(|e| e.chave == chave).unwrap();
        d.entradas[k].distribuicao = Distribuicao::Normal { media: 50.0, desvio: 5.0, min: None, max: None };
        let p = validar(&d);
        assert_eq!(p.iter().map(|a| (a.codigo.as_str(), a.chave.as_deref())).collect::<Vec<_>>(), [(codigo::ENTRADA_INVALIDA, Some(chave))], "{chave}");
    }
}

/// VF5-1 (verificação final): a frase do modelo do ensaio diz "a incerteza dos dados do ensaio de barreira, tomados
/// como exatos"; com v_t, m_t, c_t ou l_t sorteados ela seria falsa (o contrato (d) os dá com incerteza "nunca").
/// Outra distribuição que não fixa é `entrada_invalida`, como em A e B; o b₀ segue com a incerteza.
#[test]
fn vf_dados_do_ensaio_so_fixos() {
    assert_eq!(energia::EnergiaEnsaioV1.entradas_sem_incerteza(), ["v_t", "m_t", "c_t", "l_t"]);
    assert!(validar(&doc("f5-energia-ensaio-forma.json")).is_empty());
    for chave in ["v_t", "m_t", "c_t", "l_t"] {
        let mut d = doc("f5-energia-ensaio-forma.json");
        let k = d.entradas.iter().position(|e| e.chave == chave).unwrap();
        let Distribuicao::Fixo { valor } = d.entradas[k].distribuicao else { panic!("{chave} fixo na fixture") };
        d.entradas[k].distribuicao = Distribuicao::Normal { media: valor, desvio: valor / 20.0, min: None, max: None };
        let p = validar(&d);
        assert_eq!(p.iter().map(|a| (a.codigo.as_str(), a.chave.as_deref())).collect::<Vec<_>>(), [(codigo::ENTRADA_INVALIDA, Some(chave))], "{chave}");
    }
    let mut d = doc("f5-energia-ensaio-forma.json");
    let k = d.entradas.iter().position(|e| e.chave == "b0").unwrap();
    assert!(!matches!(d.entradas[k].distribuicao, Distribuicao::Fixo { .. }));
    d.entradas[k].distribuicao = Distribuicao::Normal { media: 8.0, desvio: 1.0, min: None, max: None };
    assert!(validar(&d).is_empty(), "b₀ com incerteza continua aceito");
}

/// Da energia só a energia abastece outro cálculo (a EBS não é velocidade de veículo); do ΔV, nada.
#[test]
fn encadeamento_da_f5() {
    for id in [energia::ID, energia::ID_ENSAIO] {
        assert!(ponte::encadeavel(id, energia::SAIDA_E), "{id}");
        for s in ["ebs", "a", "b"] {
            assert!(!ponte::encadeavel(id, s), "{id} {s}");
        }
    }
    assert!(!ponte::encadeavel(delta_v::ID, "dv"));
    assert!(ponte::encadeavel(frenagem::ID, "v") && ponte::encadeavel(guinada::ID, "v"));
}

/// Catálogo da F5: níveis, textos com a fonte, falhas; prefixos do destaque e premissas da frase.
#[test]
fn catalogo_da_f5() {
    use crate::reconstrucao::conclusao::{DELTA_V_NAO_E_VELOCIDADE, PREMISSA_DELTA_V, PREMISSA_ENERGIA};
    for (c, n) in [
        (codigo::RIGIDEZ_SEM_INCERTEZA, Nivel::Pericial),
        (codigo::PERFIL_FORA_DO_PROTOCOLO, Nivel::Aviso),
        (codigo::PREMISSAS_DA_ENERGIA, Nivel::Ressalva),
        (codigo::EBS_NAO_E_VELOCIDADE, Nivel::Ressalva),
        (codigo::RIGIDEZ_DA_FROTA, Nivel::Ressalva),
        (codigo::RIGIDEZ_DO_ENSAIO, Nivel::Ressalva),
        (codigo::FORCA_OBLIQUA, Nivel::Ressalva),
        (codigo::RESTITUICAO_IGNORADA, Nivel::Ressalva),
        (codigo::COLISAO_CENTRAL, Nivel::Ressalva),
        (codigo::DV_NAO_E_VELOCIDADE, Nivel::Ressalva),
        (codigo::EXATIDAO_DO_METODO, Nivel::Ressalva),
    ] {
        assert_eq!(avisos::nivel(c), n, "{c}");
    }
    assert!(avisos::texto_pdf(codigo::EBS_NAO_E_VELOCIDADE).contains("Não é a velocidade do veículo no tráfego nem a de impacto"));
    assert!(avisos::texto_pdf(codigo::DV_NAO_E_VELOCIDADE).contains("Não é a velocidade do veículo no tráfego nem a de impacto"));
    assert!(avisos::texto_pdf(codigo::RIGIDEZ_DA_FROTA).contains("there is no particular technical basis for averaging them independently"));
    assert!(avisos::texto_pdf(codigo::RESTITUICAO_IGNORADA).contains("NHTSA, 1986, p. 2.31"));
    // crítica: os coeficientes incorporam a restituição de modo empírico (não "desconsiderada"); o erro do método fora do intervalo
    assert!(avisos::texto_pdf(codigo::RESTITUICAO_IGNORADA).contains("p. 2.15 e 2.16") && avisos::mensagem(codigo::RESTITUICAO_IGNORADA) == "Restituição não modelada");
    assert!(avisos::texto_pdf(codigo::EXATIDAO_DO_METODO).contains("até 40 % a 45 %") && avisos::texto_pdf(codigo::EXATIDAO_DO_METODO).contains("não inclui esse erro do método"));
    {
        use crate::reconstrucao::conclusao::{RESULTADOS_SEM_RIGIDEZ, RESULTADOS_SEM_RIGIDEZ_NEM_ENSAIO, RESULTADOS_SO_METODO, RESULTADO_SEM_ENSAIO, RESULTADO_SEM_RIGIDEZ};
        for t in [RESULTADO_SEM_RIGIDEZ, RESULTADO_SEM_ENSAIO, RESULTADOS_SEM_RIGIDEZ, RESULTADOS_SEM_RIGIDEZ_NEM_ENSAIO, RESULTADOS_SO_METODO] {
            assert!(t.starts_with(' ') && t.ends_with('.') && t.contains("erro do próprio método"), "{t}");
        }
        assert!(!PREMISSA_DELTA_V.contains("restituição"));
    }
    assert!(avisos::texto_pdf(codigo::FORCA_OBLIQUA).contains("45°") && energia::ALFA_MAX_RAD == std::f64::consts::PI / 4.0);
    assert_eq!(avisos::texto_da_falha(falha::LIMIAR_ACIMA_DO_ENSAIO), "velocidade sem deformação permanente não menor que a do ensaio");
    assert_eq!(avisos::texto_da_falha(falha::ENERGIA_NAO_POSITIVA), "energia total não positiva");
    assert_eq!((calculo::DESTAQUE_EBS, calculo::DESTAQUE_DELTA_V), ("EBS", "ΔV"));
    assert!(PREMISSA_ENERGIA.starts_with("e admitid") && PREMISSA_DELTA_V.starts_with("e admitid") && DELTA_V_NAO_E_VELOCIDADE.ends_with('.'));
}

/// A e B do ensaio saem do mesmo sorteio de b₀ (contrato-f5, (f)): com o perfil, a largura e a massa do próprio
/// ensaio, a EBS é a velocidade do ensaio em toda iteração (EE1: 56 km/h); sorteados em separado, não seria.
#[test]
fn a_e_b_juntos_iteracao_a_iteracao() {
    let mut d = doc("f5-energia-ensaio-forma.json");
    let fixo = |chave: &str, item: u32, unidade: Unidade, valor: f64| EntradaVinculada {
        chave: chave.into(),
        item,
        unidade,
        distribuicao: Distribuicao::Fixo { valor },
        procedencia: Procedencia::Informado(ProcInformado { fonte: "ensaio".into() }),
    };
    d.entradas.retain(|e| !["l", "m", "c"].contains(&e.chave.as_str()));
    d.entradas.extend([fixo("l", 0, Unidade::M, 1.5), fixo("m", 0, Unidade::Kg, 1400.0)]);
    d.entradas.extend((0..6).map(|k| fixo("c", k, Unidade::Cm, 50.0)));
    let p = PedidoCalculo { modelo_id: &d.modelo_id, modelo_versao: 1, entradas: &d.entradas, cenarios: &d.cenarios, config: &d.config };
    let c = calculo::calcular(&p, &ctx()).unwrap();
    assert_eq!(c.estado, EstadoCalculo::Calculado, "{:?}", c.problemas);
    let r = c.resultado.unwrap();
    let ebs = r.cenarios[0].saidas.iter().find(|s| s.chave == "ebs").unwrap();
    let a = r.cenarios[0].saidas.iter().find(|s| s.chave == "a").unwrap();
    assert!(a.desvio.v > 1.0, "A varia com b₀");
    for v in [ebs.central.v, ebs.percentis.p2_5.v, ebs.percentis.p97_5.v] {
        assert!((v - 56.0).abs() < 1e-9, "{v}");
    }
    assert!(ebs.desvio.v < 1e-9);
}

/// Crítica (M-F5-12): as fórmulas dos três modelos da F5 e os textos do catálogo passam pelo gerador de PDF em
/// PDF comum e em PDF/A-2b sem aviso (nenhum caractere fora das fontes, cada equação com texto alternativo). A casca
/// da F0 à F4 (`contrato_testes::casca_do_relatorio_compila`) segue com uma página e as barras na página 1.
#[test]
fn casca_com_as_formulas_da_f5() {
    use crate::relatorio_pdf::{self, testes::contem, Entrada, Modelo as ModeloPdf};
    use chrono::TimeZone;
    let descricoes = ler("modelos.json");
    let equacoes: Vec<serde_json::Value> = descricoes
        .as_array()
        .unwrap()
        .iter()
        .filter(|m| modelos::da_f5(m["id"].as_str().unwrap()))
        .map(|m| serde_json::json!({ "typst": m["formula_typst"], "alt": m["formula"] }))
        .collect();
    assert_eq!(equacoes.len(), 3);
    let catalogo: Vec<&str> = avisos::CATALOGO.iter().flat_map(|(_, _, tela, pdf)| [*tela, *pdf]).chain(avisos::FALHAS.iter().map(|(_, t)| *t)).collect();
    let entrada = |pdf_a: bool| Entrada {
        modelo: ModeloPdf::Reconstrucao,
        dados: serde_json::json!({
            "esquema": super::relatorio::ESQUEMA_RELATORIO, "equacoes": equacoes, "calculo": ler("f5-energia-forma.json"),
            "modelos": descricoes, "catalogo": catalogo,
        }),
        arquivos: vec![],
        momento: chrono::Utc.with_ymd_and_hms(2026, 11, 27, 14, 0, 0).unwrap(),
        ident: "teste".into(),
        pdf_a,
    };
    for pdf_a in [false, true] {
        let saida = relatorio_pdf::gerar(&entrada(pdf_a)).expect("casca da F5");
        assert!(saida.pdf.starts_with(b"%PDF-") && saida.paginas >= 1);
        assert!(saida.avisos.is_empty(), "pdf_a = {pdf_a}: {:?}", saida.avisos);
        assert_eq!(contem(&saida.pdf, b"<pdfaid:part>2</pdfaid:part>"), pdf_a);
        assert_eq!(contem(&saida.pdf, b"<pdfuaid:part>1</pdfuaid:part>"), pdf_a);
    }
}

/// Fecho da F5 (L6): as três fixtures são os documentos de forma com o resultado que o motor dá para eles (números de
/// verdade, memória com os passos de entrada e os do modelo, frase, avisos; biblioteca 2027.02). Para regravar depois
/// de uma mudança aprovada: `SICRO_RECONSTRUCAO_GRAVAR=1`.
#[test]
fn fixtures_da_f5_com_o_resultado_do_motor() {
    let calcular = |d: &CalculoDoc| {
        let p = PedidoCalculo { modelo_id: &d.modelo_id, modelo_versao: d.modelo_versao, entradas: &d.entradas, cenarios: &d.cenarios, config: &d.config };
        calculo::calcular(&p, &ctx()).unwrap()
    };
    for (nome, id) in FIXTURES {
        let mut d = doc(nome);
        if std::env::var("SICRO_RECONSTRUCAO_GRAVAR").is_ok() {
            let c = calcular(&d);
            (d.estado, d.resultado, d.problemas, d.versoes) = (c.estado, c.resultado, c.problemas, c.versoes);
            std::fs::write(raiz().join(nome), serde_json::to_string_pretty(&d).unwrap() + "\n").unwrap();
            d = doc(nome);
        }
        let c = calcular(&d);
        assert_eq!(c.estado, EstadoCalculo::Calculado, "{nome}: {:?}", c.problemas);
        assert_eq!((d.estado, d.resultado.as_ref(), &d.versoes), (EstadoCalculo::Calculado, c.resultado.as_ref(), &c.versoes), "{nome}");
        assert_eq!(d.versoes.biblioteca, "2027.02", "{nome}");
        let r = d.resultado.as_ref().unwrap();
        assert!(!r.cenarios[0].memoria.is_empty() && !r.conclusao.is_empty(), "{nome}");
        let desc = modelos::achar(id, 1).unwrap().descricao();
        let destaque = calculo::destaque(r, &desc).unwrap();
        assert!(destaque.starts_with(if id == delta_v::ID { "ΔV " } else { "EBS " }), "{nome}: {destaque}");
    }
}
