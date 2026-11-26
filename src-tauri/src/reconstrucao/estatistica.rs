//! Resumo das simulações válidas de uma saída. Contrato, (d) D-E. Dono: N1.

use super::mat;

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
/// nas duas pontas. Vale para `m ≥ 1` e `0 ≤ num ≤ den`, `den > 0`.
pub fn posicoes_do_intervalo(m: usize, num: u64, den: u64) -> (usize, usize) {
    let m = m as u64;
    // q = pM se inteiro; senão a parte inteira de pM + 1/2
    let q = (2 * num * m + den) / (2 * den);
    // r = (M − q)/2 se inteiro; senão a parte inteira de (M − q + 1)/2
    let r = (m.saturating_sub(q) + 1) / 2;
    let baixo = r.max(1);
    let alto = (baixo + q).min(m);
    (baixo as usize, alto as usize)
}

/// Média, desvio (divisor M − 1, JCGM 101 eq. 17), extremos e percentis de `ordenadas` (ordem crescente).
/// Amostra vazia: tudo NaN; de um valor só ou constante: média = o valor e desvio 0, exatos.
pub fn resumir(ordenadas: &[f64]) -> Resumo {
    let m = ordenadas.len();
    if m == 0 {
        return Resumo { media: f64::NAN, desvio: f64::NAN, minimo: f64::NAN, maximo: f64::NAN, percentis: [f64::NAN; 7] };
    }
    // CONTRATO: amostra constante (mínimo = máximo) → média = o valor, sem somar. A soma em sequência do D-E não
    // fecha com parcelas iguais de um número não diádico (200 000 × 31,4459… dá a média 1,3·10⁻¹⁰ abaixo do valor
    // e, daí, desvio 1,3·10⁻¹⁰): toda saída sem incerteza sairia "com incerteza". Nas demais amostras nada muda.
    let media = if ordenadas[0] == ordenadas[m - 1] {
        // `+ 0.0`: o zero negativo sai positivo, como na soma
        ordenadas[0] + 0.0
    } else {
        // soma em sequência, na ordem crescente: a ordem das parcelas faz parte do número
        let mut soma = 0.0;
        for y in ordenadas {
            soma += y;
        }
        soma / m as f64
    };
    let mut quadrados = 0.0;
    for y in ordenadas {
        let d = y - media;
        quadrados += d * d;
    }
    let desvio = if m > 1 { mat::raiz(quadrados / (m - 1) as f64) } else { 0.0 };
    let mut percentis = [0.0; 7];
    for (k, (num, den)) in INTERVALOS.iter().enumerate() {
        let (baixo, alto) = posicoes_do_intervalo(m, *num, *den);
        percentis[k] = ordenadas[baixo - 1];
        percentis[6 - k] = ordenadas[alto - 1];
    }
    Resumo { media, desvio, minimo: ordenadas[0], maximo: ordenadas[m - 1], percentis }
}

/// Contagens em `classes` classes de largura igual entre o mínimo e o máximo: (min, max, contagens).
/// A classe de `y` é ⌊(y − min)/largura⌋, presa na última; amostra constante cai toda na primeira.
pub fn histograma(ordenadas: &[f64], classes: usize) -> (f64, f64, Vec<u32>) {
    let mut contagens = vec![0u32; classes];
    let (Some(&min), Some(&max)) = (ordenadas.first(), ordenadas.last()) else {
        return (f64::NAN, f64::NAN, contagens);
    };
    if classes == 0 {
        return (min, max, contagens);
    }
    if max == min {
        contagens[0] = ordenadas.len() as u32;
        return (min, max, contagens);
    }
    let largura = (max - min) / classes as f64;
    for y in ordenadas {
        // o quociente não é negativo: a conversão corta para baixo (e satura, se a largura for zero)
        let classe = ((y - min) / largura) as usize;
        contagens[classe.min(classes - 1)] += 1;
    }
    (min, max, contagens)
}

/// Erro-padrão da proporção `k / m`: √(p̂(1 − p̂)/m). `m = 0` dá 0.
pub fn erro_padrao_da_proporcao(k: u32, m: u32) -> f64 {
    if m == 0 {
        return 0.0;
    }
    let p = f64::from(k) / f64::from(m);
    mat::raiz(p * (1.0 - p) / f64::from(m))
}

#[cfg(test)]
mod testes {
    use super::*;

    /// A regra do JCGM 101, 7.7.2, escrita como no texto da norma, com frações exatas (sem ponto flutuante).
    fn posicoes_pela_norma(m: u64, num: u64, den: u64) -> (u64, u64) {
        // q = pM se pM é inteiro; senão a parte inteira de pM + 1/2
        let q = if (num * m) % den == 0 { num * m / den } else { (2 * num * m + den) / (2 * den) };
        // r = (M − q)/2 se é inteiro; senão a parte inteira de (M − q + 1)/2
        let r = if (m - q) % 2 == 0 { (m - q) / 2 } else { (m - q + 1) / 2 };
        // a norma pede r de 1 a M − q
        let baixo = r.max(1);
        (baixo, (baixo + q).min(m))
    }

    /// Aceite 8: os exemplos de posições do contrato, (d) D-E, e a regra da norma em toda a faixa de tamanhos.
    #[test]
    fn posicoes_do_intervalo_simetrico() {
        assert_eq!(posicoes_do_intervalo(200_000, 19, 20), (5_000, 195_000));
        assert_eq!(posicoes_do_intervalo(200_000, 9, 10), (10_000, 190_000));
        assert_eq!(posicoes_do_intervalo(200_000, 1, 2), (50_000, 150_000));
        assert_eq!(posicoes_do_intervalo(200_000, 0, 1), (100_000, 100_000));
        assert_eq!(posicoes_do_intervalo(100_000, 19, 20), (2_500, 97_500));
        assert_eq!(posicoes_do_intervalo(99_999, 19, 20), (2_500, 97_499));
        // M − q ímpar: é onde entra o "+ 1" da norma
        assert_eq!(posicoes_do_intervalo(7, 0, 1), (4, 4));
        assert_eq!(posicoes_do_intervalo(99_999, 0, 1), (50_000, 50_000));
        assert_eq!(posicoes_do_intervalo(10, 1, 2), (3, 8));
        // pM não inteiro: q = ⌊pM + 1/2⌋ (1001 × 0,9 = 900,9 → 901; 101 × 0,5 = 50,5 → 51)
        assert_eq!(posicoes_do_intervalo(1_001, 9, 10), (50, 951));
        assert_eq!(posicoes_do_intervalo(101, 1, 2), (25, 76));
        // amostra mínima e probabilidade 1
        assert_eq!(posicoes_do_intervalo(1, 19, 20), (1, 1));
        assert_eq!(posicoes_do_intervalo(1, 0, 1), (1, 1));
        assert_eq!(posicoes_do_intervalo(1_000, 1, 1), (1, 1_000));
        for m in (1..=3_000u64).chain([99_999, 100_000, 199_999, 200_000, 999_999, 1_000_000]) {
            for (num, den) in INTERVALOS.into_iter().chain([(1, 1), (2, 3), (99, 100), (999, 1000)]) {
                let (baixo, alto) = posicoes_do_intervalo(m as usize, num, den);
                assert_eq!((baixo as u64, alto as u64), posicoes_pela_norma(m, num, den), "M = {m}, p = {num}/{den}");
                assert!(1 <= baixo && baixo <= alto && alto <= m as usize);
            }
        }
    }

    /// Aceite 8: a amostra 1..=1000 tem tudo fechado: média 500,5; variância M(M + 1)/12 com o divisor M − 1.
    #[test]
    fn resumo_da_amostra_de_um_a_mil() {
        let amostra: Vec<f64> = (1..=1000).map(f64::from).collect();
        let r = resumir(&amostra);
        assert_eq!((r.media, r.minimo, r.maximo), (500.5, 1.0, 1000.0));
        let esperado = (1000.0_f64 * 1001.0 / 12.0).sqrt();
        assert!((r.desvio / esperado - 1.0).abs() < 1e-14, "{} × {esperado}", r.desvio);
        // com o divisor M daria √((M² − 1)/12): a diferença é de 5·10⁻⁴ relativo, longe da tolerância
        assert!((r.desvio / (999_999.0_f64 / 12.0).sqrt() - 1.0).abs() > 4e-4);
        // 2,5 · 5 · 25 · 50 · 75 · 95 · 97,5: y₍₂₅₎, y₍₅₀₎, y₍₂₅₀₎, y₍₅₀₀₎, y₍₇₅₀₎, y₍₉₅₀₎, y₍₉₇₅₎
        assert_eq!(r.percentis, [25.0, 50.0, 250.0, 500.0, 750.0, 950.0, 975.0]);
        // tamanho ímpar: a mediana é o valor do meio
        assert_eq!(resumir(&amostra[..999]).percentis[3], 500.0);
        assert_eq!(resumir(&[3.0, 5.0, 11.0]).percentis[3], 5.0);
        // um valor só e nenhum
        let um = resumir(&[7.5]);
        assert_eq!((um.media, um.desvio, um.minimo, um.maximo, um.percentis), (7.5, 0.0, 7.5, 7.5, [7.5; 7]));
        let vazio = resumir(&[]);
        assert!(vazio.media.is_nan() && vazio.desvio.is_nan() && vazio.percentis.iter().all(|p| p.is_nan()));
        // constante: desvio zero exato
        assert_eq!(resumir(&[2.5; 100]).desvio, 0.0);
    }

    /// Amostra constante de um número não diádico: a soma em sequência não fecha (a conferência no fim do teste
    /// mostra o erro), e o resumo tem de dar o valor e desvio zero exatos; senão toda saída sem incerteza (cálculo
    /// de entradas fixas, saída intermediária de entradas fixas) sairia com incerteza de 10⁻¹⁰.
    #[test]
    fn amostra_constante_tem_media_e_desvio_exatos() {
        for v in [31.445_953_634_768_34, 0.8, 0.1, 113.205_433_085_166, -22.466_074_423_450_127, 2.5, 0.0] {
            for m in [2usize, 1000, 200_000] {
                let r = resumir(&vec![v; m]);
                assert_eq!((r.media.to_bits(), r.desvio.to_bits()), (v.to_bits(), 0), "{v} × {m}");
                assert_eq!((r.minimo, r.maximo, r.percentis), (v, v, [v; 7]), "{v} × {m}");
            }
        }
        // zero negativo: a média sai positiva, como na soma; desvio zero
        let r = resumir(&[-0.0; 10]);
        assert_eq!((r.media.to_bits(), r.desvio.to_bits()), (0, 0));
        // o teste mede: pela soma em sequência a média de 200 000 parcelas iguais não é a parcela
        let v: f64 = 31.445_953_634_768_34;
        let mut soma = 0.0;
        for _ in 0..200_000 {
            soma += v;
        }
        assert!((soma / 200_000.0 - v).abs() > 1e-11);
        // quase constante não é constante: um valor 1 ulp acima e a conta é a do D-E, soma e tudo
        let mut quase = vec![v; 1000];
        quase[999] = f64::from_bits(v.to_bits() + 1);
        let mut soma = 0.0;
        for y in &quase {
            soma += y;
        }
        let r = resumir(&quase);
        assert_eq!(r.media.to_bits(), (soma / 1000.0).to_bits());
        assert!(r.desvio > 0.0);
    }

    /// A soma é em sequência, na ordem crescente: outra ordem das parcelas dá outro último bit.
    #[test]
    fn media_e_a_soma_em_ordem_crescente() {
        // 1 + 1 + 10¹⁶ = 10¹⁶ + 2; ao contrário, cada 1 some no arredondamento de 10¹⁶ + 1
        let amostra = [1.0, 1.0, 1e16];
        let em_ordem: f64 = ((1.0 + 1.0) + 1e16) / 3.0;
        assert_eq!(resumir(&amostra).media.to_bits(), em_ordem.to_bits());
        let ao_contrario: f64 = ((1e16 + 1.0) + 1.0) / 3.0;
        assert_ne!(em_ordem.to_bits(), ao_contrario.to_bits());
    }

    /// Aceite 8: o histograma soma M, o máximo cai na última classe e a amostra constante cai toda na primeira.
    #[test]
    fn histograma_de_classes_iguais() {
        let amostra: Vec<f64> = (1..=1000).map(f64::from).collect();
        let (min, max, contagens) = histograma(&amostra, 50);
        assert_eq!((min, max, contagens.len()), (1.0, 1000.0, 50));
        assert_eq!(contagens.iter().sum::<u32>(), 1000);
        // largura 19,98: a classe 0 vai de 1 a 20,98 (20 valores) e a última, de 980,02 a 1000 (20 valores)
        assert_eq!((contagens[0], contagens[49]), (20, 20));
        assert!(contagens.iter().all(|c| *c == 20));
        // o máximo sozinho: sem a trava cairia na classe 50, fora do vetor
        let (_, _, c) = histograma(&[0.0, 0.0, 0.0, 10.0], 5);
        assert_eq!(c, [3, 0, 0, 0, 1]);
        // fronteira de classe: o valor na borda vai para a classe de cima
        let (_, _, c) = histograma(&[0.0, 1.0, 2.0, 2.5, 4.0], 4);
        assert_eq!(c, [1, 1, 2, 1]);
        // constante
        let (min, max, c) = histograma(&[2.5; 7], 50);
        assert_eq!((min, max, c[0], c.iter().sum::<u32>()), (2.5, 2.5, 7, 7));
        // negativa e com valores repetidos
        let (min, max, c) = histograma(&[-3.0, -3.0, -1.0, 0.0, 1.0, 1.0], 2);
        assert_eq!((min, max, c), (-3.0, 1.0, vec![2, 4]));
        // vazia
        let (min, max, c) = histograma(&[], 3);
        assert!(min.is_nan() && max.is_nan() && c == [0, 0, 0]);
    }

    #[test]
    fn erro_padrao_de_uma_proporcao() {
        // 0,5 em 10 000: √(0,25/10 000) = 0,005
        assert!((erro_padrao_da_proporcao(5_000, 10_000) / 0.005 - 1.0).abs() < 1e-15);
        // 124 318 em 200 000 (a fixture): √(0,62159 × 0,37841/200 000) = 0,001 084 471 9 ("0,11 %")
        let e = erro_padrao_da_proporcao(124_318, 200_000);
        assert!((e - 0.001_084_471_9).abs() < 1e-10, "{e}");
        assert_eq!(erro_padrao_da_proporcao(0, 1_000), 0.0);
        assert_eq!(erro_padrao_da_proporcao(1_000, 1_000), 0.0);
        assert_eq!(erro_padrao_da_proporcao(0, 0), 0.0);
        // simétrico em k e M − k; e cai com √M
        let (a, b) = (erro_padrao_da_proporcao(300, 1_000), erro_padrao_da_proporcao(700, 1_000));
        assert!((a / b - 1.0).abs() < 1e-15 && (a - 0.014_491_376_7).abs() < 1e-10);
        assert!((erro_padrao_da_proporcao(30_000, 100_000) * 10.0 / a - 1.0).abs() < 1e-14);
    }
}
