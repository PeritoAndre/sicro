//! Motor de incerteza: o problema (modelo + entradas + semente) e o resultado bruto em SI, sem texto.
//! `resolver` = Monte Carlo + resumo + probabilidades + GUM + pontos de virada. Contrato, (c) e (d). Dono: N1.

use crate::error::Result;
use crate::models::reconstrucao::{Distribuicao, Dominio, EstadoVirada, Grandeza, Operador, Unidade, CLASSES_HISTOGRAMA, ENTRADAS_MAX, PROFUNDIDADE_MAX};

use super::avisos::{self, codigo, falha};
use super::estatistica::{self, Resumo};
use super::modelo::{Falha, Forma, Modelo};
use super::{distribuicao, gum, mat, montecarlo, virada};

/// De onde saem as amostras de uma entrada. `Encadeada`: a saída `saida` (posição na forma da origem) de outro
/// problema, reavaliado nos subfluxos dele (a semente e as chaves da origem).
pub enum Fonte {
    Parametrica(Distribuicao),
    Encadeada { origem: Box<Problema>, saida: usize },
}

/// Entrada na ordem canônica da forma. A distribuição está na `unidade`; o modelo recebe o valor em SI
/// (`grandeza::para_si`), conferido contra o `dominio` (SI).
pub struct EntradaMotor {
    pub chave: String,
    pub item: u32,
    pub unidade: Unidade,
    pub fonte: Fonte,
    pub dominio: Dominio,
}

pub struct Problema {
    pub modelo: &'static dyn Modelo,
    pub forma: Forma,
    pub entradas: Vec<EntradaMotor>,
    pub semente: u64,
}

/// Condição sobre uma saída, em SI.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CondicaoSi {
    pub saida: usize,
    pub operador: Operador,
    pub valor: f64,
}

/// `principal` = saída (posição na forma) do balanço de incerteza (`gum`). O ponto de virada é procurado na
/// saída de cada condição. F3 (contrato-f3, (f)): o balanço das outras saídas principais sai de `gum_das_saidas`,
/// à parte; este campo continua a primeira principal (e os bits de quem tem uma só não mudam).
pub struct Pedido<'a> {
    pub problema: &'a Problema,
    pub n: u32,
    pub condicoes: &'a [CondicaoSi],
    pub principal: usize,
}

/// Uma saída, em SI: o caso central, o resumo das simulações válidas e o histograma (min, max, contagens).
#[derive(Debug, Clone, PartialEq)]
pub struct SaidaBruta {
    pub central: f64,
    pub resumo: Resumo,
    pub histograma: (f64, f64, Vec<u32>),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ProbBruta {
    pub favoraveis: u32,
    pub validas: u32,
}

/// Linha do balanço: `incerteza` = u(xᵢ) na unidade da entrada (a encadeada entra em SI); `z` = Zᵢ em SI da
/// saída, com sinal (`None` quando a entrada é fixa ou o modelo falha nos dois lados).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LinhaGum {
    pub incerteza: f64,
    pub z: Option<f64>,
}

/// `central` = o modelo no centro das entradas; `incerteza_combinada` = u_c(y); ambos em SI da saída.
#[derive(Debug, Clone, PartialEq)]
pub struct GumBruto {
    pub central: f64,
    pub incerteza_combinada: f64,
    pub linhas: Vec<LinhaGum>,
}

/// `valor` na unidade da entrada.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ViradaBruta {
    pub condicao: usize,
    pub entrada: usize,
    pub estado: EstadoVirada,
    pub valor: Option<f64>,
}

/// Tudo em SI, salvo onde dito. `centrais` = esperança de cada entrada na unidade dela; `centrais_si` = a mesma
/// convertida (o caso central do modelo). `faixas` = faixa de cada entrada na unidade dela, a do ponto de virada:
/// `distribuicao::faixa` e, na encadeada, os percentis 2,5 e 97,5 da saída da origem (SI).
/// `viradas` = por condição e, dentro dela, por entrada.
#[derive(Debug, Clone, PartialEq)]
pub struct Bruto {
    pub n: u32,
    pub validas: u32,
    pub falhas: Vec<(String, u32)>,
    pub centrais: Vec<f64>,
    pub centrais_si: Vec<f64>,
    pub faixas: Vec<(f64, f64)>,
    pub saidas: Vec<SaidaBruta>,
    pub probabilidades: Vec<ProbBruta>,
    pub gum: GumBruto,
    pub viradas: Vec<ViradaBruta>,
}

/// `x` (SI) dentro do domínio, respeitando as pontas abertas. NaN fica fora.
pub(crate) fn no_dominio(d: &Dominio, x: f64) -> bool {
    (if d.min_aberto { x > d.min } else { x >= d.min }) && (if d.max_aberto { x < d.max } else { x <= d.max })
}

/// A condição vale para a saída `y` (comparação direta em SI).
pub(crate) fn vale(c: &CondicaoSi, y: f64) -> bool {
    match c.operador {
        Operador::Maior => y > c.valor,
        Operador::MaiorIgual => y >= c.valor,
        Operador::Menor => y < c.valor,
        Operador::MenorIgual => y <= c.valor,
    }
}

/// Avalia o modelo em `x` (SI). Devolve o código da falha: o do modelo, ou `nao_finito` se alguma saída não é
/// número finito (saída que o modelo não escreve conta como não finita).
pub(crate) fn avaliar(p: &Problema, x: &[f64], y: &mut [f64]) -> std::result::Result<(), &'static str> {
    y.fill(f64::NAN);
    match p.modelo.avaliar(&p.forma, x, y) {
        Err(Falha(c)) => Err(c),
        Ok(()) if y.iter().all(|v| v.is_finite()) => Ok(()),
        Ok(()) => Err(falha::NAO_FINITO),
    }
}

/// Confere a árvore do problema antes de qualquer conta: entradas na ordem canônica da forma e distribuições
/// válidas (`entrada_invalida`); cálculo dentro de cálculo até `PROFUNDIDADE_MAX` níveis abaixo do topo e
/// `ENTRADAS_MAX` entradas na árvore (`encadeamento`); nenhuma semente em dois cálculos da árvore
/// (`semente_repetida`: as entradas de mesma chave sairiam com os mesmos sorteios).
pub(crate) fn conferir(p: &Problema) -> Result<()> {
    conferir_nivel(p, 0, &mut 0, &mut Vec::new())
}

fn conferir_nivel(p: &Problema, nivel: u32, entradas: &mut usize, sementes: &mut Vec<u64>) -> Result<()> {
    // CONTRATO: profundidade = níveis de cálculo de origem abaixo do topo (sem origem = 0). Passa com 4, recusa com 5.
    if nivel > PROFUNDIDADE_MAX {
        return Err(avisos::erro(codigo::ENCADEAMENTO, "profundidade"));
    }
    let forma = p.forma.entradas();
    if p.entradas.len() != forma.len() || p.entradas.iter().zip(forma).any(|(e, (chave, item))| e.chave != *chave || e.item != *item) {
        return Err(avisos::erro(codigo::ENTRADA_INVALIDA, "ordem das entradas"));
    }
    *entradas += p.entradas.len();
    if *entradas > ENTRADAS_MAX {
        return Err(avisos::erro(codigo::ENCADEAMENTO, "entradas"));
    }
    if sementes.contains(&p.semente) {
        return Err(avisos::erro(codigo::SEMENTE_REPETIDA, ""));
    }
    sementes.push(p.semente);
    for e in &p.entradas {
        match &e.fonte {
            Fonte::Parametrica(Distribuicao::Encadeada) => return Err(avisos::erro(codigo::ENTRADA_INVALIDA, &format!("{}: encadeada sem origem", e.chave))),
            Fonte::Parametrica(d) => distribuicao::validar(d)?,
            Fonte::Encadeada { origem, saida } => {
                if *saida >= origem.forma.saidas().len() {
                    return Err(avisos::erro(codigo::ENTRADA_INVALIDA, &format!("{}: saída da origem", e.chave)));
                }
                conferir_nivel(origem, nivel + 1, entradas, sementes)?;
            }
        }
    }
    Ok(())
}

/// F3: cada ângulo `y` (rad) trocado pelo representante em [c − π, c + π] (`c` = caso central): `c + (d − 2π·⌊d/2π⌉)`,
/// `d = y − c`. Resumo, percentis e histograma da saída ficam contínuos em torno do central, mesmo com o central
/// perto de ±180°. Operações exatas e `round`: nenhum bit muda em saída que não é ângulo.
pub(crate) fn desenrolar(ys: &mut [f64], c: f64) {
    let volta = 2.0 * mat::PI;
    for y in ys.iter_mut() {
        let d = *y - c;
        *y = c + (d - volta * (d / volta).round());
    }
}

/// F3 (contrato-f3, (f)): o balanço (GUM) de cada saída de `saidas` (posições na forma), em torno do mesmo caso
/// central de `resolver`. Erro `centro_fora_do_dominio` como em `resolver`; `config_invalida` com posição fora da forma.
pub fn gum_das_saidas(p: &Problema, saidas: &[usize]) -> Result<Vec<GumBruto>> {
    if saidas.iter().any(|j| *j >= p.forma.saidas().len()) {
        return Err(avisos::erro(codigo::CONFIG_INVALIDA, "saída principal"));
    }
    if saidas.is_empty() {
        return Ok(Vec::new());
    }
    let centro = gum::centro(p)?;
    Ok(saidas.iter().map(|j| gum::propagar_no_centro(p, &centro, *j)).collect())
}

/// Resolve o pedido. Erros, nesta ordem: `config_invalida` (N, saída principal, condição), `entrada_invalida`,
/// `encadeamento`, `semente_repetida`, `memoria`, `centro_fora_do_dominio`, `amostras_insuficientes`.
pub fn resolver(pedido: &Pedido) -> Result<Bruto> {
    let p = pedido.problema;
    let saidas = p.forma.saidas().len();
    montecarlo::conferir_n(pedido.n)?;
    if pedido.principal >= saidas {
        return Err(avisos::erro(codigo::CONFIG_INVALIDA, "saída principal"));
    }
    // F3: posições das saídas de ângulo (grandeza `angulo`); nos modelos da F0 à F2, nenhuma
    let desc = p.modelo.descricao();
    let angulos: Vec<usize> =
        p.forma.saidas().iter().enumerate().filter(|(_, (chave, _))| desc.saidas.iter().any(|s| &s.chave == chave && s.grandeza == Grandeza::Angulo)).map(|(j, _)| j).collect();
    // condição sobre ângulo recusada (crítica F3, P-F3-6): o ponto de virada olharia o valor não desenrolado
    if pedido.condicoes.iter().any(|c| c.saida >= saidas || !c.valor.is_finite() || angulos.contains(&c.saida)) {
        return Err(avisos::erro(codigo::CONFIG_INVALIDA, "condição"));
    }
    conferir(p)?;
    montecarlo::conferir_teto(pedido.n, saidas)?;
    let centro = gum::centro(p)?;
    let gum = gum::propagar_no_centro(p, &centro, pedido.principal);
    let mut amostras = montecarlo::simular_em_blocos(p, pedido.n, montecarlo::BLOCO)?;
    // F3: saída de ângulo desenrolada em torno do caso central antes do resumo (contrato-f3, (d))
    for j in angulos {
        desenrolar(&mut amostras.saidas[j], centro.y[j]);
    }

    // probabilidades: só sobre as válidas (a ordem das amostras não importa na contagem)
    let probabilidades = pedido
        .condicoes
        .iter()
        .map(|c| ProbBruta { favoraveis: amostras.saidas[c.saida].iter().filter(|y| vale(c, **y)).count() as u32, validas: amostras.validas })
        .collect();

    // faixa de cada entrada; a da encadeada são os percentis 2,5 e 97,5 da saída da origem rodada sozinha
    let mut faixas = Vec::with_capacity(p.entradas.len());
    for e in &p.entradas {
        faixas.push(match &e.fonte {
            Fonte::Parametrica(d) => distribuicao::faixa(d),
            Fonte::Encadeada { origem, saida } => {
                let mut ys = montecarlo::saida_sozinha(origem, *saida, pedido.n);
                ys.sort_unstable_by(f64::total_cmp);
                let r = estatistica::resumir(&ys);
                (r.percentis[0], r.percentis[6])
            }
        });
    }

    let saidas_brutas = amostras
        .saidas
        .iter_mut()
        .zip(&centro.y)
        .map(|(ys, central)| {
            ys.sort_unstable_by(f64::total_cmp);
            SaidaBruta { central: *central, resumo: estatistica::resumir(ys), histograma: estatistica::histograma(ys, CLASSES_HISTOGRAMA) }
        })
        .collect();

    let mut viradas = Vec::with_capacity(pedido.condicoes.len() * p.entradas.len());
    for (ci, c) in pedido.condicoes.iter().enumerate() {
        for (ei, faixa) in faixas.iter().enumerate() {
            viradas.push(virada::procurar_no_centro(p, &centro.centrais_si, *faixa, c, ci, ei));
        }
    }

    Ok(Bruto {
        n: amostras.n,
        validas: amostras.validas,
        falhas: amostras.falhas,
        centrais: centro.centrais,
        centrais_si: centro.centrais_si,
        faixas,
        saidas: saidas_brutas,
        probabilidades,
        gum,
        viradas,
    })
}
