//! Frases-padrão da conclusão (contrato, (h) H-C): condicionais às premissas, sem nada além do que a conta
//! sustenta. A mesma frase vai para "Copiar conclusão" e para o PDF. Dono: C1.

use crate::models::reconstrucao::{
    Condicao, DescricaoModelo, EntradaVinculada, Operador, OrigemIncerteza, PapelSaida, Procedencia, ResultadoCenario, ResultadoSaida, TipoConclusao,
};

use super::calculo;
use super::formato;
use super::modelos::{curva, delta_v, energia, guinada, momentum_colinear};

/// Frase da conclusão do cenário `r` (que traz as válidas). `entradas` = as do documento: a de procedência
/// `padrao` com `premissa` na descrição põe a premissa na frase. `n` = iterações pedidas.
pub fn frase(modelo: &DescricaoModelo, entradas: &[EntradaVinculada], r: &ResultadoCenario, condicoes: &[Condicao], n: u32) -> String {
    let incertas = r.entradas.iter().filter(|x| x.incerteza != OrigemIncerteza::Nenhuma).count();
    frase_com(modelo, entradas, r, condicoes, n, incertas)
}

/// A frase com a contagem de grandezas incertas dada por quem chama (F1: a entrada que usa o sorteio de outra, o
/// coeficiente comum, não conta; é a mesma contagem da ressalva `entradas_independentes`).
pub fn frase_com(modelo: &DescricaoModelo, entradas: &[EntradaVinculada], r: &ResultadoCenario, condicoes: &[Condicao], n: u32, incertas: usize) -> String {
    frase_com_marcadas(modelo, entradas, r, condicoes, n, incertas, &[])
}

/// F3 (crítica, contrato-f3 (g)): `frase_com` com as entradas de topo (`chave`, `item`) que levaram o aviso
/// `mesma_grandeza_nas_origens`; com a lista vazia é `frase_com`, texto igual. Com a lista, a frase com intervalo
/// ganha a oração do sentido (`sentido_mesma_grandeza`).
pub fn frase_com_marcadas(
    modelo: &DescricaoModelo,
    entradas: &[EntradaVinculada],
    r: &ResultadoCenario,
    condicoes: &[Condicao],
    n: u32,
    incertas: usize,
    marcadas: &[(String, u32)],
) -> String {
    frase_com_sentido(modelo, entradas, r, condicoes, n, incertas, marcadas, false)
}

/// Fecho F3 (pendência 1): `frase_com_marcadas` com `indeterminado` = a árvore de origem de alguma marcada passa por
/// modelo em que a saída não cresce sempre com a grandeza comum (só frenagem e trechos crescem): o sentido que os
/// sinais do topo dariam vira `Indeterminado` (os sinais do topo não bastam).
#[allow(clippy::too_many_arguments)]
pub fn frase_com_sentido(
    modelo: &DescricaoModelo,
    entradas: &[EntradaVinculada],
    r: &ResultadoCenario,
    condicoes: &[Condicao],
    n: u32,
    incertas: usize,
    marcadas: &[(String, u32)],
    indeterminado: bool,
) -> String {
    if modelo.conclusao == TipoConclusao::Evitabilidade {
        return frase_evitabilidade(modelo, entradas, r, n, incertas);
    }
    if modelo.conclusao == TipoConclusao::Momentum {
        return frase_momentum_com(modelo, entradas, r, n, incertas, marcadas, indeterminado);
    }
    if modelo.conclusao == TipoConclusao::DeltaV {
        return frase_delta_v(modelo, entradas, r, n, incertas);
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
    // fecho F3 (pendência 3): o alinhado diz a premissa do método, com as palavras do modelo em ângulo
    if modelo.id == momentum_colinear::ID {
        premissas.push_str(&format!(", {CONSERVACAO}"));
    }
    // F4 (contrato-f4, (i)): a premissa do método, depois das das entradas
    if modelo.id == guinada::ID {
        premissas.push_str(&format!(", {PREMISSA_GUINADA}"));
    }
    if modelo.id == curva::ID {
        premissas.push_str(&format!(", {PREMISSA_CURVA}"));
    }
    // F5 (contrato-f5, (i)): a premissa do método da energia, nos dois modelos de energia
    if energia::da_energia(&modelo.id) {
        premissas.push_str(&format!(", {PREMISSA_ENERGIA}"));
    }
    // fecho F4 (pendência 2): na curva a frase da saída termina em "com esse atrito": a vírgula separa o valor
    let em = if modelo.id == curva::ID { ", em" } else { " em" };
    // crítica da F5: o que o resultado da energia não inclui (coeficientes ou ensaio tomados como exatos; o erro do método)
    let nao_inclui = nao_inclui(&modelo.id, entradas);
    if s.desvio.v <= 0.0 {
        // forma 4
        return format!(
            "Admitidos os valores do relatório de cálculo anexo, sem incerteza informada{premissas}, calcula-se {}{em} {}.{nao_inclui}",
            d.frase,
            com(&s.central.t)
        );
    }
    let independentes = if incertas >= 2 { ", tratadas como independentes" } else { "" };
    // forma 3: com falhas, as válidas
    let validas = if r.falhas.is_empty() { String::new() } else { format!(", {} válidas", formato::inteiro(u64::from(r.validas))) };
    let mut f = format!(
        "Admitidas as entradas e as distribuições do relatório de cálculo anexo{independentes}{premissas}, estima-se {}{em} {}, com intervalo de abrangência de 95 % de {} a {} (simulação de Monte Carlo, {} iterações{validas}).",
        d.frase,
        com(&s.central.t),
        com(&s.percentis.p2_5.t),
        com(&s.percentis.p97_5.t),
        formato::inteiro(u64::from(n))
    );
    if let Some(t) = sentido_na_cadeia(s, marcadas, indeterminado) {
        f.push_str(&format!("{PREFIXO_MESMA_GRANDEZA}o intervalo {}.", texto_do_sentido(t)));
    }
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
    // por último: "esse valor" das probabilidades continua apontando para o da frase
    f.push_str(nao_inclui);
    f
}

/// F4: as premissas do método da guinada e da curva na frase (contrato-f4, (i)). Crítica: a da guinada diz que a
/// marca é tomada como de guinada (não afirma); a da curva não fala do veículo (não sugere que ele estava no limite).
pub const PREMISSA_GUINADA: &str =
    "e admitidos a marca como de guinada por esterçamento e o veículo no limite de aderência lateral ao longo dela, sem frenagem nem aceleração relevantes";
// fecho F4 (pendência 4): "adotado" (o μ pode vir da biblioteca)
pub const PREMISSA_CURVA: &str = "e admitido o atrito pneu–pavimento adotado como o disponível na curva";
/// F5 (contrato-f5, (i)): as premissas do método da energia de deformação e do ΔV.
pub const PREMISSA_ENERGIA: &str = "e admitidas a força de deformação linear no esmagamento e a rigidez uniforme na largura do dano";
// crítica: sem "sem restituição" (os coeficientes a incorporam de modo empírico, NHTSA 1986, p. 2.15 e 2.16)
pub const PREMISSA_DELTA_V: &str = "e admitida a colisão central";
/// F5: a oração final da frase do ΔV, que não deixa ler o número como velocidade de tráfego.
pub const DELTA_V_NAO_E_VELOCIDADE: &str = " Nenhuma das duas é a velocidade de um veículo no tráfego ou no impacto.";
/// Crítica da F5: a oração que não deixa ler o intervalo como a incerteza do resultado (a do método e a dos coeficientes
/// tomados como exatos ficam de fora). Energia com A e B dados, energia pelo ensaio e ΔV (este no corpo do M8).
pub const RESULTADO_SEM_RIGIDEZ: &str =
    " O resultado não inclui a incerteza dos coeficientes de rigidez A e B, tomados como exatos, nem o erro do próprio método.";
pub const RESULTADO_SEM_ENSAIO: &str =
    " O resultado não inclui a incerteza dos dados do ensaio de barreira, tomados como exatos, nem o erro do próprio método.";
// fecho F5 (pendência 2): a oração final do ΔV pela origem das duas energias (`nao_inclui_do_delta_v`)
pub const RESULTADOS_SEM_RIGIDEZ: &str =
    " Os resultados não incluem a incerteza dos coeficientes de rigidez A e B, tomados como exatos, nem o erro do próprio método.";
pub const RESULTADOS_SEM_RIGIDEZ_NEM_ENSAIO: &str = " Os resultados não incluem a incerteza do que os cálculos de energia tomaram como exato (os coeficientes de rigidez A e B ou os dados do ensaio de barreira), nem o erro do próprio método.";
pub const RESULTADOS_SO_METODO: &str = " Os resultados não incluem o erro do próprio método.";

/// Fecho F5 (pendência 2): o que os resultados do ΔV não incluem, pela origem das entradas `e`: alguma de um cálculo pelo
/// ensaio → A e B ou os dados do ensaio; senão, alguma de um cálculo com A e B dados → A e B (também com a outra
/// informada: decisão do orquestrador); nenhuma de cálculo de energia (energias informadas) → só o erro do método.
pub fn nao_inclui_do_delta_v(entradas: &[EntradaVinculada]) -> &'static str {
    let origem = |id: &str| {
        entradas.iter().any(|e| e.chave == "e" && matches!(&e.procedencia, Procedencia::Calculo(c) if c.modelo_id == id))
    };
    if origem(energia::ID_ENSAIO) {
        RESULTADOS_SEM_RIGIDEZ_NEM_ENSAIO
    } else if origem(energia::ID) {
        RESULTADOS_SEM_RIGIDEZ
    } else {
        RESULTADOS_SO_METODO
    }
}

/// Fecho F5 (pendência 7e): a oração do que o resultado não inclui, a mesma da frase, para cada modelo da F5 (vazia
/// nos outros).
pub fn nao_inclui(modelo_id: &str, entradas: &[EntradaVinculada]) -> &'static str {
    match modelo_id {
        energia::ID => RESULTADO_SEM_RIGIDEZ,
        energia::ID_ENSAIO => RESULTADO_SEM_ENSAIO,
        delta_v::ID => nao_inclui_do_delta_v(entradas),
        _ => "",
    }
}

/// F5 (contrato-f5, (i)): a frase do ΔV de dois veículos (formas 3 e 4 com as duas principais). Pacote M8.
pub fn frase_delta_v(modelo: &DescricaoModelo, entradas: &[EntradaVinculada], r: &ResultadoCenario, n: u32, incertas: usize) -> String {
    let ps = calculo::saidas_principais(r, modelo);
    let (Some(s1), Some(s2)) = (ps.iter().find(|s| s.item == 0), ps.iter().find(|s| s.item == 1)) else {
        return String::new();
    };
    let com = |s: &ResultadoSaida, t: &str| formato::com_unidade(t, s.unidade);
    // ", e <premissa>" de cada entrada que ficou no padrão, na ordem canônica (a regra da F0; o ΔV não tem padrão hoje)
    let mut premissas = String::new();
    for x in &r.entradas {
        let no_padrao = entradas.iter().any(|e| e.chave == x.chave && e.item == x.item && matches!(e.procedencia, Procedencia::Padrao));
        if let Some(p) = modelo.entradas.iter().find(|d| d.chave == x.chave).and_then(|d| d.premissa.as_deref()).filter(|_| no_padrao) {
            premissas.push_str(&format!(", e {p}"));
        }
    }
    let com_incerteza = |s: &ResultadoSaida| s.desvio.v > 0.0;
    if !com_incerteza(s1) && !com_incerteza(s2) {
        // forma 4
        return format!(
            "Admitidos os valores do relatório de cálculo anexo, sem incerteza informada{premissas}, {PREMISSA_DELTA_V}, calcula-se a variação de velocidade do veículo 1 na colisão em {}, e a do veículo 2 em {}.{DELTA_V_NAO_E_VELOCIDADE}{}",
            com(s1, &s1.central.t),
            com(s2, &s2.central.t),
            nao_inclui_do_delta_v(entradas)
        );
    }
    // forma 3; o intervalo do veículo 2 com as palavras de (i) ("com intervalo de … a …"); desvio 0 sai sem intervalo
    let intervalo = |s: &ResultadoSaida, inteiro: bool| match (com_incerteza(s), inteiro) {
        (false, _) => String::new(),
        (true, true) => format!(", com intervalo de abrangência de 95 % de {} a {}", com(s, &s.percentis.p2_5.t), com(s, &s.percentis.p97_5.t)),
        (true, false) => format!(", com intervalo de {} a {}", com(s, &s.percentis.p2_5.t), com(s, &s.percentis.p97_5.t)),
    };
    let independentes = if incertas >= 2 { ", tratadas como independentes" } else { "" };
    let validas = if r.falhas.is_empty() { String::new() } else { format!(", {} válidas", formato::inteiro(u64::from(r.validas))) };
    let mut f = format!(
        "Admitidas as entradas e as distribuições do relatório de cálculo anexo{independentes}{premissas}, {PREMISSA_DELTA_V}, estima-se a variação de velocidade do veículo 1 na colisão em {}{}, e a do veículo 2 em {}{} (simulação de Monte Carlo, {} iterações{validas}).",
        com(s1, &s1.central.t),
        intervalo(s1, true),
        com(s2, &s2.central.t),
        intervalo(s2, !com_incerteza(s1)),
        formato::inteiro(u64::from(n))
    );
    f.push_str(DELTA_V_NAO_E_VELOCIDADE);
    // CONTRATO: (i) põe a oração da F3 "depois da frase" e a oração do que não inclui por último: fica entre as duas
    if com_incerteza(s1) && com_incerteza(s2) {
        f.push_str(INTERVALOS_DEPENDENTES);
    }
    f.push_str(nao_inclui_do_delta_v(entradas));
    f
}

/// A premissa do método do momentum, nas frases dos dois modelos (contrato-f3, (i); fecho F3, pendência 3).
const CONSERVACAO: &str = "e admitida a conservação da quantidade de movimento no impacto";

/// F2 (contrato-f2, (g)): a frase da evitabilidade, formas E-A (com incerteza) e E-B (sem). A probabilidade é a do
/// critério (`calculo::CONDICAO_EVITAVEL`); `incertas` como em `frase_com`. Depois dela, as orações do lado
/// (`calculo::lado_da_evitabilidade`). Dono: M2.
pub fn frase_evitabilidade(modelo: &DescricaoModelo, entradas: &[EntradaVinculada], r: &ResultadoCenario, n: u32, incertas: usize) -> String {
    let (Some(s), Some(d)) = (calculo::saida_principal(r, modelo), modelo.saidas.iter().find(|s| s.papel == PapelSaida::Principal)) else {
        return String::new();
    };
    let com = |t: &str| formato::com_unidade(t, s.unidade);
    // ", e <premissa>" de cada entrada que ficou no padrão, na ordem canônica (a regra da F0)
    let mut premissas = String::new();
    for x in &r.entradas {
        let no_padrao = entradas.iter().any(|e| e.chave == x.chave && e.item == x.item && matches!(e.procedencia, Procedencia::Padrao));
        if let Some(p) = modelo.entradas.iter().find(|d| d.chave == x.chave).and_then(|d| d.premissa.as_deref()).filter(|_| no_padrao) {
            premissas.push_str(&format!(", e {p}"));
        }
    }
    let valor = |chave: &str| {
        r.entradas.iter().find(|x| x.chave == chave && x.item == 0).map_or_else(String::new, |x| formato::com_unidade(&x.central.t, x.unidade))
    };
    let hipotese = format!(
        "e admitido que, na velocidade regulamentar de {}, o condutor perceberia o perigo no mesmo ponto, reagiria no mesmo tempo e frearia no mesmo pavimento",
        valor("v_reg")
    );
    let valores = format!("distância retroagida {}, tempo de percepção-reação {}, atrito pneu–pavimento {}", valor("dr"), valor("t_pr"), valor("mu"));
    const NAO_EXAMINA: &str =
        " A conta não examina o desvio da trajetória nem se, chegando mais tarde ao ponto de impacto, o veículo deixaria de encontrar a outra parte.";
    const INCLUI_O_ZERO: &str = " O intervalo de abrangência de 95 % da margem inclui o zero: o resultado não permite afirmar que o veículo pararia, nem que não pararia, antes de alcançar o ponto de impacto.";

    if s.desvio.v <= 0.0 {
        // E-B: o lado é o do sinal da margem
        let desfecho = if s.central.v > 0.0 {
            "pararia antes de alcançar o ponto de impacto"
        } else if s.central.v == 0.0 {
            "pararia no ponto de impacto"
        } else {
            "não pararia antes de alcançar o ponto de impacto"
        };
        let mut f = format!(
            "Admitidos os valores do relatório de cálculo anexo, sem incerteza informada{premissas}, {hipotese} ({valores}), calcula-se {}, em {}: na velocidade regulamentar, o veículo {desfecho}.",
            d.frase,
            com(&s.central.t)
        );
        if s.central.v < 0.0 {
            f.push_str(NAO_EXAMINA);
        }
        return f;
    }

    // E-A
    let independentes = if incertas >= 2 { ", tratadas como independentes" } else { "" };
    let validas = if r.falhas.is_empty() { String::new() } else { format!(", {} válidas", formato::inteiro(u64::from(r.validas))) };
    let mut f = format!(
        "Admitidas as entradas e as distribuições do relatório de cálculo anexo{independentes}{premissas}, {hipotese} (valores centrais: {valores}), estima-se {}, em {}, com intervalo de abrangência de 95 % de {} a {} (simulação de Monte Carlo, {} iterações{validas}).",
        d.frase,
        com(&s.central.t),
        com(&s.percentis.p2_5.t),
        com(&s.percentis.p97_5.t),
        formato::inteiro(u64::from(n))
    );
    let Some(p) = r.probabilidades.iter().find(|p| p.chave == calculo::CONDICAO_EVITAVEL) else { return f };
    let quanto = match p.texto.as_str() {
        "> 99 %" => "é superior a 99 %".to_string(),
        "< 1 %" => "é inferior a 1 %".to_string(),
        t => format!("é de {t}"),
    };
    f.push_str(&format!(
        " Nas mesmas condições, a probabilidade de o veículo, na velocidade regulamentar, parar antes de alcançar o ponto de impacto {quanto} ({} de {} iterações).",
        formato::inteiro(u64::from(p.favoraveis)),
        formato::inteiro(u64::from(p.validas))
    ));
    match calculo::lado_da_evitabilidade(p) {
        calculo::LadoEvitabilidade::Para => {}
        calculo::LadoEvitabilidade::Indefinido => {
            f.push_str(INCLUI_O_ZERO);
            f.push_str(NAO_EXAMINA);
        }
        calculo::LadoEvitabilidade::NaoPara => f.push_str(NAO_EXAMINA),
    }
    f
}

/// F3 (contrato-f3, (i)): a frase do momentum em duas dimensões, com as duas velocidades no impacto (formas M-A,
/// com incerteza, e M-B, sem); `incertas` e as premissas pela regra da F0; `marcadas` como em `frase_com_marcadas`
/// (a oração do sentido, contrato-f3 (i)). Dono: M3.
pub fn frase_momentum(modelo: &DescricaoModelo, entradas: &[EntradaVinculada], r: &ResultadoCenario, n: u32, incertas: usize, marcadas: &[(String, u32)]) -> String {
    frase_momentum_com(modelo, entradas, r, n, incertas, marcadas, false)
}

/// `frase_momentum` com o `indeterminado` de `frase_com_sentido`.
fn frase_momentum_com(
    modelo: &DescricaoModelo,
    entradas: &[EntradaVinculada],
    r: &ResultadoCenario,
    n: u32,
    incertas: usize,
    marcadas: &[(String, u32)],
    indeterminado: bool,
) -> String {
    let ps = calculo::saidas_principais(r, modelo);
    let (Some(s1), Some(s2)) = (ps.iter().find(|s| s.item == 0), ps.iter().find(|s| s.item == 1)) else {
        return String::new();
    };
    let com = |s: &ResultadoSaida, t: &str| formato::com_unidade(t, s.unidade);
    // ", e <premissa>" de cada entrada que ficou no padrão, na ordem canônica (a regra da F0)
    let mut premissas = String::new();
    for x in &r.entradas {
        let no_padrao = entradas.iter().any(|e| e.chave == x.chave && e.item == x.item && matches!(e.procedencia, Procedencia::Padrao));
        if let Some(p) = modelo.entradas.iter().find(|d| d.chave == x.chave).and_then(|d| d.premissa.as_deref()).filter(|_| no_padrao) {
            premissas.push_str(&format!(", e {p}"));
        }
    }
    let com_incerteza = |s: &ResultadoSaida| s.desvio.v > 0.0;
    if !com_incerteza(s1) && !com_incerteza(s2) {
        // M-B
        return format!(
            "Admitidos os valores do relatório de cálculo anexo, sem incerteza informada{premissas}, {CONSERVACAO}, calcula-se a velocidade do veículo 1 no impacto em {} e a do veículo 2 em {}.",
            com(s1, &s1.central.t),
            com(s2, &s2.central.t)
        );
    }
    // M-A; a velocidade de desvio 0 (caso degenerado) sai sem o intervalo
    let intervalo = |s: &ResultadoSaida| {
        if com_incerteza(s) {
            format!(", com intervalo de abrangência de 95 % de {} a {}", com(s, &s.percentis.p2_5.t), com(s, &s.percentis.p97_5.t))
        } else {
            String::new()
        }
    };
    let independentes = if incertas >= 2 { ", tratadas como independentes" } else { "" };
    let validas = if r.falhas.is_empty() { String::new() } else { format!(", {} válidas", formato::inteiro(u64::from(r.validas))) };
    let mut f = format!(
        "Admitidas as entradas e as distribuições do relatório de cálculo anexo{independentes}{premissas}, {CONSERVACAO}, estima-se a velocidade do veículo 1 no impacto em {}{}, e a do veículo 2 em {}{} (simulação de Monte Carlo, {} iterações{validas}).",
        com(s1, &s1.central.t),
        intervalo(s1),
        com(s2, &s2.central.t),
        intervalo(s2),
        formato::inteiro(u64::from(n))
    );
    // a oração do sentido da mesma grandeza (contrato-f3, (i)): só a velocidade com intervalo
    let sentido = |s: &ResultadoSaida| if com_incerteza(s) { sentido_na_cadeia(s, marcadas, indeterminado) } else { None };
    let plural = |t: Sentido| match t {
        Sentido::Estreito => "ficam mais estreitos que o correto (incerteza subestimada)",
        Sentido::Largo => "ficam mais largos que o correto",
        Sentido::Indeterminado => "podem ficar mais estreitos ou mais largos que o correto",
    };
    let oracao = match (sentido(s1), sentido(s2)) {
        (Some(a), Some(b)) if a == b => Some(format!("os dois intervalos {}.", plural(a))),
        (Some(a), Some(b)) => Some(format!("o intervalo do veículo 1 {} e o do veículo 2 {}.", texto_do_sentido(a), texto_do_sentido(b))),
        (Some(a), None) => Some(format!("o intervalo do veículo 1 {}.", texto_do_sentido(a))),
        (None, Some(b)) => Some(format!("o intervalo do veículo 2 {}.", texto_do_sentido(b))),
        (None, None) => None,
    };
    if let Some(o) = oracao {
        f.push_str(PREFIXO_MESMA_GRANDEZA);
        f.push_str(&o);
    }
    // fecho F3 (pendência 4): a dependência entre os dois intervalos vai com a frase ("Copiar conclusão"), não só na
    // ressalva do PDF
    if com_incerteza(s1) && com_incerteza(s2) {
        f.push_str(INTERVALOS_DEPENDENTES);
    }
    f
}

/// Fecho F3 (pendência 4): fim da frase M-A quando as duas velocidades têm incerteza.
pub const INTERVALOS_DEPENDENTES: &str = " Os dois intervalos decorrem das mesmas medidas e não são independentes entre si.";

/// F3: para onde o sorteio separado da mesma grandeza nas origens leva o intervalo de uma saída.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Sentido {
    /// as entradas marcadas pesam no mesmo sentido: a covariância ignorada é positiva
    Estreito,
    /// duas entradas marcadas, em sentidos opostos
    Largo,
    /// três ou mais, com sinais misturados
    Indeterminado,
}

/// Abre a oração do sentido (contrato-f3, (i)); segue "o intervalo …" ou, no momentum, a forma por veículo.
pub const PREFIXO_MESMA_GRANDEZA: &str = " A grandeza comum aos cálculos de origem foi sorteada em separado em cada um; se for a mesma grandeza física, ";

/// O sentido pelo sinal dos coeficientes de sensibilidade do balanço de `s` nas entradas `marcadas` (no caso
/// central). `None` com menos de duas marcadas de coeficiente não nulo (ou sem balanço).
pub fn sentido_mesma_grandeza(s: &ResultadoSaida, marcadas: &[(String, u32)]) -> Option<Sentido> {
    let sinais: Vec<bool> = s
        .balanco
        .iter()
        .filter(|l| marcadas.iter().any(|(c, i)| *c == l.chave && *i == l.item))
        .filter_map(|l| l.sensibilidade.filter(|c| *c != 0.0 && c.is_finite()))
        .map(|c| c > 0.0)
        .collect();
    if sinais.len() < 2 {
        return None;
    }
    let positivos = sinais.iter().filter(|p| **p).count();
    Some(if positivos == 0 || positivos == sinais.len() {
        Sentido::Estreito
    } else if sinais.len() == 2 {
        Sentido::Largo
    } else {
        Sentido::Indeterminado
    })
}

/// `sentido_mesma_grandeza`, com `Indeterminado` no lugar de qualquer sentido quando `indeterminado` (fecho F3,
/// pendência 1).
fn sentido_na_cadeia(s: &ResultadoSaida, marcadas: &[(String, u32)], indeterminado: bool) -> Option<Sentido> {
    sentido_mesma_grandeza(s, marcadas).map(|t| if indeterminado { Sentido::Indeterminado } else { t })
}

/// Fim da oração para um intervalo (singular): "fica mais estreito que o correto (incerteza subestimada)" etc.
pub fn texto_do_sentido(s: Sentido) -> &'static str {
    match s {
        Sentido::Estreito => "fica mais estreito que o correto (incerteza subestimada)",
        Sentido::Largo => "fica mais largo que o correto",
        Sentido::Indeterminado => "pode ficar mais estreito ou mais largo que o correto",
    }
}
