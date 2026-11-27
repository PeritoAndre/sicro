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

// ------------------------------------------------------------------ ligações L1, L3, L5

use crate::reconstrucao::relatorio::testes::{aparece, nao_sai_t, textos_de_numero};

const PAR_T3_FRENTE_C2: &str = "hicks1993_t3_frente_c2";

fn da_biblioteca(c: &Caso, id: &str, m: &Meio) -> EntradaLida {
    ler_origem_impl(&c.conn, &c.occ, &c.ws, &PedidoLeitura::Biblioteca(LeituraBiblioteca { id: id.into() }), m).unwrap()
}

fn lida(chave: &str, l: EntradaLida) -> EntradaVinculada {
    EntradaVinculada { chave: chave.into(), item: 0, unidade: l.unidade, distribuicao: l.distribuicao, procedencia: l.procedencia }
}

fn saida_de<'a>(a: &'a CalculoAberto, chave: &str, item: u32) -> &'a crate::models::reconstrucao::ResultadoSaida {
    a.doc.resultado.as_ref().unwrap().cenarios[0].saidas.iter().find(|s| s.chave == chave && s.item == item).unwrap()
}

/// O PDF de verdade conferido: cada texto de número do resultado, a conclusão e cada passo da memória no texto do PDF;
/// despejo para a conferência por fora (`FECHO_DESPEJO=<pasta>`: JSON, texto e PDF).
fn pdf_conferido(c: &Caso, a: &CalculoAberto, m: &Meio, nome: &str) -> String {
    let a = ciente(c, a, m);
    let (bytes, texto) = pdf(c, &a, m);
    let mut v = serde_json::to_value(a.doc.resultado.as_ref().unwrap()).unwrap();
    let mut todos = Vec::new();
    textos_de_numero(&mut v, "", &mut todos, &mut |_: &str, _: &str| None);
    assert!(todos.len() > 10, "{}", todos.len());
    for (caminho, t) in &todos {
        assert!(nao_sai_t(caminho, &a.doc) || aparece(&texto, t), "{nome}: {caminho} = {t:?}");
    }
    assert!(sem_espacos(&texto).contains(&sem_espacos(conclusao_de(&a))), "{nome}: conclusão");
    for p in &a.doc.resultado.as_ref().unwrap().cenarios[0].memoria {
        assert!(sem_espacos(&texto).contains(&sem_espacos(&p.descricao)) && sem_espacos(&texto).contains(&sem_espacos(&p.resultado)), "{nome}: {}", p.descricao);
    }
    if let Some(p) = std::env::var_os("FECHO_DESPEJO") {
        let p = PathBuf::from(p);
        std::fs::write(p.join(format!("{nome}.json")), serde_json::to_string_pretty(&a.doc).unwrap()).unwrap();
        std::fs::write(p.join(format!("{nome}.txt")), &texto).unwrap();
        std::fs::write(p.join(format!("{nome}.pdf")), &bytes).unwrap();
    }
    texto
}

fn refaz_igual(c: &Caso, a: &CalculoAberto, m: &Meio) {
    assert_eq!(refazer_impl(&c.conn, &c.occ, &a.doc.id.to_string(), m).unwrap(), Comparacao::Igual, "{}", a.doc.titulo);
}

/// L1 + L3: energia do veículo 1 com o par da biblioteca de verdade (Hicks 1993, Tab. 3, frente, classe 2: 257,8 lb/in e
/// 72,1 lb/in², uma leitura de cada, o mesmo conjunto) e do veículo 2 pelo ensaio (b₀ em faixa) → ΔV que lê as duas
/// (`Procedencia::Calculo`, saída `e`) → central = a conta com as energias centrais → PDF de verdade de cada um → Refazer =
/// Igual → muda o esmagamento da energia do veículo 2 → o ΔV acusa `origem_desatualizada` só nela; os avisos das
/// origens chegam ao ΔV (a marca "Rigidez sem incerteza" da tela).
#[test]
fn l1_l3_energias_e_delta_v_pelos_comandos() {
    let c = caso();
    let m = verdade();
    let (la, lb) = (da_biblioteca(&c, &format!("{PAR_T3_FRENTE_C2}_a"), &m), da_biblioteca(&c, &format!("{PAR_T3_FRENTE_C2}_b"), &m));
    let par = |l: &EntradaLida| match &l.procedencia {
        Procedencia::Biblioteca(b) => (b.entrada.conjunto.clone(), b.entrada.unidade, b.versao.clone()),
        _ => unreachable!(),
    };
    assert_eq!((par(&la).0, par(&lb).0), (Some(PAR_T3_FRENTE_C2.to_string()), Some(PAR_T3_FRENTE_C2.to_string())));
    assert_eq!((par(&la).1, par(&lb).1, par(&la).2), (Unidade::LbIn, Unidade::LbIn2, "2027.02".to_string()));
    assert_eq!((&la.distribuicao, &lb.distribuicao), (&Distribuicao::Fixo { valor: 257.8 }, &Distribuicao::Fixo { valor: 72.1 }));
    let v1 = energia_de(&c, "f5-energia-forma.json", "Energia do veículo 1", 20_261_501, vec![lida("a", la), lida("b", lb)], &m);
    let v2 = energia_de(&c, "f5-energia-ensaio-forma.json", "Energia do veículo 2", 20_261_502, vec![], &m);
    // a conta do perfil com A e B convertidos de lb/in e lb/in²
    let a_si = 257.8 * crate::reconstrucao::grandeza::LBF_N / crate::reconstrucao::grandeza::IN_M;
    let b_si = 72.1 * crate::reconstrucao::grandeza::LBF_N / crate::reconstrucao::grandeza::IN_M / crate::reconstrucao::grandeza::IN_M;
    let cs = [0.10, 0.20, 0.30, 0.25, 0.15, 0.05];
    let (dw, g) = (1.6 / 5.0, a_si * a_si / (2.0 * b_si));
    let e = cs.windows(2).map(|w| dw * (a_si * (w[0] + w[1]) / 2.0 + b_si * (w[0] * w[0] + w[0] * w[1] + w[1] * w[1]) / 6.0 + g)).sum::<f64>();
    assert!((saida_de(&v1, "e", 0).central.v - e / 1000.0).abs() <= 1e-12 * e, "{} × {}", saida_de(&v1, "e", 0).central.v, e / 1000.0);
    assert!((saida_de(&v1, "ebs", 0).central.v - 3.6 * (2.0 * e / 1300.0).sqrt()).abs() <= 1e-9, "{}", saida_de(&v1, "ebs", 0).central.v);
    let cod = |a: &CalculoAberto| a.doc.resultado.as_ref().unwrap().avisos.iter().map(|x| x.codigo.clone()).collect::<Vec<_>>();
    assert!(cod(&v1).contains(&codigo::RIGIDEZ_DA_FROTA.to_string()) && cod(&v1).contains(&codigo::RIGIDEZ_SEM_INCERTEZA.to_string()));
    assert!(cod(&v2).contains(&codigo::RIGIDEZ_DO_ENSAIO.to_string()) && !cod(&v2).contains(&codigo::RIGIDEZ_SEM_INCERTEZA.to_string()));
    // PDF de cada energia: o par com a classe e a tabela, A e B com a unidade de tela, a ressalva da frota nova
    let t1 = pdf_conferido(&c, &v1, &m, "l1_energia_v1");
    for x in ["257,8 lb/in (45,15 kN/m)", "72,1 lb/in² (497,1 kN/m²)", "Estação 1", "Estação 6", avisos::texto_pdf(codigo::RIGIDEZ_DA_FROTA), "Hicks 1993, Tabela 3", conclusao::RESULTADO_SEM_RIGIDEZ.trim()] {
        assert!(sem_espacos(&t1).contains(&sem_espacos(x)), "{x}\n{t1}");
    }
    let t2 = pdf_conferido(&c, &v2, &m, "l1_energia_v2");
    assert!(sem_espacos(&t2).contains(&sem_espacos(conclusao::RESULTADO_SEM_ENSAIO.trim())));
    refaz_igual(&c, &v1, &m);
    refaz_igual(&c, &v2, &m);
    let v1 = ciente(&c, &v1, &m);
    let v2 = ciente(&c, &v2, &m);
    // o ΔV que soma as duas
    let d = delta_v(&c, "ΔV", |d| vec![energia_lida(&c, &v1, d, 0, &m), massa(0, 1300.0), energia_lida(&c, &v2, d, 1, &m), massa(1, 1250.0)], 20_261_503, &m);
    let (e1, e2) = (saida_de(&v1, "e", 0).central.v * 1000.0, saida_de(&v2, "e", 0).central.v * 1000.0);
    let (et, s) = (e1 + e2, 1300.0 + 1250.0);
    let dv1 = (2.0 * et * 1250.0 / (1300.0 * s)).sqrt() * 3.6;
    let dv2 = (2.0 * et * 1300.0 / (1250.0 * s)).sqrt() * 3.6;
    assert!((saida_de(&d, "dv", 0).central.v - dv1).abs() <= 1e-12 * dv1 && (saida_de(&d, "dv", 1).central.v - dv2).abs() <= 1e-12 * dv2);
    assert!((1300.0 * saida_de(&d, "dv", 0).central.v - 1250.0 * saida_de(&d, "dv", 1).central.v).abs() <= 1e-9);
    assert!(conclusao_de(&d).ends_with(conclusao::RESULTADOS_SEM_RIGIDEZ_NEM_ENSAIO), "{}", conclusao_de(&d));
    // os avisos das origens chegam ao ΔV (com a origem): a marca da tela
    let r = d.doc.resultado.as_ref().unwrap();
    assert!(r.avisos.iter().any(|x| x.codigo == codigo::RIGIDEZ_SEM_INCERTEZA && x.origem.as_deref() == Some("Energia do veículo 1")), "{:?}", r.avisos);
    assert!(!r.avisos.iter().any(|x| x.codigo == codigo::MASSA_DIFERE_DA_ORIGEM));
    let l = listar_impl(&c.conn, &c.occ).unwrap();
    assert_eq!(linha(&l, &d.doc.id).destaque, Some(format!("ΔV Veículo 1 {} km/h · Veículo 2 {} km/h", saida_de(&d, "dv", 0).central.t, saida_de(&d, "dv", 1).central.t)));
    let t = pdf_conferido(&c, &d, &m, "l1_delta_v");
    for k in [0, 1] {
        let s = saida_de(&d, "dv", k);
        let linha = format!("Variação de velocidade (ΔV) · Veículo {}: {} km/h, intervalo de abrangência de 95 % de {} km/h a {} km/h", k + 1, s.central.t, s.percentis.p2_5.t, s.percentis.p97_5.t);
        assert!(sem_espacos(&t).contains(&sem_espacos(&linha)), "{linha}\n{t}");
    }
    refaz_igual(&c, &d, &m);
    // muda o esmagamento da estação 2 da energia do veículo 2 → o ΔV acusa só nessa linha
    let mut novas = v2.doc.entradas.clone();
    let k = novas.iter().position(|e| e.chave == "c" && e.item == 1).unwrap();
    novas[k].distribuicao = Distribuicao::Normal { media: 38.0, desvio: 1.0, min: None, max: None };
    let v2b = salvar_com(&c, &v2, novas, v2.doc.config.semente, v2.doc.ciencias.clone(), &m);
    assert_eq!(v2b.doc.estado, EstadoCalculo::Calculado);
    let reaberto = abrir_impl(&c.conn, &c.occ, &c.ws, &d.doc.id.to_string(), &m).unwrap();
    let estados: Vec<(&str, u32, SituacaoOrigem)> = reaberto.origens.iter().map(|o| (o.chave.as_str(), o.item, o.situacao)).collect();
    assert_eq!(estados, [("e", 0, SituacaoOrigem::Atual), ("e", 1, SituacaoOrigem::Desatualizada)]);
    let acusa: Vec<(&str, Option<&str>, Option<u32>)> = reaberto.avisos.iter().map(|a| (a.codigo.as_str(), a.chave.as_deref(), a.item)).collect();
    assert_eq!(acusa, [(codigo::ORIGEM_DESATUALIZADA, Some("e"), Some(1))]);
    // sem ciência, o PDF é recusado
    assert!(relatorio_impl(&c.conn, &c.occ, &c.ws, &d.doc.id.to_string(), &m, gerar_e_ler).is_err());
}

/// L5: só a energia é oferecida como origem (a EBS, A e B do ensaio não); a leitura da EBS e a do A são recusadas; o
/// ΔV não é origem de nada; a energia não entra numa frenagem (grandeza diferente).
#[test]
fn l5_encadeamento() {
    let c = caso();
    let m = verdade();
    let ensaio = energia_de(&c, "f5-energia-ensaio-forma.json", "Energia", 20_261_511, vec![], &m);
    let d = delta_v(&c, "ΔV", |_| vec![energia_informada(0, 87.6), massa(0, 1250.0), energia_informada(1, 36.7), massa(1, 1300.0)], 20_261_512, &m);
    let f = criar_impl(&c.conn, &c.occ, &c.ws, &PedidoCriar { modelo_id: "frenagem_trecho_unico".into(), titulo: "Frenagem".into() }, &m).unwrap();
    let ofertas = medidas_impl(&c.conn, &c.occ, &c.ws, &f.doc.id.to_string()).unwrap();
    let saidas: Vec<(String, String)> = ofertas.calculos.iter().filter(|o| o.calculo_id == ensaio.doc.id || o.calculo_id == d.doc.id).map(|o| (o.calculo_id.to_string(), o.saida.clone())).collect();
    assert_eq!(saidas, [(ensaio.doc.id.to_string(), energia::SAIDA_E.to_string())], "{saidas:?}");
    let ler = |id: Uuid, saida: &str, leitor: Uuid, chave: &str| {
        let pede = PedidoLeitura::Calculo(LeituraCalculo { id, saida: saida.into(), item: 0, leitor: Some(leitor), para: Some(RefEntrada { chave: chave.into(), item: 0 }) });
        ler_origem_impl(&c.conn, &c.occ, &c.ws, &pede, &m)
    };
    for s in ["ebs", "a", "b"] {
        assert!(ler(ensaio.doc.id, s, d.doc.id, "e").is_err(), "{s}");
    }
    assert!(ler(d.doc.id, "dv", f.doc.id, "v_f").is_err());
    // a energia lida para a velocidade de uma frenagem: a leitura não sabe o destino; o cálculo a recusa pela grandeza
    let fr: CalculoDoc = fixture("calculo-forma.json");
    let mut entradas = fr.entradas.clone();
    match ler(ensaio.doc.id, energia::SAIDA_E, f.doc.id, "v_f") {
        Err(_) => {}
        Ok(l) => {
            entradas.retain(|e| e.chave != "v_f");
            entradas.push(EntradaVinculada { chave: "v_f".into(), item: 0, unidade: l.unidade, distribuicao: l.distribuicao, procedencia: l.procedencia });
            let f = salvar_com(&c, &f, entradas, 20_261_513, vec![], &m);
            assert_ne!(f.doc.estado, EstadoCalculo::Calculado);
            assert!(f.doc.problemas.iter().any(|x| x.chave.as_deref() == Some("v_f")), "{:?}", f.doc.problemas);
        }
    }
}

// ------------------------------------------------------------------ L2

/// L2: os documentos gravados pela F0 à F4 num caso → `abrir` igual (JSON) → esquema igual → Refazer = Igual; o destaque
/// da lista é o gravado (com "Veículo 1 … · Veículo 2 …" só no momentum em ângulo, pendência 1). Os PDFs com os
/// mesmos bytes: os testes de hash de `relatorio::testes` (`pdf_sem_grupo_igual_ao_da_f0`, `pdf_da_f1_igual`,
/// `pdf_da_f2_igual`, os da F3 e da F4), verdes sem mudar constante. Um documento da F5 grava esquema 3.
#[test]
fn l2_documentos_da_f0_a_f4_pelos_comandos() {
    for nome in ["f0-gravado-frenagem.json", "f1-gravado-trechos.json", "f2-evitabilidade-forma.json", "f3-momentum-forma.json", "f4-guinada-forma.json"] {
        let c = caso();
        let m = verdade();
        let doc = gravar(&c, fixture(nome));
        let id = doc.id.to_string();
        let a = abrir_impl(&c.conn, &c.occ, &c.ws, &id, &m).unwrap();
        assert_eq!(serde_json::to_value(&a.doc).unwrap(), serde_json::to_value(&doc).unwrap(), "{nome}");
        assert_eq!(a.doc.esquema, doc.esquema, "{nome}");
        assert_eq!(calculo::esquema_do(&doc.modelo_id, &doc.entradas), doc.esquema, "{nome}");
        assert_eq!(refazer_impl(&c.conn, &c.occ, &id, &m).unwrap(), Comparacao::Igual, "{nome}");
        let gravado = calculo::destaque(doc.resultado.as_ref().unwrap(), &modelo_do(&doc).unwrap());
        assert_eq!(coluna_gravada(&c, &doc.id), gravado, "{nome}");
        assert_eq!(listar_impl(&c.conn, &c.occ).unwrap()[0].destaque, calculo::destaque_na_lista(&doc.modelo_id, gravado), "{nome}");
    }
    let c = caso();
    let m = verdade();
    let e = energia_de(&c, "f5-energia-forma.json", "Energia", 20_261_521, vec![], &m);
    assert_eq!(e.doc.esquema, 3);
}

// ------------------------------------------------------------------ números e avisos

/// Os casos da conferência por fora (o script da integração lê o despejo): EN1 (fixo), AM (amostra 1 do manual, veículo
/// 2, em lb/in e α 40°), EHf (Hicks p. 64 em lb/in), EU (uniforme, 2 e 6 estações), EH (o ensaio de Hicks), EE1, DV2
/// (dois iguais), DV-OS (OpenStax) e um caso com incerteza (o ensaio da fixture). Cada um pelo comando, com o PDF de
/// verdade e Refazer = Igual.
#[test]
fn numeros_pelos_comandos() {
    let c = caso();
    let m = verdade();
    let fx = |chave: &str, item: u32, unidade: Unidade, valor: f64| inf(chave, item, unidade, Distribuicao::Fixo { valor });
    let perfil = |l: f64, a: (Unidade, f64), b: (Unidade, f64), alfa: f64, massa: f64, cs: &[f64], un: Unidade| {
        let mut v = vec![fx("l", 0, Unidade::M, l), fx("a", 0, a.0, a.1), fx("b", 0, b.0, b.1), fx("alfa", 0, Unidade::Grau, alfa), fx("m", 0, Unidade::Kg, massa)];
        v.extend(cs.iter().enumerate().map(|(k, x)| fx("c", k as u32, un, *x)));
        v
    };
    let ensaio = |vt: f64, mt: f64, ct: f64, lt: f64, b0: f64, l: f64, massa: f64, cs: &[f64]| {
        let mut v = vec![fx("l", 0, Unidade::M, l), fx("alfa", 0, Unidade::Grau, 0.0), fx("m", 0, Unidade::Kg, massa), fx("v_t", 0, Unidade::KmH, vt), fx("m_t", 0, Unidade::Kg, mt), fx("c_t", 0, Unidade::Cm, ct), fx("l_t", 0, Unidade::M, lt), fx("b0", 0, Unidade::KmH, b0)];
        v.extend(cs.iter().enumerate().map(|(k, x)| fx("c", k as u32, Unidade::Cm, *x)));
        v
    };
    let pol = |x: f64| x * 2.54;
    let casos: Vec<(&str, &str, Vec<EntradaVinculada>)> = vec![
        ("en1", energia::ID, perfil(1.6, (Unidade::KnM, 50.0), (Unidade::KnM2, 500.0), 0.0, 1300.0, &[10.0, 20.0, 30.0, 25.0, 15.0, 5.0], Unidade::Cm)),
        ("am_v2", energia::ID, perfil(95.0 * 0.0254, (Unidade::LbIn, 140.4), (Unidade::LbIn2, 66.7), 40.0, 1500.0, &[0.0, pol(5.0), pol(10.0), pol(7.0), pol(5.0), pol(3.0)], Unidade::Cm)),
        ("ehf", energia::ID, perfil(1.9685, (Unidade::LbIn, 288.2), (Unidade::LbIn2, 66.3), 0.0, 2194.93347843, &[66.675, 66.675], Unidade::Cm)),
        ("eu2", energia::ID, perfil(1.6, (Unidade::KnM, 40.0), (Unidade::KnM2, 600.0), 0.0, 1300.0, &[30.0, 30.0], Unidade::Cm)),
        ("eu6", energia::ID, perfil(1.6, (Unidade::KnM, 40.0), (Unidade::KnM2, 600.0), 0.0, 1300.0, &[30.0; 6], Unidade::Cm)),
        ("eh", energia::ID_ENSAIO, ensaio(56.6489088, 2194.93347843, 66.675, 1.9685, 8.04672, 1.9685, 2194.93347843, &[66.675; 6])),
        ("ee1", energia::ID_ENSAIO, ensaio(56.0, 1400.0, 50.0, 1.5, 8.0, 1.4, 1250.0, &[30.0, 35.0, 40.0, 30.0])),
        ("dv2", dv::ID, vec![fx("e", 0, Unidade::J, 65_000.0), fx("m", 0, Unidade::Kg, 1300.0), fx("e", 1, Unidade::J, 65_000.0), fx("m", 1, Unidade::Kg, 1300.0)]),
        ("dv_os", dv::ID, vec![fx("e", 0, Unidade::J, 91.7), fx("m", 0, Unidade::Kg, 0.150), fx("e", 1, Unidade::J, 0.0), fx("m", 1, Unidade::Kg, 70.0)]),
    ];
    for (k, (nome, modelo, entradas)) in casos.into_iter().enumerate() {
        let a = criar_impl(&c.conn, &c.occ, &c.ws, &PedidoCriar { modelo_id: modelo.into(), titulo: nome.into() }, &m).unwrap();
        let a = salvar_com(&c, &a, entradas, 20_261_530 + k as u64, vec![], &m);
        assert_eq!(a.doc.estado, EstadoCalculo::Calculado, "{nome}: {:?}", a.doc.problemas);
        pdf_conferido(&c, &a, &m, nome);
        refaz_igual(&c, &a, &m);
    }
    // com incerteza: o ensaio da fixture (b₀ em faixa, esmagamento, largura e massa sorteados)
    let a = energia_de(&c, "f5-energia-ensaio-forma.json", "incerteza", 20_261_202, vec![], &m);
    pdf_conferido(&c, &a, &m, "incerteza");
    refaz_igual(&c, &a, &m);
}

/// Os avisos pelos comandos: 3 estações → `perfil_fora_do_protocolo`; α 30° → `forca_obliqua` (fator 4/3); hostis
/// recusados (esmagamento negativo, largura zero, B zero, uma estação, sete, massa zero, b₀ ≥ v_t); os textos no PDF.
#[test]
fn avisos_e_hostis_pelos_comandos() {
    let c = caso();
    let m = verdade();
    let base: CalculoDoc = fixture("f5-energia-forma.json");
    let com = |f: &dyn Fn(&mut Vec<EntradaVinculada>)| {
        let mut e = base.entradas.clone();
        f(&mut e);
        e
    };
    let fx = |chave: &str, item: u32, unidade: Unidade, valor: f64| inf(chave, item, unidade, Distribuicao::Fixo { valor });
    let troca = |e: &mut Vec<EntradaVinculada>, x: EntradaVinculada| {
        e.retain(|y| (y.chave.as_str(), y.item) != (x.chave.as_str(), x.item));
        e.push(x);
    };
    let novo = |nome: &str, modelo: &str, entradas: Vec<EntradaVinculada>, semente: u64| {
        let a = criar_impl(&c.conn, &c.occ, &c.ws, &PedidoCriar { modelo_id: modelo.into(), titulo: nome.into() }, &m).unwrap();
        salvar_com(&c, &a, entradas, semente, vec![], &m)
    };
    let tres = novo("três estações", energia::ID, com(&|e| e.retain(|x| !(x.chave == "c" && x.item >= 3))), 20_261_541);
    assert!(tres.doc.resultado.as_ref().unwrap().avisos.iter().any(|x| x.codigo == codigo::PERFIL_FORA_DO_PROTOCOLO));
    let t = pdf_conferido(&c, &tres, &m, "tres_estacoes");
    assert!(sem_espacos(&t).contains(&sem_espacos(avisos::texto_pdf(codigo::PERFIL_FORA_DO_PROTOCOLO))));
    let a30 = novo("α 30°", energia::ID, com(&|e| troca(e, fx("alfa", 0, Unidade::Grau, 30.0))), 20_261_542);
    let a0 = novo("α 0°", energia::ID, base.entradas.clone(), 20_261_542);
    assert!(a30.doc.resultado.as_ref().unwrap().avisos.iter().any(|x| x.codigo == codigo::FORCA_OBLIQUA));
    let (e30, e0) = (saida_de(&a30, "e", 0).central.v, saida_de(&a0, "e", 0).central.v);
    assert!((e30 / e0 - 4.0 / 3.0).abs() < 1e-12, "{e30} / {e0}");
    let t = pdf_conferido(&c, &a30, &m, "alfa_30");
    assert!(sem_espacos(&t).contains(&sem_espacos(avisos::texto_pdf(codigo::FORCA_OBLIQUA))));
    // hostis: o cálculo sai inválido, com o erro apontado
    let hostis: Vec<(&str, &str, Vec<EntradaVinculada>)> = vec![
        ("esmagamento negativo", energia::ID, com(&|e| troca(e, fx("c", 0, Unidade::Cm, -1.0)))),
        ("largura zero", energia::ID, com(&|e| troca(e, fx("l", 0, Unidade::M, 0.0)))),
        ("B zero", energia::ID, com(&|e| troca(e, fx("b", 0, Unidade::KnM2, 0.0)))),
        ("uma estação", energia::ID, com(&|e| e.retain(|x| !(x.chave == "c" && x.item >= 1)))),
        ("sete estações", energia::ID, com(&|e| e.push(fx("c", 6, Unidade::Cm, 5.0)))),
        ("massa zero", energia::ID, com(&|e| troca(e, fx("m", 0, Unidade::Kg, 0.0)))),
    ];
    for (k, (nome, modelo, entradas)) in hostis.into_iter().enumerate() {
        let a = novo(nome, modelo, entradas, 20_261_550 + k as u64);
        assert_ne!(a.doc.estado, EstadoCalculo::Calculado, "{nome}");
        assert!(!a.doc.problemas.is_empty(), "{nome}");
    }
    let mut ens: CalculoDoc = fixture("f5-energia-ensaio-forma.json");
    troca(&mut ens.entradas, fx("b0", 0, Unidade::KmH, 56.0));
    let a = novo("b₀ = v_t", energia::ID_ENSAIO, ens.entradas, 20_261_560);
    assert_ne!(a.doc.estado, EstadoCalculo::Calculado);
}
