//! Números e datas em pt-BR e o arredondamento pela incerteza (GUM 7.2.6: incerteza com até dois algarismos
//! significativos; o valor na mesma casa). Contrato, (d) D-A. Todo arredondamento usa a formatação decimal do
//! Rust: ao mais próximo, sobre o valor binário exato do f64, empate para o par; igual em toda plataforma.
//! Sinal de menos = U+2212 (o hífen é pontuação). Dono: abertura.

use chrono::{DateTime, FixedOffset, Utc};

use crate::models::reconstrucao::{Numero, Unidade};

use super::grandeza;

/// Sinal de menos de todo texto de número.
pub const MENOS: char = '\u{2212}';

/// Casas decimais aceitas (negativa = dezenas, centenas…).
const CASAS_MAX: i32 = 12;

/// 10^k exato em f64 para 0 ≤ k ≤ 22.
fn dez_a(k: i32) -> f64 {
    let mut p = 1.0_f64;
    for _ in 0..k {
        p *= 10.0;
    }
    p
}

/// Sinal do texto: zero não tem sinal ("-0,0" → "0,0") e o menos é U+2212 ("-2,5" → "−2,5").
fn com_sinal(s: String) -> String {
    match s.strip_prefix('-') {
        Some(resto) if resto.chars().all(|c| c == '0' || c == ',') => resto.to_string(),
        Some(resto) => format!("{MENOS}{resto}"),
        None => s,
    }
}

/// `x` com `casas` decimais, vírgula decimal, sem separador de milhar. `casas` negativa arredonda na dezena,
/// centena… ("1230"). Não finito → "—".
pub fn arredondar(x: f64, casas: i32) -> String {
    if !x.is_finite() {
        return "—".to_string();
    }
    let casas = casas.clamp(-CASAS_MAX, CASAS_MAX);
    let s = if casas >= 0 {
        format!("{:.*}", casas as usize, x).replace('.', ",")
    } else {
        let k = -casas;
        let inteiro = format!("{:.0}", x / dez_a(k));
        if inteiro == "0" || inteiro == "-0" {
            inteiro
        } else {
            format!("{inteiro}{}", "0".repeat(k as usize))
        }
    };
    com_sinal(s)
}

/// Expoente decimal de `x` depois de arredondado a `n` algarismos significativos (9,96 com 2 → 1).
fn expoente(x: f64, n: u32) -> i32 {
    let s = format!("{:.*e}", (n.max(1) - 1) as usize, x.abs());
    s.rsplit('e').next().and_then(|e| e.parse::<i32>().ok()).unwrap_or(0)
}

/// Casa decimal do segundo algarismo significativo da incerteza `u` (4,41 → 1; 0,0996 → 2; 123,4 → −1).
/// `None` se `u` é zero, negativa ou não finita.
pub fn casas_pela_incerteza(u: f64) -> Option<i32> {
    if !(u.is_finite() && u > 0.0) {
        return None;
    }
    Some((1 - expoente(u, 2)).clamp(-CASAS_MAX, CASAS_MAX))
}

/// Casas para mostrar `x` com `n` algarismos significativos (zero → `n − 1` casas).
pub fn casas_significativas(x: f64, n: u32) -> i32 {
    if !(x.is_finite() && x != 0.0) {
        return (n.max(1) - 1) as i32;
    }
    (n.max(1) as i32 - 1 - expoente(x, n)).clamp(-CASAS_MAX, CASAS_MAX)
}

/// `x` com `n` algarismos significativos.
pub fn significativos(x: f64, n: u32) -> String {
    arredondar(x, casas_significativas(x, n))
}

/// Casas de um valor cuja incerteza-padrão é `u`: as da incerteza; sem incerteza, 4 algarismos significativos.
pub fn casas_do_valor(x: f64, u: f64) -> i32 {
    casas_pela_incerteza(u).unwrap_or_else(|| casas_significativas(x, 4))
}

/// Valor e texto, com `casas` decimais.
pub fn numero(x: f64, casas: i32) -> Numero {
    Numero { v: x, t: arredondar(x, casas) }
}

/// O número como foi digitado: a menor escrita decimal que volta ao mesmo f64, com vírgula ("0,7", "27,5", "100").
/// Só para o que o perito digitou ou a biblioteca traz: número calculado sai com 17 algarismos.
pub fn curto(x: f64) -> String {
    if !x.is_finite() {
        return "—".to_string();
    }
    com_sinal(format!("{x}").replace('.', ","))
}

/// Número na memória de cálculo: seis algarismos significativos, sem zeros à direita ("0,8", "63", "31,446",
/// "0,72985"). O valor digitado sai como digitado; o calculado guarda algarismos para a conta fechar na
/// calculadora (GUM 7.2.6: "reter algarismos adicionais para evitar erros de arredondamento nos cálculos subsequentes").
pub fn memoria(x: f64) -> String {
    let s = significativos(x, 6);
    if s.contains(',') {
        s.trim_end_matches('0').trim_end_matches(',').to_string()
    } else {
        s
    }
}

/// Faixa "a – b" (travessão entre espaços); com valor negativo, "a a b" ("−3 a −1").
pub fn faixa(a: &str, b: &str) -> String {
    if a.starts_with(MENOS) || b.starts_with(MENOS) {
        format!("{a} a {b}")
    } else {
        format!("{a} – {b}")
    }
}

/// Faixa do destaque, "a–b" (travessão sem espaços); com valor negativo, "a a b".
pub fn faixa_curta(a: &str, b: &str) -> String {
    if a.starts_with(MENOS) || b.starts_with(MENOS) {
        format!("{a} a {b}")
    } else {
        format!("{a}–{b}")
    }
}

/// Contagem com ponto de milhar ("200.000").
pub fn inteiro(n: u64) -> String {
    let d = n.to_string();
    let mut s = String::with_capacity(d.len() + d.len() / 3);
    for (i, c) in d.chars().enumerate() {
        if i > 0 && (d.len() - i) % 3 == 0 {
            s.push('.');
        }
        s.push(c);
    }
    s
}

/// Probabilidade em porcentagem inteira; nunca "0 %" nem "100 %": abaixo de 1 % sai "< 1 %", acima de 99 %, "> 99 %".
pub fn porcento(p: f64) -> String {
    if !p.is_finite() {
        return "—".to_string();
    }
    if p < 0.01 {
        "< 1 %".to_string()
    } else if p > 0.99 {
        "> 99 %".to_string()
    } else {
        format!("{} %", arredondar(p * 100.0, 0))
    }
}

/// Fração de um todo em porcentagem inteira ("62 %"; pode ser "0 %" e "100 %").
pub fn fracao(f: f64) -> String {
    if !f.is_finite() {
        return "—".to_string();
    }
    format!("{} %", arredondar(f * 100.0, 0))
}

/// Texto com a unidade: "113,2 km/h", "85 %", "2,5°", "0,80" (adimensional sem unidade).
pub fn com_unidade(texto: &str, u: Unidade) -> String {
    match grandeza::simbolo(u) {
        "" => texto.to_string(),
        "°" => format!("{texto}°"),
        s => format!("{texto} {s}"),
    }
}

/// Coeficiente de sensibilidade com a unidade composta: saída por unidade da entrada ("1,04 km/h por m";
/// entrada adimensional: "79,7 km/h"; saída adimensional: "0,012 por m").
pub fn por_unidade(texto: &str, saida: Unidade, entrada: Unidade) -> String {
    match (grandeza::simbolo(saida), grandeza::simbolo(entrada)) {
        ("", "") => texto.to_string(),
        (s, "") => format!("{texto} {s}"),
        ("", e) => format!("{texto} por {e}"),
        (s, e) => format!("{texto} {s} por {e}"),
    }
}

/// Fuso de toda data de tela, de PDF e de nome de arquivo: −03:00 fixo (horário de Brasília, sem horário de
/// verão desde 2019), como o relatório do júri. Não depende do fuso da máquina.
fn em_brasilia(d: DateTime<Utc>) -> DateTime<FixedOffset> {
    d.with_timezone(&FixedOffset::west_opt(3 * 3600).expect("−03:00"))
}

/// "25/11/2026 11:00".
pub fn data_hora(d: DateTime<Utc>) -> String {
    em_brasilia(d).format("%d/%m/%Y %H:%M").to_string()
}

/// "25/11/2026".
pub fn data(d: DateTime<Utc>) -> String {
    em_brasilia(d).format("%d/%m/%Y").to_string()
}

/// Data no nome do arquivo do relatório: "2026-11-25 1100".
pub fn data_hora_de_arquivo(d: DateTime<Utc>) -> String {
    em_brasilia(d).format("%Y-%m-%d %H%M").to_string()
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn arredonda_ao_mais_proximo_com_empate_para_o_par() {
        // empates exatos em binário
        assert_eq!(arredondar(0.5, 0), "0");
        assert_eq!(arredondar(1.5, 0), "2");
        assert_eq!(arredondar(2.5, 0), "2");
        assert_eq!(arredondar(0.125, 2), "0,12");
        assert_eq!(arredondar(0.375, 2), "0,38");
        // 2,675 em binário fica abaixo do meio: desce
        assert_eq!(arredondar(2.675, 2), "2,67");
        assert_eq!(arredondar(113.2028, 1), "113,2");
        assert_eq!(arredondar(-0.04, 1), "0,0");
        assert_eq!(arredondar(-0.06, 1), "−0,1");
        assert_eq!(arredondar(-1234.5, -1), "−1230");
        assert_eq!(arredondar(-4.0, -1), "0");
        assert_eq!(arredondar(1234.5, -1), "1230");
        assert_eq!(arredondar(1250.0, -2), "1200");
        assert_eq!(arredondar(1350.0, -2), "1400");
        assert_eq!(arredondar(4.0, -1), "0");
        assert_eq!(arredondar(f64::NAN, 1), "—");
    }

    /// GUM 7.2.6: "se y = 10,057 62 Ω com u = 27 mΩ, y deve ser arredondado para 10,058 Ω".
    #[test]
    fn exemplo_do_gum_7_2_6() {
        let (y, u) = (10.057_62, 0.027);
        let casas = casas_pela_incerteza(u).unwrap();
        assert_eq!(casas, 3);
        assert_eq!(arredondar(y, casas), "10,058");
        assert_eq!(arredondar(u, casas), "0,027");
        // "u = 28,05 kHz deve ser arredondado para 28 kHz"
        let casas = casas_pela_incerteza(28.05).unwrap();
        assert_eq!(arredondar(28.05, casas), "28");
    }

    #[test]
    fn casas_pela_incerteza_em_duas_significativas() {
        assert_eq!(casas_pela_incerteza(4.41), Some(1));
        assert_eq!(casas_pela_incerteza(0.0996), Some(2)); // vira 0,10
        assert_eq!(arredondar(0.0996, 2), "0,10");
        assert_eq!(casas_pela_incerteza(9.96), Some(0)); // vira 10
        assert_eq!(casas_pela_incerteza(123.4), Some(-1)); // vira 120
        assert_eq!(arredondar(123.4, -1), "120");
        assert_eq!(casas_pela_incerteza(0.00035), Some(5));
        assert_eq!(casas_pela_incerteza(0.0), None);
        assert_eq!(casas_pela_incerteza(-1.0), None);
        assert_eq!(casas_pela_incerteza(f64::INFINITY), None);
    }

    #[test]
    fn sem_incerteza_ficam_quatro_significativos() {
        assert_eq!(casas_do_valor(113.2028, 0.0), 1);
        assert_eq!(significativos(113.2028, 4), "113,2");
        assert_eq!(significativos(0.8, 4), "0,8000");
        assert_eq!(significativos(31.446, 3), "31,4");
        assert_eq!(significativos(99.96, 3), "100");
        assert_eq!(significativos(0.0, 4), "0,000");
        assert_eq!(casas_do_valor(113.2028, 4.41), 1);
    }

    #[test]
    fn numero_como_digitado() {
        assert_eq!(curto(0.7), "0,7");
        assert_eq!(curto(27.5), "27,5");
        assert_eq!(curto(100.0), "100");
        assert_eq!(curto(-2.0), "−2");
        assert!(curto(-2.0).starts_with(MENOS) && !curto(-2.0).contains('-'));
        assert_eq!(curto(-0.0), "0");
        assert_eq!(curto(9.80665), "9,80665");
        assert_eq!(curto(0.1 + 0.2), "0,30000000000000004");
        assert_eq!(curto(f64::INFINITY), "—");
    }

    #[test]
    fn contagens_e_porcentagens() {
        assert_eq!(inteiro(0), "0");
        assert_eq!(inteiro(999), "999");
        assert_eq!(inteiro(1000), "1.000");
        assert_eq!(inteiro(200_000), "200.000");
        assert_eq!(inteiro(1_000_000), "1.000.000");
        assert_eq!(porcento(0.9312), "93 %");
        assert_eq!(porcento(0.0), "< 1 %");
        assert_eq!(porcento(0.009), "< 1 %");
        assert_eq!(porcento(0.01), "1 %");
        assert_eq!(porcento(0.99), "99 %");
        assert_eq!(porcento(0.995), "> 99 %");
        assert_eq!(porcento(1.0), "> 99 %");
        assert_eq!(fracao(0.618), "62 %");
        assert_eq!(fracao(1.0), "100 %");
        assert_eq!(fracao(0.0), "0 %");
    }

    /// Memória: seis significativos, sem zeros à direita; o digitado sai como digitado.
    #[test]
    fn numero_da_memoria() {
        assert_eq!(memoria(0.8), "0,8");
        assert_eq!(memoria(63.0), "63");
        assert_eq!(memoria(9.81), "9,81");
        assert_eq!(memoria(9.80665), "9,80665");
        assert_eq!(memoria(31.445_953_634_768_337), "31,446");
        assert_eq!(memoria(0.729_850_4), "0,72985");
        assert_eq!(memoria(-1.145_762_838), "−1,14576");
        assert_eq!(memoria(0.0), "0");
        assert_eq!(memoria(100.0), "100");
        assert_eq!(memoria(1_234_567.0), "1234570");
        assert_eq!(memoria(0.1 + 0.2), "0,3");
        assert_eq!(memoria(f64::NAN), "—");
    }

    /// A conta refeita com os números impressos fecha no número impresso (a ±1 na última casa): os dois casos
    /// que a memória de 2 e 3 casas errava (d = 10 m, μ = 0,5; η = 87,5 %).
    #[test]
    fn memoria_fecha_na_calculadora() {
        let le = |t: &str| t.replace(MENOS, "-").replace(',', ".").parse::<f64>().unwrap();
        // v = √(2 × 9,81 × 10 × 0,5) = 9,90454 m/s; 3,6 × 9,90454 = 35,7 km/h
        let v = (2.0_f64 * 9.81 * 10.0 * 0.5).sqrt();
        assert_eq!(memoria(v), "9,90454");
        assert_eq!(arredondar(3.6 * le(&memoria(v)), 1), arredondar(3.6 * v, 1));
        assert_eq!(arredondar(3.6 * v, 1), "35,7");
        // f = 0,8 × 0,875 = 0,7
        assert_eq!(memoria(0.875), "0,875");
        assert_eq!(memoria(le("0,8") * le(&memoria(0.875))), "0,7");
        // grade: √(2·g·d·μ) e a conversão para km/h refeitas dos textos da memória
        let mut fora = 0;
        for d in 1..=120 {
            for m in 30..=100 {
                let (d, mu) = (f64::from(d) * 0.5, f64::from(m) / 100.0);
                let v = (2.0 * 9.81 * d * mu).sqrt();
                let refeito = (2.0 * le(&memoria(9.81)) * le(&memoria(d)) * le(&memoria(mu))).sqrt();
                assert_eq!(memoria(refeito), memoria(v), "{d} {mu}");
                let (a, b) = (3.6 * le(&memoria(v)), 3.6 * v);
                // 6 significativos em v < 100 m/s: erro ≤ 5·10⁻⁵ m/s, ×3,6
                assert!((a - b).abs() < 0.0002, "{d} {mu}");
                if arredondar(a, 1) != arredondar(b, 1) {
                    fora += 1;
                    assert!((le(&arredondar(a, 1)) - le(&arredondar(b, 1))).abs() < 0.11, "{d} {mu}");
                }
            }
        }
        // medido: 7 de 8520 (0,08 %) mudam a última casa, sempre por uma unidade
        assert!(fora <= 9, "{fora} de 8520 fora da última casa");
    }

    #[test]
    fn faixas_e_sensibilidade() {
        assert_eq!(faixa("0,7", "0,8"), "0,7 – 0,8");
        assert_eq!(faixa("−3", "−1"), "−3 a −1");
        assert_eq!(faixa("−0,5", "0,5"), "−0,5 a 0,5");
        assert_eq!(faixa_curta("84,9", "97,1"), "84,9–97,1");
        assert_eq!(faixa_curta("−5,1", "−1,0"), "−5,1 a −1,0");
        assert_eq!(por_unidade("1,04", Unidade::KmH, Unidade::M), "1,04 km/h por m");
        assert_eq!(por_unidade("79,7", Unidade::KmH, Unidade::Adim), "79,7 km/h");
        assert_eq!(por_unidade("0,012", Unidade::Adim, Unidade::M), "0,012 por m");
        assert_eq!(por_unidade("0,5", Unidade::Adim, Unidade::Adim), "0,5");
        assert_eq!(por_unidade("1,08", Unidade::KmH, Unidade::RampaPct), "1,08 km/h por %");
    }

    /// Datas no horário de Brasília (−03:00 fixo), seja qual for o fuso da máquina.
    #[test]
    fn datas_em_brasilia() {
        use chrono::TimeZone;
        let d = Utc.with_ymd_and_hms(2026, 11, 25, 14, 0, 0).unwrap();
        assert_eq!(data_hora(d), "25/11/2026 11:00");
        assert_eq!(data(d), "25/11/2026");
        assert_eq!(data_hora_de_arquivo(d), "2026-11-25 1100");
        // vira o dia: 01:30 UTC ainda é a véspera em Brasília
        let v = Utc.with_ymd_and_hms(2026, 1, 1, 1, 30, 0).unwrap();
        assert_eq!((data_hora(v), data(v)), ("31/12/2025 22:30".to_string(), "31/12/2025".to_string()));
    }

    #[test]
    fn texto_com_unidade() {
        assert_eq!(com_unidade("113,2", Unidade::KmH), "113,2 km/h");
        assert_eq!(com_unidade("85", Unidade::Pct), "85 %");
        assert_eq!(com_unidade("2,5", Unidade::Grau), "2,5°");
        assert_eq!(com_unidade("0,80", Unidade::Adim), "0,80");
        let n = numero(31.446, 1);
        assert_eq!((n.v, n.t.as_str()), (31.446, "31,4"));
    }
}
