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
