//! Resumo das simulações válidas de uma saída. Contrato, (d) D-E. Dono: N1.

/// Probabilidade de abrangência (numerador, denominador) do intervalo que dá cada par de percentis:
/// 95 % → 2,5 e 97,5; 90 % → 5 e 95; 50 % → 25 e 75; 0 → a mediana.
pub const INTERVALOS: [(u64, u64); 4] = [(19, 20), (9, 10), (1, 2), (0, 1)];

#[derive(Debug, Clone, PartialEq)]
pub struct Resumo {
    pub media: f64,
    pub desvio: f64,
    pub minimo: f64,
    pub maximo: f64,
    /// 2,5 · 5 · 25 · 50 · 75 · 95 · 97,5.
    pub percentis: [f64; 7],
}

/// Extremos do intervalo de abrangência probabilisticamente simétrico de probabilidade `num/den` (JCGM 101:2008,
/// 7.7.2), como posições (base 1) na amostra ordenada de tamanho `m`, em aritmética inteira. `0/1` dá a mediana
/// nas duas pontas.
pub fn posicoes_do_intervalo(_m: usize, _num: u64, _den: u64) -> (usize, usize) {
    todo!("fecho F0: N1 (estatistica::posicoes_do_intervalo)")
}

/// Média, desvio (divisor M − 1, JCGM 101 eq. 17), extremos e percentis de `ordenadas` (ordem crescente).
pub fn resumir(_ordenadas: &[f64]) -> Resumo {
    todo!("fecho F0: N1 (estatistica::resumir)")
}

/// Contagens em `classes` classes de largura igual entre o mínimo e o máximo: (min, max, contagens).
pub fn histograma(_ordenadas: &[f64], _classes: usize) -> (f64, f64, Vec<u32>) {
    todo!("fecho F0: N1 (estatistica::histograma)")
}

/// Erro-padrão da proporção `k / m`: √(p̂(1 − p̂)/m).
pub fn erro_padrao_da_proporcao(_k: u32, _m: u32) -> f64 {
    todo!("fecho F0: N1 (estatistica::erro_padrao_da_proporcao)")
}
