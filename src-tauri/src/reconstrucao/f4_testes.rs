// Testes da abertura da F4 (contrato-f4): a fixture da guinada, os dois modelos novos no registro, a corda e a flecha
// do croqui como procedência (a regra da entrada e o esquema do documento), e o que prova que F0 a F3 não mudam.
// Dono: abertura da F4.
use std::path::Path;

use crate::models::reconstrucao::*;
use crate::reconstrucao::avisos::{self, codigo};
use crate::reconstrucao::biblioteca;
use crate::reconstrucao::calculo::{self, Contexto, PedidoCalculo};
use crate::reconstrucao::formato;
use crate::reconstrucao::modelo::{ContextoAvisos, Forma, Modelo};
use crate::reconstrucao::modelos::{self, curva, frenagem, guinada};
use crate::reconstrucao::ponte;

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
    serde_json::from_value(ler("f4-guinada-forma.json")).unwrap()
}

fn validar(d: &CalculoDoc) -> Vec<Aviso> {
    let p = PedidoCalculo { modelo_id: &d.modelo_id, modelo_versao: d.modelo_versao, entradas: &d.entradas, cenarios: &d.cenarios, config: &d.config };
    calculo::validar(&p, &ctx())
}

/// A fixture de forma da F4: ida e volta igual, ordem canônica, histograma/GUM/balanço só na principal, documento
/// válido para o modelo (a cópia do croqui refeita bate: corda 30 m e flecha 1,2 m do mesmo vestígio) e esquema 2.
#[test]
fn fixture_da_guinada_ida_e_volta() {
    let v = ler("f4-guinada-forma.json");
    let d: CalculoDoc = serde_json::from_value(v.clone()).unwrap();
    assert_eq!(serde_json::to_value(&d).unwrap(), v);
    assert_eq!((d.esquema, d.modelo_id.as_str(), d.modelo_versao), (2, guinada::ID, 1));
    assert_eq!(calculo::esquema_do_documento(&d.entradas), 2);
    let desc = guinada::GuinadaV1.descricao();
    let forma = Forma::nova(&desc, &[(guinada::GRUPO, 2)]).unwrap();
    let base = &d.resultado.as_ref().unwrap().cenarios[0];
    let pares = |v: &[(String, u32)]| v.to_vec();
    assert_eq!(base.entradas.iter().map(|e| (e.chave.clone(), e.item)).collect::<Vec<_>>(), pares(forma.entradas()));
    assert_eq!(base.saidas.iter().map(|s| (s.chave.clone(), s.item)).collect::<Vec<_>>(), pares(forma.saidas()));
    for (j, s) in base.saidas.iter().enumerate() {
        let principal = j == guinada::Y_V;
        assert_eq!((s.histograma.is_some(), s.gum.is_some(), !s.balanco.is_empty()), (principal, principal, principal), "{} {}", s.chave, s.item);
    }
    assert!(validar(&d).is_empty(), "{:?}", validar(&d));
}

/// Os dois modelos no fim do registro, com a pergunta da velocidade e a conclusão da F0; os publicados na versão 1.
#[test]
fn modelos_registrados() {
    let ids: Vec<String> = modelos::registro().iter().map(|m| m.descricao().id).collect();
    // CONTRATO: M-F5-12 (inventário: a F5 acrescenta três modelos depois destes dois)
    assert_eq!(ids[5..7], [guinada::ID, curva::ID]);
    for m in [&guinada::GuinadaV1 as &dyn Modelo, &curva::CurvaV1] {
        let d = m.descricao();
        assert_eq!((d.versao, d.pergunta.as_str(), d.conclusao), (1, "velocidade", TipoConclusao::ValorComIntervalo));
        assert_eq!(d.saidas.iter().filter(|s| s.papel == PapelSaida::Principal).count(), 1);
        assert!(d.referencias.iter().all(|r| r.acesso == Acesso::Aberto && r.acessado_em.is_some()));
    }
    let g = guinada::GuinadaV1.descricao();
    assert_eq!((g.grupos[0].chave.as_str(), g.grupos[0].min, g.grupos[0].max), (guinada::GRUPO, 1, guinada::ESTACOES_MAX));
    // a mesma pista nos dois modelos (μ, e, g com o mesmo domínio e padrão)
    let c = curva::CurvaV1.descricao();
    for k in ["mu", "e", "g"] {
        assert_eq!(g.entradas.iter().find(|e| e.chave == k), c.entradas.iter().find(|e| e.chave == k), "{k}");
    }
    let f = Forma::nova(&c, &[]).unwrap();
    assert_eq!((f.entrada("r", 0), f.entrada("mu", 0), f.entrada("e", 0), f.entrada("g", 0), f.saida("v_c", 0)), (Some(curva::X_R), Some(curva::X_MU), Some(curva::X_E), Some(curva::X_G), Some(curva::Y_V)));
}

/// Corda e flecha só nas entradas `c` e `m` da guinada, e essas só aceitam a sua (contrato-f4, (e)).
#[test]
fn medida_do_croqui_pela_entrada() {
    use MedidaCroqui::{Corda, Flecha, Tracado};
    let desc = MedidaCroqui::Descontado { entre_eixos_m: 2.6, padrao: true };
    assert!(modelos::medida_aceita(guinada::ID, "c", &Corda) && modelos::medida_aceita(guinada::ID, "m", &Flecha));
    for (chave, m) in [("c", Flecha), ("c", Tracado), ("m", Corda), ("m", desc)] {
        assert!(!modelos::medida_aceita(guinada::ID, chave, &m), "{chave} {m:?}");
    }
    for m in [Corda, Flecha] {
        assert!(!modelos::medida_aceita(frenagem::ID, "d", &m));
    }
    assert!(modelos::medida_aceita(frenagem::ID, "d", &Tracado) && modelos::medida_aceita(frenagem::ID, "d", &desc));
    // na validação: corda no lugar da flecha → origem_invalida
    let mut d = doc();
    let k = d.entradas.iter().position(|e| e.chave == "m" && e.item == 0).unwrap();
    if let Procedencia::Croqui(c) = &mut d.entradas[k].procedencia {
        c.medida = Corda;
    }
    let p = validar(&d);
    assert_eq!(p.iter().map(|a| (a.codigo.as_str(), a.chave.as_deref(), a.item)).collect::<Vec<_>>(), [(codigo::ORIGEM_INVALIDA, Some("m"), Some(0))]);
}

/// Esquema 2 só com corda ou flecha em alguma entrada, também na cópia de uma origem; as fixtures da F0 à F3, 1.
#[test]
fn esquema_pela_corda_e_flecha() {
    for nome in ["calculo-forma.json", "f0-gravado-frenagem.json", "f1-trechos-forma.json", "f1-gravado-trechos.json", "f2-evitabilidade-forma.json", "f3-momentum-forma.json"] {
        let d: CalculoDoc = serde_json::from_value(ler(nome)).unwrap();
        assert_eq!((d.esquema, calculo::esquema_do_documento(&d.entradas)), (1, 1), "{nome}");
    }
    let g = doc();
    let informado: Vec<EntradaVinculada> =
        g.entradas.iter().map(|e| if matches!(e.procedencia, Procedencia::Croqui(_)) { EntradaVinculada { procedencia: Procedencia::Informado(ProcInformado { fonte: "trena".into() }), ..e.clone() } } else { e.clone() }).collect();
    assert_eq!(calculo::esquema_do_documento(&informado), 1);
    // um cálculo que lê a guinada como origem leva a cópia com a corda: esquema 2
    let mut topo: CalculoDoc = serde_json::from_value(ler("f1-trechos-forma.json")).unwrap();
    let origem = ProcCalculo {
        calculo_id: g.id,
        titulo: g.titulo.clone(),
        saida: "v".into(),
        item: 0,
        revisao: g.revisao,
        modelo_id: g.modelo_id.clone(),
        modelo_versao: 1,
        semente: g.config.semente,
        entradas: g.entradas.clone(),
        resumo: vec![],
        avisos: vec![],
        ciencias: vec![],
        lido_em: g.criado_em,
    };
    let k = topo.entradas.iter().position(|e| e.chave == "v_f").unwrap();
    topo.entradas[k].procedencia = Procedencia::Calculo(origem);
    assert_eq!(calculo::esquema_do_documento(&topo.entradas), 2);
    assert!(ESQUEMA >= 2);
}

/// O raio não se encadeia; as velocidades da guinada sim; a velocidade crítica da curva não (é da via, não de
/// veículo: crítica da F4) (`ponte::encadeavel`).
#[test]
fn raio_nao_encadeia() {
    assert!(!ponte::encadeavel(guinada::ID, guinada::SAIDA_RAIO));
    assert!(ponte::encadeavel(guinada::ID, "v") && ponte::encadeavel(guinada::ID, "v_e"));
    assert!(!ponte::encadeavel(curva::ID, "v_c"));
    assert!(ponte::encadeavel(frenagem::ID, "v"));
}

/// Crítica da F4: a flecha aceita cm (a primeira unidade: o perito mede em cm), convertida por ÷ 100; o documento
/// com uma entrada em cm, também na cópia de origem, grava esquema 2.
#[test]
fn flecha_em_centimetros() {
    use crate::reconstrucao::grandeza;
    let d = guinada::GuinadaV1.descricao();
    let m = d.entradas.iter().find(|e| e.chave == "m").unwrap();
    assert_eq!(m.unidades, [Unidade::Cm, Unidade::M]);
    for e in d.entradas.iter().filter(|e| e.chave != "m") {
        assert!(!e.unidades.contains(&Unidade::Cm), "{}", e.chave);
    }
    assert_eq!(grandeza::para_si(Unidade::Cm, 35.0).to_bits(), (35.0_f64 / 100.0).to_bits());
    assert_eq!(grandeza::de_si(Unidade::Cm, 0.35).to_bits(), (0.35_f64 * 100.0).to_bits());
    assert_eq!((grandeza::simbolo(Unidade::Cm), grandeza::casas(Unidade::Cm), grandeza::linear(Unidade::Cm)), ("cm", 1, true));
    assert_eq!(serde_json::to_value(Unidade::Cm).unwrap(), serde_json::json!("cm"));
    let g = doc();
    let informado: Vec<EntradaVinculada> = g
        .entradas
        .iter()
        .map(|e| EntradaVinculada { procedencia: Procedencia::Informado(ProcInformado { fonte: "trena".into() }), ..e.clone() })
        .collect();
    assert_eq!(calculo::esquema_do_documento(&informado), 1);
    let mut em_cm = informado.clone();
    let k = em_cm.iter().position(|e| e.chave == "m" && e.item == 1).unwrap();
    em_cm[k].unidade = Unidade::Cm;
    em_cm[k].distribuicao = Distribuicao::Normal { media: 60.0, desvio: 1.3, min: None, max: None };
    assert_eq!(calculo::esquema_do_documento(&em_cm), 2);
}

/// Crítica da F4: a frase da curva não fala do veículo; a da guinada toma a marca como de guinada (premissa, não
/// afirmação); o destaque da curva na lista leva o prefixo.
#[test]
fn frases_e_destaque_da_f4() {
    use crate::reconstrucao::conclusao::{PREMISSA_CURVA, PREMISSA_GUINADA};
    let c = curva::CurvaV1.descricao();
    let frase_c = format!("{PREMISSA_CURVA} {}", c.saidas[0].frase);
    assert!(!frase_c.contains("veículo") && !frase_c.contains("acima"), "{frase_c}");
    let g = guinada::GuinadaV1.descricao();
    assert!(!g.saidas[0].frase.contains("guinada") && PREMISSA_GUINADA.contains("admitidos a marca como de guinada"));
    assert_eq!(calculo::DESTAQUE_CURVA, "crítica");
    // fecho F4 (pendências 3 e 4): os textos da decisão do fecho
    assert_eq!(PREMISSA_CURVA, "e admitido o atrito pneu–pavimento adotado como o disponível na curva");
    assert_eq!(c.saidas[0].frase, "a velocidade crítica da curva, a maior com que ela pode ser percorrida sem derrapagem com esse atrito");
}

/// Os modelos da F0 à F3 não têm regra sobre as saídas (o gancho novo devolve vazio neles).
#[test]
fn modelos_antigos_sem_aviso_das_saidas() {
    for m in modelos::registro().iter().filter(|m| ![guinada::ID, curva::ID].contains(&m.descricao().id.as_str())) {
        let d = m.descricao();
        let itens: Vec<(&str, u32)> = d.grupos.iter().map(|g| (g.chave.as_str(), g.max)).collect();
        let f = Forma::nova(&d, &itens).unwrap();
        let (ne, ns) = (f.entradas().len(), f.saidas().len());
        let (c, b) = (vec![1.0; ne], vec![false; ne]);
        let ctx = ContextoAvisos { centrais: &c, sem_incerteza: &b, no_padrao: &b };
        assert!(m.avisos_das_saidas(&f, &ctx, &vec![1.0; ns], &vec![1.0; ns]).is_empty(), "{}", d.id);
    }
}

/// Catálogo: os textos do PDF citam as constantes; códigos novos nos níveis do contrato; falhas com texto.
#[test]
fn catalogo_da_f4() {
    use avisos::falha;
    assert!(avisos::texto_pdf(codigo::CORDA_CURTA).contains(&format!("inferior a {} m", formato::curto(guinada::CORDA_CURTA_M))));
    assert!(avisos::texto_pdf(codigo::FLECHA_PEQUENA).contains("1 cm") && avisos::texto_pdf(codigo::FLECHA_PEQUENA).contains("10 %"));
    assert!(avisos::texto_pdf(codigo::RAIOS_NAO_DECRESCEM).contains("1,96"));
    assert!((guinada::RAIO_CRESCE_Z - 1.959_963_984_540_054).abs() < 1e-15 && guinada::ERRO_FLECHA_M == 0.01 && guinada::SENSIBILIDADE_FLECHA_AVISO == 0.10);
    for (c, n) in [
        (codigo::FLECHA_PEQUENA, Nivel::Pericial),
        (codigo::RAIOS_NAO_DECRESCEM, Nivel::Pericial),
        (codigo::CORDA_CURTA, Nivel::Aviso),
        (codigo::PREMISSAS_DA_GUINADA, Nivel::Ressalva),
        (codigo::RAIO_DA_MARCA, Nivel::Ressalva),
        (codigo::ATRITO_TRANSVERSAL, Nivel::Ressalva),
        (codigo::UMA_ESTACAO, Nivel::Ressalva),
        (codigo::CURVA_SEM_TOMBAMENTO, Nivel::Ressalva),
    ] {
        assert_eq!(avisos::nivel(c), n, "{c}");
    }
    assert_eq!(avisos::texto_da_falha(falha::ADERENCIA_NAO_POSITIVA), "sem limite de aderência lateral");
    assert_eq!(avisos::texto_da_falha(falha::FLECHA_ALEM_DA_MEIA_CORDA), "flecha maior que meia corda");
    // fecho F4 (pendência 5): o texto fechado pelo orquestrador
    assert_eq!(
        avisos::texto_pdf(codigo::CURVA_SEM_TOMBAMENTO),
        "A velocidade crítica é da curva, não de um veículo do caso: a conta trata um veículo qualquer como ponto material no limite de aderência lateral, com o atrito disponível adotado (não o atrito de projeto da via, que é de conforto: NCHRP 774, p. 11), e não examina o tombamento, que em veículo alto pode ocorrer antes da derrapagem."
    );
}

/// Fecho da F4 (L6): a fixture é o documento de forma (GG2 nas duas primeiras estações, com incerteza) com o resultado
/// que o motor dá para ele (números de verdade, memória com os passos de entrada e os cinco do modelo). Para regravar
/// depois de uma mudança aprovada: `SICRO_RECONSTRUCAO_GRAVAR=1`.
#[test]
fn fixture_da_guinada_com_o_resultado_do_motor() {
    let mut d = doc();
    let calcular = |d: &CalculoDoc| {
        let p = PedidoCalculo { modelo_id: &d.modelo_id, modelo_versao: d.modelo_versao, entradas: &d.entradas, cenarios: &d.cenarios, config: &d.config };
        calculo::calcular(&p, &ctx()).unwrap()
    };
    if std::env::var("SICRO_RECONSTRUCAO_GRAVAR").is_ok() {
        d.resultado = calcular(&d).resultado;
        std::fs::write(raiz().join("f4-guinada-forma.json"), serde_json::to_string_pretty(&d).unwrap() + "\n").unwrap();
        d = doc();
    }
    let c = calcular(&d);
    assert_eq!(c.estado, EstadoCalculo::Calculado, "{:?}", c.problemas);
    assert_eq!(d.resultado.as_ref(), c.resultado.as_ref());
    let base = &d.resultado.as_ref().unwrap().cenarios[0];
    // os passos de entrada (μ uniforme: o centro; e em rampa: a conversão) e os cinco do modelo (R e v por estação, km/h)
    let simbolos: Vec<&str> = base.memoria.iter().map(|p| p.simbolo.as_str()).collect();
    assert_eq!(simbolos, ["μ", "e", "R₁", "v₁", "R₂", "v₂", "v"]);
    assert_eq!(calculo::destaque(d.resultado.as_ref().unwrap(), &guinada::GuinadaV1.descricao()).as_deref(), Some("98,8 km/h · 95,3–102,4"));
}

/// Fecho da F4 (pendência 1): na guinada e na curva, o passo de entrada da superelevação mostra o `e` que o passo da
/// velocidade usa: em rampa "e = 4 ÷ 100" → "0,04"; em grau "e = tan(10°)" → "0,176327"; negativa, "−0,04" e, no
/// passo seguinte, "(−0,04)". O mesmo número impresso nos dois passos. A θ da frenagem segue com arctan
/// (`c1_testes`, `m1_testes`).
#[test]
fn fecho_superelevacao_na_memoria() {
    let inf = |chave: &str, item: u32, unidade: Unidade, valor: f64| EntradaVinculada {
        chave: chave.into(),
        item,
        unidade,
        distribuicao: Distribuicao::Fixo { valor },
        procedencia: Procedencia::Informado(ProcInformado { fonte: "teste".into() }),
    };
    let memoria = |modelo: &str, un: Unidade, e: f64| {
        let mut entradas = vec![inf("mu", 0, Unidade::Adim, 0.75), inf("e", 0, un, e), inf("g", 0, Unidade::MS2, 9.81)];
        if modelo == guinada::ID {
            entradas.extend([inf("c", 0, Unidade::M, 30.0), inf("m", 0, Unidade::M, 1.2)]);
        } else {
            entradas.insert(0, inf("r", 0, Unidade::M, 94.35));
        }
        let cfg = ConfigCalculo { n: 1000, semente: 7, condicoes: vec![], correlacoes: vec![] };
        let p = PedidoCalculo { modelo_id: modelo, modelo_versao: 1, entradas: &entradas, cenarios: &[], config: &cfg };
        let c = calculo::calcular(&p, &ctx()).unwrap();
        assert_eq!(c.estado, EstadoCalculo::Calculado, "{:?}", c.problemas);
        c.resultado.unwrap().cenarios[0].memoria.clone()
    };
    let casos = [
        (Unidade::RampaPct, 4.0, ["e = rampa ÷ 100", "e = 4 ÷ 100", "0,04", r#"e = "4" div 100 = "0,04""#], "0,04"),
        (Unidade::RampaPct, -4.0, ["e = rampa ÷ 100", "e = −4 ÷ 100", "−0,04", r#"e = "−4" div 100 = "−0,04""#], "(−0,04)"),
        (Unidade::Grau, 10.0, ["e = tan φ", "e = tan(10°)", "0,176327", r#"e = tan("10°") = "0,176327""#], "0,176327"),
    ];
    for modelo in [guinada::ID, curva::ID] {
        for (un, e, esperado, no_seguinte) in &casos {
            let mem = memoria(modelo, *un, *e);
            let i = mem.iter().position(|p| p.simbolo == "e").unwrap_or_else(|| panic!("{modelo} {e}: sem passo do e"));
            let p = &mem[i];
            assert_eq!([p.expressao.as_str(), p.substituido.as_str(), p.resultado.as_str(), p.typst.as_str()], *esperado, "{modelo} {e}");
            assert_eq!(mem.iter().filter(|p| p.simbolo == "e").count(), 1);
            assert!(!mem.iter().any(|p| p.expressao.contains("arctan")), "{modelo} {e}");
            let v = mem.iter().find(|p| p.expressao.contains("(μ + e)")).unwrap();
            assert!(v.substituido.contains(&format!("+ {no_seguinte})")) && v.substituido.contains(&format!("× {no_seguinte})")), "{modelo} {e}: {}", v.substituido);
        }
    }
}
