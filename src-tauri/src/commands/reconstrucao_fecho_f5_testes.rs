// Ligações do fecho da F5 (contrato-f5, (o)): a energia de deformação e o ΔV pelos comandos, com a calculadora, a
// biblioteca e o gerador de PDF de verdade, num caso temporário; e as pendências do fecho que passam pelos comandos.
// Filho de `reconstrucao_commands::testes`.

use super::*;
use crate::reconstrucao::modelos::{delta_v as dv, momentum_colinear as col, momentum_plano as pl};

fn verdade() -> Meio<'static> {
    meio_com(biblioteca::biblioteca(), calculo::calcular)
}

fn linha<'a>(l: &'a [ResumoCalculo], id: &Uuid) -> &'a ResumoCalculo {
    l.iter().find(|r| r.id == *id).unwrap()
}

fn coluna_gravada(c: &Caso, id: &Uuid) -> Option<String> {
    c.conn.query_row("SELECT destaque FROM reconstrucao_calculos WHERE id = ?1", [id.to_string()], |r| r.get(0)).unwrap()
}

// ------------------------------------------------------------------ pendência 1

/// Pendência 1 (ordem do dono de 27/11): na lista, "Veículo 1" e "Veículo 2" por extenso junto de cada número, no
/// momentum em ângulo (uma linha gravada pela F3: a coluna do banco tem o texto antigo) e no ΔV ("ΔV Veículo 1 … ·
/// Veículo 2 …"). A coluna gravada não muda (é o texto de `calculo::destaque`, o mesmo que vai ao PDF: os hashes da
/// F3 seguem em `relatorio::testes`); o documento da F3 refaz Igual. O alinhado e os de uma principal não mudam.
#[test]
fn p1_veiculo_1_e_veiculo_2_na_lista() {
    let c = caso();
    let m = verdade();
    let f3 = gravar(&c, fixture("f3-momentum-forma.json"));
    let antigo = calculo::destaque(f3.resultado.as_ref().unwrap(), &modelo_do(&f3).unwrap()).unwrap();
    assert_eq!(antigo, "108,6 km/h · 65,7 km/h");
    assert_eq!(coluna_gravada(&c, &f3.id).as_deref(), Some(antigo.as_str()));
    let dvd = pelo_comando(&c, &fixture("f5-delta-v-forma.json"), &m).doc;
    let l = listar_impl(&c.conn, &c.occ).unwrap();
    assert_eq!(linha(&l, &f3.id).destaque.as_deref(), Some("Veículo 1 108,6 km/h · Veículo 2 65,7 km/h"));
    let s = |k: usize| calculo::cenario_base(dvd.resultado.as_ref().unwrap()).unwrap().saidas.iter().filter(|s| s.chave == "dv").nth(k).unwrap().central.t.clone();
    assert_eq!(linha(&l, &dvd.id).destaque, Some(format!("ΔV Veículo 1 {} km/h · Veículo 2 {} km/h", s(0), s(1))));
    // o gravado segue o de antes; o da tela de listar com estado é o mesmo
    assert_eq!(coluna_gravada(&c, &f3.id).as_deref(), Some(antigo.as_str()));
    assert_eq!(coluna_gravada(&c, &dvd.id), Some(format!("ΔV {} km/h · {} km/h", s(0), s(1))));
    let e = listar_com_estado_impl(&c.conn, &c.occ, &c.ws).unwrap();
    assert_eq!(linha(&e, &f3.id).destaque, linha(&l, &f3.id).destaque);
    assert_eq!(refazer_impl(&c.conn, &c.occ, &f3.id.to_string(), &m).unwrap(), Comparacao::Igual);
    // os outros modelos e textos que não são de duas partes ficam como gravados
    for (id, t) in [
        (col::ID, "99,26 km/h"),
        (col::ID, "99,3 km/h · 96,0–102,4"),
        ("frenagem_trecho_unico", "91,0 km/h · 84,9–97,1"),
        (crate::reconstrucao::modelos::energia::ID, "EBS 42,6 km/h · 41,8–43,8"),
        (pl::ID, "Veículo 1 108,6 km/h · Veículo 2 65,7 km/h · 1"),
        (dv::ID, "36,2 km/h · 34,9 km/h"),
    ] {
        assert_eq!(calculo::destaque_na_lista(id, Some(t.into())).as_deref(), Some(t), "{id}: {t}");
    }
    assert_eq!(calculo::destaque_na_lista(pl::ID, None), None);
    for t in ["V1", "V2", "…"] {
        assert!(!linha(&l, &f3.id).destaque.as_ref().unwrap().contains(t));
    }
}

/// Um cálculo novo do modelo do documento, com as entradas e a configuração dele, pelos comandos.
fn pelo_comando(c: &Caso, doc: &CalculoDoc, m: &Meio) -> CalculoAberto {
    let a = criar_impl(&c.conn, &c.occ, &c.ws, &PedidoCriar { modelo_id: doc.modelo_id.clone(), titulo: doc.titulo.clone() }, m).unwrap();
    let mut p = pedido_de(&a.doc);
    p.entradas = doc.entradas.clone();
    p.config = doc.config.clone();
    let a = salvar_impl(&c.conn, &c.occ, &c.ws, p, m).unwrap();
    assert_eq!(a.doc.estado, EstadoCalculo::Calculado, "{}: {:?}", doc.titulo, a.doc.problemas);
    a
}

// ------------------------------------------------------------------ ajudantes da energia e do ΔV

use crate::models::reconstrucao::{Condicao, LeituraCalculo, Operador, RefEntrada};
use crate::reconstrucao::conclusao;
use crate::reconstrucao::modelos::energia;

fn salvar_com(c: &Caso, a: &CalculoAberto, entradas: Vec<EntradaVinculada>, semente: u64, ciencias: Vec<Ciencia>, m: &Meio) -> CalculoAberto {
    let mut p = pedido_de(&a.doc);
    p.entradas = entradas;
    p.config.semente = semente;
    p.ciencias = ciencias;
    salvar_impl(&c.conn, &c.occ, &c.ws, p, m).unwrap()
}

/// Ciente nos periciais do próprio resultado (a rigidez sem incerteza): sem isso a cópia da origem é `origem_invalida`.
fn ciente(c: &Caso, a: &CalculoAberto, m: &Meio) -> CalculoAberto {
    let mut ciencias = a.doc.ciencias.clone();
    let do_resultado = a.doc.resultado.iter().flat_map(|r| r.avisos.iter());
    for x in do_resultado.chain(a.avisos.iter()).filter(|x| x.nivel == Nivel::Pericial && x.origem.is_none()) {
        if !calculo::ciente(x, &ciencias) {
            ciencias.push(Ciencia { codigo: x.codigo.clone(), chave: x.chave.clone(), item: x.item, n: x.n, ciente_em: String::new() });
        }
    }
    // sem ciência nova não grava (gravar sobe a revisão e deixaria desatualizado quem leu este cálculo)
    if ciencias.len() == a.doc.ciencias.len() {
        return abrir_impl(&c.conn, &c.occ, &c.ws, &a.doc.id.to_string(), m).unwrap();
    }
    salvar_com(c, a, a.doc.entradas.clone(), a.doc.config.semente, ciencias, m)
}

/// Um cálculo de energia com as entradas de uma fixture da F5 (trocadas as de `troca`), com ciência.
fn energia_de(c: &Caso, nome: &str, titulo: &str, semente: u64, troca: Vec<EntradaVinculada>, m: &Meio) -> CalculoAberto {
    let f: CalculoDoc = fixture(nome);
    let a = criar_impl(&c.conn, &c.occ, &c.ws, &PedidoCriar { modelo_id: f.modelo_id.clone(), titulo: titulo.into() }, m).unwrap();
    let mut entradas = f.entradas.clone();
    for e in troca {
        entradas.retain(|x| (x.chave.as_str(), x.item) != (e.chave.as_str(), e.item));
        entradas.push(e);
    }
    let a = salvar_com(c, &a, entradas, semente, vec![], m);
    assert_eq!(a.doc.estado, EstadoCalculo::Calculado, "{nome}: {:?}", a.doc.problemas);
    ciente(c, &a, m)
}

fn energia_lida(c: &Caso, origem: &CalculoAberto, leitor: &CalculoAberto, item: u32, m: &Meio) -> EntradaVinculada {
    let pede = PedidoLeitura::Calculo(LeituraCalculo { id: origem.doc.id, saida: energia::SAIDA_E.into(), item: 0, leitor: Some(leitor.doc.id), para: Some(RefEntrada { chave: "e".into(), item }) });
    let l = ler_origem_impl(&c.conn, &c.occ, &c.ws, &pede, m).unwrap();
    EntradaVinculada { chave: "e".into(), item, unidade: l.unidade, distribuicao: l.distribuicao, procedencia: l.procedencia }
}

fn inf(chave: &str, item: u32, unidade: Unidade, distribuicao: Distribuicao) -> EntradaVinculada {
    EntradaVinculada { chave: chave.into(), item, unidade, distribuicao, procedencia: Procedencia::Informado(ProcInformado { fonte: "Fonte de teste".into() }) }
}

fn massa(item: u32, kg: f64) -> EntradaVinculada {
    inf("m", item, Unidade::Kg, Distribuicao::Normal { media: kg, desvio: 20.0, min: None, max: None })
}

fn energia_informada(item: u32, kj: f64) -> EntradaVinculada {
    inf("e", item, Unidade::Kj, Distribuicao::Normal { media: kj, desvio: 4.0, min: None, max: None })
}

/// Um ΔV novo com as entradas dadas (e₁, m₁, e₂, m₂).
fn delta_v(c: &Caso, titulo: &str, entradas: impl FnOnce(&CalculoAberto) -> Vec<EntradaVinculada>, semente: u64, m: &Meio) -> CalculoAberto {
    let d = criar_impl(&c.conn, &c.occ, &c.ws, &PedidoCriar { modelo_id: dv::ID.into(), titulo: titulo.into() }, m).unwrap();
    let e = entradas(&d);
    let d = salvar_com(c, &d, e, semente, vec![], m);
    assert_eq!(d.doc.estado, EstadoCalculo::Calculado, "{titulo}: {:?}", d.doc.problemas);
    d
}

fn conclusao_de(a: &CalculoAberto) -> &str {
    &a.doc.resultado.as_ref().unwrap().conclusao
}

// ------------------------------------------------------------------ pendência 2

/// Pendência 2: a última oração da frase do ΔV pela origem das duas energias. As duas de cálculo com A e B dados → "A e
/// B, tomados como exatos"; uma pelo ensaio → "o que os cálculos de energia tomaram como exato (…)"; as duas informadas
/// → só "o erro do próprio método"; uma de A e B dados e a outra informada → a dos A e B dados (decisão do orquestrador).
#[test]
fn p2_a_oracao_final_do_delta_v_pela_origem() {
    let c = caso();
    let m = verdade();
    let dados_1 = energia_de(&c, "f5-energia-forma.json", "Energia 1 (A e B)", 20_261_301, vec![], &m);
    let dados_2 = energia_de(&c, "f5-energia-forma.json", "Energia 2 (A e B)", 20_261_302, vec![], &m);
    let ensaio = energia_de(&c, "f5-energia-ensaio-forma.json", "Energia (ensaio)", 20_261_303, vec![], &m);
    let casos: Vec<(&str, Box<dyn Fn(&CalculoAberto) -> Vec<EntradaVinculada>>, &str)> = vec![
        ("dados × dados", Box::new(|d| vec![energia_lida(&c, &dados_1, d, 0, &m), massa(0, 1300.0), energia_lida(&c, &dados_2, d, 1, &m), massa(1, 1300.0)]), conclusao::RESULTADOS_SEM_RIGIDEZ),
        ("ensaio × dados", Box::new(|d| vec![energia_lida(&c, &ensaio, d, 0, &m), massa(0, 1250.0), energia_lida(&c, &dados_1, d, 1, &m), massa(1, 1300.0)]), conclusao::RESULTADOS_SEM_RIGIDEZ_NEM_ENSAIO),
        ("informadas", Box::new(|_| vec![energia_informada(0, 87.6), massa(0, 1250.0), energia_informada(1, 36.7), massa(1, 1300.0)]), conclusao::RESULTADOS_SO_METODO),
        ("dados × informada", Box::new(|d| vec![energia_lida(&c, &dados_1, d, 0, &m), massa(0, 1300.0), energia_informada(1, 87.6), massa(1, 1250.0)]), conclusao::RESULTADOS_SEM_RIGIDEZ),
    ];
    for (k, (nome, entradas, oracao)) in casos.into_iter().enumerate() {
        let d = delta_v(&c, nome, entradas, 20_261_310 + k as u64, &m);
        assert!(conclusao_de(&d).ends_with(oracao), "{nome}: {}", conclusao_de(&d));
        for outra in [conclusao::RESULTADOS_SEM_RIGIDEZ, conclusao::RESULTADOS_SEM_RIGIDEZ_NEM_ENSAIO, conclusao::RESULTADOS_SO_METODO].into_iter().filter(|o| o != &oracao) {
            assert!(!conclusao_de(&d).contains(outra), "{nome}");
        }
        assert!(!conclusao_de(&d).contains("coeficientes de rigidez tomados como exatos nos cálculos de energia"), "{nome}");
    }
    assert_eq!(conclusao::RESULTADOS_SEM_RIGIDEZ, " Os resultados não incluem a incerteza dos coeficientes de rigidez A e B, tomados como exatos, nem o erro do próprio método.");
    assert_eq!(
        conclusao::RESULTADOS_SEM_RIGIDEZ_NEM_ENSAIO,
        " Os resultados não incluem a incerteza do que os cálculos de energia tomaram como exato (os coeficientes de rigidez A e B ou os dados do ensaio de barreira), nem o erro do próprio método."
    );
    assert_eq!(conclusao::RESULTADOS_SO_METODO, " Os resultados não incluem o erro do próprio método.");
}

// ------------------------------------------------------------------ pendência 3

fn avisos_de(a: &CalculoAberto, cod: &str) -> Vec<(Option<String>, Option<u32>)> {
    a.doc.resultado.as_ref().unwrap().avisos.iter().filter(|x| x.codigo == cod).map(|x| (x.chave.clone(), x.item)).collect()
}

/// Pendência 3: aviso pericial `massa_difere_da_origem` (caso central, mais de 0,1 %) em cada veículo cuja energia vem
/// de um cálculo de energia e cuja massa no ΔV difere da massa daquele cálculo. Massas iguais: nada; 1330 contra 1250
/// kg: só nesse veículo; linhas trocadas: nos dois; energia informada: nada. O texto fechado vai ao PDF.
#[test]
fn p3_massa_diferente_da_do_calculo_de_energia() {
    let c = caso();
    let m = verdade();
    // veículo 1 pelo ensaio (1250 kg na fixture); veículo 2 com A e B dados (1300 kg)
    let e1 = energia_de(&c, "f5-energia-ensaio-forma.json", "Energia do veículo 1", 20_261_321, vec![], &m);
    let e2 = energia_de(&c, "f5-energia-forma.json", "Energia do veículo 2", 20_261_322, vec![], &m);
    let cod = codigo::MASSA_DIFERE_DA_ORIGEM;
    let iguais = delta_v(&c, "iguais", |d| vec![energia_lida(&c, &e1, d, 0, &m), massa(0, 1250.0), energia_lida(&c, &e2, d, 1, &m), massa(1, 1300.0)], 20_261_331, &m);
    assert_eq!(avisos_de(&iguais, cod), []);
    // 0,1 % não acusa (1251,25 kg); um pouco acima acusa
    let limite = delta_v(&c, "no limite", |d| vec![energia_lida(&c, &e1, d, 0, &m), massa(0, 1251.25), energia_lida(&c, &e2, d, 1, &m), massa(1, 1300.0)], 20_261_332, &m);
    assert_eq!(avisos_de(&limite, cod), []);
    let um = delta_v(&c, "1330 × 1250", |d| vec![energia_lida(&c, &e1, d, 0, &m), massa(0, 1330.0), energia_lida(&c, &e2, d, 1, &m), massa(1, 1300.0)], 20_261_333, &m);
    assert_eq!(avisos_de(&um, cod), [(Some("m".to_string()), Some(0))]);
    let trocadas = delta_v(&c, "trocadas", |d| vec![energia_lida(&c, &e2, d, 0, &m), massa(0, 1250.0), energia_lida(&c, &e1, d, 1, &m), massa(1, 1300.0)], 20_261_334, &m);
    assert_eq!(avisos_de(&trocadas, cod), [(Some("m".to_string()), Some(0)), (Some("m".to_string()), Some(1))]);
    let informadas = delta_v(&c, "informadas", |_| vec![energia_informada(0, 87.6), massa(0, 1330.0), energia_informada(1, 36.7), massa(1, 900.0)], 20_261_335, &m);
    assert_eq!(avisos_de(&informadas, cod), []);
    assert_eq!(avisos::nivel(cod), Nivel::Pericial);
    assert_eq!(avisos::mensagem(cod), "Massa diferente da do cálculo de energia");
    assert_eq!(
        avisos::texto_pdf(cod),
        "A massa do veículo neste cálculo difere da massa usada no cálculo de energia de origem; a variação de velocidade de cada veículo depende da massa atribuída a ele."
    );
    // no PDF (com ciência), o texto fechado
    let um = ciente(&c, &um, &m);
    let (_, t) = pdf(&c, &um, &m);
    assert!(sem_espacos(&t).contains(&sem_espacos(avisos::texto_pdf(cod))), "{t}");
}

thread_local! {
    static TEXTO_DO_PDF: std::cell::RefCell<String> = const { std::cell::RefCell::new(String::new()) };
}

fn gerar_e_ler(a: &CalculoAberto, m: &DescricaoModelo, i: &Identificacao, momento: DateTime<Utc>) -> Result<Saida> {
    let t = relatorio::texto_do_pdf(a, m, i, momento)?;
    TEXTO_DO_PDF.with(|x| *x.borrow_mut() = t);
    relatorio::gerar(a, m, i, momento)
}

/// O PDF de verdade pelo comando (PDF/A-2b + PDF/UA-1 sem aviso; com ciência nos periciais): os bytes e o texto.
fn pdf(c: &Caso, a: &CalculoAberto, m: &Meio) -> (Vec<u8>, String) {
    let a = ciente(c, a, m);
    let r = relatorio_impl(&c.conn, &c.occ, &c.ws, &a.doc.id.to_string(), m, gerar_e_ler).unwrap();
    assert!(r.avisos.is_empty(), "PDF/A ou PDF/UA recusado: {:?}", r.avisos);
    let bytes = std::fs::read(r.relativo.split('/').fold(c.ws.clone(), |p, x| p.join(x))).unwrap();
    assert!(bytes.starts_with(b"%PDF") && r.sha256 == sha256_bytes(&bytes));
    (bytes, TEXTO_DO_PDF.with(|x| x.borrow().clone()))
}

fn sem_espacos(x: &str) -> String {
    x.split_whitespace().collect()
}

// ------------------------------------------------------------------ pendência 4

/// Pendência 4: a ressalva `rigidez_da_frota` com um texto verdadeiro para a Tab. 1 (anos 1970, a fonte não dá b₀) e
/// para a Tab. 3 (1970–84; b₀ de 5 mph na frente e na traseira, 2½ mph na lateral pela p. 54): sem "1970 a 1984" e
/// sem "admitida em 5 mph"; a entrada da biblioteca (observação, no PDF) diz a tabela, os anos e o b₀.
#[test]
fn p4_ressalva_da_frota_verdadeira_para_as_duas_tabelas() {
    let cod = codigo::RIGIDEZ_DA_FROTA;
    assert_eq!(avisos::mensagem(cod), "Coeficientes de veículos americanos antigos");
    assert_eq!(
        avisos::texto_pdf(cod),
        "Os coeficientes A e B de tabela são médias por classe de entre-eixos de ensaios de veículos americanos das décadas de 1970 e 1980 (Hicks, 1993, p. 54, 57 e 58). A entrada escolhida na biblioteca diz a tabela, os anos e a velocidade sem deformação permanente (b₀) admitida, quando a fonte os informa. Nas tabelas de pesquisa, A e B foram promediados em separado: \"there is no particular technical basis for averaging them independently\" (Hicks, 1993, p. 54). Não representam a frota atual nem a brasileira, e a média da classe esconde a dispersão entre modelos."
    );
    for t in [avisos::mensagem(cod), avisos::texto_pdf(cod)] {
        assert!(!t.contains("1970 a 1984") && !t.contains("5 mph"), "{t}");
    }
    // o que o texto promete: a observação de cada entrada de rigidez diz o b₀ (ou que a fonte não o dá) e os anos
    for e in biblioteca::biblioteca().entradas.iter().filter(|e| e.grandeza == "rigidez_a" || e.grandeza == "rigidez_b") {
        let o = &e.observacao;
        assert!(o.contains("b₀"), "{}", e.id);
        assert!(o.contains("1970"), "{}", e.id);
        if e.id.starts_with("hicks1993_t1_") {
            assert!(o.contains("b₀ não informado na fonte"), "{}", e.id);
        }
        if e.id.starts_with("hicks1993_t3_lateral") {
            assert!(o.contains("2½ mph"), "{}", e.id);
        }
    }
}

// ------------------------------------------------------------------ pendência 5

/// Pendência 5: o motor recusa condição (limite) nos três modelos da F5 (`config_invalida`, como na evitabilidade),
/// por qualquer caminho (validar e o comando de salvar); o momentum da F3 e a frenagem seguem aceitando.
#[test]
fn p5_sem_condicao_nos_modelos_da_f5() {
    let c = caso();
    let m = verdade();
    let ctx = calculo::Contexto { biblioteca: biblioteca::biblioteca(), versao_sicro: "teste" };
    let cond = |saida: &str| Condicao { chave: "limite_do_teste".into(), saida: saida.into(), item: 0, operador: Operador::Maior, valor: 30.0, unidade: Unidade::KmH };
    let problemas = |d: &CalculoDoc| {
        let p = calculo::PedidoCalculo { modelo_id: &d.modelo_id, modelo_versao: d.modelo_versao, entradas: &d.entradas, cenarios: &d.cenarios, config: &d.config };
        calculo::validar(&p, &ctx).into_iter().map(|a| a.codigo).collect::<Vec<_>>()
    };
    for (nome, saida) in [("f5-energia-forma.json", "ebs"), ("f5-energia-ensaio-forma.json", "ebs"), ("f5-delta-v-forma.json", "dv")] {
        let mut d: CalculoDoc = fixture(nome);
        assert!(!problemas(&d).contains(&codigo::CONFIG_INVALIDA.to_string()), "{nome}");
        d.config.condicoes.push(cond(saida));
        assert!(problemas(&d).contains(&codigo::CONFIG_INVALIDA.to_string()), "{nome}");
        // pelo comando: o cálculo sai inválido, com o erro
        let a = criar_impl(&c.conn, &c.occ, &c.ws, &PedidoCriar { modelo_id: d.modelo_id.clone(), titulo: nome.into() }, &m).unwrap();
        let mut p = pedido_de(&a.doc);
        p.entradas = d.entradas.clone();
        p.config = d.config.clone();
        let a = salvar_impl(&c.conn, &c.occ, &c.ws, p, &m).unwrap();
        assert_eq!(a.doc.estado, EstadoCalculo::Invalido, "{nome}");
        assert!(a.doc.problemas.iter().any(|x| x.codigo == codigo::CONFIG_INVALIDA), "{nome}");
    }
    for (nome, saida) in [("f3-momentum-forma.json", "v"), ("calculo-forma.json", "v")] {
        let mut d: CalculoDoc = fixture(nome);
        d.config.condicoes.push(cond(saida));
        assert!(!problemas(&d).contains(&codigo::CONFIG_INVALIDA.to_string()), "{nome}: {:?}", problemas(&d));
    }
}

// ------------------------------------------------------------------ pendência 7b

/// Pendência 7b: a EBS é a de um choque contra barreira rígida e fixa na face danificada (não "de frente": o dano pode
/// ser lateral ou traseiro), na frase da saída, na conclusão gravada e na ressalva `ebs_nao_e_velocidade`.
#[test]
fn p7b_ebs_na_face_danificada() {
    let c = caso();
    let m = verdade();
    let frase = "a velocidade equivalente de barreira do veículo (a de um choque contra barreira rígida e fixa, na face danificada, com a mesma energia de deformação, que não é a velocidade de tráfego nem a de impacto)";
    for id in [energia::ID, energia::ID_ENSAIO] {
        assert_eq!(modelos::atual(id).unwrap().descricao().saidas[0].frase, frase, "{id}");
    }
    let a = energia_de(&c, "f5-energia-forma.json", "Energia", 20_261_371, vec![], &m);
    assert!(conclusao_de(&a).contains(frase), "{}", conclusao_de(&a));
    let t = avisos::texto_pdf(codigo::EBS_NAO_E_VELOCIDADE);
    assert!(t.contains("num choque contra uma barreira rígida e fixa, na face danificada,"), "{t}");
    for x in [conclusao_de(&a), t] {
        assert!(!x.contains("de frente"), "{x}");
    }
}

// ------------------------------------------------------------------ pendência 7c

/// Pendência 7c: `rigidez_sem_incerteza` diz só o fato (A e B exatos, a incerteza deles fora do intervalo), sem "costuma
/// ser a que mais pesa" (sem fonte; a sensibilidade do contrato põe o esmagamento acima de A e B).
#[test]
fn p7c_rigidez_sem_incerteza_so_o_fato() {
    let t = avisos::texto_pdf(codigo::RIGIDEZ_SEM_INCERTEZA);
    assert!(t.starts_with("Os coeficientes de rigidez A e B entraram como exatos: o intervalo não inclui a incerteza deles. A e B dependem"), "{t}");
    assert!(!t.contains("costuma") && !t.contains("mais pesa"), "{t}");
}

// ------------------------------------------------------------------ pendência 7d

fn ident_de_teste() -> Identificacao {
    Identificacao {
        perito: AutorCalculo { nome: "Fulano de Tal".into(), matricula: "12345".into(), cargo: "Perito Criminal".into() },
        caso: CasoCalculo { numero: "BO 1/2026".into(), referencia: "Teste".into(), orgao: "Polícia Científica".into(), requisitante: "Delegacia".into() },
        sicro_versao: "teste".into(),
        sicro_commit: String::new(),
    }
}

/// Pendência 7d: no balanço do PDF, A e B dados (o modelo manda entrar sem incerteza) saem com "—" na contribuição e na
/// fração, e não "0 %"; as outras entradas, com os números. Uma entrada que o perito informou fixa num modelo antigo
/// segue como antes (os bytes da F0 à F4: os testes de hash de `relatorio::testes`).
#[test]
fn p7d_balanco_sem_zero_para_a_e_b_dados() {
    let c = caso();
    let m = verdade();
    let a = energia_de(&c, "f5-energia-forma.json", "Energia", 20_261_381, vec![], &m);
    let aberto = abrir_impl(&c.conn, &c.occ, &c.ws, &a.doc.id.to_string(), &m).unwrap();
    let d = relatorio::dados(&aberto, &modelo_do(&a.doc).unwrap(), &ident_de_teste(), m.agora).unwrap();
    let linhas = d["incerteza"]["balanco"].as_array().unwrap();
    let de = |rotulo: &str| linhas.iter().find(|b| b["rotulo"] == rotulo).unwrap_or_else(|| panic!("{rotulo}: {linhas:?}"));
    for r in ["Rigidez A", "Rigidez B"] {
        assert_eq!((de(r)["contribuicao"].as_str(), de(r)["fracao"].as_str()), (Some("—"), Some("—")), "{r}");
    }
    let l = de("Largura do dano");
    assert!(l["contribuicao"].as_str().unwrap().ends_with("km/h") && l["fracao"].as_str().unwrap().ends_with('%'), "{l}");
    // nos modelos sem `entradas_sem_incerteza` nada muda: os hashes dos PDFs da F0 à F4 (`relatorio::testes`)
    assert!(modelos::atual("frenagem_trecho_unico").unwrap().entradas_sem_incerteza().is_empty());
}

// ------------------------------------------------------------------ pendência 7e

/// Pendência 7e: no PDF dos modelos da F5, logo depois de cada linha do intervalo de abrangência da seção 5.1, a oração
/// do que o resultado não inclui, a mesma da seção 1 (o texto da frase; no ΔV, o da pendência 2). Nos modelos
/// anteriores a chave não existe (o `dados.json` e os bytes da F0 à F4 ficam os mesmos).
#[test]
fn p7e_oracao_junto_do_intervalo() {
    let c = caso();
    let m = verdade();
    let dados = energia_de(&c, "f5-energia-forma.json", "Energia (A e B)", 20_261_391, vec![], &m);
    let ensaio = energia_de(&c, "f5-energia-ensaio-forma.json", "Energia (ensaio)", 20_261_392, vec![], &m);
    let informadas = delta_v(&c, "ΔV informadas", |_| vec![energia_informada(0, 87.6), massa(0, 1250.0), energia_informada(1, 36.7), massa(1, 1300.0)], 20_261_393, &m);
    let lidas = delta_v(&c, "ΔV lidas", |d| vec![energia_lida(&c, &ensaio, d, 0, &m), massa(0, 1250.0), energia_lida(&c, &dados, d, 1, &m), massa(1, 1300.0)], 20_261_394, &m);
    let marca = sem_espacos("probabilisticamente simétrico (JCGM 101:2008, 7.7.2):");
    for (a, oracao, intervalos) in [
        (&dados, conclusao::RESULTADO_SEM_RIGIDEZ, 1),
        (&ensaio, conclusao::RESULTADO_SEM_ENSAIO, 1),
        (&informadas, conclusao::RESULTADOS_SO_METODO, 2),
        (&lidas, conclusao::RESULTADOS_SEM_RIGIDEZ_NEM_ENSAIO, 2),
    ] {
        assert!(conclusao_de(a).ends_with(oracao), "{}", a.doc.titulo);
        let (_, t) = pdf(&c, a, &m);
        let t = sem_espacos(&t);
        let o = sem_espacos(oracao);
        let partes: Vec<&str> = t.split(&marca).skip(1).collect();
        assert_eq!(partes.len(), intervalos, "{}", a.doc.titulo);
        for p in partes {
            // logo depois da linha do intervalo: antes do histograma (que vem a seguir) e de qualquer outro bloco; no
            // meio, só pode haver o rodapé e o cabeçalho de uma quebra de página
            let k = p.find(&o).unwrap_or_else(|| panic!("{}: {p}", a.doc.titulo));
            let histograma = p.find("2,5%50%97,5%").unwrap_or(usize::MAX);
            assert!(k < histograma && !p[..k].contains("MonteCarlo") && !p[..k].contains("Balanço"), "{}: {k}: {p}", a.doc.titulo);
        }
        assert_eq!(t.matches(&o).count(), 1 + intervalos, "{}", a.doc.titulo);
    }
    // nos modelos anteriores, nenhuma chave nova no `dados.json`
    let f = pelo_comando(&c, &fixture("f3-momentum-forma.json"), &m);
    let d = relatorio::dados(&ciente(&c, &f, &m), &modelo_do(&f.doc).unwrap(), &ident_de_teste(), m.agora).unwrap();
    assert!(d["incerteza"].get("nao_inclui").is_none());
}

// ------------------------------------------------------------------ leve 7

/// Leve 7 (M8-revisão D3): a energia informada em kJ entra na memória do ΔV com o passo de entrada "E₁ [J] = E₁ [kJ] ×
/// 1000" (o do M7, como o do cm); a lida de um cálculo de energia chega encadeada, já em J, sem esse passo.
#[test]
fn leve7_passo_kj_na_memoria_do_delta_v() {
    let c = caso();
    let m = verdade();
    let informadas = delta_v(&c, "ΔV informadas", |_| vec![energia_informada(0, 87.6), massa(0, 1250.0), energia_informada(1, 36.7), massa(1, 1300.0)], 20_261_401, &m);
    let memoria = &informadas.doc.resultado.as_ref().unwrap().cenarios[0].memoria;
    for (k, kj) in [(1, "87,6"), (2, "36,7")] {
        let p = memoria.iter().find(|p| p.expressao == format!("E{} [J] = E{} [kJ] × 1000", sub(k), sub(k))).unwrap_or_else(|| panic!("{memoria:#?}"));
        assert_eq!(p.substituido, format!("E{} = {kj} × 1000", sub(k)));
        assert!(p.resultado.ends_with(" J"), "{}", p.resultado);
    }
    let e1 = energia_de(&c, "f5-energia-forma.json", "Energia 1", 20_261_402, vec![], &m);
    let e2 = energia_de(&c, "f5-energia-forma.json", "Energia 2", 20_261_403, vec![], &m);
    let lidas = delta_v(&c, "ΔV lidas", |d| vec![energia_lida(&c, &e1, d, 0, &m), massa(0, 1300.0), energia_lida(&c, &e2, d, 1, &m), massa(1, 1300.0)], 20_261_404, &m);
    assert!(!lidas.doc.resultado.as_ref().unwrap().cenarios[0].memoria.iter().any(|p| p.expressao.contains("[kJ]")));
}

fn sub(k: u32) -> &'static str {
    ["₀", "₁", "₂"][k as usize]
}

// ------------------------------------------------------------------ leve 8 (VF4-3)

/// Leve 8, VF4-3 (da verificação da F4): sem limite de aderência no caso central (μ + e ≤ 0 ou 1 − μ·e ≤ 0), o problema
/// `centro_fora_do_dominio` aponta o μ, na guinada e na curva (antes saía sem entrada). Os casos válidos não mudam.
#[test]
fn leve8_aderencia_nao_positiva_aponta_o_mu() {
    use crate::reconstrucao::modelos::{curva, guinada};
    let ctx = calculo::Contexto { biblioteca: biblioteca::biblioteca(), versao_sicro: "teste" };
    let fx = |chave: &str, unidade: Unidade, valor: f64| inf(chave, 0, unidade, Distribuicao::Fixo { valor });
    let cfg = ConfigCalculo { n: 1000, semente: 7, condicoes: vec![], correlacoes: vec![] };
    let e = -15.0;
    for (modelo, entradas) in [
        (curva::ID, vec![fx("r", Unidade::M, 50.0), fx("mu", Unidade::Adim, 0.25), fx("e", Unidade::Grau, e), fx("g", Unidade::MS2, 9.81)]),
        (guinada::ID, vec![fx("mu", Unidade::Adim, 0.25), fx("e", Unidade::Grau, e), fx("g", Unidade::MS2, 9.81), inf("c", 0, Unidade::M, Distribuicao::Fixo { valor: 30.0 }), inf("m", 0, Unidade::M, Distribuicao::Fixo { valor: 1.2 })]),
    ] {
        let p = calculo::PedidoCalculo { modelo_id: modelo, modelo_versao: 1, entradas: &entradas, cenarios: &[], config: &cfg };
        let r = calculo::calcular(&p, &ctx).unwrap();
        assert_eq!(r.estado, EstadoCalculo::Invalido, "{modelo}");
        let x = r.problemas.iter().find(|a| a.codigo == codigo::CENTRO_FORA_DO_DOMINIO).unwrap_or_else(|| panic!("{modelo}: {:?}", r.problemas));
        assert_eq!((x.chave.as_deref(), x.item), (Some("mu"), Some(0)), "{modelo}");
    }
}
