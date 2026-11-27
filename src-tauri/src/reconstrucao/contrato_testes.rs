//! Testes de contrato da abertura da F0: os tipos de fio contra as fixtures de forma (ida e volta sem perder nem
//! inventar campo), a compatibilidade (campo com `serde(default)` ausente), a descrição dos modelos contra
//! `modelos.json`, e as regras de fonte do motor. As fixtures são de FORMA: os números são ilustrativos.
//! Dono: abertura / integrador.

use std::path::{Path, PathBuf};

use serde::de::DeserializeOwned;
use serde::Serialize;
use serde_json::Value;

use crate::models::reconstrucao::*;

use super::{avisos, calculo, formato, grandeza, medida, modelos};

fn pasta() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/reconstrucao")
}

fn ler(nome: &str) -> Value {
    let texto = std::fs::read_to_string(pasta().join(nome)).unwrap_or_else(|e| panic!("{nome}: {e}"));
    serde_json::from_str(&texto).unwrap_or_else(|e| panic!("{nome}: {e}"))
}

/// Lê a fixture no tipo e regrava: o JSON tem de voltar igual (nenhum campo perdido, nenhum inventado).
fn ida_e_volta<T: DeserializeOwned + Serialize>(nome: &str) -> T {
    let original = ler(nome);
    let tipado: T = serde_json::from_value(original.clone()).unwrap_or_else(|e| panic!("{nome}: {e}"));
    let regravado = serde_json::to_value(&tipado).unwrap();
    assert_eq!(regravado, original, "{nome}: o Rust não regrava o que leu");
    tipado
}

#[test]
fn fixtures_de_forma_vao_e_voltam() {
    let doc: CalculoDoc = ida_e_volta("calculo-forma.json");
    // CONTRATO: M-F4-6: a fixture da F0 é esquema 1; o programa da F4 lê até 2
    assert_eq!((doc.esquema, doc.estado), (1, EstadoCalculo::Calculado));
    assert!(doc.esquema <= ESQUEMA);
    let novo: CalculoDoc = ida_e_volta("calculo-incompleto.json");
    assert_eq!((novo.estado, novo.resultado.is_none(), novo.problemas.len()), (EstadoCalculo::Incompleto, true, 2));
    let resumos: Vec<ResumoCalculo> = ida_e_volta("resumos-forma.json");
    assert!(resumos.iter().any(|r| !r.legivel && r.esquema > ESQUEMA));
    let _: Vec<EstadoOrigem> = ida_e_volta("origens-forma.json");
    let _: MedidasDisponiveis = ida_e_volta("medidas-forma.json");
    let _: Biblioteca = ida_e_volta("biblioteca-forma.json");
    let leituras: Vec<PedidoLeitura> = ida_e_volta("leituras-forma.json");
    assert_eq!(leituras.len(), 5, "uma leitura de cada tipo");
    let lidas: Vec<EntradaLida> = ida_e_volta("lidas-forma.json");
    assert_eq!(lidas.len(), 8);
    let de_estado: Vec<Aviso> = ida_e_volta("avisos-de-estado-forma.json");
    assert!(de_estado.iter().all(|a| a.origem.is_none() && a.chave.is_some()));
    let comparacoes: Vec<Comparacao> = ida_e_volta("comparacoes-forma.json");
    assert_eq!(comparacoes.len(), 3, "as três variantes");
    let _: RelatorioGerado = ida_e_volta("relatorio-gerado-forma.json");
    // pedidos: só entram (Deserialize)
    let salvar: PedidoSalvar = serde_json::from_value(ler("pedido-salvar-forma.json")).unwrap();
    assert_eq!((salvar.id, salvar.revisao, salvar.entradas.len()), (doc.id, doc.revisao, doc.entradas.len()));
    let criar: PedidoCriar = serde_json::from_value(ler("pedido-criar-forma.json")).unwrap();
    assert_eq!(criar.modelo_id, modelos::frenagem::ID);
}

/// Toda variante de procedência e de distribuição aparece na fixture do documento (com a origem encadeada).
#[test]
fn fixture_cobre_as_variantes() {
    fn junta<'a>(es: &'a [EntradaVinculada], saida: &mut Vec<&'a EntradaVinculada>) {
        for e in es {
            saida.push(e);
            if let Procedencia::Calculo(c) = &e.procedencia {
                junta(&c.entradas, saida);
            }
        }
    }
    let doc: CalculoDoc = serde_json::from_value(ler("calculo-forma.json")).unwrap();
    let mut todas = Vec::new();
    junta(&doc.entradas, &mut todas);
    let lidas: Vec<EntradaLida> = serde_json::from_value(ler("lidas-forma.json")).unwrap();
    let procedencias: Vec<&Procedencia> = todas.iter().map(|e| &e.procedencia).chain(lidas.iter().map(|l| &l.procedencia)).collect();
    let distribuicoes: Vec<&Distribuicao> = todas.iter().map(|e| &e.distribuicao).chain(lidas.iter().map(|l| &l.distribuicao)).collect();
    assert!(procedencias.iter().any(|p| matches!(p, Procedencia::Padrao)));
    assert!(procedencias.iter().any(|p| matches!(p, Procedencia::Informado(_))));
    assert!(procedencias.iter().any(|p| matches!(p, Procedencia::Biblioteca(_))));
    assert!(procedencias.iter().any(|p| matches!(p, Procedencia::Croqui(_))));
    assert!(procedencias.iter().any(|p| matches!(p, Procedencia::Video(v) if v.intervalo.is_some())));
    assert!(procedencias.iter().any(|p| matches!(p, Procedencia::Video(v) if v.intervalo.is_none())));
    assert!(procedencias.iter().any(|p| matches!(p, Procedencia::Calculo(_))));
    // a marca do croqui pelo traçado e descontada do entre-eixos; a medida do vídeo com as ressalvas dela
    assert!(procedencias.iter().any(|p| matches!(p, Procedencia::Croqui(c) if c.medida == MedidaCroqui::Tracado && c.marcas == Some(2))));
    assert!(procedencias.iter().any(|p| matches!(p, Procedencia::Croqui(c) if matches!(c.medida, MedidaCroqui::Descontado { padrao: true, .. }) && c.marcas == Some(4))));
    assert!(procedencias.iter().any(|p| matches!(p, Procedencia::Video(v) if !v.ressalvas.is_empty())));
    assert!(procedencias.iter().any(|p| matches!(p, Procedencia::Calculo(c) if c.resumo.len() == c.entradas.len() && !c.avisos.is_empty())));
    assert!(distribuicoes.iter().any(|d| matches!(d, Distribuicao::Fixo { .. })));
    assert!(distribuicoes.iter().any(|d| matches!(d, Distribuicao::Uniforme { .. })));
    assert!(distribuicoes.iter().any(|d| matches!(d, Distribuicao::Normal { min: None, max: None, .. })));
    assert!(distribuicoes.iter().any(|d| matches!(d, Distribuicao::Normal { min: Some(_), max: Some(_), .. })));
    assert!(distribuicoes.iter().any(|d| matches!(d, Distribuicao::Triangular { .. })));
    assert!(distribuicoes.iter().any(|d| matches!(d, Distribuicao::Encadeada)));
    let r = doc.resultado.as_ref().unwrap();
    let estados: Vec<EstadoVirada> = r.cenarios[0].viradas.iter().map(|v| v.estado).collect();
    for e in [EstadoVirada::NaFaixa, EstadoVirada::ForaDaFaixa, EstadoVirada::NaoVira] {
        assert!(estados.contains(&e), "{e:?}");
    }
}

/// A fixture respeita as regras do contrato que a abertura já sabe conferir: chaves e unidades do modelo, a
/// medida do croqui e a do vídeo pelas funções de `medida`, mensagens do catálogo, e os tetos.
#[test]
fn fixture_coerente_com_o_modelo_e_o_catalogo() {
    let doc: CalculoDoc = serde_json::from_value(ler("calculo-forma.json")).unwrap();
    let modelo = modelos::achar(&doc.modelo_id, doc.modelo_versao).expect("modelo da fixture").descricao();
    assert_eq!(doc.entradas.len(), modelo.entradas.len());
    for (e, d) in doc.entradas.iter().zip(&modelo.entradas) {
        assert_eq!(e.chave, d.chave, "ordem canônica");
        match &e.procedencia {
            Procedencia::Calculo(_) => assert_eq!(e.unidade, grandeza::si_de(d.grandeza), "{}: encadeada entra em SI", e.chave),
            _ => assert!(d.unidades.contains(&e.unidade), "{}: {:?}", e.chave, e.unidade),
        }
        let tipo = match &e.procedencia {
            Procedencia::Padrao => TipoProcedencia::Padrao,
            Procedencia::Informado(_) => TipoProcedencia::Informado,
            Procedencia::Biblioteca(_) => TipoProcedencia::Biblioteca,
            Procedencia::Croqui(_) => TipoProcedencia::Croqui,
            Procedencia::Video(_) => TipoProcedencia::Video,
            Procedencia::Calculo(_) => TipoProcedencia::Calculo,
        };
        assert!(d.procedencias.contains(&tipo), "{}: {tipo:?}", e.chave);
        if let Procedencia::Padrao = e.procedencia {
            let p = d.padrao.as_ref().expect("padrão do modelo");
            assert_eq!((&e.distribuicao, e.unidade), (&p.distribuicao, p.unidade), "{}", e.chave);
        }
        if let (Procedencia::Croqui(c), Distribuicao::Normal { media, .. }) = (&e.procedencia, &e.distribuicao) {
            // a marca de 4 rodas descontada: o centro é o traçado menos o entre-eixos, pela função de `medida`
            let m = medida::distancia_da_copia(c).unwrap();
            assert_eq!((m.distancia_m, m.tracado_m), (*media, c.tracado_m));
            assert_eq!((c.tracado_m, m.distancia_m), (30.1, 27.5));
            assert!(c.carimbo.starts_with("sha256:") && c.carimbo.len() == 7 + 64);
        }
        if let Procedencia::Biblioteca(b) = &e.procedencia {
            assert_eq!((&e.distribuicao, e.unidade), (&b.entrada.distribuicao, b.entrada.unidade));
            assert!(d.biblioteca.contains(&b.entrada.grandeza));
        }
    }
    let lidas: Vec<EntradaLida> = serde_json::from_value(ler("lidas-forma.json")).unwrap();
    for l in &lidas {
        if let Procedencia::Video(v) = &l.procedencia {
            assert_eq!(medida::distribuicao_do_video(v), l.distribuicao);
        }
        // a leitura do croqui nasce fixa, na distância de `medida`
        if let Procedencia::Croqui(c) = &l.procedencia {
            let m = medida::distancia_da_copia(c).unwrap();
            assert_eq!(l.distribuicao, Distribuicao::Fixo { valor: m.distancia_m });
            assert_eq!(c.tracado_m, m.tracado_m);
        }
    }
    // a leitura que o front manda dá a mesma distância da cópia gravada
    let leituras: Vec<PedidoLeitura> = serde_json::from_value(ler("leituras-forma.json")).unwrap();
    let PedidoLeitura::Croqui(leitura) = &leituras[0] else { panic!("a primeira leitura é a do croqui") };
    assert_eq!(medida::distancia_da_leitura(leitura).unwrap().distancia_m, 27.5);

    let r = doc.resultado.as_ref().unwrap();
    let base = calculo::cenario_base(r).expect("cenário base");
    assert_eq!(r.cenarios[0].chave, calculo::CENARIO_BASE);
    assert_eq!(base.entradas.len(), modelo.entradas.len());
    assert_eq!(base.saidas.len(), modelo.saidas.len());
    assert!(base.memoria.len() >= 3 && base.validas <= r.n);
    // histograma, GUM e balanço só na saída principal
    let principal = calculo::saida_principal(base, &modelo).expect("saída principal");
    for s in &base.saidas {
        let e_principal = s.chave == principal.chave;
        assert_eq!((s.histograma.is_some(), s.gum.is_some(), !s.balanco.is_empty()), (e_principal, e_principal, e_principal), "{}", s.chave);
    }
    assert_eq!(principal.balanco.len(), modelo.entradas.len());
    let h = principal.histograma.as_ref().unwrap();
    assert_eq!(h.contagens.len(), CLASSES_HISTOGRAMA);
    assert_eq!(h.contagens.iter().sum::<u32>(), base.validas);
    let fr: f64 = principal.balanco.iter().map(|l| l.fracao).sum();
    assert!((fr - 1.0).abs() < 1e-12);
    // textos prontos pelas regras de D-A: sensibilidade com três significativos e a unidade; erro-padrão em %
    for (l, d) in principal.balanco.iter().zip(&modelo.entradas) {
        assert_eq!(l.sensibilidade.is_some(), l.sensibilidade_texto.is_some(), "{}", l.chave);
        if let (Some(c), Some(t)) = (l.sensibilidade, &l.sensibilidade_texto) {
            assert_eq!(t, &formato::por_unidade(&formato::significativos(c, 3), principal.unidade, d.unidades[0]), "{}", l.chave);
        }
    }
    for p in &base.probabilidades {
        assert_eq!(p.erro_padrao_texto, format!("{} %", formato::significativos(p.erro_padrao * 100.0, 2)));
    }
    assert_eq!(calculo::destaque(r, &modelo).as_deref(), Some("91,0 km/h · 84,9–97,1"));
    // nenhum texto de número com hífen no lugar do sinal de menos
    let theta = base.entradas.iter().find(|e| e.chave == "theta").unwrap();
    assert_eq!((theta.central.t.as_str(), theta.faixa.as_str()), ("−2,00", "−3 a −1"));
    assert!(!serde_json::to_string(&base.memoria).unwrap().contains("-"), "memória com hífen");

    for a in r.avisos.iter().chain(&ler_doc("calculo-incompleto.json").problemas).chain(&ler_avisos("avisos-de-estado-forma.json")) {
        assert_eq!(a.mensagem, avisos::mensagem(&a.codigo), "{}", a.codigo);
        assert_eq!(a.nivel, avisos::nivel(&a.codigo), "{}", a.codigo);
    }
    // os próprios primeiro (pericial, aviso, ressalva; no nível, a ordem do catálogo); depois os da origem
    let proprios: Vec<&Aviso> = r.avisos.iter().take_while(|a| a.origem.is_none()).collect();
    assert!(r.avisos.iter().skip(proprios.len()).all(|a| a.origem.is_some()));
    assert!(proprios.windows(2).all(|p| avisos::ordem(&p[0].codigo) <= avisos::ordem(&p[1].codigo)), "ordem do catálogo");
    // cada ciência do documento cobre um aviso pericial, e nada fica pendente
    for c in &doc.ciencias {
        assert_eq!(avisos::nivel(&c.codigo), Nivel::Pericial);
        assert!(r.avisos.iter().any(|a| a.codigo == c.codigo && a.chave == c.chave && a.item == c.item), "{}", c.codigo);
    }
    assert_eq!(calculo::pendentes(r, &doc.ciencias), 0);
    assert!((N_MIN..=N_MAX).contains(&doc.config.n) && doc.config.semente <= SEMENTE_MAX);
    // a cópia do cálculo de origem: uma linha de resumo por entrada, sem aviso pericial pendente
    for e in &doc.entradas {
        if let Procedencia::Calculo(c) = &e.procedencia {
            assert_eq!(c.resumo.iter().map(|x| x.chave.as_str()).collect::<Vec<_>>(), c.entradas.iter().map(|x| x.chave.as_str()).collect::<Vec<_>>());
            assert!(c.avisos.iter().filter(|a| a.nivel == Nivel::Pericial).all(|a| calculo::ciente(a, &c.ciencias)));
            assert_ne!(c.semente, doc.config.semente, "semente repetida na árvore");
            // os avisos da origem aparecem no resultado com o título dela
            for a in &c.avisos {
                assert!(r.avisos.iter().any(|x| x.codigo == a.codigo && x.chave == a.chave && x.origem.as_deref() == Some(c.titulo.as_str())), "{}", a.codigo);
            }
        }
    }
}

fn ler_avisos(nome: &str) -> Vec<Aviso> {
    serde_json::from_value(ler(nome)).unwrap()
}

/// O entre-eixos padrão é o `ENTRE_EIXOS_M` do Croqui (decisão do dono, Q4): se o Croqui mudar o dele, aparece aqui.
#[test]
fn entre_eixos_padrao_e_o_do_croqui() {
    let traces = Path::new(env!("CARGO_MANIFEST_DIR")).join("../src/modules/croqui/engine/traces.ts");
    let texto = std::fs::read_to_string(&traces).unwrap_or_else(|e| panic!("{}: {e}", traces.display()));
    let linha = texto.lines().find(|l| l.starts_with("export const ENTRE_EIXOS_M")).expect("ENTRE_EIXOS_M em traces.ts");
    let valor: f64 = linha.split('=').nth(1).unwrap().trim().trim_end_matches(';').parse().unwrap();
    assert_eq!(valor, ENTRE_EIXOS_PADRAO_M);
}

fn ler_doc(nome: &str) -> CalculoDoc {
    serde_json::from_value(ler(nome)).unwrap()
}

/// Compatibilidade: documento gravado sem os campos que nasceram com `serde(default)` abre igual ao que os traz
/// vazios; e campo que o programa não conhece não impede a leitura.
#[test]
fn campo_com_default_pode_faltar() {
    fn tirar(v: &mut Value, chaves: &[&str]) {
        match v {
            Value::Object(o) => {
                // no aviso e na ciência, `item` é opcional (ausente = sem entrada citada): zero não é o mesmo que ausente
                let aviso = o.contains_key("nivel") || o.contains_key("ciente_em");
                for c in chaves {
                    let vazio = match o.get(*c) {
                        Some(Value::Array(a)) => a.is_empty(),
                        Some(Value::Null) => true,
                        Some(Value::Number(n)) => *c == "item" && !aviso && n.as_u64() == Some(0),
                        _ => false,
                    };
                    if vazio {
                        o.remove(*c);
                    }
                }
                o.values_mut().for_each(|x| tirar(x, chaves));
            }
            Value::Array(a) => a.iter_mut().for_each(|x| tirar(x, chaves)),
            _ => {}
        }
    }
    let completo = ler("calculo-forma.json");
    let mut enxuto = completo.clone();
    // os campos com `serde(default)` dos tipos do documento
    tirar(&mut enxuto, &["item", "cenarios", "ciencias", "problemas", "condicoes", "correlacoes", "conjunto", "chave", "n", "grupo", "origem"]);
    assert_ne!(enxuto, completo, "o teste tem de tirar alguma coisa");
    let mut a: CalculoDoc = serde_json::from_value(enxuto.clone()).unwrap();
    let b: CalculoDoc = serde_json::from_value(completo).unwrap();
    assert_eq!(a, b);
    // campo desconhecido (de versão futura que não subiu o esquema) é ignorado
    enxuto.as_object_mut().unwrap().insert("campo_do_futuro".into(), Value::Bool(true));
    a = serde_json::from_value(enxuto).unwrap();
    assert_eq!(a, b);
}

/// Os nomes no fio de cada enum (o que o TypeScript escreve).
#[test]
fn nomes_no_fio() {
    fn fio<T: Serialize>(v: T) -> String {
        serde_json::to_value(v).unwrap().as_str().unwrap().to_string()
    }
    let unidades: Vec<String> = [
        Unidade::M,
        Unidade::MS,
        Unidade::KmH,
        Unidade::MS2,
        Unidade::Adim,
        Unidade::Pct,
        Unidade::Rad,
        Unidade::Grau,
        Unidade::RampaPct,
        Unidade::S,
        Unidade::Kg,
    ]
    .into_iter()
    .map(fio)
    .collect();
    assert_eq!(unidades, ["m", "m_s", "km_h", "m_s2", "adim", "pct", "rad", "grau", "rampa_pct", "s", "kg"]);
    assert_eq!(fio(Grandeza::Inclinacao), "inclinacao");
    assert_eq!(fio(TipoProcedencia::Calculo), "calculo");
    assert_eq!(fio(Nivel::Pericial), "pericial");
    assert_eq!(fio(Operador::MaiorIgual), "maior_igual");
    assert_eq!(fio(EstadoVirada::ForaDaFaixa), "fora_da_faixa");
    assert_eq!(fio(NivelConferencia::PrimariaAberta), "primaria_aberta");
    assert_eq!(fio(IncertezaEsperada::ForaDoPadrao), "fora_do_padrao");
    assert_eq!(fio(OrigemIncerteza::DaFonte), "da_fonte");
    assert_eq!(fio(OrigemIntervalo::MonteCarlo), "monte_carlo");
    assert_eq!(fio(TipoConclusao::ValorComIntervalo), "valor_com_intervalo");
    assert_eq!(fio(SituacaoOrigem::Desatualizada), "desatualizada");
    assert_eq!(fio(PapelSaida::Intermediaria), "intermediaria");
    assert_eq!(fio(NaturezaSaida::Minimo), "minimo");
    assert_eq!(serde_json::to_value(MedidaCroqui::Tracado).unwrap(), serde_json::json!({ "tipo": "tracado" }));
    assert_eq!(
        serde_json::to_value(MedidaCroqui::Descontado { entre_eixos_m: ENTRE_EIXOS_PADRAO_M, padrao: true }).unwrap(),
        serde_json::json!({ "tipo": "descontado", "entre_eixos_m": 2.6, "padrao": true })
    );
    assert_eq!(serde_json::to_value(Distribuicao::Encadeada).unwrap(), serde_json::json!({ "tipo": "encadeada" }));
    assert_eq!(serde_json::to_value(Procedencia::Padrao).unwrap(), serde_json::json!({ "tipo": "padrao" }));
    assert_eq!(serde_json::to_value(Comparacao::Igual).unwrap(), serde_json::json!({ "tipo": "igual" }));
    assert_eq!(SEMENTE_MAX, 9_007_199_254_740_991);
    assert!(N_MIN <= N_PADRAO && N_PADRAO <= N_MAX);
}

/// A descrição dos modelos é a de `modelos.json` (a mesma que as telas usam nos testes). Para regravar depois de
/// uma mudança aprovada: `SICRO_RECONSTRUCAO_GRAVAR=1`.
#[test]
fn descricao_dos_modelos_e_a_da_fixture() {
    let descricoes: Vec<DescricaoModelo> = modelos::registro().iter().map(|m| m.descricao()).collect();
    let atual = serde_json::to_value(&descricoes).unwrap();
    let arquivo = pasta().join("modelos.json");
    if std::env::var("SICRO_RECONSTRUCAO_GRAVAR").is_ok() {
        std::fs::write(&arquivo, serde_json::to_string_pretty(&atual).unwrap() + "\n").unwrap();
    }
    assert_eq!(ler("modelos.json"), atual, "a descrição de um modelo mudou: modelo publicado é imutável");
    // e volta para o tipo
    let _: Vec<DescricaoModelo> = ida_e_volta("modelos.json");
}

/// A descrição de cada modelo é coerente: chaves únicas, unidade aceita pela grandeza, padrão dentro do domínio,
/// uma saída principal em unidade proporcional, fórmula e referências presentes.
#[test]
fn descricoes_coerentes() {
    for m in modelos::registro() {
        let d = m.descricao();
        assert!(d.versao >= 1 && !d.titulo.is_empty() && !d.formula.is_empty() && !d.formula_typst.is_empty() && !d.referencias.is_empty(), "{}", d.id);
        for (i, e) in d.entradas.iter().enumerate() {
            assert!(d.entradas[..i].iter().all(|x| x.chave != e.chave), "{}: entrada repetida {}", d.id, e.chave);
            assert!(!e.unidades.is_empty() && e.unidades.iter().all(|u| grandeza::aceita(e.grandeza, *u)), "{}.{}", d.id, e.chave);
            assert!(e.dominio.min < e.dominio.max, "{}.{}", d.id, e.chave);
            assert_eq!(e.padrao.is_some(), e.procedencias.contains(&TipoProcedencia::Padrao), "{}.{}", d.id, e.chave);
            assert_eq!(!e.biblioteca.is_empty(), e.procedencias.contains(&TipoProcedencia::Biblioteca), "{}.{}", d.id, e.chave);
            // o símbolo vale como está em matemática Typst: uma letra (latina ou grega) e, se houver, um índice
            let mut partes = e.simbolo.splitn(2, '_');
            let (letra, indice) = (partes.next().unwrap(), partes.next());
            assert!(letra.chars().count() == 1 && letra.chars().all(char::is_alphabetic), "{}.{}: símbolo {}", d.id, e.chave, e.simbolo);
            assert!(indice.is_none_or(|i| !i.is_empty() && i.chars().all(|c| c.is_ascii_alphanumeric())), "{}.{}: símbolo {}", d.id, e.chave, e.simbolo);
            // premissa: só em entrada com padrão; oração sem ponto final, que começa por "admitid"
            if let Some(p) = &e.premissa {
                assert!(e.padrao.is_some() && p.starts_with("admitid") && !p.ends_with('.'), "{}.{}: {p}", d.id, e.chave);
            }
            assert!(e.procedencias.contains(&TipoProcedencia::Informado), "{}.{}: informar cobre o resto", d.id, e.chave);
            if let Some(p) = &e.padrao {
                assert!(e.unidades.contains(&p.unidade));
                let Distribuicao::Fixo { valor } = p.distribuicao else { panic!("{}.{}: padrão não fixo", d.id, e.chave) };
                let si = grandeza::para_si(p.unidade, valor);
                let dentro = (si > e.dominio.min || (si == e.dominio.min && !e.dominio.min_aberto))
                    && (si < e.dominio.max || (si == e.dominio.max && !e.dominio.max_aberto));
                assert!(dentro, "{}.{}: padrão {si} fora do domínio", d.id, e.chave);
            }
            if let Some(g) = &e.grupo {
                assert!(d.grupos.iter().any(|x| &x.chave == g));
            }
        }
        for (i, s) in d.saidas.iter().enumerate() {
            assert!(d.saidas[..i].iter().all(|x| x.chave != s.chave), "{}: saída repetida {}", d.id, s.chave);
            assert!(grandeza::aceita(s.grandeza, s.unidade) && grandeza::linear(s.unidade), "{}.{}", d.id, s.chave);
            assert!(!s.frase.is_empty());
        }
        assert_eq!(d.saidas.iter().filter(|s| s.papel == PapelSaida::Principal).count(), 1, "{}", d.id);
        // toda referência lida em linha traz a data do acesso
        for f in &d.referencias {
            assert!(!f.autores.is_empty() && !f.titulo.is_empty() && !f.veiculo.is_empty() && !f.local.is_empty(), "{}: {}", d.id, f.titulo);
            assert_eq!(f.url.is_some(), f.acessado_em.is_some(), "{}: {}", d.id, f.titulo);
        }
        let forma = super::modelo::Forma::nova(&d, &[]).unwrap();
        // CONTRATO: M-F3-7: a forma mínima tem `min` itens de cada grupo (até a F2 todo grupo tinha `min` 1)
        let minimo = |grupo: &Option<String>| grupo.as_ref().map_or(1, |g| d.grupos.iter().find(|x| &x.chave == g).map_or(1, |x| x.min as usize));
        assert_eq!((forma.entradas().len(), forma.saidas().len()), (d.entradas.iter().map(|e| minimo(&e.grupo)).sum::<usize>(), d.saidas.iter().map(|s| minimo(&s.grupo)).sum::<usize>()));
    }
    // as posições que o modelo de referência usa são as da ordem canônica
    use modelos::frenagem as f;
    let d = modelos::achar(f::ID, 1).unwrap().descricao();
    let forma = super::modelo::Forma::nova(&d, &[]).unwrap();
    for (chave, pos) in [("d", f::X_D), ("mu", f::X_MU), ("eta", f::X_ETA), ("theta", f::X_THETA), ("v_f", f::X_VF), ("g", f::X_G)] {
        assert_eq!(forma.entrada(chave, 0), Some(pos), "{chave}");
    }
    assert_eq!((forma.saida("v", 0), forma.saida("f", 0)), (Some(f::Y_V), Some(f::Y_F)));
}

/// O `rand_chacha` dá o fluxo do RFC 8439 e os vetores de ouro do contrato, (d) D-G (calculados por fora, em
/// `ferramentas/referencia-gerador.py`): a derivação da chave do subfluxo e o u64 de cada sorteio. Prende a
/// dependência: se uma versão nova do crate mudar a leitura do fluxo, é aqui que aparece.
#[test]
fn gerador_da_o_fluxo_de_referencia() {
    use rand_chacha::rand_core::{RngCore, SeedableRng};
    use rand_chacha::ChaCha20Rng;
    use sha2::{Digest, Sha256};

    // RFC 8439, apêndice A.1, vetor 1: chave zero, contador zero
    let mut zero = ChaCha20Rng::from_seed([0u8; 32]);
    let palavras: Vec<u32> = (0..16).map(|_| zero.next_u32()).collect();
    assert_eq!(
        palavras,
        [
            0xade0b876, 0x903df1a0, 0xe56a5d40, 0x28bd8653, 0xb819d2bd, 0x1aed8da0, 0xccef36a8, 0xc70d778b, 0x7c5941da, 0x8d485751, 0x3fe02477,
            0x374ad8b8, 0xf4b8436a, 0x1ca11815, 0x69b687c3, 0x8665eeb2
        ]
    );

    // chave do subfluxo de (semente 20261125, "mu", item 0)
    let mut h = Sha256::new();
    h.update(super::gerador::ROTULO_SUBFLUXO.as_bytes());
    h.update([0u8]);
    h.update(20_261_125u64.to_le_bytes());
    h.update("mu".as_bytes());
    h.update([0u8]);
    h.update(0u32.to_le_bytes());
    let chave: [u8; 32] = h.finalize().into();
    let hex: String = chave.iter().map(|b| format!("{b:02x}")).collect();
    assert_eq!(hex, "b5bc1d6b97aabb7a7e36fc77ec7410942fbe4f0789d7e52d9dbbf903fa11e9e5");

    // sorteio i = palavras 2i (baixa) e 2i + 1 (alta); uniforme = ((x >> 12) + 0,5) · 2⁻⁵²
    let mut rng = ChaCha20Rng::from_seed(chave);
    for (i, x, bits) in [
        (0u64, 0x1a09ae30bbe102c8u64, 0x3fba09ae30bbe108u64),
        (1, 0x11f8b3cf34d90c04, 0x3fb1f8b3cf34d908),
        (7, 0x4a711da130d8d594, 0x3fd29c47684c3636),
        (8, 0xff2d17acdb0a167c, 0x3fefe5a2f59b6143),
        (199_999, 0x816a8cb77969e2a6, 0x3fe02d5196ef2d3d),
    ] {
        rng.set_word_pos(2 * u128::from(i));
        let obtido = rng.next_u64();
        assert_eq!(obtido, x, "sorteio {i}: {obtido:#018x}");
        let u = ((obtido >> 12) as f64 + 0.5) * (1.0 / 4_503_599_627_370_496.0);
        assert_eq!(u.to_bits(), bits, "uniforme {i}: {u}");
        assert!(u > 0.0 && u < 1.0);
    }
    // em sequência dá o mesmo que por posição
    rng.set_word_pos(0);
    assert_eq!((rng.next_u64(), rng.next_u64()), (0x1a09ae30bbe102c8, 0x11f8b3cf34d90c04));
}

/// O modelo `Reconstrucao` do gerador de PDF existe e a casca compila em PDF comum e em PDF/A-2b sem aviso, com
/// o que o R1 vai precisar: fórmula em modo matemático (a fonte de matemática embutida só neste modelo), número
/// entre aspas dentro da fórmula e forma desenhada. Passam pelo gerador todas as fórmulas que o Rust escreve
/// (a do modelo e os passos da memória da fixture) e todos os textos do catálogo e da fixture: nenhum caractere
/// deles falta nas fontes de texto (senão sairia aviso de troca por □).
#[test]
fn casca_do_relatorio_compila() {
    use crate::relatorio_pdf::{self, testes::contem, Entrada, Modelo};
    use chrono::TimeZone;
    let (doc, descricoes) = (ler("calculo-forma.json"), ler("modelos.json"));
    let base = &doc["resultado"]["cenarios"][0];
    // cada equação com o texto alternativo que o PDF/UA-1 exige: a forma em texto que o Rust já escreve
    let mut equacoes: Vec<Value> =
        descricoes.as_array().unwrap().iter().map(|m| serde_json::json!({ "typst": m["formula_typst"], "alt": m["formula"] })).collect();
    equacoes.extend(base["memoria"].as_array().unwrap().iter().map(|p| {
        serde_json::json!({ "typst": p["typst"], "alt": format!("{} = {}", p["substituido"].as_str().unwrap(), p["resultado"].as_str().unwrap()) })
    }));
    assert!(equacoes.len() >= 4);
    let catalogo: Vec<&str> = avisos::CATALOGO.iter().flat_map(|(_, _, tela, pdf)| [*tela, *pdf]).chain(avisos::FALHAS.iter().map(|(_, t)| *t)).collect();
    let barras = base["saidas"][0]["histograma"]["contagens"].clone();
    let entrada = |pdf_a: bool| Entrada {
        modelo: Modelo::Reconstrucao,
        dados: serde_json::json!({
            "esquema": super::relatorio::ESQUEMA_RELATORIO, "equacoes": equacoes, "barras": barras,
            "calculo": doc, "modelos": descricoes, "catalogo": catalogo,
        }),
        arquivos: vec![],
        momento: chrono::Utc.with_ymd_and_hms(2026, 11, 25, 14, 0, 0).unwrap(),
        ident: "teste".into(),
        pdf_a,
    };
    for pdf_a in [false, true] {
        let saida = relatorio_pdf::gerar(&entrada(pdf_a)).expect("casca do relatório");
        // CONTRATO: M-F5-12 (inventário: as fórmulas dos três modelos da F5 passam a casca para a segunda página)
        assert!(saida.pdf.starts_with(b"%PDF-") && (1..=2).contains(&saida.paginas), "{} páginas", saida.paginas);
        assert!(saida.avisos.is_empty(), "pdf_a = {pdf_a}: {:?}", saida.avisos);
        // sem anexos, o arquivável é o PDF/A-2b com PDF/UA-1; a fonte de matemática vai embutida
        assert_eq!(contem(&saida.pdf, b"<pdfaid:part>2</pdfaid:part>"), pdf_a);
        assert_eq!(contem(&saida.pdf, b"<pdfuaid:part>1</pdfuaid:part>"), pdf_a);
    }
    // o número entre aspas sai como texto, com a vírgula e o sinal de menos
    let texto = relatorio_pdf::texto(&entrada(false)).unwrap();
    for t in ["91,0 km/h", "0,75", "−1,14576°"] {
        assert!(texto.contains(t), "{t}: {texto}");
    }
    // as 50 barras do histograma são 50 formas da largura da barra (2,6 mm); os traços das frações e das
    // raízes também são formas, de altura zero: quem conta barras filtra pela largura
    let formas = relatorio_pdf::testes::formas(&entrada(false));
    let barra = 2.6 * 72.0 / 25.4;
    let barras: Vec<_> = formas.iter().filter(|(_, largura, _)| (largura - barra).abs() < 0.01).collect();
    assert_eq!(barras.len(), CLASSES_HISTOGRAMA, "{formas:?}");
    // CONTRATO: M-F5-12 (com as fórmulas da F5 o histograma da casca desce para a página 2: as barras numa página só)
    assert!(barras.iter().all(|(pagina, _, altura)| *pagina == barras[0].0 && *altura > 0.0));
    assert!(formas.len() > barras.len() && formas.iter().filter(|f| (f.1 - barra).abs() >= 0.01).all(|f| f.2 == 0.0), "{formas:?}");
    // equação sem texto alternativo: o PDF/UA-1 recusa e o relatório cai para o PDF comum, com aviso
    let mut sem_alt = entrada(true);
    sem_alt.dados["equacoes"][0]["alt"] = Value::Null;
    let avisos = relatorio_pdf::gerar(&sem_alt).unwrap().avisos;
    assert!(avisos.len() == 1 && avisos[0].contains("alt text"), "{avisos:?}");
    // sem equação nem barra a casca continua saindo
    let minima = Entrada { dados: serde_json::json!({ "esquema": super::relatorio::ESQUEMA_RELATORIO }), ..entrada(true) };
    assert!(relatorio_pdf::gerar(&minima).unwrap().avisos.is_empty());
    assert!(relatorio_pdf::testes::formas(&minima).is_empty());
}

/// Regras de fonte do motor (as mesmas do `contratos-reconstrucao.py`): fora da fachada `mat`, nenhuma função
/// transcendente da plataforma (como método ou como `f64::nome`), nenhum mapa de ordem instável, nenhum
/// paralelismo, nenhum relógio e nenhum gerador sem fluxo fixo.
#[test]
fn motor_sem_funcao_da_plataforma() {
    /// Funções que dependem da libm da plataforma (ou fundem operações): proibidas como `.nome(` e `f64::nome`.
    const TRANSCENDENTES: &[&str] = &[
        "ln", "log", "log10", "log2", "ln_1p", "exp", "exp2", "exp_m1", "sin", "cos", "tan", "sin_cos", "asin", "acos", "atan", "atan2", "sinh",
        "cosh", "tanh", "asinh", "acosh", "atanh", "powf", "powi", "hypot", "cbrt", "mul_add", "to_radians", "to_degrees",
    ];
    /// Ordem instável, paralelismo, relógio e gerador de fluxo não fixado.
    const OUTROS: &[&str] = &[
        "HashMap", "HashSet", "rayon", "par_iter", "thread::", "StdRng", "SmallRng", "OsRng", "rand_distr", "thread_rng", "rand::random",
        "from_entropy", "getrandom", "Utc::now", "Local::now", "Instant", "SystemTime",
    ];
    fn proibidos_em(codigo: &str) -> Vec<String> {
        let mut achados = Vec::new();
        for nome in TRANSCENDENTES {
            for padrao in [format!(".{nome}("), format!("f64::{nome}"), format!("f32::{nome}")] {
                // `f64::exp` não pode casar com `f64::exp2`: o nome termina onde termina o identificador
                let casa = codigo.match_indices(&padrao).any(|(i, _)| {
                    padrao.ends_with('(') || !codigo[i + padrao.len()..].chars().next().is_some_and(|c| c.is_alphanumeric() || c == '_')
                });
                if casa {
                    achados.push(padrao);
                }
            }
        }
        achados.extend(OUTROS.iter().filter(|p| codigo.contains(**p)).map(|p| p.to_string()));
        achados
    }
    // o próprio teste pega cada forma de escrever
    for (linha, n) in [
        ("let y = x.ln();", 1),
        ("let y = f64::atan2(a, b);", 1),
        ("v.iter().copied().map(f64::to_radians)", 1),
        ("let h = f64::hypot(a, b) + f32::cbrt(c);", 2),
        ("let t = chrono::Utc::now();", 1),
        ("std::thread::spawn(|| ());", 1),
        ("let r = rand::rngs::OsRng;", 1),
        ("let t = std::time::Instant::now();", 1),
        ("let ok = x.is_finite() && f64::from(n) < f64::MAX && y.sqrt() > 0.0;", 0),
        ("use std::f64::consts::FRAC_PI_6;", 0),
        ("let d: DateTime<Utc> = agora;", 0),
    ] {
        assert_eq!(proibidos_em(linha).len(), n, "{linha}: {:?}", proibidos_em(linha));
    }

    fn fontes(dir: &Path, saida: &mut Vec<PathBuf>) {
        let mut itens: Vec<PathBuf> = std::fs::read_dir(dir).unwrap().map(|e| e.unwrap().path()).collect();
        itens.sort();
        for p in itens {
            if p.is_dir() {
                fontes(&p, saida);
            } else if p.extension().is_some_and(|x| x == "rs") {
                saida.push(p);
            }
        }
    }
    let raiz = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/reconstrucao");
    let mut arquivos = Vec::new();
    fontes(&raiz, &mut arquivos);
    assert!(arquivos.len() >= 15, "{}", arquivos.len());
    let mut achados = Vec::new();
    for a in &arquivos {
        let nome = a.strip_prefix(&raiz).unwrap().to_string_lossy().replace('\\', "/");
        // os arquivos de teste conferem o motor por fora e podem usar o `std`
        if nome.ends_with("_testes.rs") {
            continue;
        }
        let texto = std::fs::read_to_string(a).unwrap();
        for (i, linha) in texto.lines().enumerate() {
            let codigo = linha.split("//").next().unwrap_or("");
            for p in proibidos_em(codigo) {
                achados.push(format!("{nome}:{}: {p}", i + 1));
            }
            if nome != "mat.rs" && codigo.contains("libm::") {
                achados.push(format!("{nome}:{}: libm fora da fachada", i + 1));
            }
        }
    }
    assert!(achados.is_empty(), "{achados:#?}");
}
