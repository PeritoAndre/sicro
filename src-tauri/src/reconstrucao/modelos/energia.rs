//! Energia de deformação (CRASH3; contrato-f5, (c) e (d)). Perfil de esmagamento em estações igualmente espaçadas na
//! largura do dano, unidas por retas: `E = f·Σₖ Δw·[A·(Cₖ + Cₖ₊₁)/2 + B·(Cₖ² + Cₖ·Cₖ₊₁ + Cₖ₊₁²)/6 + A²/(2B)]`, com
//! `Δw = L/(n − 1)` e `f = 1 + tan²α`; `EBS = √(2E/m)`. Dois modelos: `energia_deformacao` (A e B dados, da biblioteca
//! ou informados, só fixos) e `energia_deformacao_ensaio` (A e B de um ensaio contra barreira fixa, com b₀ sorteado:
//! `b₁ = (v_t − b₀)/C_t`, `A = m_t·b₀·b₁/L_t`, `B = m_t·b₁²/L_t`, na mesma avaliação). Descrições prontas (abertura);
//! `avaliar`, `memoria` e `avisos`: pacote M7.

use std::f64::consts::PI;

use crate::models::reconstrucao::{
    Acesso, Aviso, DescricaoEntrada, DescricaoGrupo, DescricaoModelo, DescricaoSaida, Distribuicao, Dominio, FonteBibliografica, Grandeza,
    IncertezaEsperada, NaturezaSaida, PapelSaida, PassoMemoria, TipoConclusao, TipoProcedencia, Unidade, ValorPadrao,
};

use crate::reconstrucao::avisos::codigo;
use crate::reconstrucao::modelo::{ContextoAvisos, Falha, Forma, Modelo};

use super::guinada::entrada;

pub const ID: &str = "energia_deformacao";
pub const ID_ENSAIO: &str = "energia_deformacao_ensaio";
/// Grupo das estações do perfil (não é o `estacao` da guinada: a tela não põe "início da marca").
pub const GRUPO: &str = "estacao_dano";
pub const ESTACOES_MIN: u32 = 2;
pub const ESTACOES_MAX: u32 = 6;
/// Grandezas da biblioteca que abastecem A e B (as entradas de mesmo `conjunto` formam o par).
pub const BIB_RIGIDEZ_A: &str = "rigidez_a";
pub const BIB_RIGIDEZ_B: &str = "rigidez_b";
/// A saída encadeável (a energia, que o ΔV lê); a EBS não abastece outro cálculo (`ponte::encadeavel`).
pub const SAIDA_E: &str = "e";
/// Ângulo da força com a normal aceito: ±45° (NHTSA 1986, p. 2.38; o fator 1 + tan²α chega a 2).
pub const ALFA_MAX_RAD: f64 = PI / 4.0;
/// Oração da conclusão com `alfa` no padrão (0°).
pub const PREMISSA_NORMAL: &str = "admitida a força principal perpendicular à superfície danificada";

/// `energia_deformacao`: entradas fora de grupo na ordem canônica; depois `c` de cada estação.
pub const X_L: usize = 0;
pub const X_A: usize = 1;
pub const X_B: usize = 2;
pub const X_ALFA: usize = 3;
pub const X_M: usize = 4;
pub const X_ESTACOES: usize = 5;
/// `energia_deformacao_ensaio`: `l`, `alfa`, `m`, depois os dados do ensaio; depois `c` de cada estação.
pub const XE_L: usize = 0;
pub const XE_ALFA: usize = 1;
pub const XE_M: usize = 2;
pub const XE_VT: usize = 3;
pub const XE_MT: usize = 4;
pub const XE_CT: usize = 5;
pub const XE_LT: usize = 6;
pub const XE_B0: usize = 7;
pub const XE_ESTACOES: usize = 8;
/// Saídas: a EBS (principal) e a energia; no modelo do ensaio, também A e B.
pub const Y_EBS: usize = 0;
pub const Y_E: usize = 1;
pub const Y_A: usize = 2;
pub const Y_B: usize = 3;

/// Dia em que a abertura da F5 leu as referências na fonte (`pesquisa/fontes/`).
const ACESSO: &str = "2026-11-27";

/// Um dos dois modelos de energia (a frase, o destaque e o encadeamento os tratam juntos).
pub fn da_energia(modelo_id: &str) -> bool {
    modelo_id == ID || modelo_id == ID_ENSAIO
}

pub struct EnergiaV1;
pub struct EnergiaEnsaioV1;

fn dominio(min: f64, max: f64, min_aberto: bool) -> Dominio {
    Dominio { min, max, min_aberto, max_aberto: false }
}

/// O que os dois modelos têm em comum: largura, ângulo da força e massa do veículo do caso (nesta ordem).
fn entradas_do_caso() -> [DescricaoEntrada; 3] {
    use TipoProcedencia::{Informado, Padrao};
    [
        entrada("l", "L", "Largura do dano", Grandeza::Comprimento, &[Unidade::M, Unidade::Cm], dominio(0.0, 10.0, true), None, &[], &[Informado], IncertezaEsperada::Sempre, None),
        DescricaoEntrada {
            premissa: Some(PREMISSA_NORMAL.into()),
            ..entrada(
                "alfa",
                "α",
                "Ângulo da força com a normal",
                Grandeza::Angulo,
                &[Unidade::Grau, Unidade::Rad],
                dominio(-ALFA_MAX_RAD, ALFA_MAX_RAD, false),
                Some(ValorPadrao { unidade: Unidade::Grau, distribuicao: Distribuicao::Fixo { valor: 0.0 } }),
                &[],
                &[Padrao, Informado],
                IncertezaEsperada::ForaDoPadrao,
                None,
            )
        },
        entrada("m", "m", "Massa do veículo", Grandeza::Massa, &[Unidade::Kg], dominio(0.0, 60_000.0, true), None, &[], &[Informado], IncertezaEsperada::Sempre, None),
    ]
}

/// O esmagamento de cada estação (cm primeiro, como a flecha da F4).
fn esmagamento() -> DescricaoEntrada {
    entrada(
        "c",
        "C",
        "Esmagamento",
        Grandeza::Comprimento,
        &[Unidade::Cm, Unidade::M],
        dominio(0.0, 2.0, false),
        None,
        &[],
        &[TipoProcedencia::Informado],
        IncertezaEsperada::Sempre,
        Some(GRUPO),
    )
}

fn grupo() -> DescricaoGrupo {
    DescricaoGrupo { chave: GRUPO.into(), rotulo: "Estação".into(), min: ESTACOES_MIN, max: ESTACOES_MAX, tipos: vec![] }
}

#[allow(clippy::too_many_arguments)]
fn saida(chave: &str, simbolo: &str, rotulo: &str, grandeza: Grandeza, unidade: Unidade, papel: PapelSaida, frase: &str) -> DescricaoSaida {
    DescricaoSaida {
        chave: chave.into(),
        simbolo: simbolo.into(),
        rotulo: rotulo.into(),
        grandeza,
        unidade,
        papel,
        natureza: NaturezaSaida::Estimativa,
        frase: frase.into(),
        grupo: None,
    }
}

/// EBS (principal) e energia, iguais nos dois modelos. A frase da EBS diz o que ela não é (contrato-f5, (i)).
fn saidas_comuns() -> Vec<DescricaoSaida> {
    vec![
        saida(
            "ebs",
            "v_EBS",
            "Velocidade equivalente de barreira (EBS)",
            Grandeza::Velocidade,
            Unidade::KmH,
            PapelSaida::Principal,
            "a velocidade equivalente de barreira do veículo (a de um choque de frente contra barreira rígida e fixa com a mesma energia de deformação, que não é a velocidade de tráfego nem a de impacto)",
        ),
        saida(SAIDA_E, "E", "Energia de deformação", Grandeza::Energia, Unidade::Kj, PapelSaida::Intermediaria, "a energia de deformação absorvida pelo veículo"),
    ]
}

pub(crate) fn referencia_hicks() -> FonteBibliografica {
    FonteBibliografica {
        autores: "Hicks, J. T.".into(),
        ano: 1993,
        titulo: "Forensic Engineering Review of Crush Coefficients".into(),
        veiculo: "Journal of the National Academy of Forensic Engineers, v. X, n. 2, p. 51–65".into(),
        local: "p. 52–56 (EBS, A e B, b₀, G = A²/2B); p. 57–59, Tabelas 1 a 5; p. 60–64 (programa e saídas de exemplo)".into(),
        doi: None,
        url: Some("https://journal.nafe.org/ojs/index.php/nafe/article/download/519/489/1494".into()),
        acesso: Acesso::Aberto,
        acessado_em: Some(ACESSO.into()),
    }
}

pub(crate) fn referencia_crash3() -> FonteBibliografica {
    FonteBibliografica {
        autores: "National Highway Traffic Safety Administration".into(),
        ano: 1986,
        titulo: "CRASH3 Technical Manual".into(),
        veiculo: "NHTSA, Accident Investigation Division, Washington (cópia arquivada do sítio da NHTSA)".into(),
        local: "seção 2.2: eqs. 2.18–2.19 e 2.30 (ΔV central), 2.46–2.50 (energia em 2, 4 e 6 estações), 2.58 (força oblíqua); p. 2.31 (EBS ≠ ΔV; restituição)".into(),
        doi: None,
        url: Some("https://web.archive.org/web/20100401094707/http://www-nass.nhtsa.dot.gov:80/NASS/MANUALS/Crash3Man.pdf".into()),
        acesso: Acesso::Aberto,
        acessado_em: Some(ACESSO.into()),
    }
}

fn referencia_johnson() -> FonteBibliografica {
    FonteBibliografica {
        autores: "Johnson, N. S.".into(),
        ano: 2011,
        titulo: "Assessment of Crash Energy-Based Side Impact Reconstruction Accuracy".into(),
        veiculo: "Dissertação de mestrado, Virginia Polytechnic Institute and State University, Blacksburg".into(),
        local: "p. 13–14, eqs. 1 a 4 (energia em 6 estações por d₀ e d₁); p. 17, eq. 9 (A = d₀·d₁, B = d₁²)".into(),
        doi: None,
        url: Some("https://vtechworks.lib.vt.edu/bitstream/handle/10919/76999/etd-05092011-204328_Johnson_NS_T_2011.pdf?sequence=1".into()),
        acesso: Acesso::Aberto,
        acessado_em: Some(ACESSO.into()),
    }
}

fn referencia_scurlock() -> FonteBibliografica {
    FonteBibliografica {
        autores: "Scurlock, B. J.".into(),
        ano: 2014,
        titulo: "A Generalized Damage-Based Estimate of Crash Severity".into(),
        veiculo: "arXiv:1408.4614v2 [physics.pop-ph]".into(),
        local: "eqs. 8 a 17 (A = Kδ, B = K; energia por unidade de largura e soma nas células)".into(),
        doi: None,
        url: Some("https://arxiv.org/abs/1408.4614".into()),
        acesso: Acesso::Aberto,
        acessado_em: Some(ACESSO.into()),
    }
}

impl Modelo for EnergiaV1 {
    fn descricao(&self) -> DescricaoModelo {
        use TipoProcedencia::{Biblioteca, Informado};
        let [l, alfa, m] = entradas_do_caso();
        let rigidez = |chave: &str, rotulo: &str, g: Grandeza, us: &[Unidade], min_aberto: bool, max: f64, bib: &str| {
            entrada(chave, chave.to_uppercase().as_str(), rotulo, g, us, dominio(0.0, max, min_aberto), None, &[bib], &[Biblioteca, Informado], IncertezaEsperada::Nunca, None)
        };
        DescricaoModelo {
            id: ID.into(),
            versao: 1,
            pergunta: "severidade".into(),
            titulo: "Energia de deformação · perfil de esmagamento".into(),
            formula: "E = (1 + tan²α)·Σ Δw·[A·(Cₖ + Cₖ₊₁)/2 + B·(Cₖ² + Cₖ·Cₖ₊₁ + Cₖ₊₁²)/6 + A²/(2B)], Δw = L/(n − 1); EBS = √(2E/m)".into(),
            formula_typst: r#"E = (1 + tan^2 alpha) sum_k Delta w [A (C_k + C_(k+1)) / 2 + B (C_k^2 + C_k C_(k+1) + C_(k+1)^2) / 6 + A^2 / (2 B)] \ v_"EBS" = sqrt(2 E / m)"#.into(),
            entradas: vec![
                l,
                rigidez("a", "Rigidez A", Grandeza::RigidezA, &[Unidade::KnM, Unidade::LbIn, Unidade::NM], false, 1.0e6, BIB_RIGIDEZ_A),
                rigidez("b", "Rigidez B", Grandeza::RigidezB, &[Unidade::KnM2, Unidade::LbIn2, Unidade::NM2], true, 1.0e8, BIB_RIGIDEZ_B),
                alfa,
                m,
                esmagamento(),
            ],
            grupos: vec![grupo()],
            saidas: saidas_comuns(),
            referencias: vec![referencia_crash3(), referencia_hicks(), referencia_johnson(), referencia_scurlock()],
            conclusao: TipoConclusao::ValorComIntervalo,
        }
    }

    /// `y[Y_EBS]`, `y[Y_E]` (M7).
    fn avaliar(&self, _forma: &Forma, _x: &[f64], _y: &mut [f64]) -> Result<(), Falha> {
        Err(Falha(codigo::NAO_IMPLEMENTADO))
    }

    fn memoria(&self, _forma: &Forma, _x: &[f64], _casas: &[i32]) -> Result<Vec<PassoMemoria>, Falha> {
        Err(Falha(codigo::NAO_IMPLEMENTADO))
    }

    fn avisos(&self, _forma: &Forma, _ctx: &ContextoAvisos) -> Vec<Aviso> {
        Vec::new()
    }

    fn entradas_sem_incerteza(&self) -> &'static [&'static str] {
        &["a", "b"]
    }
}

impl Modelo for EnergiaEnsaioV1 {
    fn descricao(&self) -> DescricaoModelo {
        use TipoProcedencia::Informado;
        let [l, alfa, m] = entradas_do_caso();
        let ensaio = |chave: &str, simbolo: &str, rotulo: &str, g: Grandeza, us: &[Unidade], d: Dominio, inc: IncertezaEsperada| {
            entrada(chave, simbolo, rotulo, g, us, d, None, &[], &[Informado], inc, None)
        };
        let mut saidas = saidas_comuns();
        saidas.push(saida("a", "A", "Rigidez A", Grandeza::RigidezA, Unidade::KnM, PapelSaida::Intermediaria, "o coeficiente de rigidez A"));
        saidas.push(saida("b", "B", "Rigidez B", Grandeza::RigidezB, Unidade::KnM2, PapelSaida::Intermediaria, "o coeficiente de rigidez B"));
        DescricaoModelo {
            id: ID_ENSAIO.into(),
            versao: 1,
            pergunta: "severidade".into(),
            titulo: "Energia de deformação · rigidez pelo ensaio de barreira".into(),
            formula: "b₁ = (v_t − b₀)/C_t; A = m_t·b₀·b₁/L_t; B = m_t·b₁²/L_t; E = (1 + tan²α)·Σ Δw·[A·(Cₖ + Cₖ₊₁)/2 + B·(Cₖ² + Cₖ·Cₖ₊₁ + Cₖ₊₁²)/6 + A²/(2B)]; EBS = √(2E/m)".into(),
            formula_typst: r#"b_1 = (v_t - b_0) / C_t quad A = m_t b_0 b_1 / L_t quad B = m_t b_1^2 / L_t \ E = (1 + tan^2 alpha) sum_k Delta w [A (C_k + C_(k+1)) / 2 + B (C_k^2 + C_k C_(k+1) + C_(k+1)^2) / 6 + A^2 / (2 B)] \ v_"EBS" = sqrt(2 E / m)"#.into(),
            entradas: vec![
                l,
                alfa,
                m,
                ensaio("v_t", "v_t", "Velocidade do ensaio", Grandeza::Velocidade, &[Unidade::KmH, Unidade::MS], dominio(0.0, 120.0 / 3.6, true), IncertezaEsperada::Nunca),
                ensaio("m_t", "m_t", "Massa do veículo do ensaio", Grandeza::Massa, &[Unidade::Kg], dominio(0.0, 60_000.0, true), IncertezaEsperada::Nunca),
                ensaio("c_t", "C_t", "Esmagamento médio do ensaio", Grandeza::Comprimento, &[Unidade::Cm, Unidade::M], dominio(0.0, 2.0, true), IncertezaEsperada::Nunca),
                ensaio("l_t", "L_t", "Largura do dano no ensaio", Grandeza::Comprimento, &[Unidade::M, Unidade::Cm], dominio(0.0, 10.0, true), IncertezaEsperada::Nunca),
                ensaio("b0", "b_0", "Velocidade sem deformação permanente", Grandeza::Velocidade, &[Unidade::KmH, Unidade::MS], dominio(0.0, 30.0 / 3.6, false), IncertezaEsperada::Sempre),
                esmagamento(),
            ],
            grupos: vec![grupo()],
            saidas,
            referencias: vec![referencia_crash3(), referencia_hicks(), referencia_johnson(), referencia_scurlock()],
            conclusao: TipoConclusao::ValorComIntervalo,
        }
    }

    /// `y[Y_EBS]`, `y[Y_E]`, `y[Y_A]`, `y[Y_B]`; `b₀ ≥ v_t` → `Falha(limiar_acima_do_ensaio)` (M7).
    fn avaliar(&self, _forma: &Forma, _x: &[f64], _y: &mut [f64]) -> Result<(), Falha> {
        Err(Falha(codigo::NAO_IMPLEMENTADO))
    }

    fn memoria(&self, _forma: &Forma, _x: &[f64], _casas: &[i32]) -> Result<Vec<PassoMemoria>, Falha> {
        Err(Falha(codigo::NAO_IMPLEMENTADO))
    }

    fn avisos(&self, _forma: &Forma, _ctx: &ContextoAvisos) -> Vec<Aviso> {
        Vec::new()
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    /// Ordem canônica do contrato nos dois modelos; 2 a 6 estações.
    #[test]
    fn posicoes_do_contrato() {
        let d = EnergiaV1.descricao();
        let f = Forma::nova(&d, &[(GRUPO, 6)]).unwrap();
        assert_eq!(
            (f.entrada("l", 0), f.entrada("a", 0), f.entrada("b", 0), f.entrada("alfa", 0), f.entrada("m", 0), f.entrada("c", 0), f.entrada("c", 5)),
            (Some(X_L), Some(X_A), Some(X_B), Some(X_ALFA), Some(X_M), Some(X_ESTACOES), Some(X_ESTACOES + 5))
        );
        assert_eq!((f.saida("ebs", 0), f.saida(SAIDA_E, 0)), (Some(Y_EBS), Some(Y_E)));
        assert!(Forma::nova(&d, &[(GRUPO, 1)]).is_err() && Forma::nova(&d, &[(GRUPO, 7)]).is_err());
        let d = EnergiaEnsaioV1.descricao();
        let f = Forma::nova(&d, &[(GRUPO, 2)]).unwrap();
        let chaves = ["l", "alfa", "m", "v_t", "m_t", "c_t", "l_t", "b0"];
        for (i, c) in chaves.iter().enumerate() {
            assert_eq!(f.entrada(c, 0), Some(i), "{c}");
        }
        assert_eq!((XE_L, XE_ALFA, XE_M, XE_VT, XE_MT, XE_CT, XE_LT, XE_B0, XE_ESTACOES), (0, 1, 2, 3, 4, 5, 6, 7, 8));
        assert_eq!((f.entrada("c", 0), f.entrada("c", 1)), (Some(XE_ESTACOES), Some(XE_ESTACOES + 1)));
        assert_eq!((f.saida("ebs", 0), f.saida(SAIDA_E, 0), f.saida("a", 0), f.saida("b", 0)), (Some(Y_EBS), Some(Y_E), Some(Y_A), Some(Y_B)));
    }
}
