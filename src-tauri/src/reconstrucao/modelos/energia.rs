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

use crate::reconstrucao::avisos::{self, codigo, falha};
use crate::reconstrucao::modelo::{rotulo_da_saida, simbolo_no_item, ContextoAvisos, Falha, Forma, Modelo};
use crate::reconstrucao::{formato, grandeza, mat};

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
            "a velocidade equivalente de barreira do veículo (a de um choque contra barreira rígida e fixa, na face danificada, com a mesma energia de deformação, que não é a velocidade de tráfego nem a de impacto)",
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

    /// `y[Y_EBS]`, `y[Y_E]`.
    fn avaliar(&self, forma: &Forma, x: &[f64], y: &mut [f64]) -> Result<(), Falha> {
        let c = conta(forma, x)?;
        if y.len() != 2 {
            return Err(Falha(codigo::ENTRADA_INVALIDA));
        }
        (y[Y_EBS], y[Y_E]) = (c.ebs, c.e);
        Ok(())
    }

    fn memoria(&self, forma: &Forma, x: &[f64], casas: &[i32]) -> Result<Vec<PassoMemoria>, Falha> {
        let c = conta(forma, x)?;
        let ler = |i: usize| x[forma.comum(i)];
        let d = self.descricao();
        let (a, b) = (formato::memoria(c.a), formato::memoria(c.b));
        passos_da_energia(&d, &c, &formato::memoria(ler(X_L)), &formato::memoria(ler(X_M)), a, b, casas, Vec::new())
    }

    /// Caso central: `rigidez_sem_incerteza` (em `a`), `perfil_fora_do_protocolo`, `forca_obliqua` e as ressalvas de
    /// sempre. `rigidez_da_frota` depende da procedência: `calculo::avisos_do_resultado`.
    fn avisos(&self, forma: &Forma, ctx: &ContextoAvisos) -> Vec<Aviso> {
        let mut lista = vec![avisos::aviso_da_entrada(codigo::RIGIDEZ_SEM_INCERTEZA, "a", 0)];
        lista.extend(avisos_comuns(forma, ctx, X_ALFA));
        lista.sort_by_key(|a| avisos::ordem(&a.codigo));
        lista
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

    /// `y[Y_EBS]`, `y[Y_E]`, `y[Y_A]`, `y[Y_B]`; `b₀ ≥ v_t` → `Falha(limiar_acima_do_ensaio)`. A e B saem do b₀ desta
    /// iteração (a correlação do par é exata).
    fn avaliar(&self, forma: &Forma, x: &[f64], y: &mut [f64]) -> Result<(), Falha> {
        let c = conta_ensaio(forma, x)?;
        if y.len() != 4 {
            return Err(Falha(codigo::ENTRADA_INVALIDA));
        }
        (y[Y_EBS], y[Y_E], y[Y_A], y[Y_B]) = (c.ebs, c.e, c.a, c.b);
        Ok(())
    }

    /// b₁, A e B do ensaio (1/s, N/m, N/m²), depois os passos da energia com o A e o B impressos.
    fn memoria(&self, forma: &Forma, x: &[f64], casas: &[i32]) -> Result<Vec<PassoMemoria>, Falha> {
        let c = conta_ensaio(forma, x)?;
        let ler = |i: usize| formato::memoria(x[forma.comum(i)]);
        let d = self.descricao();
        let (vt, b0, ct, mt, lt) = (ler(XE_VT), ler(XE_B0), ler(XE_CT), ler(XE_MT), ler(XE_LT));
        let b1 = sig6(c.b1, (le(&vt) - le(&b0)) / le(&ct));
        let a = sig6(c.a, le(&mt) * le(&b0) * le(&b1) / le(&lt));
        let b = sig6(c.b, le(&mt) * le(&b1) * le(&b1) / le(&lt));
        let q = aspas;
        let prefixo = vec![
            passo(
                ("b₁".into(), "b_1".into()),
                "Coeficiente b₁ do ensaio".into(),
                "b₁ = (v_t − b₀)/C_t",
                format!("b₁ = ({vt} − {b0})/{ct}"),
                format!("{b1} 1/s"),
                format!("(v_t - b_0) / C_t \\ &= ({} - {}) / {}", q(&vt), q(&b0), q(&ct)),
            ),
            passo(
                simbolo_no_item("A", None),
                rotulo_da_saida(&d, "a", 0),
                "A = m_t·b₀·b₁/L_t",
                format!("A = {mt} × {b0} × {b1}/{lt}"),
                formato::com_unidade(&a, Unidade::NM),
                format!("m_t b_0 b_1 / L_t \\ &= {} times {} times {} / {}", q(&mt), q(&b0), q(&b1), q(&lt)),
            ),
            passo(
                simbolo_no_item("B", None),
                rotulo_da_saida(&d, "b", 0),
                "B = m_t·b₁²/L_t",
                format!("B = {mt} × {b1}²/{lt}"),
                formato::com_unidade(&b, Unidade::NM2),
                format!("m_t b_1^2 / L_t \\ &= {} times {}^2 / {}", q(&mt), q(&b1), q(&lt)),
            ),
        ];
        passos_da_energia(&d, &c, &ler(XE_L), &ler(XE_M), a, b, casas, prefixo)
    }

    /// Caso central: `perfil_fora_do_protocolo`, `forca_obliqua`, `rigidez_do_ensaio` e as ressalvas de sempre.
    fn avisos(&self, forma: &Forma, ctx: &ContextoAvisos) -> Vec<Aviso> {
        let mut lista = avisos_comuns(forma, ctx, XE_ALFA);
        lista.push(avisos::aviso(codigo::RIGIDEZ_DO_ENSAIO));
        lista.sort_by_key(|a| avisos::ordem(&a.codigo));
        lista
    }

    // CONTRATO: VF5-1 (verificação final). Os dados do ensaio têm incerteza "nunca" em (d) e a frase diz que foram
    // "tomados como exatos": outra distribuição é `entrada_invalida`, como A e B no modelo dos coeficientes dados.
    fn entradas_sem_incerteza(&self) -> &'static [&'static str] {
        &["v_t", "m_t", "c_t", "l_t"]
    }
}

const MAX: usize = ESTACOES_MAX as usize;

/// O caso em SI: A e B (no ensaio, os do b₀ desta avaliação; b₁ só no ensaio, NaN no outro), Δw, G, a energia de
/// cada trecho entre estações, tan α, E e a EBS.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Conta {
    pub n: usize,
    pub b1: f64,
    pub a: f64,
    pub b: f64,
    pub alfa: f64,
    pub cs: [f64; MAX],
    pub dw: f64,
    pub g: f64,
    pub trechos: [f64; MAX - 1],
    pub tan_alfa: f64,
    pub e: f64,
    pub ebs: f64,
}

/// Estações da forma (2..=6) com o tamanho de `x` conferido (`fixas` entradas antes das estações).
fn estacoes(forma: &Forma, nx: usize, fixas: usize) -> Result<usize, Falha> {
    let n = forma.itens(GRUPO) as usize;
    if !(ESTACOES_MIN as usize..=MAX).contains(&n) || nx != fixas + n {
        return Err(Falha(codigo::ENTRADA_INVALIDA));
    }
    Ok(n)
}

/// A energia do perfil e a EBS (contrato-f5, (d)), na ordem das operações do contrato: `cs` são os esmagamentos
/// (m) na ordem das estações; o resto em SI. Compartilhada pelos dois modelos.
pub fn energia_do_perfil(l: f64, a: f64, b: f64, alfa: f64, m: f64, cs: &[f64]) -> Result<Conta, Falha> {
    let n = cs.len();
    if !(ESTACOES_MIN as usize..=MAX).contains(&n) {
        return Err(Falha(codigo::ENTRADA_INVALIDA));
    }
    let mut guardados = [0.0; MAX];
    guardados[..n].copy_from_slice(cs);
    let dw = l / (n - 1) as f64;
    let g = a * a / (2.0 * b);
    let mut trechos = [0.0; MAX - 1];
    let mut s = 0.0;
    for k in 0..n - 1 {
        let (c0, c1) = (cs[k], cs[k + 1]);
        trechos[k] = dw * (a * (c0 + c1) / 2.0 + b * (c0 * c0 + c0 * c1 + c1 * c1) / 6.0 + g);
        s += trechos[k];
    }
    let t = mat::tan(alfa);
    let e = (1.0 + t * t) * s;
    let ebs = mat::raiz(2.0 * e / m);
    if !(e.is_finite() && ebs.is_finite()) {
        return Err(Falha(falha::NAO_FINITO));
    }
    Ok(Conta { n, b1: f64::NAN, a, b, alfa, cs: guardados, dw, g, trechos, tan_alfa: t, e, ebs })
}

/// `energia_deformacao`: A e B dados.
pub fn conta(forma: &Forma, x: &[f64]) -> Result<Conta, Falha> {
    let n = estacoes(forma, x.len(), X_ESTACOES)?;
    let ler = |i: usize| x[forma.comum(i)];
    let mut cs = [0.0; MAX];
    for (k, c) in cs.iter_mut().enumerate().take(n) {
        *c = ler(X_ESTACOES + k);
    }
    energia_do_perfil(ler(X_L), ler(X_A), ler(X_B), ler(X_ALFA), ler(X_M), &cs[..n])
}

/// `energia_deformacao_ensaio`: A e B do ensaio contra barreira fixa, do b₀ desta avaliação (Hicks 1993, p. 52–56).
pub fn conta_ensaio(forma: &Forma, x: &[f64]) -> Result<Conta, Falha> {
    let n = estacoes(forma, x.len(), XE_ESTACOES)?;
    let ler = |i: usize| x[forma.comum(i)];
    let (mt, b0, lt) = (ler(XE_MT), ler(XE_B0), ler(XE_LT));
    let b1 = (ler(XE_VT) - b0) / ler(XE_CT);
    if b1 <= 0.0 {
        return Err(Falha(falha::LIMIAR_ACIMA_DO_ENSAIO));
    }
    let a = mt * b0 * b1 / lt;
    let b = mt * b1 * b1 / lt;
    let mut cs = [0.0; MAX];
    for (k, c) in cs.iter_mut().enumerate().take(n) {
        *c = ler(XE_ESTACOES + k);
    }
    let c = energia_do_perfil(ler(XE_L), a, b, ler(XE_ALFA), ler(XE_M), &cs[..n])?;
    Ok(Conta { b1, ..c })
}

/// Os avisos do caso central comuns aos dois modelos (sem ordenar).
fn avisos_comuns(forma: &Forma, ctx: &ContextoAvisos, i_alfa: usize) -> Vec<Aviso> {
    let mut lista = Vec::with_capacity(7);
    let n = forma.itens(GRUPO);
    if n == 3 || n == 5 {
        lista.push(avisos::aviso(codigo::PERFIL_FORA_DO_PROTOCOLO));
    }
    // revisão M7: α sorteado em torno de 0 também multiplica cada iteração por 1 + tan²α ≥ 1
    let i = forma.comum(i_alfa);
    if ctx.centrais.get(i).is_some_and(|a| *a != 0.0) || ctx.sem_incerteza.get(i).is_some_and(|fixa| !fixa) {
        lista.push(avisos::aviso(codigo::FORCA_OBLIQUA));
    }
    for r in [codigo::PREMISSAS_DA_ENERGIA, codigo::EBS_NAO_E_VELOCIDADE, codigo::RESTITUICAO_IGNORADA, codigo::EXATIDAO_DO_METODO] {
        lista.push(avisos::aviso(r));
    }
    lista
}

fn passo(simbolo: (String, String), descricao: String, expressao: &str, substituido: String, resultado: String, typst: String) -> PassoMemoria {
    // fórmula, substituição e resultado em linhas alinhadas no "=" (fecho F3: numa linha só passavam da margem)
    let typst = format!("{} &= {typst} \\ &= \"{resultado}\"", simbolo.1);
    PassoMemoria { simbolo: simbolo.0, descricao, expressao: expressao.to_string(), substituido, resultado, typst }
}

/// Os passos da energia e da EBS (contrato-f5, (d), Memória), depois de `prefixo`. `a` e `b` são os impressos (N/m e
/// N/m²); cada resultado com as casas que a conta refeita com os operandos impressos sustenta (D-R).
#[allow(clippy::too_many_arguments)]
fn passos_da_energia(d: &DescricaoModelo, c: &Conta, l: &str, m: &str, a: String, b: String, casas: &[i32], prefixo: Vec<PassoMemoria>) -> Result<Vec<PassoMemoria>, Falha> {
    let (Some(&casas_ebs), Some(&casas_e)) = (casas.get(Y_EBS), casas.get(Y_E)) else { return Err(Falha(codigo::ENTRADA_INVALIDA)) };
    let n = c.n;
    let q = aspas;
    let mut passos = prefixo;
    passos.reserve(n + 5);
    // Δw
    let dw = sig6(c.dw, le(l) / (n - 1) as f64);
    passos.push(passo(
        ("Δw".into(), "Delta w".into()),
        "Espaçamento entre estações".into(),
        "Δw = L/(n − 1)",
        format!("Δw = {l}/({n} − 1)"),
        formato::com_unidade(&dw, Unidade::M),
        format!("L / (n - 1) \\ &= {} / ({n} - 1)", q(l)),
    ));
    // G
    let g = sig6(c.g, le(&a) * le(&a) / (2.0 * le(&b)));
    passos.push(passo(
        ("G".into(), "G".into()),
        "Energia sem deformação permanente por largura".into(),
        "G = A²/(2B)",
        format!("G = {a}²/(2 × {b})"),
        format!("{g} J/m"),
        format!("A^2 / (2 B) \\ &= {}^2 / (2 times {})", q(&a), q(&b)),
    ));
    // um passo por trecho entre estações
    let cs: Vec<String> = c.cs[..n].iter().map(|x| formato::memoria(*x)).collect();
    let mut parcelas = Vec::with_capacity(n - 1);
    for k in 0..n - 1 {
        let (i, j) = (k + 1, k + 2);
        let (c0, c1) = (&cs[k], &cs[k + 1]);
        let (n0, n1) = (le(c0), le(c1));
        let refeita = le(&dw) * (le(&a) * (n0 + n1) / 2.0 + le(&b) * (n0 * n0 + n0 * n1 + n1 * n1) / 6.0 + le(&g));
        let ek = sig6(c.trechos[k], refeita);
        let (s0, s1) = (simbolo_no_item("C", Some(k as u32)), simbolo_no_item("C", Some(k as u32 + 1)));
        let sub = |t: usize| char::from_u32(0x2080 + t as u32).unwrap_or('?');
        passos.push(passo(
            (format!("E{}{}", sub(i), sub(j)), format!("E_({i}{j})")),
            format!("{} · Estação {i} a {j}", rotulo_da_saida(d, SAIDA_E, 0)),
            &format!("E{0}{1} = Δw·[A·({2} + {3})/2 + B·({2}² + {2}·{3} + {3}²)/6 + G]", sub(i), sub(j), s0.0, s1.0),
            format!("E{}{} = {dw} × [{a} × ({c0} + {c1})/2 + {b} × ({c0}² + {c0} × {c1} + {c1}²)/6 + {g}]", sub(i), sub(j)),
            formato::com_unidade(&ek, Unidade::J),
            format!(
                "Delta w [A ({0} + {1}) / 2 + B ({0}^2 + {0} {1} + {1}^2) / 6 + G] \\ &= {2} times [{3} times ({4} + {5}) / 2 + {6} times ({4}^2 + {4} times {5} + {5}^2) / 6 + {7}]",
                s0.1,
                s1.1,
                q(&dw),
                q(&a),
                q(c0),
                q(c1),
                q(&b),
                q(&g)
            ),
        ));
        parcelas.push(ek);
    }
    // E: a soma, com o fator da força oblíqua fora do padrão
    let simbolos: Vec<(String, String)> = (0..n - 1)
        .map(|k| {
            let sub = |t: usize| char::from_u32(0x2080 + t as u32).unwrap_or('?');
            (format!("E{}{}", sub(k + 1), sub(k + 2)), format!("E_({}{})", k + 1, k + 2))
        })
        .collect();
    let soma_txt = simbolos.iter().map(|s| s.0.as_str()).collect::<Vec<_>>().join(" + ");
    let soma_ty = simbolos.iter().map(|s| s.1.as_str()).collect::<Vec<_>>().join(" + ");
    let soma_num = parcelas.join(" + ");
    let soma_num_ty = parcelas.iter().map(|p| q(p)).collect::<Vec<_>>().join(" + ");
    let soma_refeita: f64 = parcelas.iter().map(|p| le(p)).sum();
    let s_e = simbolo_no_item(&d.saidas[Y_E].simbolo, None);
    let rotulo_e = d.saidas[Y_E].rotulo.clone();
    let e = if c.alfa == 0.0 {
        let e = sig6(c.e, soma_refeita);
        passos.push(passo(
            s_e.clone(),
            rotulo_e.clone(),
            &format!("E = {soma_txt}"),
            format!("E = {soma_num}"),
            formato::com_unidade(&e, Unidade::J),
            format!("{soma_ty} \\ &= {soma_num_ty}"),
        ));
        e
    } else {
        let graus = formato::memoria(grandeza::de_si(Unidade::Grau, c.alfa));
        let t = mat::tan(grandeza::para_si(Unidade::Grau, le(&graus)));
        let e = sig6(c.e, (1.0 + t * t) * soma_refeita);
        let alfa_txt = format!("{graus}°");
        passos.push(passo(
            s_e.clone(),
            rotulo_e.clone(),
            &format!("E = (1 + tan²α)·({soma_txt})"),
            format!("E = (1 + tan²({alfa_txt})) × ({soma_num})"),
            formato::com_unidade(&e, Unidade::J),
            format!("(1 + tan^2 alpha) ({soma_ty}) \\ &= (1 + tan^2 ({})) times ({soma_num_ty})", q(&alfa_txt)),
        ));
        e
    };
    // E em kJ, com as casas da saída
    let e_kj = ate(grandeza::de_si(Unidade::Kj, c.e), le(&e) / 1000.0, casas_e);
    passos.push(passo(
        s_e.clone(),
        rotulo_e,
        "E [kJ] = E [J] ÷ 1000",
        format!("E = {e} ÷ 1000"),
        formato::com_unidade(&e_kj, Unidade::Kj),
        format!("{} div 1000", q(&e)),
    ));
    // EBS em m/s e em km/h
    let principal = &d.saidas[Y_EBS];
    let s_v = simbolo_no_item(&principal.simbolo, None);
    let v = sig6(c.ebs, mat::raiz(2.0 * le(&e) / le(m)));
    passos.push(passo(
        s_v.clone(),
        principal.rotulo.clone(),
        "v_EBS = √(2E/m)",
        format!("v_EBS = √(2 × {e}/{m})"),
        formato::com_unidade(&v, Unidade::MS),
        format!("sqrt(2 E / m) \\ &= sqrt(2 times {} / {})", q(&e), q(m)),
    ));
    let v_kmh = ate(grandeza::de_si(Unidade::KmH, c.ebs), 3.6 * le(&v), casas_ebs);
    passos.push(passo(
        s_v,
        principal.rotulo.clone(),
        "v_EBS [km/h] = 3,6·v_EBS [m/s]",
        format!("v_EBS = 3,6 × {v}"),
        formato::com_unidade(&v_kmh, Unidade::KmH),
        format!("\"3,6\" times {}", q(&v)),
    ));
    Ok(passos)
}

/// Teto de casas abaixo do qual não se procura a que fecha.
const CASAS_MIN: i32 = -2;

/// `exato` com seis significativos, ou menos: os que a conta `refeita` com os operandos impressos sustenta.
fn sig6(exato: f64, refeita: f64) -> String {
    sem_zeros(ate(exato, refeita, formato::casas_significativas(exato, 6)))
}

/// O valor `exato` com `casas` decimais, ou menos: as que a conta `refeita` com os operandos impressos sustenta
/// (|refeita − exato| < 10^−k: os dois arredondados a k casas diferem em no máximo uma unidade da última).
fn ate(exato: f64, refeita: f64, casas: i32) -> String {
    let erro = (refeita - exato).abs();
    let mut k = casas;
    while k > CASAS_MIN && !(erro < unidade_da_casa(k)) {
        k -= 1;
    }
    formato::arredondar(exato, k)
}

/// 10^−k sem potência de ponto flutuante.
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

fn sem_zeros(s: String) -> String {
    if s.contains(',') {
        s.trim_end_matches('0').trim_end_matches(',').to_string()
    } else {
        s
    }
}

/// O número impresso de volta a f64 ("−30" → −30.0).
fn le(texto: &str) -> f64 {
    texto.replace(formato::MENOS, "-").replace(',', ".").parse().unwrap_or(f64::NAN)
}

/// O número em matemática Typst: entre aspas.
fn aspas(texto: &str) -> String {
    format!("\"{texto}\"")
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
