// Ligações do fecho da F3 (contrato-f3, (p)): os dois modelos de momentum pelos comandos, com a calculadora, a
// biblioteca e o gerador de PDF de verdade, num caso temporário. Filho de `reconstrucao_commands::testes`.

use super::*;
use crate::models::reconstrucao::{LeituraCalculo, LeituraCroqui, MedidaCroqui, PontoPx, ProcBiblioteca, RefEntrada, TipoObjetoCroqui};
use crate::reconstrucao::conclusao::{INTERVALOS_DEPENDENTES, PREFIXO_MESMA_GRANDEZA};
use crate::reconstrucao::modelos::{momentum_colinear as col, momentum_plano as pl};
use crate::reconstrucao::relatorio::testes::{aparece, nao_sai_t, textos_de_numero};

const SEMENTE: u64 = 20_261_127;
const SILVA_FERNANDES: &str = "atrito_asfalto_seco_automovel_silva_fernandes_2026";
const LB: f64 = 0.453_592_37;
const PE: f64 = 0.3048;
const MPH: f64 = 0.447_04;

fn verdade() -> Meio<'static> {
    meio_com(biblioteca::biblioteca(), calculo::calcular)
}

fn ent(chave: &str, item: u32, unidade: Unidade, distribuicao: Distribuicao, fonte: &str) -> EntradaVinculada {
    EntradaVinculada { chave: chave.into(), item, unidade, distribuicao, procedencia: Procedencia::Informado(ProcInformado { fonte: fonte.into() }) }
}

fn fixo(chave: &str, item: u32, unidade: Unidade, valor: f64) -> EntradaVinculada {
    ent(chave, item, unidade, Distribuicao::Fixo { valor }, "Fonte de teste")
}

fn normal(chave: &str, item: u32, unidade: Unidade, media: f64, desvio: f64) -> EntradaVinculada {
    ent(chave, item, unidade, Distribuicao::Normal { media, desvio, min: None, max: None }, "Fonte de teste")
}

fn lida(chave: &str, item: u32, l: EntradaLida) -> EntradaVinculada {
    EntradaVinculada { chave: chave.into(), item, unidade: l.unidade, distribuicao: l.distribuicao, procedencia: l.procedencia }
}

fn com(c: &Caso, a: &CalculoAberto, novas: Vec<EntradaVinculada>, m: &Meio) -> CalculoAberto {
    com_semente(c, a, novas, SEMENTE, m)
}

/// `com` com outra semente (as origens de um mesmo cálculo não podem repetir a dele: `semente_repetida`).
fn com_semente(c: &Caso, a: &CalculoAberto, novas: Vec<EntradaVinculada>, semente: u64, m: &Meio) -> CalculoAberto {
    let mut p = pedido_de(&a.doc);
    for e in novas {
        p.entradas.retain(|x| (x.chave.as_str(), x.item) != (e.chave.as_str(), e.item));
        p.entradas.push(e);
    }
    p.config.semente = semente;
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

fn novo(c: &Caso, modelo: &str, titulo: &str, m: &Meio) -> CalculoAberto {
    criar_impl(&c.conn, &c.occ, &c.ws, &PedidoCriar { modelo_id: modelo.into(), titulo: titulo.into() }, m).unwrap()
}

fn base(a: &CalculoAberto) -> &crate::models::reconstrucao::ResultadoCenario {
    &a.doc.resultado.as_ref().unwrap().cenarios[0]
}

fn saida<'a>(a: &'a CalculoAberto, chave: &str, item: u32) -> &'a crate::models::reconstrucao::ResultadoSaida {
    base(a).saidas.iter().find(|s| s.chave == chave && s.item == item).unwrap()
}

fn perto(a: f64, b: f64, rel: f64) -> bool {
    (a - b).abs() <= rel * b.abs()
}

fn conclusao(a: &CalculoAberto) -> &str {
    &a.doc.resultado.as_ref().unwrap().conclusao
}

fn destaque(c: &Caso, a: &CalculoAberto) -> Option<String> {
    listar_impl(&c.conn, &c.occ).unwrap().into_iter().find(|l| l.id == a.doc.id).unwrap().destaque
}

fn codigos_do(a: &CalculoAberto) -> Vec<(String, Option<String>, Option<u32>)> {
    a.doc.resultado.as_ref().unwrap().avisos.iter().map(|x| (x.codigo.clone(), x.chave.clone(), x.item)).collect()
}

thread_local! {
    static TEXTO_DO_PDF: std::cell::RefCell<String> = const { std::cell::RefCell::new(String::new()) };
}

fn gerar_e_ler(a: &CalculoAberto, m: &DescricaoModelo, i: &Identificacao, momento: DateTime<Utc>) -> Result<Saida> {
    let t = relatorio::texto_do_pdf(a, m, i, momento)?;
    TEXTO_DO_PDF.with(|x| *x.borrow_mut() = t);
    relatorio::gerar(a, m, i, momento)
}

/// Ciente nos periciais; PDF de verdade (PDF/A-2b + PDF/UA-1 sem aviso); cada texto de número do resultado e a
/// conclusão no texto do PDF; despejo para a conferência por fora (`FECHO_DESPEJO=<pasta>`).
fn pdf_conferido(c: &Caso, a: &CalculoAberto, m: &Meio, nome: &str) -> (CalculoAberto, String) {
    let a = ciente_de_tudo(c, a, m);
    let r = relatorio_impl(&c.conn, &c.occ, &c.ws, &a.doc.id.to_string(), m, gerar_e_ler).unwrap();
    assert!(r.avisos.is_empty(), "PDF/A ou PDF/UA recusado: {:?}", r.avisos);
    let bytes = std::fs::read(r.relativo.split('/').fold(c.ws.clone(), |p, x| p.join(x))).unwrap();
    assert!(bytes.starts_with(b"%PDF") && r.sha256 == sha256_bytes(&bytes));
    let texto = TEXTO_DO_PDF.with(|x| x.borrow().clone());
    let mut v = serde_json::to_value(a.doc.resultado.as_ref().unwrap()).unwrap();
    let mut todos = Vec::new();
    textos_de_numero(&mut v, "", &mut todos, &mut |_: &str, _: &str| None);
    assert!(todos.len() > 20, "{}", todos.len());
    for (caminho, t) in &todos {
        assert!(nao_sai_t(caminho, &a.doc) || aparece(&texto, t), "{caminho} = {t:?}");
    }
    let sem_espacos = |x: &str| x.split_whitespace().collect::<String>();
    assert!(sem_espacos(&texto).contains(&sem_espacos(conclusao(&a))), "conclusão");
    if let Some(p) = std::env::var_os("FECHO_DESPEJO") {
        let p = PathBuf::from(p);
        std::fs::write(p.join(format!("{nome}.json")), serde_json::to_string_pretty(&a.doc).unwrap()).unwrap();
        std::fs::write(p.join(format!("{nome}.txt")), &texto).unwrap();
        std::fs::write(p.join(format!("{nome}.pdf")), &bytes).unwrap();
    }
    (a, texto)
}

fn secao_1(texto: &str) -> &str {
    let ini = texto.find(" 1 Pergunta e conclusão ").unwrap();
    let fim = texto.find(" 2 Entradas ").unwrap();
    &texto[ini..fim]
}

/// Entradas do momentum em ângulo: θ₂, e por veículo (m, φ, v_s), todas fixas (graus, kg, m/s).
fn plano_fixo(theta: f64, m1: f64, p1: f64, s1: f64, m2: f64, p2: f64, s2: f64) -> Vec<EntradaVinculada> {
    vec![
        fixo("theta_2", 0, Unidade::Grau, theta),
        fixo("m", 0, Unidade::Kg, m1),
        fixo("phi", 0, Unidade::Grau, p1),
        fixo("v_s", 0, Unidade::MS, s1),
        fixo("m", 1, Unidade::Kg, m2),
        fixo("phi", 1, Unidade::Grau, p2),
        fixo("v_s", 1, Unidade::MS, s2),
    ]
}

/// G1 (Gloekler 2022, contrato-f3 (d)): as entradas do contrato em SI.
fn g1() -> Vec<EntradaVinculada> {
    let vs = |d: f64| (2.0 * 0.7 * (9.806_65 / PE) * d).sqrt() * PE;
    plano_fixo(90.0, 3738.0 * LB, 31.9, vs(75.5), 3524.0 * LB, 27.3, vs(77.7))
}

/// Os dois veículos trocados de lugar (a referência passa a ser a aproximação do antigo veículo 2): θ₂' = −θ₂,
/// φ' = φ − θ₂, massas e velocidades de saída trocadas.
fn trocado(theta: f64, m1: f64, p1: f64, s1: f64, m2: f64, p2: f64, s2: f64) -> Vec<EntradaVinculada> {
    plano_fixo(-theta, m2, p2 - theta, s2, m1, p1 - theta, s1)
}

// ------------------------------------------------------------------ L1 e L3

/// L1: criar `momentum_plano` → G1 fixo → destaque "108,7 km/h · 65,64 km/h" e a frase M-B; com as entradas da
/// fixture (G1 com incerteza) → os mesmos números da fixture regravada (L6) e a frase M-A com a sentença da
/// dependência; colinear C1 fixo → "99,26 km/h", com a premissa do 2 parado e a do método. L3: o PDF de verdade de
/// cada um (as duas linhas da seção 1, os dois blocos da seção 5, "Por veículo", a figura). Refazer = Igual.
#[test]
fn l1_l3_momentum_pelos_comandos() {
    let c = caso();
    let m = verdade();
    let a = novo(&c, pl::ID, "Cruzamento", &m);
    assert_eq!(a.doc.estado, EstadoCalculo::Incompleto);
    let a = com(&c, &a, g1(), &m);
    assert_eq!(a.doc.estado, EstadoCalculo::Calculado, "{:?}", a.doc.problemas);
    assert!(perto(saida(&a, "v", 0).central.v, 3.6 * 30.196_468_535_2, 1e-11), "{}", saida(&a, "v", 0).central.v);
    assert!(perto(saida(&a, "v", 1).central.v, 3.6 * 18.233_635_030_3, 1e-11), "{}", saida(&a, "v", 1).central.v);
    // CONTRATO: ordem do dono de 27/11 (Veículo 1 e Veículo 2 na lista)
    assert_eq!(destaque(&c, &a).as_deref(), Some("Veículo 1 108,7 km/h · Veículo 2 65,64 km/h"));
    assert_eq!(
        conclusao(&a),
        "Admitidos os valores do relatório de cálculo anexo, sem incerteza informada, e admitida a conservação da quantidade de movimento no impacto, calcula-se a velocidade do veículo 1 no impacto em 108,7 km/h e a do veículo 2 em 65,64 km/h."
    );
    let (a, texto) = pdf_conferido(&c, &a, &m, "l1_g1");
    assert!(secao_1(&texto).contains("Velocidade no impacto · Veículo 1: 108,7 km/h Velocidade no impacto · Veículo 2: 65,64 km/h"), "{texto}");
    assert_eq!(refazer_impl(&c.conn, &c.occ, &a.doc.id.to_string(), &m).unwrap(), Comparacao::Igual);

    // a fixture pelos comandos: os mesmos números do motor gravados nela (L6)
    let fixture: CalculoDoc = fixture("f3-momentum-forma.json");
    let a = com(&c, &a, fixture.entradas.clone(), &m);
    assert_eq!(a.doc.estado, EstadoCalculo::Calculado, "{:?}", a.doc.problemas);
    let f = fixture.resultado.as_ref().unwrap();
    assert_eq!(base(&a).saidas, f.cenarios[0].saidas);
    assert_eq!(conclusao(&a), f.conclusao);
    assert!(conclusao(&a).ends_with(INTERVALOS_DEPENDENTES), "{}", conclusao(&a));
    // CONTRATO: ordem do dono de 27/11 (Veículo 1 e Veículo 2 na lista)
    assert_eq!(destaque(&c, &a).as_deref(), Some("Veículo 1 108,6 km/h · Veículo 2 65,7 km/h"));
    let (a, texto) = pdf_conferido(&c, &a, &m, "l1_fixture");
    let um = secao_1(&texto);
    for k in [0, 1] {
        let s = saida(&a, "v", k);
        let linha = format!(
            "Velocidade no impacto · Veículo {}: {} km/h, intervalo de abrangência de 95 % de {} km/h a {} km/h",
            k + 1,
            s.central.t,
            s.percentis.p2_5.t,
            s.percentis.p97_5.t
        );
        assert!(um.contains(&linha), "{linha}\n{um}");
    }
    for t in ["Monte Carlo · Velocidade no impacto · Veículo 1 (km/h)", "Monte Carlo · Velocidade no impacto · Veículo 2 (km/h)", "Direções informadas"] {
        assert_eq!(texto.matches(t).count(), 1, "{t}");
    }
    assert!(texto.contains("Por veículo") && texto.contains("Energia cinética depois / antes:"));
    assert_eq!(refazer_impl(&c.conn, &c.occ, &a.doc.id.to_string(), &m).unwrap(), Comparacao::Igual);

    // C1 (OpenStax 9.13) no alinhado, com o 2 no padrão
    let b = novo(&c, col::ID, "Traseira", &m);
    assert_eq!(b.doc.entradas.iter().map(|e| e.chave.as_str()).collect::<Vec<_>>(), ["v_2"]);
    let vs2 = (2.0 * 0.62 * 9.81 * 10.0_f64).sqrt();
    let b = com(&c, &b, vec![fixo("m", 0, Unidade::Kg, 1200.0), fixo("v_s", 0, Unidade::MS, 0.0), fixo("m", 1, Unidade::Kg, 3000.0), fixo("v_s", 1, Unidade::MS, vs2)], &m);
    assert_eq!(b.doc.estado, EstadoCalculo::Calculado, "{:?}", b.doc.problemas);
    assert!(perto(saida(&b, "v_1", 0).central.v, 3.6 * 27.573_084_702_3, 1e-11));
    assert_eq!(destaque(&c, &b).as_deref(), Some("99,26 km/h"));
    assert_eq!(
        conclusao(&b),
        "Admitidos os valores do relatório de cálculo anexo, sem incerteza informada, e admitido o veículo 2 parado no impacto, e admitida a conservação da quantidade de movimento no impacto, calcula-se a velocidade do veículo 1 no impacto em 99,26 km/h."
    );
    let (b, texto) = pdf_conferido(&c, &b, &m, "l1_c1");
    assert!(texto.contains("99,26 km/h"));
    assert_eq!(refazer_impl(&c.conn, &c.occ, &b.doc.id.to_string(), &m).unwrap(), Comparacao::Igual);
}

/// Os casos da conferência por fora (o script da integração lê o despejo): G2 (McNally e Bartlett 2002), G4
/// (simetria), G5 (o 2 parado), G1 com os veículos trocados de lugar e G1 com φ₂ trocado de sinal (G8). Cada um pelo
/// comando, com o PDF de verdade; os números e os sinais estão no script.
#[test]
fn numeros_pelos_comandos() {
    let c = caso();
    let m = verdade();
    let vs = |d: f64| (2.0 * 0.7 * (9.806_65 / PE) * d).sqrt() * PE;
    let casos: Vec<(&str, Vec<EntradaVinculada>)> = vec![
        ("g2", plano_fixo(100.0, 2800.0 * LB, 75.0, 20.0 * MPH, 755.0 * LB, 75.0, 20.0 * MPH)),
        ("g4", plano_fixo(90.0, 1500.0, 45.0, 50.0 / 2_f64.sqrt() / 3.6, 1500.0, 45.0, 50.0 / 2_f64.sqrt() / 3.6)),
        ("g5", plano_fixo(70.0, 1200.0, 0.0, 1200.0 * 60.0 / 2700.0 / 3.6, 1500.0, 0.0, 1200.0 * 60.0 / 2700.0 / 3.6)),
        ("g1_trocado", trocado(90.0, 3738.0 * LB, 31.9, vs(75.5), 3524.0 * LB, 27.3, vs(77.7))),
        ("g8", plano_fixo(90.0, 3738.0 * LB, 31.9, vs(75.5), 3524.0 * LB, -27.3, vs(77.7))),
    ];
    for (nome, entradas) in casos {
        let a = novo(&c, pl::ID, nome, &m);
        let a = com(&c, &a, entradas, &m);
        assert_eq!(a.doc.estado, EstadoCalculo::Calculado, "{nome}: {:?}", a.doc.problemas);
        let (a, _) = pdf_conferido(&c, &a, &m, nome);
        assert_eq!(refazer_impl(&c.conn, &c.occ, &a.doc.id.to_string(), &m).unwrap(), Comparacao::Igual, "{nome}");
    }
}

// ------------------------------------------------------------------ L2

/// L2: os documentos gravados pela F0, pela F1 e pela F2 num caso → `abrir` igual → `refazer` = `igual`, com o
/// destaque da lista igual ao do resultado gravado. (Os PDFs com os mesmos bytes: `pdf_sem_grupo_igual_ao_da_f0`,
/// `pdf_da_f1_igual`, `pdf_da_f2_igual`.)
#[test]
fn l2_documentos_da_f0_f1_e_f2_pelos_comandos() {
    for nome in ["f0-gravado-frenagem.json", "f1-gravado-trechos.json", "f2-evitabilidade-forma.json"] {
        let c = caso();
        let m = verdade();
        let doc = gravar(&c, fixture(nome));
        let id = doc.id.to_string();
        let a = abrir_impl(&c.conn, &c.occ, &c.ws, &id, &m).unwrap();
        assert_eq!(serde_json::to_value(&a.doc).unwrap(), serde_json::to_value(&doc).unwrap(), "{nome}");
        assert_eq!(refazer_impl(&c.conn, &c.occ, &id, &m).unwrap(), Comparacao::Igual, "{nome}");
        let destaque = calculo::destaque(doc.resultado.as_ref().unwrap(), &modelo_do(&doc).unwrap());
        assert!(destaque.is_some(), "{nome}");
        assert_eq!(listar_impl(&c.conn, &c.occ).unwrap()[0].destaque, destaque, "{nome}");
    }
}

// ------------------------------------------------------------------ L4 e ponta a ponta

fn tracado(croqui: Uuid, id: &str, x: f64) -> PedidoLeitura {
    PedidoLeitura::Croqui(LeituraCroqui {
        croqui_id: croqui,
        objeto_id: id.into(),
        objeto_rotulo: id.to_uppercase(),
        objeto_tipo: TipoObjetoCroqui::Linha,
        pontos: vec![PontoPx { x: 0.0, y: 0.0 }, PontoPx { x, y: 0.0 }],
        px_por_m: 10.0,
        marcas: None,
        medida: MedidaCroqui::Tracado,
    })
}

/// Uma frenagem pós-impacto: a distância traçada no croqui (com ± 0,2 m) e o μ de Silva & Fernandes da biblioteca.
fn frenagem_pos_impacto(c: &Caso, croqui: Uuid, id: &str, px: f64, mu: &EntradaLida, semente: u64, m: &Meio) -> CalculoAberto {
    let d = ler_origem_impl(&c.conn, &c.occ, &c.ws, &tracado(croqui, id, px), m).unwrap();
    let mut d = lida("d", 0, d);
    d.distribuicao = Distribuicao::Normal { media: px / 10.0, desvio: 0.2, min: None, max: None };
    let f = novo(c, frenagem::ID, &format!("Arrasto {id}"), m);
    let f = com_semente(c, &f, vec![d, lida("mu", 0, mu.clone())], semente, m);
    assert_eq!(f.doc.estado, EstadoCalculo::Calculado, "{:?}", f.doc.problemas);
    ciente_de_tudo(c, &f, m)
}

fn velocidade_de(c: &Caso, origem: &CalculoAberto, leitor: &CalculoAberto, item: u32, m: &Meio) -> EntradaVinculada {
    let pede = PedidoLeitura::Calculo(LeituraCalculo { id: origem.doc.id, saida: "v".into(), item: 0, leitor: Some(leitor.doc.id), para: Some(RefEntrada { chave: "v_s".into(), item }) });
    lida("v_s", item, ler_origem_impl(&c.conn, &c.occ, &c.ws, &pede, m).unwrap())
}

/// L4 e a ponta a ponta: duas frenagens pós-impacto no mesmo croqui com o MESMO μ da biblioteca (as velocidades de
/// saída) → momentum em ângulo com `v_s` dos dois veículos por "Outro cálculo", massas e ângulos informados com
/// incerteza → as duas velocidades, ΔV, PDOF; `mesma_grandeza_nas_origens` nos dois `v_s` e a oração do sentido
/// (G1: os dois mais estreitos) seguida da dependência → Ciente → PDF com o aviso → Refazer = Igual → uma origem muda
/// (a frenagem do veículo 1 regravada) → o momentum acusa `origem_desatualizada` nela. O ΔV não aparece entre as
/// saídas oferecidas nem é aceito na leitura, e um documento com ΔV copiado é recusado no cálculo.
#[test]
fn l4_ponta_a_ponta_duas_frenagens_e_o_momentum() {
    let c = caso();
    let m = verdade();
    let cr = croqui(&c, uuid(CROQUI), c.occ, "{\"croqui\": \"local\"}");
    let l = ler_origem_impl(&c.conn, &c.occ, &c.ws, &PedidoLeitura::Biblioteca(LeituraBiblioteca { id: SILVA_FERNANDES.into() }), &m).unwrap();
    let Procedencia::Biblioteca(ProcBiblioteca { entrada, .. }) = &l.procedencia else { panic!() };
    assert_eq!(entrada.id, SILVA_FERNANDES);
    // v_s ≈ 17,8 e 18,0 m/s com μ ≈ 0,85: 19,0 e 19,5 m
    let f1 = frenagem_pos_impacto(&c, cr.id, "s1", 190.0, &l, 20_261_128, &m);
    let f2 = frenagem_pos_impacto(&c, cr.id, "s2", 195.0, &l, 20_261_129, &m);
    let mo = novo(&c, pl::ID, "Cruzamento com as frenagens", &m);
    // o ΔV não é origem; as velocidades (e a energia, de outra grandeza) aparecem
    let oferta = medidas_impl(&c.conn, &c.occ, &c.ws, &mo.doc.id.to_string()).unwrap().calculos;
    assert!(oferta.iter().any(|s| s.calculo_id == f1.doc.id && s.saida == "v"));
    let entradas = vec![
        normal("theta_2", 0, Unidade::Grau, 90.0, 1.0),
        ent("m", 0, Unidade::Kg, Distribuicao::Uniforme { min: 1650.0, max: 1750.0 }, "Documento do veículo"),
        normal("phi", 0, Unidade::Grau, 31.9, 1.0),
        velocidade_de(&c, &f1, &mo, 0, &m),
        ent("m", 1, Unidade::Kg, Distribuicao::Uniforme { min: 1550.0, max: 1650.0 }, "Documento do veículo"),
        normal("phi", 1, Unidade::Grau, 27.3, 1.0),
        velocidade_de(&c, &f2, &mo, 1, &m),
    ];
    let mo = com(&c, &mo, entradas, &m);
    assert_eq!(mo.doc.estado, EstadoCalculo::Calculado, "{:?}", mo.doc.problemas);
    let marcadas: Vec<_> = codigos_do(&mo).into_iter().filter(|(k, _, _)| k == codigo::MESMA_GRANDEZA_NAS_ORIGENS).collect();
    assert_eq!(marcadas, [(codigo::MESMA_GRANDEZA_NAS_ORIGENS.to_string(), Some("v_s".into()), Some(0)), (codigo::MESMA_GRANDEZA_NAS_ORIGENS.to_string(), Some("v_s".into()), Some(1))]);
    let fim = format!("{PREFIXO_MESMA_GRANDEZA}os dois intervalos ficam mais estreitos que o correto (incerteza subestimada).{INTERVALOS_DEPENDENTES}");
    assert!(conclusao(&mo).ends_with(&fim), "{}", conclusao(&mo));
    // a conta no centro: as velocidades de saída das frenagens (√(2·g·μ·d)) no G1
    let v = |d: f64| (2.0 * 9.81 * 0.85 * d).sqrt();
    let (vs1, vs2) = (v(19.0), v(19.5));
    let (m1, m2, t2, p1, p2) = (1700.0_f64, 1600.0_f64, 90.0_f64.to_radians(), 31.9_f64.to_radians(), 27.3_f64.to_radians());
    let v1 = (m1 * vs1 * (t2 - p1).sin() + m2 * vs2 * (t2 - p2).sin()) / (m1 * t2.sin());
    let v2 = (m1 * vs1 * p1.sin() + m2 * vs2 * p2.sin()) / (m2 * t2.sin());
    assert!(perto(saida(&mo, "v", 0).central.v, 3.6 * v1, 1e-9) && perto(saida(&mo, "v", 1).central.v, 3.6 * v2, 1e-9));
    for (k, sinal) in [(0, 1.0), (1, -1.0)] {
        assert!(saida(&mo, "pdof", k).central.v * sinal > 0.0, "PDOF {k}");
        assert!(saida(&mo, "dv", k).central.v > 0.0);
    }
    // a leitura do ΔV é recusada; um documento com o ΔV copiado não calcula
    let pede_dv = PedidoLeitura::Calculo(LeituraCalculo { id: mo.doc.id, saida: "dv".into(), item: 0, leitor: None, para: None });
    let mo = ciente_de_tudo(&c, &mo, &m);
    assert_eq!(erro_de(ler_origem_impl(&c.conn, &c.occ, &c.ws, &pede_dv, &m)), "validation error: procedencia_invalida: dv");
    let outro = novo(&c, col::ID, "Colisão seguinte", &m);
    let oferta = medidas_impl(&c.conn, &c.occ, &c.ws, &outro.doc.id.to_string()).unwrap().calculos;
    let do_momentum: Vec<(&str, u32)> = oferta.iter().filter(|s| s.calculo_id == mo.doc.id).map(|s| (s.saida.as_str(), s.item)).collect();
    assert_eq!(do_momentum, [("ec", 0), ("v", 0), ("pdof", 0), ("v", 1), ("pdof", 1)]);
    let pede_v = PedidoLeitura::Calculo(LeituraCalculo { id: mo.doc.id, saida: "v".into(), item: 1, leitor: None, para: None });
    let mut copia_dv = lida("v_s", 1, ler_origem_impl(&c.conn, &c.occ, &c.ws, &pede_v, &m).unwrap());
    let Procedencia::Calculo(pc) = &mut copia_dv.procedencia else { panic!() };
    pc.saida = "dv".into();
    let recusado = com_semente(&c, &outro, vec![fixo("m", 0, Unidade::Kg, 1500.0), fixo("v_s", 0, Unidade::MS, 5.0), fixo("m", 1, Unidade::Kg, 1200.0), copia_dv], 20_261_130, &m);
    assert_ne!(recusado.doc.estado, EstadoCalculo::Calculado);
    assert!(recusado.doc.problemas.iter().any(|p| p.codigo == codigo::ORIGEM_INVALIDA), "{:?}", recusado.doc.problemas);
    // PDF: o aviso com o texto do catálogo; Refazer = Igual
    let (mo, texto) = pdf_conferido(&c, &mo, &m, "l4_ponta_a_ponta");
    let sem = |x: &str| x.split_whitespace().collect::<String>();
    assert!(sem(&texto).contains(&sem(avisos::texto_pdf(codigo::MESMA_GRANDEZA_NAS_ORIGENS))));
    assert!(texto.contains("Asfalto seco · automóvel leve") && texto.contains("origem conferida na emissão"), "{texto}");
    assert_eq!(refazer_impl(&c.conn, &c.occ, &mo.doc.id.to_string(), &m).unwrap(), Comparacao::Igual);
    // uma origem muda: a frenagem do veículo 1 regravada com outra distância
    let mut d = f1.doc.entradas.iter().find(|e| e.chave == "d").unwrap().clone();
    d.distribuicao = Distribuicao::Normal { media: 19.0, desvio: 0.3, min: None, max: None };
    let f1b = com_semente(&c, &f1, vec![d], 20_261_128, &m);
    assert_eq!(f1b.doc.estado, EstadoCalculo::Calculado, "{:?}", f1b.doc.problemas);
    let reaberto = abrir_impl(&c.conn, &c.occ, &c.ws, &mo.doc.id.to_string(), &m).unwrap();
    let estados: Vec<(&str, u32, SituacaoOrigem)> = reaberto.origens.iter().map(|o| (o.chave.as_str(), o.item, o.situacao)).collect();
    assert!(estados.contains(&("v_s", 0, SituacaoOrigem::Desatualizada)) && estados.contains(&("v_s", 1, SituacaoOrigem::Atual)), "{estados:?}");
    assert!(reaberto.avisos.iter().any(|a| a.codigo == codigo::ORIGEM_DESATUALIZADA && a.chave.as_deref() == Some("v_s") && a.item == Some(0)), "{:?}", reaberto.avisos);
}

/// Perto do colinear (contrato-f3 (e)): dois veículos iguais (1500 kg, 50 km/h), saída comum na bissetriz. θ₂ = 15°
/// fixo: calcula, com o aviso pericial; 8° fixo: recusado (o centro fora do domínio); 15° com os três ângulos
/// incertos (σ 2°): parte das iterações falha (`quase_colinear`), o cálculo sai com "M válidas" e os avisos; 12° com
/// σ 2°: falhas acima de 5 %, recusado.
#[test]
fn perto_do_colinear_falha_aviso_e_recusa() {
    let c = caso();
    let m = verdade();
    let entradas = |delta: f64, sigma: f64| {
        let vs = 50.0 * (delta / 2.0).to_radians().cos() / 3.6;
        let ang = |chave: &str, item: u32, v: f64| if sigma > 0.0 { normal(chave, item, Unidade::Grau, v, sigma) } else { fixo(chave, item, Unidade::Grau, v) };
        vec![
            ang("theta_2", 0, delta),
            fixo("m", 0, Unidade::Kg, 1500.0),
            ang("phi", 0, delta / 2.0),
            fixo("v_s", 0, Unidade::MS, vs),
            fixo("m", 1, Unidade::Kg, 1500.0),
            ang("phi", 1, delta / 2.0),
            fixo("v_s", 1, Unidade::MS, vs),
        ]
    };
    let a = novo(&c, pl::ID, "Quase alinhados", &m);
    let a = com(&c, &a, entradas(15.0, 0.0), &m);
    assert_eq!(a.doc.estado, EstadoCalculo::Calculado, "{:?}", a.doc.problemas);
    assert!(perto(saida(&a, "v", 0).central.v, 50.0, 1e-9) && perto(saida(&a, "v", 1).central.v, 50.0, 1e-9));
    assert!(codigos_do(&a).iter().any(|(k, _, _)| k == codigo::APROXIMACAO_QUASE_COLINEAR));
    let a = com(&c, &a, entradas(8.0, 0.0), &m);
    assert_eq!(a.doc.estado, EstadoCalculo::Invalido);
    assert!(a.doc.problemas.iter().any(|p| p.codigo == codigo::CENTRO_FORA_DO_DOMINIO), "{:?}", a.doc.problemas);
    let a = com(&c, &a, entradas(15.0, 2.0), &m);
    assert_eq!(a.doc.estado, EstadoCalculo::Calculado, "{:?}", a.doc.problemas);
    let b = base(&a);
    assert!(b.validas < N_PADRAO && b.falhas.iter().any(|f| f.codigo == avisos::falha::QUASE_COLINEAR), "{:?}", b.falhas);
    let cods: Vec<String> = codigos_do(&a).into_iter().map(|x| x.0).collect();
    assert!(cods.contains(&codigo::APROXIMACAO_QUASE_COLINEAR.to_string()) && cods.contains(&codigo::SIMULACOES_FORA_DO_DOMINIO.to_string()), "{cods:?}");
    assert!(conclusao(&a).contains(" válidas)."), "{}", conclusao(&a));
    let (a, texto) = pdf_conferido(&c, &a, &m, "perto_do_colinear_15");
    assert!(texto.contains("direções de aproximação quase alinhadas"), "{texto}");
    let a = com(&c, &a, entradas(12.0, 2.0), &m);
    assert_eq!(a.doc.estado, EstadoCalculo::Invalido);
    assert!(a.doc.problemas.iter().any(|p| p.codigo == codigo::AMOSTRAS_INSUFICIENTES), "{:?}", a.doc.problemas);
}
