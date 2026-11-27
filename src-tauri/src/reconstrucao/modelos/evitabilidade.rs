//! Evitabilidade por parada (contrato-f2, (c)): a distância retroagida (DR, medida) contra a distância de não
//! escapada na velocidade regulamentar (DNE = v_r·t_r + v_r²/(2a), a = g·(μ·η·cos θ + sen θ)); margem = DR − DNE.
//! Silva & Fernandes 2026 (preprint), eq. (2) e a DR da seção 2.2; NCHRP Report 400, p. 2 e Tabela 57; rampa por
//! Gurgel 2015, Eq. (10). A probabilidade de margem ≥ 0 é a condição `calculo::criterio`, que o cálculo acrescenta.
//! Dono: abertura (a descrição e as constantes); M2 (`avaliar`, `memoria`, `avisos`).

use std::f64::consts::FRAC_PI_6;

use crate::models::reconstrucao::{
    Acesso, Aviso, DescricaoEntrada, DescricaoModelo, DescricaoSaida, Distribuicao, Dominio, FonteBibliografica, Grandeza, IncertezaEsperada,
    NaturezaSaida, PapelSaida, PassoMemoria, TipoConclusao, TipoProcedencia, Unidade, ValorPadrao,
};

use crate::reconstrucao::avisos::{self, codigo, falha};
use crate::reconstrucao::modelo::{simbolo_no_item, ContextoAvisos, Falha, Forma, Modelo};
use crate::reconstrucao::modelos::frenagem::ARRASTO_MIN;
use crate::reconstrucao::{formato, grandeza, mat};

pub const ID: &str = "evitabilidade_parada";
pub const PERGUNTA: &str = "evitavel";
/// Grandezas da biblioteca que abastecem o modelo.
pub const BIB_ATRITO: &str = "atrito_pneu_pavimento";
pub const BIB_TPR: &str = "tempo_percepcao_reacao";
pub const BIB_GRAVIDADE: &str = "gravidade";

/// Posição de cada entrada e saída na ordem canônica (sem grupo: a da descrição).
pub const X_DR: usize = 0;
pub const X_VR: usize = 1;
pub const X_TR: usize = 2;
pub const X_MU: usize = 3;
pub const X_ETA: usize = 4;
pub const X_THETA: usize = 5;
pub const X_G: usize = 6;
pub const Y_DR: usize = 0;
pub const Y_DNE: usize = 1;
pub const Y_MARGEM: usize = 2;

/// Dia em que a abertura leu as referências na fonte (`pesquisa/fontes/`).
const ACESSO: &str = "2026-11-27";

pub struct EvitabilidadeV1;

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

fn saida(chave: &str, simbolo: &str, rotulo: &str, papel: PapelSaida, frase: &str) -> DescricaoSaida {
    DescricaoSaida {
        chave: chave.into(),
        simbolo: simbolo.into(),
        rotulo: rotulo.into(),
        grandeza: Grandeza::Comprimento,
        unidade: Unidade::M,
        papel,
        natureza: NaturezaSaida::Estimativa,
        frase: frase.into(),
        grupo: None,
    }
}

impl Modelo for EvitabilidadeV1 {
    fn descricao(&self) -> DescricaoModelo {
        use TipoProcedencia::{Biblioteca, Croqui, Informado, Padrao, Video};
        DescricaoModelo {
            id: ID.into(),
            versao: 1,
            pergunta: PERGUNTA.into(),
            titulo: "Evitabilidade · DR × DNE".into(),
            formula: "Δ = D_R − D_NE; D_NE = v_reg·t_PR + v_reg²/(2·a); a = g·(μ·η·cos θ + sen θ)".into(),
            formula_typst: r#"Delta = D_R - D_"NE" \ D_"NE" = v_"reg" t_"PR" + v_"reg"^2 / (2 a) \ a = g (mu eta cos theta + op("sen") theta)"#.into(),
            entradas: vec![
                entrada(
                    "dr",
                    "D_R",
                    "Distância retroagida",
                    Grandeza::Comprimento,
                    &[Unidade::M],
                    dominio(0.0, 1000.0, true),
                    None,
                    &[],
                    &[Croqui, Video, Informado],
                    IncertezaEsperada::Sempre,
                ),
                entrada(
                    "v_reg",
                    "v_reg",
                    "Velocidade regulamentar",
                    Grandeza::Velocidade,
                    &[Unidade::KmH, Unidade::MS],
                    dominio(0.0, 100.0, true),
                    None,
                    &[],
                    &[Informado],
                    IncertezaEsperada::Nunca,
                ),
                entrada(
                    "t_pr",
                    "t_PR",
                    "Tempo de percepção-reação",
                    Grandeza::Tempo,
                    &[Unidade::S],
                    dominio(0.0, 10.0, true),
                    None,
                    &[BIB_TPR],
                    &[Biblioteca, Informado],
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
                saida("dr", "D_R", "Distância retroagida", PapelSaida::Intermediaria, "a distância retroagida"),
                saida("dne", "D_NE", "Distância de não escapada", PapelSaida::Intermediaria, "a distância de não escapada"),
                saida(
                    "margem",
                    "Δ",
                    "Margem (DR − DNE)",
                    PapelSaida::Principal,
                    "a margem de parada, distância retroagida menos distância de não escapada",
                ),
            ],
            referencias: vec![
                FonteBibliografica {
                    autores: "Silva, I. N. L.; Fernandes, É.".into(),
                    ano: 2026,
                    titulo: "Estudo da causa determinante em acidentes de trânsito envolvendo atropelamentos: excesso de velocidade".into(),
                    veiculo: "SciELO Preprints, versão 1 (preprint, sem revisão por pares)".into(),
                    local: "Seção 2.2: eq. (2) e a definição da distância retroagida no texto; seções 4.2 e 4.3 (resultados)".into(),
                    doi: Some("10.1590/SciELOPreprints.16638".into()),
                    url: Some("https://preprints.scielo.org/index.php/scielo/preprint/view/16638".into()),
                    acesso: Acesso::Aberto,
                    acessado_em: Some(ACESSO.into()),
                },
                FonteBibliografica {
                    autores: "Fambro, D. B.; Fitzpatrick, K.; Koppa, R. J.".into(),
                    ano: 1997,
                    titulo: "Determination of Stopping Sight Distances".into(),
                    veiculo: "NCHRP Report 400, Transportation Research Board, National Research Council".into(),
                    local: "p. 2 (equação da distância de parada) e p. 9 (distância de reação e de frenagem); Tabela 57, p. 74".into(),
                    doi: None,
                    url: Some("https://onlinepubs.trb.org/onlinepubs/nchrp/nchrp_rpt_400.pdf".into()),
                    acesso: Acesso::Aberto,
                    acessado_em: Some(ACESSO.into()),
                },
                FonteBibliografica {
                    autores: "Gurgel, W. P.; Gomes, L. M.; Ferreira, F. C. L.; Gester, R. M.".into(),
                    ano: 2015,
                    titulo: "Cálculo de velocidades em acidentes de trânsito: um software para investigação em física forense".into(),
                    veiculo: "Revista Brasileira de Ensino de Física, v. 37, n. 4, 4305".into(),
                    local: "Eq. (10) (desaceleração em rampa); a fonte não traz o fator η".into(),
                    doi: Some("10.1590/S1806-11173741966".into()),
                    url: Some("https://repositorio.ufpa.br/bitstream/2011/7209/1/Artigo_CalculoVelocidadesAcidentes.pdf".into()),
                    acesso: Acesso::Aberto,
                    acessado_em: Some("2026-11-25".into()),
                },
            ],
            conclusao: TipoConclusao::Evitabilidade,
        }
    }

    /// `y[Y_DR] = DR`, `y[Y_DNE] = DNE`, `y[Y_MARGEM] = DR − DNE` (sem grupo: as posições são as constantes `X_*`).
    fn avaliar(&self, _forma: &Forma, x: &[f64], y: &mut [f64]) -> Result<(), Falha> {
        let c = conta(x)?;
        y[Y_DR] = x[X_DR];
        y[Y_DNE] = c.dne;
        y[Y_MARGEM] = c.margem;
        Ok(())
    }

    /// Sempre os cinco passos de (c): a desaceleração, d_PR, d_f, D_NE e a margem (a DR é a entrada).
    fn memoria(&self, _forma: &Forma, x: &[f64], casas: &[i32]) -> Result<Vec<PassoMemoria>, Falha> {
        let c = conta(x)?;
        if ![c.a, c.d_pr, c.d_f, c.dne, c.margem].iter().all(|v| v.is_finite()) {
            return Err(Falha(falha::NAO_FINITO));
        }
        let m = formato::memoria;
        // CONTRATO: fecho da F2 (pendência 2, P-F2-7): o d_f com cinco significativos (o v_reg impresso com seis entra
        // ao quadrado e o refeito passava a até 6 unidades da sexta casa); a D_NE não passa das casas dos operandos
        // impressos, e a margem herda esse teto (abaixo). a, d_f, D_NE e Δ fecham a ±1 na última casa impressa; o d_PR
        // segue a D-R da F0 (até 2 unidades da sexta casa).
        let casas_df = formato::casas_significativas(c.d_f, 5);
        let casas_dne = formato::casas_significativas(c.dne, 6).min(formato::casas_significativas(c.d_pr, 6)).min(casas_df);
        let aparado = |x: f64, casas: i32| {
            let t = formato::arredondar(x, casas);
            if t.contains(',') { t.trim_end_matches('0').trim_end_matches(',').to_string() } else { t }
        };
        // o resultado de um passo e a substituição dele no seguinte são o mesmo texto
        let (a_t, dpr_t, df_t, dne_t) = (m(c.a), m(c.d_pr), aparado(c.d_f, casas_df), aparado(c.dne, casas_dne));
        let graus = formato::com_unidade(&m(grandeza::de_si(Unidade::Grau, x[X_THETA])), Unidade::Grau);
        let (g, mu, eta) = (fator(m(x[X_G])), fator(m(x[X_MU])), fator(m(x[X_ETA])));
        let (v, t, dr) = (fator(m(x[X_VR])), fator(m(x[X_TR])), fator(m(x[X_DR])));
        let metros = |t: &str| formato::com_unidade(t, Unidade::M);
        let a_res = formato::com_unidade(&a_t, Unidade::MS2);
        // CONTRATO: o último passo com `casas[Y_MARGEM]` (D-R), mas sem passar das casas de seis significativos da D_R e
        // da D_NE impressas: com a margem perto de zero, as casas do destaque passariam delas e "33,33 − 33,323" daria
        // "0,006994", que a calculadora não refaz. Aí a memória mostra o mesmo número com menos casas ("0,0070").
        let casas_m = casas[Y_MARGEM].min(casas_dne).min(formato::casas_significativas(x[X_DR], 6));
        // CONTRATO: VF-1 (verificação final): margem negativa que arredonda a zero leva o sinal ("−0,000 m"); sem ele a
        // memória dizia margem nula ao lado de "Não pararia antes do impacto". Na calculadora, −0,000 = 0,000: fecha igual.
        let margem_t = formato::arredondar(c.margem, casas_m);
        let margem_t = if c.margem < 0.0 && !margem_t.starts_with(formato::MENOS) { format!("{}{margem_t}", formato::MENOS) } else { margem_t };
        let margem_res = metros(&margem_t);
        let saidas = self.descricao().saidas;
        let passo = |simbolo: &str, descricao: &str, expressao: &str, substituido: String, resultado: &str, typst: String| PassoMemoria {
            simbolo: simbolo.to_string(),
            descricao: descricao.to_string(),
            expressao: expressao.to_string(),
            substituido,
            resultado: resultado.to_string(),
            typst: format!("{} = {typst}", simbolo_no_item(simbolo, None).1),
        };
        Ok(vec![
            passo(
                "a",
                "Desaceleração",
                "a = g·(μ·η·cos θ + sen θ)",
                format!("a = {g} × ({mu} × {eta} × cos({graus}) + sen({graus}))"),
                &a_res,
                format!(
                    r#"g (mu eta cos theta + op("sen") theta) = {} times ({} times {} times cos("{graus}") + op("sen")("{graus}")) = "{a_res}""#,
                    typst(&g),
                    typst(&mu),
                    typst(&eta)
                ),
            ),
            passo(
                "d_PR",
                "Distância percorrida no tempo de percepção-reação",
                "d_PR = v_reg·t_PR",
                format!("d_PR = {v} × {t}"),
                &metros(&dpr_t),
                format!(r#"v_"reg" t_"PR" = {} times {} = "{}""#, typst(&v), typst(&t), metros(&dpr_t)),
            ),
            passo(
                "d_f",
                "Distância de frenagem até parar",
                "d_f = v_reg²/(2·a)",
                format!("d_f = {v}²/(2 × {a_t})"),
                &metros(&df_t),
                format!(r#"v_"reg"^2 / (2 a) = {}^2 / (2 times "{a_t}") = "{}""#, typst(&v), metros(&df_t)),
            ),
            passo(
                &saidas[Y_DNE].simbolo,
                &saidas[Y_DNE].rotulo,
                "D_NE = d_PR + d_f",
                format!("D_NE = {dpr_t} + {df_t}"),
                &metros(&dne_t),
                format!(r#"d_"PR" + d_f = "{dpr_t}" + "{df_t}" = "{}""#, metros(&dne_t)),
            ),
            passo(
                &saidas[Y_MARGEM].simbolo,
                &saidas[Y_MARGEM].rotulo,
                "Δ = D_R − D_NE",
                format!("Δ = {dr} − {dne_t}"),
                &margem_res,
                format!(r#"D_R - D_"NE" = {} - "{dne_t}" = "{margem_res}""#, typst(&dr)),
            ),
        ])
    }

    /// As duas ressalvas, sempre, na ordem do catálogo. Sem `eta_sem_referencia`: a fonte do modelo tem η.
    fn avisos(&self, _forma: &Forma, _ctx: &ContextoAvisos) -> Vec<Aviso> {
        vec![avisos::aviso(codigo::PERCEPCAO_NO_MESMO_PONTO), avisos::aviso(codigo::SO_PARADA_ANTES_DO_IMPACTO)]
    }
}

/// Os números da conta, em SI, na ordem das operações de (c).
#[derive(Debug, Clone, Copy)]
pub(crate) struct Conta {
    // só os testes leem `f` (bits iguais aos da frenagem); sem isto o build de release avisa
    #[cfg_attr(not(test), allow(dead_code))]
    pub f: f64,
    pub a: f64,
    pub d_pr: f64,
    pub d_f: f64,
    pub dne: f64,
    pub margem: f64,
}

/// A conta de `avaliar`, da esquerda para a direita; `f` é a mesma expressão de `frenagem` (bits iguais).
pub(crate) fn conta(x: &[f64]) -> Result<Conta, Falha> {
    let f = x[X_MU] * x[X_ETA] * mat::cos(x[X_THETA]) + mat::sen(x[X_THETA]);
    if f <= ARRASTO_MIN {
        return Err(Falha(falha::ARRASTO_NAO_POSITIVO));
    }
    let a = x[X_G] * f;
    let d_pr = x[X_VR] * x[X_TR];
    let d_f = x[X_VR] * x[X_VR] / (2.0 * a);
    let dne = d_pr + d_f;
    Ok(Conta { f, a, d_pr, d_f, dne, margem: x[X_DR] - dne })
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
