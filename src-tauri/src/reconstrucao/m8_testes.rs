// Testes do pacote M8 (contrato-f5, (d) e (i)): o ΔV central de dois veículos pela energia de deformação
// (`delta_v_energia`), a frase `conclusao::frase_delta_v` e o ponta a ponta por `calculo::calcular` e pelos comandos.
// Dono: M8.
//
// Fonte publicada: OpenStax, College Physics 2e, seção 8.5, exemplo 8.5 (disco e goleiro; eqs. 8.49 a 8.52), em
// `pesquisa/fontes/openstax-cp2e-8-5-inelastic-collisions.txt`. Os outros casos de ouro (DV1 a DV3) são de (d), refeitos
// por fora pela velocidade de fechamento e pelo problema direto (relato `adendos/f5/M8-construcao.md`).

use std::path::Path;

use serde_json::Value;

use crate::models::reconstrucao::*;
use crate::reconstrucao::avisos::{codigo, falha};
use crate::reconstrucao::biblioteca;
use crate::reconstrucao::calculo::{self, Calculado, Contexto, PedidoCalculo};
use crate::reconstrucao::conclusao::{DELTA_V_NAO_E_VELOCIDADE, INTERVALOS_DEPENDENTES, PREMISSA_DELTA_V, RESULTADOS_SEM_RIGIDEZ_NEM_ENSAIO, RESULTADOS_SO_METODO};
use crate::reconstrucao::formato;
use crate::reconstrucao::grandeza;
use crate::reconstrucao::mat;
use crate::reconstrucao::modelo::{ContextoAvisos, Falha, Forma, Modelo};
use crate::reconstrucao::modelos::{self, delta_v as dv};
use crate::reconstrucao::modelos::delta_v::{X_E1, X_E2, X_M1, X_M2, Y_DV1, Y_DV2};
use crate::reconstrucao::montecarlo;

fn modelo() -> &'static dyn Modelo {
    modelos::achar(dv::ID, 1).expect("delta_v_energia v1")
}

fn forma() -> Forma {
    Forma::nova(&modelo().descricao(), &[(dv::GRUPO, 2)]).unwrap()
}

/// Entradas em SI: E₁ (J), m₁ (kg), E₂ (J), m₂ (kg).
fn x(e1: f64, m1: f64, e2: f64, m2: f64) -> [f64; 4] {
    let mut x = [f64::NAN; 4];
    (x[X_E1], x[X_M1], x[X_E2], x[X_M2]) = (e1, m1, e2, m2);
    x
}

fn avaliar(x: &[f64; 4]) -> Result<[f64; 2], Falha> {
    let mut y = [f64::NAN; 2];
    modelo().avaliar(&forma(), x, &mut y)?;
    Ok(y)
}

fn perto(a: f64, b: f64, rel: f64) -> bool {
    (a - b).abs() <= rel * b.abs().max(1e-300)
}

fn kmh(y: f64) -> f64 {
    grandeza::de_si(Unidade::KmH, y)
}

/// Por fora, outro caminho: a velocidade de fechamento da energia dissipada numa colisão plástica (E = ½·μ·w²,
/// μ = m₁m₂/(m₁ + m₂)) e a velocidade comum (momentum): ΔV₁ = m₂·w/(m₁ + m₂), ΔV₂ = m₁·w/(m₁ + m₂). Funções do `std`.
fn pelo_fechamento(e: f64, m1: f64, m2: f64) -> (f64, f64) {
    let w = (2.0 * e * (m1 + m2) / (m1 * m2)).sqrt();
    (m2 * w / (m1 + m2), m1 * w / (m1 + m2))
}

/// O problema direto (colisão plástica, velocidades de impacto conhecidas): a energia dissipada e as duas variações.
fn direto(m1: f64, v1: f64, m2: f64, v2: f64) -> (f64, f64, f64) {
    let vc = (m1 * v1 + m2 * v2) / (m1 + m2);
    let e = 0.5 * m1 * v1 * v1 + 0.5 * m2 * v2 * v2 - 0.5 * (m1 + m2) * vc * vc;
    (e, (v1 - vc).abs(), (v2 - vc).abs())
}

fn raiz() -> std::path::PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/reconstrucao")
}

fn ler(nome: &str) -> Value {
    serde_json::from_str(&std::fs::read_to_string(raiz().join(nome)).unwrap()).unwrap()
}

fn fixture() -> CalculoDoc {
    serde_json::from_value(ler("f5-delta-v-forma.json")).unwrap()
}

fn ctx() -> Contexto<'static> {
    Contexto { biblioteca: biblioteca::biblioteca(), versao_sicro: "6.4.0" }
}

fn calcular(d: &CalculoDoc) -> Calculado {
    let p = PedidoCalculo { modelo_id: &d.modelo_id, modelo_versao: d.modelo_versao, entradas: &d.entradas, cenarios: &d.cenarios, config: &d.config };
    calculo::calcular(&p, &ctx()).unwrap()
}

/// Gerador simples de teste (xorshift, semente fixa): números em [0, 1).
struct Sorteio(u64);

impl Sorteio {
    fn u(&mut self) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 11) as f64 / (1u64 << 53) as f64
    }
    /// 10^(a + (b − a)·u): massas e energias em várias ordens de grandeza.
    fn log(&mut self, a: f64, b: f64) -> f64 {
        10_f64.powf(a + (b - a) * self.u())
    }
}

// ---------------------------------------------------------------------------
// Casos de ouro, (d)

/// DV1 (as energias de EE1 e EN1), DV2 (dois iguais: metade do fechamento) e DV3 (1000 e 2000 kg: m₁ΔV₁ = m₂ΔV₂), a
/// 10⁻¹² dos números de (d) e da conta por fora pela velocidade de fechamento.
#[test]
fn dv1_dv2_dv3_casos_de_ouro() {
    let casos = [
        (87_627.325_102_9, 1250.0, 36_733.333_333_3, 1300.0, 36.258_145_250_3, 34.863_601_202_2),
        (65_000.0, 1300.0, 65_000.0, 1300.0, 36.0, 36.0),
        (50_000.0, 1000.0, 25_000.0, 2000.0, 36.0, 18.0),
    ];
    for (e1, m1, e2, m2, d1, d2) in casos {
        let y = avaliar(&x(e1, m1, e2, m2)).unwrap();
        assert!(perto(kmh(y[Y_DV1]), d1, 1e-12) && perto(kmh(y[Y_DV2]), d2, 1e-12), "{e1} {m1} {e2} {m2}: {} {}", kmh(y[Y_DV1]), kmh(y[Y_DV2]));
        let (f1, f2) = pelo_fechamento(e1 + e2, m1, m2);
        assert!(perto(y[Y_DV1], f1, 1e-12) && perto(y[Y_DV2], f2, 1e-12));
    }
    // DV2 e DV3 pelo problema direto: o fechamento de 20 m/s (±10 m/s) e 15 m/s contra o parado
    let (e, a, b) = direto(1300.0, 10.0, 1300.0, -10.0);
    assert!(perto(e, 130_000.0, 1e-15) && a == 10.0 && b == 10.0);
    let y = avaliar(&x(e, 1300.0, 0.0, 1300.0)).unwrap();
    assert!(perto(y[Y_DV1], 10.0, 1e-15) && y[Y_DV1] == y[Y_DV2]);
    let (e, a, b) = direto(1000.0, 15.0, 2000.0, 0.0);
    let y = avaliar(&x(e / 3.0, 1000.0, 2.0 * e / 3.0, 2000.0)).unwrap();
    assert!(perto(y[Y_DV1], a, 1e-14) && perto(y[Y_DV2], b, 1e-14), "{y:?} × {a} {b}");
}

/// DV-OS, caso publicado de ponta a ponta. OpenStax, College Physics 2e, seção 8.5, exemplo 8.5 (lido no original,
/// `pesquisa/fontes/openstax-cp2e-8-5-inelastic-collisions.txt`): disco de 0,150 kg a 35,0 m/s apanhado por um goleiro
/// de 70,0 kg parado; "v′ = … = 7.48 × 10⁻² m/s" (eq. 8.49) e a energia cinética perdida "− 91.7 J" (eq. 8.52).
/// Colisão perfeitamente inelástica e central: a energia perdida é a dissipada; ΔV do disco = 35,0 − v′ = 34,9 m/s e
/// ΔV do goleiro = v′ = 0,0748 m/s. Da energia publicada, a conta a 10⁻¹² dos números do contrato (refeitos por fora
/// em `Decimal` de 50 algarismos); arredondada aos algarismos publicados, 34,9 e 0,0748; contra as variações exatas das
/// entradas publicadas (91,678546 J), 0,012 % (a energia publicada tem 3 algarismos: ±0,03 %).
#[test]
fn dv_os_openstax_exemplo_8_5() {
    let y = avaliar(&x(91.7, 0.150, 0.0, 70.0)).unwrap();
    assert!(perto(y[Y_DV1], 34.929_246_612_938_75, 1e-12), "{}", y[Y_DV1]);
    assert!(perto(y[Y_DV2], 0.074_848_385_599_154_47, 1e-12), "{}", y[Y_DV2]);
    // a energia na outra mão (os dois cálculos de energia são somados: a repartição não importa)
    let y2 = avaliar(&x(30.0, 0.150, 61.7, 70.0)).unwrap();
    assert!(perto(y2[Y_DV1], y[Y_DV1], 1e-15) && perto(y2[Y_DV2], y[Y_DV2], 1e-15));
    assert_eq!((formato::significativos(y[Y_DV1], 3), formato::significativos(y[Y_DV2], 3)), ("34,9".to_string(), "0,0748".to_string()));
    // o publicado: v′ = 0,150/(0,150 + 70,0)·35,0 (eq. 8.48) e o disco 35,0 − v′
    let (e, a, b) = direto(0.150, 35.0, 70.0, 0.0);
    assert!(perto(b, 0.150 / 70.15 * 35.0, 1e-15) && formato::significativos(b, 3) == "0,0748" && formato::significativos(e, 3) == "91,7");
    assert!(perto(y[Y_DV1], a, 3e-4) && perto(y[Y_DV2], b, 3e-4), "{} × {a}; {} × {b}", y[Y_DV1], y[Y_DV2]);
    let exato = avaliar(&x(e, 0.150, 0.0, 70.0)).unwrap();
    assert!(perto(exato[Y_DV1], a, 1e-13) && perto(exato[Y_DV2], b, 1e-13));
    // massas 467 vezes diferentes: o momentum fecha
    assert!(perto(0.150 * y[Y_DV1], 70.0 * y[Y_DV2], 1e-12));
}

/// Dois veículos iguais: ΔV₁ = ΔV₂ (os mesmos bits) = metade da velocidade de fechamento, em qualquer repartição da
/// energia, numa grade de massas e energias.
#[test]
fn dois_iguais_metade_do_fechamento() {
    let mut r = Sorteio(20_261_127);
    for _ in 0..2000 {
        let m = r.log(1.0, 4.7);
        let w = r.log(-1.0, 2.0);
        let (e, a, b) = direto(m, w / 2.0, m, -w / 2.0);
        let parte = r.u();
        let y = avaliar(&x(e * parte, m, e * (1.0 - parte), m)).unwrap();
        assert_eq!(y[Y_DV1].to_bits(), y[Y_DV2].to_bits(), "{m} {w}");
        assert!(perto(y[Y_DV1], w / 2.0, 1e-12) && perto(a, w / 2.0, 1e-12) && perto(b, w / 2.0, 1e-12), "{m} {w}: {}", y[Y_DV1]);
    }
}

/// m₁·ΔV₁ = m₂·ΔV₂ a 10⁻¹² (nos números arredondados de f64) numa grade de massas de 10 g a 10¹² kg (razões até 10¹⁴),
/// e a conta igual à do fechamento.
#[test]
fn momento_conservado_com_massas_muito_diferentes() {
    let mut r = Sorteio(7);
    let mut pior = 0.0_f64;
    for _ in 0..20_000 {
        let (m1, m2) = (r.log(-2.0, 12.0), r.log(-2.0, 12.0));
        let (e1, e2) = (r.log(-3.0, 9.0), r.log(-3.0, 9.0));
        let y = avaliar(&x(e1, m1, e2, m2)).unwrap();
        let (p1, p2) = (m1 * y[Y_DV1], m2 * y[Y_DV2]);
        pior = pior.max((p1 - p2).abs() / p1);
        assert!(perto(p1, p2, 1e-12), "{m1} {m2} {e1} {e2}");
        let (f1, f2) = pelo_fechamento(e1 + e2, m1, m2);
        assert!(perto(y[Y_DV1], f1, 1e-12) && perto(y[Y_DV2], f2, 1e-12), "{m1} {m2}");
    }
    println!("m₁ΔV₁ × m₂ΔV₂: pior diferença relativa {pior:e}");
}

/// m₂ → ∞ (10¹² kg, a barreira): ΔV₁ → EBS do veículo 1, √(2E/m₁), a 10⁻⁶; ΔV₂ → 0.
#[test]
fn massa_infinita_da_a_ebs() {
    for (e, m1) in [(36_733.333_333_3, 1300.0), (87_627.325_102_9, 1250.0), (5000.0, 180.0)] {
        let y = avaliar(&x(e, m1, 0.0, 1.0e12)).unwrap();
        assert!(perto(y[Y_DV1], (2.0 * e / m1).sqrt(), 1e-6), "{e} {m1}");
        assert!(y[Y_DV2] < 1e-6);
    }
    // EN1 (contrato (d)): EBS 27,0630034151 km/h
    let y = avaliar(&x(36_733.333_333_3, 1300.0, 0.0, 1.0e12)).unwrap();
    assert!(perto(kmh(y[Y_DV1]), 27.063_003_415_1, 1e-6));
}

/// DF1: E₁ = E₂ = 0 → `energia_nao_positiva` (na conta e na memória); uma das duas zero calcula.
#[test]
fn df1_energia_nula_recusada() {
    assert_eq!(avaliar(&x(0.0, 1300.0, 0.0, 1300.0)), Err(Falha(falha::ENERGIA_NAO_POSITIVA)));
    assert_eq!(modelo().memoria(&forma(), &x(0.0, 1300.0, 0.0, 1300.0), &[1, 1]).unwrap_err(), Falha(falha::ENERGIA_NAO_POSITIVA));
    assert!(avaliar(&x(0.0, 1300.0, 1.0, 1300.0)).is_ok());
    assert_eq!(avaliar(&x(f64::NAN, 1300.0, 1.0, 1300.0)), Err(Falha(falha::NAO_FINITO)));
}

/// Função pura; os bits são os da conta de (d) na ordem escrita, só com `mat::raiz`.
#[test]
fn avaliar_pura_e_na_ordem_escrita() {
    let mut r = Sorteio(99);
    for _ in 0..500 {
        let (e1, m1, e2, m2) = (r.log(2.0, 6.0), r.log(2.0, 4.5), r.log(2.0, 6.0), r.log(2.0, 4.5));
        let a = avaliar(&x(e1, m1, e2, m2)).unwrap();
        let b = avaliar(&x(e1, m1, e2, m2)).unwrap();
        let et = e1 + e2;
        let s = m1 + m2;
        let esperado = [mat::raiz(2.0 * et * m2 / (m1 * s)), mat::raiz(2.0 * et * m1 / (m2 * s))];
        assert_eq!(a.map(f64::to_bits), b.map(f64::to_bits));
        assert_eq!(a.map(f64::to_bits), esperado.map(f64::to_bits));
    }
}

/// Revisão M8 (Q-F5-4): o ΔV só sabe de que veículo é cada número pela massa. Trocar as energias de linha não muda nada
/// (elas se somam); trocar as massas troca os dois ΔV. Uma energia lida do cálculo do veículo A na linha da massa do B
/// passa calada (1100 kg contra 16 t: 52,4 e 3,6 km/h viram 3,6 e 52,4).
#[test]
fn revisao_o_veiculo_e_dado_pela_massa() {
    let mut r = Sorteio(20_261_127);
    for _ in 0..2000 {
        let (e1, m1, e2, m2) = (r.log(2.0, 6.0), r.log(1.7, 4.78), r.log(2.0, 6.0), r.log(1.7, 4.78));
        let y = avaliar(&x(e1, m1, e2, m2)).unwrap();
        assert_eq!(avaliar(&x(e2, m1, e1, m2)).unwrap().map(f64::to_bits), y.map(f64::to_bits));
        let t = avaliar(&x(e1, m2, e2, m1)).unwrap();
        assert_eq!((t[Y_DV1].to_bits(), t[Y_DV2].to_bits()), (y[Y_DV2].to_bits(), y[Y_DV1].to_bits()), "{m1} {m2}");
    }
    let e = 87_627.325_102_9 + 36_733.333_333_3;
    let (y, t) = (avaliar(&x(e, 1100.0, 0.0, 16_000.0)).unwrap(), avaliar(&x(e, 16_000.0, 0.0, 1100.0)).unwrap());
    assert_eq!([formato::arredondar(kmh(y[0]), 1), formato::arredondar(kmh(y[1]), 1)], ["52,4", "3,6"]);
    assert_eq!([formato::arredondar(kmh(t[0]), 1), formato::arredondar(kmh(t[1]), 1)], ["3,6", "52,4"]);
}

// ---------------------------------------------------------------------------
// Memória

fn campos(p: &PassoMemoria) -> [&str; 5] {
    [&p.simbolo, &p.descricao, &p.expressao, &p.substituido, &p.resultado]
}

/// DV1 com as casas da tela (1 no km/h): os cinco passos com os textos de (d).
#[test]
fn memoria_de_dv1_com_os_textos_do_contrato() {
    let p = modelo().memoria(&forma(), &x(87_627.325_102_9, 1250.0, 36_733.333_333_3, 1300.0), &[1, 1]).unwrap();
    assert_eq!(p.len(), 5);
    let ms = 36.258_145_250_3 / 3.6;
    let ms2 = 34.863_601_202_2 / 3.6;
    // o ΔV₂ sai com uma casa a menos: com o E impresso (124361 em vez de 124360,658) o refeito dá 9,68435, a 2 unidades
    // da sexta casa; com quatro casas fecha (a regra do teto)
    assert_eq!((formato::memoria(ms), formato::memoria(ms2)), ("10,0717".to_string(), "9,68433".to_string()));
    assert_eq!(campos(&p[0]), ["E", "Energia de deformação", "E = E₁ + E₂", "E = 87627,3 + 36733,3", "124361 J"]);
    assert_eq!(
        campos(&p[1]),
        ["ΔV₁", "Variação de velocidade (ΔV) · Veículo 1", "ΔV₁ = √(2·E·m₂/(m₁·(m₁ + m₂)))", "ΔV₁ = √(2 × 124361 × 1300/(1250 × (1250 + 1300)))", "10,0717 m/s"]
    );
    assert_eq!(
        campos(&p[2]),
        ["ΔV₂", "Variação de velocidade (ΔV) · Veículo 2", "ΔV₂ = √(2·E·m₁/(m₂·(m₁ + m₂)))", "ΔV₂ = √(2 × 124361 × 1250/(1300 × (1250 + 1300)))", "9,6843 m/s"]
    );
    assert_eq!(campos(&p[3]), ["ΔV₁", "Variação de velocidade (ΔV) · Veículo 1", "ΔV₁ [km/h] = 3,6·ΔV₁ [m/s]", "ΔV₁ = 3,6 × 10,0717", "36,3 km/h"]);
    assert_eq!(campos(&p[4]), ["ΔV₂", "Variação de velocidade (ΔV) · Veículo 2", "ΔV₂ [km/h] = 3,6·ΔV₂ [m/s]", "ΔV₂ = 3,6 × 9,6843", "34,9 km/h"]);
    assert!(p[1].typst.starts_with("Delta V_1 &= sqrt((2 E m_2) / (m_1 (m_1 + m_2))) \\ &= sqrt((2 times \"124361\" times \"1300\")"), "{}", p[1].typst);
    assert!(p[0].typst.ends_with("&= \"124361 J\""), "{}", p[0].typst);
}

/// O número impresso de volta a f64.
fn le(t: &str) -> f64 {
    let t = t.split(' ').next().unwrap();
    t.replace(formato::MENOS, "-").replace(',', ".").parse().unwrap()
}

/// Casas decimais de um número impresso.
fn casas_de(t: &str) -> i32 {
    let t = t.split(' ').next().unwrap();
    t.split_once(',').map_or(0, |(_, d)| d.len() as i32)
}

/// Os números de `substituido` depois do "=", na ordem (o "2" e o "3,6" incluídos).
fn numeros(t: &str) -> Vec<f64> {
    let (_, dir) = t.split_once(" = ").unwrap();
    let mut v = Vec::new();
    let mut atual = String::new();
    for c in dir.chars().chain([' ']) {
        if c.is_ascii_digit() || (c == ',' && !atual.is_empty()) {
            atual.push(c);
        } else if !atual.is_empty() {
            v.push(atual.trim_end_matches(',').replace(',', ".").parse().unwrap());
            atual.clear();
        }
    }
    v
}

/// D-R: cada passo refeito com os operandos como estão impressos dá o resultado impresso a ±1 no último algarismo, e
/// os km/h são os da conta exata arredondada. Grade: energias de 10 J a 10 MJ, massas de 50 kg a 60 t (moto contra
/// caminhão), casas 0 a 3 no km/h.
#[test]
fn memoria_fecha_na_calculadora() {
    let mut r = Sorteio(31);
    let mut passos = 0;
    for k in 0..3000 {
        let (e1, e2) = (r.log(1.0, 7.0), if k % 7 == 0 { 0.0 } else { r.log(1.0, 7.0) });
        let (m1, m2) = (r.log(1.7, 4.78), r.log(1.7, 4.78));
        let c = (k % 4) as i32;
        let xs = x(e1, m1, e2, m2);
        let p = modelo().memoria(&forma(), &xs, &[c, c]).unwrap();
        let y = avaliar(&xs).unwrap();
        let n: Vec<Vec<f64>> = p.iter().map(|q| numeros(&q.substituido)).collect();
        let refeitos = [
            n[0][0] + n[0][1],
            (n[1][0] * n[1][1] * n[1][2] / (n[1][3] * (n[1][4] + n[1][5]))).sqrt(),
            (n[2][0] * n[2][1] * n[2][2] / (n[2][3] * (n[2][4] + n[2][5]))).sqrt(),
            n[3][0] * n[3][1],
            n[4][0] * n[4][1],
        ];
        for (j, q) in p.iter().enumerate() {
            // a última casa impressa: as decimais; sem vírgula, a do sexto significativo (zeros à direita não contam)
            let t = q.resultado.split(' ').next().unwrap();
            let casas = if t.contains(',') { casas_de(t) } else { formato::casas_significativas(le(t), 6).min(0) };
            let un = 10_f64.powi(-casas);
            let refeito = le(&formato::arredondar(refeitos[j], casas));
            assert!((refeito - le(t)).abs() <= un * 1.000_001, "{k} passo {j}: {} → {} × {}", q.substituido, refeitos[j], q.resultado);
            passos += 1;
        }
        // operandos: os de entrada são os impressos por `formato::memoria`
        assert_eq!(p[0].substituido, format!("E = {} + {}", formato::memoria(e1), formato::memoria(e2)));
        for (j, s) in [(3, Y_DV1), (4, Y_DV2)] {
            assert_eq!(le(&p[j].resultado), le(&formato::arredondar(kmh(y[s]), casas_de(&p[j].resultado))), "{k}");
            assert!(casas_de(&p[j].resultado) <= c);
        }
    }
    assert_eq!(passos, 15_000);
}

/// As linhas Typst da memória (e a fórmula do modelo) compilam no gerador do relatório, em PDF comum e em PDF/A-2b,
/// sem aviso; os números aparecem no texto.
#[test]
fn typst_da_memoria_compila_no_relatorio() {
    use crate::relatorio_pdf::{self, Entrada, Modelo as ModeloPdf};
    use chrono::TimeZone;
    let desc = modelo().descricao();
    let mut equacoes = vec![serde_json::json!({ "typst": desc.formula_typst, "alt": desc.formula })];
    let casos = [x(87_627.325_102_9, 1250.0, 36_733.333_333_3, 1300.0), x(91.7, 0.150, 0.0, 70.0), x(5000.0, 180.0, 400_000.0, 40_000.0)];
    for xs in &casos {
        for p in modelo().memoria(&forma(), xs, &[1, 1]).unwrap() {
            equacoes.push(serde_json::json!({ "typst": p.typst, "alt": format!("{} = {}", p.substituido, p.resultado) }));
        }
    }
    assert_eq!(equacoes.len(), 1 + 5 * casos.len());
    let entrada = |pdf_a: bool| Entrada {
        modelo: ModeloPdf::Reconstrucao,
        dados: serde_json::json!({
            "esquema": super::relatorio::ESQUEMA_RELATORIO, "equacoes": equacoes, "barras": [],
            "calculo": ler("calculo-forma.json"), "modelos": ler("modelos.json"), "catalogo": [],
        }),
        arquivos: vec![],
        momento: chrono::Utc.with_ymd_and_hms(2026, 11, 27, 14, 0, 0).unwrap(),
        ident: "teste".into(),
        pdf_a,
    };
    for pdf_a in [false, true] {
        let saida = relatorio_pdf::gerar(&entrada(pdf_a)).expect("fórmulas da memória");
        assert!(saida.avisos.is_empty(), "pdf_a = {pdf_a}: {:?}", saida.avisos);
    }
    let texto = relatorio_pdf::texto(&entrada(false)).unwrap();
    for t in ["124361 J", "10,0717 m/s", "9,6843 m/s", "36,3 km/h", "34,9 km/h", "34,9292 m/s", "0,0748484 m/s"] {
        assert!(texto.contains(t), "{t}");
    }
}

// ---------------------------------------------------------------------------
// Avisos e frase

const RESSALVAS: [&str; 4] = [codigo::RESTITUICAO_IGNORADA, codigo::COLISAO_CENTRAL, codigo::DV_NAO_E_VELOCIDADE, codigo::EXATIDAO_DO_METODO];

/// As quatro ressalvas sempre (também com o centro recusado), na ordem do catálogo, e nada mais.
#[test]
fn avisos_do_modelo() {
    for xs in [x(87_627.3, 1250.0, 36_733.3, 1300.0), x(0.0, 1300.0, 0.0, 1300.0), x(91.7, 0.15, 0.0, 70.0)] {
        let sem = [false; 4];
        let ctx = ContextoAvisos { centrais: &xs, sem_incerteza: &sem, no_padrao: &sem };
        let c: Vec<String> = modelo().avisos(&forma(), &ctx).into_iter().map(|a| a.codigo).collect();
        assert_eq!(c, RESSALVAS);
    }
}

/// Palavras que a frase não pode ter (contrato-f5, (i), "Não afirma").
const PROIBIDAS: [&str; 12] =
    ["trafegava", "tráfego a", "velocidade de impacto de", "fechamento", "culpa", "causa", "confiança", " certeza", "comprovad", "restituição", "preferência", "sem restituição"];

fn sem_proibidas(f: &str) {
    for p in PROIBIDAS {
        assert!(!f.to_lowercase().contains(p), "{p}: {f}");
    }
}

/// A fixture (energias e massas com incerteza; N 200 000, semente fixa) por `calculo::calcular`: as duas principais
/// com histograma, GUM e balanço; central = f(x̄) a 10⁻¹²; as pontas do intervalo contra a referência de fora
/// (`python3 -I`, Mersenne, outro gerador: relato), |z| < 3; a frase da forma 3 com a premissa, a oração do que o ΔV não
/// é, a dependência dos intervalos e, por último, o que os resultados não incluem; ressalvas; destaque "ΔV …"; a
/// memória termina nos números dos destaques.
#[test]
fn ponta_a_ponta_com_a_fixture() {
    // (p2,5; p97,5) de ΔV₁ e ΔV₂ em km/h, de `ref.py` (semente 1 do Mersenne, N 200 000)
    const REFERENCIA_DE_FORA: [(f64, f64); 2] = [(34.6908, 37.8152), (33.3662, 36.3505)];
    let d = fixture();
    assert_eq!((d.config.n, d.config.semente), (200_000, 20_261_203));
    let c = calcular(&d);
    assert_eq!(c.estado, EstadoCalculo::Calculado, "{:?}", c.problemas);
    let r = c.resultado.unwrap();
    let base = calculo::cenario_base(&r).unwrap();
    let centro = avaliar(&x(87_600.0, 1250.0, 36_700.0, 1300.0)).unwrap();
    let (f1, f2) = pelo_fechamento(124_300.0, 1250.0, 1300.0);
    assert!(perto(centro[Y_DV1], f1, 1e-12) && perto(centro[Y_DV2], f2, 1e-12));
    assert_eq!(base.saidas.len(), 2);
    for (j, s) in base.saidas.iter().enumerate() {
        assert_eq!((s.chave.as_str(), s.item), ("dv", j as u32));
        assert_eq!((s.histograma.is_some(), s.gum.is_some(), !s.balanco.is_empty()), (true, true, true), "{j}");
        assert!(perto(s.central.v, kmh(centro[j]), 1e-12), "{j}: {} × {}", s.central.v, centro[j]);
        let (lo, hi) = REFERENCIA_DE_FORA[j];
        let se = erro_do_percentil(0.025, 200_000.0, s.desvio.v) * 2_f64.sqrt();
        let (z_lo, z_hi) = ((s.percentis.p2_5.v - lo) / se, (s.percentis.p97_5.v - hi) / se);
        println!("fixture dv {j}: central {} 95 % [{:.4}; {:.4}] × ref [{lo:.4}; {hi:.4}], z {z_lo:.2} {z_hi:.2}", s.central.t, s.percentis.p2_5.v, s.percentis.p97_5.v);
        assert!(z_lo.abs() < 3.0 && z_hi.abs() < 3.0, "{j}: z {z_lo} e {z_hi}");
    }
    let (v1, v2) = (&base.saidas[0], &base.saidas[1]);
    assert_ne!(v1.gum, v2.gum);
    assert_eq!(calculo::destaque(&r, &modelo().descricao()), Some(format!("ΔV {} km/h · {} km/h", v1.central.t, v2.central.t)));
    assert_eq!(
        r.conclusao,
        format!(
            "Admitidas as entradas e as distribuições do relatório de cálculo anexo, tratadas como independentes, e admitida a colisão central, estima-se a variação de velocidade do veículo 1 na colisão em {} km/h, com intervalo de abrangência de 95 % de {} km/h a {} km/h, e a do veículo 2 em {} km/h, com intervalo de {} km/h a {} km/h (simulação de Monte Carlo, 200.000 iterações).{DELTA_V_NAO_E_VELOCIDADE}{INTERVALOS_DEPENDENTES}{RESULTADOS_SO_METODO}",
            v1.central.t, v1.percentis.p2_5.t, v1.percentis.p97_5.t, v2.central.t, v2.percentis.p2_5.t, v2.percentis.p97_5.t
        )
    );
    assert!(r.conclusao.contains(PREMISSA_DELTA_V) && r.conclusao.ends_with(RESULTADOS_SO_METODO));
    sem_proibidas(&r.conclusao);
    let codigos: Vec<&str> = r.avisos.iter().map(|a| a.codigo.as_str()).collect();
    assert_eq!(codigos, [&[codigo::ENTRADAS_INDEPENDENTES][..], &RESSALVAS].concat());
    // memória: os cinco passos do modelo, os km/h nos números dos destaques
    let m = &base.memoria;
    let n = m.len();
    assert!(n >= 5, "{:#?}", m.iter().map(|p| &p.substituido).collect::<Vec<_>>());
    assert_eq!((m[n - 2].resultado.clone(), m[n - 1].resultado.clone()), (format!("{} km/h", v1.central.t), format!("{} km/h", v2.central.t)));
}

/// Erro-padrão de um percentil do Monte Carlo (densidade pela normal de mesmo desvio): √(p(1 − p)/N)/f(x_p).
fn erro_do_percentil(p: f64, n: f64, desvio: f64) -> f64 {
    let z: f64 = 1.959_963_984_540_054;
    let densidade = (-z * z / 2.0).exp() / (2.0 * std::f64::consts::PI).sqrt() / desvio;
    (p * (1.0 - p) / n).sqrt() / densidade
}

/// Forma 4 (tudo fixo): "calcula-se", sem intervalo, com a premissa, a oração do ΔV e o que não inclui; forma 3 com uma
/// só grandeza incerta: sem "tratadas como independentes"; nos dois, nada das palavras proibidas.
#[test]
fn frase_nas_formas_3_e_4() {
    let mut d = fixture();
    for e in &mut d.entradas {
        let media = match &e.distribuicao {
            Distribuicao::Normal { media, .. } => *media,
            _ => unreachable!(),
        };
        e.distribuicao = Distribuicao::Fixo { valor: media };
    }
    let c = calcular(&d);
    let r = c.resultado.unwrap();
    let b = calculo::cenario_base(&r).unwrap();
    let (s1, s2) = (&b.saidas[0], &b.saidas[1]);
    assert_eq!(
        r.conclusao,
        format!(
            "Admitidos os valores do relatório de cálculo anexo, sem incerteza informada, e admitida a colisão central, calcula-se a variação de velocidade do veículo 1 na colisão em {} km/h, e a do veículo 2 em {} km/h.{DELTA_V_NAO_E_VELOCIDADE}{RESULTADOS_SO_METODO}",
            s1.central.t, s2.central.t
        )
    );
    assert_eq!((s1.central.t.as_str(), s2.central.t.as_str()), ("36,25", "34,86"));
    sem_proibidas(&r.conclusao);
    // forma 3 com só a energia do veículo 1 incerta
    d.entradas[0].distribuicao = Distribuicao::Normal { media: 87.6, desvio: 4.0, min: None, max: None };
    let r = calcular(&d).resultado.unwrap();
    assert!(r.conclusao.starts_with("Admitidas as entradas e as distribuições do relatório de cálculo anexo, e admitida a colisão central, estima-se"), "{}", r.conclusao);
    assert!(r.conclusao.ends_with(&format!("iterações).{DELTA_V_NAO_E_VELOCIDADE}{INTERVALOS_DEPENDENTES}{RESULTADOS_SO_METODO}")), "{}", r.conclusao);
    sem_proibidas(&r.conclusao);
}

/// "Em toda iteração": com as massas fixas e as energias sorteadas (a fixture), cada iteração válida do motor tem
/// m₁·ΔV₁ = m₂·ΔV₂ a 10⁻¹² e ΔV₂/ΔV₁ = m₁/m₂; as duas saídas não se sorteiam em separado.
#[test]
fn momento_em_toda_iteracao() {
    let mut d = fixture();
    for e in d.entradas.iter_mut().filter(|e| e.chave == "m") {
        let Distribuicao::Normal { media, .. } = e.distribuicao else { unreachable!() };
        e.distribuicao = Distribuicao::Fixo { valor: media };
    }
    let p = calculo::problema_de(&d.modelo_id, 1, &d.entradas, d.config.semente, modelos::achar, 0).unwrap();
    let a = montecarlo::simular(&p, 50_000).unwrap();
    assert_eq!(a.validas, 50_000);
    let (m1, m2) = (1250.0, 1300.0);
    let (lo, hi) = a.saidas[Y_DV1].iter().fold((f64::MAX, f64::MIN), |(l, h), v| (l.min(*v), h.max(*v)));
    assert!(hi - lo > 1.0, "as energias variam");
    for k in 0..a.saidas[Y_DV1].len() {
        let (d1, d2) = (a.saidas[Y_DV1][k], a.saidas[Y_DV2][k]);
        assert!(perto(m1 * d1, m2 * d2, 1e-12), "iteração {k}: {d1} {d2}");
    }
}

// ---------------------------------------------------------------------------
// Ponta a ponta pelos comandos: as energias lidas de dois cálculos de energia

mod pelos_comandos {
    use std::path::PathBuf;

    use chrono::TimeZone;
    use rusqlite::Connection;
    use uuid::Uuid;

    use super::*;
    use crate::commands::reconstrucao_commands::{abrir_impl, criar_impl, ler_origem_impl, listar_impl, refazer_impl, salvar_impl, Meio};
    use crate::commands::settings_commands::{InstitutionSettings, PeritoProfile};
    use crate::database::{connection::open_connection, migrations::run_migrations};
    use crate::models::NewOccurrenceInput;
    use crate::reconstrucao::modelos::energia;
    use crate::workspace::{manifest::Manifest, paths::sqlite_path};

    struct Caso {
        _pasta: tempfile::TempDir,
        ws: PathBuf,
        conn: Connection,
        occ: Uuid,
    }

    fn caso() -> Caso {
        let pasta = tempfile::tempdir().unwrap();
        let ws = crate::workspace::create::create_workspace(NewOccurrenceInput::default(), pasta.path()).unwrap().path;
        let occ = Manifest::read(&ws).unwrap().occurrence_id;
        let mut conn = open_connection(&sqlite_path(&ws)).unwrap();
        run_migrations(&mut conn).unwrap();
        Caso { _pasta: pasta, ws, conn, occ }
    }

    fn meio() -> Meio<'static> {
        let perfil = PeritoProfile { full_name: "André".into(), registration: "123".into(), role: "Perito Criminal".into(), ..Default::default() };
        let agora = chrono::Utc.with_ymd_and_hms(2026, 11, 27, 15, 0, 0).unwrap();
        Meio { calcular: calculo::calcular, biblioteca: biblioteca::biblioteca(), versao_sicro: "teste", agora, perfil, instituicao: InstitutionSettings::default() }
    }

    fn salvar(c: &Caso, a: &CalculoAberto, entradas: Vec<EntradaVinculada>, semente: u64, ciencias: Vec<Ciencia>, m: &Meio) -> CalculoAberto {
        let d = &a.doc;
        let mut config = d.config.clone();
        config.semente = semente;
        let p = PedidoSalvar { id: d.id, revisao: d.revisao, titulo: d.titulo.clone(), entradas, cenarios: vec![], config, ciencias };
        salvar_impl(&c.conn, &c.occ, &c.ws, p, m).unwrap()
    }

    /// Um cálculo de energia com as entradas da fixture; ciente nos periciais (a rigidez sem incerteza).
    fn energia_da_fixture(c: &Caso, nome: &str, modelo: &str, semente: u64, m: &Meio) -> CalculoAberto {
        let f: CalculoDoc = serde_json::from_value(ler(nome)).unwrap();
        let a = criar_impl(&c.conn, &c.occ, &c.ws, &PedidoCriar { modelo_id: modelo.into(), titulo: nome.into() }, m).unwrap();
        let a = salvar(c, &a, f.entradas, semente, vec![], m);
        assert_eq!(a.doc.estado, EstadoCalculo::Calculado, "{nome}: {:?}", a.doc.problemas);
        ciente(c, &a, m)
    }

    fn ciente(c: &Caso, a: &CalculoAberto, m: &Meio) -> CalculoAberto {
        let mut ciencias = a.doc.ciencias.clone();
        for x in a.doc.resultado.iter().flat_map(|r| r.avisos.iter()).filter(|x| x.nivel == Nivel::Pericial && x.origem.is_none()) {
            ciencias.push(Ciencia { codigo: x.codigo.clone(), chave: x.chave.clone(), item: x.item, n: x.n, ciente_em: String::new() });
        }
        salvar(c, a, a.doc.entradas.clone(), a.doc.config.semente, ciencias, m)
    }

    fn energia_lida(c: &Caso, origem: &CalculoAberto, leitor: &CalculoAberto, item: u32, m: &Meio) -> EntradaVinculada {
        let pede = PedidoLeitura::Calculo(LeituraCalculo {
            id: origem.doc.id,
            saida: energia::SAIDA_E.into(),
            item: 0,
            leitor: Some(leitor.doc.id),
            para: Some(RefEntrada { chave: "e".into(), item }),
        });
        let l = ler_origem_impl(&c.conn, &c.occ, &c.ws, &pede, m).unwrap();
        EntradaVinculada { chave: "e".into(), item, unidade: l.unidade, distribuicao: l.distribuicao, procedencia: l.procedencia }
    }

    fn saida<'a>(a: &'a CalculoAberto, chave: &str, item: u32) -> &'a ResultadoSaida {
        let r = a.doc.resultado.as_ref().unwrap();
        calculo::cenario_base(r).unwrap().saidas.iter().find(|s| s.chave == chave && s.item == item).unwrap()
    }

    /// Energia do veículo 1 pelo ensaio (b₀ em faixa) e do 2 com A e B dados → ΔV que lê as duas (`Procedencia::Calculo`,
    /// saída `e`, encadeadas) → central = a conta com as energias centrais das origens → destaque "ΔV …" → Refazer =
    /// Igual → o esmagamento da energia 1 muda → o ΔV reaberto acusa `origem_desatualizada` na `e` do veículo 1 e não na
    /// do 2. A EBS não é oferecida ao ΔV (só a energia é encadeável).
    #[test]
    fn energias_de_dois_calculos_e_a_origem_desatualizada() {
        let c = caso();
        let m = meio();
        let e1 = energia_da_fixture(&c, "f5-energia-ensaio-forma.json", energia::ID_ENSAIO, 20_261_211, &m);
        let e2 = energia_da_fixture(&c, "f5-energia-forma.json", energia::ID, 20_261_212, &m);
        let d = criar_impl(&c.conn, &c.occ, &c.ws, &PedidoCriar { modelo_id: dv::ID.into(), titulo: "ΔV".into() }, &m).unwrap();
        let massa = |item: u32, media: f64| EntradaVinculada {
            chave: "m".into(),
            item,
            unidade: Unidade::Kg,
            distribuicao: Distribuicao::Normal { media, desvio: 20.0, min: None, max: None },
            procedencia: Procedencia::Informado(ProcInformado { fonte: "documento do veículo".into() }),
        };
        let entradas = vec![energia_lida(&c, &e1, &d, 0, &m), massa(0, 1250.0), energia_lida(&c, &e2, &d, 1, &m), massa(1, 1300.0)];
        for e in [&entradas[0], &entradas[2]] {
            assert!(matches!((&e.procedencia, &e.distribuicao), (Procedencia::Calculo(p), Distribuicao::Encadeada) if p.saida == energia::SAIDA_E));
        }
        let d = salvar(&c, &d, entradas, 20_261_213, vec![], &m);
        assert_eq!(d.doc.estado, EstadoCalculo::Calculado, "{:?}", d.doc.problemas);
        // central: a conta com as energias centrais das origens (kJ → J) e as massas centrais
        let (ec1, ec2) = (saida(&e1, "e", 0).central.v * 1000.0, saida(&e2, "e", 0).central.v * 1000.0);
        let y = avaliar(&x(ec1, 1250.0, ec2, 1300.0)).unwrap();
        for k in 0..2 {
            assert!(perto(saida(&d, "dv", k).central.v, kmh(y[k as usize]), 1e-12), "{k}");
        }
        let r = d.doc.resultado.as_ref().unwrap();
        assert!(r.conclusao.ends_with(&format!("{DELTA_V_NAO_E_VELOCIDADE}{INTERVALOS_DEPENDENTES}{RESULTADOS_SEM_RIGIDEZ_NEM_ENSAIO}")), "{}", r.conclusao);
        let destaque = listar_impl(&c.conn, &c.occ).unwrap().into_iter().find(|l| l.id == d.doc.id).unwrap().destaque;
        // fecho F5 (pendência 1): a lista diz o veículo por extenso
        assert_eq!(destaque, Some(format!("ΔV Veículo 1 {} km/h · Veículo 2 {} km/h", saida(&d, "dv", 0).central.t, saida(&d, "dv", 1).central.t)));
        assert_eq!(refazer_impl(&c.conn, &c.occ, &d.doc.id.to_string(), &m).unwrap(), Comparacao::Igual);
        // a energia do veículo 1 muda (o esmagamento da estação 2)
        let mut novas = e1.doc.entradas.clone();
        let k = novas.iter().position(|e| e.chave == "c" && e.item == 1).unwrap();
        novas[k].distribuicao = Distribuicao::Normal { media: 38.0, desvio: 1.0, min: None, max: None };
        let e1b = salvar(&c, &e1, novas, e1.doc.config.semente, e1.doc.ciencias.clone(), &m);
        assert_eq!(e1b.doc.estado, EstadoCalculo::Calculado, "{:?}", e1b.doc.problemas);
        let reaberto = abrir_impl(&c.conn, &c.occ, &c.ws, &d.doc.id.to_string(), &m).unwrap();
        let estados: Vec<(&str, u32, SituacaoOrigem)> = reaberto.origens.iter().map(|o| (o.chave.as_str(), o.item, o.situacao)).collect();
        assert_eq!(estados, [("e", 0, SituacaoOrigem::Desatualizada), ("e", 1, SituacaoOrigem::Atual)]);
        let acusa: Vec<(&str, Option<&str>, Option<u32>)> = reaberto.avisos.iter().map(|a| (a.codigo.as_str(), a.chave.as_deref(), a.item)).collect();
        assert_eq!(acusa, [(codigo::ORIGEM_DESATUALIZADA, Some("e"), Some(0))]);
    }
}
