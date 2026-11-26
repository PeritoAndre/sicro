//! Ponto de virada: o valor de uma entrada, com as outras no centro, em que a condição muda de lado.
//! Varredura do domínio em 256 passos (a ponta aberta entra a 2⁻³⁰ do domínio) e bisseção de 60 passos, na saída
//! da condição. Contrato, (d) D-T. Dono: N1.

use crate::models::reconstrucao::EstadoVirada;

use super::motor::{self, CondicaoSi, Fonte, Problema, ViradaBruta};
use super::{distribuicao, grandeza, gum};

/// Passos da grade sobre o domínio da entrada.
const PASSOS: usize = 256;
/// Recuo da ponta aberta do domínio, em fração da largura: 2⁻³⁰.
const RECUO_DA_PONTA_ABERTA: f64 = 1.0 / 1_073_741_824.0;
/// Passos da bisseção.
const BISSECOES: usize = 60;

/// Procura a virada da condição `condicao` (posição em `condicoes`) movendo a entrada `entrada` (posição na forma).
// CONTRATO: a assinatura não recebe as faixas. A da entrada paramétrica é `distribuicao::faixa`; a da encadeada
// (percentis da saída da origem) depende do Monte Carlo e só o `motor::resolver` tem: aqui ela entra sem faixa
// própria (−∞, +∞), e toda virada dela sai `na_faixa`. O estado que vale é o de `Bruto.viradas`.
pub fn procurar(problema: &Problema, condicoes: &[CondicaoSi], condicao: usize, entrada: usize) -> ViradaBruta {
    let nao_vira = ViradaBruta { condicao, entrada, estado: EstadoVirada::NaoVira, valor: None };
    let (Some(c), Some(e)) = (condicoes.get(condicao), problema.entradas.get(entrada)) else {
        return nao_vira;
    };
    if c.saida >= problema.forma.saidas().len() || !c.valor.is_finite() || motor::conferir(problema).is_err() {
        return nao_vira;
    }
    let Ok(centro) = gum::centro(problema) else {
        return nao_vira;
    };
    let faixa = match &e.fonte {
        Fonte::Parametrica(d) => distribuicao::faixa(d),
        Fonte::Encadeada { .. } => (f64::NEG_INFINITY, f64::INFINITY),
    };
    procurar_no_centro(problema, &centro.centrais_si, faixa, c, condicao, entrada)
}

/// A procura, com o centro (SI) e a faixa da entrada (na unidade dela) já calculados.
pub(crate) fn procurar_no_centro(p: &Problema, centro: &[f64], faixa: (f64, f64), c: &CondicaoSi, condicao: usize, entrada: usize) -> ViradaBruta {
    let nao_vira = ViradaBruta { condicao, entrada, estado: EstadoVirada::NaoVira, valor: None };
    let e = &p.entradas[entrada];
    let (a, b) = (e.dominio.min, e.dominio.max);
    if !(a.is_finite() && b.is_finite() && a < b) {
        return nao_vira;
    }
    let mut x = centro.to_vec();
    let mut y = vec![0.0; p.forma.saidas().len()];
    // g(v) = saída da condição − valor, com a entrada em `v` (SI); `None` fora do domínio ou onde o modelo falha
    let mut g = |v: f64| -> Option<f64> {
        if !motor::no_dominio(&e.dominio, v) {
            return None;
        }
        x[entrada] = v;
        motor::avaliar(p, &x, &mut y).ok().map(|()| y[c.saida] - c.valor)
    };

    // grade: as pontas são as do domínio (a fechada, exata; a aberta, recuada) e o miolo, a + (b − a)·k/256
    // CONTRATO: o D-T escreve x₂₅₆ = a + (b − a)·256/256; aqui é `b` exato. Com `a` e `b` de ordens diferentes a
    // conta em f64 pode passar de `b` em 1 ulp, e o último ponto da grade cairia fora do domínio.
    let largura = b - a;
    let mut pontos: Vec<(f64, f64)> = Vec::with_capacity(PASSOS + 1);
    for k in 0..=PASSOS {
        let v = if k == 0 {
            if e.dominio.min_aberto {
                a + largura * RECUO_DA_PONTA_ABERTA
            } else {
                a
            }
        } else if k == PASSOS {
            if e.dominio.max_aberto {
                b - largura * RECUO_DA_PONTA_ABERTA
            } else {
                b
            }
        } else {
            a + largura * k as f64 / PASSOS as f64
        };
        if let Some(gv) = g(v) {
            pontos.push((v, gv));
        }
    }

    // candidatos entre pontos válidos consecutivos: raiz exata num ponto (lo = hi) ou troca de sinal; fica o de
    // ponto médio mais perto do centro e, no empate, o de x maior
    let alvo = centro[entrada];
    let mut escolhido: Option<(f64, f64, f64)> = None; // (lo, hi, g(lo))
    let mut melhor = (f64::INFINITY, f64::NEG_INFINITY); // (distância, ponto médio)
    let mut candidato = |lo: f64, hi: f64, g_lo: f64| {
        let meio = (lo + hi) / 2.0;
        let distancia = (meio - alvo).abs();
        if distancia < melhor.0 || (distancia == melhor.0 && meio > melhor.1) {
            melhor = (distancia, meio);
            escolhido = Some((lo, hi, g_lo));
        }
    };
    for (i, &(v, gv)) in pontos.iter().enumerate() {
        if gv == 0.0 {
            candidato(v, v, gv);
        } else if let Some(&(w, gw)) = pontos.get(i + 1) {
            // sinais opostos: o g·g < 0 do contrato, sem o produto de dois números pequenos virar zero
            if (gv < 0.0 && gw > 0.0) || (gv > 0.0 && gw < 0.0) {
                candidato(v, w, gv);
            }
        }
    }
    let Some((mut lo, mut hi, mut g_lo)) = escolhido else {
        return nao_vira;
    };

    let mut raiz = None;
    if lo == hi {
        raiz = Some(lo);
    } else {
        for _ in 0..BISSECOES {
            let m = (lo + hi) / 2.0;
            let Some(gm) = g(m) else {
                return nao_vira;
            };
            if gm == 0.0 {
                raiz = Some(m);
                break;
            }
            // fica o lado em que o sinal troca
            if (g_lo < 0.0) != (gm < 0.0) {
                hi = m;
            } else {
                lo = m;
                g_lo = gm;
            }
        }
    }
    let raiz = raiz.unwrap_or((lo + hi) / 2.0);

    // na unidade da entrada (a encadeada fica em SI)
    let valor = match &e.fonte {
        Fonte::Parametrica(_) => grandeza::de_si(e.unidade, raiz),
        Fonte::Encadeada { .. } => raiz,
    };
    let estado = if faixa.0 <= valor && valor <= faixa.1 { EstadoVirada::NaFaixa } else { EstadoVirada::ForaDaFaixa };
    ViradaBruta { condicao, entrada, estado, valor: Some(valor) }
}
