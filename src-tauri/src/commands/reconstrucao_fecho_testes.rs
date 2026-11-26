// Ligações do fecho da F0 (contrato, (k)): os comandos com a calculadora, a biblioteca e o gerador de PDF de
// verdade, num caso temporário. Filho de `reconstrucao_commands::testes` (usa os ajudantes de lá).

use super::*;
use crate::models::reconstrucao::{LeituraCroqui, MedidaCroqui, PontoPx, ProcCroqui, RefEntrada, TipoObjetoCroqui, ENTRE_EIXOS_PADRAO_M};
use crate::reconstrucao::relatorio::testes::{aparece, nao_sai, textos_de_numero};

const G: f64 = 9.81;

fn verdade() -> Meio<'static> {
    meio_com(biblioteca::biblioteca(), calculo::calcular)
}

fn informado(chave: &str, unidade: Unidade, distribuicao: Distribuicao, fonte: &str) -> EntradaVinculada {
    EntradaVinculada { chave: chave.into(), item: 0, unidade, distribuicao, procedencia: Procedencia::Informado(ProcInformado { fonte: fonte.into() }) }
}

fn lida(chave: &str, l: EntradaLida) -> EntradaVinculada {
    EntradaVinculada { chave: chave.into(), item: 0, unidade: l.unidade, distribuicao: l.distribuicao, procedencia: l.procedencia }
}

/// Troca (ou acrescenta) as entradas e grava.
fn com_entradas(c: &Caso, a: &CalculoAberto, novas: Vec<EntradaVinculada>, m: &Meio) -> CalculoAberto {
    let mut p = pedido_de(&a.doc);
    for e in novas {
        p.entradas.retain(|x| x.chave != e.chave);
        p.entradas.push(e);
    }
    salvar_impl(&c.conn, &c.occ, &c.ws, p, m).unwrap()
}

/// Ciente em todo aviso pericial pendente (do resultado e de estado), como a tela faz um a um.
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

fn novo(c: &Caso, titulo: &str, m: &Meio) -> CalculoAberto {
    criar_impl(&c.conn, &c.occ, &c.ws, &PedidoCriar { modelo_id: frenagem::ID.into(), titulo: titulo.into() }, m).unwrap()
}

fn v_de(a: &CalculoAberto) -> &crate::models::reconstrucao::ResultadoSaida {
    a.doc.resultado.as_ref().unwrap().cenarios[0].saidas.iter().find(|s| s.chave == "v").unwrap()
}

fn tem(a: &CalculoAberto, cod: &str) -> bool {
    a.doc.resultado.as_ref().is_some_and(|r| r.avisos.iter().any(|x| x.codigo == cod))
}

fn coluna(c: &Caso, id: &Uuid, col: &str) -> String {
    c.conn.query_row(&format!("SELECT {col} FROM reconstrucao_calculos WHERE id = ?1"), [id.to_string()], |r| r.get(0)).unwrap()
}

fn grava_coluna(c: &Caso, id: &Uuid, col: &str, v: &str) {
    c.conn.execute(&format!("UPDATE reconstrucao_calculos SET {col} = ?1 WHERE id = ?2"), [v, &id.to_string()]).unwrap();
}

/// Vestígio de frenagem de 4 marcas: 3 segmentos de 100 px a 10 px/m (traçado de 30 m, sem conta redonda no meio).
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

thread_local! {
    static TEXTO_DO_PDF: std::cell::RefCell<String> = const { std::cell::RefCell::new(String::new()) };
}

/// O gerador de verdade, guardando o texto corrido do mesmo documento.
fn gerar_e_ler(a: &CalculoAberto, m: &DescricaoModelo, i: &Identificacao, momento: DateTime<Utc>) -> Result<Saida> {
    let t = relatorio::texto_do_pdf(a, m, i, momento)?;
    TEXTO_DO_PDF.with(|x| *x.borrow_mut() = t);
    relatorio::gerar(a, m, i, momento)
}

fn texto_do_pdf() -> String {
    TEXTO_DO_PDF.with(|x| x.borrow().clone())
}

/// Cada texto de número do resultado aparece no texto do PDF (a incerteza de entrada fixa sai "—").
fn numeros_no_pdf(doc: &CalculoDoc, texto: &str) {
    let mut v = serde_json::to_value(doc.resultado.as_ref().unwrap()).unwrap();
    let mut todos = Vec::new();
    textos_de_numero(&mut v, "", &mut todos, &mut |_: &str, _: &str| None);
    assert!(todos.len() > 40, "{}", todos.len());
    for (caminho, t) in &todos {
        assert!(nao_sai(caminho, doc) || aparece(texto, t), "{caminho} = {t:?}");
    }
}

/// Despeja o resultado e o texto do PDF para a conferência por fora (`FECHO_DESPEJO=<pasta>`).
fn despejar(nome: &str, doc: &CalculoDoc, texto: &str) {
    if let Some(p) = std::env::var_os("FECHO_DESPEJO") {
        let p = PathBuf::from(p);
        std::fs::write(p.join(format!("{nome}.json")), serde_json::to_string_pretty(doc.resultado.as_ref().unwrap()).unwrap()).unwrap();
        std::fs::write(p.join(format!("{nome}.txt")), texto).unwrap();
    }
}

// ------------------------------------------------------------------ L1

/// L1: criar → salvar com d = 63 m e μ = 0,8 fixos → "113,2 km/h"; com μ uniforme 0,7–0,8 → central 109,6 e os
/// percentis analíticos 106,083 e 113,028 km/h (v = 3,6·√(2·g·63·μ) com μ nos quantis 0,7025 e 0,7975).
#[test]
fn l1_comandos_com_a_calculadora_de_verdade() {
    let c = caso();
    let m = verdade();
    let a = novo(&c, "", &m);
    assert_eq!(a.doc.estado, EstadoCalculo::Incompleto);
    let a = com_entradas(&c, &a, vec![informado("d", Unidade::M, Distribuicao::Fixo { valor: 63.0 }, "Trena"), informado("mu", Unidade::Adim, Distribuicao::Fixo { valor: 0.8 }, "Ensaio")], &m);
    assert_eq!(a.doc.estado, EstadoCalculo::Calculado, "{:?}", a.doc.problemas);
    assert_eq!(listar_impl(&c.conn, &c.occ).unwrap()[0].destaque.as_deref(), Some("113,2 km/h"));
    assert_eq!(a.doc.resultado.as_ref().unwrap().cenarios[0].memoria.last().unwrap().resultado, "113,2 km/h");
    let a = pdf_conferido(&c, &a, &m, "g1");
    let a = com_entradas(&c, &a, vec![informado("mu", Unidade::Adim, Distribuicao::Uniforme { min: 0.7, max: 0.8 }, "Ensaio")], &m);
    let v = v_de(&a);
    let analitico = |mu: f64| 3.6 * (2.0 * G * 63.0 * mu).sqrt();
    assert_eq!(v.central.t, "109,6");
    assert!((analitico(0.7025) - 106.083).abs() < 5e-4 && (analitico(0.7975) - 113.028).abs() < 5e-4);
    assert!((v.percentis.p2_5.v - analitico(0.7025)).abs() < 0.02, "{}", v.percentis.p2_5.v);
    assert!((v.percentis.p97_5.v - analitico(0.7975)).abs() < 0.02, "{}", v.percentis.p97_5.v);
    assert_eq!(listar_impl(&c.conn, &c.occ).unwrap()[0].destaque.as_deref(), Some(format!("109,6 km/h · {}–{}", v.percentis.p2_5.t, v.percentis.p97_5.t).as_str()));
    pdf_conferido(&c, &a, &m, "uniforme");
}

/// Ciente nos periciais, relatório de verdade, números do resultado no texto do PDF e despejo para a conferência.
fn pdf_conferido(c: &Caso, a: &CalculoAberto, m: &Meio, nome: &str) -> CalculoAberto {
    let a = ciente_de_tudo(c, a, m);
    let r = relatorio_impl(&c.conn, &c.occ, &c.ws, &a.doc.id.to_string(), m, gerar_e_ler).unwrap();
    assert!(r.avisos.is_empty(), "{:?}", r.avisos);
    let texto = texto_do_pdf();
    numeros_no_pdf(&a.doc, &texto);
    despejar(nome, &a.doc, &texto);
    a
}

// ------------------------------------------------------------------ L2

/// L2: G6 com incerteza pelos comandos. B = trecho 2 (μ₂ uniforme 0,45–0,55; 25 m); A = trecho 1 (μ₁ 0,70–0,80;
/// 27,5 m) com `v_f` lido de B. Central = √(2g(μ₁d₁ + μ₂d₂)) (Gurgel 2015, Eq. (16)); A acusa `grandeza_repetida`;
/// com a semente de B, `semente_repetida`. A amostra a amostra e a correlação dos μ estão em
/// `n2_testes::g6_pelo_motor_com_incerteza`, que monta o mesmo problema por `calculo::preparar`.
#[test]
fn l2_g6_encadeado_pelos_comandos() {
    let c = caso();
    let m = verdade();
    let b = novo(&c, "Trecho 2", &m);
    let b = com_entradas(&c, &b, vec![informado("d", Unidade::M, Distribuicao::Fixo { valor: 25.0 }, "Trena"), informado("mu", Unidade::Adim, Distribuicao::Uniforme { min: 0.45, max: 0.55 }, "Ensaio")], &m);
    // sem o Ciente do d fixo, B não se lê como origem
    let pede = PedidoLeitura::Calculo(LeituraCalculo { id: b.doc.id, saida: "v".into(), item: 0, leitor: None, para: None });
    assert_eq!(erro_de(ler_origem_impl(&c.conn, &c.occ, &c.ws, &pede, &m)), "validation error: ciencia: sem_incerteza");
    let b = ciente_de_tudo(&c, &b, &m);
    let v_f = ler_origem_impl(&c.conn, &c.occ, &c.ws, &pede, &m).unwrap();
    let a = novo(&c, "Trecho 1", &m);
    let a = com_entradas(
        &c,
        &a,
        vec![informado("d", Unidade::M, Distribuicao::Fixo { valor: 27.5 }, "Trena"), informado("mu", Unidade::Adim, Distribuicao::Uniforme { min: 0.70, max: 0.80 }, "Ensaio"), lida("v_f", v_f)],
        &m,
    );
    assert_eq!(a.doc.estado, EstadoCalculo::Calculado, "{:?}", a.doc.problemas);
    let fechada = (2.0 * G * (0.75 * 27.5 + 0.5 * 25.0)).sqrt();
    assert!((fechada - 25.493_381_494).abs() < 1e-8);
    let central = v_de(&a).central.v / 3.6;
    assert!((central - fechada).abs() <= 1e-12 * fechada, "{central} × {fechada}");
    assert!(tem(&a, codigo::GRANDEZA_REPETIDA));
    assert!(a.doc.resultado.as_ref().unwrap().avisos.iter().any(|x| x.codigo == codigo::GRANDEZA_REPETIDA && x.chave.as_deref() == Some("mu")));
    assert_eq!(situacoes(&a), [("v_f", SituacaoOrigem::Atual)]);
    // a mesma semente nos dois: recusado
    let mut p = pedido_de(&a.doc);
    p.config.semente = b.doc.config.semente;
    let a2 = salvar_impl(&c.conn, &c.occ, &c.ws, p, &m).unwrap();
    assert_eq!(a2.doc.estado, EstadoCalculo::Invalido);
    assert!(a2.doc.problemas.iter().any(|x| x.codigo == codigo::SEMENTE_REPETIDA), "{:?}", a2.doc.problemas);
}

// ------------------------------------------------------------------ L3

/// L3: Refazer de verdade.
#[test]
fn l3_refazer_de_verdade() {
    let c = caso();
    let m = verdade();
    let a = novo(&c, "", &m);
    let a = com_entradas(&c, &a, vec![informado("d", Unidade::M, Distribuicao::Normal { media: 40.0, desvio: 0.5, min: None, max: None }, "Trena"), informado("mu", Unidade::Adim, Distribuicao::Uniforme { min: 0.7, max: 0.8 }, "Ensaio")], &m);
    let id = a.doc.id;
    let refazer = || refazer_impl(&c.conn, &c.occ, &id.to_string(), &m).unwrap();
    assert_eq!(refazer(), Comparacao::Igual);
    // renomear não recalcula: o resultado gravado fica byte a byte
    let antes = coluna(&c, &id, "resultado_json");
    let mut p = pedido_de(&abrir_impl(&c.conn, &c.occ, &c.ws, &id.to_string(), &m).unwrap().doc);
    p.titulo = "Outro título".into();
    salvar_impl(&c.conn, &c.occ, &c.ws, p, &m).unwrap();
    assert_eq!(coluna(&c, &id, "resultado_json"), antes);
    // só textos mudados: igual
    let mut r: Value = serde_json::from_str(&antes).unwrap();
    r["cenarios"][0]["saidas"][0]["media"]["t"] = "999".into();
    r["avisos"][0]["mensagem"] = "outra".into();
    grava_coluna(&c, &id, "resultado_json", &r.to_string());
    assert_eq!(refazer(), Comparacao::Igual);
    // um número mudado: diferente, no campo mudado
    let gravado = r["cenarios"][0]["saidas"][0]["media"]["v"].as_f64().unwrap();
    r["cenarios"][0]["saidas"][0]["media"]["v"] = (gravado + 1.0).into();
    grava_coluna(&c, &id, "resultado_json", &r.to_string());
    let Comparacao::Diferente { diferencas } = refazer() else { panic!() };
    assert_eq!(diferencas.len(), 1);
    assert_eq!(diferencas[0].campo, "cenarios[0].saidas[0].media.v");
    assert_eq!((diferencas[0].gravado.clone(), diferencas[0].refeito.clone()), (formato::curto(gravado + 1.0), formato::curto(gravado)));
    // motor de outra versão: não comparável
    grava_coluna(&c, &id, "resultado_json", &antes);
    let mut ver: Value = serde_json::from_str(&coluna(&c, &id, "versoes_json")).unwrap();
    ver["motor"] = (VERSAO_MOTOR + 1).into();
    grava_coluna(&c, &id, "versoes_json", &ver.to_string());
    assert_eq!(refazer(), Comparacao::NaoComparavel { motivo: "motor".into() });
}

// ------------------------------------------------------------------ L4 e a ponta a ponta

/// L4 e a ponta a ponta do integrador: criar → d do croqui (marca de 4 rodas nas duas medidas) → μ informado com
/// fonte → resultado → PDF de verdade (PDF/A-2b + PDF/UA-1 sem aviso; números do resultado no texto; SHA-256) →
/// Refazer = Igual; croqui alterado → recusa sem Ciente e, com ele, imprime o estado.
#[test]
fn l4_croqui_resultado_pdf_e_refazer() {
    let c = caso();
    let m = verdade();
    let cr = croqui(&c, uuid(CROQUI), c.occ, "{\"croqui\": \"local\"}");
    let ler = |p: &PedidoLeitura| ler_origem_impl(&c.conn, &c.occ, &c.ws, p, &m);
    // traçado: 10 + 10 + 10 = 30 m
    let tracado = ler(&vestigio(cr.id, MedidaCroqui::Tracado)).unwrap();
    assert_eq!(tracado.distribuicao, Distribuicao::Fixo { valor: 30.0 });
    let desc = ler(&vestigio(cr.id, MedidaCroqui::Descontado { entre_eixos_m: ENTRE_EIXOS_PADRAO_M, padrao: true })).unwrap();
    let Procedencia::Croqui(ProcCroqui { tracado_m, carimbo: k, .. }) = &desc.procedencia else { panic!() };
    assert_eq!((*tracado_m, k.clone()), (30.0, carimbo(&c, &cr)));
    let l = 30.0 - ENTRE_EIXOS_PADRAO_M;
    assert_eq!(desc.distribuicao, Distribuicao::Fixo { valor: l });
    // entre-eixos maior que o traçado: recusado
    assert!(erro_de(ler(&vestigio(cr.id, MedidaCroqui::Descontado { entre_eixos_m: 31.0, padrao: false }))).starts_with("validation error: origem_invalida"));

    let a = novo(&c, "Frenagem do automóvel", &m);
    // pelo traçado: a marca sem desconto pede Ciente
    let a = com_entradas(&c, &a, vec![lida("d", tracado), informado("mu", Unidade::Adim, Distribuicao::Uniforme { min: 0.7, max: 0.8 }, "Ensaio de frenagem no local")], &m);
    assert_eq!(a.doc.estado, EstadoCalculo::Calculado, "{:?}", a.doc.problemas);
    assert!(tem(&a, codigo::MARCA_SEM_DESCONTO));
    // descontado do entre-eixos padrão, com incerteza do perito em torno do valor lido
    let mut d = lida("d", desc);
    d.distribuicao = Distribuicao::Normal { media: l, desvio: 0.3, min: None, max: None };
    let a = com_entradas(&c, &a, vec![d], &m);
    assert_eq!(a.doc.estado, EstadoCalculo::Calculado, "{:?}", a.doc.problemas);
    assert!(!tem(&a, codigo::MARCA_SEM_DESCONTO) && tem(&a, codigo::ENTRE_EIXOS_PADRAO));
    assert_eq!(situacoes(&a), [("d", SituacaoOrigem::Atual)]);
    assert_eq!(pendencias(&a), Vec::<String>::new());

    let id = a.doc.id.to_string();
    let r = relatorio_impl(&c.conn, &c.occ, &c.ws, &id, &m, gerar_e_ler).unwrap();
    assert!(r.avisos.is_empty(), "PDF/A ou PDF/UA recusado: {:?}", r.avisos);
    assert!(r.relativo.starts_with("Exportações/Reconstrução/Frenagem do automóvel - "), "{}", r.relativo);
    let bytes = std::fs::read(r.relativo.split('/').fold(c.ws.clone(), |p, x| p.join(x))).unwrap();
    assert!(bytes.starts_with(b"%PDF") && r.paginas >= 2);
    assert_eq!(r.sha256, sha256_bytes(&bytes));
    let texto = texto_do_pdf();
    numeros_no_pdf(&a.doc, &texto);
    assert!(texto.contains(&a.doc.resultado.as_ref().unwrap().conclusao), "conclusão");
    assert!(texto.contains("traçado 30,00 m − entre-eixos 2,60 m (padrão) = 27,40 m"), "{texto}");
    assert!(texto.contains("origem conferida na emissão"));
    despejar("l4", &a.doc, &texto);
    assert_eq!(refazer_impl(&c.conn, &c.occ, &id, &m).unwrap(), Comparacao::Igual);

    // o croqui muda depois da leitura: o relatório recusa sem Ciente
    std::fs::write(c.ws.join(&cr.relative_path), "{\"croqui\": \"outro\"}").unwrap();
    let a = abrir_impl(&c.conn, &c.occ, &c.ws, &id, &m).unwrap();
    assert_eq!(situacoes(&a), [("d", SituacaoOrigem::Desatualizada)]);
    assert_eq!(erro_de(relatorio_impl(&c.conn, &c.occ, &c.ws, &id, &m, gerar_e_ler)), "validation error: ciencia: origem_desatualizada");
    let a = ciente_de_tudo(&c, &a, &m);
    let r = relatorio_impl(&c.conn, &c.occ, &c.ws, &a.doc.id.to_string(), &m, gerar_e_ler).unwrap();
    assert!(r.avisos.is_empty(), "{:?}", r.avisos);
    let texto = texto_do_pdf();
    assert!(texto.contains("Origem alterada depois da leitura"), "{texto}");
    assert!(texto.contains(avisos::texto_pdf(codigo::ORIGEM_DESATUALIZADA)), "{texto}");
}

// ------------------------------------------------------------------ L5

/// L5: μ da biblioteca de verdade vira cópia no documento; outra biblioteca no programa não muda o resultado
/// gravado nem o Refazer.
#[test]
fn l5_biblioteca_de_verdade_na_conta() {
    let c = caso();
    let m = verdade();
    let id_bib = "atrito_asfalto_seco_automovel_silva_fernandes_2026";
    let mu = ler_origem_impl(&c.conn, &c.occ, &c.ws, &PedidoLeitura::Biblioteca(LeituraBiblioteca { id: id_bib.into() }), &m).unwrap();
    assert_eq!(mu.distribuicao, Distribuicao::Uniforme { min: 0.80, max: 0.90 });
    let a = novo(&c, "", &m);
    let a = com_entradas(&c, &a, vec![informado("d", Unidade::M, Distribuicao::Normal { media: 40.0, desvio: 0.5, min: None, max: None }, "Trena"), lida("mu", mu)], &m);
    assert_eq!(a.doc.estado, EstadoCalculo::Calculado, "{:?}", a.doc.problemas);
    let Procedencia::Biblioteca(p) = &a.doc.entradas.iter().find(|e| e.chave == "mu").unwrap().procedencia else { panic!() };
    assert_eq!((p.versao.as_str(), p.entrada.id.as_str()), (biblioteca::biblioteca().versao.as_str(), id_bib));
    assert_eq!(&p.entrada, biblioteca::achar(id_bib).unwrap());
    let antes = coluna(&c, &a.doc.id, "resultado_json");
    // outra biblioteca no programa: a entrada some e o número muda
    let mut outra = biblioteca::biblioteca().clone();
    outra.versao = "2099.01".into();
    outra.entradas.retain(|e| e.id != id_bib);
    let m2 = meio_com(&outra, calculo::calcular);
    let id = a.doc.id.to_string();
    assert_eq!(refazer_impl(&c.conn, &c.occ, &id, &m2).unwrap(), Comparacao::Igual);
    let reaberto = abrir_impl(&c.conn, &c.occ, &c.ws, &id, &m2).unwrap();
    assert_eq!(coluna(&c, &a.doc.id, "resultado_json"), antes);
    assert_eq!(reaberto.doc.resultado, a.doc.resultado);
}

// ------------------------------------------------------------------ L6

/// L6: `fora_da_biblioteca` com a biblioteca de verdade (atrito de 0,40 a 1,20): μ informado 0,3 dá o aviso de
/// estado, e não no resultado nem no PDF; 0,85, não.
#[test]
fn l6_fora_da_biblioteca_com_a_biblioteca_de_verdade() {
    let c = caso();
    let m = verdade();
    let com_mu = |mu: f64| {
        let a = novo(&c, "", &m);
        com_entradas(&c, &a, vec![informado("d", Unidade::M, Distribuicao::Fixo { valor: 40.0 }, "Trena"), informado("mu", Unidade::Adim, Distribuicao::Fixo { valor: mu }, "Ensaio")], &m)
    };
    let a = com_mu(0.3);
    assert_eq!(a.doc.estado, EstadoCalculo::Calculado);
    assert_eq!(codigos(&a.avisos), [(codigo::FORA_DA_BIBLIOTECA, Some("mu"))]);
    assert!(!tem(&a, codigo::FORA_DA_BIBLIOTECA));
    let modelo = modelo_do(&a.doc).unwrap();
    let ident = Identificacao { perito: a.doc.autor.clone(), caso: identidade(&c.conn, &c.occ, &m).1, sicro_versao: "teste".into(), sicro_commit: String::new() };
    let dados = relatorio::dados(&a, &modelo, &ident, agora()).unwrap().to_string();
    assert!(!dados.contains(avisos::mensagem(codigo::FORA_DA_BIBLIOTECA)) && !dados.contains(codigo::FORA_DA_BIBLIOTECA));
    let a = com_mu(0.85);
    assert!(a.avisos.is_empty(), "{:?}", a.avisos);
}

// ------------------------------------------------------------------ pendências do fecho

/// Um cálculo de frenagem com `d` lido do vestígio (pelo traçado, 30 m) e μ em faixa; Ciente nos periciais.
fn do_croqui(c: &Caso, cr: &Croqui, titulo: &str, m: &Meio) -> CalculoAberto {
    let d = ler_origem_impl(&c.conn, &c.occ, &c.ws, &vestigio(cr.id, MedidaCroqui::Tracado), m).unwrap();
    let a = novo(c, titulo, m);
    let a = com_entradas(c, &a, vec![lida("d", d), informado("mu", Unidade::Adim, Distribuicao::Uniforme { min: 0.7, max: 0.8 }, "Ensaio")], m);
    assert_eq!(a.doc.estado, EstadoCalculo::Calculado, "{:?}", a.doc.problemas);
    ciente_de_tudo(c, &a, m)
}

/// Um cálculo com `v_f` lido da saída `v` de `origem`; Ciente nos periciais.
fn lendo_de(c: &Caso, origem: &CalculoAberto, titulo: &str, m: &Meio) -> CalculoAberto {
    let pede = PedidoLeitura::Calculo(LeituraCalculo { id: origem.doc.id, saida: "v".into(), item: 0, leitor: None, para: None });
    let v_f = ler_origem_impl(&c.conn, &c.occ, &c.ws, &pede, m).unwrap();
    let a = novo(c, titulo, m);
    let a = com_entradas(c, &a, vec![informado("d", Unidade::M, Distribuicao::Normal { media: 20.0, desvio: 0.2, min: None, max: None }, "Trena"), informado("mu", Unidade::Adim, Distribuicao::Uniforme { min: 0.6, max: 0.7 }, "Ensaio"), lida("v_f", v_f)], m);
    assert_eq!(a.doc.estado, EstadoCalculo::Calculado, "{:?}", a.doc.problemas);
    ciente_de_tudo(c, &a, m)
}

fn reaberto(c: &Caso, a: &CalculoAberto, m: &Meio) -> CalculoAberto {
    abrir_impl(&c.conn, &c.occ, &c.ws, &a.doc.id.to_string(), m).unwrap()
}

/// Pendência 3: o estado das origens é o da árvore inteira. Croqui → B → A: o croqui muda, B e A acusam origem
/// alterada; o relatório de A recusa sem Ciente; B não se lê nem se oferece como origem; "Ler de novo" em A só
/// resolve com B em dia. Três níveis (croqui → C → B → A) e a origem apagada no meio.
#[test]
fn pendencia_3_estado_das_origens_pela_arvore_inteira() {
    use SituacaoOrigem::{Atual, Ausente, Desatualizada};
    let c = caso();
    let m = verdade();
    let cr = croqui(&c, uuid(CROQUI), c.occ, "{\"croqui\": 1}");
    let b = do_croqui(&c, &cr, "B", &m);
    let a = lendo_de(&c, &b, "A", &m);
    assert_eq!(situacoes(&reaberto(&c, &a, &m)), [("v_f", Atual)]);
    assert!(relatorio_impl(&c.conn, &c.occ, &c.ws, &a.doc.id.to_string(), &m, gerar_falso).is_ok());

    std::fs::write(c.ws.join(&cr.relative_path), "{\"croqui\": 2}").unwrap();
    assert_eq!(situacoes(&reaberto(&c, &b, &m)), [("d", Desatualizada)]);
    let a1 = reaberto(&c, &a, &m);
    assert_eq!(situacoes(&a1), [("v_f", Desatualizada)]);
    assert_eq!(codigos(&a1.avisos), [(codigo::ORIGEM_DESATUALIZADA, Some("v_f"))]);
    assert_eq!(erro_de(relatorio_impl(&c.conn, &c.occ, &c.ws, &a.doc.id.to_string(), &m, gerar_falso)), "validation error: ciencia: origem_desatualizada");
    // B não serve de origem enquanto a origem dele estiver alterada sem Ciente
    let pede = PedidoLeitura::Calculo(LeituraCalculo { id: b.doc.id, saida: "v".into(), item: 0, leitor: None, para: None });
    assert_eq!(erro_de(ler_origem_impl(&c.conn, &c.occ, &c.ws, &pede, &m)), "validation error: ciencia: origem_desatualizada");
    let outro = novo(&c, "outro", &m);
    assert!(medidas_impl(&c.conn, &c.occ, &c.ws, &outro.doc.id.to_string()).unwrap().calculos.iter().all(|s| s.calculo_id != b.doc.id));
    // com o Ciente em A, o relatório de A sai e imprime o estado
    let a2 = ciente_de_tudo(&c, &a1, &m);
    assert!(relatorio_impl(&c.conn, &c.occ, &c.ws, &a2.doc.id.to_string(), &m, gerar_falso).is_ok());
    // B lê o croqui de novo: B em dia; A continua alterada (a revisão de B mudou) até ler B de novo
    let d = ler_origem_impl(&c.conn, &c.occ, &c.ws, &vestigio(cr.id, MedidaCroqui::Tracado), &m).unwrap();
    let b2 = com_entradas(&c, &reaberto(&c, &b, &m), vec![lida("d", d)], &m);
    assert_eq!(situacoes(&b2), [("d", Atual)]);
    assert_eq!(situacoes(&reaberto(&c, &a, &m)), [("v_f", Desatualizada)]);
    let v_f = ler_origem_impl(&c.conn, &c.occ, &c.ws, &pede, &m).unwrap();
    let a3 = com_entradas(&c, &reaberto(&c, &a, &m), vec![lida("v_f", v_f)], &m);
    assert_eq!(situacoes(&a3), [("v_f", Atual)]);

    // três níveis: croqui → C → B' → A'; o croqui muda e os três acusam
    let cr2 = croqui(&c, Uuid::new_v4(), c.occ, "{\"croqui\": \"x\"}");
    let cc = do_croqui(&c, &cr2, "C", &m);
    let bb = lendo_de(&c, &cc, "B'", &m);
    let aa = lendo_de(&c, &bb, "A'", &m);
    assert_eq!(situacoes(&reaberto(&c, &aa, &m)), [("v_f", Atual)]);
    std::fs::write(c.ws.join(&cr2.relative_path), "{\"croqui\": \"y\"}").unwrap();
    assert_eq!(situacoes(&reaberto(&c, &cc, &m)), [("d", Desatualizada)]);
    assert_eq!(situacoes(&reaberto(&c, &bb, &m)), [("v_f", Desatualizada)]);
    assert_eq!(situacoes(&reaberto(&c, &aa, &m)), [("v_f", Desatualizada)]);
    // a origem apagada no meio: C some, B' e A' ficam com a origem ausente
    excluir_impl(&c.conn, &c.occ, &cc.doc.id.to_string()).unwrap();
    assert_eq!(situacoes(&reaberto(&c, &bb, &m)), [("v_f", Ausente)]);
    let aa1 = reaberto(&c, &aa, &m);
    assert_eq!(situacoes(&aa1), [("v_f", Ausente)]);
    assert_eq!(codigos(&aa1.avisos), [(codigo::ORIGEM_AUSENTE, Some("v_f"))]);
    assert_eq!(erro_de(relatorio_impl(&c.conn, &c.occ, &c.ws, &aa.doc.id.to_string(), &m, gerar_falso)), "validation error: ciencia: origem_ausente");
}

/// Pendência 5: a gravidade tem uma entrada só na biblioteca (envoltória de um ponto): g informado 9,81 ou a
/// gravidade local não acusam `fora_da_biblioteca`; o padrão do modelo nunca acusa; μ fora da faixa continua.
#[test]
fn pendencia_5_fora_da_biblioteca_so_com_faixa() {
    let c = caso();
    let m = verdade();
    let com = |g: Option<f64>, mu: f64| {
        let a = novo(&c, "", &m);
        let mut es = vec![informado("d", Unidade::M, Distribuicao::Fixo { valor: 40.0 }, "Trena"), informado("mu", Unidade::Adim, Distribuicao::Fixo { valor: mu }, "Ensaio")];
        es.extend(g.map(|g| informado("g", Unidade::MS2, Distribuicao::Fixo { valor: g }, "Gravímetro")));
        let a = com_entradas(&c, &a, es, &m);
        assert_eq!(a.doc.estado, EstadoCalculo::Calculado, "{:?}", a.doc.problemas);
        codigos(&a.avisos).into_iter().map(|(x, ch)| (x.to_string(), ch.map(str::to_string))).collect::<Vec<_>>()
    };
    assert!(com(None, 0.85).is_empty());
    assert!(com(Some(9.81), 0.85).is_empty());
    assert!(com(Some(9.78), 0.85).is_empty());
    assert_eq!(com(Some(9.78), 0.3), [(codigo::FORA_DA_BIBLIOTECA.to_string(), Some("mu".to_string()))]);
}

/// Pendência 7: a leitura traz o valor lido já formatado (casas da unidade; o editor não mostra 17 algarismos).
#[test]
fn pendencia_7_valor_lido_com_texto() {
    let c = caso();
    let m = verdade();
    let cr = croqui(&c, uuid(CROQUI), c.occ, "{}");
    let ler = |p: &PedidoLeitura| ler_origem_impl(&c.conn, &c.occ, &c.ws, p, &m).unwrap();
    let PedidoLeitura::Croqui(mut l) = vestigio(cr.id, MedidaCroqui::Descontado { entre_eixos_m: ENTRE_EIXOS_PADRAO_M, padrao: true }) else { panic!() };
    assert_eq!(ler(&PedidoLeitura::Croqui(l.clone())).valor_texto, "27,40");
    // traçado curvo: o número tem 17 algarismos, o texto as casas do metro
    l.pontos = vec![PontoPx { x: 0.0, y: 0.0 }, PontoPx { x: 100.0, y: 37.0 }, PontoPx { x: 271.0, y: 52.0 }];
    l.medida = MedidaCroqui::Tracado;
    let lida = ler(&PedidoLeitura::Croqui(l));
    let Distribuicao::Fixo { valor } = lida.distribuicao else { panic!() };
    assert!(formato::curto(valor).len() > 10, "{valor}");
    assert_eq!(lida.valor_texto, formato::arredondar(valor, 2));
    assert_eq!(lida.valor_texto, "27,83");
    // biblioteca de valor fixo: como na fonte; faixa: vazio
    assert_eq!(ler(&PedidoLeitura::Biblioteca(LeituraBiblioteca { id: "gravidade_normal_cgpm_1901".into() })).valor_texto, "9,80665");
    assert_eq!(ler(&PedidoLeitura::Biblioteca(LeituraBiblioteca { id: "atrito_asfalto_seco_automovel_silva_fernandes_2026".into() })).valor_texto, "");
}

/// Verificação final (ponto 1): a entrada lida já gravada volta com o texto do valor lido em `origens` (o editor
/// reaberto mostrava os 17 algarismos do número cru), igual ao da leitura; vazio no outro cálculo.
#[test]
fn entrada_gravada_volta_com_o_texto_do_valor_lido() {
    let c = caso();
    let m = verdade();
    let cr = croqui(&c, uuid(CROQUI), c.occ, "{}");
    let PedidoLeitura::Croqui(mut l) = vestigio(cr.id, MedidaCroqui::Tracado) else { panic!() };
    l.pontos = vec![PontoPx { x: 0.0, y: 0.0 }, PontoPx { x: 100.0, y: 37.0 }, PontoPx { x: 271.0, y: 52.0 }];
    let lido = ler_origem_impl(&c.conn, &c.occ, &c.ws, &PedidoLeitura::Croqui(l.clone()), &m).unwrap();
    assert_eq!(lido.valor_texto, "27,83");
    let Distribuicao::Fixo { valor } = lido.distribuicao.clone() else { panic!() };
    // sem resultado ainda (falta o atrito) e com a incerteza do perito em volta: o texto é o do valor lido
    let incompleto = com_entradas(&c, &novo(&c, "B", &m), vec![lida("d", lido.clone())], &m);
    assert_eq!(incompleto.doc.estado, EstadoCalculo::Incompleto);
    let texto = |a: &CalculoAberto, chave: &str| a.origens.iter().find(|o| o.chave == chave).map(|o| o.valor_texto.clone());
    assert_eq!(texto(&incompleto, "d").as_deref(), Some("27,83"));
    let mut com_u = lida("d", lido);
    com_u.distribuicao = Distribuicao::Normal { media: valor, desvio: 0.3, min: None, max: None };
    let mu = informado("mu", Unidade::Adim, Distribuicao::Uniforme { min: 0.7, max: 0.8 }, "fonte");
    let b = com_entradas(&c, &incompleto, vec![com_u, mu.clone()], &m);
    assert_eq!(texto(&b, "d").as_deref(), Some("27,83"));
    assert_eq!(texto(&reaberto(&c, &b, &m), "d").as_deref(), Some("27,83"));
    // descontado: o texto é o da distância (traçado − entre-eixos), não o do traçado
    l.medida = MedidaCroqui::Descontado { entre_eixos_m: 2.5, padrao: false };
    let descontado = ler_origem_impl(&c.conn, &c.occ, &c.ws, &PedidoLeitura::Croqui(l), &m).unwrap();
    let d = com_entradas(&c, &b, vec![lida("d", descontado)], &m);
    assert_eq!(texto(&d, "d").as_deref(), Some("25,33"));
    // outro cálculo: não há um valor só
    let a = lendo_de(&c, &ciente_de_tudo(&c, &d, &m), "A", &m);
    assert_eq!(texto(&a, "v_f").as_deref(), Some(""));
}

/// Pendência 10: o Refazer não compara o texto do total de falhas, e o motivo `motor` tem texto no catálogo.
#[test]
fn pendencia_10_falhas_em_texto_e_motor_no_catalogo() {
    assert!(SO_TEXTO.contains(&"falhas_texto"));
    assert_eq!(avisos::mensagem(codigo::MOTOR), "Motor de outra versão");
    assert!(avisos::CATALOGO.iter().any(|(c, n, _, _)| *c == codigo::MOTOR && *n == Nivel::Erro));
}

/// Pendência 12: o teto de entradas na leitura conta como a validação do C1 (as entradas de quem lê, a que recebe a
/// leitura uma vez, mais a árvore de cada origem). No F0 só `v_f` lê outro cálculo e o teto fica longe; o teste
/// grava à mão um cálculo que lê com entradas de sobra para chegar à borda: 256 passa, 257 recusa, nos dois lados.
#[test]
fn pendencia_12_teto_de_entradas_contado_como_na_validacao() {
    let c = caso();
    let m = verdade();
    let origem = lendo_de(&c, &do_croqui(&c, &croqui(&c, uuid(CROQUI), c.occ, "{}"), "B", &m), "A", &m);
    let na_arvore = ponte::entradas_na_arvore(&origem.doc.entradas);
    assert_eq!(na_arvore, 12);
    let leitor_com = |sobra: usize| {
        let mut l = novo(&c, "leitor", &m).doc;
        let extra = l.entradas.iter().find(|e| e.chave == "eta").unwrap().clone();
        l.entradas.extend((0..sobra).map(|k| EntradaVinculada { item: 100 + k as u32, ..extra.clone() }));
        repo::atualizar(&c.conn, &l, &indice(&l, modelo_do(&l).as_ref()), l.revisao).unwrap();
        l
    };
    let pede = |l: &CalculoDoc| {
        PedidoLeitura::Calculo(LeituraCalculo { id: origem.doc.id, saida: "v".into(), item: 0, leitor: Some(l.id), para: Some(RefEntrada { chave: "v_f".into(), item: 0 }) })
    };
    // as entradas do leitor (com v_f, que recebe a leitura) + 12 da árvore da origem
    let base = novo(&c, "x", &m).doc.entradas.len();
    for (sobra, passa) in [(ENTRADAS_MAX - na_arvore - base, true), (ENTRADAS_MAX - na_arvore - base + 1, false)] {
        let l = leitor_com(sobra);
        let r = ler_origem_impl(&c.conn, &c.occ, &c.ws, &pede(&l), &m);
        assert_eq!(r.is_ok(), passa, "{sobra}: {r:?}");
        if !passa {
            assert_eq!(erro_de(r), "validation error: encadeamento");
        }
        // a validação do C1, com a leitura no lugar do v_f, diz o mesmo
        let nova = ler_origem_impl(&c.conn, &c.occ, &c.ws, &pede(&leitor_com(0)), &m).unwrap();
        let mut es = l.entradas.clone();
        es.retain(|e| e.chave != "v_f");
        es.push(lida("v_f", nova));
        let pedido = PedidoCalculo { modelo_id: &l.modelo_id, modelo_versao: l.modelo_versao, entradas: &es, cenarios: &[], config: &l.config };
        let problemas = calculo::validar(&pedido, &Contexto { biblioteca: m.biblioteca, versao_sicro: "teste" });
        assert_eq!(problemas.iter().any(|a| a.codigo == codigo::ENCADEAMENTO), !passa, "{sobra}: {problemas:?}");
    }
    // sem o leitor, conta só a árvore da origem (como antes)
    let sem = PedidoLeitura::Calculo(LeituraCalculo { id: origem.doc.id, saida: "v".into(), item: 0, leitor: None, para: None });
    assert!(ler_origem_impl(&c.conn, &c.occ, &c.ws, &sem, &m).is_ok());
}
