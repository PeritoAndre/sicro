// Ligações do fecho da F4 (contrato-f4, (o)): a guinada e a velocidade crítica da curva pelos comandos, com a
// calculadora, a biblioteca, o croqui e o gerador de PDF de verdade, num caso temporário. Filho de
// `reconstrucao_commands::testes`.

use super::*;
use crate::models::reconstrucao::{LeituraCalculo, LeituraCroqui, MedidaCroqui, PontoPx, RefEntrada, TipoObjetoCroqui};
use crate::reconstrucao::modelos::{curva, guinada, momentum_colinear as col};
use crate::reconstrucao::relatorio::testes::{aparece, nao_sai_t, textos_de_numero};

const SEMENTE: u64 = 20_261_127;
const SILVA_FERNANDES: &str = "atrito_asfalto_seco_automovel_silva_fernandes_2026";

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

/// `com` com outra semente (origem e leitor não podem repetir a semente: `semente_repetida`).
fn com_semente(c: &Caso, a: &CalculoAberto, novas: Vec<EntradaVinculada>, semente: u64, m: &Meio) -> CalculoAberto {
    let mut p = pedido_de(&a.doc);
    for e in novas {
        p.entradas.retain(|x| (x.chave.as_str(), x.item) != (e.chave.as_str(), e.item));
        p.entradas.push(e);
    }
    p.config.semente = semente;
    salvar_impl(&c.conn, &c.occ, &c.ws, p, m).unwrap()
}

/// Troca as entradas inteiras (para tirar estações).
fn so_com(c: &Caso, a: &CalculoAberto, entradas: Vec<EntradaVinculada>, m: &Meio) -> CalculoAberto {
    let mut p = pedido_de(&a.doc);
    p.entradas = entradas;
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

fn tem(a: &CalculoAberto, cod: &str) -> bool {
    codigos_do(a).iter().any(|(k, _, _)| k == cod)
}

fn da_biblioteca(c: &Caso, id: &str, m: &Meio) -> EntradaLida {
    ler_origem_impl(&c.conn, &c.occ, &c.ws, &PedidoLeitura::Biblioteca(LeituraBiblioteca { id: id.into() }), m).unwrap()
}

thread_local! {
    static TEXTO_DO_PDF: std::cell::RefCell<String> = const { std::cell::RefCell::new(String::new()) };
}

fn gerar_e_ler(a: &CalculoAberto, m: &DescricaoModelo, i: &Identificacao, momento: DateTime<Utc>) -> Result<Saida> {
    let t = relatorio::texto_do_pdf(a, m, i, momento)?;
    TEXTO_DO_PDF.with(|x| *x.borrow_mut() = t);
    relatorio::gerar(a, m, i, momento)
}

/// Ciente nos periciais; PDF de verdade (PDF/A-2b + PDF/UA-1 sem aviso); cada texto de número do resultado, a
/// conclusão e cada passo da memória (descrição e resultado) no texto do PDF; despejo para a conferência por fora
/// (`FECHO_DESPEJO=<pasta>`: JSON do documento, texto e PDF).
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
    assert!(todos.len() > 10, "{}", todos.len());
    for (caminho, t) in &todos {
        assert!(nao_sai_t(caminho, &a.doc) || aparece(&texto, t), "{nome}: {caminho} = {t:?}");
    }
    let sem_espacos = |x: &str| x.split_whitespace().collect::<String>();
    assert!(sem_espacos(&texto).contains(&sem_espacos(conclusao(&a))), "{nome}: conclusão");
    for p in &base(&a).memoria {
        assert!(sem_espacos(&texto).contains(&sem_espacos(&p.descricao)) && sem_espacos(&texto).contains(&sem_espacos(&p.resultado)), "{nome}: {}", p.descricao);
    }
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

fn refaz_igual(c: &Caso, a: &CalculoAberto, m: &Meio) {
    assert_eq!(refazer_impl(&c.conn, &c.occ, &a.doc.id.to_string(), m).unwrap(), Comparacao::Igual, "{}", a.doc.titulo);
}

/// A pista: μ, e (rampa %; `None` = padrão 0) e g informados ou no padrão.
fn pista(mu: f64, e: Option<f64>, g: Option<f64>) -> Vec<EntradaVinculada> {
    let mut v = vec![fixo("mu", 0, Unidade::Adim, mu)];
    if let Some(e) = e {
        v.push(fixo("e", 0, Unidade::RampaPct, e));
    }
    if let Some(g) = g {
        v.push(fixo("g", 0, Unidade::MS2, g));
    }
    v
}

/// Estações informadas (C, M em m), fixas.
fn estacoes(cm: &[(f64, f64)]) -> Vec<EntradaVinculada> {
    cm.iter().enumerate().flat_map(|(k, (c, m))| [fixo("c", k as u32, Unidade::M, *c), fixo("m", k as u32, Unidade::M, *m)]).collect()
}

// ------------------------------------------------------------------ L1 e L3

/// L1 + L3: criar a guinada → GG2 fixo (três estações) → destaque "98,84 km/h", raios e velocidades por estação; a
/// fixture com incerteza (μ, e, corda e flecha) pelos comandos → os números e a frase gravados nela (L6); a curva CV1 →
/// "crítica 42,17 km/h" na lista; uma flecha em cm → esquema 2. O PDF de verdade de cada um; Refazer = Igual.
#[test]
fn l1_l3_guinada_e_curva_pelos_comandos() {
    let c = caso();
    let m = verdade();
    let a = novo(&c, guinada::ID, "Guinada na ponte", &m);
    assert_eq!(a.doc.estado, EstadoCalculo::Incompleto);
    let mut gg2 = pista(0.75, Some(4.0), None);
    gg2.extend(estacoes(&[(30.0, 1.2), (20.0, 0.6), (15.0, 0.45)]));
    let a = com(&c, &a, gg2, &m);
    assert_eq!(a.doc.estado, EstadoCalculo::Calculado, "{:?}", a.doc.problemas);
    assert_eq!(a.doc.esquema, 1);
    for (k, r, v) in [(0, 94.35, 98.840_659_66), (1, 83.633_333_333_3, 93.058_143_95), (2, 62.725, 80.590_716_69)] {
        assert!(perto(saida(&a, "r", k).central.v, r, 1e-12) && perto(saida(&a, "v_e", k).central.v, v, 1e-9), "{k}");
    }
    assert_eq!(saida(&a, "v", 0).central.v.to_bits(), saida(&a, "v_e", 0).central.v.to_bits());
    assert_eq!(destaque(&c, &a).as_deref(), Some("98,84 km/h"));
    let (a, texto) = pdf_conferido(&c, &a, &m, "gg2");
    assert!(secao_1(&texto).contains("Velocidade no início da marca: 98,84 km/h"), "{texto}");
    for t in ["Estação 1 · início da marca", "Estação 2", "Estação 3", "e = rampa ÷ 100", "(caída para dentro da curva)"] {
        assert!(texto.contains(t), "{t}");
    }
    refaz_igual(&c, &a, &m);

    // a fixture pelos comandos: os números e a frase gravados nela pelo motor (L6)
    let fixture: CalculoDoc = fixture("f4-guinada-forma.json");
    let b = novo(&c, guinada::ID, "Guinada da fixture", &m);
    let mut entradas = fixture.entradas.clone();
    // o croqui da fixture não existe neste caso: as duas medidas lidas viram informadas com a mesma distribuição
    for e in entradas.iter_mut().filter(|e| matches!(e.procedencia, Procedencia::Croqui(_))) {
        e.procedencia = Procedencia::Informado(ProcInformado { fonte: "croqui (cópia)".into() });
    }
    let b = so_com(&c, &b, entradas, &m);
    assert_eq!(b.doc.estado, EstadoCalculo::Calculado, "{:?}", b.doc.problemas);
    let f = fixture.resultado.as_ref().unwrap();
    assert_eq!(base(&b).saidas, f.cenarios[0].saidas);
    assert_eq!(conclusao(&b), f.conclusao);
    assert_eq!(destaque(&c, &b).as_deref(), Some("98,8 km/h · 95,3–102,4"));
    let (b, texto) = pdf_conferido(&c, &b, &m, "fixture");
    assert!(secao_1(&texto).contains("Velocidade no início da marca: 98,8 km/h, intervalo de abrangência de 95 % de 95,3 km/h a 102,4 km/h"), "{texto}");
    for t in ["Monte Carlo · Raio da trajetória (m)", "Monte Carlo · Velocidade na estação (km/h)"] {
        assert_eq!(texto.matches(t).count(), 1, "{t}");
    }
    refaz_igual(&c, &b, &m);

    // a flecha da estação 2 em cm: o mesmo resultado, esquema 2 no documento
    let a2 = com(&c, &a, vec![fixo("m", 1, Unidade::Cm, 60.0)], &m);
    assert_eq!((a2.doc.estado, a2.doc.esquema), (EstadoCalculo::Calculado, 2));
    assert_eq!(base(&a2).saidas.iter().map(|s| s.central.v.to_bits()).collect::<Vec<_>>(), base(&a).saidas.iter().map(|s| s.central.v.to_bits()).collect::<Vec<_>>());
    let (a2, texto) = pdf_conferido(&c, &a2, &m, "gg2_flecha_em_cm");
    assert!(texto.contains("M₂ [m] = M₂ [cm] ÷ 100") && texto.contains("60 cm"), "{texto}");
    refaz_igual(&c, &a2, &m);

    // a curva: CV1 (LibreTexts 2.7.1, Example 1)
    let k = novo(&c, curva::ID, "Curva do km 12", &m);
    let mut cv1 = vec![fixo("r", 0, Unidade::M, 20.0)];
    cv1.extend(pista(0.7, None, Some(9.8)));
    let k = com(&c, &k, cv1, &m);
    assert_eq!(k.doc.estado, EstadoCalculo::Calculado, "{:?}", k.doc.problemas);
    assert!(perto(saida(&k, "v_c", 0).central.v, 3.6 * 11.713_240_371_5, 1e-11));
    assert_eq!(destaque(&c, &k).as_deref(), Some("crítica 42,17 km/h"));
    assert_eq!(
        conclusao(&k),
        format!("Admitidos os valores do relatório de cálculo anexo, sem incerteza informada, e {}, e admitido o atrito pneu–pavimento adotado como o disponível na curva, calcula-se a velocidade crítica da curva, a maior com que ela pode ser percorrida sem derrapagem com esse atrito, em 42,17 km/h.", guinada::PREMISSA_PLANA)
    );
    assert!(tem(&k, codigo::ATRITO_TRANSVERSAL) && tem(&k, codigo::CURVA_SEM_TOMBAMENTO));
    let (k, texto) = pdf_conferido(&c, &k, &m, "cv1");
    let sem = |x: &str| x.split_whitespace().collect::<String>();
    for t in [avisos::ATRITO_TRANSVERSAL_NA_CURVA, avisos::texto_pdf(codigo::CURVA_SEM_TOMBAMENTO)] {
        assert!(sem(&texto).contains(&sem(t)), "{t}");
    }
    assert!(!texto.contains("v_c") && secao_1(&texto).contains("Velocidade crítica da curva: 42,17 km/h"), "{texto}");
    refaz_igual(&c, &k, &m);
}

/// Os casos da conferência por fora (o script da integração lê o despejo): ZB1 (Zębala et al. 2018, Tab. 3), CV2
/// (LibreTexts, 10°), a pista plana com μ 1 (curva de 10,2 m, g 9,80665), a superelevação a favor e contra (GG1 com
/// ±5 %), e um caso com incerteza em corda, flecha e coeficiente (duas estações). Cada um pelo comando, com PDF.
#[test]
fn numeros_pelos_comandos() {
    let c = caso();
    let m = verdade();
    let mut zb1 = pista(0.69, None, None);
    zb1.extend(estacoes(&[(10.0, 0.38), (12.0, 0.59), (15.0, 1.02), (17.0, 1.39)]));
    let cv2 = vec![fixo("r", 0, Unidade::M, 20.0), fixo("mu", 0, Unidade::Adim, 0.7), fixo("e", 0, Unidade::Grau, 10.0), fixo("g", 0, Unidade::MS2, 9.8)];
    let plana = vec![fixo("r", 0, Unidade::M, 10.2), fixo("mu", 0, Unidade::Adim, 1.0), fixo("g", 0, Unidade::MS2, 9.806_65)];
    let gg1 = |e: f64| {
        let mut v = pista(0.7, Some(e), None);
        v.extend(estacoes(&[(20.0, 0.5)]));
        v
    };
    let incerta = vec![
        ent("mu", 0, Unidade::Adim, Distribuicao::Uniforme { min: 0.65, max: 0.8 }, "Tabela de frenagem"),
        normal("e", 0, Unidade::RampaPct, 3.0, 1.0),
        normal("c", 0, Unidade::M, 25.0, 0.1),
        normal("m", 0, Unidade::Cm, 80.0, 2.0),
        normal("c", 1, Unidade::M, 20.0, 0.1),
        normal("m", 1, Unidade::Cm, 55.0, 2.0),
    ];
    let casos: Vec<(&str, &str, Vec<EntradaVinculada>)> = vec![
        ("zb1", guinada::ID, zb1),
        ("cv2", curva::ID, cv2),
        ("plana_mu_1", curva::ID, plana),
        ("a_favor", guinada::ID, gg1(5.0)),
        ("contra", guinada::ID, gg1(-5.0)),
        ("incerteza", guinada::ID, incerta),
    ];
    for (nome, modelo, entradas) in casos {
        let a = novo(&c, modelo, nome, &m);
        let a = com(&c, &a, entradas, &m);
        assert_eq!(a.doc.estado, EstadoCalculo::Calculado, "{nome}: {:?}", a.doc.problemas);
        let (a, _) = pdf_conferido(&c, &a, &m, nome);
        refaz_igual(&c, &a, &m);
    }
}

// ------------------------------------------------------------------ L2

/// L2: os documentos gravados pela F0, F1, F2 e F3 num caso → `abrir` igual → `refazer` = `igual`, com o destaque
/// da lista igual ao do resultado gravado (os bytes dos PDFs: `pdf_sem_grupo_igual_ao_da_f0`, `pdf_da_f1_igual`,
/// `pdf_da_f2_igual` e os da F3). Uma guinada só com entradas informadas fica no esquema 1.
#[test]
fn l2_documentos_da_f0_a_f3_pelos_comandos() {
    for nome in ["f0-gravado-frenagem.json", "f1-gravado-trechos.json", "f2-evitabilidade-forma.json", "f3-momentum-forma.json"] {
        let c = caso();
        let m = verdade();
        let doc = gravar(&c, fixture(nome));
        let id = doc.id.to_string();
        let a = abrir_impl(&c.conn, &c.occ, &c.ws, &id, &m).unwrap();
        assert_eq!(serde_json::to_value(&a.doc).unwrap(), serde_json::to_value(&doc).unwrap(), "{nome}");
        assert_eq!(a.doc.esquema, 1, "{nome}");
        assert_eq!(refazer_impl(&c.conn, &c.occ, &id, &m).unwrap(), Comparacao::Igual, "{nome}");
        let destaque = calculo::destaque(doc.resultado.as_ref().unwrap(), &modelo_do(&doc).unwrap());
        assert!(destaque.is_some(), "{nome}");
        // CONTRATO: ordem do dono de 27/11 (Veículo 1 e Veículo 2 na lista)
        assert_eq!(listar_impl(&c.conn, &c.occ).unwrap()[0].destaque, calculo::destaque_na_lista(&doc.modelo_id, destaque), "{nome}");
    }
}

// ------------------------------------------------------------------ L4: o croqui

/// Um vestígio de derrapagem como o Croqui o traça: a Bézier quadrática do `traceGeom` (controle a 2·bend do meio da
/// corda), 401 pontos, a 10 px/m; corda de `c_px` na horizontal e flecha `bend_px`.
fn derrapagem(croqui: Uuid, c_px: f64, bend_px: f64, medida: MedidaCroqui) -> PedidoLeitura {
    let ctl = (c_px / 2.0, -2.0 * bend_px);
    let pontos = (0..=400)
        .map(|i| {
            let t = f64::from(i) / 400.0;
            let u = 1.0 - t;
            PontoPx { x: 2.0 * u * t * ctl.0 + t * t * c_px, y: 2.0 * u * t * ctl.1 }
        })
        .collect();
    PedidoLeitura::Croqui(LeituraCroqui {
        croqui_id: croqui,
        objeto_id: "d1".into(),
        objeto_rotulo: "D1".into(),
        objeto_tipo: TipoObjetoCroqui::Vestigio,
        pontos,
        px_por_m: 10.0,
        marcas: None,
        medida,
    })
}

/// L4: a corda e a flecha lidas do vestígio de derrapagem pelo comando de leitura (a flecha com o texto da "Flecha
/// (M)" do inspetor: |bend|/px_por_m com 2 casas; 12,34 px → "1,23 m") → a guinada com a estação 1 do croqui (com a
/// incerteza do perito em torno do lido) e o μ da biblioteca → esquema 2, PDF com as linhas do croqui → Refazer =
/// Igual → o croqui muda → corda e flecha acusam "origem alterada" (`origem_desatualizada`) → "Ler de novo" com o
/// traçado novo (flecha 15 px) → o cálculo volta a atual e a velocidade cai com o raio menor.
#[test]
fn l4_corda_e_flecha_do_croqui() {
    let c = caso();
    let m = verdade();
    let cr = croqui(&c, uuid(CROQUI), c.occ, "{\"croqui\": \"local\"}");
    let ler = |p: &PedidoLeitura| ler_origem_impl(&c.conn, &c.occ, &c.ws, p, &m).unwrap();
    let corda = ler(&derrapagem(cr.id, 300.0, 12.34, MedidaCroqui::Corda));
    let flecha = ler(&derrapagem(cr.id, 300.0, 12.34, MedidaCroqui::Flecha));
    assert_eq!((corda.valor_texto.as_str(), flecha.valor_texto.as_str()), ("30,00", "1,23"));
    assert_eq!(flecha.valor_texto, formato::arredondar(12.34 / 10.0, 2));
    let (Distribuicao::Fixo { valor: vc }, Distribuicao::Fixo { valor: vm }) = (corda.distribuicao.clone(), flecha.distribuicao.clone()) else { panic!() };
    assert!(perto(vc, 30.0, 1e-12) && perto(vm, 1.234, 1e-9), "{vc} {vm}");
    // a flecha não se lê de outra entrada (só `m` da guinada) nem de frenagem
    let mu = da_biblioteca(&c, SILVA_FERNANDES, &m);
    let mut c0 = lida("c", 0, corda);
    c0.distribuicao = Distribuicao::Normal { media: vc, desvio: 0.05, min: None, max: None };
    let mut m0 = lida("m", 0, flecha);
    m0.distribuicao = Distribuicao::Normal { media: vm, desvio: 0.013, min: None, max: None };
    let a = novo(&c, guinada::ID, "Guinada no croqui", &m);
    let a = com(&c, &a, vec![lida("mu", 0, mu), fixo("e", 0, Unidade::RampaPct, 2.0), c0, m0, normal("c", 1, Unidade::M, 20.0, 0.05), normal("m", 1, Unidade::M, 0.6, 0.013)], &m);
    assert_eq!(a.doc.estado, EstadoCalculo::Calculado, "{:?}", a.doc.problemas);
    assert_eq!(a.doc.esquema, 2);
    assert_eq!(situacoes(&a), [("c", SituacaoOrigem::Atual), ("m", SituacaoOrigem::Atual)]);
    let r1 = 30.0 * 30.0 / (8.0 * 1.234) + 1.234 / 2.0;
    assert!(perto(saida(&a, "r", 0).central.v, r1, 1e-9), "{}", saida(&a, "r", 0).central.v);
    let v_antes = saida(&a, "v", 0).central.v;
    let (a, texto) = pdf_conferido(&c, &a, &m, "l4_croqui");
    assert!(texto.contains("flecha 1,23 m (ordenada média da corda de 30,00 m)") && texto.contains("corda 30,00 m (reta entre as pontas do traçado)"), "{texto}");
    assert!(texto.contains("origem conferida na emissão"), "{texto}");
    refaz_igual(&c, &a, &m);
    // o croqui muda
    std::fs::write(c.ws.join(&cr.relative_path), "{\"croqui\": \"redesenhado\"}").unwrap();
    let id = a.doc.id.to_string();
    let a = abrir_impl(&c.conn, &c.occ, &c.ws, &id, &m).unwrap();
    assert_eq!(situacoes(&a), [("c", SituacaoOrigem::Desatualizada), ("m", SituacaoOrigem::Desatualizada)]);
    assert_eq!(codigos(&a.avisos), [(codigo::ORIGEM_DESATUALIZADA, Some("c")), (codigo::ORIGEM_DESATUALIZADA, Some("m"))]);
    assert_eq!(erro_de(relatorio_impl(&c.conn, &c.occ, &c.ws, &id, &m, gerar_e_ler)), "validation error: ciencia: origem_desatualizada");
    // "Ler de novo": o traçado de agora (flecha 15 px), com a incerteza que estava
    let mut m0 = lida("m", 0, ler(&derrapagem(cr.id, 300.0, 15.0, MedidaCroqui::Flecha)));
    m0.distribuicao = Distribuicao::Normal { media: 1.5, desvio: 0.013, min: None, max: None };
    let mut c0n = lida("c", 0, ler(&derrapagem(cr.id, 300.0, 15.0, MedidaCroqui::Corda)));
    c0n.distribuicao = Distribuicao::Normal { media: 30.0, desvio: 0.05, min: None, max: None };
    let a = com(&c, &a, vec![c0n, m0], &m);
    assert_eq!(a.doc.estado, EstadoCalculo::Calculado, "{:?}", a.doc.problemas);
    assert_eq!(situacoes(&a), [("c", SituacaoOrigem::Atual), ("m", SituacaoOrigem::Atual)]);
    assert!(saida(&a, "v", 0).central.v < v_antes && perto(saida(&a, "r", 0).central.v, 30.0 * 30.0 / 12.0 + 0.75, 1e-9));
}

// ------------------------------------------------------------------ L5 e a guinada como origem

/// Uma guinada com o μ de Silva & Fernandes da biblioteca e duas estações com incerteza.
fn guinada_com_biblioteca(c: &Caso, m: &Meio, semente: u64) -> CalculoAberto {
    let mu = da_biblioteca(c, SILVA_FERNANDES, m);
    let a = novo(c, guinada::ID, "Guinada antes do impacto", m);
    let entradas = vec![lida("mu", 0, mu), normal("c", 0, Unidade::M, 30.0, 0.05), normal("m", 0, Unidade::M, 1.2, 0.013), normal("c", 1, Unidade::M, 20.0, 0.05), normal("m", 1, Unidade::M, 0.6, 0.013)];
    let a = com_semente(c, &a, entradas, semente, m);
    assert_eq!(a.doc.estado, EstadoCalculo::Calculado, "{:?}", a.doc.problemas);
    ciente_de_tudo(c, &a, m)
}

fn velocidade_de(c: &Caso, origem: &CalculoAberto, saida: &str, leitor: &CalculoAberto, para: &str, item: u32, m: &Meio) -> Result<EntradaLida> {
    let pede = PedidoLeitura::Calculo(LeituraCalculo { id: origem.doc.id, saida: saida.into(), item: 0, leitor: Some(leitor.doc.id), para: Some(RefEntrada { chave: para.into(), item }) });
    ler_origem_impl(&c.conn, &c.occ, &c.ws, &pede, m)
}

/// L5 e a guinada como origem: a `v` da guinada (μ da biblioteca) como `v_f` de uma frenagem anterior no mesmo
/// pavimento (o mesmo μ) → `grandeza_repetida`; como `v_s` do veículo 1 de um momentum alinhado. Os raios da guinada
/// e a `v_c` da curva não aparecem nas saídas oferecidas, e a leitura deles é recusada. A guinada muda (outra
/// flecha) → a frenagem e o momentum acusam `origem_desatualizada`.
#[test]
fn l5_guinada_como_origem_de_frenagem_e_momentum() {
    let c = caso();
    let m = verdade();
    let g = guinada_com_biblioteca(&c, &m, 20_261_131);
    // a frenagem antes da guinada: v_f = a velocidade no início da marca de guinada
    let f = novo(&c, frenagem::ID, "Frenagem antes da guinada", &m);
    let oferta = medidas_impl(&c.conn, &c.occ, &c.ws, &f.doc.id.to_string()).unwrap().calculos;
    let da_guinada: Vec<(&str, u32)> = oferta.iter().filter(|s| s.calculo_id == g.doc.id).map(|s| (s.saida.as_str(), s.item)).collect();
    assert_eq!(da_guinada, [("v", 0), ("v_e", 0), ("v_e", 1)]);
    let vf = lida("v_f", 0, velocidade_de(&c, &g, "v", &f, "v_f", 0, &m).unwrap());
    let mu = da_biblioteca(&c, SILVA_FERNANDES, &m);
    let f = com_semente(&c, &f, vec![normal("d", 0, Unidade::M, 18.0, 0.3), lida("mu", 0, mu), vf], 20_261_132, &m);
    assert_eq!(f.doc.estado, EstadoCalculo::Calculado, "{:?}", f.doc.problemas);
    assert!(tem(&f, codigo::GRANDEZA_REPETIDA), "{:?}", codigos_do(&f));
    let vg = saida(&g, "v", 0).central.v / 3.6;
    let esperado = 3.6 * (vg * vg + 2.0 * 9.81 * 0.85 * 18.0).sqrt();
    assert!(perto(saida(&f, "v", 0).central.v, esperado, 1e-9), "{} × {esperado}", saida(&f, "v", 0).central.v);
    // o raio não é origem
    assert_eq!(erro_de(velocidade_de(&c, &g, "r", &f, "v_f", 0, &m)), "validation error: procedencia_invalida: r");
    // o momentum alinhado com a velocidade de saída do veículo 1 vinda da guinada (marca de guinada pós-impacto)
    let mo = novo(&c, col::ID, "Traseira antes da guinada", &m);
    let vs = lida("v_s", 0, velocidade_de(&c, &g, "v", &mo, "v_s", 0, &m).unwrap());
    let mo = com_semente(&c, &mo, vec![fixo("m", 0, Unidade::Kg, 1200.0), vs, fixo("m", 1, Unidade::Kg, 1500.0), fixo("v_s", 1, Unidade::MS, 20.0)], 20_261_133, &m);
    assert_eq!(mo.doc.estado, EstadoCalculo::Calculado, "{:?}", mo.doc.problemas);
    assert_eq!(situacoes(&mo), [("v_s", SituacaoOrigem::Atual)]);
    // a curva não é origem: fora da oferta, leitura recusada
    let k = novo(&c, curva::ID, "Curva", &m);
    let mut cv = vec![normal("r", 0, Unidade::M, 100.0, 2.0)];
    cv.extend(pista(0.7, None, None));
    let k = com_semente(&c, &k, cv, 20_261_134, &m);
    assert_eq!(k.doc.estado, EstadoCalculo::Calculado, "{:?}", k.doc.problemas);
    let oferta = medidas_impl(&c.conn, &c.occ, &c.ws, &mo.doc.id.to_string()).unwrap().calculos;
    assert!(oferta.iter().all(|s| s.calculo_id != k.doc.id), "{oferta:?}");
    assert_eq!(erro_de(velocidade_de(&c, &k, "v_c", &mo, "v_s", 1, &m)), "validation error: procedencia_invalida: v_c");
    // a guinada muda: as duas leituras ficam desatualizadas
    let g2 = com_semente(&c, &g, vec![normal("m", 0, Unidade::M, 1.3, 0.013)], 20_261_131, &m);
    assert_eq!(g2.doc.estado, EstadoCalculo::Calculado, "{:?}", g2.doc.problemas);
    for (a, chave) in [(&f, "v_f"), (&mo, "v_s")] {
        let reaberto = abrir_impl(&c.conn, &c.occ, &c.ws, &a.doc.id.to_string(), &m).unwrap();
        assert!(situacoes(&reaberto).contains(&(chave, SituacaoOrigem::Desatualizada)), "{chave}: {:?}", situacoes(&reaberto));
        assert!(codigos(&reaberto.avisos).contains(&(codigo::ORIGEM_DESATUALIZADA, Some(chave))), "{chave}: {:?}", reaberto.avisos);
    }
}

// ------------------------------------------------------------------ avisos pelos comandos

/// Os avisos da guinada pelos comandos: flecha de 5 cm (e a mesma digitada em m no campo de cm: 0,05 cm) →
/// `flecha_pequena`; estações com raio que cresce (GG4) → `raios_nao_decrescem` na estação 2; uma estação só →
/// `uma_estacao`; corda de 10 m → `corda_curta`. Cada um no PDF com o texto do catálogo.
#[test]
fn avisos_da_guinada_pelos_comandos() {
    let c = caso();
    let m = verdade();
    let sem = |x: &str| x.split_whitespace().collect::<String>();
    // flecha pequena: 5 cm em 20 m de corda
    let a = novo(&c, guinada::ID, "Flecha pequena", &m);
    let mut e = pista(0.7, None, None);
    e.extend([fixo("c", 0, Unidade::M, 20.0), fixo("m", 0, Unidade::Cm, 5.0), fixo("c", 1, Unidade::M, 18.0), fixo("m", 1, Unidade::Cm, 4.0)]);
    let a = com(&c, &a, e, &m);
    assert_eq!(a.doc.estado, EstadoCalculo::Calculado, "{:?}", a.doc.problemas);
    let fp: Vec<_> = codigos_do(&a).into_iter().filter(|x| x.0 == codigo::FLECHA_PEQUENA).collect();
    assert_eq!(fp, [(codigo::FLECHA_PEQUENA.to_string(), Some("m".into()), Some(0)), (codigo::FLECHA_PEQUENA.to_string(), Some("m".into()), Some(1))]);
    assert_eq!(avisos::nivel(codigo::FLECHA_PEQUENA), Nivel::Pericial);
    let (a, texto) = pdf_conferido(&c, &a, &m, "flecha_pequena");
    assert!(sem(&texto).contains(&sem(avisos::texto_pdf(codigo::FLECHA_PEQUENA))));
    // 0,05 digitado no campo de cm (a flecha em m no campo errado): também acusa
    let b = com(&c, &a, vec![fixo("m", 0, Unidade::Cm, 50.0), fixo("m", 1, Unidade::Cm, 0.05)], &m);
    assert!(codigos_do(&b).iter().any(|x| x.0 == codigo::FLECHA_PEQUENA && x.2 == Some(1)) && !codigos_do(&b).iter().any(|x| x.0 == codigo::FLECHA_PEQUENA && x.2 == Some(0)), "{:?}", codigos_do(&b));
    // GG4: (20; 0,5) e (20; 0,4) → raios 100,25 → 125,2
    let g = novo(&c, guinada::ID, "Raios que crescem", &m);
    let mut e = pista(0.7, None, None);
    e.extend(estacoes(&[(20.0, 0.5), (20.0, 0.4)]));
    let g = com(&c, &g, e, &m);
    assert_eq!(g.doc.estado, EstadoCalculo::Calculado, "{:?}", g.doc.problemas);
    assert!(codigos_do(&g).contains(&(codigo::RAIOS_NAO_DECRESCEM.to_string(), Some("c".into()), Some(1))), "{:?}", codigos_do(&g));
    let (g, texto) = pdf_conferido(&c, &g, &m, "raios_nao_decrescem");
    assert!(sem(&texto).contains(&sem(avisos::texto_pdf(codigo::RAIOS_NAO_DECRESCEM))));
    // na ordem certa, não acusa
    let g = com(&c, &g, estacoes(&[(20.0, 0.4), (20.0, 0.5)]), &m);
    assert!(!tem(&g, codigo::RAIOS_NAO_DECRESCEM), "{:?}", codigos_do(&g));
    // uma estação só, de 10 m de corda
    let u = novo(&c, guinada::ID, "Uma estação", &m);
    let mut e = pista(0.7, None, None);
    e.extend(estacoes(&[(10.0, 0.3)]));
    let u = com(&c, &u, e, &m);
    assert!(tem(&u, codigo::UMA_ESTACAO) && codigos_do(&u).contains(&(codigo::CORDA_CURTA.to_string(), Some("c".into()), Some(0))), "{:?}", codigos_do(&u));
    let (_, texto) = pdf_conferido(&c, &u, &m, "uma_estacao");
    for cod in [codigo::UMA_ESTACAO, codigo::CORDA_CURTA] {
        assert!(sem(&texto).contains(&sem(avisos::texto_pdf(cod))), "{cod}");
    }
}
