//! Grandezas e unidades: SI por dentro, a unidade do perito por fora. A conversão é a do contrato, (d) D-U, com a
//! operação escrita (dividir por 3,6 não é multiplicar por 1/3,6: o último bit muda). Dono: abertura.

use crate::models::reconstrucao::{Grandeza, Unidade};

use super::mat;

/// Unidade SI da grandeza.
pub fn si_de(g: Grandeza) -> Unidade {
    match g {
        Grandeza::Comprimento => Unidade::M,
        Grandeza::Velocidade => Unidade::MS,
        Grandeza::Aceleracao => Unidade::MS2,
        Grandeza::Coeficiente | Grandeza::Fracao => Unidade::Adim,
        Grandeza::Angulo | Grandeza::Inclinacao => Unidade::Rad,
        Grandeza::Tempo => Unidade::S,
        Grandeza::Massa => Unidade::Kg,
        Grandeza::RigidezA => Unidade::NM,
        Grandeza::RigidezB => Unidade::NM2,
        Grandeza::Energia => Unidade::J,
    }
}

/// F5 (contrato-f5, (c)): libra-força em newtons (0,45359237 kg × 9,80665 m/s², exato) e polegada em metros.
pub const LBF_N: f64 = 4.448_221_615_260_5;
pub const IN_M: f64 = 0.0254;

/// Unidades aceitas para a grandeza; a primeira é a de exibição.
pub fn unidades_de(g: Grandeza) -> &'static [Unidade] {
    match g {
        Grandeza::Comprimento => &[Unidade::M, Unidade::Cm],
        Grandeza::Velocidade => &[Unidade::KmH, Unidade::MS],
        Grandeza::Aceleracao => &[Unidade::MS2],
        Grandeza::Coeficiente => &[Unidade::Adim],
        Grandeza::Fracao => &[Unidade::Pct, Unidade::Adim],
        Grandeza::Angulo => &[Unidade::Grau, Unidade::Rad],
        Grandeza::Inclinacao => &[Unidade::RampaPct, Unidade::Grau, Unidade::Rad],
        Grandeza::Tempo => &[Unidade::S],
        Grandeza::Massa => &[Unidade::Kg],
        Grandeza::RigidezA => &[Unidade::KnM, Unidade::LbIn, Unidade::NM],
        Grandeza::RigidezB => &[Unidade::KnM2, Unidade::LbIn2, Unidade::NM2],
        Grandeza::Energia => &[Unidade::Kj, Unidade::J],
    }
}

pub fn aceita(g: Grandeza, u: Unidade) -> bool {
    unidades_de(g).contains(&u)
}

/// Da unidade informada para o SI. `rampa_pct` é a rampa em % (100·tan θ) e vira o ângulo em rad.
pub fn para_si(u: Unidade, x: f64) -> f64 {
    match u {
        Unidade::M | Unidade::MS | Unidade::MS2 | Unidade::Adim | Unidade::Rad | Unidade::S | Unidade::Kg => x,
        Unidade::KmH => x / 3.6,
        Unidade::Pct => x / 100.0,
        Unidade::Grau => x * mat::PI / 180.0,
        Unidade::RampaPct => mat::atan(x / 100.0),
        Unidade::Cm => x / 100.0,
        Unidade::NM | Unidade::NM2 | Unidade::J => x,
        Unidade::KnM | Unidade::KnM2 | Unidade::Kj => x * 1000.0,
        Unidade::LbIn => x * LBF_N / IN_M,
        Unidade::LbIn2 => x * LBF_N / IN_M / IN_M,
    }
}

/// Do SI para a unidade.
pub fn de_si(u: Unidade, x: f64) -> f64 {
    match u {
        Unidade::M | Unidade::MS | Unidade::MS2 | Unidade::Adim | Unidade::Rad | Unidade::S | Unidade::Kg => x,
        Unidade::KmH => x * 3.6,
        Unidade::Pct => x * 100.0,
        Unidade::Grau => x * 180.0 / mat::PI,
        Unidade::RampaPct => mat::tan(x) * 100.0,
        Unidade::Cm => x * 100.0,
        Unidade::NM | Unidade::NM2 | Unidade::J => x,
        Unidade::KnM | Unidade::KnM2 | Unidade::Kj => x / 1000.0,
        Unidade::LbIn => x * IN_M / LBF_N,
        Unidade::LbIn2 => x * IN_M * IN_M / LBF_N,
    }
}

/// Conversão proporcional (sem deslocamento nem curva): vale também para diferenças e desvios.
pub fn linear(u: Unidade) -> bool {
    !matches!(u, Unidade::RampaPct)
}

/// Símbolo da unidade no texto ("" para adimensional).
pub fn simbolo(u: Unidade) -> &'static str {
    match u {
        Unidade::M => "m",
        Unidade::MS => "m/s",
        Unidade::KmH => "km/h",
        Unidade::MS2 => "m/s²",
        Unidade::Adim => "",
        Unidade::Pct | Unidade::RampaPct => "%",
        Unidade::Rad => "rad",
        Unidade::Grau => "°",
        Unidade::S => "s",
        Unidade::Kg => "kg",
        Unidade::Cm => "cm",
        Unidade::KnM => "kN/m",
        Unidade::LbIn => "lb/in",
        Unidade::NM => "N/m",
        Unidade::KnM2 => "kN/m²",
        Unidade::LbIn2 => "lb/in²",
        Unidade::NM2 => "N/m²",
        Unidade::Kj => "kJ",
        Unidade::J => "J",
    }
}

/// Casas decimais de um valor medido sem incerteza (croqui, vídeo, outro cálculo) na unidade `u`. Regra de
/// exibição, de projeto; o espelho para a tela está em `rotulos.ts` (`CASAS`).
pub fn casas(u: Unidade) -> i32 {
    match u {
        Unidade::Kg | Unidade::NM | Unidade::NM2 | Unidade::J => 0,
        Unidade::KmH | Unidade::Pct | Unidade::RampaPct | Unidade::Cm | Unidade::LbIn | Unidade::LbIn2 | Unidade::KnM2 => 1,
        Unidade::KnM | Unidade::Kj => 2,
        Unidade::M | Unidade::MS | Unidade::MS2 | Unidade::Grau | Unidade::S => 2,
        Unidade::Adim => 3,
        Unidade::Rad => 4,
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    const TODAS: [Unidade; 11] = [
        Unidade::M,
        Unidade::MS,
        Unidade::KmH,
        Unidade::MS2,
        Unidade::Adim,
        Unidade::Pct,
        Unidade::Rad,
        Unidade::Grau,
        Unidade::RampaPct,
        Unidade::S,
        Unidade::Kg,
    ];

    #[test]
    fn conversoes_do_contrato() {
        assert_eq!(para_si(Unidade::KmH, 72.0), 20.0);
        assert_eq!(de_si(Unidade::KmH, 20.0), 72.0);
        assert_eq!(para_si(Unidade::Pct, 100.0), 1.0);
        assert_eq!(de_si(Unidade::Pct, 0.85), 85.0);
        assert_eq!(para_si(Unidade::Grau, 180.0), mat::PI);
        assert_eq!(de_si(Unidade::Grau, mat::PI), 180.0);
        // rampa de 100 % = 45°
        assert_eq!(para_si(Unidade::RampaPct, 100.0), mat::atan(1.0));
        assert!((para_si(Unidade::RampaPct, 10.0) - 0.099_668_652_491_162_04).abs() < 1e-16);
        assert_eq!(para_si(Unidade::RampaPct, 0.0), 0.0);
        assert_eq!(de_si(Unidade::RampaPct, 0.0), 0.0);
        for u in [Unidade::M, Unidade::MS, Unidade::MS2, Unidade::Adim, Unidade::Rad, Unidade::S, Unidade::Kg] {
            assert_eq!(para_si(u, 1.25), 1.25);
            assert_eq!(de_si(u, 1.25), 1.25);
        }
    }

    /// A operação escrita é parte do contrato: nestes valores, dividir por 3,6 e multiplicar por 1/3,6 (ou por
    /// π/180 já calculado) dão o último bit diferente. Bits conferidos por fora (Python, mesma aritmética IEEE).
    #[test]
    fn bits_da_conversao() {
        let casos: [(&str, f64, u64); 9] = [
            ("113,2 km/h → m/s", para_si(Unidade::KmH, 113.2), 0x403f_71c7_1c71_c71c),
            ("7 km/h → m/s", para_si(Unidade::KmH, 7.0), 0x3fff_1c71_c71c_71c7),
            ("70 % → fração", para_si(Unidade::Pct, 70.0), 0x3fe6_6666_6666_6666),
            ("3° → rad", para_si(Unidade::Grau, 3.0), 0x3faa_cee9_f37b_ebd5),
            ("9,5° → rad", para_si(Unidade::Grau, 9.5), 0x3fc5_3923_e0c2_1ab3),
            ("0,05 rad → °", de_si(Unidade::Grau, 0.05), 0x4006_eb16_7b83_0193),
            ("0,11 rad → °", de_si(Unidade::Grau, 0.11), 0x4019_35cb_ee43_4e89),
            ("31,445… m/s → km/h", de_si(Unidade::KmH, 31.445_953_634_768_337), 0x405c_4d25_d0cf_937c),
            ("18,9 m/s → km/h", de_si(Unidade::KmH, 18.9), 0x4051_028f_5c28_f5c2),
        ];
        for (nome, obtido, bits) in casos {
            assert_eq!(obtido.to_bits(), bits, "{nome}: {obtido:e} = {:#018x}", obtido.to_bits());
        }
        // rampa: a composição é atan(x/100) e tan(x)·100, pela fachada
        assert_eq!(para_si(Unidade::RampaPct, -8.0).to_bits(), mat::atan(-8.0 / 100.0).to_bits());
        assert_eq!(de_si(Unidade::RampaPct, 0.05).to_bits(), (mat::tan(0.05) * 100.0).to_bits());
    }

    /// Ida e volta fica a 2 ulps em toda unidade (a conversão não é exata; por isso o documento guarda o valor
    /// na unidade em que o perito digitou).
    #[test]
    fn ida_e_volta() {
        for u in TODAS {
            for x in [0.0, 0.37, 1.0, 8.5, 63.0, 113.2] {
                let v = de_si(u, para_si(u, x));
                assert!((v - x).abs() <= 2.0 * f64::EPSILON * x.abs().max(1.0), "{u:?} {x} → {v}");
            }
        }
    }

    #[test]
    fn grandezas_e_unidades() {
        for g in [
            Grandeza::Comprimento,
            Grandeza::Velocidade,
            Grandeza::Aceleracao,
            Grandeza::Coeficiente,
            Grandeza::Fracao,
            Grandeza::Angulo,
            Grandeza::Inclinacao,
            Grandeza::Tempo,
            Grandeza::Massa,
        ] {
            let us = unidades_de(g);
            assert!(!us.is_empty());
            // a unidade SI é sempre aceita e converte em identidade
            assert!(aceita(g, si_de(g)), "{g:?}");
            assert_eq!(para_si(si_de(g), 2.5), 2.5);
        }
        assert_eq!(unidades_de(Grandeza::Velocidade)[0], Unidade::KmH);
        assert!(!aceita(Grandeza::Comprimento, Unidade::KmH));
        assert!(linear(Unidade::KmH) && !linear(Unidade::RampaPct));
        assert_eq!(simbolo(Unidade::KmH), "km/h");
        assert_eq!(simbolo(Unidade::Adim), "");
        assert_eq!((casas(Unidade::M), casas(Unidade::KmH), casas(Unidade::Adim)), (2, 1, 3));
    }
}
