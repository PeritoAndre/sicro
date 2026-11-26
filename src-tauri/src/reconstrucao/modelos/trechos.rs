//! Velocidade por vários trechos de frenagem ou de arrasto (contrato-f1, (e)):
//! `v = √(v_f² + 2·g·Σ dₖ·fₖ)`, com `fₖ = μₖ·ηₖ·cos θₖ + sen θₖ` no trecho de frenagem e `fₖ = f_a,ₖ·cos θₖ + sen θₖ`
//! no de arrasto; θ com sinal (aclive positivo). Gurgel et al. 2015 (RBEF 37(4):4305): Eq. (16) (vários
//! trechos, soma das energias), Eqs. (11)/(12) e (15) (rampa), Fig. 5 (caso de dois trechos); Peck, Focha e Gloekler
//! 2014 (fator de arrasto de motocicleta deitada, mesma equação). A conta corre do último trecho ao primeiro:
//! `s = v_f²; sₖ = sₖ₊₁ + 2·g·dₖ·fₖ; vₖ = √sₖ`. Descrição pronta (abertura); `avaliar`, `memoria` e `avisos`: pacote M1.

use std::f64::consts::FRAC_PI_6;

use crate::models::reconstrucao::{
    Acesso, Aviso, DescricaoEntrada, DescricaoGrupo, DescricaoModelo, DescricaoSaida, Distribuicao, Dominio, FonteBibliografica, Grandeza,
    IncertezaEsperada, NaturezaSaida, PapelSaida, PassoMemoria, TipoConclusao, TipoDeItem, TipoProcedencia, Unidade, ValorPadrao,
};

use crate::reconstrucao::modelo::{ContextoAvisos, Falha, Forma, Modelo};

use super::frenagem::{BIB_ATRITO, BIB_GRAVIDADE};

pub const ID: &str = "velocidade_trechos";
pub const GRUPO: &str = "trecho";
pub const TIPO_FRENAGEM: &str = "frenagem";
pub const TIPO_ARRASTO: &str = "arrasto";
/// Grandeza da biblioteca que abastece o fator de arrasto direto.
pub const BIB_ARRASTO_MOTOCICLETA: &str = "arrasto_motocicleta";
/// Teto de trechos num cálculo (`DescricaoGrupo.max`).
pub const TRECHOS_MAX: u32 = 6;

/// Entradas fora de grupo na ordem canônica (vêm antes dos trechos).
pub const X_VF: usize = 0;
pub const X_G: usize = 1;
/// Primeira entrada do trecho 1 na ordem canônica.
pub const X_TRECHOS: usize = 2;
/// Saídas: a principal e, a partir de `Y_TRECHOS`, a velocidade no início de cada trecho.
pub const Y_V: usize = 0;
pub const Y_TRECHOS: usize = 1;

/// Trecho de fator de arrasto abaixo disto (m) dá o aviso `arrasto_curto`. Limiar de projeto (o mesmo da marca curta).
pub const ARRASTO_CURTO_M: f64 = 5.0;
/// Oração da conclusão quando `v_f` fica no padrão (0).
pub const PREMISSA_REPOUSO: &str = "admitida velocidade nula no fim do último trecho";
/// Dia em que a abertura da F1 leu as referências do modelo na fonte (`pesquisa/fontes/`).
const ACESSO: &str = "2026-11-26";

pub struct TrechosV1;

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
    grupo: Option<&str>,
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
        grupo: grupo.map(str::to_string),
    }
}

impl Modelo for TrechosV1 {
    fn descricao(&self) -> DescricaoModelo {
        use TipoProcedencia::{Biblioteca, Calculo, Croqui, Informado, Padrao, Video};
        let t = Some(GRUPO);
        DescricaoModelo {
            id: ID.into(),
            versao: 1,
            pergunta: "velocidade".into(),
            titulo: "Frenagem e arrasto · trechos".into(),
            formula: "v = √(v_f² + 2·g·Σ dₖ·fₖ); fₖ = μₖ·ηₖ·cos θₖ + sen θₖ (frenagem); fₖ = f_a,ₖ·cos θₖ + sen θₖ (arrasto)".into(),
            formula_typst: r#"v = sqrt(v_f^2 + 2 g sum_k d_k f_k) \ f_k = mu_k eta_k cos theta_k + op("sen") theta_k quad "(frenagem)" \ f_k = f_(a,k) cos theta_k + op("sen") theta_k quad "(arrasto)""#.into(),
            entradas: vec![
                entrada("d", "d", "Distância", Grandeza::Comprimento, &[Unidade::M], dominio(0.0, 1000.0, true), None, &[], &[Croqui, Video, Informado], IncertezaEsperada::Sempre, t),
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
                    t,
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
                    t,
                ),
                entrada(
                    "fa",
                    "f_a",
                    "Fator de arrasto",
                    Grandeza::Coeficiente,
                    &[Unidade::Adim],
                    dominio(0.0, 2.0, true),
                    None,
                    &[BIB_ARRASTO_MOTOCICLETA],
                    &[Biblioteca, Informado],
                    IncertezaEsperada::Sempre,
                    t,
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
                    t,
                ),
                DescricaoEntrada {
                    premissa: Some(PREMISSA_REPOUSO.into()),
                    ..entrada(
                        "v_f",
                        "v_f",
                        "Velocidade no fim do último trecho",
                        Grandeza::Velocidade,
                        &[Unidade::KmH, Unidade::MS],
                        dominio(0.0, 100.0, false),
                        fixo(0.0, Unidade::KmH),
                        &[],
                        &[Padrao, Video, Calculo, Informado],
                        IncertezaEsperada::ForaDoPadrao,
                        None,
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
                    None,
                ),
            ],
            grupos: vec![DescricaoGrupo {
                chave: GRUPO.into(),
                rotulo: "Trecho".into(),
                min: 1,
                max: TRECHOS_MAX,
                tipos: vec![
                    TipoDeItem { chave: TIPO_FRENAGEM.into(), rotulo: "Frenagem".into(), entradas: ["d", "mu", "eta", "theta"].map(String::from).to_vec() },
                    TipoDeItem { chave: TIPO_ARRASTO.into(), rotulo: "Arrasto".into(), entradas: ["d", "fa", "theta"].map(String::from).to_vec() },
                ],
            }],
            saidas: vec![
                DescricaoSaida {
                    chave: "v".into(),
                    simbolo: "v".into(),
                    rotulo: "Velocidade no início do primeiro trecho".into(),
                    grandeza: Grandeza::Velocidade,
                    unidade: Unidade::KmH,
                    papel: PapelSaida::Principal,
                    natureza: NaturezaSaida::Estimativa,
                    frase: "a velocidade do veículo no início do primeiro trecho".into(),
                    grupo: None,
                },
                DescricaoSaida {
                    chave: "v_t".into(),
                    simbolo: "v_t".into(),
                    rotulo: "Velocidade no início do trecho".into(),
                    grandeza: Grandeza::Velocidade,
                    unidade: Unidade::KmH,
                    papel: PapelSaida::Intermediaria,
                    natureza: NaturezaSaida::Estimativa,
                    frase: "a velocidade do veículo no início do trecho".into(),
                    grupo: Some(GRUPO.into()),
                },
            ],
            referencias: vec![
                FonteBibliografica {
                    autores: "Gurgel, W. P.; Gomes, L. M.; Ferreira, F. C. L.; Gester, R. M.".into(),
                    ano: 2015,
                    titulo: "Cálculo de velocidades em acidentes de trânsito: um software para investigação em física forense".into(),
                    veiculo: "Revista Brasileira de Ensino de Física, v. 37, n. 4, 4305".into(),
                    local: "Eqs. (11), (12), (15) e (16); Fig. 5; a fonte não traz o fator η".into(),
                    doi: Some("10.1590/S1806-11173741966".into()),
                    url: Some("https://repositorio.ufpa.br/bitstream/2011/7209/1/Artigo_CalculoVelocidadesAcidentes.pdf".into()),
                    acesso: Acesso::Aberto,
                    acessado_em: Some(ACESSO.into()),
                },
                FonteBibliografica {
                    autores: "Peck, L. R.; Focha, B.; Gloekler, T. L.".into(),
                    ano: 2014,
                    titulo: "Motorcycle Sliding Friction for Accident Investigation".into(),
                    veiculo: "Proceedings of the 10th International Motorcycle Conference, Institut für Zweiradsicherheit (ifz), Forschungshefte Zweiradsicherheit n. 16".into(),
                    local: "p. 69 (fator de arrasto pela velocidade inicial e pela distância de deslizamento)".into(),
                    doi: None,
                    url: Some("https://www.ifz.de/wordpress/wp-content/uploads/2020/10/ifz_Forschungsheft_16.pdf".into()),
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
                    acessado_em: Some("2026-11-25".into()),
                },
            ],
            conclusao: TipoConclusao::ValorComIntervalo,
        }
    }

    // Esqueleto da abertura: o pacote M1 escreve a conta (contrato-f1, (e)); toda entrada se lê por
    // `x[forma.comum(i)]` (coeficiente comum). Sem pânico: toda iteração falha e o cálculo sai recusado pelo motor.
    fn avaliar(&self, _forma: &Forma, _x: &[f64], _y: &mut [f64]) -> Result<(), Falha> {
        Err(Falha("nao_implementado"))
    }

    fn memoria(&self, _forma: &Forma, _x: &[f64], _casas: &[i32]) -> Result<Vec<PassoMemoria>, Falha> {
        Err(Falha("nao_implementado"))
    }

    fn avisos(&self, _forma: &Forma, _ctx: &ContextoAvisos) -> Vec<Aviso> {
        Vec::new()
    }
}
