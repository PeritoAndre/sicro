//! Testes de contrato da abertura da F0: os tipos de fio contra as fixtures de forma (ida e volta sem perder nem
//! inventar campo), a compatibilidade (campo com `serde(default)` ausente), a descrição dos modelos contra
//! `modelos.json`, e as regras de fonte do motor. As fixtures são de FORMA: os números são ilustrativos.
//! Dono: abertura / integrador.

use std::path::{Path, PathBuf};

use serde::de::DeserializeOwned;
use serde::Serialize;
use serde_json::Value;

use crate::models::reconstrucao::*;

use super::{avisos, grandeza, medida, modelos};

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
    assert_eq!((doc.esquema, doc.estado), (ESQUEMA, EstadoCalculo::Calculado));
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
    assert_eq!(lidas.len(), 7);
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
            assert_eq!(medida::comprimento_croqui(&c.pontos, c.px_por_m).unwrap(), *media);
        }
        if let Procedencia::Biblioteca(b) = &e.procedencia {
            assert_eq!((&e.distribuicao, e.unidade), (&b.entrada.distribuicao, b.entrada.unidade));
            assert_eq!(Some(b.entrada.grandeza.as_str()), d.biblioteca.as_deref());
        }
    }
    let lidas: Vec<EntradaLida> = serde_json::from_value(ler("lidas-forma.json")).unwrap();
    for l in &lidas {
        if let Procedencia::Video(v) = &l.procedencia {
            assert_eq!(medida::distribuicao_do_video(v), l.distribuicao);
        }
    }
    let r = doc.resultado.as_ref().unwrap();
    assert_eq!(r.cenarios[0].chave, "base");
    assert_eq!(r.entradas.len(), modelo.entradas.len());
    assert_eq!(r.cenarios[0].saidas.len(), modelo.saidas.len());
    assert_eq!(r.cenarios[0].balanco.len(), modelo.entradas.len());
    let h = r.cenarios[0].saidas[0].histograma.as_ref().unwrap();
    assert_eq!(h.contagens.len(), CLASSES_HISTOGRAMA);
    assert_eq!(h.contagens.iter().sum::<u32>(), r.validas);
    let fr: f64 = r.cenarios[0].balanco.iter().map(|l| l.fracao).sum();
    assert!((fr - 1.0).abs() < 1e-12);
    for a in r.avisos.iter().chain(&ler_doc("calculo-incompleto.json").problemas) {
        assert_eq!(a.mensagem, avisos::mensagem(&a.codigo), "{}", a.codigo);
        assert_eq!(a.nivel, avisos::nivel(&a.codigo), "{}", a.codigo);
    }
    for c in &doc.ciencias {
        assert_eq!(avisos::nivel(&c.codigo), Nivel::Pericial);
        assert!(r.avisos.iter().any(|a| a.codigo == c.codigo));
    }
    assert!((N_MIN..=N_MAX).contains(&doc.config.n) && doc.config.semente <= SEMENTE_MAX);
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
                // no aviso, `item` é opcional (ausente = sem entrada citada): zero não é o mesmo que ausente
                let aviso = o.contains_key("nivel");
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
    tirar(&mut enxuto, &["item", "cenarios", "ciencias", "problemas", "condicoes", "correlacoes", "conjunto", "chave", "n", "grupo"]);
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
            assert_eq!(e.biblioteca.is_some(), e.procedencias.contains(&TipoProcedencia::Biblioteca), "{}.{}", d.id, e.chave);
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
        let forma = super::modelo::Forma::nova(&d, &[]).unwrap();
        assert_eq!((forma.entradas().len(), forma.saidas().len()), (d.entradas.len(), d.saidas.len()));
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

/// O modelo `Reconstrucao` do gerador de PDF existe e a casca compila (o R1 parte de um documento que sai).
#[test]
fn casca_do_relatorio_compila() {
    use chrono::TimeZone;
    let entrada = crate::relatorio_pdf::Entrada {
        modelo: crate::relatorio_pdf::Modelo::Reconstrucao,
        dados: serde_json::json!({ "esquema": super::relatorio::ESQUEMA_RELATORIO }),
        arquivos: vec![],
        momento: chrono::Utc.with_ymd_and_hms(2026, 11, 25, 14, 0, 0).unwrap(),
        ident: "teste".into(),
        pdf_a: false,
    };
    let saida = crate::relatorio_pdf::gerar(&entrada).expect("casca do relatório");
    assert!(saida.pdf.starts_with(b"%PDF-") && saida.paginas == 1, "{} páginas", saida.paginas);
    assert!(saida.avisos.is_empty(), "{:?}", saida.avisos);
}

/// Regras de fonte do motor (as mesmas do `contratos-reconstrucao.py`): fora da fachada `mat`, nenhuma função
/// transcendente da plataforma, nenhum mapa de ordem instável, nenhum paralelismo, nenhum gerador sem fluxo fixo.
#[test]
fn motor_sem_funcao_da_plataforma() {
    const PROIBIDOS: &[&str] = &[
        ".ln(", ".log(", ".log10(", ".log2(", ".ln_1p(", ".exp(", ".exp2(", ".exp_m1(", ".sin(", ".cos(", ".tan(", ".sin_cos(", ".asin(",
        ".acos(", ".atan(", ".atan2(", ".sinh(", ".cosh(", ".tanh(", ".asinh(", ".acosh(", ".atanh(", ".powf(", ".powi(", ".hypot(", ".cbrt(",
        ".mul_add(", ".to_radians(", ".to_degrees(", "f64::ln", "f64::exp", "f64::sin", "f64::cos", "f64::tan", "f64::powf", "f64::powi",
        "HashMap", "HashSet", "rayon", "par_iter", "StdRng", "rand_distr", "thread_rng", "rand::random", "from_entropy",
    ];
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
            for p in PROIBIDOS {
                if codigo.contains(p) {
                    achados.push(format!("{nome}:{}: {p}", i + 1));
                }
            }
            if nome != "mat.rs" && codigo.contains("libm::") {
                achados.push(format!("{nome}:{}: libm fora da fachada", i + 1));
            }
        }
    }
    assert!(achados.is_empty(), "{achados:#?}");
}
