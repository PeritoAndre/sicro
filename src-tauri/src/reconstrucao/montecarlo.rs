//! Laço do Monte Carlo: sorteia cada entrada no seu subfluxo (em blocos, por `Subfluxo::preencher`), converte
//! para o SI, confere o domínio e avalia o modelo. Uma thread, ordem fixa. Iteração fora do domínio é contada com
//! o motivo. Contrato, (d) D-M. Dono: N1.

use crate::error::Result;
use crate::models::reconstrucao::{Distribuicao, N_MAX, N_MIN, VALIDAS_MIN};

use super::avisos::{self, codigo, falha};
use super::gerador::Subfluxo;
use super::motor::{self, Fonte, Problema};
use super::{distribuicao, grandeza};

/// Saídas em SI de cada iteração válida, na ordem das iterações, e as falhas por código (ordem de `avisos::FALHAS`).
#[derive(Debug, Clone, PartialEq)]
pub struct Amostras {
    pub n: u32,
    pub validas: u32,
    pub falhas: Vec<(String, u32)>,
    /// `saidas[j][k]` = saída `j` na k-ésima iteração válida.
    pub saidas: Vec<Vec<f64>>,
}

/// Falhas acima desta fração de `n` (1/20 = 5 %) dão erro `amostras_insuficientes`: a distribuição declarada
/// deixaria de ser a usada. Limiar de projeto.
pub const FALHAS_MAX_DIVISOR: u32 = 20;

/// Teto de memória: números guardados (iterações × saídas). Acima dele, erro `memoria`, antes de alocar.
pub const VALORES_MAX: u64 = 4_000_000;

/// Iterações por bloco de trabalho. O resultado não depende deste número (teste `resultado_nao_depende_do_bloco`).
pub(crate) const BLOCO: usize = 4096;

/// De onde vem o valor de uma entrada, pronto para o laço.
enum Origem<'a> {
    /// Entrada fixa, já em SI: não gasta sorteio.
    Fixa(f64),
    Sorteada(Subfluxo, &'a Distribuicao),
    /// A saída `.1` do cálculo de origem, reavaliado nos subfluxos dele na mesma iteração.
    Encadeada(Box<Avaliador<'a>>, usize),
}

/// Avalia um problema bloco a bloco. Depois de `avaliar(de, len)`: `motivo[k]` = falha da iteração `de + k`
/// (a primeira, na ordem canônica das entradas e depois o modelo) e, nas válidas, `y[j][k]` = saída `j`.
struct Avaliador<'a> {
    problema: &'a Problema,
    origens: Vec<Origem<'a>>,
    u: Vec<f64>,
    x: Vec<Vec<f64>>,
    y: Vec<Vec<f64>>,
    motivo: Vec<Option<&'static str>>,
    xk: Vec<f64>,
    yk: Vec<f64>,
}

impl<'a> Avaliador<'a> {
    fn novo(problema: &'a Problema, bloco: usize) -> Self {
        let origens = problema
            .entradas
            .iter()
            .map(|e| match &e.fonte {
                Fonte::Parametrica(Distribuicao::Fixo { valor }) => Origem::Fixa(grandeza::para_si(e.unidade, *valor)),
                Fonte::Parametrica(d) => Origem::Sorteada(Subfluxo::novo(problema.semente, &e.chave, e.item), d),
                Fonte::Encadeada { origem, saida } => Origem::Encadeada(Box::new(Avaliador::novo(origem, bloco)), *saida),
            })
            .collect();
        let (entradas, saidas) = (problema.entradas.len(), problema.forma.saidas().len());
        Avaliador {
            problema,
            origens,
            u: vec![0.0; bloco],
            x: vec![vec![0.0; bloco]; entradas],
            y: vec![vec![0.0; bloco]; saidas],
            motivo: vec![None; bloco],
            xk: vec![0.0; entradas],
            yk: vec![0.0; saidas],
        }
    }

    /// Iterações `de..de + len` (`len` até o tamanho do bloco).
    fn avaliar(&mut self, de: u64, len: usize) {
        let problema = self.problema;
        let Avaliador { origens, u, x, y, motivo, xk, yk, .. } = self;
        motivo[..len].fill(None);
        for ((origem, e), xi) in origens.iter_mut().zip(&problema.entradas).zip(x.iter_mut()) {
            match origem {
                Origem::Fixa(v) => {
                    xi[..len].fill(*v);
                    if !motor::no_dominio(&e.dominio, *v) {
                        marcar_todas(&mut motivo[..len], falha::ENTRADA_FORA_DO_DOMINIO);
                    }
                }
                Origem::Sorteada(subfluxo, d) => {
                    subfluxo.preencher(de, &mut u[..len]);
                    for k in 0..len {
                        // `conferir` recusa a paramétrica encadeada antes; se chegasse, NaN sai do domínio e conta falha
                        let v = grandeza::para_si(e.unidade, distribuicao::quantil(d, u[k]).unwrap_or(f64::NAN));
                        xi[k] = v;
                        if motivo[k].is_none() && !motor::no_dominio(&e.dominio, v) {
                            motivo[k] = Some(falha::ENTRADA_FORA_DO_DOMINIO);
                        }
                    }
                }
                Origem::Encadeada(origem, saida) => {
                    origem.avaliar(de, len);
                    for k in 0..len {
                        // a saída da origem já está em SI
                        let v = if origem.motivo[k].is_some() { f64::NAN } else { origem.y[*saida][k] };
                        xi[k] = v;
                        if motivo[k].is_none() {
                            if origem.motivo[k].is_some() {
                                motivo[k] = Some(falha::ORIGEM);
                            } else if !motor::no_dominio(&e.dominio, v) {
                                motivo[k] = Some(falha::ENTRADA_FORA_DO_DOMINIO);
                            }
                        }
                    }
                }
            }
        }
        for k in 0..len {
            if motivo[k].is_some() {
                continue;
            }
            for (v, xi) in xk.iter_mut().zip(x.iter()) {
                *v = xi[k];
            }
            match motor::avaliar(problema, &xk[..], &mut yk[..]) {
                Err(c) => motivo[k] = Some(c),
                Ok(()) => {
                    for (yj, v) in y.iter_mut().zip(yk.iter()) {
                        yj[k] = *v;
                    }
                }
            }
        }
    }
}

fn marcar_todas(motivo: &mut [Option<&'static str>], c: &'static str) {
    for m in motivo.iter_mut().filter(|m| m.is_none()) {
        *m = Some(c);
    }
}

/// `n` fora de `N_MIN..=N_MAX` → `config_invalida`.
pub(crate) fn conferir_n(n: u32) -> Result<()> {
    if (N_MIN..=N_MAX).contains(&n) {
        Ok(())
    } else {
        Err(avisos::erro(codigo::CONFIG_INVALIDA, "iterações"))
    }
}

/// `n × saídas` acima de `VALORES_MAX` → `memoria`.
pub(crate) fn conferir_teto(n: u32, saidas: usize) -> Result<()> {
    if u64::from(n) * saidas as u64 > VALORES_MAX {
        Err(avisos::erro(codigo::MEMORIA, ""))
    } else {
        Ok(())
    }
}

/// O laço: `n` iterações em blocos de `bloco`, guardando das válidas as saídas de `quais` (na ordem das
/// iterações). Devolve (válidas, falhas por código, amostras). Falhas na ordem de `avisos::FALHAS`.
// CONTRATO: o D-M só fala dos códigos de `avisos::FALHAS`. Código que um modelo devolva fora dessa lista vem
// depois deles, na ordem em que apareceu: contado, nunca descartado.
fn rodar(problema: &Problema, n: u32, bloco: usize, quais: &[usize]) -> (u32, Vec<(String, u32)>, Vec<Vec<f64>>) {
    let bloco = bloco.max(1);
    let mut avaliador = Avaliador::novo(problema, bloco);
    let mut amostras: Vec<Vec<f64>> = quais.iter().map(|_| Vec::with_capacity(n as usize)).collect();
    let mut contagem: Vec<(&'static str, u32)> = Vec::new();
    let mut validas = 0u32;
    let mut de = 0u64;
    while de < u64::from(n) {
        let len = bloco.min((u64::from(n) - de) as usize);
        avaliador.avaliar(de, len);
        for k in 0..len {
            match avaliador.motivo[k] {
                None => {
                    validas += 1;
                    for (a, j) in amostras.iter_mut().zip(quais) {
                        a.push(avaliador.y[*j][k]);
                    }
                }
                Some(c) => match contagem.iter_mut().find(|(x, _)| *x == c) {
                    Some((_, vezes)) => *vezes += 1,
                    None => contagem.push((c, 1)),
                },
            }
        }
        de += len as u64;
    }
    let mut falhas: Vec<(String, u32)> = Vec::with_capacity(contagem.len());
    for (c, _) in avisos::FALHAS {
        if let Some((_, vezes)) = contagem.iter().find(|(x, _)| x == c) {
            falhas.push((c.to_string(), *vezes));
        }
    }
    for (c, vezes) in &contagem {
        if !avisos::FALHAS.iter().any(|(x, _)| x == c) {
            falhas.push((c.to_string(), *vezes));
        }
    }
    (validas, falhas, amostras)
}

/// `simular` sem as conferências de entrada, com o tamanho do bloco à escolha (o resultado não depende dele).
pub(crate) fn simular_em_blocos(problema: &Problema, n: u32, bloco: usize) -> Result<Amostras> {
    let quais: Vec<usize> = (0..problema.forma.saidas().len()).collect();
    let (validas, falhas, saidas) = rodar(problema, n, bloco, &quais);
    let falhadas = n - validas;
    if validas < VALIDAS_MIN {
        return Err(avisos::erro(codigo::AMOSTRAS_INSUFICIENTES, &format!("{validas} válidas")));
    }
    // acima de 5 % (5 % exatos passam)
    if u64::from(falhadas) * u64::from(FALHAS_MAX_DIVISOR) > u64::from(n) {
        return Err(avisos::erro(codigo::AMOSTRAS_INSUFICIENTES, &format!("{falhadas} falhas em {n}")));
    }
    Ok(Amostras { n, validas, falhas, saidas })
}

/// As amostras válidas da saída `saida` do problema rodado sozinho com `n` iterações, na ordem das iterações
/// (para a faixa da entrada encadeada). Sem os limiares de `simular`: quem chama já rodou o destino.
pub(crate) fn saida_sozinha(problema: &Problema, saida: usize, n: u32) -> Vec<f64> {
    rodar(problema, n, BLOCO, &[saida]).2.pop().unwrap_or_default()
}

/// Roda `n` iterações do problema. Erro `memoria` acima do teto, `config_invalida` com `n` fora da faixa,
/// `amostras_insuficientes` com menos de `VALIDAS_MIN` válidas ou com falhas acima de `n / FALHAS_MAX_DIVISOR`.
pub fn simular(problema: &Problema, n: u32) -> Result<Amostras> {
    conferir_n(n)?;
    motor::conferir(problema)?;
    conferir_teto(n, problema.forma.saidas().len())?;
    simular_em_blocos(problema, n, BLOCO)
}
