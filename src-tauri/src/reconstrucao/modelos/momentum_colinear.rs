//! Momentum alinhado, com a velocidade do veículo 2 conhecida (contrato-f3, (d)): m₁·v₁ + m₂·v₂ = m₁·v_s₁ + m₂·v_s₂,
//! velocidades com sinal sobre a reta, positivas no sentido de marcha do veículo 1. Padrão: veículo 2 parado.
//! OpenStax, University Physics v. 1, exemplo 9.13; McNally e Bartlett 2002, eq. 1. Dono: abertura (a descrição e
//! as constantes); M4 (`avaliar`, `memoria`, `avisos`).

use crate::models::reconstrucao::{
    Aviso, DescricaoEntrada, DescricaoModelo, Distribuicao, Dominio, Grandeza, IncertezaEsperada, PapelSaida, PassoMemoria, TipoConclusao,
    TipoProcedencia, Unidade, ValorPadrao,
};

use crate::reconstrucao::avisos::{self, codigo, falha};
use crate::reconstrucao::modelo::{rotulo_da_saida, ContextoAvisos, Falha, Forma, Modelo};
use crate::reconstrucao::modelos::momentum_plano::{grupo_veiculos, massa, mcnally_bartlett, openstax, saida, velocidade_de_saida, GRUPO};
use crate::reconstrucao::{formato, grandeza};

pub const ID: &str = "momentum_colinear";
pub const PERGUNTA: &str = "velocidade";
/// Premissa da velocidade do veículo 2 no padrão (entra na frase de conclusão).
pub const PREMISSA_PARADO: &str = "admitido o veículo 2 parado no impacto";

pub const X_V2: usize = 0;
pub const X_M1: usize = 1;
pub const X_VS1: usize = 2;
pub const X_M2: usize = 3;
pub const X_VS2: usize = 4;
pub const Y_V1: usize = 0;
pub const Y_EC: usize = 1;
pub const Y_DV1: usize = 2;
pub const Y_DV2: usize = 3;

pub struct MomentumColinearV1;

impl Modelo for MomentumColinearV1 {
    fn descricao(&self) -> DescricaoModelo {
        DescricaoModelo {
            id: ID.into(),
            versao: 1,
            pergunta: PERGUNTA.into(),
            titulo: "Momentum · colisão alinhada".into(),
            formula: "v₁ = (m₁·v_s₁ + m₂·v_s₂ − m₂·v₂) / m₁".into(),
            formula_typst: r#"v_1 = (m_1 v_(s,1) + m_2 v_(s,2) - m_2 v_2) / m_1"#.into(),
            entradas: vec![
                DescricaoEntrada {
                    chave: "v_2".into(),
                    simbolo: "v_2".into(),
                    rotulo: "Velocidade do veículo 2 no impacto".into(),
                    grandeza: Grandeza::Velocidade,
                    unidades: vec![Unidade::KmH, Unidade::MS],
                    dominio: Dominio { min: -100.0, max: 100.0, min_aberto: false, max_aberto: false },
                    padrao: Some(ValorPadrao { unidade: Unidade::KmH, distribuicao: Distribuicao::Fixo { valor: 0.0 } }),
                    biblioteca: vec![],
                    procedencias: vec![TipoProcedencia::Padrao, TipoProcedencia::Video, TipoProcedencia::Calculo, TipoProcedencia::Informado],
                    incerteza_esperada: IncertezaEsperada::ForaDoPadrao,
                    premissa: Some(PREMISSA_PARADO.into()),
                    grupo: None,
                },
                massa(),
                velocidade_de_saida(),
            ],
            grupos: vec![grupo_veiculos()],
            saidas: vec![
                saida("v_1", "v_1", "Velocidade do veículo 1 no impacto", Grandeza::Velocidade, Unidade::KmH, PapelSaida::Principal, "a velocidade do veículo 1 no impacto", None),
                saida("ec", "r_K", "Energia cinética depois / antes", Grandeza::Fracao, Unidade::Pct, PapelSaida::Intermediaria, "a razão entre a energia cinética depois e antes do impacto", None),
                saida("dv", "Δv", "Variação de velocidade (ΔV)", Grandeza::Velocidade, Unidade::KmH, PapelSaida::Intermediaria, "a variação de velocidade do veículo no impacto", Some(GRUPO)),
            ],
            referencias: vec![
                openstax("Seção 9.4, exemplo 9.13 (veículo parado atingido; velocidade de saída pelo arrasto)", "9-4-types-of-collisions"),
                mcnally_bartlett("Eq. 1, p. 2"),
            ],
            conclusao: TipoConclusao::ValorComIntervalo,
        }
    }

    /// Contrato-f3, (d): `y[Y_V1]`, `y[Y_EC]`, `y[Y_DV*]` pela ordem de operações escrita lá.
    fn avaliar(&self, forma: &Forma, x: &[f64], y: &mut [f64]) -> Result<(), Falha> {
        let c = conta(forma, x)?;
        y[Y_V1] = c.v1;
        y[Y_EC] = c.ec;
        y[Y_DV1] = c.dv1;
        y[Y_DV2] = c.dv2;
        Ok(())
    }

    /// Os cinco passos de (d): v₁ em m/s e em km/h, ΔV₁, ΔV₂ e r_K. Cada resultado sai com as casas pedidas
    /// (seis significativos nos intermediários, `casas[j]` no último passo de cada saída), sem passar das que a
    /// conta refeita com os operandos impressos sustenta (fecha na calculadora a ±1 na última casa).
    fn memoria(&self, forma: &Forma, x: &[f64], casas: &[i32]) -> Result<Vec<PassoMemoria>, Falha> {
        let c = conta(forma, x)?;
        if ![c.v1, c.ec, c.dv1, c.dv2].iter().all(|z| z.is_finite()) {
            return Err(Falha(falha::NAO_FINITO));
        }
        let d = self.descricao();
        let ler = |i: usize| x[forma.comum(i)];
        let m = formato::memoria;
        let (m1, vs1, m2, vs2, v2) = (m(ler(X_M1)), m(ler(X_VS1)), m(ler(X_M2)), m(ler(X_VS2)), m(ler(X_V2)));
        let (n_m1, n_vs1, n_m2, n_vs2, n_v2) = (le(&m1), le(&vs1), le(&m2), le(&vs2), le(&v2));
        let (f_vs1, f_vs2, f_v2) = (fator(&vs1), fator(&vs2), fator(&v2));
        let (t_m1, t_vs1, t_m2, t_vs2, t_v2) = (typst(&m1), typst(&f_vs1), typst(&m2), typst(&f_vs2), typst(&f_v2));

        // 1. v₁ em m/s (intermediário: seis significativos, até onde a conta refeita sustenta)
        let refeito = (n_m1 * n_vs1 + n_m2 * n_vs2 - n_m2 * n_v2) / n_m1;
        let v1 = sem_zeros(ate(c.v1, refeito, formato::casas_significativas(c.v1, 6)));
        let n_v1 = le(&v1);
        let f_v1 = fator(&v1);
        let v1_ms = formato::com_unidade(&v1, Unidade::MS);
        // 2. km/h, com as casas da saída
        let kmh = |v: f64| grandeza::de_si(Unidade::KmH, v);
        let v1_kmh = formato::com_unidade(&ate(kmh(c.v1), 3.6 * n_v1, casas[Y_V1]), Unidade::KmH);
        // 3. e 4. ΔV em km/h; 5. r_K em %
        let dv1 = formato::com_unidade(&ate(kmh(c.dv1), 3.6 * (n_vs1 - n_v1).abs(), casas[Y_DV1]), Unidade::KmH);
        let dv2 = formato::com_unidade(&ate(kmh(c.dv2), 3.6 * (n_vs2 - n_v2).abs(), casas[Y_DV2]), Unidade::KmH);
        let rk = (n_m1 * n_vs1 * n_vs1 + n_m2 * n_vs2 * n_vs2) / (n_m1 * n_v1 * n_v1 + n_m2 * n_v2 * n_v2);
        let pct = |f: f64| grandeza::de_si(Unidade::Pct, f);
        let ec = formato::com_unidade(&ate(pct(c.ec), pct(rk), casas[Y_EC]), Unidade::Pct);

        let passo = |simbolo: &str, descricao: String, expressao: &str, substituido: String, resultado: &str, typst: String| PassoMemoria {
            simbolo: simbolo.to_string(),
            descricao,
            expressao: expressao.to_string(),
            substituido,
            resultado: resultado.to_string(),
            typst,
        };
        let rotulo_v1 = rotulo_da_saida(&d, "v_1", 0);
        let expr_v1 = "v₁ = (m₁·v_s₁ + m₂·v_s₂ − m₂·v₂) / m₁";
        let typst_v1 = "v_1 = (m_1 v_(s,1) + m_2 v_(s,2) - m_2 v_2) / m_1";
        // CONTRATO: o contrato não fixa o texto do ΔV do colinear; o fator 3,6 fica escrito (as velocidades são as
        // impressas em m/s e o resultado sai em km/h), para a conta fechar na calculadora; "[km/h]" como no M3.
        Ok(vec![
            passo(
                "v₁",
                rotulo_v1.clone(),
                expr_v1,
                format!("v₁ = ({m1} × {f_vs1} + {m2} × {f_vs2} − {m2} × {f_v2}) / {m1}"),
                &v1_ms,
                format!(r#"{typst_v1} = ({t_m1} times {t_vs1} + {t_m2} times {t_vs2} - {t_m2} times {t_v2}) / {t_m1} = "{v1_ms}""#),
            ),
            passo("v₁", rotulo_v1, "v₁ [km/h] = 3,6·v₁ [m/s]", format!("v₁ = 3,6 × {f_v1}"), &v1_kmh, format!(r#"v_1 = "3,6" times {} = "{v1_kmh}""#, typst(&f_v1))),
            passo(
                "ΔV₁",
                rotulo_da_saida(&d, "dv", 0),
                "ΔV₁ [km/h] = 3,6·|v_s₁ − v₁|",
                format!("ΔV₁ = 3,6 × |{vs1} − {f_v1}|"),
                &dv1,
                format!(r#"Delta V_1 = "3,6" abs(v_(s,1) - v_1) = "3,6" times abs({t_vs1} - {}) = "{dv1}""#, typst(&f_v1)),
            ),
            passo(
                "ΔV₂",
                rotulo_da_saida(&d, "dv", 1),
                "ΔV₂ [km/h] = 3,6·|v_s₂ − v₂|",
                format!("ΔV₂ = 3,6 × |{vs2} − {f_v2}|"),
                &dv2,
                format!(r#"Delta V_2 = "3,6" abs(v_(s,2) - v_2) = "3,6" times abs({t_vs2} - {t_v2}) = "{dv2}""#),
            ),
            passo(
                "r_K",
                rotulo_da_saida(&d, "ec", 0),
                "r_K = (m₁·v_s₁² + m₂·v_s₂²)/(m₁·v₁² + m₂·v₂²)",
                format!("r_K = ({m1} × {f_vs1}² + {m2} × {f_vs2}²)/({m1} × {f_v1}² + {m2} × {f_v2}²)"),
                &ec,
                format!(
                    r#"r_K = (m_1 v_(s,1)^2 + m_2 v_(s,2)^2) / (m_1 v_1^2 + m_2 v_2^2) = ({t_m1} times {t_vs1}^2 + {t_m2} times {t_vs2}^2) / ({t_m1} times {}^2 + {t_m2} times {t_v2}^2) = "{ec}""#,
                    typst(&f_v1)
                ),
            ),
        ])
    }

    /// Contrato-f3, (d): `energia_cresce` e (fecho) `saida_do_veiculo_um_maior` pelo caso central; as três ressalvas sempre.
    fn avisos(&self, forma: &Forma, ctx: &ContextoAvisos) -> Vec<Aviso> {
        let mut lista = Vec::with_capacity(4);
        // centro fora do domínio: o cálculo é recusado na memória; nada a avisar aqui
        if conta(forma, ctx.centrais).is_ok_and(|c| c.ec > 1.0) {
            lista.push(avisos::aviso(codigo::ENERGIA_CRESCE));
        }
        // fecho F3 (pendência 2): o 1, que alcança, não passa através do 2; iguais (plástica) não avisa
        if ctx.centrais[forma.comum(X_VS1)] > ctx.centrais[forma.comum(X_VS2)] {
            lista.push(avisos::aviso(codigo::SAIDA_DO_VEICULO_UM_MAIOR));
        }
        for r in [codigo::MOMENTUM_SEM_FORCAS_EXTERNAS, codigo::VELOCIDADE_NO_IMPACTO, codigo::SAIDA_NO_SENTIDO_DO_VEICULO_UM] {
            lista.push(avisos::aviso(r));
        }
        lista
    }
}

/// O resultado de `conta`, em SI.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Conta {
    pub v1: f64,
    pub ec: f64,
    pub dv1: f64,
    pub dv2: f64,
}

/// A conta de (d), na ordem escrita (da esquerda para a direita). Primeiro `velocidade_negativa`, depois
/// `sem_aproximacao` (C3).
pub fn conta(forma: &Forma, x: &[f64]) -> Result<Conta, Falha> {
    let ler = |i: usize| x[forma.comum(i)];
    let (v2, m1, vs1, m2, vs2) = (ler(X_V2), ler(X_M1), ler(X_VS1), ler(X_M2), ler(X_VS2));
    let v1 = (m1 * vs1 + m2 * vs2 - m2 * v2) / m1;
    if v1 < 0.0 {
        return Err(Falha(falha::VELOCIDADE_NEGATIVA));
    }
    if v1 <= v2 {
        return Err(Falha(falha::SEM_APROXIMACAO));
    }
    let dv1 = (vs1 - v1).abs();
    let dv2 = (vs2 - v2).abs();
    let antes = m1 * v1 * v1 + m2 * v2 * v2;
    if antes == 0.0 {
        return Err(Falha(falha::NAO_FINITO));
    }
    let ec = (m1 * vs1 * vs1 + m2 * vs2 * vs2) / antes;
    if !(v1.is_finite() && ec.is_finite()) {
        return Err(Falha(falha::NAO_FINITO));
    }
    Ok(Conta { v1, ec, dv1, dv2 })
}

/// Teto de casas abaixo do qual se procura a que fecha (nenhum número da memória pede menos que a centena).
const CASAS_MIN: i32 = -2;

/// O valor `exato` com `casas` decimais, ou menos: as que a conta `refeita` com os operandos impressos sustenta.
/// Com |refeita − exato| < 10^−k, os dois arredondados a k casas diferem em no máximo uma unidade da última
/// (cada arredondamento erra meia unidade).
fn ate(exato: f64, refeita: f64, casas: i32) -> String {
    let erro = (refeita - exato).abs();
    let mut k = casas;
    while k > CASAS_MIN && !(erro < unidade_da_casa(k)) {
        k -= 1;
    }
    formato::arredondar(exato, k)
}

/// 10^−k sem potência de ponto flutuante (o mesmo bit em toda plataforma): 10^k exato e, para k > 0, uma divisão.
fn unidade_da_casa(k: i32) -> f64 {
    let mut p = 1.0_f64;
    for _ in 0..k.unsigned_abs() {
        p *= 10.0;
    }
    if k > 0 {
        1.0 / p
    } else {
        p
    }
}

/// Sem zeros à direita depois da vírgula, como em `formato::memoria` (número intermediário).
fn sem_zeros(s: String) -> String {
    if s.contains(',') {
        s.trim_end_matches('0').trim_end_matches(',').to_string()
    } else {
        s
    }
}

/// O número impresso de volta a f64 ("−2,5" → −2.5).
fn le(texto: &str) -> f64 {
    texto.replace(formato::MENOS, "-").replace(',', ".").parse().unwrap_or(f64::NAN)
}

/// Número que entra como fator ou como base de potência: o negativo vai entre parênteses (D-R).
fn fator(texto: &str) -> String {
    if texto.starts_with(formato::MENOS) {
        format!("({texto})")
    } else {
        texto.to_string()
    }
}

/// O número em matemática Typst: entre aspas, por dentro do parêntese.
fn typst(texto: &str) -> String {
    match texto.strip_prefix('(').and_then(|t| t.strip_suffix(')')) {
        Some(dentro) => format!(r#"("{dentro}")"#),
        None => format!(r#""{texto}""#),
    }
}
