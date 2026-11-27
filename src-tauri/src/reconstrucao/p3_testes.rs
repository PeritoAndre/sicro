// Pendência O3 da F1 (contrato-f2, (i)): trechos além do teto marcam só o que excede. Dono: P3.
use crate::models::reconstrucao::*;
use crate::reconstrucao::avisos::codigo;
use crate::reconstrucao::biblioteca;
use crate::reconstrucao::calculo::{self, Contexto, PedidoCalculo};
use crate::reconstrucao::modelo::Modelo;
use crate::reconstrucao::modelos::trechos::{self, TRECHOS_MAX};

fn ctx() -> Contexto<'static> {
    Contexto { biblioteca: biblioteca::biblioteca(), versao_sicro: "6.4.0" }
}

fn inf(chave: &str, item: u32, valor: f64) -> EntradaVinculada {
    let unidade = match chave {
        "theta" => Unidade::RampaPct,
        "d" => Unidade::M,
        _ => Unidade::Adim,
    };
    EntradaVinculada { chave: chave.into(), item, unidade, distribuicao: Distribuicao::Fixo { valor }, procedencia: Procedencia::Informado(ProcInformado { fonte: "x".into() }) }
}

fn padrao(chave: &str, item: u32) -> EntradaVinculada {
    let d = trechos::TrechosV1.descricao();
    let p = d.entradas.iter().find(|x| x.chave == chave).unwrap().padrao.clone().unwrap();
    EntradaVinculada { chave: chave.into(), item, unidade: p.unidade, distribuicao: p.distribuicao, procedencia: Procedencia::Padrao }
}

/// `n` trechos de frenagem completos (d, μ, η, θ em cada um) e as entradas fora do grupo.
fn frenagens(n: u32) -> Vec<EntradaVinculada> {
    let mut v = vec![padrao("v_f", 0), padrao("g", 0)];
    for k in 0..n {
        v.extend([inf("d", k, 10.0), inf("mu", k, 0.7), padrao("eta", k), padrao("theta", k)]);
    }
    v
}

fn problemas(entradas: &[EntradaVinculada]) -> Vec<(String, String, Option<u32>)> {
    let config = ConfigCalculo { n: N_PADRAO, semente: 1, condicoes: vec![], correlacoes: vec![] };
    let p = PedidoCalculo { modelo_id: trechos::ID, modelo_versao: 1, entradas, cenarios: &[], config: &config };
    calculo::validar(&p, &ctx()).into_iter().map(|a| (a.codigo, a.chave.unwrap_or_default(), a.item)).collect()
}

#[test]
fn sete_trechos_marcam_so_o_setimo() {
    assert_eq!(TRECHOS_MAX, 6);
    assert!(problemas(&frenagens(6)).is_empty(), "{:?}", problemas(&frenagens(6)));
    // o 7º trecho (item 6): as quatro entradas dele recusadas, nenhuma dos trechos 1 a 6, nenhuma falta
    let esperado: Vec<(String, String, Option<u32>)> = ["d", "mu", "eta", "theta"].iter().map(|c| (codigo::ENTRADA_INVALIDA.to_string(), c.to_string(), Some(6))).collect();
    assert_eq!(problemas(&frenagens(7)), esperado);
    // oito: os itens 6 e 7, e só eles
    let p = problemas(&frenagens(8));
    assert_eq!(p.len(), 8, "{p:?}");
    assert!(p.iter().all(|(c, _, i)| c == codigo::ENTRADA_INVALIDA && matches!(i, Some(6) | Some(7))), "{p:?}");
}

#[test]
fn item_muito_alto_nao_aloca_e_marca_so_ele() {
    // a forma fica no teto (6 itens), sem alocar pelo item pedido; os seis trechos completos seguem sem erro
    let mut v = frenagens(6);
    v.push(inf("d", u32::MAX - 1, 5.0));
    assert_eq!(problemas(&v), [(codigo::ENTRADA_INVALIDA.to_string(), "d".to_string(), Some(u32::MAX - 1))]);
    let mut v = frenagens(6);
    v.push(inf("d", u32::MAX, 5.0));
    assert_eq!(problemas(&v), [(codigo::ENTRADA_INVALIDA.to_string(), "d".to_string(), Some(u32::MAX))]);
}

#[test]
fn item_alem_do_teto_com_poucos_trechos_marca_so_ele() {
    // revisão do P3: dois trechos e uma entrada no item 99; a forma não ganha trechos vazios (nenhuma falta nos itens 2 a 5)
    let mut v = frenagens(2);
    v.push(inf("d", 99, 5.0));
    assert_eq!(problemas(&v), [(codigo::ENTRADA_INVALIDA.to_string(), "d".to_string(), Some(99))]);
    let mut v = frenagens(2);
    v.push(inf("d", u32::MAX, 5.0));
    assert_eq!(problemas(&v), [(codigo::ENTRADA_INVALIDA.to_string(), "d".to_string(), Some(u32::MAX))]);
}
