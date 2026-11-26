// Ligações do fecho da F1 (contrato-f1, (l)): o modelo de vários trechos pelos comandos, com a calculadora, a
// biblioteca e o gerador de PDF de verdade, num caso temporário. Filho de `reconstrucao_commands::testes`.

use super::*;
use crate::models::reconstrucao::{LeituraCroqui, MedidaCroqui, PontoPx, ProcBiblioteca, TipoObjetoCroqui, ENTRE_EIXOS_PADRAO_M};
use crate::reconstrucao::modelo::Modelo as _;
use crate::reconstrucao::modelos::trechos;
use crate::reconstrucao::relatorio::testes::{aparece, nao_sai_t, textos_de_numero};

const G: f64 = 9.81;
const SEMENTE: u64 = 20_261_126;
const PECK_PISTA: &str = "arrasto_motocicleta_pista_protetor_peck_2014";

fn verdade() -> Meio<'static> {
    meio_com(biblioteca::biblioteca(), calculo::calcular)
}

fn ent(chave: &str, item: u32, unidade: Unidade, distribuicao: Distribuicao, fonte: &str) -> EntradaVinculada {
    EntradaVinculada { chave: chave.into(), item, unidade, distribuicao, procedencia: Procedencia::Informado(ProcInformado { fonte: fonte.into() }) }
}

fn fixo(chave: &str, item: u32, unidade: Unidade, valor: f64) -> EntradaVinculada {
    ent(chave, item, unidade, Distribuicao::Fixo { valor }, "Gurgel 2015, Fig. 5")
}

fn lida(chave: &str, item: u32, l: EntradaLida) -> EntradaVinculada {
    EntradaVinculada { chave: chave.into(), item, unidade: l.unidade, distribuicao: l.distribuicao, procedencia: l.procedencia }
}

fn padrao(chave: &str, item: u32) -> EntradaVinculada {
    let d = trechos::TrechosV1.descricao();
    let p = d.entradas.iter().find(|x| x.chave == chave).unwrap().padrao.clone().unwrap();
    EntradaVinculada { chave: chave.into(), item, unidade: p.unidade, distribuicao: p.distribuicao, procedencia: Procedencia::Padrao }
}

/// Troca (ou acrescenta) as entradas pela chave e pelo item, tira as `fora` e grava com a semente fixa.
fn com(c: &Caso, a: &CalculoAberto, novas: Vec<EntradaVinculada>, fora: &[(&str, u32)], m: &Meio) -> CalculoAberto {
    let mut p = pedido_de(&a.doc);
    p.entradas.retain(|x| !fora.contains(&(x.chave.as_str(), x.item)));
    for e in novas {
        p.entradas.retain(|x| (x.chave.as_str(), x.item) != (e.chave.as_str(), e.item));
        p.entradas.push(e);
    }
    p.config.semente = SEMENTE;
    salvar_impl(&c.conn, &c.occ, &c.ws, p, m).unwrap()
}

fn ciente_de_tudo(c: &Caso, a: &CalculoAberto, m: &Meio) -> CalculoAberto {
    let mut p = pedido_de(&a.doc);
    let do_resultado = a.doc.resultado.iter().flat_map(|r| r.avisos.iter());
    for x in do_resultado.chain(a.avisos.iter()).filter(|x| x.nivel == Nivel::Pericial && x.origem.is_none()) {
        if !calculo::ciente(x, &p.ciencias) {
            p.ciencias.push(Ciencia { codigo: x.codigo.clone(), chave: x.chave.clone(), item: x.item, n: x.n, ciente_em: String::new() });
        }
    }
    salvar_impl(&c.conn, &c.occ, &c.ws, p, m).unwrap()
}

fn novo_trechos(c: &Caso, titulo: &str, m: &Meio) -> CalculoAberto {
    criar_impl(&c.conn, &c.occ, &c.ws, &PedidoCriar { modelo_id: trechos::ID.into(), titulo: titulo.into() }, m).unwrap()
}

fn saida<'a>(a: &'a CalculoAberto, chave: &str, item: u32) -> &'a crate::models::reconstrucao::ResultadoSaida {
    a.doc.resultado.as_ref().unwrap().cenarios[0].saidas.iter().find(|s| s.chave == chave && s.item == item).unwrap()
}

fn tem(a: &CalculoAberto, cod: &str) -> bool {
    a.doc.resultado.as_ref().is_some_and(|r| r.avisos.iter().any(|x| x.codigo == cod))
}

fn perto(a: f64, b: f64, rel: f64) -> bool {
    (a - b).abs() <= rel * b.abs()
}

thread_local! {
    static TEXTO_DO_PDF: std::cell::RefCell<String> = const { std::cell::RefCell::new(String::new()) };
}

fn gerar_e_ler(a: &CalculoAberto, m: &DescricaoModelo, i: &Identificacao, momento: DateTime<Utc>) -> Result<Saida> {
    let t = relatorio::texto_do_pdf(a, m, i, momento)?;
    TEXTO_DO_PDF.with(|x| *x.borrow_mut() = t);
    relatorio::gerar(a, m, i, momento)
}

fn texto_do_pdf() -> String {
    TEXTO_DO_PDF.with(|x| x.borrow().clone())
}

/// Ciente nos periciais; PDF de verdade em PDF/A-2b + PDF/UA-1 sem aviso; cada texto de número do resultado no texto
/// do PDF; despejo para a conferência por fora (`FECHO_DESPEJO=<pasta>`). Devolve o aberto e o texto.
fn pdf_conferido(c: &Caso, a: &CalculoAberto, m: &Meio, nome: &str) -> (CalculoAberto, String) {
    let a = ciente_de_tudo(c, a, m);
    let r = relatorio_impl(&c.conn, &c.occ, &c.ws, &a.doc.id.to_string(), m, gerar_e_ler).unwrap();
    assert!(r.avisos.is_empty(), "PDF/A ou PDF/UA recusado: {:?}", r.avisos);
    let bytes = std::fs::read(r.relativo.split('/').fold(c.ws.clone(), |p, x| p.join(x))).unwrap();
    assert!(bytes.starts_with(b"%PDF") && r.sha256 == sha256_bytes(&bytes));
    let texto = texto_do_pdf();
    let mut v = serde_json::to_value(a.doc.resultado.as_ref().unwrap()).unwrap();
    let mut todos = Vec::new();
    textos_de_numero(&mut v, "", &mut todos, &mut |_: &str, _: &str| None);
    assert!(todos.len() > 40, "{}", todos.len());
    for (caminho, t) in &todos {
        assert!(nao_sai_t(caminho, &a.doc) || aparece(&texto, t), "{caminho} = {t:?}");
    }
    assert!(texto.contains(&a.doc.resultado.as_ref().unwrap().conclusao), "conclusão");
    if let Some(p) = std::env::var_os("FECHO_DESPEJO") {
        let p = PathBuf::from(p);
        std::fs::write(p.join(format!("{nome}.json")), serde_json::to_string_pretty(a.doc.resultado.as_ref().unwrap()).unwrap()).unwrap();
        std::fs::write(p.join(format!("{nome}.txt")), &texto).unwrap();
    }
    (a, texto)
}

/// Cada saída `v_t` com a sua linha (rótulo do trecho e o central com unidade) no texto do PDF.
fn linhas_v_t(a: &CalculoAberto, texto: &str, trechos: u32) {
    let base = &a.doc.resultado.as_ref().unwrap().cenarios[0];
    let v_t: Vec<_> = base.saidas.iter().filter(|s| s.chave == "v_t").collect();
    assert_eq!(v_t.len() as u32, trechos);
    for s in v_t {
        let rotulo = format!("Velocidade no início do trecho · Trecho {}", s.item + 1);
        assert!(texto.contains(&rotulo), "{rotulo}");
        assert!(aparece(texto, &s.central.t), "{rotulo} {}", s.central.t);
    }
}

// ------------------------------------------------------------------ L1 e L3

/// L1: criar `velocidade_trechos` → acrescentar um trecho de frenagem (o que `comItemNovo` faz: η e θ no padrão no
/// item novo) → GT1 com entradas fixas (Gurgel 2015, Fig. 5) → destaque "99,37 km/h" na memória e na lista; com μ₁
/// uniforme 0,65–0,75 → central 99,37 e o intervalo contra a referência por fora (M1-referencia.py: quantis exatos e
/// Monte Carlo do Python). L3: o PDF de verdade dos dois, com os cabeçalhos dos trechos e uma linha por `v_t`.
#[test]
fn l1_l3_trechos_pelos_comandos() {
    let c = caso();
    let m = verdade();
    let a = novo_trechos(&c, "Caminhão", &m);
    let chaves: Vec<(&str, u32)> = a.doc.entradas.iter().map(|e| (e.chave.as_str(), e.item)).collect();
    assert_eq!(chaves, [("v_f", 0), ("g", 0), ("eta", 0), ("theta", 0)]);
    assert_eq!(a.doc.estado, EstadoCalculo::Incompleto);
    // acrescentar trecho (frenagem) e preencher
    let a = com(&c, &a, vec![padrao("eta", 1), padrao("theta", 1)], &[], &m);
    let gt1 = vec![
        ent("v_f", 0, Unidade::KmH, Distribuicao::Fixo { valor: 50.0 }, "Gurgel 2015, Fig. 5"),
        fixo("d", 0, Unidade::M, 20.0),
        fixo("mu", 0, Unidade::Adim, 0.7),
        fixo("d", 1, Unidade::M, 30.0),
        fixo("mu", 1, Unidade::Adim, 0.5),
    ];
    let a = com(&c, &a, gt1, &[], &m);
    assert_eq!(a.doc.estado, EstadoCalculo::Calculado, "{:?}", a.doc.problemas);
    assert!(perto(saida(&a, "v", 0).central.v, 99.367_906, 5e-7), "{}", saida(&a, "v", 0).central.v);
    assert!(perto(saida(&a, "v_t", 1).central.v, 79.461_488, 5e-7));
    assert_eq!(listar_impl(&c.conn, &c.occ).unwrap()[0].destaque.as_deref(), Some("99,37 km/h"));
    let mem: Vec<&str> = a.doc.resultado.as_ref().unwrap().cenarios[0].memoria.iter().map(|p| p.resultado.as_str()).collect();
    assert_eq!(mem, ["13,8889 m/s", "0,7", "0,5", "22,0726 m/s", "27,6022 m/s", "99,37 km/h"]);
    let (a, texto) = pdf_conferido(&c, &a, &m, "l1_gt1");
    for t in ["Trecho 1 · Frenagem", "Trecho 2 · Frenagem", "Distância · Trecho 2", "Atrito pneu–pavimento · Trecho 1"] {
        assert!(texto.contains(t), "{t}");
    }
    linhas_v_t(&a, &texto, 2);
    assert_eq!(refazer_impl(&c.conn, &c.occ, &a.doc.id.to_string(), &m).unwrap(), Comparacao::Igual);

    // μ₁ uniforme 0,65–0,75 (N 200 000, semente fixa)
    let a = com(&c, &a, vec![ent("mu", 0, Unidade::Adim, Distribuicao::Uniforme { min: 0.65, max: 0.75 }, "Gurgel 2015, Fig. 5")], &[], &m);
    assert_eq!(a.doc.estado, EstadoCalculo::Calculado, "{:?}", a.doc.problemas);
    assert_eq!(a.doc.config.n, N_PADRAO);
    let v = saida(&a, "v", 0);
    assert_eq!(v.central.t, "99,37");
    let exato = [98.144_889_627_529_76, 100.576_052_020_349_27];
    let erro_padrao = [0.000_904_468_878_474_688_4, 0.000_882_605_714_444_563_6];
    for (k, p) in [v.percentis.p2_5.v, v.percentis.p97_5.v].into_iter().enumerate() {
        let z = (p - exato[k]) / erro_padrao[k];
        assert!(z.abs() < 3.0, "P{}: {p} × {} (z {z})", [2.5, 97.5][k], exato[k]);
    }
    assert_eq!(listar_impl(&c.conn, &c.occ).unwrap()[0].destaque.as_deref(), Some(format!("99,37 km/h · {}–{}", v.percentis.p2_5.t, v.percentis.p97_5.t).as_str()));
    let (a, texto) = pdf_conferido(&c, &a, &m, "l1_gt1_incerto");
    linhas_v_t(&a, &texto, 2);
    assert!(aparece(&texto, "99,37 km/h"));
    assert_eq!(refazer_impl(&c.conn, &c.occ, &a.doc.id.to_string(), &m).unwrap(), Comparacao::Igual);
}

/// Um trecho de frenagem pelos comandos, com incerteza em todas as entradas do trecho: os números de `v` com os mesmos
/// bits do cálculo "Frenagem · trecho único" com as mesmas entradas e a mesma semente.
#[test]
fn um_trecho_pelos_comandos_igual_ao_trecho_unico() {
    let c = caso();
    let m = verdade();
    let incertas = vec![
        ent("d", 0, Unidade::M, Distribuicao::Normal { media: 27.5, desvio: 0.4, min: None, max: None }, "Trena"),
        ent("mu", 0, Unidade::Adim, Distribuicao::Uniforme { min: 0.65, max: 0.8 }, "Ensaio"),
        ent("eta", 0, Unidade::Pct, Distribuicao::Triangular { min: 85.0, moda: 95.0, max: 100.0 }, "Ensaio"),
        ent("theta", 0, Unidade::RampaPct, Distribuicao::Normal { media: -2.0, desvio: 0.5, min: Some(-4.0), max: Some(0.0) }, "Nível"),
    ];
    let t = novo_trechos(&c, "", &m);
    let t = com(&c, &t, incertas.clone(), &[], &m);
    let f = criar_impl(&c.conn, &c.occ, &c.ws, &PedidoCriar { modelo_id: frenagem::ID.into(), titulo: String::new() }, &m).unwrap();
    let f = com(&c, &f, incertas, &[], &m);
    assert_eq!((t.doc.estado, f.doc.estado), (EstadoCalculo::Calculado, EstadoCalculo::Calculado));
    let bits = |s: &crate::models::reconstrucao::ResultadoSaida| {
        let p = &s.percentis;
        [s.central.v, s.media.v, s.desvio.v, s.minimo.v, s.maximo.v, p.p2_5.v, p.p5.v, p.p25.v, p.p50.v, p.p75.v, p.p95.v, p.p97_5.v].map(f64::to_bits)
    };
    assert_eq!(bits(saida(&t, "v", 0)), bits(saida(&f, "v", 0)));
    assert_eq!(saida(&t, "v", 0).histograma, saida(&f, "v", 0).histograma);
    let l = listar_impl(&c.conn, &c.occ).unwrap();
    assert_eq!(l[0].destaque, l[1].destaque);
}

/// GT6 pelos comandos (contrato-f1 (e)): F 20 m μ 0,7; A 15 m f_a 0,45 → 72,637 527 km/h; v₂ 41,428 946 (soma das
/// energias). PDF de verdade com o despejo para a conferência por fora.
#[test]
fn gt6_frenagem_e_arrasto_pelos_comandos() {
    let c = caso();
    let m = verdade();
    let a = novo_trechos(&c, "", &m);
    let novas = vec![fixo("d", 0, Unidade::M, 20.0), fixo("mu", 0, Unidade::Adim, 0.7), fixo("d", 1, Unidade::M, 15.0), fixo("fa", 1, Unidade::Adim, 0.45), padrao("theta", 1)];
    let a = com(&c, &a, novas, &[], &m);
    assert_eq!(a.doc.estado, EstadoCalculo::Calculado, "{:?}", a.doc.problemas);
    assert!(perto(saida(&a, "v", 0).central.v, 72.637_527, 5e-7), "{}", saida(&a, "v", 0).central.v);
    assert!(perto(saida(&a, "v_t", 1).central.v, 41.428_946, 5e-7), "{}", saida(&a, "v_t", 1).central.v);
    let (a, texto) = pdf_conferido(&c, &a, &m, "gt6");
    assert!(texto.contains("Trecho 2 · Arrasto"));
    linhas_v_t(&a, &texto, 2);
}

// ------------------------------------------------------------------ L2

/// L2: o documento gravado pela F0 (`f0-gravado-frenagem.json`) num caso → `abrir` igual → `refazer` = `igual`; a
/// lista com o mesmo destaque do resultado gravado.
#[test]
fn l2_documento_da_f0_pelos_comandos() {
    let c = caso();
    let m = verdade();
    let doc = gravar(&c, fixture("f0-gravado-frenagem.json"));
    let id = doc.id.to_string();
    let a = abrir_impl(&c.conn, &c.occ, &c.ws, &id, &m).unwrap();
    assert_eq!(serde_json::to_value(&a.doc).unwrap(), serde_json::to_value(&doc).unwrap());
    assert_eq!(refazer_impl(&c.conn, &c.occ, &id, &m).unwrap(), Comparacao::Igual);
    let modelo = modelo_do(&doc).unwrap();
    let destaque = calculo::destaque(doc.resultado.as_ref().unwrap(), &modelo);
    assert!(destaque.as_deref().is_some_and(|d| d.starts_with("68,8 km/h")), "{destaque:?}");
    assert_eq!(listar_impl(&c.conn, &c.occ).unwrap()[0].destaque, destaque);
    // a lista com o estado das origens (D11) também
    let l = listar_com_estado_impl(&c.conn, &c.occ, &c.ws).unwrap();
    assert_eq!((l[0].destaque.clone(), l[0].pendentes), (destaque, listar_impl(&c.conn, &c.occ).unwrap()[0].pendentes));
}

// ------------------------------------------------------------------ L4

/// L4: f_a de Peck (pista) pela leitura de biblioteca; a mesma entrada em dois trechos de arrasto dá
/// `coeficiente_comum` e, como no GT8, os percentis iguais aos de um trecho só com a soma das distâncias (mesmo
/// sorteio do item 0), mais largos que com duas fontes diferentes.
#[test]
fn l4_biblioteca_na_conta_com_coeficiente_comum() {
    let c = caso();
    let m = verdade();
    let fa = ler_origem_impl(&c.conn, &c.occ, &c.ws, &PedidoLeitura::Biblioteca(LeituraBiblioteca { id: PECK_PISTA.into() }), &m).unwrap();
    let Procedencia::Biblioteca(ProcBiblioteca { entrada, versao }) = &fa.procedencia else { panic!() };
    assert_eq!((entrada, versao.as_str()), (biblioteca::achar(PECK_PISTA).unwrap(), biblioteca::biblioteca().versao.as_str()));
    // arrasto: sem η, com f_a
    let arrasto = |c: &Caso, ds: &[f64], fa: &dyn Fn(u32) -> EntradaVinculada| {
        let a = novo_trechos(c, "", &m);
        let mut novas = vec![];
        for (k, d) in ds.iter().enumerate() {
            let k = k as u32;
            novas.extend([fixo("d", k, Unidade::M, *d), fa(k), padrao("theta", k)]);
        }
        let a = com(c, &a, novas, &[("eta", 0)], &m);
        assert_eq!(a.doc.estado, EstadoCalculo::Calculado, "{:?}", a.doc.problemas);
        a
    };
    let comum = arrasto(&c, &[12.0, 8.0], &|k| lida("fa", k, fa.clone()));
    let unico = arrasto(&c, &[20.0], &|k| lida("fa", k, fa.clone()));
    let separado = arrasto(&c, &[12.0, 8.0], &|k| ent("fa", k, Unidade::Adim, fa.distribuicao.clone(), ["Peck A", "Peck B"][k as usize]));
    let comuns: Vec<_> = comum.doc.resultado.as_ref().unwrap().avisos.iter().filter(|x| x.codigo == codigo::COEFICIENTE_COMUM).map(|x| (x.chave.clone(), x.item)).collect();
    assert_eq!(comuns, [(Some("fa".to_string()), Some(1))]);
    assert!(!tem(&separado, codigo::COEFICIENTE_COMUM));
    let pontas = |a: &CalculoAberto| [saida(a, "v", 0).percentis.p2_5.v, saida(a, "v", 0).percentis.p97_5.v];
    let (pc, pu, ps) = (pontas(&comum), pontas(&unico), pontas(&separado));
    for k in 0..2 {
        assert!(perto(pc[k], pu[k], 1e-12), "{} × {}", pc[k], pu[k]);
    }
    assert!((pc[1] - pc[0]) > 1.2 * (ps[1] - ps[0]), "{pc:?} × {ps:?}");
}

// ------------------------------------------------------------------ ponta a ponta

/// Vestígio de frenagem de 4 marcas: 3 segmentos de 100 px a 10 px/m (traçado de 30 m).
fn vestigio(croqui: Uuid, medida: MedidaCroqui) -> PedidoLeitura {
    PedidoLeitura::Croqui(LeituraCroqui {
        croqui_id: croqui,
        objeto_id: "f1".into(),
        objeto_rotulo: "F1".into(),
        objeto_tipo: TipoObjetoCroqui::Vestigio,
        pontos: vec![PontoPx { x: 0.0, y: 0.0 }, PontoPx { x: 60.0, y: 80.0 }, PontoPx { x: 140.0, y: 140.0 }, PontoPx { x: 240.0, y: 140.0 }],
        px_por_m: 10.0,
        marcas: Some(4),
        medida,
    })
}

/// Ponta a ponta do integrador: trecho 1 de frenagem com `d` lido do croqui (descontado o entre-eixos padrão: 27,4 m)
/// e μ informado; trecho 2 de arrasto com a moto deitada da biblioteca (Peck, pista) e `d` informado → resultado com a
/// velocidade por trecho → PDF de verdade (uma linha por trecho) → Refazer = Igual.
#[test]
fn ponta_a_ponta_croqui_e_moto_deitada() {
    let c = caso();
    let m = verdade();
    let cr = croqui(&c, uuid(CROQUI), c.occ, "{\"croqui\": \"local\"}");
    let ler = |p: &PedidoLeitura| ler_origem_impl(&c.conn, &c.occ, &c.ws, p, &m).unwrap();
    let d0 = ler(&vestigio(cr.id, MedidaCroqui::Descontado { entre_eixos_m: ENTRE_EIXOS_PADRAO_M, padrao: true }));
    assert_eq!(d0.distribuicao, Distribuicao::Fixo { valor: 30.0 - ENTRE_EIXOS_PADRAO_M });
    let fa = ler(&PedidoLeitura::Biblioteca(LeituraBiblioteca { id: PECK_PISTA.into() }));
    let a = novo_trechos(&c, "Automóvel e motocicleta", &m);
    let mut d0 = lida("d", 0, d0);
    d0.distribuicao = Distribuicao::Normal { media: 30.0 - ENTRE_EIXOS_PADRAO_M, desvio: 0.3, min: None, max: None };
    let novas = vec![
        d0,
        ent("mu", 0, Unidade::Adim, Distribuicao::Uniforme { min: 0.7, max: 0.8 }, "Ensaio de frenagem no local"),
        ent("d", 1, Unidade::M, Distribuicao::Normal { media: 15.0, desvio: 0.2, min: None, max: None }, "Trena"),
        lida("fa", 1, fa),
        padrao("theta", 1),
    ];
    let a = com(&c, &a, novas, &[], &m);
    assert_eq!(a.doc.estado, EstadoCalculo::Calculado, "{:?}", a.doc.problemas);
    assert_eq!(situacoes(&a), [("d", SituacaoOrigem::Atual)]);
    assert!(tem(&a, codigo::ENTRE_EIXOS_PADRAO));
    // central pela conta fechada (centrais das entradas): v₂ = √(2g·15·0,45), v₁ = √(v₂² + 2g·27,4·0,75)
    let v2 = (2.0 * G * 15.0 * 0.45_f64).sqrt();
    let v1 = (v2 * v2 + 2.0 * G * 27.4 * 0.75).sqrt();
    assert!(perto(saida(&a, "v", 0).central.v, 3.6 * v1, 1e-12), "{} × {}", saida(&a, "v", 0).central.v, 3.6 * v1);
    assert!(perto(saida(&a, "v_t", 1).central.v, 3.6 * v2, 1e-12));
    assert_eq!(saida(&a, "v_t", 0).central.v.to_bits(), saida(&a, "v", 0).central.v.to_bits());
    let (a, texto) = pdf_conferido(&c, &a, &m, "ponta_a_ponta");
    for t in ["Trecho 1 · Frenagem", "Trecho 2 · Arrasto", "Fator de arrasto · Trecho 2", "Distância · Trecho 1", "Motocicleta deitada · asfalto de pista · esportiva com protetor"] {
        assert!(texto.contains(t), "{t}");
    }
    linhas_v_t(&a, &texto, 2);
    assert!(texto.contains("origem conferida na emissão"));
    assert_eq!(refazer_impl(&c.conn, &c.occ, &a.doc.id.to_string(), &m).unwrap(), Comparacao::Igual);
}
