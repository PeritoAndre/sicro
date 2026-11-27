// Testes do pacote M4 (contrato-f3, (k)): o modelo `momentum_colinear` e o aviso `mesma_grandeza_nas_origens`
// (`calculo::mesma_grandeza_nas_origens`). Dono: M4.
//
// Fontes abertas (dossiê, `pesquisa/fontes/`): OpenStax, University Physics v. 1, seção 9.4, exemplo 9.13
// ("M_T v_T,i + M_c v_c,i = M_T v_T,f + M_c v_c,f"; "11.0 m/s", "27.5 m/s", "4.5 × 10⁵ J", "1.8 × 10⁵ J"); McNally e
// Bartlett 2002, eq. 1. Os números de ouro são os de contrato-f3, (d), refeitos em `adendos/f3/abertura-referencia.py`
// e `critica-referencia.py`; a conferência por fora do M4 está no relato (`adendos/f3/M4-construcao.md`).

use std::path::Path;

use chrono::TimeZone;
use serde_json::Value;
use uuid::Uuid;

use crate::models::reconstrucao::*;
use crate::reconstrucao::avisos::{self, codigo, falha};
use crate::reconstrucao::biblioteca;
use crate::reconstrucao::calculo::{self, Contexto, PedidoCalculo};
use crate::reconstrucao::conclusao::Sentido;
use crate::reconstrucao::formato::{self, MENOS};
use crate::reconstrucao::grandeza;
use crate::reconstrucao::modelo::{ContextoAvisos, Falha, Forma, Modelo};
use crate::reconstrucao::modelos::momentum_colinear::{self as col, conta, X_M1, X_M2, X_V2, X_VS1, X_VS2, Y_DV1, Y_DV2, Y_EC, Y_V1};
use crate::reconstrucao::modelos::{self, evitabilidade, frenagem, trechos};

const NE: usize = 5;

fn modelo() -> &'static dyn Modelo {
    modelos::achar(col::ID, 1).expect("modelo colinear")
}

fn forma() -> Forma {
    Forma::nova(&modelo().descricao(), &[]).unwrap()
}

/// Entradas em SI: v₂, m₁, v_s₁, m₂, v_s₂ (m/s e kg).
fn x(v2: f64, m1: f64, vs1: f64, m2: f64, vs2: f64) -> [f64; NE] {
    let mut x = [f64::NAN; NE];
    (x[X_V2], x[X_M1], x[X_VS1], x[X_M2], x[X_VS2]) = (v2, m1, vs1, m2, vs2);
    x
}

fn avaliar(x: &[f64; NE]) -> Result<[f64; 4], Falha> {
    let mut y = [f64::NAN; 4];
    modelo().avaliar(&forma(), x, &mut y).map(|()| y)
}

fn perto(a: f64, b: f64, rel: f64) -> bool {
    (a - b).abs() <= rel * b.abs()
}

fn kmh(v: f64) -> f64 {
    grandeza::para_si(Unidade::KmH, v)
}

/// C1: OpenStax 9.13, caminhão de 3000 kg parado atingido pelo carro de 1200 kg; os dois arrastam juntos 10 m com
/// μ 0,62: v_s₂ = √(2·0,62·9,81·10) (o carro para no contato: v_s₁ = 0 na leitura do contrato).
fn c1() -> [f64; NE] {
    x(0.0, 1200.0, 0.0, 3000.0, (2.0 * 0.62 * 9.81 * 10.0_f64).sqrt())
}

fn raiz() -> std::path::PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/reconstrucao")
}

fn ler(nome: &str) -> Value {
    serde_json::from_str(&std::fs::read_to_string(raiz().join(nome)).unwrap()).unwrap()
}

// ---------------------------------------------------------------------------
// Casos de ouro, (d)

/// C1. OpenStax 9.13: "v = 11.0 m/s" depois, "27.5 m/s" antes; "4.5 × 10⁵ J" → "1.8 × 10⁵ J". A fonte chega a 27,5
/// com o 11,0 arredondado (com o v_s₂ inteiro: 27,573); a razão de energias é m₁/(m₁ + m₂) = 0,4 exata na colisão
/// plástica com o 2 parado.
#[test]
fn c1_openstax_9_13() {
    let y = avaliar(&c1()).unwrap();
    assert!(perto(y[Y_V1], 27.573_084_702_3, 1e-12), "{}", y[Y_V1]);
    assert!(perto(y[Y_EC], 0.4, 1e-12), "{}", y[Y_EC]);
    assert!(perto(y[Y_DV1], 27.573_084_702_3, 1e-12) && y[Y_DV2] == c1()[X_VS2], "{y:?}");
    // as energias do contrato (456 165,0 e 182 466,0 J, a 0,05 J)
    let (antes, depois) = (0.5 * 1200.0 * y[Y_V1] * y[Y_V1], 0.5 * 3000.0 * c1()[X_VS2] * c1()[X_VS2]);
    assert!((antes - 456_165.0).abs() < 0.05 && (depois - 182_466.0).abs() < 0.05, "{antes} {depois}");
    // a conta da fonte, com o 11,0 impresso: 27,5 m/s e "4.5 × 10⁵ J" → "1.8 × 10⁵ J"
    let mut fonte = c1();
    fonte[X_VS2] = 11.0;
    let v = avaliar(&fonte).unwrap()[Y_V1];
    assert!(perto(v, 27.5, 1e-15));
    assert_eq!((format!("{:.1e}", 0.5 * 1200.0 * v * v), format!("{:.1e}", 0.5 * 3000.0 * 11.0 * 11.0)), ("4.5e5".to_string(), "1.8e5".to_string()));
}

/// C2. Traseira com o 2 andando (conta fechada): 1500 e 1200 kg, v₂ 30 km/h, saídas 40 e 55 km/h → v₁ 60 km/h,
/// ΔV 20 e 25 km/h, energia (1500·40² + 1200·55²)/(1500·60² + 1200·30²) = 6,03/6,48.
#[test]
fn c2_traseira_com_o_2_andando() {
    let y = avaliar(&x(kmh(30.0), 1500.0, kmh(40.0), 1200.0, kmh(55.0))).unwrap();
    assert!(perto(y[Y_V1], kmh(60.0), 1e-12), "{}", y[Y_V1] * 3.6);
    assert!(perto(y[Y_DV1], kmh(20.0), 1e-12) && perto(y[Y_DV2], kmh(25.0), 1e-12), "{y:?}");
    assert!(perto(y[Y_EC], 0.930_555_555_555_6, 1e-12) && perto(y[Y_EC], 6.03 / 6.48, 1e-12), "{}", y[Y_EC]);
}

/// C3 e a ordem das conferências: v₁ = 0 ≤ v₂ = 0 → `sem_aproximacao`; v₁ < 0 (que também é ≤ v₂) →
/// `velocidade_negativa` primeiro; a mesma falha na memória.
#[test]
fn c3_sem_aproximacao_e_a_ordem() {
    let mut c3 = c1();
    c3[X_VS2] = 0.0;
    assert_eq!(avaliar(&c3), Err(Falha(falha::SEM_APROXIMACAO)));
    assert_eq!(modelo().memoria(&forma(), &c3, &[2, 2, 2, 2]), Err(Falha(falha::SEM_APROXIMACAO)));
    // o 2 andando a 10 m/s e os dois parados depois: v₁ = −25 m/s
    let negativa = x(10.0, 1200.0, 0.0, 3000.0, 0.0);
    assert_eq!(avaliar(&negativa), Err(Falha(falha::VELOCIDADE_NEGATIVA)));
    assert_eq!(modelo().memoria(&forma(), &negativa, &[2, 2, 2, 2]), Err(Falha(falha::VELOCIDADE_NEGATIVA)));
    // v₁ igual a v₂ (não alcança) e um pouco acima
    let igual = x(10.0, 1000.0, 10.0, 1000.0, 10.0);
    assert_eq!(avaliar(&igual), Err(Falha(falha::SEM_APROXIMACAO)));
    assert!(avaliar(&x(10.0, 1000.0, 10.0, 1000.0, 10.5)).is_ok());
    // frontal de massas iguais em que os dois param: v₁ = −v₂
    let y = avaliar(&x(-10.0, 1000.0, 0.0, 1000.0, 0.0)).unwrap();
    assert_eq!((y[Y_V1], y[Y_DV1], y[Y_DV2], y[Y_EC]), (10.0, 10.0, 10.0, 0.0));
    let y = avaliar(&x(-5.0, 1000.0, 0.0, 2000.0, 0.0)).unwrap();
    assert_eq!(y[Y_V1], 10.0);
}

/// Sinais na reta: o sentido positivo é o de marcha do 1. Frontal (o 2 vindo de frente, v₂ < 0) refeita pela
/// conservação; deslocar o referencial (somar u a todas as velocidades) desloca v₁ de u e não muda ΔV; e a
/// conservação m₁v₁ + m₂v₂ = m₁v_s₁ + m₂v_s₂ numa grade.
#[test]
fn sinais_e_referencial() {
    // frontal: 1000 kg a 20 m/s contra 1000 kg a −10 m/s, plástica: saem juntos a 5 m/s
    let y = avaliar(&x(-10.0, 1000.0, 5.0, 1000.0, 5.0)).unwrap();
    assert!(perto(y[Y_V1], 20.0, 1e-15) && perto(y[Y_DV1], 15.0, 1e-15) && perto(y[Y_DV2], 15.0, 1e-15), "{y:?}");
    assert!(perto(y[Y_EC], (1000.0 * 25.0 + 1000.0 * 25.0) / (1000.0 * 400.0 + 1000.0 * 100.0), 1e-15));
    // `+ m₂·v₂` no lugar de `−` daria 0: v₂ entra com o sinal dele
    let (mut casos, mut fora) = (0, 0);
    for (m1, m2) in [(100.0, 40_000.0), (850.0, 1500.0), (1500.0, 1200.0), (12_000.0, 900.0)] {
        for v2 in [-20.0, -5.3, 0.0, 3.7, 12.5] {
            for vs1 in [0.0, 0.37, 7.1, 13.9] {
                for vs2 in [0.0, 2.2, 11.0, 25.7] {
                    let Ok(y) = avaliar(&x(v2, m1, vs1, m2, vs2)) else {
                        fora += 1;
                        continue;
                    };
                    let (p_antes, p_depois) = (m1 * y[Y_V1] + m2 * v2, m1 * vs1 + m2 * vs2);
                    assert!((p_antes - p_depois).abs() <= 1e-12 * (m1 * y[Y_V1]).abs().max(m2 * vs2).max(m2 * v2.abs()).max(1.0), "{m1} {m2} {v2} {vs1} {vs2}");
                    assert!(y[Y_V1] > v2 && y[Y_V1] >= 0.0);
                    let u = 3.25;
                    if let Ok(z) = avaliar(&x(v2 + u, m1, vs1 + u, m2, vs2 + u)) {
                        assert!((z[Y_V1] - (y[Y_V1] + u)).abs() <= 1e-12 * (y[Y_V1] + u).abs().max(1.0) * (1.0 + m2 / m1), "{m1} {m2} {v2} {vs1} {vs2}");
                        assert!((z[Y_DV1] - y[Y_DV1]).abs() < 1e-9 * (1.0 + m2 / m1) && (z[Y_DV2] - y[Y_DV2]).abs() < 1e-12);
                    }
                    casos += 1;
                }
            }
        }
    }
    assert!(casos > 200 && fora > 0, "{casos} {fora}");
}

/// `avaliar` pura (bits iguais em duas chamadas, qualquer `y` de partida) e as posições pela forma.
#[test]
fn avaliar_pura_e_posicoes() {
    for xx in [c1(), x(kmh(30.0), 1500.0, kmh(40.0), 1200.0, kmh(55.0)), x(-3.3, 777.0, 1.25, 2345.0, 9.75)] {
        let mut y1 = [f64::NAN; 4];
        let mut y2 = [0.0; 4];
        modelo().avaliar(&forma(), &xx, &mut y1).unwrap();
        modelo().avaliar(&forma(), &xx, &mut y2).unwrap();
        assert_eq!(y1.map(f64::to_bits), y2.map(f64::to_bits));
    }
    let f = forma();
    let mut xx = [f64::NAN; NE];
    for ((c, i), v) in [("v_2", 0), ("m", 0), ("v_s", 0), ("m", 1), ("v_s", 1)].into_iter().zip([1.5, 900.0, 4.0, 1800.0, 6.0]) {
        xx[f.entrada(c, i).unwrap()] = v;
    }
    let y = avaliar(&xx).unwrap();
    let v1: f64 = (900.0 * 4.0 + 1800.0 * 6.0 - 1800.0 * 1.5) / 900.0;
    assert_eq!(y[f.saida("v_1", 0).unwrap()].to_bits(), v1.to_bits());
    assert_eq!(y[f.saida("dv", 1).unwrap()], 4.5);
}

// ---------------------------------------------------------------------------
// Avisos do modelo

fn codigos_do_modelo(xx: &[f64; NE]) -> Vec<String> {
    let (sem, pad) = ([false; NE], [false; NE]);
    let ctx = ContextoAvisos { centrais: xx, sem_incerteza: &sem, no_padrao: &pad };
    modelo().avisos(&forma(), &ctx).into_iter().map(|a| a.codigo).collect()
}

/// `energia_cresce` só com r_K > 1 no centro (estrito: a elástica, r_K = 1, não avisa); as três ressalvas sempre, na
/// ordem do catálogo, sem entrada citada; centro fora do domínio: só as ressalvas.
#[test]
fn avisos_do_modelo() {
    let ressalvas = [codigo::MOMENTUM_SEM_FORCAS_EXTERNAS, codigo::VELOCIDADE_NO_IMPACTO, codigo::SAIDA_NO_SENTIDO_DO_VEICULO_UM];
    assert_eq!(codigos_do_modelo(&c1()), ressalvas);
    // 1000 kg a 14 m/s contra 100 kg parado; saídas 10 e 40 m/s: r_K = 260 000 / 196 000
    let cresce = x(0.0, 1000.0, 10.0, 100.0, 40.0);
    assert!(perto(avaliar(&cresce).unwrap()[Y_EC], 260.0 / 196.0, 1e-15));
    let mut com = vec![codigo::ENERGIA_CRESCE];
    com.extend(ressalvas);
    assert_eq!(codigos_do_modelo(&cresce), com);
    // elástica de massas iguais: troca as velocidades, r_K = 1 exato
    let elastica = x(0.0, 1000.0, 0.0, 1000.0, 20.0);
    assert_eq!(avaliar(&elastica).unwrap()[Y_EC], 1.0);
    assert_eq!(codigos_do_modelo(&elastica), ressalvas);
    let mut c3 = c1();
    c3[X_VS2] = 0.0;
    assert_eq!(codigos_do_modelo(&c3), ressalvas);
    let (sem, pad) = ([false; NE], [false; NE]);
    let lista = modelo().avisos(&forma(), &ContextoAvisos { centrais: &cresce, sem_incerteza: &sem, no_padrao: &pad });
    assert_eq!(lista[0].nivel, Nivel::Pericial);
    assert!(lista[1..].iter().all(|a| a.nivel == Nivel::Ressalva && a.chave.is_none()));
    assert!(lista.windows(2).all(|w| avisos::ordem(&w[0].codigo) < avisos::ordem(&w[1].codigo)));
}

/// Fecho F3 (pendência 2): `saida_do_veiculo_um_maior` (pericial, pelo caso central) quando o veículo 1, que alcança, sai mais
/// rápido que o 2 (estrito). 1000 × 1000 kg, o 2 parado: saídas 10 e 5 m/s avisam; 5 e 10, não; iguais (plástica), não.
/// Não é falha por iteração: o cálculo sai, com o aviso no resultado e o texto do PDF do catálogo.
#[test]
fn fecho_saida_do_veiculo_um_maior() {
    let ressalvas = [codigo::MOMENTUM_SEM_FORCAS_EXTERNAS, codigo::VELOCIDADE_NO_IMPACTO, codigo::SAIDA_NO_SENTIDO_DO_VEICULO_UM];
    let trocadas = x(0.0, 1000.0, 10.0, 1000.0, 5.0);
    assert!(avaliar(&trocadas).is_ok());
    assert_eq!(codigos_do_modelo(&trocadas), [&[codigo::SAIDA_DO_VEICULO_UM_MAIOR][..], &ressalvas].concat());
    assert_eq!(codigos_do_modelo(&x(0.0, 1000.0, 5.0, 1000.0, 10.0)), ressalvas);
    assert_eq!(codigos_do_modelo(&x(0.0, 1000.0, 7.5, 1000.0, 7.5)), ressalvas);
    assert_eq!(avisos::nivel(codigo::SAIDA_DO_VEICULO_UM_MAIOR), Nivel::Pericial);
    assert_eq!(avisos::mensagem(codigo::SAIDA_DO_VEICULO_UM_MAIOR), "Veículo 1 sai mais rápido que o veículo 2");
    assert!(avisos::texto_pdf(codigo::SAIDA_DO_VEICULO_UM_MAIOR).contains("as velocidades de saída podem estar trocadas"));
    // de ponta a ponta, com incerteza (iterações dos dois lados): calcula e avisa pelo centro, sem entrada citada
    let doc = |vs1: f64, vs2: f64| {
        vec![
            parado(),
            ev("m", 0, Unidade::Kg, normal(1000.0, 10.0), informado("Documento do veículo")),
            ev("v_s", 0, Unidade::MS, normal(vs1, 0.5), informado("Vídeo")),
            ev("m", 1, Unidade::Kg, normal(1000.0, 10.0), informado("Documento do veículo")),
            ev("v_s", 1, Unidade::MS, normal(vs2, 0.5), informado("Vídeo")),
        ]
    };
    let r = calcular(col::ID, &doc(10.0, 5.0), 2000, 7);
    let a = r.avisos.iter().find(|a| a.codigo == codigo::SAIDA_DO_VEICULO_UM_MAIOR).expect("aviso");
    assert_eq!((a.nivel, a.chave.as_deref(), a.origem.as_deref()), (Nivel::Pericial, None, None));
    let r = calcular(col::ID, &doc(5.0, 10.0), 2000, 7);
    assert!(r.avisos.iter().all(|a| a.codigo != codigo::SAIDA_DO_VEICULO_UM_MAIOR));
}

// ---------------------------------------------------------------------------
// Memória

fn campos(p: &PassoMemoria) -> [&str; 6] {
    [&p.simbolo, &p.descricao, &p.expressao, &p.substituido, &p.resultado, &p.typst]
}

fn casas_fixas(xx: &[f64; NE]) -> [i32; 4] {
    let y = avaliar(xx).unwrap();
    let mut c = [0; 4];
    for (j, un) in [(Y_V1, Unidade::KmH), (Y_EC, Unidade::Pct), (Y_DV1, Unidade::KmH), (Y_DV2, Unidade::KmH)] {
        c[j] = formato::casas_do_valor(grandeza::de_si(un, y[j]), 0.0);
    }
    c
}

/// Memória de C1 sem incerteza, caractere a caractere (os números com seis significativos; os últimos passos com
/// quatro, D-A): o destaque de L1 é "99,26 km/h".
#[test]
fn memoria_de_c1() {
    let casas = casas_fixas(&c1());
    assert_eq!(casas, [2, 2, 2, 2]);
    let passos = modelo().memoria(&forma(), &c1(), &casas).unwrap();
    let esperado: [[&str; 6]; 5] = [
        [
            "v₁",
            "Velocidade do veículo 1 no impacto",
            "v₁ = (m₁·v_s₁ + m₂·v_s₂ − m₂·v₂) / m₁",
            "v₁ = (1200 × 0 + 3000 × 11,0292 − 3000 × 0) / 1200",
            "27,5731 m/s",
            r#"v_1 = (m_1 v_(s,1) + m_2 v_(s,2) - m_2 v_2) / m_1 = ("1200" times "0" + "3000" times "11,0292" - "3000" times "0") / "1200" = "27,5731 m/s""#,
        ],
        ["v₁", "Velocidade do veículo 1 no impacto", "v₁ [km/h] = 3,6·v₁ [m/s]", "v₁ = 3,6 × 27,5731", "99,26 km/h", r#"v_1 = "3,6" times "27,5731" = "99,26 km/h""#],
        [
            "ΔV₁",
            "Variação de velocidade (ΔV) · Veículo 1",
            "ΔV₁ [km/h] = 3,6·|v_s₁ − v₁|",
            "ΔV₁ = 3,6 × |0 − 27,5731|",
            "99,26 km/h",
            r#"Delta V_1 = "3,6" abs(v_(s,1) - v_1) = "3,6" times abs("0" - "27,5731") = "99,26 km/h""#,
        ],
        [
            "ΔV₂",
            "Variação de velocidade (ΔV) · Veículo 2",
            "ΔV₂ [km/h] = 3,6·|v_s₂ − v₂|",
            "ΔV₂ = 3,6 × |11,0292 − 0|",
            "39,71 km/h",
            r#"Delta V_2 = "3,6" abs(v_(s,2) - v_2) = "3,6" times abs("11,0292" - "0") = "39,71 km/h""#,
        ],
        [
            "r_K",
            "Energia cinética depois / antes",
            "r_K = (m₁·v_s₁² + m₂·v_s₂²)/(m₁·v₁² + m₂·v₂²)",
            "r_K = (1200 × 0² + 3000 × 11,0292²)/(1200 × 27,5731² + 3000 × 0²)",
            "40,00 %",
            r#"r_K = (m_1 v_(s,1)^2 + m_2 v_(s,2)^2) / (m_1 v_1^2 + m_2 v_2^2) = ("1200" times "0"^2 + "3000" times "11,0292"^2) / ("1200" times "27,5731"^2 + "3000" times "0"^2) = "40,00 %""#,
        ],
    ];
    assert_eq!(passos.iter().map(campos).collect::<Vec<_>>(), esperado);
    // com as casas da incerteza (uma casa), os últimos passos seguem o destaque
    let p = modelo().memoria(&forma(), &c1(), &[1, 1, 1, 1]).unwrap();
    assert_eq!([p[1].resultado.as_str(), p[2].resultado.as_str(), p[4].resultado.as_str()], ["99,3 km/h", "99,3 km/h", "40,0 %"]);
}

/// v₂ negativo (frontal) entre parênteses, com U+2212, nos fatores, no quadrado e no módulo; nenhum hífen.
#[test]
fn memoria_com_v2_negativo() {
    let xx = x(-10.0, 1000.0, 5.0, 1000.0, 5.0);
    let p = modelo().memoria(&forma(), &xx, &casas_fixas(&xx)).unwrap();
    assert_eq!(p[0].substituido, format!("v₁ = (1000 × 5 + 1000 × 5 − 1000 × ({MENOS}10)) / 1000"));
    assert_eq!(p[3].substituido, format!("ΔV₂ = 3,6 × |5 − ({MENOS}10)|"));
    assert!(p[4].substituido.ends_with(&format!("1000 × ({MENOS}10)²)")), "{}", p[4].substituido);
    assert!(p[0].typst.contains(r#""1000" times ("−10")) / "1000""#), "{}", p[0].typst);
    assert!(p.iter().all(|q| !q.substituido.contains('-') && !q.resultado.contains('-')));
    assert_eq!([p[0].resultado.as_str(), p[1].resultado.as_str()], ["20 m/s", "72,00 km/h"]);
}

/// Os números impressos num texto, na ordem; "−" seguido de espaço é operador; dígito subscrito ou "²" não conta.
fn numeros(texto: &str) -> Vec<&str> {
    let cs: Vec<(usize, char)> = texto.char_indices().collect();
    let digito = |k: usize| cs.get(k).is_some_and(|(_, c)| c.is_ascii_digit());
    let (mut saida, mut i) = (Vec::new(), 0);
    while i < cs.len() {
        if digito(i) || (cs[i].1 == MENOS && digito(i + 1)) {
            let mut j = i + 1;
            while digito(j) || (cs.get(j).is_some_and(|(_, c)| *c == ',') && digito(j + 1)) {
                j += 1;
            }
            saida.push(&texto[cs[i].0..cs.get(j).map_or(texto.len(), |(p, _)| *p)]);
            i = j;
        } else {
            i += 1;
        }
    }
    saida
}

fn le(t: &str) -> f64 {
    t.replace(MENOS, "-").replace(',', ".").parse().unwrap_or_else(|_| panic!("não é número: {t:?}"))
}

fn casas_de(t: &str) -> i32 {
    t.split_once(',').map_or(0, |(_, d)| d.len() as i32)
}

fn sem(t: &str, sufixo: &str) -> String {
    t.strip_suffix(sufixo).unwrap_or_else(|| panic!("{t} sem {sufixo}")).to_string()
}

/// Refaz os cinco passos só com os números impressos e devolve, por passo, (refeito, impresso sem unidade); confere a
/// forma do texto e que o resultado de um passo é o número substituído no seguinte.
fn refazer(p: &[PassoMemoria]) -> [(f64, String); 5] {
    let [p1, p2, p3, p4, p5] = p else { panic!("{} passos", p.len()) };
    let n1 = numeros(&p1.substituido);
    let [m1, vs1, m2, vs2, m2b, v2, m1b] = n1[..] else { panic!("{}", p1.substituido) };
    assert_eq!((m1, m2), (m1b, m2b));
    let v1 = sem(&p1.resultado, " m/s");
    let [tres6, v1b] = numeros(&p2.substituido)[..] else { panic!("{}", p2.substituido) };
    assert_eq!((tres6, v1b), ("3,6", v1.as_str()));
    let [_, a3, b3] = numeros(&p3.substituido)[..] else { panic!("{}", p3.substituido) };
    let [_, a4, b4] = numeros(&p4.substituido)[..] else { panic!("{}", p4.substituido) };
    assert_eq!((a3, b3, a4, b4), (vs1, v1.as_str(), vs2, v2));
    let [r1, r2, r3, r4, r5, r6, r7, r8] = numeros(&p5.substituido)[..] else { panic!("{}", p5.substituido) };
    assert_eq!([r1, r2, r3, r4, r5, r6, r7, r8], [m1, vs1, m2, vs2, m1, v1.as_str(), m2, v2]);
    let (m1, vs1, m2, vs2, v2, v1n) = (le(m1), le(vs1), le(m2), le(vs2), le(v2), le(&v1));
    [
        ((m1 * vs1 + m2 * vs2 - m2 * v2) / m1, v1.clone()),
        (3.6 * v1n, sem(&p2.resultado, " km/h")),
        (3.6 * (vs1 - v1n).abs(), sem(&p3.resultado, " km/h")),
        (3.6 * (vs2 - v2).abs(), sem(&p4.resultado, " km/h")),
        (100.0 * (m1 * vs1 * vs1 + m2 * vs2 * vs2) / (m1 * v1n * v1n + m2 * v2 * v2), sem(&p5.resultado, " %")),
    ]
}

/// D-R numa grade (massas de 100 a 40 000 kg, v₂ de −20 a 12,5 m/s, v_s de 0 a 29,3 m/s, com 0, 1, 2, 4 e 6 casas
/// pedidas e as do destaque sem incerteza): cada passo refeito com os operandos impressos, arredondado às casas
/// impressas, fica a ±1 na última delas; os operandos são os textos de `formato::memoria` das entradas (os dos passos
/// de entrada); o impresso é o valor exato arredondado; as casas nunca passam das pedidas (e caem só quando a conta
/// refeita não as sustenta). Sem exceção.
#[test]
fn memoria_fecha_na_calculadora() {
    let massas = [100.0, 850.0, 1234.5, 3000.0, 12_000.0, 40_000.0];
    let (mut casos, mut passos_conferidos, mut diferem, mut menos_casas) = (0_u32, 0_u32, [0_u32; 5], [0_u32; 5]);
    for m1 in massas {
        for m2 in massas {
            for v2 in [-20.0, -5.3, 0.0, 3.7, 12.5] {
                for vs1 in [0.0, 0.37, 7.1, 13.9, 29.3] {
                    for vs2 in [0.0, 2.2, 11.029_233_880_9, 25.7] {
                        let xx = x(v2, m1, vs1, m2, vs2);
                        let Ok(c) = conta(&forma(), &xx) else { continue };
                        let exatos = [c.v1, 3.6 * c.v1, 3.6 * c.dv1, 3.6 * c.dv2, 100.0 * c.ec];
                        let cf = casas_fixas(&xx);
                        for pedidas in [[0; 4], [1; 4], [2; 4], [4; 4], [6; 4], cf] {
                            let p = modelo().memoria(&forma(), &xx, &pedidas).unwrap();
                            let onde = format!("m {m1} {m2}, v₂ {v2}, v_s {vs1} {vs2}, casas {pedidas:?}");
                            let n0 = numeros(&p[0].substituido);
                            let entradas: Vec<String> = [m1, vs1, m2, vs2, v2].iter().map(|v| formato::memoria(*v)).collect();
                            assert_eq!([n0[0], n0[1], n0[2], n0[3], n0[5]], [&entradas[0], &entradas[1], &entradas[2], &entradas[3], &entradas[4]].map(String::as_str), "{onde}");
                            let teto = [formato::casas_significativas(c.v1, 6), pedidas[Y_V1], pedidas[Y_DV1], pedidas[Y_DV2], pedidas[Y_EC]];
                            for (k, ((refeito, impresso), exato)) in refazer(&p).iter().zip(exatos).enumerate() {
                                // sem vírgula (casas ≤ 0, "13410"): a maior casa que dá esse texto
                                let n = if impresso.contains(',') || k == 0 {
                                    casas_de(impresso)
                                } else {
                                    (-2..=teto[k].min(0)).rev().find(|c| formato::arredondar(exato, *c) == *impresso).unwrap_or_else(|| panic!("{onde}: {impresso}"))
                                };
                                assert!(n <= teto[k].max(if k == 0 { 0 } else { -2 }), "{onde}: passo {} com {n} casas", k + 1);
                                assert_eq!(le(impresso), le(&formato::arredondar(exato, n)), "{onde}: passo {}", k + 1);
                                let u = ((le(&formato::arredondar(*refeito, n)) - le(impresso)).abs() * 10_f64.powi(n)).round() as u32;
                                assert!(u <= 1, "{onde}: passo {} refeito {refeito} × {impresso}", k + 1);
                                diferem[k] += u32::from(u > 0);
                                // o intermediário perde os zeros à direita: compara pelo teto
                                menos_casas[k] += u32::from(k > 0 && n < teto[k]);
                                passos_conferidos += 1;
                            }
                        }
                        casos += 1;
                    }
                }
            }
        }
    }
    let medido = format!("{casos} casos; {passos_conferidos} passos; última casa refeita difere em {diferem:?}; com menos casas que as pedidas em {menos_casas:?}");
    println!("memoria_fecha_na_calculadora (colinear): {medido}");
    assert!(casos > 2000, "{medido}");
    // a grade passa por casos que a regra corta (6 casas pedidas em km/h)
    assert!(menos_casas.iter().sum::<u32>() > 100, "{medido}");
}

/// Cada `typst` da memória (C1, C2, frontal, pesos muito diferentes) e a fórmula do modelo compilam no gerador do
/// relatório, em PDF comum e em PDF/A-2b, sem aviso; os números aparecem no texto extraído.
#[test]
fn typst_da_memoria_compila_no_relatorio() {
    use crate::relatorio_pdf::{self, Entrada, Modelo as ModeloPdf};
    let desc = modelo().descricao();
    let mut equacoes = vec![serde_json::json!({ "typst": desc.formula_typst, "alt": desc.formula })];
    let casos = [c1(), x(kmh(30.0), 1500.0, kmh(40.0), 1200.0, kmh(55.0)), x(-10.0, 1000.0, 5.0, 1000.0, 5.0), x(-5.3, 100.0, 0.37, 40_000.0, 2.2)];
    for xx in &casos {
        for p in modelo().memoria(&forma(), xx, &casas_fixas(xx)).unwrap() {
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
    for t in ["27,5731 m/s", "99,26 km/h", "40,00 %", "11,0292", "72,00 km/h", &format!("{MENOS}10")] {
        assert!(texto.contains(t), "{t}");
    }
}

// ---------------------------------------------------------------------------
// Ponta a ponta por `calculo::calcular`

fn ctx() -> Contexto<'static> {
    Contexto { biblioteca: biblioteca::biblioteca(), versao_sicro: "6.4.0" }
}

fn ev(chave: &str, item: u32, unidade: Unidade, distribuicao: Distribuicao, procedencia: Procedencia) -> EntradaVinculada {
    EntradaVinculada { chave: chave.into(), item, unidade, distribuicao, procedencia }
}

fn informado(fonte: &str) -> Procedencia {
    Procedencia::Informado(ProcInformado { fonte: fonte.into() })
}

fn normal(media: f64, desvio: f64) -> Distribuicao {
    Distribuicao::Normal { media, desvio, min: None, max: None }
}

fn fixo(valor: f64) -> Distribuicao {
    Distribuicao::Fixo { valor }
}

fn config(n: u32, semente: u64) -> ConfigCalculo {
    ConfigCalculo { n, semente, condicoes: vec![], correlacoes: vec![] }
}

fn calcular(id: &str, entradas: &[EntradaVinculada], n: u32, semente: u64) -> ResultadoCalculo {
    let cfg = config(n, semente);
    let p = PedidoCalculo { modelo_id: id, modelo_versao: 1, entradas, cenarios: &[], config: &cfg };
    let c = calculo::calcular(&p, &ctx()).unwrap();
    assert_eq!(c.estado, EstadoCalculo::Calculado, "{id}: {:?}", c.problemas);
    c.resultado.unwrap()
}

/// O documento de C1 com o 2 no padrão (parado): massas e v_s como em C1, informadas, com ou sem incerteza.
fn doc_c1(incerteza: bool) -> Vec<EntradaVinculada> {
    let vs2 = grandeza::de_si(Unidade::KmH, c1()[X_VS2]);
    let (dm, dv) = if incerteza { (20.0, 1.0) } else { (0.0, 0.0) };
    let dist = |media: f64, desvio: f64| if desvio > 0.0 { normal(media, desvio) } else { fixo(media) };
    vec![
        ev("v_2", 0, Unidade::KmH, fixo(0.0), Procedencia::Padrao),
        ev("m", 0, Unidade::Kg, dist(1200.0, dm), informado("Documento do veículo")),
        ev("v_s", 0, Unidade::KmH, fixo(0.0), informado("Parou no contato")),
        ev("m", 1, Unidade::Kg, dist(3000.0, dm), informado("Documento do veículo")),
        ev("v_s", 1, Unidade::KmH, dist(vs2, dv), informado("Arrasto")),
    ]
}

/// C1 pelos comandos de cálculo: sem incerteza, a forma 4 com a premissa do 2 parado e o destaque "99,26 km/h" (L1);
/// com incerteza, a forma 1 com "tratadas como independentes" e a premissa (pela `frase_com` da F0); as duas com a
/// premissa do método, "admitida a conservação da quantidade de movimento no impacto" (fecho F3, pendência 3);
/// as ressalvas do modelo no resultado; nenhuma oração do sentido (nada vem de outro cálculo).
#[test]
fn c1_ponta_a_ponta_com_a_premissa() {
    let desc = modelo().descricao();
    let r = calcular(col::ID, &doc_c1(false), 1000, 7);
    assert_eq!(calculo::destaque(&r, &desc).as_deref(), Some("99,26 km/h"));
    assert_eq!(
        r.conclusao,
        "Admitidos os valores do relatório de cálculo anexo, sem incerteza informada, e admitido o veículo 2 parado no impacto, e admitida a conservação da quantidade de movimento no impacto, calcula-se a velocidade do veículo 1 no impacto em 99,26 km/h."
    );
    let r = calcular(col::ID, &doc_c1(true), 20_000, 20_261_127);
    assert!(
        r.conclusao.starts_with(
            "Admitidas as entradas e as distribuições do relatório de cálculo anexo, tratadas como independentes, e admitido o veículo 2 parado no impacto, e admitida a conservação da quantidade de movimento no impacto, estima-se a velocidade do veículo 1 no impacto em "
        ),
        "{}",
        r.conclusao
    );
    assert!(r.conclusao.contains(" km/h, com intervalo de abrangência de 95 % de ") && r.conclusao.ends_with("(simulação de Monte Carlo, 20.000 iterações)."), "{}", r.conclusao);
    for c in [codigo::MOMENTUM_SEM_FORCAS_EXTERNAS, codigo::VELOCIDADE_NO_IMPACTO, codigo::SAIDA_NO_SENTIDO_DO_VEICULO_UM] {
        assert!(r.avisos.iter().any(|a| a.codigo == c), "{c}");
    }
    assert!(r.avisos.iter().all(|a| a.codigo != codigo::MESMA_GRANDEZA_NAS_ORIGENS && a.codigo != codigo::ENERGIA_CRESCE));
    let s = calculo::saida_principal(calculo::cenario_base(&r).unwrap(), &desc).unwrap();
    assert!(perto(s.central.v, 99.263_104_928_3, 1e-9), "{}", s.central.v);
}

// --- cálculos de origem

/// μ da entrada de biblioteca da fixture (U(0,7; 0,8), "Fixture · asfalto seco"), a mesma nas duas origens.
fn mu_da_biblioteca() -> (Distribuicao, Procedencia) {
    let v = ler("calculo-forma.json");
    let e: EntradaVinculada = serde_json::from_value(v["entradas"][1].clone()).unwrap();
    assert_eq!(e.chave, "mu");
    let Procedencia::Biblioteca(b) = &e.procedencia else { panic!() };
    assert_eq!(b.entrada.grandeza, frenagem::BIB_ATRITO);
    (e.distribuicao, e.procedencia)
}

/// Frenagem até parar, no plano: d normal informada, μ dado, o resto no padrão; `v_f` de outro cálculo, se houver.
fn frenagem(d: f64, ud: f64, mu: (Distribuicao, Procedencia), v_f: Option<ProcCalculo>) -> Vec<EntradaVinculada> {
    let vf = match v_f {
        Some(c) => ev("v_f", 0, Unidade::MS, Distribuicao::Encadeada, Procedencia::Calculo(c)),
        None => ev("v_f", 0, Unidade::KmH, fixo(0.0), Procedencia::Padrao),
    };
    vec![
        ev("d", 0, Unidade::M, normal(d, ud), informado("Trena")),
        ev("mu", 0, Unidade::Adim, mu.0, mu.1),
        ev("eta", 0, Unidade::Pct, fixo(100.0), Procedencia::Padrao),
        ev("theta", 0, Unidade::RampaPct, fixo(0.0), Procedencia::Padrao),
        vf,
        ev("g", 0, Unidade::MS2, fixo(9.81), Procedencia::Padrao),
    ]
}

/// Moto deitada: um trecho de arrasto com f_a informado (grandeza `arrasto_motocicleta`), d normal.
fn arrasto_moto(d: f64) -> Vec<EntradaVinculada> {
    vec![
        ev("v_f", 0, Unidade::KmH, fixo(0.0), Procedencia::Padrao),
        ev("g", 0, Unidade::MS2, fixo(9.81), Procedencia::Padrao),
        ev("d", 0, Unidade::M, normal(d, 0.3), informado("Trena")),
        ev("fa", 0, Unidade::Adim, Distribuicao::Uniforme { min: 0.5, max: 0.7 }, informado("Ensaio")),
        ev("theta", 0, Unidade::RampaPct, fixo(0.0), Procedencia::Padrao),
    ]
}

/// A cópia de um cálculo de origem como a persistência a faz: resumo e avisos do resultado, ciência de cada pericial.
fn copia(titulo: &str, id: &str, entradas: Vec<EntradaVinculada>, semente: u64) -> ProcCalculo {
    let r = calcular(id, &entradas, 1000, semente);
    let base = calculo::cenario_base(&r).unwrap();
    let ciencias = r
        .avisos
        .iter()
        .filter(|a| a.nivel == Nivel::Pericial && a.origem.is_none())
        .map(|a| Ciencia { codigo: a.codigo.clone(), chave: a.chave.clone(), item: a.item, n: a.n, ciente_em: "2026-11-27T06:00:00Z".into() })
        .collect();
    ProcCalculo {
        calculo_id: Uuid::from_u128(u128::from(semente)),
        titulo: titulo.into(),
        saida: "v".into(),
        item: 0,
        revisao: 1,
        modelo_id: id.into(),
        modelo_versao: 1,
        semente,
        entradas,
        resumo: base.entradas.clone(),
        avisos: r.avisos.clone(),
        ciencias,
        lido_em: chrono::Utc.with_ymd_and_hms(2026, 11, 27, 6, 0, 0).unwrap(),
    }
}

fn de_calculo(chave: &str, item: u32, c: ProcCalculo) -> EntradaVinculada {
    ev(chave, item, Unidade::MS, Distribuicao::Encadeada, Procedencia::Calculo(c))
}

/// Colinear com `v_s` dos dois (ou com `v_2`) vindos de fora: massas com incerteza, o resto informado.
fn colinear(v_2: EntradaVinculada, vs1: EntradaVinculada, vs2: EntradaVinculada) -> Vec<EntradaVinculada> {
    vec![
        v_2,
        ev("m", 0, Unidade::Kg, normal(1500.0, 15.0), informado("Documento do veículo")),
        vs1,
        ev("m", 1, Unidade::Kg, normal(1200.0, 12.0), informado("Documento do veículo")),
        vs2,
    ]
}

fn parado() -> EntradaVinculada {
    ev("v_2", 0, Unidade::KmH, fixo(0.0), Procedencia::Padrao)
}

fn marcadas(r: &ResultadoCalculo) -> Vec<(String, u32)> {
    let mut v: Vec<(String, u32)> = r
        .avisos
        .iter()
        .filter(|a| a.codigo == codigo::MESMA_GRANDEZA_NAS_ORIGENS)
        .map(|a| {
            assert!(a.origem.is_none() && a.nivel == Nivel::Pericial, "{a:?}");
            (a.chave.clone().unwrap(), a.item.unwrap())
        })
        .collect();
    v.sort();
    v
}

fn pares(v: &[(&str, u32)]) -> Vec<(String, u32)> {
    v.iter().map(|(c, i)| (c.to_string(), *i)).collect()
}

/// As origens dos testes: A (9 m), B (17 m), C (5 m), cada uma com o μ da mesma entrada de biblioteca.
fn origem(titulo: &str, d: f64, semente: u64) -> ProcCalculo {
    copia(titulo, frenagem::ID, frenagem(d, 0.2, mu_da_biblioteca(), None), semente)
}

/// As regras de (g): duas frenagens com o μ da mesma entrada de biblioteca (com incerteza) nos `v_s` dos dois → um
/// aviso por entrada de topo; calado se um `v_s` é informado, se o μ de uma origem é fixo, ou se as grandezas
/// diferem (moto deitada × asfalto); o μ só no neto (origem da origem) também conta; `v_2` e `v_s`·1 também.
#[test]
fn mesma_grandeza_regras() {
    let (a, b) = (origem("Frenagem 1", 9.0, 101), origem("Frenagem 2", 17.0, 102));
    let n = 2000;
    let r = calcular(col::ID, &colinear(parado(), de_calculo("v_s", 0, a.clone()), de_calculo("v_s", 1, b.clone())), n, 9);
    assert_eq!(marcadas(&r), pares(&[("v_s", 0), ("v_s", 1)]));
    // um deles informado
    let informada = ev("v_s", 1, Unidade::KmH, normal(57.0, 1.5), informado("Vídeo"));
    let r = calcular(col::ID, &colinear(parado(), de_calculo("v_s", 0, a.clone()), informada.clone()), n, 9);
    assert!(marcadas(&r).is_empty());
    // o μ de uma origem fixo (a mesma entrada de biblioteca, sem incerteza)
    let mut mu_fixo = mu_da_biblioteca();
    mu_fixo.0 = fixo(0.75);
    if let Procedencia::Biblioteca(bb) = &mut mu_fixo.1 {
        bb.entrada.distribuicao = fixo(0.75);
    }
    let a_fixa = copia("Frenagem 1", frenagem::ID, frenagem(9.0, 0.2, mu_fixo.clone(), None), 103);
    let r = calcular(col::ID, &colinear(parado(), de_calculo("v_s", 0, a_fixa.clone()), de_calculo("v_s", 1, b.clone())), n, 9);
    assert!(marcadas(&r).is_empty());
    // moto deitada × asfalto: as grandezas diferem
    let moto = copia("Moto deitada", trechos::ID, arrasto_moto(20.0), 104);
    let r = calcular(col::ID, &colinear(parado(), de_calculo("v_s", 0, a.clone()), de_calculo("v_s", 1, moto.clone())), n, 9);
    assert!(marcadas(&r).is_empty());
    // duas motos deitadas (a mesma grandeza `arrasto_motocicleta`, informada pela descrição do trecho): avisa
    let moto2 = copia("Moto deitada 2", trechos::ID, arrasto_moto(14.0), 105);
    let r = calcular(col::ID, &colinear(parado(), de_calculo("v_s", 0, moto2), de_calculo("v_s", 1, moto)), n, 9);
    assert_eq!(marcadas(&r), pares(&[("v_s", 0), ("v_s", 1)]));
    // neto: a origem do v_s·0 tem μ fixo, mas o v_f dela vem de uma frenagem com o μ com incerteza
    let neto = origem("Frenagem antes", 6.0, 106);
    let filho = copia("Frenagem 1", frenagem::ID, frenagem(9.0, 0.2, mu_fixo, Some(neto)), 107);
    let r = calcular(col::ID, &colinear(parado(), de_calculo("v_s", 0, filho.clone()), de_calculo("v_s", 1, b.clone())), n, 9);
    assert_eq!(marcadas(&r), pares(&[("v_s", 0), ("v_s", 1)]));
    // sem o neto com incerteza (μ fixo nos dois níveis): calado
    let r = calcular(col::ID, &colinear(parado(), de_calculo("v_s", 0, a_fixa), de_calculo("v_s", 1, b.clone())), n, 9);
    assert!(marcadas(&r).is_empty());
    // v_2 e v_s·1 do mesmo pavimento; v_s·0 informado
    let c = origem("Frenagem do 2 antes", 5.0, 108);
    let vs1 = ev("v_s", 0, Unidade::KmH, normal(40.0, 1.0), informado("Vídeo"));
    let r = calcular(col::ID, &colinear(de_calculo("v_2", 0, c), vs1, de_calculo("v_s", 1, b)), n, 9);
    assert_eq!(marcadas(&r), pares(&[("v_2", 0), ("v_s", 1)]));
    // texto do catálogo e posição: pericial, antes das ressalvas
    let a0 = r.avisos.iter().find(|a| a.codigo == codigo::MESMA_GRANDEZA_NAS_ORIGENS).unwrap();
    assert_eq!(a0.mensagem, avisos::mensagem(codigo::MESMA_GRANDEZA_NAS_ORIGENS));
}

/// Gerador próprio do teste (splitmix64), independente do motor: uniforme em [0, 1) e normal por Box–Muller.
struct Sorteio(u64);

impl Sorteio {
    fn u(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        ((z ^ (z >> 31)) >> 11) as f64 / (1u64 << 53) as f64
    }
    fn normal(&mut self, m: f64, s: f64) -> f64 {
        let (a, b) = (1.0 - self.u(), self.u());
        m + s * (-2.0 * a.ln()).sqrt() * (2.0 * std::f64::consts::PI * b).cos()
    }
}

/// Largura do intervalo de 95 % (percentis 2,5 e 97,5 por posição na amostra ordenada).
fn largura(mut v: Vec<f64>) -> f64 {
    v.sort_by(f64::total_cmp);
    let n = v.len() as f64;
    v[(0.975 * n) as usize] - v[(0.025 * n) as usize]
}

/// O sentido medido por fora (contrato-f3, (g)): Monte Carlo próprio do v₁ do colinear com o μ do mesmo pavimento
/// sorteado uma vez (o correto, se for a mesma grandeza física) e sorteado em separado em cada origem (o que o
/// encadeamento faz). Com `v_s` dos dois de frenagens (pesos m₂/m₁ e 1, mesmo sinal) o separado ESTREITA; com `v_2` e
/// `v_s`·1 (pesos −m₂/m₁ e +m₂/m₁) ALARGA. O programa diz o mesmo sentido na conclusão, de ponta a ponta, e o
/// intervalo dele (sorteio separado) confere com o separado medido aqui.
#[test]
fn sentido_medido_por_fora_e_na_conclusao() {
    const N: usize = 200_000;
    let g = 9.81;
    let frear = |d: f64, mu: f64| (2.0 * g * d * mu).sqrt();
    // (v_2 de frenagem?, distâncias de A/C e de B, v_s·0 informado em km/h quando não vem de frenagem)
    for (alarga, d_a, d_b) in [(false, 9.0, 17.0), (true, 5.0, 17.0)] {
        let mut s = Sorteio(20_261_127);
        let (mut comum, mut separado) = (Vec::with_capacity(N), Vec::with_capacity(N));
        for _ in 0..N {
            let (m1, m2) = (s.normal(1500.0, 15.0), s.normal(1200.0, 12.0));
            let (da, db) = (s.normal(d_a, 0.2), s.normal(d_b, 0.2));
            let (mu, mu_a, mu_b) = (0.7 + 0.1 * s.u(), 0.7 + 0.1 * s.u(), 0.7 + 0.1 * s.u());
            let vs1_inf = s.normal(40.0, 1.0) / 3.6;
            let v1 = |va: f64, vb: f64| if alarga { (m1 * vs1_inf + m2 * vb - m2 * va) / m1 } else { (m1 * va + m2 * vb) / m1 };
            comum.push(3.6 * v1(frear(da, mu), frear(db, mu)));
            separado.push(3.6 * v1(frear(da, mu_a), frear(db, mu_b)));
        }
        let (lc, ls) = (largura(comum), largura(separado));
        let razao = ls / lc;
        // pelo programa: origens A/C e B com o μ da mesma entrada de biblioteca, d ± 0,2 m
        let (a, b) = (origem("Origem A", d_a, 201), origem("Origem B", d_b, 202));
        let entradas = if alarga {
            colinear(de_calculo("v_2", 0, a), ev("v_s", 0, Unidade::KmH, normal(40.0, 1.0), informado("Vídeo")), de_calculo("v_s", 1, b))
        } else {
            colinear(parado(), de_calculo("v_s", 0, a), de_calculo("v_s", 1, b))
        };
        let r = calcular(col::ID, &entradas, N as u32, 20_261_127);
        let sp = calculo::saida_principal(calculo::cenario_base(&r).unwrap(), &modelo().descricao()).unwrap();
        let lp = sp.percentis.p97_5.v - sp.percentis.p2_5.v;
        println!("sentido (alarga = {alarga}): comum {lc:.4}, separado {ls:.4} km/h (razão {razao:.4}); programa {lp:.4} km/h");
        let (oracao, esperado) = if alarga {
            assert!(razao > 1.1, "{razao}");
            ("o intervalo fica mais largo que o correto.", Sentido::Largo)
        } else {
            assert!(razao < 0.95, "{razao}");
            ("o intervalo fica mais estreito que o correto (incerteza subestimada).", Sentido::Estreito)
        };
        // o programa sorteia em separado: a largura dele é a do separado medido aqui (erro de Monte Carlo < 2 %)
        assert!(perto(lp, ls, 0.02), "programa {lp} × separado {ls}");
        assert_eq!(crate::reconstrucao::conclusao::sentido_mesma_grandeza(sp, &marcadas(&r)), Some(esperado));
        assert!(r.conclusao.ends_with(&format!("{}{oracao}", crate::reconstrucao::conclusao::PREFIXO_MESMA_GRANDEZA)), "{}", r.conclusao);
    }
}

/// Nenhum modelo da F0 à F2 alcança o aviso: em qualquer contagem de itens, a forma deles tem no máximo uma entrada
/// que aceita "outro cálculo" (o aviso pede duas); e, de ponta a ponta, a frenagem e os trechos com `v_f` de uma
/// frenagem do mesmo μ de biblioteca (e o μ com incerteza no topo) levam `grandeza_repetida` (a regra da F0) e não o
/// aviso novo; a conclusão fica sem a oração do sentido.
#[test]
fn modelos_antigos_nao_recebem_o_aviso() {
    for id in [frenagem::ID, trechos::ID, evitabilidade::ID] {
        let d = modelos::atual(id).unwrap().descricao();
        for n in 1..=d.grupos.first().map_or(1, |g| g.max) {
            let itens: Vec<(&str, u32)> = d.grupos.iter().map(|g| (g.chave.as_str(), n)).collect();
            let f = Forma::nova(&d, &itens).unwrap();
            let de_calculo = f
                .entradas()
                .iter()
                .filter(|(c, _)| d.entradas.iter().any(|e| &e.chave == c && e.procedencias.contains(&TipoProcedencia::Calculo)))
                .count();
            assert!(de_calculo <= 1, "{id} com {n} itens: {de_calculo}");
        }
    }
    let origem_a = origem("Frenagem depois", 9.0, 301);
    let topo = frenagem(20.0, 0.3, mu_da_biblioteca(), Some(origem_a.clone()));
    let r = calcular(frenagem::ID, &topo, 2000, 302);
    assert!(r.avisos.iter().any(|a| a.codigo == codigo::GRANDEZA_REPETIDA));
    assert!(r.avisos.iter().all(|a| a.codigo != codigo::MESMA_GRANDEZA_NAS_ORIGENS));
    assert!(!r.conclusao.contains(crate::reconstrucao::conclusao::PREFIXO_MESMA_GRANDEZA.trim()), "{}", r.conclusao);
    let (mu_d, mu_p) = mu_da_biblioteca();
    let t = vec![
        de_calculo("v_f", 0, origem_a),
        ev("g", 0, Unidade::MS2, fixo(9.81), Procedencia::Padrao),
        ev("d", 0, Unidade::M, normal(12.0, 0.3), informado("Trena")),
        ev("mu", 0, Unidade::Adim, mu_d.clone(), mu_p.clone()),
        ev("eta", 0, Unidade::Pct, fixo(100.0), Procedencia::Padrao),
        ev("theta", 0, Unidade::RampaPct, fixo(0.0), Procedencia::Padrao),
        ev("d", 1, Unidade::M, normal(8.0, 0.3), informado("Trena")),
        ev("mu", 1, Unidade::Adim, mu_d, mu_p),
        ev("eta", 1, Unidade::Pct, fixo(100.0), Procedencia::Padrao),
        ev("theta", 1, Unidade::RampaPct, fixo(0.0), Procedencia::Padrao),
    ];
    let r = calcular(trechos::ID, &t, 2000, 303);
    assert!(r.avisos.iter().all(|a| a.codigo != codigo::MESMA_GRANDEZA_NAS_ORIGENS));
}

// ---------------------------------------------------------------------------
// Revisão M4

/// A grandeza é a da descrição (o programa não distingue biblioteca de valor digitado): o μ digitado à mão, com
/// incerteza, nas duas origens avisa; neto de OUTRO modelo (frenagem com `v_f` de uma moto deitada) conta pela
/// descrição do modelo dele; origem com duas grandezas (trecho de frenagem no asfalto e trecho de moto deitada) avisa
/// com a outra origem que tem só uma delas.
#[test]
fn revisao_grandeza_pela_descricao_e_neto_de_outro_modelo() {
    let n = 2000;
    let mu = (normal(0.75, 0.03), informado("Tabela"));
    let a = copia("F1", frenagem::ID, frenagem(9.0, 0.2, mu.clone(), None), 501);
    let b = copia("F2", frenagem::ID, frenagem(17.0, 0.2, mu, None), 502);
    let r = calcular(col::ID, &colinear(parado(), de_calculo("v_s", 0, a), de_calculo("v_s", 1, b)), n, 9);
    assert_eq!(marcadas(&r), pares(&[("v_s", 0), ("v_s", 1)]));
    // neto de outro modelo: a frenagem do topo tem μ fixo; a grandeza (`arrasto_motocicleta`) só está no neto
    let mut mu_fixo = mu_da_biblioteca();
    mu_fixo.0 = fixo(0.75);
    if let Procedencia::Biblioteca(bb) = &mut mu_fixo.1 {
        bb.entrada.distribuicao = fixo(0.75);
    }
    let filho = copia("Frenagem depois da moto", frenagem::ID, frenagem(9.0, 0.2, mu_fixo, Some(copia("Moto", trechos::ID, arrasto_moto(12.0), 503))), 504);
    let moto = copia("Moto 2", trechos::ID, arrasto_moto(20.0), 505);
    let r = calcular(col::ID, &colinear(parado(), de_calculo("v_s", 0, filho), de_calculo("v_s", 1, moto)), n, 9);
    assert_eq!(marcadas(&r), pares(&[("v_s", 0), ("v_s", 1)]));
    // duas grandezas numa origem (frenagem no asfalto + moto deitada) × só o asfalto na outra
    let (mu_d, mu_p) = mu_da_biblioteca();
    let misto = vec![
        ev("v_f", 0, Unidade::KmH, fixo(0.0), Procedencia::Padrao),
        ev("g", 0, Unidade::MS2, fixo(9.81), Procedencia::Padrao),
        ev("d", 0, Unidade::M, normal(6.0, 0.2), informado("Trena")),
        ev("mu", 0, Unidade::Adim, mu_d, mu_p),
        ev("eta", 0, Unidade::Pct, fixo(100.0), Procedencia::Padrao),
        ev("theta", 0, Unidade::RampaPct, fixo(0.0), Procedencia::Padrao),
        ev("d", 1, Unidade::M, normal(15.0, 0.3), informado("Trena")),
        ev("fa", 1, Unidade::Adim, Distribuicao::Uniforme { min: 0.5, max: 0.7 }, informado("Ensaio")),
        ev("theta", 1, Unidade::RampaPct, fixo(0.0), Procedencia::Padrao),
    ];
    let misto = copia("Frenagem e moto", trechos::ID, misto, 506);
    let r = calcular(col::ID, &colinear(parado(), de_calculo("v_s", 0, origem("Asfalto", 9.0, 507)), de_calculo("v_s", 1, misto)), n, 9);
    assert_eq!(marcadas(&r), pares(&[("v_s", 0), ("v_s", 1)]));
}

/// O sentido pelos sinais dos coeficientes do topo supõe que a saída de cada origem CRESCE com a grandeza comum
/// (vale para frenagem e trechos). Uma origem que decresce (aqui o `v_1` de outro colinear cujo `v_2` vem de uma
/// frenagem) inverte o sentido: o topo tem coeficientes +1 (`v_s`·0) e −m₂/m₁ (`v_2`), a regra diz "mais largo", e o
/// Monte Carlo com o μ comum mostra o separado MAIS ESTREITO (razão ≈ 0,88; revisão M4). Fecho F3 (pendência 1): com
/// uma origem que passa por modelo que não seja frenagem ou trechos, o sentido é indeterminado.
#[test]
fn revisao_sentido_com_origem_que_decresce() {
    const N: usize = 200_000;
    let frear = |d: f64, mu: f64| (2.0 * 9.81 * d * mu).sqrt();
    let mut s = Sorteio(20_261_128);
    let (mut comum, mut separado) = (Vec::with_capacity(N), Vec::with_capacity(N));
    for _ in 0..N {
        let (m1, m2, ma, mb) = (s.normal(1500.0, 15.0), s.normal(1200.0, 12.0), s.normal(1000.0, 10.0), s.normal(1000.0, 10.0));
        let (da, db) = (s.normal(20.0, 0.2), s.normal(8.0, 0.2));
        let (vs1c, vs2c, vs2t) = (s.normal(50.0, 1.0) / 3.6, s.normal(40.0, 1.0) / 3.6, s.normal(60.0, 1.0) / 3.6);
        let (mu, mu_a, mu_b) = (0.7 + 0.1 * s.u(), 0.7 + 0.1 * s.u(), 0.7 + 0.1 * s.u());
        let v1 = |mua: f64, mub: f64| {
            let v2 = (ma * vs1c + mb * vs2c - mb * frear(db, mub)) / ma;
            3.6 * (m1 * frear(da, mua) + m2 * vs2t - m2 * v2) / m1
        };
        comum.push(v1(mu, mu));
        separado.push(v1(mu_a, mu_b));
    }
    let razao = largura(separado) / largura(comum);
    assert!(razao < 0.95, "{razao}");
    let cl = vec![
        de_calculo("v_2", 0, origem("Frenagem B", 8.0, 401)),
        ev("m", 0, Unidade::Kg, normal(1000.0, 10.0), informado("Documento do veículo")),
        ev("v_s", 0, Unidade::KmH, normal(50.0, 1.0), informado("Vídeo")),
        ev("m", 1, Unidade::Kg, normal(1000.0, 10.0), informado("Documento do veículo")),
        ev("v_s", 1, Unidade::KmH, normal(40.0, 1.0), informado("Vídeo")),
    ];
    let mut c = copia("Colinear anterior", col::ID, cl, 402);
    c.saida = "v_1".into();
    let topo = colinear(de_calculo("v_2", 0, c), de_calculo("v_s", 0, origem("Frenagem A", 20.0, 403)), ev("v_s", 1, Unidade::KmH, normal(60.0, 1.0), informado("Vídeo")));
    let r = calcular(col::ID, &topo, 20_000, 20_261_127);
    assert_eq!(marcadas(&r), pares(&[("v_2", 0), ("v_s", 0)]));
    // antes do fecho: "…, o intervalo fica mais largo que o correto." — o sentido medido é o oposto
    let indeterminado = format!("{}o intervalo pode ficar mais estreito ou mais largo que o correto.", crate::reconstrucao::conclusao::PREFIXO_MESMA_GRANDEZA);
    assert!(r.conclusao.ends_with(&indeterminado), "{}", r.conclusao);
}

/// Fecho F3 (pendência 1), o mesmo caso no modelo em ângulo: `v_s`·0 vem da velocidade no impacto de uma colisão
/// alinhada anterior (cuja saída do veículo 1 vem de uma frenagem com o μ da biblioteca) e `v_s`·1 de uma frenagem com
/// o mesmo μ. As duas entradas levam o aviso; a origem que passa por um momentum deixa o sentido indeterminado nas duas
/// velocidades (os sinais do topo, iguais, diriam "mais estreitos"). Sem o momentum no meio (as duas de frenagem), o
/// sentido pelos sinais continua.
#[test]
fn fecho_sentido_indeterminado_no_modelo_em_angulo() {
    use crate::reconstrucao::conclusao::PREFIXO_MESMA_GRANDEZA;
    use crate::reconstrucao::modelos::momentum_plano as pl;
    let cl = vec![
        parado(),
        ev("m", 0, Unidade::Kg, normal(1500.0, 15.0), informado("Documento do veículo")),
        de_calculo("v_s", 0, origem("Frenagem do 1 depois da primeira colisão", 20.0, 601)),
        ev("m", 1, Unidade::Kg, normal(1000.0, 10.0), informado("Documento do veículo")),
        ev("v_s", 1, Unidade::KmH, normal(70.0, 1.0), informado("Vídeo")),
    ];
    let mut anterior = copia("Colisão alinhada anterior", col::ID, cl, 602);
    anterior.saida = "v_1".into();
    let plano = |vs0: EntradaVinculada| {
        vec![
            ev("theta_2", 0, Unidade::Grau, normal(90.0, 1.0), informado("Croqui")),
            ev("m", 0, Unidade::Kg, Distribuicao::Uniforme { min: 1650.0, max: 1750.0 }, informado("Documento do veículo")),
            ev("phi", 0, Unidade::Grau, normal(31.9, 1.0), informado("Croqui")),
            vs0,
            ev("m", 1, Unidade::Kg, Distribuicao::Uniforme { min: 1550.0, max: 1650.0 }, informado("Documento do veículo")),
            ev("phi", 1, Unidade::Grau, normal(27.3, 1.0), informado("Croqui")),
            de_calculo("v_s", 1, origem("Frenagem do 2", 17.0, 603)),
        ]
    };
    let r = calcular(pl::ID, &plano(de_calculo("v_s", 0, anterior)), 20_000, 20_261_127);
    assert_eq!(marcadas(&r), pares(&[("v_s", 0), ("v_s", 1)]));
    let base = calculo::cenario_base(&r).unwrap();
    // os sinais do topo são iguais nas duas velocidades (G1: as duas saídas pesam no mesmo sentido)
    for k in [pl::Y_V1, pl::Y_V2] {
        assert_eq!(crate::reconstrucao::conclusao::sentido_mesma_grandeza(&base.saidas[k], &marcadas(&r)), Some(Sentido::Estreito));
    }
    let oracao = format!("{PREFIXO_MESMA_GRANDEZA}os dois intervalos podem ficar mais estreitos ou mais largos que o correto.");
    assert!(r.conclusao.contains(&oracao), "{}", r.conclusao);
    // as duas de frenagem: o sentido pelos sinais
    let r = calcular(pl::ID, &plano(de_calculo("v_s", 0, origem("Frenagem do 1", 20.0, 604))), 20_000, 20_261_127);
    assert_eq!(marcadas(&r), pares(&[("v_s", 0), ("v_s", 1)]));
    let oracao = format!("{PREFIXO_MESMA_GRANDEZA}os dois intervalos ficam mais estreitos que o correto (incerteza subestimada).");
    assert!(r.conclusao.contains(&oracao), "{}", r.conclusao);
}

// ---------------------------------------------------------------------------
// Verificação final da F3

/// O momentum em ângulo da fixture (G1 com incerteza), com `v_s`·0 e `v_s`·1 dados.
fn plano_com(vs0: EntradaVinculada, vs1: EntradaVinculada) -> Vec<EntradaVinculada> {
    vec![
        ev("theta_2", 0, Unidade::Grau, normal(90.0, 1.0), informado("Croqui")),
        ev("m", 0, Unidade::Kg, Distribuicao::Uniforme { min: 1650.0, max: 1750.0 }, informado("Documento do veículo")),
        ev("phi", 0, Unidade::Grau, normal(31.9, 1.0), informado("Croqui")),
        vs0,
        ev("m", 1, Unidade::Kg, Distribuicao::Uniforme { min: 1550.0, max: 1650.0 }, informado("Documento do veículo")),
        ev("phi", 1, Unidade::Grau, normal(27.3, 1.0), informado("Croqui")),
        vs1,
    ]
}

/// Verificação final (decisão 4): a recursão da pendência 1. O momentum é NETO (a origem de `v_s`·0 é uma frenagem
/// cujo `v_f` vem de uma colisão alinhada anterior): o sentido também é indeterminado. Sem o neto (o `v_f` no
/// padrão), as duas origens são frenagens e o sentido sai pelos sinais.
#[test]
fn vf_sentido_indeterminado_com_momentum_no_neto() {
    use crate::reconstrucao::conclusao::PREFIXO_MESMA_GRANDEZA;
    use crate::reconstrucao::modelos::momentum_plano as pl;
    let cl = vec![
        parado(),
        ev("m", 0, Unidade::Kg, normal(1500.0, 15.0), informado("Documento do veículo")),
        ev("v_s", 0, Unidade::KmH, normal(40.0, 1.0), informado("Vídeo")),
        ev("m", 1, Unidade::Kg, normal(1000.0, 10.0), informado("Documento do veículo")),
        ev("v_s", 1, Unidade::KmH, normal(60.0, 1.0), informado("Vídeo")),
    ];
    let mut neto = copia("Colisão alinhada anterior", col::ID, cl, 701);
    neto.saida = "v_1".into();
    let filho = copia("Frenagem do 1 depois da colisão anterior", frenagem::ID, frenagem(20.0, 0.2, mu_da_biblioteca(), Some(neto)), 702);
    let r = calcular(pl::ID, &plano_com(de_calculo("v_s", 0, filho), de_calculo("v_s", 1, origem("Frenagem do 2", 17.0, 703))), 20_000, 20_261_127);
    assert_eq!(marcadas(&r), pares(&[("v_s", 0), ("v_s", 1)]));
    let oracao = format!("{PREFIXO_MESMA_GRANDEZA}os dois intervalos podem ficar mais estreitos ou mais largos que o correto.");
    assert!(r.conclusao.contains(&oracao), "{}", r.conclusao);
    let filho = copia("Frenagem do 1", frenagem::ID, frenagem(20.0, 0.2, mu_da_biblioteca(), None), 704);
    let r = calcular(pl::ID, &plano_com(de_calculo("v_s", 0, filho), de_calculo("v_s", 1, origem("Frenagem do 2", 17.0, 703))), 20_000, 20_261_127);
    let oracao = format!("{PREFIXO_MESMA_GRANDEZA}os dois intervalos ficam mais estreitos que o correto (incerteza subestimada).");
    assert!(r.conclusao.contains(&oracao), "{}", r.conclusao);
}

/// Verificação final (defeito VF3-1): as duas velocidades no impacto de um momentum como origem dizem de qual veículo
/// são: no seletor "Outro cálculo" (`ponte::saidas_de`, o rótulo de `modelo::rotulo_da_saida`) e na memória do
/// cálculo que as usa ("v₂ do cálculo de origem"). Saída fora de grupo, como na F0 ("v do cálculo de origem").
#[test]
fn vf_velocidade_de_um_momentum_como_origem_diz_o_veiculo() {
    use crate::reconstrucao::modelos::momentum_plano as pl;
    use crate::reconstrucao::ponte;
    let vs = |item: u32, km_h: f64| ev("v_s", item, Unidade::KmH, normal(km_h, 2.0), informado("Arrasto"));
    let anterior = plano_com(vs(0, 64.0), vs(1, 64.9));
    let r = calcular(pl::ID, &anterior, 2000, 801);
    // o documento da fixture do momentum, com estas entradas e este resultado
    let mut doc: CalculoDoc = serde_json::from_value(ler("f3-momentum-forma.json")).unwrap();
    (doc.entradas, doc.resultado, doc.estado) = (anterior.clone(), Some(r), EstadoCalculo::Calculado);
    let rotulos: Vec<(String, u32, String)> = ponte::saidas_de(&doc).into_iter().map(|s| (s.saida, s.item, s.rotulo)).collect();
    let de = |chave: &str, item: u32| rotulos.iter().find(|(c, i, _)| c == chave && *i == item).map(|(_, _, r)| r.as_str());
    assert_eq!(de("v", 0), Some("Velocidade no impacto · Veículo 1"));
    assert_eq!(de("v", 1), Some("Velocidade no impacto · Veículo 2"));
    assert_eq!(de("ec", 0), Some("Energia cinética depois / antes"));
    // na memória de quem lê: a origem de v_s·1 é a velocidade do veículo 2 da primeira colisão
    let mut c = copia("Primeira colisão", pl::ID, anterior, 801);
    (c.saida, c.item) = ("v".into(), 1);
    let r = calcular(pl::ID, &plano_com(vs(0, 64.0), de_calculo("v_s", 1, c)), 2000, 802);
    let lida: Vec<&PassoMemoria> = calculo::cenario_base(&r).unwrap().memoria.iter().filter(|p| p.expressao.contains("saída do cálculo de origem")).collect();
    assert_eq!(lida.len(), 1, "{lida:?}");
    assert_eq!(lida[0].substituido, "v_s₂ = v₂ do cálculo de origem");
    // fora de grupo, como antes (a frenagem da F0)
    let r = calcular(frenagem::ID, &frenagem(20.0, 0.2, mu_da_biblioteca(), Some(origem("Frenagem anterior", 9.0, 803))), 2000, 804);
    let lida: Vec<&PassoMemoria> = calculo::cenario_base(&r).unwrap().memoria.iter().filter(|p| p.expressao.contains("saída do cálculo de origem")).collect();
    assert_eq!(lida[0].substituido, "v_f = v do cálculo de origem");
}
