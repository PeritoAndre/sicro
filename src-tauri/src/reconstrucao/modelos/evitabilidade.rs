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

use crate::reconstrucao::avisos::codigo;
use crate::reconstrucao::modelo::{ContextoAvisos, Falha, Forma, Modelo};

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

    // M2: contrato-f2 (c). Até lá, toda avaliação falha com `nao_implementado` (o cálculo sai inválido, sem pânico).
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
