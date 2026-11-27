//! Frases-padrão da conclusão (contrato, (h) H-C): condicionais às premissas, sem nada além do que a conta
//! sustenta. A mesma frase vai para "Copiar conclusão" e para o PDF. Dono: C1.

use crate::models::reconstrucao::{
    Condicao, DescricaoModelo, EntradaVinculada, Operador, OrigemIncerteza, PapelSaida, Procedencia, ResultadoCenario, TipoConclusao,
};

use super::calculo;
use super::formato;

/// Frase da conclusão do cenário `r` (que traz as válidas). `entradas` = as do documento: a de procedência
/// `padrao` com `premissa` na descrição põe a premissa na frase. `n` = iterações pedidas.
pub fn frase(modelo: &DescricaoModelo, entradas: &[EntradaVinculada], r: &ResultadoCenario, condicoes: &[Condicao], n: u32) -> String {
    let incertas = r.entradas.iter().filter(|x| x.incerteza != OrigemIncerteza::Nenhuma).count();
    frase_com(modelo, entradas, r, condicoes, n, incertas)
}

/// A frase com a contagem de grandezas incertas dada por quem chama (F1: a entrada que usa o sorteio de outra, o
/// coeficiente comum, não conta; é a mesma contagem da ressalva `entradas_independentes`).
pub fn frase_com(modelo: &DescricaoModelo, entradas: &[EntradaVinculada], r: &ResultadoCenario, condicoes: &[Condicao], n: u32, incertas: usize) -> String {
    if modelo.conclusao == TipoConclusao::Evitabilidade {
        return frase_evitabilidade(modelo, entradas, r, n, incertas);
    }
    let (Some(s), Some(d)) = (calculo::saida_principal(r, modelo), modelo.saidas.iter().find(|s| s.papel == PapelSaida::Principal)) else {
        return String::new();
    };
    let com = |t: &str| formato::com_unidade(t, s.unidade);
    // forma 6: ", e <premissa>" de cada entrada que ficou no padrão, na ordem canônica
    let mut premissas = String::new();
    for x in &r.entradas {
        let no_padrao = entradas.iter().any(|e| e.chave == x.chave && e.item == x.item && matches!(e.procedencia, Procedencia::Padrao));
        if let Some(p) = modelo.entradas.iter().find(|d| d.chave == x.chave).and_then(|d| d.premissa.as_deref()).filter(|_| no_padrao) {
            premissas.push_str(&format!(", e {p}"));
        }
    }
    if s.desvio.v <= 0.0 {
        // forma 4
        return format!(
            "Admitidos os valores do relatório de cálculo anexo, sem incerteza informada{premissas}, calcula-se {} em {}.",
            d.frase,
            com(&s.central.t)
        );
    }
    let independentes = if incertas >= 2 { ", tratadas como independentes" } else { "" };
    // forma 3: com falhas, as válidas
    let validas = if r.falhas.is_empty() { String::new() } else { format!(", {} válidas", formato::inteiro(u64::from(r.validas))) };
    let mut f = format!(
        "Admitidas as entradas e as distribuições do relatório de cálculo anexo{independentes}{premissas}, estima-se {} em {}, com intervalo de abrangência de 95 % de {} a {} (simulação de Monte Carlo, {} iterações{validas}).",
        d.frase,
        com(&s.central.t),
        com(&s.percentis.p2_5.t),
        com(&s.percentis.p97_5.t),
        formato::inteiro(u64::from(n))
    );
    // forma 5
    for c in condicoes {
        // CONTRATO: só as condições da saída principal: "esse valor" é o da frase (a F0 só cria o limite da principal).
        if c.saida != s.chave || c.item != s.item {
            continue;
        }
        let Some(p) = r.probabilidades.iter().find(|p| p.chave == c.chave) else { continue };
        let op = match c.operador {
            Operador::Maior => "superior a",
            Operador::MaiorIgual => "igual ou superior a",
            Operador::Menor => "inferior a",
            Operador::MenorIgual => "igual ou inferior a",
        };
        let quanto = match p.texto.as_str() {
            "> 99 %" => "é superior a 99 %".to_string(),
            "< 1 %" => "é inferior a 1 %".to_string(),
            t => format!("é de {t}"),
        };
        f.push_str(&format!(
            " Nas mesmas condições, a probabilidade de esse valor ser {op} {} {quanto} ({} de {} iterações).",
            formato::com_unidade(&formato::curto(c.valor), c.unidade),
            formato::inteiro(u64::from(p.favoraveis)),
            formato::inteiro(u64::from(p.validas))
        ));
    }
    f
}

/// F2 (contrato-f2, (g)): a frase da evitabilidade, formas E-A (com incerteza) e E-B (sem). A probabilidade é a do
/// critério (`calculo::CONDICAO_EVITAVEL`); `incertas` como em `frase_com`. Dono: M2.
pub fn frase_evitabilidade(_modelo: &DescricaoModelo, _entradas: &[EntradaVinculada], _r: &ResultadoCenario, _n: u32, _incertas: usize) -> String {
    String::new()
}
