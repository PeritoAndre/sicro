//! Velocidade por marcas de frenagem, trecho único (contrato, (e)):
//! `v = √(v_f² + 2·g·d·(μ·η·cos θ + sen θ))`, θ com sinal (aclive positivo).
//! Gurgel et al. 2015 (RBEF 37(4):4305): Eq. (4) no plano, Eq. (12) em aclive e Eq. (15) em declive, com a
//! parcela `V_d²` no lugar de `v_f²`. O fator η não está em Gurgel: fora do padrão (1) sai a ressalva
//! `eta_sem_referencia`. Dono: N2 (a descrição já é a do contrato; não mudar sem o orquestrador).

use std::f64::consts::FRAC_PI_6;

use crate::models::reconstrucao::{
    Acesso, Aviso, DescricaoEntrada, DescricaoModelo, DescricaoSaida, Distribuicao, Dominio, FonteBibliografica, Grandeza, IncertezaEsperada,
    NaturezaSaida, PapelSaida, PassoMemoria, TipoConclusao, TipoProcedencia, Unidade, ValorPadrao,
};

use crate::reconstrucao::avisos::{self, codigo, falha};
use crate::reconstrucao::modelo::{ContextoAvisos, Falha, Forma, Modelo};
use crate::reconstrucao::{formato, grandeza, mat};

pub const ID: &str = "frenagem_trecho_unico";
/// Grandezas da biblioteca que abastecem o modelo.
pub const BIB_ATRITO: &str = "atrito_pneu_pavimento";
pub const BIB_GRAVIDADE: &str = "gravidade";

/// Posição de cada entrada e saída na ordem canônica.
pub const X_D: usize = 0;
pub const X_MU: usize = 1;
pub const X_ETA: usize = 2;
pub const X_THETA: usize = 3;
pub const X_VF: usize = 4;
pub const X_G: usize = 5;
pub const Y_V: usize = 0;
pub const Y_F: usize = 1;

/// Distância de frenagem abaixo disto (m) dá o aviso `marca_curta`. Limiar de projeto, sem fonte na literatura.
pub const MARCA_CURTA_M: f64 = 5.0;
/// Oração da conclusão quando `v_f` fica no padrão (0): a conta só dá a velocidade se o veículo parou no fim da marca.
pub const PREMISSA_REPOUSO: &str = "admitida velocidade nula no fim da marca";
/// Dia em que a abertura leu as referências do modelo na fonte (`pesquisa/fontes/`).
const ACESSO: &str = "2026-11-25";

pub struct FrenagemV1;

fn fixo(valor: f64, unidade: Unidade) -> Option<ValorPadrao> {
    Some(ValorPadrao { unidade, distribuicao: Distribuicao::Fixo { valor } })
}

fn dominio(min: f64, max: f64, min_aberto: bool) -> Dominio {
    Dominio { min, max, min_aberto, max_aberto: false }
}

#[allow(clippy::too_many_arguments)]
fn entrada(
    chave: &str,
    simbolo: &str,
    rotulo: &str,
    grandeza: Grandeza,
    unidades: &[Unidade],
    dominio: Dominio,
    padrao: Option<ValorPadrao>,
    biblioteca: &[&str],
    procedencias: &[TipoProcedencia],
    incerteza_esperada: IncertezaEsperada,
) -> DescricaoEntrada {
    DescricaoEntrada {
        chave: chave.into(),
        simbolo: simbolo.into(),
        rotulo: rotulo.into(),
        grandeza,
        unidades: unidades.to_vec(),
        dominio,
        padrao,
        biblioteca: biblioteca.iter().map(|b| b.to_string()).collect(),
        procedencias: procedencias.to_vec(),
        incerteza_esperada,
        premissa: None,
        grupo: None,
    }
}

impl Modelo for FrenagemV1 {
    fn descricao(&self) -> DescricaoModelo {
        use TipoProcedencia::{Biblioteca, Calculo, Croqui, Informado, Padrao, Video};
        DescricaoModelo {
            id: ID.into(),
            versao: 1,
            pergunta: "velocidade".into(),
            titulo: "Frenagem · trecho único".into(),
            formula: "v = √(v_f² + 2·g·d·(μ·η·cos θ + sen θ))".into(),
            formula_typst: r#"v = sqrt(v_f^2 + 2 g d (mu eta cos theta + op("sen") theta))"#.into(),
            entradas: vec![
                entrada(
                    "d",
                    "d",
                    "Distância de frenagem",
                    Grandeza::Comprimento,
                    &[Unidade::M],
                    dominio(0.0, 1000.0, true),
                    None,
                    &[],
                    &[Croqui, Video, Informado],
                    IncertezaEsperada::Sempre,
                ),
                entrada(
                    "mu",
                    "μ",
                    "Atrito pneu–pavimento",
                    Grandeza::Coeficiente,
                    &[Unidade::Adim],
                    dominio(0.0, 2.0, true),
                    None,
                    &[BIB_ATRITO],
                    &[Biblioteca, Informado],
                    IncertezaEsperada::Sempre,
                ),
                entrada(
                    "eta",
                    "η",
                    "Eficiência de frenagem",
                    Grandeza::Fracao,
                    &[Unidade::Pct, Unidade::Adim],
                    dominio(0.0, 1.0, true),
                    fixo(100.0, Unidade::Pct),
                    &[],
                    &[Padrao, Informado],
                    IncertezaEsperada::ForaDoPadrao,
                ),
                entrada(
                    "theta",
                    "θ",
                    "Inclinação da via",
                    Grandeza::Inclinacao,
                    &[Unidade::RampaPct, Unidade::Grau],
                    dominio(-FRAC_PI_6, FRAC_PI_6, false),
                    fixo(0.0, Unidade::RampaPct),
                    &[],
                    &[Padrao, Informado],
                    IncertezaEsperada::ForaDoPadrao,
                ),
                DescricaoEntrada {
                    premissa: Some(PREMISSA_REPOUSO.into()),
                    ..entrada(
                        "v_f",
                        "v_f",
                        "Velocidade no fim da marca",
                        Grandeza::Velocidade,
                        &[Unidade::KmH, Unidade::MS],
                        dominio(0.0, 100.0, false),
                        fixo(0.0, Unidade::KmH),
                        &[],
                        &[Padrao, Video, Calculo, Informado],
                        IncertezaEsperada::ForaDoPadrao,
                    )
                },
                entrada(
                    "g",
                    "g",
                    "Gravidade",
                    Grandeza::Aceleracao,
                    &[Unidade::MS2],
                    dominio(9.7, 9.9, false),
                    fixo(9.81, Unidade::MS2),
                    &[BIB_GRAVIDADE],
                    &[Padrao, Biblioteca, Informado],
                    IncertezaEsperada::Nunca,
                ),
            ],
            grupos: vec![],
            saidas: vec![
                DescricaoSaida {
                    chave: "v".into(),
                    simbolo: "v".into(),
                    rotulo: "Velocidade no início da marca".into(),
                    grandeza: Grandeza::Velocidade,
                    unidade: Unidade::KmH,
                    papel: PapelSaida::Principal,
                    natureza: NaturezaSaida::Estimativa,
                    frase: "a velocidade do veículo no início da marca de frenagem".into(),
                    grupo: None,
                },
                DescricaoSaida {
                    chave: "f".into(),
                    simbolo: "f".into(),
                    rotulo: "Fator de arrasto efetivo".into(),
                    grandeza: Grandeza::Coeficiente,
                    unidade: Unidade::Adim,
                    papel: PapelSaida::Intermediaria,
                    natureza: NaturezaSaida::Estimativa,
                    frase: "o fator de arrasto efetivo".into(),
                    grupo: None,
                },
            ],
            referencias: vec![
                FonteBibliografica {
                    autores: "Gurgel, W. P.; Gomes, L. M.; Ferreira, F. C. L.; Gester, R. M.".into(),
                    ano: 2015,
                    titulo: "Cálculo de velocidades em acidentes de trânsito: um software para investigação em física forense".into(),
                    veiculo: "Revista Brasileira de Ensino de Física, v. 37, n. 4, 4305".into(),
                    local: "Eqs. (4), (8), (11), (12) e (15); a fonte não traz o fator η".into(),
                    doi: Some("10.1590/S1806-11173741966".into()),
                    url: Some("https://repositorio.ufpa.br/bitstream/2011/7209/1/Artigo_CalculoVelocidadesAcidentes.pdf".into()),
                    acesso: Acesso::Aberto,
                    acessado_em: Some(ACESSO.into()),
                },
                FonteBibliografica {
                    autores: "Hight, P. V.".into(),
                    ano: 2004,
                    titulo: "Changes in Scientific Concepts in Accident Reconstruction Since the 1960s".into(),
                    veiculo: "Proceedings of the American Academy of Forensic Sciences, Engineering Sciences Section".into(),
                    local: "C16".into(),
                    doi: None,
                    url: Some("https://www.aafs.org/sites/default/files/media/documents/AAFS-2004-C16.pdf".into()),
                    acesso: Acesso::Aberto,
                    acessado_em: Some(ACESSO.into()),
                },
            ],
            conclusao: TipoConclusao::ValorComIntervalo,
        }
    }

    fn avaliar(&self, _forma: &Forma, x: &[f64], y: &mut [f64]) -> Result<(), Falha> {
        let (v, f) = conta(x)?;
        y[Y_V] = v;
        y[Y_F] = f;
        Ok(())
    }

    /// Sempre os três passos de (e): o fator de arrasto, a velocidade em m/s e a conversão para km/h.
    fn memoria(&self, _forma: &Forma, x: &[f64], casas: &[i32]) -> Result<Vec<PassoMemoria>, Falha> {
        let (v, f) = conta(x)?;
        if !(v.is_finite() && f.is_finite()) {
            return Err(Falha(falha::NAO_FINITO));
        }
        let m = formato::memoria;
        // o resultado de um passo e a substituição dele no seguinte são o mesmo texto
        let (f_t, v_t) = (m(f), m(v));
        let graus = formato::com_unidade(&m(grandeza::de_si(Unidade::Grau, x[X_THETA])), Unidade::Grau);
        let (mu, eta, vf, g, d) = (m(x[X_MU]), fator(m(x[X_ETA])), fator(m(x[X_VF])), fator(m(x[X_G])), fator(m(x[X_D])));
        let v_ms = formato::com_unidade(&v_t, Unidade::MS);
        let v_kmh = formato::com_unidade(&formato::arredondar(grandeza::de_si(Unidade::KmH, v), casas[Y_V]), Unidade::KmH);
        let saidas = self.descricao().saidas;
        let passo = |j: usize, expressao: &str, substituido: String, resultado: &str, typst: String| PassoMemoria {
            simbolo: saidas[j].simbolo.clone(),
            descricao: saidas[j].rotulo.clone(),
            expressao: expressao.to_string(),
            substituido,
            resultado: resultado.to_string(),
            typst,
        };
        Ok(vec![
            passo(
                Y_F,
                "f = μ·η·cos θ + sen θ",
                format!("f = {mu} × {eta} × cos({graus}) + sen({graus})"),
                &f_t,
                format!(
                    r#"f = mu eta cos theta + op("sen") theta = {} times {} times cos("{graus}") + op("sen")("{graus}") = "{f_t}""#,
                    typst(&mu),
                    typst(&eta)
                ),
            ),
            passo(
                Y_V,
                "v = √(v_f² + 2·g·d·f)",
                format!("v = √({vf}² + 2 × {g} × {d} × {f_t})"),
                &v_ms,
                format!(
                    r#"v = sqrt(v_f^2 + 2 g d f) = sqrt({}^2 + 2 times {} times {} times "{f_t}") = "{v_ms}""#,
                    typst(&vf),
                    typst(&g),
                    typst(&d)
                ),
            ),
            passo(Y_V, "v [km/h] = 3,6·v [m/s]", format!("v = 3,6 × {v_t}"), &v_kmh, format!(r#"v = "3,6" times "{v_t}" = "{v_kmh}""#)),
        ])
    }

    /// Na ordem do catálogo: `marca_curta` (aviso) e as ressalvas.
    fn avisos(&self, forma: &Forma, ctx: &ContextoAvisos) -> Vec<Aviso> {
        let da_entrada = |c: &str, i: usize| {
            let (chave, item) = &forma.entradas()[i];
            avisos::aviso_da_entrada(c, chave, *item)
        };
        let mut lista = Vec::new();
        if ctx.centrais[X_D] < MARCA_CURTA_M {
            lista.push(da_entrada(codigo::MARCA_CURTA, X_D));
        }
        lista.push(avisos::aviso(codigo::ENERGIA_ANTES_DA_MARCA));
        if ctx.no_padrao[X_VF] {
            lista.push(avisos::aviso(codigo::REPOUSO_NO_FIM_DA_MARCA));
        }
        if !ctx.no_padrao[X_ETA] {
            lista.push(da_entrada(codigo::ETA_SEM_REFERENCIA, X_ETA));
        }
        lista
    }
}

/// Fator de arrasto abaixo do qual o veículo não freia (emenda do fecho): o atrito que anula o declive deixa em f64
/// um resto de 10⁻¹⁷ que não pode passar por frenagem.
pub const ARRASTO_MIN: f64 = 1e-9;

/// `(v, f)` em SI: a conta de `avaliar`, na ordem escrita (da esquerda para a direita).
fn conta(x: &[f64]) -> Result<(f64, f64), Falha> {
    let f = x[X_MU] * x[X_ETA] * mat::cos(x[X_THETA]) + mat::sen(x[X_THETA]);
    if f <= ARRASTO_MIN {
        return Err(Falha(falha::ARRASTO_NAO_POSITIVO));
    }
    let v = mat::raiz(x[X_VF] * x[X_VF] + 2.0 * x[X_G] * x[X_D] * f);
    Ok((v, f))
}

/// Número que entra como fator ou como base de potência: o negativo vai entre parênteses (D-R).
fn fator(texto: String) -> String {
    if texto.starts_with(formato::MENOS) {
        format!("({texto})")
    } else {
        texto
    }
}

/// O número em matemática Typst: entre aspas (texto, para a vírgula não virar pontuação), por dentro do parêntese.
fn typst(texto: &str) -> String {
    match texto.strip_prefix('(').and_then(|t| t.strip_suffix(')')) {
        Some(dentro) => format!(r#"("{dentro}")"#),
        None => format!(r#""{texto}""#),
    }
}
