//! Relatório de cálculo em PDF: monta os dados do modelo Typst `relatorio_pdf/reconstrucao.typ` a partir do
//! documento. Nenhum número é refeito aqui: os textos vêm do `ResultadoCalculo`, e os poucos que não estão nele
//! (comprimentos do croqui, medida do vídeo) seguem as regras do contrato. O texto do perito entra como dado,
//! nunca como código Typst. Contrato, (i); com trechos, contrato-f1 (j); evitabilidade, contrato-f2 (k) R3; momentum,
//! contrato-f3 (k) R4; guinada e curva, contrato-f4 (k) R5; energia de deformação e ΔV, contrato-f5 (k) R6. Dono: R1 (F0),
//! R2 (F1), R3 (F2), R4 (F3), R5 (F4), R6 (F5).

use std::collections::VecDeque;

use chrono::{DateTime, Utc};
use serde::Serialize;
use serde_json::Value;

use crate::error::Result;
use crate::models::reconstrucao::{
    AutorCalculo, Aviso, CalculoAberto, CalculoDoc, Ciencia, DescricaoEntrada, DescricaoModelo, Distribuicao, EntradaResumo, EntradaVinculada,
    EstadoCalculo, EstadoVirada, FonteBibliografica, Histograma, MedidaCroqui, Nivel, NivelConferencia, Operador, OrigemIntervalo,
    PapelSaida, PontoDeVirada, ProcCalculo, ProcCroqui, ProcVideo, Procedencia, ResultadoSaida, SituacaoOrigem, TipoConclusao, TipoMedidaVideo, TipoObjetoCroqui,
    Unidade, ESQUEMA,
};
use crate::relatorio_pdf::{self, Entrada, Saida};

use super::avisos::{self, codigo};
use super::modelo::{self as m, Forma};
use super::{calculo, conclusao, formato, grandeza, medida, modelos};

/// Contrato dos dados que o modelo Typst lê (`dados.json`).
pub const ESQUEMA_RELATORIO: &str = "sicro.relatorio_reconstrucao/1";

/// Retrato do caso (os campos do relatório do júri).
#[derive(Debug, Clone, Default, Serialize, PartialEq)]
pub struct CasoCalculo {
    pub numero: String,
    pub referencia: String,
    pub orgao: String,
    pub requisitante: String,
}

/// Quem assina e com qual programa.
#[derive(Debug, Clone, Default, Serialize, PartialEq)]
pub struct Identificacao {
    pub perito: AutorCalculo,
    pub caso: CasoCalculo,
    pub sicro_versao: String,
    pub sicro_commit: String,
}

/// Uma entrada no PDF (contrato, (i)): tudo texto pronto.
#[derive(Debug, Serialize)]
struct Linha {
    /// "Trecho k · <tipo>" na primeira linha de cada item de grupo (contrato-f1 (j)); `None` no resto
    cabecalho: Option<String>,
    rotulo: String,
    /// matemática Typst (escrita pelo modelo); `simbolo_texto` é o texto alternativo
    simbolo: String,
    simbolo_texto: String,
    valor: String,
    incerteza_padrao: String,
    /// `EntradaResumo.faixa` como veio (a encadeada: P2,5–P97,5 da origem); emenda do fecho.
    faixa: String,
    distribuicao: String,
    procedencia: String,
    fonte: String,
    /// Entrada de biblioteca: a condição e a observação da fonte, da cópia gravada no documento (fecho F1, item 1);
    /// vazias no resto (a linha não aparece e o PDF fica com os bytes de antes)
    condicao: String,
    observacao: String,
    estado: String,
    ressalvas: Vec<String>,
}

/// Subtabela de um cálculo de origem; `nivel` 1 = origem direta.
#[derive(Debug, Serialize)]
struct OrigemPdf {
    nivel: u32,
    titulo: String,
    revisao: String,
    saida: String,
    entradas: Vec<Linha>,
}

#[derive(Debug, Serialize)]
struct AvisoPdf {
    nivel: &'static str,
    texto: String,
    entrada: Option<String>,
    origem: Option<String>,
    ciente_em: Option<String>,
}

/// Números de uma saída, como vieram (`Numero.t`); `unidade` vai no título da tabela.
#[derive(Debug, Serialize)]
struct SaidaPdf {
    rotulo: String,
    /// só nas distâncias da evitabilidade (D_R, D_NE, os da memória); nas outras não vai ao `dados.json`
    #[serde(skip_serializing_if = "Option::is_none")]
    simbolo: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    simbolo_texto: Option<String>,
    unidade: &'static str,
    principal: bool,
    central: String,
    media: String,
    desvio: String,
    mediana: String,
    minimo: String,
    maximo: String,
    p2_5: String,
    p5: String,
    p25: String,
    p75: String,
    p95: String,
    p97_5: String,
}

/// Uma saída de grupo (`v_t`), uma linha por item, com o rótulo de `modelo::rotulo_da_saida`.
#[derive(Debug, Serialize)]
struct GrupoDeSaidasPdf {
    rotulo: String,
    unidade: &'static str,
    linhas: Vec<SaidaPdf>,
}

/// Marca no histograma; `pos` = fração da largura (regra de três sobre `v`, a geometria que o Typst não faz).
#[derive(Debug, Serialize)]
struct MarcaPdf {
    rotulo: String,
    texto: String,
    pos: f64,
    limite: bool,
}

#[derive(Debug, Serialize)]
struct HistogramaPdf {
    contagens: Vec<u32>,
    minimo: String,
    maximo: String,
    marcas: Vec<MarcaPdf>,
}

#[derive(Debug, Serialize)]
struct BalancoPdf {
    rotulo: String,
    simbolo: String,
    simbolo_texto: String,
    incerteza: String,
    sensibilidade: String,
    contribuicao: String,
    fracao: String,
}

#[derive(Debug, Serialize)]
struct GumPdf {
    incerteza: String,
    minimo: String,
    maximo: String,
}

#[derive(Debug, Serialize)]
struct LinhaVirada {
    rotulo: String,
    simbolo: String,
    simbolo_texto: String,
    faixa: String,
    vira: String,
}

#[derive(Debug, Serialize)]
struct ViradaPdf {
    condicao: String,
    /// cabeçalho da coluna do valor: só na evitabilidade ("Vira", com "acima de X"); nas outras, "Vira em"
    #[serde(skip_serializing_if = "Option::is_none")]
    coluna: Option<&'static str>,
    linhas: Vec<LinhaVirada>,
}

/// Seção 1 da evitabilidade, no lugar do destaque (contrato-f2 (k) R3): o lado (`calculo::lado_da_resposta`),
/// a probabilidade do critério e a margem.
#[derive(Debug, Serialize)]
struct RespostaPdf {
    lado: &'static str,
    linhas: Vec<String>,
}

/// Rótulos do lado, os de `rotulos.EVITABILIDADE` (tela e PDF dizem o mesmo; nunca "inevitável").
fn rotulo_do_lado(l: calculo::LadoEvitabilidade) -> &'static str {
    match l {
        calculo::LadoEvitabilidade::Para => "Pararia antes do impacto",
        calculo::LadoEvitabilidade::NaoPara => "Não pararia antes do impacto",
        calculo::LadoEvitabilidade::Indefinido => "Inconclusivo",
    }
}

/// Lado da virada pelo central da entrada (a regra de `documento.ladoDaVirada`): "acima"/"abaixo"; igual ou sem
/// valor, nenhum.
fn lado_da_virada(v: &PontoDeVirada, resumo: Option<&EntradaResumo>) -> Option<&'static str> {
    let (x, c) = (v.valor.as_ref()?.v, resumo?.central.v);
    (x != c).then_some(if x > c { "acima de" } else { "abaixo de" })
}

/// F3: o bloco de uma saída principal do momentum (seção 1 e seção 5): tabela, intervalo, histograma, balanço e GUM
/// dela, como os da F0.
#[derive(Debug, Serialize)]
struct PrincipalPdf {
    saida: SaidaPdf,
    /// seção 1: "Velocidade no impacto · Veículo 1: c, intervalo de abrangência de 95 % de lo a hi" (sem incerteza: "…: c")
    linha: String,
    intervalo: String,
    histograma: Option<HistogramaPdf>,
    balanco: Vec<BalancoPdf>,
    gum: Option<GumPdf>,
}

#[derive(Debug, Serialize)]
struct LinhaVeiculoPdf {
    veiculo: String,
    dv: String,
    pdof: String,
}

/// "Por veículo" (ΔV e PDOF) e a energia (contrato-f3 (h)).
#[derive(Debug, Serialize)]
struct PorVeiculoPdf {
    linhas: Vec<LinhaVeiculoPdf>,
    energia: Option<String>,
}

/// Direções informadas (centrais do cenário base), em graus, para a figura da seção 2 (contrato-f3 (k)).
#[derive(Debug, Serialize)]
struct DirecoesPdf {
    theta_2: f64,
    phi_1: f64,
    phi_2: f64,
    /// ângulos (graus) dos rótulos "1"/"2" na ponta de fora de cada seta: aproximação 1, aproximação 2, saída 1, saída 2
    rotulos: [f64; 4],
}

/// Separação mínima (graus) entre dois rótulos da figura de direções.
const SEPARACAO_ROTULOS: f64 = 20.0;

/// Afasta os rótulos que ficariam a menos de `SEPARACAO_ROTULOS` sem trocar a ordem deles em volta do centro (um "2"
/// nunca cai entre a seta e o rótulo do veículo 1): blocos de rótulos próximos, espaçados da separação e centrados na
/// média das pontas do bloco (o mesmo da tela, `sai/Direcoes.tsx`). Só posição de texto; a seta não muda.
fn rotulos_afastados(fora: [f64; 4]) -> [f64; 4] {
    const N: usize = 4;
    let norm = fora.map(|a| a.rem_euclid(360.0));
    let mut ordem: Vec<usize> = (0..N).collect();
    ordem.sort_by(|&i, &j| norm[i].total_cmp(&norm[j]).then(i.cmp(&j)));
    // começa depois do maior vão: a sequência fica crescente sem dar a volta
    let (mut inicio, mut maior) = (0, -1.0);
    for k in 0..N {
        let vao = (norm[ordem[(k + 1) % N]] - norm[ordem[k]]).rem_euclid(360.0);
        if vao > maior {
            (inicio, maior) = ((k + 1) % N, vao);
        }
    }
    let seq: Vec<usize> = (0..N).map(|k| ordem[(inicio + k) % N]).collect();
    let alvo: Vec<f64> = seq.iter().enumerate().map(|(k, &i)| norm[i] + if k > 0 && norm[i] < norm[seq[0]] { 360.0 } else { 0.0 }).collect();
    // bloco: (primeiro, quantos, soma dos alvos)
    let pos = |b: (usize, usize, f64), m: usize| b.2 / b.1 as f64 + (m as f64 - (b.1 as f64 - 1.0) / 2.0) * SEPARACAO_ROTULOS;
    let mut blocos: Vec<(usize, usize, f64)> = Vec::new();
    for (idx, &v) in alvo.iter().enumerate() {
        blocos.push((idx, 1, v));
        while let [.., a, b] = blocos[..] {
            if pos(b, 0) - pos(a, a.1 - 1) >= SEPARACAO_ROTULOS - 1e-9 {
                break;
            }
            blocos.truncate(blocos.len() - 2);
            blocos.push((a.0, a.1 + b.1, a.2 + b.2));
        }
    }
    let mut saida = fora;
    for b in &blocos {
        for m in 0..b.1 {
            saida[seq[b.0 + m]] = pos(*b, m);
        }
    }
    saida
}

/// "c, intervalo de lo a hi" (sem incerteza, só "c").
fn central_e_intervalo(s: &ResultadoSaida, abrangencia: bool) -> String {
    let c = formato::com_unidade(&s.central.t, s.unidade);
    if s.desvio.v > 0.0 {
        let de = if abrangencia { "intervalo de abrangência de 95 %" } else { "intervalo" };
        format!("{c}, {de} de {} a {}", formato::com_unidade(&s.percentis.p2_5.t, s.unidade), formato::com_unidade(&s.percentis.p97_5.t, s.unidade))
    } else {
        c
    }
}

#[derive(Debug, Serialize)]
struct FalhaPdf {
    texto: String,
    n: String,
}

#[derive(Debug, Serialize)]
struct PassoPdf {
    descricao: String,
    expressao: String,
    typst: String,
    alt: String,
}

#[derive(Debug, Serialize)]
struct EquacaoPdf {
    typst: String,
    alt: String,
}

/// Pergunta do modelo: o texto de `rotulos.PERGUNTA` (tela e PDF dizem o mesmo).
fn pergunta(codigo: &str) -> &str {
    match codigo {
        "velocidade" => "Qual era a velocidade?",
        "evitavel" => "Seria evitável no limite da via?",
        // F5 (contrato-f5, (j)): a energia de deformação e o ΔV não respondem "Qual era a velocidade?"
        "severidade" => "Qual foi a severidade do impacto?",
        outro => outro,
    }
}

/// Símbolo sem descrição no modelo (não deveria haver): a chave vai como texto entre aspas, nunca como código.
fn simbolo_cru(chave: &str) -> String {
    format!("\"{}\"", chave.replace('\\', "\\\\").replace('"', "\\\""))
}

fn descricao_da(desc: Option<&DescricaoModelo>, chave: &str) -> Option<DescricaoEntrada> {
    desc.and_then(|m| m.entradas.iter().find(|d| d.chave == chave).cloned())
}

/// Rótulo da entrada no item: fora de grupo, o do modelo; no grupo, "Distância · Trecho 1"; sem modelo, a chave.
fn rotulo_da_entrada(desc: Option<&DescricaoModelo>, chave: &str, item: u32) -> String {
    desc.map_or_else(|| chave.to_string(), |d| m::rotulo_da_entrada(d, chave, item))
}

fn rotulo_da_saida(desc: Option<&DescricaoModelo>, chave: &str, item: u32) -> String {
    desc.map_or_else(|| chave.to_string(), |d| m::rotulo_da_saida(d, chave, item))
}

/// (texto, Typst) do símbolo da entrada no item: no grupo, com o índice (`modelo::simbolo_no_item`); sem descrição,
/// a chave como texto.
fn simbolos(desc: Option<&DescricaoModelo>, chave: &str, item: u32) -> (String, String) {
    match descricao_da(desc, chave) {
        Some(d) => m::simbolo_no_item(&d.simbolo, d.grupo.as_ref().map(|_| item)),
        None => (chave.to_string(), simbolo_cru(chave)),
    }
}

/// A primeira linha de cada item de grupo leva o cabeçalho do item; modelo sem grupo (ou desconhecido), nenhuma.
fn com_cabecalhos<'a>(desc: Option<&DescricaoModelo>, es: &[EntradaVinculada], linhas: impl Iterator<Item = (&'a EntradaVinculada, Linha)>) -> Vec<Linha> {
    let todos = desc.map(|d| cabecalhos(d, es)).unwrap_or_default();
    linhas
        .scan(None, |anterior: &mut Option<(String, u32)>, (e, mut l)| {
            let atual = descricao_da(desc, &e.chave).and_then(|d| d.grupo).map(|g| (g, e.item));
            if atual.is_some() && atual != *anterior {
                let (g, k) = atual.clone().unwrap_or_default();
                l.cabecalho = todos.iter().find(|(x, i, _)| *x == g && *i == k).map(|(_, _, t)| t.clone());
            }
            *anterior = atual;
            Some(l)
        })
        .collect()
}

/// Cabeçalho de cada item de grupo presente no documento: "<grupo> <k> · <tipo>" (tipo pelo `Forma::tipo`, com a
/// regra de `modelo::tipo_do_item`); grupo sem tipos ou forma recusada, "<grupo> <k>".
fn cabecalhos(desc: &DescricaoModelo, es: &[EntradaVinculada]) -> Vec<(String, u32, String)> {
    let grupo_de = |chave: &str| desc.entradas.iter().find(|d| d.chave == chave).and_then(|d| d.grupo.clone());
    let mut itens: Vec<(&str, Vec<usize>)> = Vec::new();
    for g in &desc.grupos {
        // contagem limitada ao teto do grupo: item acima dele não aloca (e a forma recusa)
        let n = es.iter().filter(|e| grupo_de(&e.chave).as_deref() == Some(g.chave.as_str())).map(|e| e.item.saturating_add(1)).max().unwrap_or(0);
        let tipos = (0..n.min(g.max.saturating_add(1)))
            .map(|k| {
                let presentes: Vec<&str> = es.iter().filter(|e| e.item == k && grupo_de(&e.chave).as_deref() == Some(g.chave.as_str())).map(|e| e.chave.as_str()).collect();
                m::tipo_do_item(desc, g, &presentes)
            })
            .collect();
        itens.push((g.chave.as_str(), tipos));
    }
    let forma = Forma::com_tipos(desc, &itens).ok();
    let mut v = Vec::new();
    for (g, tipos) in &itens {
        let grupo = desc.grupos.iter().find(|x| x.chave == *g);
        for k in 0..tipos.len() as u32 {
            let tipo = forma.as_ref().and_then(|f| f.tipo(g, k)).and_then(|t| grupo.and_then(|x| x.tipos.iter().find(|y| y.chave == t)));
            let rotulo = grupo.map_or(*g, |x| x.rotulo.as_str());
            let mut t = tipo.map_or_else(|| format!("{rotulo} {}", k + 1), |t| format!("{rotulo} {} · {}", k + 1, t.rotulo));
            if k == 0 && desc.id == modelos::guinada::ID && *g == modelos::guinada::GRUPO {
                t = format!("{t} · {INICIO_DA_MARCA}");
            }
            v.push((g.to_string(), k, t));
        }
    }
    v
}

/// F4 (contrato-f4 (k), M-F4-15): a estação 1 da guinada é a do início da marca; o texto de `rotulos.ESTACOES.inicio`.
const INICIO_DA_MARCA: &str = "início da marca";

/// F4 (contrato-f4 (k)): o sentido da superelevação junto do valor, pelo sinal do central ("4,0 % (caída para dentro da
/// curva)"); zero, nada. Só na guinada e na curva.
fn sentido_da_superelevacao(modelo: Option<&DescricaoModelo>, chave: &str, central: f64) -> Option<&'static str> {
    let id = modelo?.id.as_str();
    if (id != modelos::guinada::ID && id != modelos::curva::ID) || chave != "e" || central == 0.0 {
        return None;
    }
    Some(if central > 0.0 { "caída para dentro da curva" } else { "caída para fora da curva" })
}

fn eh_f4(modelo: &DescricaoModelo) -> bool {
    modelo.id == modelos::guinada::ID || modelo.id == modelos::curva::ID
}

/// F4 (revisão R5): seção 1 com o nome da saída por extenso e o intervalo ("Velocidade crítica da curva: 98,8 km/h,
/// intervalo de abrangência de 95 % de 95,3 km/h a 102,4 km/h"). O destaque da lista ("crítica 98,8 km/h · …") não
/// diz de quê é a velocidade. F5 (contrato-f5 (k)): o mesmo na energia ("Velocidade equivalente de barreira (EBS): …").
fn destaque_por_extenso(principal: &ResultadoSaida, modelo: &DescricaoModelo) -> String {
    format!("{}: {}", rotulo_da_saida(Some(modelo), &principal.chave, principal.item), central_e_intervalo(principal, true))
}

/// F5 (contrato-f5 (k)): A e B numa unidade que não é a de tela levam o valor em kN/m (kN/m²) entre parênteses
/// ("288,2 lb/in (50,47 kN/m)"). Só as unidades de rigidez, que só a F5 usa.
// CONTRATO: R6-1, (k) fala do lb/in; o N/m (o SI, também aceito na entrada) leva o mesmo parêntese
fn na_unidade_de_tela(u: Unidade, central: f64) -> Option<String> {
    let tela = match u {
        Unidade::LbIn | Unidade::NM => Unidade::KnM,
        Unidade::LbIn2 | Unidade::NM2 => Unidade::KnM2,
        _ => return None,
    };
    let x = grandeza::de_si(tela, grandeza::para_si(u, central));
    Some(formato::com_unidade(&formato::arredondar(x, grandeza::casas(tela)), tela))
}

fn modelo_da_origem(p: &ProcCalculo) -> Option<DescricaoModelo> {
    modelos::achar(&p.modelo_id, p.modelo_versao).map(|m| m.descricao())
}

/// "fixo"; "uniforme de 0,7 a 0,8"; "normal, incerteza-padrão 0,50"; truncada com os parâmetros digitados;
/// "triangular de −3 a −1, mais provável −2"; encadeada. Contrato, (i).
fn texto_da_distribuicao(d: &Distribuicao, resumo: Option<&EntradaResumo>) -> String {
    use formato::curto;
    match d {
        Distribuicao::Fixo { .. } => "fixo".into(),
        Distribuicao::Uniforme { min, max } => format!("uniforme de {} a {}", curto(*min), curto(*max)),
        Distribuicao::Normal { min: None, max: None, .. } => {
            format!("normal, incerteza-padrão {}", resumo.map_or("—", |r| r.incerteza_padrao.t.as_str()))
        }
        Distribuicao::Normal { media, desvio, min, max } => {
            let corte = match (min, max) {
                (Some(a), Some(b)) => format!("truncada de {} a {}", curto(*a), curto(*b)),
                (Some(a), None) => format!("truncada no mínimo {}", curto(*a)),
                (None, _) => format!("truncada no máximo {}", max.map_or_else(String::new, curto)),
            };
            format!("normal de média {} e desvio-padrão {}, {corte}", curto(*media), curto(*desvio))
        }
        Distribuicao::Triangular { min, moda, max } => format!("triangular de {} a {}, mais provável {}", curto(*min), curto(*max), curto(*moda)),
        Distribuicao::Encadeada => "distribuição da saída do cálculo de origem".into(),
    }
}

/// "AAAA-MM-DD" → "DD/MM/AAAA"; outro formato fica como veio.
fn data_de_acesso(s: &str) -> String {
    let p: Vec<&str> = s.split('-').collect();
    if p.len() == 3 && p[0].len() == 4 && p[1].len() == 2 && p[2].len() == 2 && s.chars().all(|c| c.is_ascii_digit() || c == '-') {
        format!("{}/{}/{}", p[2], p[1], p[0])
    } else {
        s.to_string()
    }
}

/// Referência completa: autores, ano, título, veículo, local, DOI ou URL e "Acesso em" quando há.
fn referencia(f: &FonteBibliografica) -> String {
    let ponto = |s: &str| if s.ends_with('.') || s.ends_with('?') { s.to_string() } else { format!("{s}.") };
    let mut r = format!("{} ({}). {} {} {}", f.autores.trim(), f.ano, ponto(f.titulo.trim()), ponto(f.veiculo.trim()), ponto(f.local.trim()));
    if let Some(doi) = f.doi.as_deref().map(str::trim).filter(|x| !x.is_empty()) {
        r.push_str(&format!(" DOI {doi}."));
    }
    if let Some(url) = f.url.as_deref().map(str::trim).filter(|x| !x.is_empty()) {
        r.push_str(&format!(" Disponível em {url}."));
    }
    if let Some(a) = f.acessado_em.as_deref().map(str::trim).filter(|x| !x.is_empty()) {
        r.push_str(&format!(" Acesso em {}.", data_de_acesso(a)));
    }
    r
}

fn texto_da_conferencia(n: NivelConferencia) -> &'static str {
    match n {
        NivelConferencia::PrimariaAberta => "conferido na fonte primária",
        NivelConferencia::SecundariaAberta => "conferido em fonte secundária",
        NivelConferencia::NaoConferida => "não conferido na fonte",
    }
}

/// Linha do croqui: o traçado e, na marca de 4 rodas, o desconto do entre-eixos (ou a falta dele).
fn texto_do_croqui(c: &ProcCroqui) -> String {
    let m2 = |x: f64| formato::arredondar(x, 2);
    let tipo = match c.objeto_tipo {
        TipoObjetoCroqui::Cota => "cota",
        TipoObjetoCroqui::Vestigio => "vestígio",
        TipoObjetoCroqui::Linha => "linha",
    };
    let quatro = c.marcas == Some(4);
    let tracado = m2(c.tracado_m);
    let conta = match &c.medida {
        MedidaCroqui::Tracado if quatro => format!("traçado {tracado} m, sem desconto do entre-eixos"),
        MedidaCroqui::Tracado => format!("traçado {tracado} m"),
        // F4 (contrato-f4, (e) e (m)): só em documento novo; nenhum PDF antigo muda
        MedidaCroqui::Corda | MedidaCroqui::Flecha => {
            let l = medida::distancia_da_copia(c).map_or_else(|_| "—".to_string(), |x| m2(x.distancia_m));
            let corda = medida::corda_e_flecha_px(&c.pontos).map_or_else(|_| "—".to_string(), |(k, _)| m2(k / c.px_por_m));
            if c.medida == MedidaCroqui::Corda {
                format!("corda {l} m (reta entre as pontas do traçado)")
            } else {
                format!("flecha {l} m (ordenada média da corda de {corda} m)")
            }
        }
        MedidaCroqui::Descontado { entre_eixos_m, padrao } => {
            let l = medida::distancia_da_copia(c).map_or_else(|_| "—".to_string(), |x| m2(x.distancia_m));
            let de_quem = if *padrao { "padrão" } else { "informado" };
            format!("traçado {tracado} m {} entre-eixos {} m ({de_quem}) = {l} m", formato::MENOS, m2(*entre_eixos_m))
        }
    };
    format!(
        "croqui {}, {tipo} {}{}: {conta}, lido em {}",
        c.croqui_titulo,
        c.objeto_rotulo,
        if quatro { " (4 marcas)" } else { "" },
        formato::data_hora(c.lido_em)
    )
}

/// Linha do vídeo: o valor e, havendo, o intervalo gravado e o que a conta usou.
fn texto_do_video(v: &ProcVideo) -> String {
    let (nome, u) = match v.medida {
        TipoMedidaVideo::Velocidade => ("velocidade", Unidade::KmH),
        TipoMedidaVideo::Distancia => ("distância", Unidade::M),
    };
    let n = |x: f64| formato::arredondar(x, grandeza::casas(u));
    let hash: String = v.media_hash.chars().take(8).collect();
    let mut s = format!("vídeo, {nome} de {}, mídia {hash}: {}", formato::data_hora(v.criado_em), formato::com_unidade(&n(v.valor), u));
    if let Some(i) = &v.intervalo {
        let origem = match i.origem {
            OrigemIntervalo::MonteCarlo => "Monte Carlo",
            OrigemIntervalo::Regressao => "ajuste",
        };
        s.push_str(&format!(", intervalo de 95 % gravado de {} a {} ({origem})", n(i.min), formato::com_unidade(&n(i.max), u)));
        if medida::intervalo_util(v).is_some() {
            s.push_str("; usado: normal de mesma largura centrada no valor, desvio-padrão = largura/3,92");
        } else if v.valor < i.min || v.valor > i.max {
            s.push_str("; não usado (o valor está fora dele)");
        } else {
            s.push_str("; não usado");
        }
    }
    s
}

fn texto_da_procedencia(e: &EntradaVinculada, desc: Option<&DescricaoEntrada>) -> String {
    match &e.procedencia {
        Procedencia::Padrao => match desc.and_then(|d| d.premissa.as_deref()) {
            Some(p) => format!("padrão do modelo ({p})"),
            None => "padrão do modelo".into(),
        },
        Procedencia::Informado(_) => "informado pelo perito".into(),
        Procedencia::Biblioteca(b) => {
            let por_cima = if e.distribuicao != b.entrada.distribuicao { ", incerteza informada pelo perito" } else { "" };
            format!("biblioteca {}, {}{por_cima}", b.versao, b.entrada.rotulo)
        }
        Procedencia::Croqui(c) => texto_do_croqui(c),
        Procedencia::Video(v) => texto_do_video(v),
        Procedencia::Calculo(p) => {
            format!("cálculo {} (revisão {}), saída {}", p.titulo, p.revisao, rotulo_da_saida(modelo_da_origem(p).as_ref(), &p.saida, p.item))
        }
    }
}

fn texto_da_fonte(e: &EntradaVinculada) -> String {
    match &e.procedencia {
        Procedencia::Informado(p) => p.fonte.clone(),
        Procedencia::Biblioteca(b) => format!("{} ({})", referencia(&b.entrada.fonte), texto_da_conferencia(b.entrada.conferencia)),
        _ => String::new(),
    }
}

/// Estado da origem na emissão (só croqui, vídeo e cálculo; `situacao` = a linha de `CalculoAberto.origens`).
fn texto_do_estado(e: &EntradaVinculada, situacao: Option<SituacaoOrigem>) -> String {
    if !matches!(e.procedencia, Procedencia::Croqui(_) | Procedencia::Video(_) | Procedencia::Calculo(_)) {
        return String::new();
    }
    match situacao {
        Some(SituacaoOrigem::Atual) => "origem conferida na emissão".into(),
        Some(SituacaoOrigem::Desatualizada) => avisos::mensagem(codigo::ORIGEM_DESATUALIZADA).into(),
        Some(SituacaoOrigem::Ausente) => avisos::mensagem(codigo::ORIGEM_AUSENTE).into(),
        None => String::new(),
    }
}

fn linha(e: &EntradaVinculada, resumo: Option<&EntradaResumo>, modelo: Option<&DescricaoModelo>, situacao: Option<SituacaoOrigem>) -> Linha {
    let com = |n: &str, u: Unidade| formato::com_unidade(n, u);
    let fixa = matches!(e.distribuicao, Distribuicao::Fixo { .. });
    let desc = descricao_da(modelo, &e.chave);
    let desc = desc.as_ref();
    let (simbolo_texto, simbolo) = simbolos(modelo, &e.chave, e.item);
    Linha {
        cabecalho: None,
        rotulo: rotulo_da_entrada(modelo, &e.chave, e.item),
        simbolo,
        simbolo_texto,
        valor: resumo.map_or_else(
            || "—".into(),
            |r| match sentido_da_superelevacao(modelo, &e.chave, r.central.v).map(String::from).or_else(|| na_unidade_de_tela(r.unidade, r.central.v)) {
                Some(s) => format!("{} ({s})", com(&r.central.t, r.unidade)),
                None => com(&r.central.t, r.unidade),
            },
        ),
        incerteza_padrao: match resumo {
            Some(r) if !fixa => com(&r.incerteza_padrao.t, r.unidade),
            _ => "—".into(),
        },
        faixa: resumo.map_or_else(|| "—".into(), |r| r.faixa.clone()),
        distribuicao: texto_da_distribuicao(&e.distribuicao, resumo),
        procedencia: texto_da_procedencia(e, desc),
        fonte: texto_da_fonte(e),
        condicao: match &e.procedencia {
            Procedencia::Biblioteca(b) => b.entrada.condicao.iter().map(|c| c.valor.trim()).filter(|v| !v.is_empty()).collect::<Vec<_>>().join("; "),
            _ => String::new(),
        },
        observacao: match &e.procedencia {
            Procedencia::Biblioteca(b) => b.entrada.observacao.trim().to_string(),
            _ => String::new(),
        },
        estado: texto_do_estado(e, situacao),
        ressalvas: match &e.procedencia {
            Procedencia::Video(v) => v.ressalvas.clone(),
            _ => Vec::new(),
        },
    }
}

/// Os cálculos de origem da árvore, por nível (primeiro os diretos), cada um com o nível dele.
fn calculos_de(es: &[EntradaVinculada]) -> Vec<&ProcCalculo> {
    es.iter()
        .filter_map(|e| match &e.procedencia {
            Procedencia::Calculo(p) => Some(p),
            _ => None,
        })
        .collect()
}

fn origens_da_arvore(entradas: &[EntradaVinculada]) -> Vec<(u32, &ProcCalculo)> {
    let de = calculos_de;
    let mut fila: VecDeque<(u32, &ProcCalculo)> = de(entradas).into_iter().map(|p| (1, p)).collect();
    let mut todas = Vec::new();
    while let Some((nivel, p)) = fila.pop_front() {
        fila.extend(de(&p.entradas).into_iter().map(|q| (nivel + 1, q)));
        todas.push((nivel, p));
    }
    todas
}

/// A ciência que cobre o aviso (a mesma regra de `calculo::ciente`), sem olhar a origem.
fn ciencia_de<'a>(a: &Aviso, ciencias: &'a [Ciencia]) -> Option<&'a Ciencia> {
    let sem_origem = Aviso { origem: None, ..a.clone() };
    ciencias.iter().find(|c| calculo::ciente(&sem_origem, std::slice::from_ref(*c)))
}

fn data_da_ciencia(c: &Ciencia) -> String {
    DateTime::parse_from_rfc3339(&c.ciente_em).map_or_else(|_| c.ciente_em.clone(), |d| formato::data_hora(d.with_timezone(&Utc)))
}

fn posto(n: Nivel) -> u8 {
    match n {
        Nivel::Erro => 0,
        Nivel::Pericial => 1,
        Nivel::Aviso => 2,
        Nivel::Ressalva => 3,
    }
}

/// Avisos do PDF: os do próprio cálculo e os de estado da emissão (menos `fora_da_biblioteca`, só de tela), por
/// nível e ordem do catálogo; depois os de origem, como vieram. Ciência: a do documento; nos de origem, a da cópia.
fn avisos_do_pdf(aberto: &CalculoAberto, modelo: &DescricaoModelo, avisos_do_resultado: &[Aviso]) -> Vec<AvisoPdf> {
    let doc = &aberto.doc;
    let arvore = origens_da_arvore(&doc.entradas);
    let mut proprios: Vec<&Aviso> = avisos_do_resultado
        .iter()
        .filter(|a| a.origem.is_none())
        .chain(aberto.avisos.iter().filter(|a| a.codigo != codigo::FORA_DA_BIBLIOTECA && a.origem.is_none()))
        .filter(|a| a.nivel != Nivel::Erro)
        .collect();
    proprios.sort_by_key(|a| (posto(a.nivel), avisos::ordem(&a.codigo)));
    let de_origem = avisos_do_resultado.iter().filter(|a| a.origem.is_some() && a.nivel != Nivel::Erro);
    proprios
        .into_iter()
        .chain(de_origem)
        .map(|a| {
            // `origem` é só o título: com dois cálculos de mesmo título na árvore (o título padrão é o do
            // modelo), vale o que tem a ciência do aviso
            let mesmo_titulo: Vec<&ProcCalculo> = a.origem.as_deref().map_or_else(Vec::new, |t| arvore.iter().filter(|(_, p)| p.titulo == t).map(|(_, p)| *p).collect());
            let (origem, ciencia) = if a.origem.is_none() {
                (None, ciencia_de(a, &doc.ciencias))
            } else {
                mesmo_titulo
                    .iter()
                    .find_map(|p| ciencia_de(a, &p.ciencias).map(|c| (Some(*p), Some(c))))
                    .unwrap_or((mesmo_titulo.first().copied(), None))
            };
            let desc_origem = origem.and_then(modelo_da_origem);
            let desc = if a.origem.is_some() { desc_origem.as_ref() } else { Some(modelo) };
            AvisoPdf {
                nivel: avisos::nome_do_nivel(a.nivel),
                texto: avisos::texto_pdf_no_modelo(&a.codigo, desc.map(|d| d.id.as_str())).to_string(),
                entrada: a.chave.as_deref().map(|k| rotulo_da_entrada(desc, k, a.item.unwrap_or(0))),
                origem: a.origem.clone(),
                ciente_em: if a.nivel == Nivel::Pericial { ciencia.map(data_da_ciencia) } else { None },
            }
        })
        .collect()
}

fn saida_pdf(s: &ResultadoSaida, modelo: &DescricaoModelo, principal: bool) -> SaidaPdf {
    let p = &s.percentis;
    SaidaPdf {
        rotulo: rotulo_da_saida(Some(modelo), &s.chave, s.item),
        simbolo: None,
        simbolo_texto: None,
        unidade: grandeza::simbolo(s.unidade),
        principal,
        central: formato::com_unidade(&s.central.t, s.unidade),
        media: s.media.t.clone(),
        desvio: s.desvio.t.clone(),
        mediana: p.p50.t.clone(),
        minimo: s.minimo.t.clone(),
        maximo: s.maximo.t.clone(),
        p2_5: p.p2_5.t.clone(),
        p5: p.p5.t.clone(),
        p25: p.p25.t.clone(),
        p75: p.p75.t.clone(),
        p95: p.p95.t.clone(),
        p97_5: p.p97_5.t.clone(),
    }
}

/// Fração da largura do histograma em que cai `v`; fora do histograma, nada.
fn posicao(v: f64, h: &Histograma) -> Option<f64> {
    if h.max > h.min {
        let p = (v - h.min) / (h.max - h.min);
        (0.0..=1.0).contains(&p).then_some(p)
    } else {
        (v == h.min).then_some(0.0)
    }
}

fn operador(o: Operador) -> &'static str {
    match o {
        Operador::Maior => "superior a",
        Operador::MaiorIgual => "igual ou superior a",
        Operador::Menor => "inferior a",
        Operador::MenorIgual => "igual ou inferior a",
    }
}

/// `dados.json` do relatório (forma em (i) do contrato). `aberto` traz o documento e o estado das origens na
/// emissão (`origens` e `avisos` de estado). Erro `sem_resultado` se o cálculo não tem resultado.
pub fn dados(aberto: &CalculoAberto, modelo: &DescricaoModelo, ident: &Identificacao, momento: DateTime<Utc>) -> Result<Value> {
    let doc: &CalculoDoc = &aberto.doc;
    if doc.esquema > ESQUEMA {
        return Err(avisos::erro(codigo::ESQUEMA, &doc.esquema.to_string()));
    }
    let sem_resultado = || avisos::erro(codigo::SEM_RESULTADO, "");
    let r = doc.resultado.as_ref().filter(|_| doc.estado == EstadoCalculo::Calculado).ok_or_else(sem_resultado)?;
    let base = calculo::cenario_base(r).ok_or_else(sem_resultado)?;
    let principal = calculo::saida_principal(base, modelo).ok_or_else(sem_resultado)?;
    let u = principal.unidade;
    let com = |t: &str, u: Unidade| formato::com_unidade(t, u);
    let resumo_de = |chave: &str, item: u32| base.entradas.iter().find(|x| x.chave == chave && x.item == item);
    let simbolos_de = |chave: &str, item: u32| simbolos(Some(modelo), chave, item);
    let rotulo_de = |chave: &str, item: u32| rotulo_da_entrada(Some(modelo), chave, item);

    // Entradas, na ordem canônica do resultado
    let situacao = |e: &EntradaVinculada| aberto.origens.iter().find(|o| o.chave == e.chave && o.item == e.item).map(|o| o.situacao);
    let entradas: Vec<Linha> = com_cabecalhos(
        Some(modelo),
        &doc.entradas,
        base.entradas
            .iter()
            .filter_map(|r| doc.entradas.iter().find(|e| e.chave == r.chave && e.item == r.item).map(|e| (e, r)))
            .map(|(e, r)| (e, linha(e, Some(r), Some(modelo), situacao(e))))
            .chain(
                // entrada do documento que o resultado não resume (não deveria haver): sai sem números
                doc.entradas.iter().filter(|e| resumo_de(&e.chave, e.item).is_none()).map(|e| (e, linha(e, None, Some(modelo), situacao(e)))),
            ),
    );

    let origens: Vec<OrigemPdf> = origens_da_arvore(&doc.entradas)
        .into_iter()
        .map(|(nivel, p)| {
            let desc = modelo_da_origem(p);
            // origem de trechos: "Trecho k · <tipo>" também na subtabela (fecho F1, item 8)
            let linhas = com_cabecalhos(
                desc.as_ref(),
                &p.entradas,
                p.resumo
                    .iter()
                    .filter_map(|r| p.entradas.iter().find(|e| e.chave == r.chave && e.item == r.item).map(|e| (e, r)))
                    .map(|(e, r)| (e, linha(e, Some(r), desc.as_ref(), None))),
            );
            OrigemPdf { nivel, titulo: p.titulo.clone(), revisao: p.revisao.to_string(), saida: rotulo_da_saida(desc.as_ref(), &p.saida, p.item), entradas: linhas }
        })
        .collect();

    // Incerteza
    // saídas fora de grupo, cada uma com a sua tabela (como na F0); as de grupo, uma tabela por saída do modelo com
    // uma linha por item
    let em_grupo = |chave: &str| modelo.saidas.iter().any(|d| d.chave == chave && d.grupo.is_some());
    let evitabilidade = modelo.conclusao == TipoConclusao::Evitabilidade;
    // F3: no momentum em 2D as duas velocidades são principais, cada uma no seu bloco (`principais`); nenhuma é "a".
    // CONTRATO: R4-1 a R4-4 (contrato-f3 (o)): `principais` e `por_veiculo` em `incerteza`, `direcoes` no topo; títulos do
    // balanço e do GUM com o rótulo da saída; sem incerteza, só "c"; o colinear segue o caminho da F0/F1
    let momentum = modelo.conclusao == TipoConclusao::Momentum;
    // F5 (contrato-f5 (k)): o ΔV com as duas principais como o momentum (blocos por principal), sem as direções nem
    // o "Por veículo", que são do momentum
    let duas_principais = momentum || modelo.conclusao == TipoConclusao::DeltaV;
    let mut saidas = if duas_principais { Vec::new() } else { vec![saida_pdf(principal, modelo, true)] };
    // evitabilidade: as outras saídas (DR e DNE) vão juntas no bloco das distâncias
    saidas.extend(base.saidas.iter().filter(|s| !evitabilidade && !std::ptr::eq(*s, principal) && !em_grupo(&s.chave)).map(|s| saida_pdf(s, modelo, false)));
    let distancias = evitabilidade.then(|| {
        let linhas: Vec<SaidaPdf> = base
            .saidas
            .iter()
            .filter(|s| !std::ptr::eq(*s, principal) && !em_grupo(&s.chave))
            .map(|s| {
                let simbolo = modelo.saidas.iter().find(|d| d.chave == s.chave).map(|d| m::simbolo_no_item(&d.simbolo, None));
                let mut p = saida_pdf(s, modelo, false);
                (p.simbolo_texto, p.simbolo) = simbolo.map_or((None, None), |(t, y)| (Some(t), Some(y)));
                p
            })
            .collect();
        let unidade = linhas.first().map_or("", |p| p.unidade);
        GrupoDeSaidasPdf { rotulo: "Distâncias".into(), unidade, linhas }
    });
    let grupos_de_saidas: Vec<GrupoDeSaidasPdf> = modelo
        .saidas
        .iter()
        .filter(|d| d.grupo.is_some() && !(duas_principais && d.papel == PapelSaida::Principal))
        .filter_map(|d| {
            let linhas: Vec<SaidaPdf> = base.saidas.iter().filter(|s| s.chave == d.chave && !std::ptr::eq(*s, principal)).map(|s| saida_pdf(s, modelo, false)).collect();
            let unidade = base.saidas.iter().find(|s| s.chave == d.chave).map_or("", |s| grandeza::simbolo(s.unidade));
            (!linhas.is_empty()).then(|| GrupoDeSaidasPdf { rotulo: d.rotulo.clone(), unidade, linhas })
        })
        .collect();
    let desc_principal = modelo.saidas.iter().find(|s| s.chave == principal.chave);
    // F2: as condições do cálculo (o critério do modelo e as do documento), não só as de `config`; sem critério, as
    // mesmas de `config`, na mesma ordem
    let condicoes = calculo::condicoes_do_calculo(modelo, &doc.config);
    // P-1 da F2: sem incerteza (desvio 0) não há histograma: as marcas cairiam todas no mesmo ponto
    let histograma_de = |s: &ResultadoSaida| {
        let u = s.unidade;
        s.histograma.as_ref().filter(|_| s.desvio.v > 0.0).map(|h| {
            let p = &s.percentis;
            let mut marcas: Vec<MarcaPdf> = [("2,5 %", &p.p2_5), ("50 %", &p.p50), ("97,5 %", &p.p97_5)]
                .into_iter()
                .filter_map(|(rotulo, n)| posicao(n.v, h).map(|pos| MarcaPdf { rotulo: rotulo.into(), texto: com(&n.t, u), pos, limite: false }))
                .collect();
            for c in condicoes.iter().filter(|c| c.saida == s.chave && c.item == s.item) {
                let v = grandeza::de_si(u, grandeza::para_si(c.unidade, c.valor));
                if let Some(pos) = posicao(v, h) {
                    marcas.push(MarcaPdf { rotulo: "Limite".into(), texto: com(&formato::curto(c.valor), c.unidade), pos, limite: true });
                }
            }
            HistogramaPdf { contagens: h.contagens.clone(), minimo: com(&s.minimo.t, u), maximo: com(&s.maximo.t, u), marcas }
        })
    };
    // fecho F5 (pendência 7d): entrada que o modelo manda entrar sem incerteza (A e B dados) não tem contribuição
    // avaliada: "—" na contribuição e na fração, não "0 %" (nos modelos sem essas entradas nada muda)
    let sem_incerteza: &[&str] = modelos::achar(&modelo.id, modelo.versao).map_or(&[], |m| m.entradas_sem_incerteza());
    let balanco_de = |s: &ResultadoSaida| -> Vec<BalancoPdf> {
        s.balanco
            .iter()
            .map(|b| (b, sem_incerteza.contains(&b.chave.as_str())))
            .map(|(b, nao_avaliada)| BalancoPdf {
                rotulo: rotulo_de(&b.chave, b.item),
                simbolo: simbolos_de(&b.chave, b.item).1,
                simbolo_texto: simbolos_de(&b.chave, b.item).0,
                incerteza: resumo_de(&b.chave, b.item).map_or_else(|| b.incerteza_padrao.t.clone(), |r| com(&b.incerteza_padrao.t, r.unidade)),
                sensibilidade: b.sensibilidade_texto.clone().unwrap_or_else(|| "—".into()),
                contribuicao: if nao_avaliada { "—".into() } else { com(&b.contribuicao.t, s.unidade) },
                fracao: if nao_avaliada { "—".into() } else { b.fracao_texto.clone() },
            })
            .collect()
    };
    let gum_de = |s: &ResultadoSaida| {
        s.gum.as_ref().map(|g| GumPdf {
            incerteza: com(&g.incerteza_combinada.t, s.unidade),
            minimo: com(&g.intervalo_min.t, s.unidade),
            maximo: com(&g.intervalo_max.t, s.unidade),
        })
    };
    // momentum: cada principal leva os seus (`principais`); os campos da principal única ficam vazios
    let histograma = if duas_principais { None } else { histograma_de(principal) };
    let balanco = if duas_principais { Vec::new() } else { balanco_de(principal) };
    let gum = if duas_principais { None } else { gum_de(principal) };
    let condicao_de = |chave: &str| condicoes.iter().find(|c| c.chave == chave);
    let probabilidades: Vec<String> = base
        .probabilidades
        .iter()
        .map(|p| {
            let alvo = condicao_de(&p.chave).map_or_else(
                || p.chave.clone(),
                |c| {
                    let limite = format!("{} {}", operador(c.operador), com(&formato::curto(c.valor), c.unidade));
                    if evitabilidade && c.chave == calculo::CONDICAO_EVITAVEL {
                        return format!("parar antes do ponto de impacto (margem {limite})");
                    }
                    let frase = modelo.saidas.iter().find(|s| s.chave == c.saida).map_or(c.saida.as_str(), |s| s.frase.as_str());
                    format!("{frase} ser {limite}")
                },
            );
            let mut s = format!("Probabilidade de {alvo}: {} ({} de {} iterações)", p.texto, formato::inteiro(p.favoraveis.into()), formato::inteiro(p.validas.into()));
            if p.erro_padrao_texto != "—" {
                s.push_str(&format!("; erro-padrão da simulação {}", p.erro_padrao_texto));
            }
            s
        })
        .collect();
    let mut viradas: Vec<ViradaPdf> = Vec::new();
    for c in &condicoes {
        let linhas: Vec<LinhaVirada> = base
            .viradas
            .iter()
            .filter(|v| v.condicao == c.chave)
            .map(|v| {
                let faixa = resumo_de(&v.chave, v.item).map_or_else(String::new, |r| if r.faixa == "fixo" { r.faixa.clone() } else { com(&r.faixa, r.unidade) });
                let mut valor = v.valor.as_ref().map_or_else(|| "—".to_string(), |n| com(&n.t, v.unidade));
                if evitabilidade {
                    // "acima de X": a conclusão vira se a entrada passar de X (lado pelo central da entrada)
                    if let Some(lado) = lado_da_virada(v, resumo_de(&v.chave, v.item)) {
                        valor = format!("{lado} {valor}");
                    }
                }
                LinhaVirada {
                    rotulo: rotulo_de(&v.chave, v.item),
                    simbolo: simbolos_de(&v.chave, v.item).1,
                    simbolo_texto: simbolos_de(&v.chave, v.item).0,
                    faixa,
                    vira: match v.estado {
                        EstadoVirada::NaFaixa => format!("{valor} (dentro da faixa)"),
                        EstadoVirada::ForaDaFaixa => format!("{valor} (fora da faixa)"),
                        EstadoVirada::NaoVira => "não vira".into(),
                    },
                }
            })
            .collect();
        if !linhas.is_empty() {
            let saida = rotulo_da_saida(Some(modelo), &c.saida, c.item);
            // CONTRATO: (k) R3 dá a linha "acima de X (fora da faixa)" e não diz o cabeçalho; "Vira em acima de" não se
            // lê: na evitabilidade a coluna é "Vira"
            let coluna = evitabilidade.then_some("Vira");
            viradas.push(ViradaPdf { condicao: format!("{saida} {} {}", operador(c.operador), com(&formato::curto(c.valor), c.unidade)), coluna, linhas });
        }
    }
    let intervalo = format!("de {} a {}", com(&principal.percentis.p2_5.t, u), com(&principal.percentis.p97_5.t, u));
    let resposta = evitabilidade.then(|| {
        let p = base.probabilidades.iter().find(|p| p.chave == calculo::CONDICAO_EVITAVEL);
        let mut linhas = Vec::new();
        let margem = format!("{}: {}", desc_principal.map_or(principal.chave.as_str(), |s| s.rotulo.as_str()), com(&principal.central.t, u));
        // sem incerteza, como o destaque: só a margem (o lado é o do sinal estrito, `lado_da_resposta`)
        if principal.desvio.v > 0.0 {
            if let Some(p) = p {
                // a linha diz de que é a probabilidade: logo abaixo de "Seria evitável…?", "Parada antes do impacto: < 1 %"
                // se lia como a probabilidade de ser evitável (revisão do R3; Q-F2-7)
                linhas.push(format!(
                    "Probabilidade de parar antes do impacto, na velocidade regulamentar: {} ({} de {} iterações)",
                    p.texto,
                    formato::inteiro(p.favoraveis.into()),
                    formato::inteiro(p.validas.into())
                ));
            }
            linhas.push(format!("{margem}, intervalo de abrangência de 95 % {intervalo}"));
        } else {
            linhas.push(margem);
        }
        RespostaPdf { lado: rotulo_do_lado(p.map_or(calculo::LadoEvitabilidade::Indefinido, |p| calculo::lado_da_resposta(p, principal))), linhas }
    });
    let principais: Option<Vec<PrincipalPdf>> = duas_principais.then(|| {
        calculo::saidas_principais(base, modelo)
            .into_iter()
            .map(|s| {
                let p = saida_pdf(s, modelo, true);
                let linha = format!("{}: {}", p.rotulo, central_e_intervalo(s, true));
                PrincipalPdf {
                    intervalo: format!("de {} a {}", com(&s.percentis.p2_5.t, s.unidade), com(&s.percentis.p97_5.t, s.unidade)),
                    histograma: histograma_de(s),
                    balanco: balanco_de(s),
                    gum: gum_de(s),
                    linha,
                    saida: p,
                }
            })
            .collect()
    });
    let por_veiculo = momentum.then(|| {
        let saida = |chave: &str, item: u32| base.saidas.iter().find(|s| s.chave == chave && s.item == item);
        let grupo = modelo.saidas.iter().find(|d| d.chave == "dv").and_then(|d| d.grupo.as_deref()).and_then(|g| modelo.grupos.iter().find(|x| x.chave == g));
        let itens = base.saidas.iter().filter(|s| s.chave == "dv").map(|s| s.item);
        let linhas = itens
            .map(|k| LinhaVeiculoPdf {
                veiculo: format!("{} {}", grupo.map_or("Veículo", |g| g.rotulo.as_str()), k + 1),
                dv: saida("dv", k).map_or_else(|| "—".into(), |s| central_e_intervalo(s, false)),
                pdof: saida("pdof", k).map_or_else(|| "—".into(), |s| central_e_intervalo(s, false)),
            })
            .collect();
        let energia = saida("ec", 0).map(|s| format!("{}: {}", rotulo_da_saida(Some(modelo), "ec", 0), central_e_intervalo(s, true)));
        PorVeiculoPdf { linhas, energia }
    });
    // os centrais das direções informadas, em graus (rad convertido aqui: o Typst só desenha)
    let direcoes = momentum
        .then(|| {
            let graus = |chave: &str, item: u32| {
                resumo_de(chave, item).and_then(|r| match r.unidade {
                    Unidade::Grau => Some(r.central.v),
                    Unidade::Rad => Some(grandeza::de_si(Unidade::Grau, grandeza::para_si(Unidade::Rad, r.central.v))),
                    _ => None,
                })
            };
            let (theta_2, phi_1, phi_2) = (graus("theta_2", 0)?, graus("phi", 0)?, graus("phi", 1)?);
            // a ponta de fora: a cauda na aproximação (θ + 180°), a ponta na saída
            Some(DirecoesPdf { theta_2, phi_1, phi_2, rotulos: rotulos_afastados([180.0, theta_2 + 180.0, phi_1, phi_2]) })
        })
        .flatten();
    let falhas: Vec<FalhaPdf> =
        base.falhas.iter().map(|f| FalhaPdf { texto: avisos::texto_da_falha(&f.codigo).to_string(), n: formato::inteiro(f.n.into()) }).collect();

    let memoria: Vec<PassoPdf> = base
        .memoria
        .iter()
        .map(|p| PassoPdf { descricao: p.descricao.clone(), expressao: p.expressao.clone(), typst: p.typst.clone(), alt: format!("{} = {}", p.substituido, p.resultado) })
        .collect();

    let commit = ident.sicro_commit.trim();
    let sicro = if commit.is_empty() { ident.sicro_versao.clone() } else { format!("{} (commit {commit})", ident.sicro_versao) };
    let caso = [ident.caso.numero.trim(), ident.caso.referencia.trim()].iter().filter(|x| !x.is_empty()).copied().collect::<Vec<_>>().join(" · ");
    let mut identificacao: Vec<(&str, String)> = vec![
        ("Perito", ident.perito.nome.clone()),
        ("Cargo", ident.perito.cargo.clone()),
        ("Matrícula", ident.perito.matricula.clone()),
        ("Órgão", ident.caso.orgao.clone()),
        ("Caso", caso),
        ("Requisitante", ident.caso.requisitante.clone()),
        ("SICRO", sicro),
        ("Calculado com", format!("SICRO {}, motor de incerteza versão {}", doc.versoes.sicro, doc.versoes.motor)),
        ("Biblioteca", doc.versoes.biblioteca.clone()),
        ("Cálculo", doc.id.to_string()),
        ("Revisão", doc.revisao.to_string()),
        ("Criado em", formato::data_hora(doc.criado_em)),
        ("Atualizado em", formato::data_hora(doc.atualizado_em)),
        ("Emitido em", formato::data_hora(momento)),
    ];
    let autor = doc.autor.nome.trim();
    if !autor.is_empty() && autor.to_lowercase() != ident.perito.nome.trim().to_lowercase() {
        identificacao.insert(3, ("Autor do cálculo", autor.to_string()));
    }

    let mut dados = serde_json::json!({
        "esquema": ESQUEMA_RELATORIO,
        "gerado_em": formato::data_hora(momento),
        "perito": ident.perito,
        "caso": ident.caso,
        "sicro": { "versao": ident.sicro_versao, "commit": ident.sicro_commit },
        "modelo": modelo,
        "calculo": doc,
        "pergunta": pergunta(&modelo.pergunta),
        "entradas": entradas,
        "origens": origens,
        "avisos": avisos_do_pdf(aberto, modelo, &r.avisos),
        // o resto da forma é do R1
        "titulo": doc.titulo,
        "conclusao": r.conclusao,
        "destaque": if eh_f4(modelo) || modelos::energia::da_energia(&modelo.id) { destaque_por_extenso(principal, modelo) } else { calculo::destaque(r, modelo).unwrap_or_default() },
        "resposta": resposta,
        "metodo": {
            "modelo": format!("{}, versão {}", modelo.titulo, modelo.versao),
            "formula": EquacaoPdf { typst: modelo.formula_typst.clone(), alt: modelo.formula.clone() },
            "referencias": modelo.referencias.iter().map(referencia).collect::<Vec<_>>(),
        },
        "memoria": memoria,
        "incerteza": {
            "iteracoes": formato::inteiro(r.n.into()),
            "validas": formato::inteiro(base.validas.into()),
            // identificador: os dígitos, sem separador
            "semente": doc.config.semente.to_string(),
            "motor": doc.versoes.motor.to_string(),
            "saidas": saidas,
            "grupos_de_saidas": grupos_de_saidas,
            "distancias": distancias,
            "intervalo": intervalo,
            "histograma": histograma,
            "balanco": balanco,
            "gum": gum,
            "probabilidades": probabilidades,
            "viradas": viradas,
            "falhas": falhas,
            "saida_principal": desc_principal.map_or_else(String::new, |s| s.rotulo.clone()),
        },
        "identificacao": identificacao,
    });
    // F3: as chaves do momentum só no momentum (o `dados.json` dos outros modelos fica o mesmo, chave a chave)
    if momentum {
        dados["direcoes"] = serde_json::to_value(&direcoes)?;
        dados["incerteza"]["principais"] = serde_json::to_value(&principais)?;
        dados["incerteza"]["por_veiculo"] = serde_json::to_value(&por_veiculo)?;
    } else if duas_principais {
        dados["incerteza"]["principais"] = serde_json::to_value(&principais)?;
    }
    // fecho F5 (pendência 7e): a oração do que o resultado não inclui, a da frase, junto do intervalo (só na F5)
    if modelos::da_f5(&modelo.id) {
        dados["incerteza"]["nao_inclui"] = conclusao::nao_inclui(&modelo.id, &doc.entradas).trim().into();
    }
    // fora da evitabilidade as duas chaves não existem: o `dados.json` da F0/F1 fica o mesmo, byte a byte
    if !evitabilidade {
        if let Some(o) = dados.as_object_mut() {
            o.remove("resposta");
        }
        if let Some(o) = dados["incerteza"].as_object_mut() {
            o.remove("distancias");
        }
    }
    Ok(dados)
}

/// O PDF em memória (`relatorio_pdf::gerar` com `Modelo::Reconstrucao`), em PDF/A-2b + PDF/UA-1; recusado o
/// padrão, sai o PDF comum com o motivo em `avisos`. Bloqueia: chamar de `spawn_blocking`.
pub fn gerar(aberto: &CalculoAberto, modelo: &DescricaoModelo, ident: &Identificacao, momento: DateTime<Utc>) -> Result<Saida> {
    relatorio_pdf::gerar(&entrada(aberto, modelo, ident, momento, true)?)
}

fn entrada(aberto: &CalculoAberto, modelo: &DescricaoModelo, ident: &Identificacao, momento: DateTime<Utc>, pdf_a: bool) -> Result<Entrada> {
    Ok(Entrada {
        modelo: relatorio_pdf::Modelo::Reconstrucao,
        dados: dados(aberto, modelo, ident, momento)?,
        arquivos: Vec::new(),
        momento,
        ident: format!("{}:{}", aberto.doc.id, aberto.doc.revisao),
        pdf_a,
    })
}

/// Texto corrido do PDF que `gerar` produziria (para os testes do fecho, que passam pelo comando).
#[cfg(test)]
pub(crate) fn texto_do_pdf(aberto: &CalculoAberto, modelo: &DescricaoModelo, ident: &Identificacao, momento: DateTime<Utc>) -> Result<String> {
    relatorio_pdf::texto(&entrada(aberto, modelo, ident, momento, false)?)
}

#[cfg(test)]
#[path = "relatorio_testes.rs"]
pub(crate) mod testes;
