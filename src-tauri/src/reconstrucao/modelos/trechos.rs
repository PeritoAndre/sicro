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

use crate::reconstrucao::avisos::{self, codigo, falha};
use crate::reconstrucao::modelo::{rotulo_da_saida, simbolo_no_item, ContextoAvisos, Falha, Forma, Modelo};
use crate::reconstrucao::{formato, grandeza, mat};

use super::frenagem::{self, BIB_ATRITO, BIB_GRAVIDADE};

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

    /// `y[Y_V] = v₁`; `y[Y_TRECHOS + k] = v_{k+1}`. Toda entrada se lê por `x[forma.comum(i)]` (coeficiente comum).
    fn avaliar(&self, forma: &Forma, x: &[f64], y: &mut [f64]) -> Result<(), Falha> {
        let c = conta(forma, x)?;
        if y.len() != Y_TRECHOS + c.n {
            return Err(Falha(codigo::ENTRADA_INVALIDA));
        }
        y[Y_V] = c.v[0];
        y[Y_TRECHOS..Y_TRECHOS + c.n].copy_from_slice(&c.v[..c.n]);
        Ok(())
    }

    /// Passos de (e): o fator de cada trecho (1..N), a velocidade no início de cada trecho (N..1, em m/s) e a
    /// conversão de v₁ para km/h. Os números são os da mesma `conta` de `avaliar`.
    fn memoria(&self, forma: &Forma, x: &[f64], casas: &[i32]) -> Result<Vec<PassoMemoria>, Falha> {
        let c = conta(forma, x)?;
        let n = c.n;
        if c.f[..n].iter().chain(&c.v[..n]).any(|z| !z.is_finite()) {
            return Err(Falha(falha::NAO_FINITO));
        }
        let d = self.descricao();
        let simbolo = |chave: &str| d.entradas.iter().find(|e| e.chave == chave).map_or_else(|| chave.to_string(), |e| e.simbolo.clone());
        let no_item = |s: &str, k: usize| simbolo_no_item(s, Some(k as u32));
        let (s_mu, s_eta, s_fa, s_theta, s_d) = (simbolo("mu"), simbolo("eta"), simbolo("fa"), simbolo("theta"), simbolo("d"));
        let (s_vf, s_g) = (simbolo("v_f"), simbolo("g"));
        let grupo = d.grupos.iter().find(|g| g.chave == GRUPO).map_or("Trecho", |g| g.rotulo.as_str());
        let m = formato::memoria;
        let ler = |i: usize| x[forma.comum(i)];
        // o resultado de um passo e a substituição dele no seguinte são o mesmo texto
        let f_t: Vec<String> = c.f[..n].iter().map(|f| m(*f)).collect();
        let v_t: Vec<String> = c.v[..n].iter().map(|v| m(*v)).collect();
        let passo = |simbolo: String, descricao: String, expressao: String, substituido: String, resultado: String, typst: String| PassoMemoria {
            simbolo,
            descricao,
            expressao,
            substituido,
            resultado,
            typst,
        };
        let mut passos = Vec::with_capacity(2 * n + 1);
        for k in 0..n {
            let t = &c.trechos[k];
            let (f, f_ty) = no_item("f", k);
            let (th, th_ty) = no_item(&s_theta, k);
            let graus = formato::com_unidade(&m(grandeza::de_si(Unidade::Grau, ler(t.theta))), Unidade::Grau);
            let fim = format!(r#"cos("{graus}") + op("sen")("{graus}") = "{}""#, f_t[k]);
            let descricao = format!("Fator de arrasto efetivo · {grupo} {}", k + 1);
            let (expressao, substituido, typst) = if t.arrasto {
                let (fa, fa_ty) = no_item(&s_fa, k);
                let v_fa = m(ler(t.coef));
                (
                    format!("{f} = {fa}·cos {th} + sen {th}"),
                    format!("{f} = {v_fa} × cos({graus}) + sen({graus})"),
                    format!(r#"{f_ty} = {fa_ty} cos {th_ty} + op("sen") {th_ty} = {} times {fim}"#, typst(&v_fa)),
                )
            } else {
                let ((mu, mu_ty), (eta, eta_ty)) = (no_item(&s_mu, k), no_item(&s_eta, k));
                let (v_mu, v_eta) = (m(ler(t.coef)), fator(m(ler(t.eta))));
                (
                    format!("{f} = {mu}·{eta}·cos {th} + sen {th}"),
                    format!("{f} = {v_mu} × {v_eta} × cos({graus}) + sen({graus})"),
                    format!(r#"{f_ty} = {mu_ty} {eta_ty} cos {th_ty} + op("sen") {th_ty} = {} times {} times {fim}"#, typst(&v_mu), typst(&v_eta)),
                )
            };
            passos.push(passo(f, descricao, expressao, substituido, f_t[k].clone(), typst));
        }
        let (vf, g) = (fator(m(ler(X_VF))), fator(m(ler(X_G))));
        for k in (0..n).rev() {
            let t = &c.trechos[k];
            let ((v, v_ty), (dk, dk_ty), (f, f_ty)) = (no_item("v", k), no_item(&s_d, k), no_item("f", k));
            let dv = fator(m(ler(t.d)));
            // de onde parte o trecho: v_f no último; a velocidade no início do seguinte nos outros
            let (antes, antes_ty, antes_v) = if k + 1 == n {
                (s_vf.clone(), s_vf.clone(), vf.clone())
            } else {
                let (s, s_ty) = no_item("v", k + 1);
                (s, s_ty, v_t[k + 1].clone())
            };
            let v_ms = formato::com_unidade(&v_t[k], Unidade::MS);
            passos.push(passo(
                v.clone(),
                rotulo_da_saida(&d, "v_t", k as u32),
                format!("{v} = √({antes}² + 2·{s_g}·{dk}·{f})"),
                format!("{v} = √({antes_v}² + 2 × {g} × {dv} × {})", f_t[k]),
                v_ms.clone(),
                format!(
                    r#"{v_ty} = sqrt({antes_ty}^2 + 2 {s_g} {dk_ty} {f_ty}) = sqrt({}^2 + 2 times {} times {} times "{}") = "{v_ms}""#,
                    typst(&antes_v),
                    typst(&g),
                    typst(&dv),
                    f_t[k]
                ),
            ));
        }
        let principal = &d.saidas[Y_V];
        let v1 = no_item("v", 0).0;
        let v_kmh = formato::com_unidade(&formato::arredondar(grandeza::de_si(Unidade::KmH, c.v[0]), casas[Y_V]), Unidade::KmH);
        passos.push(passo(
            principal.simbolo.clone(),
            principal.rotulo.clone(),
            format!("{0} [km/h] = 3,6·{v1} [m/s]", principal.simbolo),
            format!("{} = 3,6 × {}", principal.simbolo, v_t[0]),
            v_kmh.clone(),
            format!(r#"{} = "3,6" times "{}" = "{v_kmh}""#, principal.simbolo, v_t[0]),
        ));
        Ok(passos)
    }

    /// Na ordem do catálogo e, no código, na dos trechos: `marca_curta` (frenagem) e `arrasto_curto` (arrasto) com
    /// a distância central abaixo de 5 m; `energia_antes_da_marca` com o trecho 1 de frenagem; `eta_sem_referencia`
    /// por trecho de frenagem com η fora do padrão; `repouso_no_fim_dos_trechos` com `v_f` no padrão.
    fn avisos(&self, forma: &Forma, ctx: &ContextoAvisos) -> Vec<Aviso> {
        let Ok((trechos, n)) = trechos_da_forma(forma, ctx.centrais.len()) else { return Vec::new() };
        let trechos = &trechos[..n];
        let da_entrada = |c: &str, i: usize| {
            let (chave, item) = &forma.entradas()[i];
            avisos::aviso_da_entrada(c, chave, *item)
        };
        let central = |i: usize| ctx.centrais[forma.comum(i)];
        let mut lista = Vec::new();
        lista.extend(trechos.iter().filter(|t| !t.arrasto && central(t.d) < frenagem::MARCA_CURTA_M).map(|t| da_entrada(codigo::MARCA_CURTA, t.d)));
        lista.extend(trechos.iter().filter(|t| t.arrasto && central(t.d) < ARRASTO_CURTO_M).map(|t| da_entrada(codigo::ARRASTO_CURTO, t.d)));
        if trechos.first().is_some_and(|t| !t.arrasto) {
            lista.push(avisos::aviso(codigo::ENERGIA_ANTES_DA_MARCA));
        }
        lista.extend(trechos.iter().filter(|t| !t.arrasto && !ctx.no_padrao[t.eta]).map(|t| da_entrada(codigo::ETA_SEM_REFERENCIA, t.eta)));
        if ctx.no_padrao[X_VF] {
            lista.push(avisos::aviso(codigo::REPOUSO_NO_FIM_DOS_TRECHOS));
        }
        // a ordem do catálogo; dentro do código, a dos trechos (ordenação estável)
        lista.sort_by_key(|a| avisos::ordem(&a.codigo));
        lista
    }
}

/// Um trecho na ordem canônica: o tipo e a posição de cada entrada dele (`eta` só vale na frenagem).
#[derive(Debug, Clone, Copy, Default)]
struct Trecho {
    arrasto: bool,
    d: usize,
    /// μ na frenagem; f_a no arrasto
    coef: usize,
    eta: usize,
    theta: usize,
}

const MAX: usize = TRECHOS_MAX as usize;

/// Posições de cada trecho a partir de `X_TRECHOS`, pelo tipo de cada item (frenagem: d, μ, η, θ; arrasto: d,
/// f_a, θ; a ordem da descrição). Forma sem tipo, fora de 1..=6 trechos ou que não fecha com `ne` entradas: erro.
fn trechos_da_forma(forma: &Forma, ne: usize) -> Result<([Trecho; MAX], usize), Falha> {
    let n = forma.itens(GRUPO) as usize;
    if n == 0 || n > MAX {
        return Err(Falha(codigo::ENTRADA_INVALIDA));
    }
    let mut lista = [Trecho::default(); MAX];
    let mut pos = X_TRECHOS;
    for (k, t) in lista.iter_mut().enumerate().take(n) {
        *t = match forma.tipo(GRUPO, k as u32) {
            Some(TIPO_FRENAGEM) => Trecho { arrasto: false, d: pos, coef: pos + 1, eta: pos + 2, theta: pos + 3 },
            Some(TIPO_ARRASTO) => Trecho { arrasto: true, d: pos, coef: pos + 1, eta: usize::MAX, theta: pos + 2 },
            _ => return Err(Falha(codigo::ENTRADA_INVALIDA)),
        };
        pos += if t.arrasto { 3 } else { 4 };
    }
    if pos != ne {
        return Err(Falha(codigo::ENTRADA_INVALIDA));
    }
    Ok((lista, n))
}

/// A conta de (e), do último trecho ao primeiro, na ordem das operações do contrato.
struct Conta {
    n: usize,
    trechos: [Trecho; MAX],
    f: [f64; MAX],
    v: [f64; MAX],
}

fn conta(forma: &Forma, x: &[f64]) -> Result<Conta, Falha> {
    let (trechos, n) = trechos_da_forma(forma, x.len())?;
    let ler = |i: usize| x[forma.comum(i)];
    let mut f = [0.0; MAX];
    for k in 0..n {
        let t = &trechos[k];
        let theta = ler(t.theta);
        // frenagem: a mesma expressão de `frenagem_trecho_unico` (bit a bit com um trecho)
        f[k] = if t.arrasto { ler(t.coef) * mat::cos(theta) + mat::sen(theta) } else { ler(t.coef) * ler(t.eta) * mat::cos(theta) + mat::sen(theta) };
        if f[k] <= frenagem::ARRASTO_MIN {
            return Err(Falha(falha::ARRASTO_NAO_POSITIVO));
        }
    }
    let (vf, g) = (ler(X_VF), ler(X_G));
    let mut s = vf * vf;
    let mut v = [0.0; MAX];
    for k in (0..n).rev() {
        s = s + 2.0 * g * ler(trechos[k].d) * f[k];
        v[k] = mat::raiz(s);
    }
    Ok(Conta { n, trechos, f, v })
}

/// Número que entra como fator ou como base de potência: o negativo vai entre parênteses (D-R).
fn fator(texto: String) -> String {
    if texto.starts_with(formato::MENOS) {
        format!("({texto})")
    } else {
        texto
    }
}

/// O número em matemática Typst: entre aspas, por dentro do parêntese.
fn typst(texto: &str) -> String {
    match texto.strip_prefix('(').and_then(|t| t.strip_suffix(')')) {
        Some(dentro) => format!(r#"("{dentro}")"#),
        None => format!(r#""{texto}""#),
    }
}
