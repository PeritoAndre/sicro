//! Conferência analítica: propagação de primeira ordem do GUM (JCGM 100:2008, 5.1.2), com a diferença numérica
//! de 5.1.3, nota 2: `Zᵢ = ½·[f(xᵢ + u(xᵢ)) − f(xᵢ − u(xᵢ))]`, `uᵢ(y) = |Zᵢ|`, `u_c² = Σ Zᵢ²`. Contrato, (d) D-P.
//! Dono: N1.

use crate::error::Result;

use super::avisos::{self, codigo, falha};
use super::medida::Z_975;
use super::motor::{self, Fonte, GumBruto, LinhaGum, Problema};
use super::{distribuicao, grandeza, mat};

/// O caso central: de cada entrada, a esperança (`centrais`, na unidade dela; `centrais_si`, convertida) e a
/// incerteza-padrão (`incertezas`, na unidade dela); `y` = o modelo no centro (SI). A entrada encadeada entra em
/// SI: centro = caso central da saída da origem; incerteza = incerteza combinada da origem para essa saída.
pub(crate) struct Centro {
    pub centrais: Vec<f64>,
    pub centrais_si: Vec<f64>,
    pub incertezas: Vec<f64>,
    pub y: Vec<f64>,
}

/// Erro `centro_fora_do_dominio`, com o detalhe `entrada <chave> <item>` (o centro da entrada sai do domínio),
/// `origem <chave> <item>` (o cálculo de origem dessa entrada não tem caso central) ou `modelo <falha>`.
pub(crate) fn centro(p: &Problema) -> Result<Centro> {
    let n = p.entradas.len();
    let (mut centrais, mut centrais_si, mut incertezas) = (Vec::with_capacity(n), Vec::with_capacity(n), Vec::with_capacity(n));
    for e in &p.entradas {
        let (c, c_si, u) = match &e.fonte {
            Fonte::Parametrica(d) => {
                let c = distribuicao::media(d)?;
                (c, grandeza::para_si(e.unidade, c), distribuicao::desvio(d)?)
            }
            Fonte::Encadeada { origem, saida } => {
                let Ok(co) = centro(origem) else {
                    return Err(avisos::erro(codigo::CENTRO_FORA_DO_DOMINIO, &format!("origem {} {}", e.chave, e.item)));
                };
                let g = propagar_no_centro(origem, &co, *saida);
                (g.central, g.central, g.incerteza_combinada)
            }
        };
        if !motor::no_dominio(&e.dominio, c_si) {
            return Err(avisos::erro(codigo::CENTRO_FORA_DO_DOMINIO, &format!("entrada {} {}", e.chave, e.item)));
        }
        centrais.push(c);
        centrais_si.push(c_si);
        incertezas.push(u);
    }
    let mut y = vec![0.0; p.forma.saidas().len()];
    if let Err(c) = motor::avaliar(p, &centrais_si, &mut y) {
        // fecho F5 (VF4-3): sem limite de aderência (guinada e curva), o problema aponta o μ
        let detalhe = if c == falha::ADERENCIA_NAO_POSITIVA && p.forma.entrada("mu", 0).is_some() { "entrada mu 0".to_string() } else { format!("modelo {c}") };
        return Err(avisos::erro(codigo::CENTRO_FORA_DO_DOMINIO, &detalhe));
    }
    Ok(Centro { centrais, centrais_si, incertezas, y })
}

/// O balanço da saída `saida` em torno do centro já calculado.
pub(crate) fn propagar_no_centro(p: &Problema, c: &Centro, saida: usize) -> GumBruto {
    let central = c.y[saida];
    let mut x = c.centrais_si.clone();
    let mut y = vec![0.0; c.y.len()];
    let mut soma = 0.0;
    let mut linhas = Vec::with_capacity(p.entradas.len());
    for (i, e) in p.entradas.iter().enumerate() {
        let u = c.incertezas[i];
        let mut z = None;
        if u > 0.0 {
            // f com a entrada `i` deslocada de ±u; `None` se sai do domínio ou o modelo falha
            let mut lado = |deslocado: f64| -> Option<f64> {
                let v = match &e.fonte {
                    Fonte::Parametrica(_) => grandeza::para_si(e.unidade, deslocado),
                    Fonte::Encadeada { .. } => deslocado,
                };
                if !motor::no_dominio(&e.dominio, v) {
                    return None;
                }
                x[i] = v;
                motor::avaliar(p, &x, &mut y).ok().map(|()| y[saida])
            };
            let (mais, menos) = (lado(c.centrais[i] + u), lado(c.centrais[i] - u));
            x[i] = c.centrais_si[i];
            z = match (mais, menos) {
                (Some(a), Some(b)) => Some((a - b) / 2.0),
                (Some(a), None) => Some(a - central),
                (None, Some(b)) => Some(central - b),
                (None, None) => None,
            };
        }
        if let Some(z) = z {
            soma += z * z;
        }
        linhas.push(LinhaGum { incerteza: u, z });
    }
    GumBruto { central, incerteza_combinada: mat::raiz(soma), linhas }
}

/// Balanço de incerteza da saída `saida` (posição na forma) no caso central.
pub fn propagar(problema: &Problema, saida: usize) -> Result<GumBruto> {
    motor::conferir(problema)?;
    if saida >= problema.forma.saidas().len() {
        return Err(avisos::erro(codigo::CONFIG_INVALIDA, "saída"));
    }
    Ok(propagar_no_centro(problema, &centro(problema)?, saida))
}

/// Intervalo do GUM, em SI: `y_c ± Z_975·u_c` (a constante de `medida`, nunca `phi_inv(0.975)`).
// CONTRATO: função nova. O D-P deixa o intervalo para a montagem (C1), mas o aceite 4 do N1 pede um teste dos
// bits de `Z_975` nele: a conta fica aqui, num lugar só, e a montagem converte as pontas para a exibição.
pub fn intervalo(g: &GumBruto) -> (f64, f64) {
    (g.central - Z_975 * g.incerteza_combinada, g.central + Z_975 * g.incerteza_combinada)
}
