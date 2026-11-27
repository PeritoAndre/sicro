// Ligações do fecho da F2 (contrato-f2, (l)): o modelo de evitabilidade pelos comandos, com a calculadora, a
// biblioteca e o gerador de PDF de verdade, num caso temporário. Filho de `reconstrucao_commands::testes`.

use super::*;
use crate::models::reconstrucao::{LeituraCroqui, MedidaCroqui, PontoPx, ProcBiblioteca, TipoObjetoCroqui, ENTRE_EIXOS_PADRAO_M};
use crate::reconstrucao::calculo::{lado_da_evitabilidade, LadoEvitabilidade, CONDICAO_EVITAVEL};
use crate::reconstrucao::modelo::Modelo as _;
use crate::reconstrucao::modelos::{evitabilidade, trechos};
use crate::reconstrucao::relatorio::testes::{aparece, nao_sai_t, textos_de_numero};

const SEMENTE: u64 = 20_261_127;
const SILVA_FERNANDES: &str = "atrito_asfalto_seco_automovel_silva_fernandes_2026";
const LERNER: &str = "tpr_surpresa_objeto_dia_lerner_1995";
const NAO_EXAMINA: &str =
    " A conta não examina o desvio da trajetória nem se, chegando mais tarde ao ponto de impacto, o veículo deixaria de encontrar a outra parte.";
const INCLUI_O_ZERO: &str = " O intervalo de abrangência de 95 % da margem inclui o zero: o resultado não permite afirmar que o veículo pararia, nem que não pararia, antes de alcançar o ponto de impacto.";

fn verdade() -> Meio<'static> {
    meio_com(biblioteca::biblioteca(), calculo::calcular)
}

fn ent(chave: &str, unidade: Unidade, distribuicao: Distribuicao, fonte: &str) -> EntradaVinculada {
    EntradaVinculada { chave: chave.into(), item: 0, unidade, distribuicao, procedencia: Procedencia::Informado(ProcInformado { fonte: fonte.into() }) }
}

fn fixo(chave: &str, unidade: Unidade, valor: f64) -> EntradaVinculada {
    ent(chave, unidade, Distribuicao::Fixo { valor }, "Silva & Fernandes 2026, Tabela 1")
}

fn lida(chave: &str, l: EntradaLida) -> EntradaVinculada {
    EntradaVinculada { chave: chave.into(), item: 0, unidade: l.unidade, distribuicao: l.distribuicao, procedencia: l.procedencia }
}

fn da_biblioteca(c: &Caso, id: &str, m: &Meio) -> EntradaLida {
    let l = ler_origem_impl(&c.conn, &c.occ, &c.ws, &PedidoLeitura::Biblioteca(LeituraBiblioteca { id: id.into() }), m).unwrap();
    let Procedencia::Biblioteca(ProcBiblioteca { entrada, versao }) = &l.procedencia else { panic!() };
    assert_eq!((entrada, versao.as_str()), (biblioteca::achar(id).unwrap(), biblioteca::biblioteca().versao.as_str()));
    l
}

/// Troca (ou acrescenta) as entradas pela chave e grava com a semente fixa.
fn com(c: &Caso, a: &CalculoAberto, novas: Vec<EntradaVinculada>, m: &Meio) -> CalculoAberto {
    let mut p = pedido_de(&a.doc);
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

fn novo(c: &Caso, modelo: &str, titulo: &str, m: &Meio) -> CalculoAberto {
    criar_impl(&c.conn, &c.occ, &c.ws, &PedidoCriar { modelo_id: modelo.into(), titulo: titulo.into() }, m).unwrap()
}

fn base(a: &CalculoAberto) -> &crate::models::reconstrucao::ResultadoCenario {
    &a.doc.resultado.as_ref().unwrap().cenarios[0]
}

fn saida<'a>(a: &'a CalculoAberto, chave: &str) -> &'a crate::models::reconstrucao::ResultadoSaida {
    base(a).saidas.iter().find(|s| s.chave == chave).unwrap()
}

fn perto(a: f64, b: f64, rel: f64) -> bool {
    (a - b).abs() <= rel * b.abs()
}

/// E1 e E2 pela conta fechada do contrato (c), na ordem das operações: (DNE, margem).
fn fechado(dr: f64, v_kmh: f64, t: f64, mu: f64) -> (f64, f64) {
    let v = v_kmh / 3.6;
    let a = 9.81 * (mu * 1.0 * 1.0 + 0.0);
    let dne = v * t + v * v / (2.0 * a);
    (dne, dr - dne)
}

/// Erro-padrão de um percentil do Monte Carlo (densidade pela normal de mesmo desvio), como em `m2_testes`.
fn erro_do_percentil(p: f64, n: f64, desvio: f64) -> f64 {
    let z: f64 = 1.959_963_984_540_054;
    let densidade = (-z * z / 2.0).exp() / (2.0 * std::f64::consts::PI).sqrt() / desvio;
    (p * (1.0 - p) / n).sqrt() / densidade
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
    assert!(todos.len() > 40, "{}", todos.len());
    for (caminho, t) in &todos {
        assert!(nao_sai_t(caminho, &a.doc) || aparece(&texto, t), "{caminho} = {t:?}");
    }
    // sem os espaços: a extração de texto põe um espaço onde a linha quebra depois de um travessão ("pneu– pavimento")
    let sem_espacos = |x: &str| x.split_whitespace().collect::<String>();
    assert!(sem_espacos(&texto).contains(&sem_espacos(&a.doc.resultado.as_ref().unwrap().conclusao)), "conclusão");
    if let Some(p) = std::env::var_os("FECHO_DESPEJO") {
        let p = PathBuf::from(p);
        std::fs::write(p.join(format!("{nome}.json")), serde_json::to_string_pretty(a.doc.resultado.as_ref().unwrap()).unwrap()).unwrap();
        std::fs::write(p.join(format!("{nome}.txt")), &texto).unwrap();
        std::fs::write(p.join(format!("{nome}.pdf")), &bytes).unwrap();
    }
    (a, texto)
}

/// Seção 1 do PDF da evitabilidade: a pergunta, o lado e a linha da probabilidade (R3-2) ou, sem incerteza, só a
/// margem (R3-3).
fn secao_1(texto: &str) -> &str {
    let ini = texto.find(" 1 Pergunta e conclusão ").unwrap();
    let fim = texto.find(" 2 Entradas ").unwrap();
    &texto[ini..fim]
}

fn rotulo_do_lado(l: LadoEvitabilidade) -> &'static str {
    match l {
        LadoEvitabilidade::Para => "Pararia antes do impacto",
        LadoEvitabilidade::NaoPara => "Não pararia antes do impacto",
        LadoEvitabilidade::Indefinido => "Inconclusivo",
    }
}

// ------------------------------------------------------------------ L1 e L3

/// L1: criar `evitabilidade_parada` (η, θ e g no padrão) → E1 fixo (Silva & Fernandes 2026: DR 38 m, 60 km/h, 1,0 s,
/// μ 0,85) → margem +4,677 m pela conta fechada, destaque "4,677 m" na lista, frase E-B "pararia antes de alcançar";
/// E6 (DR U(37; 39), t U(0,9; 1,1), μ a entrada de Silva & Fernandes da biblioteca) → "> 99 %", intervalo contra a
/// referência da abertura (|z| < 3) e os mesmos bits da fixture regravada pelo motor (L6); a 70 km/h, "< 1 %". L3: o
/// PDF de verdade de cada um, com o lado, a probabilidade e cada número. Refazer = Igual em todos.
#[test]
fn l1_l3_evitabilidade_pelos_comandos() {
    let c = caso();
    let m = verdade();
    let a = novo(&c, evitabilidade::ID, "Atropelamento", &m);
    let chaves: Vec<&str> = a.doc.entradas.iter().map(|e| e.chave.as_str()).collect();
    assert_eq!(chaves, ["eta", "theta", "g"]);
    assert_eq!(a.doc.estado, EstadoCalculo::Incompleto);
    let e1 = vec![fixo("dr", Unidade::M, 38.0), fixo("v_reg", Unidade::KmH, 60.0), fixo("t_pr", Unidade::S, 1.0), fixo("mu", Unidade::Adim, 0.85)];
    let a = com(&c, &a, e1, &m);
    assert_eq!(a.doc.estado, EstadoCalculo::Calculado, "{:?}", a.doc.problemas);
    let (dne, margem) = fechado(38.0, 60.0, 1.0, 0.85);
    assert!(perto(saida(&a, "dne").central.v, 33.323_006_402_7, 1e-12) && perto(dne, 33.323_006_402_7, 1e-12));
    assert_eq!(saida(&a, "margem").central.v.to_bits(), margem.to_bits());
    assert_eq!(saida(&a, "dr").central.v, 38.0);
    assert_eq!(listar_impl(&c.conn, &c.occ).unwrap()[0].destaque.as_deref(), Some("4,677 m"));
    let r = a.doc.resultado.as_ref().unwrap();
    assert!(r.conclusao.starts_with("Admitidos os valores do relatório de cálculo anexo, sem incerteza informada"), "{}", r.conclusao);
    assert!(r.conclusao.ends_with("em 4,677 m: na velocidade regulamentar, o veículo pararia antes de alcançar o ponto de impacto."), "{}", r.conclusao);
    let mem: Vec<&str> = base(&a).memoria.iter().map(|p| p.resultado.as_str()).collect();
    assert_eq!(&mem[mem.len() - 5..], ["8,3385 m/s²", "16,6667 m", "16,6563 m", "33,323 m", "4,677 m"]);
    let (a, texto) = pdf_conferido(&c, &a, &m, "l1_e1");
    let um = secao_1(&texto);
    assert!(um.contains("Seria evitável no limite da via? Pararia antes do impacto Margem (DR − DNE): 4,677 m"), "{um}");
    assert!(!um.contains("Probabilidade de parar"), "{um}");
    assert_eq!(refazer_impl(&c.conn, &c.occ, &a.doc.id.to_string(), &m).unwrap(), Comparacao::Igual);

    // E6: incerteza em três entradas; μ da biblioteca
    let mu = da_biblioteca(&c, SILVA_FERNANDES, &m);
    assert_eq!(mu.distribuicao, Distribuicao::Uniforme { min: 0.8, max: 0.9 });
    let e6 = |v_kmh: f64| {
        vec![
            ent("dr", Unidade::M, Distribuicao::Uniforme { min: 37.0, max: 39.0 }, "Fonte de teste, 2026, p. 1"),
            ent("v_reg", Unidade::KmH, Distribuicao::Fixo { valor: v_kmh }, "Placa no local (fonte de teste)"),
            ent("t_pr", Unidade::S, Distribuicao::Uniforme { min: 0.9, max: 1.1 }, "Fonte de teste, 2026, p. 1"),
            lida("mu", mu.clone()),
        ]
    };
    let fixture: CalculoDoc = fixture("f2-evitabilidade-forma.json");
    let mut atual = a;
    for (v_kmh, (lo, hi), p_texto, lado, nome) in [
        (60.0, (2.2689, 7.0497), "> 99 %", LadoEvitabilidade::Para, "l1_e6_60"),
        (70.0, (-6.9564, -1.3321), "< 1 %", LadoEvitabilidade::NaoPara, "l1_e6_70"),
    ] {
        let a = com(&c, &atual, e6(v_kmh), &m);
        assert_eq!(a.doc.estado, EstadoCalculo::Calculado, "{:?}", a.doc.problemas);
        assert_eq!(a.doc.config.n, N_PADRAO);
        let s = saida(&a, "margem");
        assert!(perto(s.central.v, fechado(38.0, v_kmh, 1.0, 0.85).1, 1e-12), "{}", s.central.v);
        let se = erro_do_percentil(0.025, 200_000.0, s.desvio.v) * 2_f64.sqrt();
        let (z_lo, z_hi) = ((s.percentis.p2_5.v - lo) / se, (s.percentis.p97_5.v - hi) / se);
        assert!(z_lo.abs() < 3.0 && z_hi.abs() < 3.0, "{v_kmh}: z {z_lo} e {z_hi}");
        let p = &base(&a).probabilidades[0];
        assert_eq!((p.chave.as_str(), p.texto.as_str(), lado_da_evitabilidade(p)), (CONDICAO_EVITAVEL, p_texto, lado));
        if v_kmh == 60.0 {
            // o comando dá os mesmos números da fixture (o mesmo documento, a mesma semente)
            let f = &fixture.resultado.as_ref().unwrap().cenarios[0];
            assert_eq!(base(&a).saidas, f.saidas);
            assert_eq!((base(&a).probabilidades.clone(), base(&a).viradas.clone()), (f.probabilidades.clone(), f.viradas.clone()));
            assert_eq!(listar_impl(&c.conn, &c.occ).unwrap()[0].destaque.as_deref(), Some("> 99 % · 4,7 m"));
        }
        let conclusao = &a.doc.resultado.as_ref().unwrap().conclusao;
        assert_eq!(conclusao.ends_with(NAO_EXAMINA), v_kmh == 70.0, "{conclusao}");
        let (a, texto) = pdf_conferido(&c, &a, &m, nome);
        let um = secao_1(&texto);
        let linha = format!("Seria evitável no limite da via? {} Probabilidade de parar antes do impacto, na velocidade regulamentar: {p_texto} (", rotulo_do_lado(lado));
        assert!(um.contains(&linha), "{um}");
        assert!(um.contains(&format!("Margem (DR − DNE): {} m, intervalo de abrangência de 95 % de {} m a {} m", s.central.t, s.percentis.p2_5.t, s.percentis.p97_5.t)), "{um}");
        for t in ["Monte Carlo · Distâncias (m)", "Ponto de virada", "A conta admite que, na velocidade regulamentar, o condutor perceberia", "A conta examina só se o veículo, na velocidade regulamentar, pararia"] {
            assert!(texto.contains(t), "{t}");
        }
        assert_eq!(refazer_impl(&c.conn, &c.occ, &a.doc.id.to_string(), &m).unwrap(), Comparacao::Igual);
        atual = a;
    }
}

// ------------------------------------------------------------------ L2

/// L2: o documento gravado pela F0 e um cálculo de trechos gravado pela F1 (`f1-gravado-trechos.json`: o GT1 com μ₁
/// incerto, resultado tirado do despejo da integração da F1, `adendos/f1/integracao-conferencia/despejo-etapa2`) num
/// caso → `abrir` igual → `refazer` = `igual`, com o destaque da lista igual ao do resultado gravado.
#[test]
fn l2_documentos_da_f0_e_da_f1_pelos_comandos() {
    for nome in ["f0-gravado-frenagem.json", "f1-gravado-trechos.json"] {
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

/// Gera `f1-gravado-trechos.json` (só com `FECHO_F1_RESULTADO=<despejo l1_gt1_incerto.json da F1>`): o GT1 com μ₁
/// U(0,65; 0,75) pelos comandos, como `fecho_f1::l1_l3_trechos_pelos_comandos`, cujo resultado tem de ser o que o
/// código da F1 gravou; o documento vai para a fixture com esse resultado.
#[test]
fn gera_fixture_f1_gravado_trechos() {
    let Some(caminho) = std::env::var_os("FECHO_F1_RESULTADO") else { return };
    let da_f1: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(caminho).unwrap()).unwrap();
    let c = caso();
    let m = verdade();
    let a = novo(&c, trechos::ID, "Caminhão", &m);
    let padrao = |chave: &str, item: u32| {
        let d = trechos::TrechosV1.descricao();
        let p = d.entradas.iter().find(|x| x.chave == chave).unwrap().padrao.clone().unwrap();
        EntradaVinculada { chave: chave.into(), item, unidade: p.unidade, distribuicao: p.distribuicao, procedencia: Procedencia::Padrao }
    };
    let gurgel = |chave: &str, item: u32, unidade: Unidade, distribuicao: Distribuicao| EntradaVinculada {
        chave: chave.into(),
        item,
        unidade,
        distribuicao,
        procedencia: Procedencia::Informado(ProcInformado { fonte: "Gurgel 2015, Fig. 5".into() }),
    };
    let mut p = pedido_de(&a.doc);
    p.entradas.extend([padrao("eta", 1), padrao("theta", 1)]);
    p.config.semente = 20_261_126;
    let a = salvar_impl(&c.conn, &c.occ, &c.ws, p, &m).unwrap();
    let mut p = pedido_de(&a.doc);
    p.entradas.retain(|x| x.chave != "v_f");
    p.entradas.extend([
        gurgel("v_f", 0, Unidade::KmH, Distribuicao::Fixo { valor: 50.0 }),
        gurgel("d", 0, Unidade::M, Distribuicao::Fixo { valor: 20.0 }),
        gurgel("mu", 0, Unidade::Adim, Distribuicao::Uniforme { min: 0.65, max: 0.75 }),
        gurgel("d", 1, Unidade::M, Distribuicao::Fixo { valor: 30.0 }),
        gurgel("mu", 1, Unidade::Adim, Distribuicao::Fixo { valor: 0.5 }),
    ]);
    let a = salvar_impl(&c.conn, &c.occ, &c.ws, p, &m).unwrap();
    let a = ciente_de_tudo(&c, &a, &m);
    assert_eq!(a.doc.estado, EstadoCalculo::Calculado, "{:?}", a.doc.problemas);
    assert_eq!(serde_json::to_value(a.doc.resultado.as_ref().unwrap()).unwrap(), da_f1, "o resultado de hoje não é o que a F1 gravou");
    let mut doc = a.doc.clone();
    doc.titulo = "Caminhão (gravado pela F1)".into();
    let arquivo = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/reconstrucao/f1-gravado-trechos.json");
    std::fs::write(arquivo, serde_json::to_string_pretty(&doc).unwrap() + "\n").unwrap();
}

// ------------------------------------------------------------------ L4

/// L4: o TPR de Lerner et al. 1995 e o μ de Silva & Fernandes pela leitura de biblioteca, na conta. No caso da fonte
/// (DR U(37; 39), 60 km/h) o TPR de Lerner (1,51 ± 0,39 s, normal truncada) deixa a margem com o zero dentro do
/// intervalo de 95 % (Q-F2-9: P ≈ 28 %): lado inconclusivo, a frase com as duas orações; a virada do TPR "na faixa".
#[test]
fn l4_biblioteca_na_conta_tpr_de_lerner() {
    let c = caso();
    let m = verdade();
    let tpr = da_biblioteca(&c, LERNER, &m);
    assert_eq!(tpr.distribuicao, Distribuicao::Normal { media: 1.51, desvio: 0.39, min: Some(0.145), max: Some(2.875) });
    let mu = da_biblioteca(&c, SILVA_FERNANDES, &m);
    let a = novo(&c, evitabilidade::ID, "Atropelamento com o TPR de Lerner", &m);
    let novas = vec![
        ent("dr", Unidade::M, Distribuicao::Uniforme { min: 37.0, max: 39.0 }, "Fonte de teste, 2026, p. 1"),
        ent("v_reg", Unidade::KmH, Distribuicao::Fixo { valor: 60.0 }, "Placa no local (fonte de teste)"),
        lida("t_pr", tpr),
        lida("mu", mu),
    ];
    let a = com(&c, &a, novas, &m);
    assert_eq!(a.doc.estado, EstadoCalculo::Calculado, "{:?}", a.doc.problemas);
    let p = base(&a).probabilidades[0].clone();
    assert_eq!(lado_da_evitabilidade(&p), LadoEvitabilidade::Indefinido);
    // referência por fora (conferência da integração): P ≈ 0,28; aqui só a faixa larga, o número vai à conferência
    assert!(p.p > 0.2 && p.p < 0.36, "{}", p.p);
    let s = saida(&a, "margem");
    assert!(s.percentis.p2_5.v < 0.0 && s.percentis.p97_5.v > 0.0);
    let conclusao = &a.doc.resultado.as_ref().unwrap().conclusao;
    assert!(conclusao.ends_with(&format!("{INCLUI_O_ZERO}{NAO_EXAMINA}")), "{conclusao}");
    let virada_t = base(&a).viradas.iter().find(|v| v.chave == "t_pr").unwrap();
    assert_eq!(virada_t.estado, EstadoVirada::NaFaixa);
    let (a, texto) = pdf_conferido(&c, &a, &m, "l4_lerner");
    assert!(secao_1(&texto).contains("Seria evitável no limite da via? Inconclusivo Probabilidade de parar antes do impacto"), "{texto}");
    for t in ["Surpresa · objeto na via · dia", "Lerner", "Asfalto seco · automóvel leve"] {
        assert!(texto.contains(t), "{t}");
    }
    assert_eq!(refazer_impl(&c.conn, &c.occ, &a.doc.id.to_string(), &m).unwrap(), Comparacao::Igual);
}

// ------------------------------------------------------------------ ponta a ponta

fn leitura(croqui: Uuid, id: &str, tipo: TipoObjetoCroqui, pontos: Vec<PontoPx>, marcas: Option<u32>, medida: MedidaCroqui) -> PedidoLeitura {
    PedidoLeitura::Croqui(LeituraCroqui { croqui_id: croqui, objeto_id: id.into(), objeto_rotulo: id.to_uppercase(), objeto_tipo: tipo, pontos, px_por_m: 10.0, marcas, medida })
}

/// Ponta a ponta do integrador: frenagem (marca de 4 rodas lida do croqui, descontado o entre-eixos; μ de Silva &
/// Fernandes da biblioteca) → evitabilidade no mesmo caso, com a DR traçada no mesmo croqui (posição na percepção →
/// ponto de impacto) e o MESMO μ da biblioteca (a forma que o contrato fechou, M-F2-4: nenhuma entrada vem de outro
/// cálculo; a velocidade apurada não entra) → DR, DNE, margem, probabilidade e viradas → PDF → Refazer = Igual →
/// o croqui muda → os dois cálculos acusam a origem desatualizada.
#[test]
fn ponta_a_ponta_frenagem_e_evitabilidade_no_mesmo_croqui() {
    let c = caso();
    let m = verdade();
    let cr = croqui(&c, uuid(CROQUI), c.occ, "{\"croqui\": \"local\"}");
    let ler = |p: &PedidoLeitura| ler_origem_impl(&c.conn, &c.occ, &c.ws, p, &m).unwrap();
    let marca = vec![PontoPx { x: 0.0, y: 0.0 }, PontoPx { x: 60.0, y: 80.0 }, PontoPx { x: 140.0, y: 140.0 }, PontoPx { x: 240.0, y: 140.0 }];
    let d = ler(&leitura(cr.id, "f1", TipoObjetoCroqui::Vestigio, marca, Some(4), MedidaCroqui::Descontado { entre_eixos_m: ENTRE_EIXOS_PADRAO_M, padrao: true }));
    assert_eq!(d.distribuicao, Distribuicao::Fixo { valor: 30.0 - ENTRE_EIXOS_PADRAO_M });
    let mu = da_biblioteca(&c, SILVA_FERNANDES, &m);
    // frenagem: v da marca
    let f = novo(&c, frenagem::ID, "Velocidade pela marca", &m);
    let mut d_incerto = lida("d", d);
    d_incerto.distribuicao = Distribuicao::Normal { media: 30.0 - ENTRE_EIXOS_PADRAO_M, desvio: 0.3, min: None, max: None };
    let f = com(&c, &f, vec![d_incerto, lida("mu", mu.clone())], &m);
    assert_eq!(f.doc.estado, EstadoCalculo::Calculado, "{:?}", f.doc.problemas);
    let v0 = saida(&f, "v").central.v;
    assert!(perto(v0, 3.6 * (2.0 * 9.81 * 0.85 * 27.4_f64).sqrt(), 1e-12), "{v0}");
    // evitabilidade: DR traçada de 38 m (380 px a 10 px/m) no mesmo croqui
    let dr = ler(&leitura(cr.id, "dr", TipoObjetoCroqui::Linha, vec![PontoPx { x: 0.0, y: 300.0 }, PontoPx { x: 380.0, y: 300.0 }], None, MedidaCroqui::Tracado));
    assert_eq!(dr.distribuicao, Distribuicao::Fixo { valor: 38.0 });
    let mut dr = lida("dr", dr);
    dr.distribuicao = Distribuicao::Uniforme { min: 37.0, max: 39.0 };
    let e = novo(&c, evitabilidade::ID, "Seria evitável a 60?", &m);
    let novas = vec![
        dr,
        ent("v_reg", Unidade::KmH, Distribuicao::Fixo { valor: 60.0 }, "Placa R-19 no local"),
        ent("t_pr", Unidade::S, Distribuicao::Uniforme { min: 0.9, max: 1.1 }, "Silva & Fernandes 2026, Tabela 1"),
        lida("mu", mu),
    ];
    let e = com(&c, &e, novas, &m);
    assert_eq!(e.doc.estado, EstadoCalculo::Calculado, "{:?}", e.doc.problemas);
    assert_eq!(situacoes(&e), [("dr", SituacaoOrigem::Atual)]);
    let (dne, margem) = fechado(38.0, 60.0, 1.0, 0.85);
    assert!(perto(saida(&e, "dne").central.v, dne, 1e-12) && perto(saida(&e, "margem").central.v, margem, 1e-12));
    assert_eq!(saida(&e, "dr").central.v, 38.0);
    let p = &base(&e).probabilidades[0];
    assert_eq!((p.texto.as_str(), lado_da_evitabilidade(p)), ("> 99 %", LadoEvitabilidade::Para));
    let viradas: Vec<(&str, EstadoVirada)> = base(&e).viradas.iter().map(|v| (v.chave.as_str(), v.estado)).collect();
    assert_eq!(viradas.len(), 7);
    assert_eq!(viradas[6], ("g", EstadoVirada::NaoVira));
    let (e, texto) = pdf_conferido(&c, &e, &m, "ponta_a_ponta");
    assert!(texto.contains("origem conferida na emissão"), "{texto}");
    assert!(secao_1(&texto).contains("Pararia antes do impacto Probabilidade de parar antes do impacto, na velocidade regulamentar: > 99 % (200.000 de 200.000 iterações)"));
    assert_eq!(refazer_impl(&c.conn, &c.occ, &e.doc.id.to_string(), &m).unwrap(), Comparacao::Igual);
    // o croqui muda: as duas leituras ficam desatualizadas, com o aviso pericial
    std::fs::write(c.ws.join(&cr.relative_path), "outro desenho").unwrap();
    for (a, chave) in [(&e, "dr"), (&f, "d")] {
        let reaberto = abrir_impl(&c.conn, &c.occ, &c.ws, &a.doc.id.to_string(), &m).unwrap();
        assert_eq!(situacoes(&reaberto), [(chave, SituacaoOrigem::Desatualizada)]);
        assert_eq!(codigos(&reaberto.avisos), [(codigo::ORIGEM_DESATUALIZADA, Some(chave))]);
    }
}
