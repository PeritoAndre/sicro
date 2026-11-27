//! Do documento ao resultado: valida as entradas contra o modelo, monta o problema do motor, e transforma o
//! resultado bruto (SI) no `ResultadoCalculo` (unidades de exibição, textos pt-BR, avisos, conclusão).
//! `calcular` = `validar` → `preparar` → `motor::resolver` → `montar`. Contrato, (c). Dono: C1.
//! Já vêm prontas da emenda da abertura (a persistência e a tela dependem delas no primeiro dia) e não mudam:
//! `incerteza_da_entrada`, `cenario_base`, `saida_principal`, `destaque`, `ciente`, `pendentes`,
//! `ciencias_que_ficam` e `fora_da_biblioteca`.

use chrono::{DateTime, Utc};

use crate::error::{Result, SicroError};
use crate::models::reconstrucao::{
    Aviso, Biblioteca, Cenario, Ciencia, Condicao, ConfigCalculo, ContagemFalha, DescricaoEntrada, DescricaoModelo, Distribuicao, Dominio, EntradaResumo,
    EntradaVinculada, EstadoCalculo, Histograma, IncertezaEsperada, LinhaBalanco, MedidaCroqui, Nivel, NivelConferencia, Numero, OrigemIncerteza,
    PapelSaida, PassoMemoria, Percentis, PontoDeVirada, ProcCalculo, Procedencia, ResultadoCalculo, ResultadoCenario, ResultadoCondicao,
    ResultadoSaida, ResumoGum, TipoConclusao, TipoMedidaVideo, TipoProcedencia, Unidade, Versoes, ENTRADAS_MAX, N_MAX, N_MIN, N_PADRAO, PROFUNDIDADE_MAX,
    SEMENTE_MAX, VERSAO_MOTOR,
};

use super::avisos::{self, codigo};
use super::conclusao;
use super::distribuicao;
use super::formato;
use super::grandeza;
use super::medida::{self, Z_975};
use super::modelo::{rotulo_da_entrada, simbolo_no_item, ContextoAvisos, FaixaBiblioteca, Forma, Modelo};
use super::modelos;
use super::motor::{self, Bruto, CondicaoSi, EntradaMotor, Fonte, Problema};

/// Chave do cenário que é o cálculo como está (`cenarios[0]`).
pub const CENARIO_BASE: &str = "base";
/// F2: chave da condição de evitabilidade que o cálculo acrescenta (`criterio`).
pub const CONDICAO_EVITAVEL: &str = "evitavel";

/// F2 (contrato-f2, (c)): a condição que o modelo traz consigo. Na conclusão `evitabilidade`, "a saída principal,
/// item 0, igual ou superior a 0" na unidade dela; nos outros modelos, nenhuma. Não fica no documento: é do modelo
/// (id e versão), e o resultado gravado a traz em `probabilidades[0]` e nas `viradas` de chave `evitavel`.
pub fn criterio(desc: &DescricaoModelo) -> Option<Condicao> {
    if desc.conclusao != TipoConclusao::Evitabilidade {
        return None;
    }
    let s = desc.saidas.iter().find(|s| s.papel == PapelSaida::Principal)?;
    Some(Condicao { chave: CONDICAO_EVITAVEL.into(), saida: s.chave.clone(), item: 0, operador: crate::models::reconstrucao::Operador::MaiorIgual, valor: 0.0, unidade: s.unidade })
}

/// F2 (crítica, contrato-f2 (h)): o lado da resposta da evitabilidade. `Para` com k/M ≥ 97,5 %, `NaoPara` com
/// k/M ≤ 2,5 % (o intervalo de abrangência de 95 % da margem inteiro de um lado do zero); entre os dois, ou sem
/// iteração válida, `Indefinido`. Conta em inteiros: frase, PDF e tela (`documento.ladoDaResposta`) dão o mesmo.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LadoEvitabilidade {
    Para,
    NaoPara,
    Indefinido,
}

pub fn lado_da_evitabilidade(p: &ResultadoCondicao) -> LadoEvitabilidade {
    let (k, m) = (u64::from(p.favoraveis), u64::from(p.validas));
    if m == 0 {
        LadoEvitabilidade::Indefinido
    } else if 40 * k >= 39 * m {
        LadoEvitabilidade::Para
    } else if 40 * k <= m {
        LadoEvitabilidade::NaoPara
    } else {
        LadoEvitabilidade::Indefinido
    }
}

/// Fecho da F2 (Q-F2-10, decisão provisória): o lado da resposta mostrado (cartão, cor da DNE, PDF). Sem incerteza
/// na margem (desvio 0), k/M é 0 ou 1 e a margem 0 contaria a favor (`maior_igual`); aí vale o sinal estrito do central
/// (exatamente 0 → `Indefinido`). Com incerteza, `lado_da_evitabilidade`. Igual a `documento.ladoDaResposta`.
pub fn lado_da_resposta(p: &ResultadoCondicao, margem: &ResultadoSaida) -> LadoEvitabilidade {
    if margem.desvio.v == 0.0 {
        if margem.central.v > 0.0 {
            LadoEvitabilidade::Para
        } else if margem.central.v < 0.0 {
            LadoEvitabilidade::NaoPara
        } else {
            LadoEvitabilidade::Indefinido
        }
    } else {
        lado_da_evitabilidade(p)
    }
}

/// As condições que o cálculo avalia, na ordem do resultado: o `criterio` do modelo (se houver) e depois as do
/// documento. Sem critério, exatamente `config.condicoes` (F0 e F1 não mudam).
pub fn condicoes_do_calculo(desc: &DescricaoModelo, config: &ConfigCalculo) -> Vec<Condicao> {
    criterio(desc).into_iter().chain(config.condicoes.iter().cloned()).collect()
}

/// O que o cálculo consulta fora do documento.
#[derive(Debug, Clone, Copy)]
pub struct Contexto<'a> {
    pub biblioteca: &'a Biblioteca,
    pub versao_sicro: &'a str,
}

/// A parte do documento que entra na conta.
#[derive(Debug, Clone, Copy)]
pub struct PedidoCalculo<'a> {
    pub modelo_id: &'a str,
    pub modelo_versao: u32,
    pub entradas: &'a [EntradaVinculada],
    pub cenarios: &'a [Cenario],
    pub config: &'a ConfigCalculo,
}

/// `incompleto`: falta entrada (em `problemas`); `invalido`: há erro (em `problemas`); `calculado`: com `resultado`.
#[derive(Debug, Clone, PartialEq)]
pub struct Calculado {
    pub estado: EstadoCalculo,
    pub resultado: Option<ResultadoCalculo>,
    pub problemas: Vec<Aviso>,
    pub versoes: Versoes,
}

/// Quem calcula: a persistência recebe a função (os testes dela passam uma de mentira).
pub type Calculadora = fn(&PedidoCalculo, &Contexto) -> Result<Calculado>;

/// Condições por cálculo (contrato, (c): mais de 4 é `config_invalida`).
const CONDICOES_MAX: usize = 4;
/// `gum_diverge`: fração do desvio do Monte Carlo (contrato, D-N; limiar de projeto).
const LIMIAR_GUM: f64 = 0.1;

/// Acha o modelo de um id e versão: o registro (`modelos::achar`); os testes passam um de mentira.
pub(super) type Achar = fn(&str, u32) -> Option<&'static dyn Modelo>;
/// O motor (`motor::resolver`); os testes passam um de mentira.
pub(super) type Resolver = fn(&motor::Pedido) -> Result<Bruto>;

/// Erros do pedido, sem rodar nada: modelo, entradas que faltam ou sobram, unidade, procedência, valor que
/// difere do lido, distribuição, configuração, cenários e correlações (não suportados na F0).
pub fn validar(pedido: &PedidoCalculo, _ctx: &Contexto) -> Vec<Aviso> {
    validar_com(pedido, modelos::achar)
}

/// Problema do motor a partir de um pedido sem erros (o "outro cálculo" vira `Fonte::Encadeada`, recursivo).
pub fn preparar(pedido: &PedidoCalculo) -> Result<Problema> {
    problema_de(pedido.modelo_id, pedido.modelo_versao, pedido.entradas, pedido.config.semente, modelos::achar, 0)
}

/// Resultado para a tela e o PDF a partir do resultado bruto.
pub fn montar(pedido: &PedidoCalculo, problema: &Problema, bruto: &Bruto, ctx: &Contexto) -> Result<ResultadoCalculo> {
    montar_com(pedido, problema, bruto, &[], ctx)
}

/// F3 (contrato-f3, (f)): `montar` com o balanço das outras saídas principais (`outras[k]` = o da (k+1)-ésima
/// posição de `posicoes_principais`, de `motor::gum_das_saidas`). Com `outras` vazio é o `montar` da F0: a primeira
/// principal leva `bruto.gum`; principal sem balanço fica com `gum` nulo e `balanco` vazio.
pub fn montar_com(pedido: &PedidoCalculo, problema: &Problema, bruto: &Bruto, outras: &[motor::GumBruto], _ctx: &Contexto) -> Result<ResultadoCalculo> {
    let desc = problema.modelo.descricao();
    let forma = &problema.forma;
    let condicoes = condicoes_do_calculo(&desc, pedido.config);
    let (ne, ns, nc) = (forma.entradas().len(), forma.saidas().len(), condicoes.len());
    let tamanhos = [bruto.centrais.len(), bruto.centrais_si.len(), bruto.faixas.len(), bruto.gum.linhas.len(), problema.entradas.len()];
    if tamanhos != [ne; 5] || bruto.saidas.len() != ns || bruto.probabilidades.len() != nc || bruto.viradas.len() != nc * ne {
        return Err(incoerente());
    }
    let principal = indice_principal(&desc, forma)?;
    let principais = posicoes_principais(&desc, forma);
    if outras.len() >= principais.len() || outras.iter().any(|g| g.linhas.len() != ne) {
        return Err(incoerente());
    }

    let mut linhas = Vec::with_capacity(ne);
    for (i, (chave, item)) in forma.entradas().iter().enumerate() {
        let e = pedido.entradas.iter().find(|e| &e.chave == chave && e.item == *item).ok_or_else(|| avisos::erro(codigo::FALTA_ENTRADA, chave))?;
        let d = desc.entradas.iter().find(|d| &d.chave == chave).ok_or_else(|| avisos::erro(codigo::ENTRADA_DESCONHECIDA, chave))?;
        linhas.push(Linha::nova(e, d, &problema.entradas[i], bruto, i));
    }
    let entradas: Vec<EntradaResumo> = linhas.iter().map(Linha::resumo).collect();

    let mut saidas = Vec::with_capacity(ns);
    let mut casas_saida = Vec::with_capacity(ns);
    for (j, (chave, item)) in forma.saidas().iter().enumerate() {
        let ds = desc.saidas.iter().find(|s| &s.chave == chave).ok_or_else(incoerente)?;
        let s = saida(chave, *item, ds.unidade, &bruto.saidas[j], ds.papel == PapelSaida::Principal);
        casas_saida.push(formato::casas_do_valor(s.central.v, s.desvio.v));
        saidas.push(s);
    }
    // a primeira principal com o balanço do motor; as outras (F3) com o de `outras`, na ordem da forma
    let gums = std::iter::once(&bruto.gum).chain(outras.iter());
    for (j, g) in principais.iter().copied().filter(|j| *j == principal).chain(principais.iter().copied().filter(|j| *j != principal)).zip(gums) {
        let casas = casas_saida[j];
        saidas[j].gum = Some(gum_da_saida(g, saidas[j].unidade, casas));
        saidas[j].balanco = balanco(g, &entradas, saidas[j].unidade, casas);
    }

    let probabilidades = condicoes.iter().zip(&bruto.probabilidades).map(|(c, p)| probabilidade(&c.chave, p.favoraveis, p.validas)).collect();
    let mut viradas = Vec::with_capacity(bruto.viradas.len());
    for v in &bruto.viradas {
        let (Some(c), Some(l)) = (condicoes.get(v.condicao), linhas.get(v.entrada)) else { return Err(incoerente()) };
        let valor = v.valor.map(|x| {
            let x = l.exibir(x);
            Numero { v: x, t: l.casas.map_or_else(|| formato::significativos(x, 4), |c| formato::arredondar(x, c)) }
        });
        viradas.push(PontoDeVirada { condicao: c.chave.clone(), chave: l.e.chave.clone(), item: l.e.item, unidade: l.unidade, estado: v.estado, valor });
    }

    let mut memoria = Vec::new();
    for l in linhas.iter().filter(|l| !matches!(l.e.procedencia, Procedencia::Padrao)) {
        memoria.extend(l.passos(&desc));
    }
    let do_modelo = problema.modelo.memoria(forma, &bruto.centrais_si, &casas_saida);
    memoria.extend(do_modelo.map_err(|f| avisos::erro(codigo::CENTRO_FORA_DO_DOMINIO, &format!("modelo {}", f.0)))?);

    let total_falhas: u64 = bruto.falhas.iter().map(|(_, n)| u64::from(*n)).sum();
    let cenario = ResultadoCenario {
        chave: CENARIO_BASE.to_string(),
        falhas_texto: formato::inteiro(total_falhas),
        validas: bruto.validas,
        falhas: bruto.falhas.iter().map(|(codigo, n)| ContagemFalha { codigo: codigo.clone(), n: *n }).collect(),
        entradas,
        saidas,
        probabilidades,
        viradas,
        memoria,
    };
    let outras_principais: Vec<(usize, &motor::GumBruto)> = principais.iter().copied().filter(|j| *j != principal).zip(outras.iter()).collect();
    let avisos = avisos_do_resultado(problema, bruto, &linhas, principal, &outras_principais);
    // F3 (crítica): as entradas de topo do aviso da mesma grandeza dão o sentido na conclusão (contrato-f3, (g), (i))
    let marcadas: Vec<(String, u32)> = avisos
        .iter()
        .filter(|a| a.codigo == codigo::MESMA_GRANDEZA_NAS_ORIGENS && a.origem.is_none())
        .filter_map(|a| Some((a.chave.clone()?, a.item.unwrap_or(0))))
        .collect();
    // fecho F3 (pendência 1): os sinais do topo dão o sentido só se toda origem das marcadas cresce com a grandeza
    let indeterminado = marcadas.iter().any(|(c, i)| {
        pedido.entradas.iter().any(|e| &e.chave == c && e.item == *i && matches!(&e.procedencia, Procedencia::Calculo(o) if passa_por_modelo_que_nao_cresce(o)))
    });
    let conclusao =
        conclusao::frase_com_sentido(&desc, pedido.entradas, &cenario, &condicoes, bruto.n, grandezas_incertas(problema, &linhas), &marcadas, indeterminado);
    Ok(ResultadoCalculo { n: bruto.n, cenarios: vec![cenario], avisos, conclusao })
}

/// F4 (contrato-f4, (g)): o `esquema` com que o documento se grava = o menor leitor que o entende. 2 se alguma
/// entrada (também nas cópias de origem, em qualquer nível) é de croqui com medida `corda` ou `flecha`, ou está em
/// `cm` (crítica da F4); senão 1.
pub fn esquema_do_documento(entradas: &[EntradaVinculada]) -> u32 {
    fn usa(es: &[EntradaVinculada]) -> bool {
        es.iter().any(|e| {
            e.unidade == Unidade::Cm
                || match &e.procedencia {
                    Procedencia::Croqui(c) => matches!(c.medida, MedidaCroqui::Corda | MedidaCroqui::Flecha),
                    Procedencia::Calculo(o) => usa(&o.entradas),
                    _ => false,
                }
        })
    }
    if usa(entradas) {
        2
    } else {
        1
    }
}

/// F5 (contrato-f5, (g)): o `esquema` a gravar. 3 no documento de modelo da F5 (energia, energia pelo ensaio, ΔV) ou
/// com unidade de rigidez ou de energia, também numa cópia de origem, em qualquer nível; senão, o da F4.
pub fn esquema_do(modelo_id: &str, entradas: &[EntradaVinculada]) -> u32 {
    fn da_f5(modelo_id: &str, es: &[EntradaVinculada]) -> bool {
        modelos::da_f5(modelo_id)
            || es.iter().any(|e| {
                matches!(
                    e.unidade,
                    Unidade::KnM | Unidade::LbIn | Unidade::NM | Unidade::KnM2 | Unidade::LbIn2 | Unidade::NM2 | Unidade::Kj | Unidade::J
                ) || matches!(&e.procedencia, Procedencia::Calculo(o) if da_f5(&o.modelo_id, &o.entradas))
            })
    }
    if da_f5(modelo_id, entradas) {
        3
    } else {
        esquema_do_documento(entradas)
    }
}

/// O cálculo inteiro. `Err` só para falha que não é do pedido.
pub fn calcular(pedido: &PedidoCalculo, ctx: &Contexto) -> Result<Calculado> {
    calcular_com(pedido, ctx, modelos::achar, motor::resolver)
}

/// `calcular` com o registro e o motor por parâmetro.
pub(super) fn calcular_com(pedido: &PedidoCalculo, ctx: &Contexto, achar: Achar, resolver: Resolver) -> Result<Calculado> {
    let versoes = Versoes { sicro: ctx.versao_sicro.to_string(), motor: VERSAO_MOTOR, biblioteca: ctx.biblioteca.versao.clone() };
    let problemas = validar_com(pedido, achar);
    if !problemas.is_empty() {
        return Ok(recusado(problemas, versoes));
    }
    match resolver_e_montar(pedido, ctx, achar, resolver) {
        Ok(r) => Ok(Calculado { estado: EstadoCalculo::Calculado, resultado: Some(r), problemas: Vec::new(), versoes }),
        Err(e) => match problema_do_erro(&e) {
            Some(a) => Ok(recusado(vec![a], versoes)),
            None => Err(e),
        },
    }
}

fn recusado(problemas: Vec<Aviso>, versoes: Versoes) -> Calculado {
    let so_falta = problemas.iter().all(|a| a.codigo == codigo::FALTA_ENTRADA);
    Calculado { estado: if so_falta { EstadoCalculo::Incompleto } else { EstadoCalculo::Invalido }, resultado: None, problemas, versoes }
}

fn resolver_e_montar(pedido: &PedidoCalculo, ctx: &Contexto, achar: Achar, resolver: Resolver) -> Result<ResultadoCalculo> {
    let problema = problema_de(pedido.modelo_id, pedido.modelo_versao, pedido.entradas, pedido.config.semente, achar, 0)?;
    let desc = problema.modelo.descricao();
    let principal = indice_principal(&desc, &problema.forma)?;
    // F3: o balanço das outras saídas principais (modelo de uma principal: lista vazia, nada muda)
    let outras: Vec<usize> = posicoes_principais(&desc, &problema.forma).into_iter().filter(|j| *j != principal).collect();
    let mut condicoes = Vec::with_capacity(pedido.config.condicoes.len() + 1);
    for c in &condicoes_do_calculo(&desc, pedido.config) {
        let saida = problema.forma.saida(&c.saida, c.item).ok_or_else(|| avisos::erro(codigo::CONFIG_INVALIDA, &c.chave))?;
        condicoes.push(CondicaoSi { saida, operador: c.operador, valor: grandeza::para_si(c.unidade, c.valor) });
    }
    let bruto = resolver(&motor::Pedido { problema: &problema, n: pedido.config.n, condicoes: &condicoes, principal })?;
    let gums = motor::gum_das_saidas(&problema, &outras)?;
    montar_com(pedido, &problema, &bruto, &gums, ctx)
}

/// Erro do motor ou da montagem que é do pedido (código de erro do catálogo, menos `nao_implementado`) vira
/// problema; o detalhe "entrada <chave> <item>" ou "origem <chave> <item>" (o do motor) cita a entrada.
fn problema_do_erro(e: &SicroError) -> Option<Aviso> {
    let SicroError::Validation(m) = e else { return None };
    let (cod, detalhe) = m.split_once(": ").unwrap_or((m.as_str(), ""));
    if cod == codigo::NAO_IMPLEMENTADO || avisos::ordem(cod) == avisos::CATALOGO.len() || avisos::nivel(cod) != Nivel::Erro {
        return None;
    }
    let entrada = detalhe
        .strip_prefix("entrada ")
        .or_else(|| detalhe.strip_prefix("origem "))
        .and_then(|r| r.rsplit_once(' '))
        .and_then(|(chave, item)| Some((chave, item.parse::<u32>().ok()?)));
    Some(match entrada {
        Some((chave, item)) => avisos::aviso_da_entrada(cod, chave, item),
        None => avisos::aviso(cod),
    })
}

/// Montagem com o resultado bruto que não bate com a forma: falha do motor, não do pedido.
fn incoerente() -> SicroError {
    avisos::nao_implementado("resultado bruto incoerente com a forma")
}

/// Posição (na forma) da primeira saída de papel `principal`, item 0 (a de `saida_principal`).
fn indice_principal(desc: &DescricaoModelo, forma: &Forma) -> Result<usize> {
    desc.saidas
        .iter()
        .find(|s| s.papel == PapelSaida::Principal)
        .and_then(|s| forma.saida(&s.chave, 0))
        .ok_or_else(|| avisos::erro(codigo::MODELO_DESCONHECIDO, "sem saída principal"))
}

/// F3: posições (na forma) de todas as saídas de papel `principal`, de todos os itens, na ordem canônica. Nos
/// modelos da F0 à F2 é uma só, a de `indice_principal`.
pub(crate) fn posicoes_principais(desc: &DescricaoModelo, forma: &Forma) -> Vec<usize> {
    forma
        .saidas()
        .iter()
        .enumerate()
        .filter(|(_, (c, _))| desc.saidas.iter().any(|s| &s.chave == c && s.papel == PapelSaida::Principal))
        .map(|(j, _)| j)
        .collect()
}

/// De onde vem a incerteza de uma entrada válida (contrato, (c) regra das procedências).
pub fn incerteza_da_entrada(e: &EntradaVinculada) -> OrigemIncerteza {
    let fixa = matches!(e.distribuicao, Distribuicao::Fixo { .. });
    let da_fonte = match &e.procedencia {
        Procedencia::Padrao => return OrigemIncerteza::Nenhuma,
        Procedencia::Calculo(_) => true,
        // a distribuição da cópia; outra por cima do centro fixo da entrada é do perito
        Procedencia::Biblioteca(b) => e.distribuicao == b.entrada.distribuicao,
        // a normal do intervalo gravado; sem intervalo útil, o que houver é do perito
        Procedencia::Video(v) => e.distribuicao == medida::distribuicao_do_video(v),
        Procedencia::Informado(_) | Procedencia::Croqui(_) => false,
    };
    match (fixa, da_fonte) {
        (true, _) => OrigemIncerteza::Nenhuma,
        (false, true) => OrigemIncerteza::DaFonte,
        (false, false) => OrigemIncerteza::Informada,
    }
}

/// O cenário "base" do resultado.
pub fn cenario_base(r: &ResultadoCalculo) -> Option<&ResultadoCenario> {
    r.cenarios.iter().find(|c| c.chave == CENARIO_BASE)
}

/// A saída principal do cenário: a primeira de papel `principal` na descrição, item 0.
pub fn saida_principal<'a>(c: &'a ResultadoCenario, modelo: &DescricaoModelo) -> Option<&'a ResultadoSaida> {
    let d = modelo.saidas.iter().find(|s| s.papel == PapelSaida::Principal)?;
    c.saidas.iter().find(|s| s.chave == d.chave && s.item == 0)
}

/// F3: todas as saídas principais do cenário, na ordem em que estão nele (a canônica): na F0 à F2 só a de
/// `saida_principal`; no momentum em 2D, a velocidade de cada veículo.
pub fn saidas_principais<'a>(c: &'a ResultadoCenario, modelo: &DescricaoModelo) -> Vec<&'a ResultadoSaida> {
    c.saidas.iter().filter(|s| modelo.saidas.iter().any(|d| d.chave == s.chave && d.papel == PapelSaida::Principal)).collect()
}

/// Resumo da linha da lista: "113,2 km/h · 104,1–122,3" (central e intervalo de 95 % da saída principal do
/// cenário base); sem incerteza, só "113,2 km/h". `None` sem saída principal.
// F2: na conclusão `evitabilidade`, com incerteza, "<probabilidade do critério> · <margem central>" ("> 99 % · 4,68 m");
// sem incerteza, só a margem. Os outros modelos, como na F0.
pub fn destaque(r: &ResultadoCalculo, modelo: &DescricaoModelo) -> Option<String> {
    let base = cenario_base(r)?;
    let s = saida_principal(base, modelo)?;
    let central = formato::com_unidade(&s.central.t, s.unidade);
    if modelo.conclusao == TipoConclusao::Momentum || modelo.conclusao == TipoConclusao::DeltaV {
        // F3 (contrato-f3, (h)): os centrais das principais, na ordem dos itens ("108,7 km/h · 65,6 km/h")
        let partes: Vec<String> = saidas_principais(base, modelo).iter().map(|x| formato::com_unidade(&x.central.t, x.unidade)).collect();
        // F5 (contrato-f5, (j)): o ΔV com o prefixo, para não se ler como velocidade de tráfego
        let prefixo = if modelo.conclusao == TipoConclusao::DeltaV { format!("{DESTAQUE_DELTA_V} ") } else { String::new() };
        return Some(format!("{prefixo}{}", partes.join(" · ")));
    }
    if modelo.conclusao == TipoConclusao::Evitabilidade {
        let p = base.probabilidades.iter().find(|p| p.chave == CONDICAO_EVITAVEL).filter(|_| s.desvio.v > 0.0);
        return Some(p.map_or_else(|| central.clone(), |p| format!("{} · {central}", p.texto)));
    }
    let texto = if s.desvio.v > 0.0 { format!("{central} · {}", formato::faixa_curta(&s.percentis.p2_5.t, &s.percentis.p97_5.t)) } else { central };
    // F4 (crítica): na lista, sob "Qual era a velocidade?", a da curva não se lê como velocidade de veículo
    Some(if modelo.id == modelos::curva::ID {
        format!("{DESTAQUE_CURVA} {texto}")
    } else if modelos::energia::da_energia(&modelo.id) {
        // F5 (contrato-f5, (j)): a EBS com o prefixo ("EBS 42,6 km/h · 41,8–43,8")
        format!("{DESTAQUE_EBS} {texto}")
    } else {
        texto
    })
}

/// Fecho F5 (pendência 1, ordem do dono de 27/11): na lista, o destaque das duas principais diz o veículo por extenso
/// ("Veículo 1 108,7 km/h · Veículo 2 65,64 km/h"; no ΔV, "ΔV Veículo 1 … · Veículo 2 …"). Só na leitura da lista: a
/// coluna gravada no banco e o PDF seguem com `destaque`, e assim vale também para as linhas gravadas pela F3.
pub fn destaque_na_lista(modelo_id: &str, gravado: Option<String>) -> Option<String> {
    let g = gravado?;
    let prefixo = format!("{DESTAQUE_DELTA_V} ");
    let (prefixo, resto) = match modelo_id {
        modelos::momentum_plano::ID => ("", g.as_str()),
        modelos::delta_v::ID => match g.strip_prefix(&prefixo) {
            Some(r) => (prefixo.as_str(), r),
            None => return Some(g),
        },
        _ => return Some(g),
    };
    match resto.split(" · ").collect::<Vec<_>>()[..] {
        [v1, v2] => Some(format!("{prefixo}{VEICULO_NA_LISTA} 1 {v1} · {VEICULO_NA_LISTA} 2 {v2}")),
        _ => Some(g),
    }
}

/// Fecho F5 (pendência 3): diferença relativa de massa que o ΔV aceita contra a do cálculo de energia de origem.
pub const MASSA_TOLERANCIA: f64 = 1e-3;

/// Fecho F5 (pendência 1): o nome do item na lista, por extenso (nunca "V1").
pub const VEICULO_NA_LISTA: &str = "Veículo";

/// F5 (contrato-f5, (j)): os prefixos do destaque da velocidade equivalente de barreira e do ΔV na lista.
pub const DESTAQUE_EBS: &str = "EBS";
pub const DESTAQUE_DELTA_V: &str = "ΔV";

/// F4 (crítica): o prefixo do destaque da velocidade crítica da curva na lista ("crítica 63,2 km/h · 60,1–66,4").
pub const DESTAQUE_CURVA: &str = "crítica";

/// A ciência cobre o aviso: mesmo código, mesma entrada (chave e item) e, se o aviso conta alguma coisa (`n`),
/// a contagem não passa da que o perito viu.
fn cobre(c: &Ciencia, a: &Aviso) -> bool {
    c.codigo == a.codigo && c.chave == a.chave && c.item == a.item && a.n.is_none_or(|n| c.n.is_some_and(|visto| visto >= n))
}

/// O aviso tem ciência. Aviso que veio de um cálculo de origem (`origem`) não pede ciência aqui: a de lá veio na cópia.
pub fn ciente(a: &Aviso, ciencias: &[Ciencia]) -> bool {
    a.origem.is_some() || ciencias.iter().any(|c| cobre(c, a))
}

fn pede_ciencia(a: &Aviso) -> bool {
    a.nivel == Nivel::Pericial && a.origem.is_none()
}

/// Avisos periciais do resultado sem ciência (um por aviso: por código e por entrada).
pub fn pendentes(r: &ResultadoCalculo, ciencias: &[Ciencia]) -> u32 {
    r.avisos.iter().filter(|a| pede_ciencia(a) && !ciente(a, ciencias)).count() as u32
}

/// As ciências que ficam numa gravação: as do pedido que cobrem algum aviso pericial de `avisos` (os do
/// resultado novo e os de estado), sem repetir; com `avisos = None` (cálculo sem resultado: não há contra o que
/// conferir) ficam todas as do pedido. A que já estava gravada igual guarda o `ciente_em` dela; a nova é
/// carimbada com `agora` (o `ciente_em` que veio no pedido é ignorado).
pub fn ciencias_que_ficam(pedido: &[Ciencia], gravadas: &[Ciencia], avisos: Option<&[Aviso]>, agora: DateTime<Utc>) -> Vec<Ciencia> {
    let mesma = |a: &Ciencia, b: &Ciencia| a.codigo == b.codigo && a.chave == b.chave && a.item == b.item && a.n == b.n;
    let mut ficam: Vec<Ciencia> = Vec::new();
    for c in pedido {
        let cobre_algum = avisos.is_none_or(|avisos| avisos.iter().any(|a| pede_ciencia(a) && cobre(c, a)));
        if !cobre_algum || ficam.iter().any(|f| mesma(f, c)) {
            continue;
        }
        let ciente_em = gravadas.iter().find(|g| mesma(g, c)).map_or_else(|| agora.to_rfc3339_opts(chrono::SecondsFormat::Secs, true), |g| g.ciente_em.clone());
        ficam.push(Ciencia { ciente_em, ..c.clone() })
    }
    ficam
}

/// Aviso de tela `fora_da_biblioteca` (de estado: não entra no resultado gravado nem no PDF): entrada de topo
/// informada pelo perito cujo valor central, em SI, cai fora da envoltória das faixas (`biblioteca::faixas_de`)
/// das grandezas de biblioteca que abastecem a entrada. Sem faixa para a entrada, nada.
pub fn fora_da_biblioteca(entradas: &[EntradaVinculada], r: &ResultadoCalculo, modelo: &DescricaoModelo, faixas: &[FaixaBiblioteca]) -> Vec<Aviso> {
    let Some(base) = cenario_base(r) else { return Vec::new() };
    let mut avisos = Vec::new();
    for e in entradas {
        let (Procedencia::Informado(_), Some(d)) = (&e.procedencia, modelo.entradas.iter().find(|d| d.chave == e.chave)) else { continue };
        let Some(resumo) = base.entradas.iter().find(|x| x.chave == e.chave && x.item == e.item) else { continue };
        let mut envoltoria: Option<(f64, f64)> = None;
        for f in faixas.iter().filter(|f| d.biblioteca.contains(&f.grandeza)) {
            envoltoria = Some(envoltoria.map_or((f.min, f.max), |(a, b)| (if f.min < a { f.min } else { a }, if f.max > b { f.max } else { b })));
        }
        let central = grandeza::para_si(resumo.unidade, resumo.central.v);
        // envoltória de um ponto (uma constante de convenção, como a gravidade normal) não é faixa: não acusa
        if envoltoria.is_some_and(|(min, max)| min < max && (central < min || central > max)) {
            avisos.push(avisos::aviso_da_entrada(codigo::FORA_DA_BIBLIOTECA, &e.chave, e.item));
        }
    }
    avisos
}

// ---------------------------------------------------------------------------
// Validação (contrato, (c): regra das procedências e ordem dos erros)

/// `validar` com o registro por parâmetro.
pub(super) fn validar_com(pedido: &PedidoCalculo, achar: Achar) -> Vec<Aviso> {
    let Some(modelo) = achar(pedido.modelo_id, pedido.modelo_versao) else {
        return vec![avisos::aviso(codigo::MODELO_DESCONHECIDO)];
    };
    let desc = modelo.descricao();
    let Ok(forma) = forma_de(&desc, pedido.entradas) else {
        return vec![avisos::aviso(codigo::MODELO_DESCONHECIDO)];
    };
    let mut problemas = Vec::new();
    if !config_valida(pedido.config, &desc, &forma) {
        problemas.push(avisos::aviso(codigo::CONFIG_INVALIDA));
    }
    if !pedido.cenarios.is_empty() || !pedido.config.correlacoes.is_empty() {
        problemas.push(avisos::aviso(codigo::NAO_SUPORTADO));
    }
    let mut arvore = Arvore { sementes: vec![pedido.config.semente], entradas: pedido.entradas.len() };
    for (k, e) in pedido.entradas.iter().enumerate() {
        if let Some(c) = erro_da_entrada(pedido.entradas, k, &desc, &forma, achar, Some(&mut arvore)) {
            problemas.push(avisos::aviso_da_entrada(c, &e.chave, e.item));
        }
    }
    for (chave, item) in forma.entradas() {
        if !pedido.entradas.iter().any(|e| &e.chave == chave && e.item == *item) {
            problemas.push(avisos::aviso_da_entrada(codigo::FALTA_ENTRADA, chave, *item));
        }
    }
    // F5 (contrato-f5, (d)): A e B dados só entram sem incerteza (sorteados em separado, o par se desfaria)
    for e in pedido.entradas.iter().filter(|e| modelo.entradas_sem_incerteza().contains(&e.chave.as_str())) {
        if !matches!(e.distribuicao, Distribuicao::Fixo { .. }) && !problemas.iter().any(|p| p.chave.as_deref() == Some(e.chave.as_str()) && p.item == Some(e.item)) {
            problemas.push(avisos::aviso_da_entrada(codigo::ENTRADA_INVALIDA, &e.chave, e.item));
        }
    }
    problemas
}

/// Forma do cálculo: em cada grupo repetível, os itens que as entradas citam dentro do `max` (no mínimo o `min`); as
/// entradas além do `max` (F2, O3), fora da forma, são recusadas, e só elas. Num grupo com tipos (F1), o tipo
/// de cada item sai das entradas que ele tem (`modelo::tipo_do_item`).
fn forma_de(desc: &DescricaoModelo, entradas: &[EntradaVinculada]) -> Result<Forma> {
    let itens: Vec<(&str, Vec<usize>)> = desc
        .grupos
        .iter()
        .map(|g| {
            let do_grupo = |e: &&EntradaVinculada| desc.entradas.iter().any(|d| d.chave == e.chave && d.grupo.as_deref() == Some(g.chave.as_str()));
            // só os itens dentro do teto contam (no máximo o `max`, sem alocar pelo item pedido); as entradas além
            // dele ficam fora da forma e são recusadas, sem criar itens vazios até o teto (revisão do P3)
            let n = entradas.iter().filter(do_grupo).filter(|e| e.item < g.max).map(|e| e.item + 1).max().unwrap_or(g.min).max(g.min);
            let tipos = (0..n)
                .map(|k| {
                    let presentes: Vec<&str> = entradas.iter().filter(do_grupo).filter(|e| e.item == k).map(|e| e.chave.as_str()).collect();
                    super::modelo::tipo_do_item(desc, g, &presentes)
                })
                .collect();
            (g.chave.as_str(), tipos)
        })
        .collect();
    let forma = Forma::com_tipos(desc, &itens).or_else(|_| Forma::nova(desc, &[]))?;
    let comuns = comuns_de(desc, &forma, entradas);
    Ok(forma.clone().com_comuns(comuns).unwrap_or(forma))
}

/// Coeficiente comum (contrato-f1, (e)): a entrada de grupo com grandeza de biblioteca e com incerteza que é igual
/// (unidade, distribuição e procedência) à de mesma chave num item anterior usa o sorteio da primeira delas. Fora
/// de grupo, ou sem igual, a própria posição.
fn comuns_de(desc: &DescricaoModelo, forma: &Forma, entradas: &[EntradaVinculada]) -> Vec<usize> {
    let lista = forma.entradas();
    let doc: Vec<Option<&EntradaVinculada>> = lista.iter().map(|(c, i)| entradas.iter().find(|e| &e.chave == c && e.item == *i)).collect();
    let candidata = |i: usize| {
        let d = desc.entradas.iter().find(|d| d.chave == lista[i].0);
        d.is_some_and(|d| d.grupo.is_some() && !d.biblioteca.is_empty())
            && doc[i].is_some_and(|e| incerteza_da_entrada(e) != OrigemIncerteza::Nenhuma)
    };
    let igual = |a: &EntradaVinculada, b: &EntradaVinculada| a.unidade == b.unidade && a.distribuicao == b.distribuicao && a.procedencia == b.procedencia;
    (0..lista.len())
        .map(|i| {
            let Some(e) = doc[i].filter(|_| candidata(i)) else { return i };
            (0..i).find(|&j| lista[j].0 == lista[i].0 && candidata(j) && doc[j].is_some_and(|x| igual(x, e))).unwrap_or(i)
        })
        .collect()
}

fn config_valida(c: &ConfigCalculo, desc: &DescricaoModelo, forma: &Forma) -> bool {
    let condicao_valida = |k: usize| {
        let x = &c.condicoes[k];
        desc.saidas.iter().find(|s| s.chave == x.saida).is_some_and(|s| grandeza::aceita(s.grandeza, x.unidade))
            && forma.saida(&x.saida, x.item).is_some()
            && grandeza::linear(x.unidade)
            && x.valor.is_finite()
            && !c.condicoes[..k].iter().any(|y| y.chave == x.chave)
    };
    // F2: o modelo de evitabilidade não aceita condição do perito (a dele é o critério)
    // fecho F5 (pendência 5): nem os três da F5 (um limite em km/h sobre a EBS ou o ΔV não tem sentido pericial)
    let sem_condicao_do_perito = (desc.conclusao != TipoConclusao::Evitabilidade && !modelos::da_f5(&desc.id)) || c.condicoes.is_empty();
    (N_MIN..=N_MAX).contains(&c.n)
        && c.semente <= SEMENTE_MAX
        && c.condicoes.len() <= CONDICOES_MAX
        && sem_condicao_do_perito
        && (0..c.condicoes.len()).all(condicao_valida)
}

/// Primeiro erro da entrada `k` de `entradas`, na ordem de (c). `arvore` = as regras da árvore de origens
/// (profundidade, tamanho, sementes), só no cálculo de topo; nas entradas da cópia de uma origem vale o resto.
fn erro_da_entrada(
    entradas: &[EntradaVinculada],
    k: usize,
    desc: &DescricaoModelo,
    forma: &Forma,
    achar: Achar,
    arvore: Option<&mut Arvore>,
) -> Option<&'static str> {
    let e = &entradas[k];
    let Some(d) = desc.entradas.iter().find(|d| d.chave == e.chave) else {
        return Some(codigo::ENTRADA_DESCONHECIDA);
    };
    let de_calculo = matches!(e.procedencia, Procedencia::Calculo(_));
    if entradas[..k].iter().any(|x| x.chave == e.chave && x.item == e.item)
        || forma.entrada(&e.chave, e.item).is_none()
        || de_calculo != matches!(e.distribuicao, Distribuicao::Encadeada)
        || distribuicao::validar(&e.distribuicao).is_err()
        || !suporte_no_dominio(&e.distribuicao, e.unidade, &d.dominio)
    {
        return Some(codigo::ENTRADA_INVALIDA);
    }
    if !unidade_aceita(e, d) {
        return Some(codigo::UNIDADE_INVALIDA);
    }
    if !d.procedencias.contains(&tipo_de(&e.procedencia)) {
        return Some(codigo::PROCEDENCIA_INVALIDA);
    }
    let aceita = match &e.procedencia {
        Procedencia::Padrao => d.padrao.as_ref().is_some_and(|p| p.distribuicao == e.distribuicao),
        Procedencia::Informado(_) => true,
        Procedencia::Biblioteca(b) => {
            if !d.biblioteca.contains(&b.entrada.grandeza) {
                return Some(codigo::ORIGEM_INVALIDA);
            }
            // a da cópia; ou, sobre um valor fixo da fonte, a incerteza do perito em torno dele
            e.distribuicao == b.entrada.distribuicao || matches!(b.entrada.distribuicao, Distribuicao::Fixo { valor } if em_torno(&e.distribuicao, valor))
        }
        // F4 (contrato-f4, (e)): corda e flecha só na entrada que as pede; a que pede uma delas não aceita outra medida
        Procedencia::Croqui(c) if !modelos::medida_aceita(&desc.id, &e.chave, &c.medida) => return Some(codigo::ORIGEM_INVALIDA),
        Procedencia::Croqui(c) => match medida::distancia_da_copia(c) {
            Err(_) => return Some(codigo::ORIGEM_INVALIDA),
            Ok(m) => c.tracado_m == m.tracado_m && fixo_ou_em_torno(&e.distribuicao, m.distancia_m),
        },
        Procedencia::Video(v) => match medida::intervalo_util(v) {
            Some(_) => e.distribuicao == medida::distribuicao_do_video(v),
            None => fixo_ou_em_torno(&e.distribuicao, v.valor),
        },
        Procedencia::Calculo(c) => {
            if let Some(erro) = arvore.and_then(|a| a.conferir(c)) {
                return Some(erro);
            }
            return (!copia_coerente(c, d, achar)).then_some(codigo::ORIGEM_INVALIDA);
        }
    };
    (!aceita).then_some(codigo::VALOR_ALTERADO)
}

/// Unidade da tabela das procedências: o cálculo de origem chega no SI da grandeza; o resto, numa das unidades
/// da entrada, e o padrão, a biblioteca, o croqui e o vídeo, na unidade do que foi lido.
fn unidade_aceita(e: &EntradaVinculada, d: &DescricaoEntrada) -> bool {
    let u = e.unidade;
    match &e.procedencia {
        Procedencia::Calculo(_) => u == grandeza::si_de(d.grandeza),
        p => {
            d.unidades.contains(&u)
                && match p {
                    Procedencia::Padrao => d.padrao.as_ref().is_none_or(|v| v.unidade == u),
                    Procedencia::Biblioteca(b) => u == b.entrada.unidade,
                    Procedencia::Croqui(_) => u == Unidade::M,
                    Procedencia::Video(v) => u == if v.medida == TipoMedidaVideo::Velocidade { Unidade::KmH } else { Unidade::M },
                    Procedencia::Informado(_) | Procedencia::Calculo(_) => true,
                }
        }
    }
}

fn tipo_de(p: &Procedencia) -> TipoProcedencia {
    match p {
        Procedencia::Padrao => TipoProcedencia::Padrao,
        Procedencia::Informado(_) => TipoProcedencia::Informado,
        Procedencia::Biblioteca(_) => TipoProcedencia::Biblioteca,
        Procedencia::Croqui(_) => TipoProcedencia::Croqui,
        Procedencia::Video(_) => TipoProcedencia::Video,
        Procedencia::Calculo(_) => TipoProcedencia::Calculo,
    }
}

fn no_dominio(x: f64, d: &Dominio) -> bool {
    (if d.min_aberto { x > d.min } else { x >= d.min }) && (if d.max_aberto { x < d.max } else { x <= d.max })
}

/// Os limites de suporte que a distribuição tem (mínimo e máximo da uniforme e da triangular, os cortes da normal
/// truncada), em SI, ficam no domínio da entrada.
fn suporte_no_dominio(dist: &Distribuicao, unidade: Unidade, d: &Dominio) -> bool {
    let (a, b) = match *dist {
        Distribuicao::Uniforme { min, max } | Distribuicao::Triangular { min, max, .. } => (Some(min), Some(max)),
        Distribuicao::Normal { min, max, .. } => (min, max),
        Distribuicao::Fixo { .. } | Distribuicao::Encadeada => (None, None),
    };
    [a, b].into_iter().flatten().all(|x| no_dominio(grandeza::para_si(unidade, x), d))
}

/// A incerteza do perito em torno de um valor lido `v`: normal de média `v` (truncada: o corte contém `v`, emenda
/// do fecho), ou faixa que contém `v`.
fn em_torno(dist: &Distribuicao, v: f64) -> bool {
    match *dist {
        Distribuicao::Normal { media, min, max, .. } => media == v && min.is_none_or(|a| a <= v) && max.is_none_or(|b| v <= b),
        Distribuicao::Uniforme { min, max } | Distribuicao::Triangular { min, max, .. } => min <= v && v <= max,
        Distribuicao::Fixo { .. } | Distribuicao::Encadeada => false,
    }
}

fn fixo_ou_em_torno(dist: &Distribuicao, v: f64) -> bool {
    *dist == Distribuicao::Fixo { valor: v } || em_torno(dist, v)
}

/// O que a árvore de origens já tem: as sementes (a do topo primeiro) e o total de entradas.
struct Arvore {
    sementes: Vec<u64>,
    entradas: usize,
}

impl Arvore {
    /// Acrescenta a árvore de uma entrada de topo: `encadeamento` além de `PROFUNDIDADE_MAX` níveis de origem ou de
    /// `ENTRADAS_MAX` entradas; `semente_repetida` com a mesma semente em dois cálculos (como o motor, que não tem o
    /// id do cálculo: a mesma origem lida duas vezes também conta).
    fn conferir(&mut self, c: &ProcCalculo) -> Option<&'static str> {
        let mut nos = Vec::new();
        if !nos_da_origem(c, 1, &mut nos) {
            return Some(codigo::ENCADEAMENTO);
        }
        for (_, n) in &nos {
            self.entradas = self.entradas.saturating_add(*n);
        }
        if self.entradas > ENTRADAS_MAX {
            return Some(codigo::ENCADEAMENTO);
        }
        let mut repetida = false;
        for (s, _) in nos {
            repetida |= self.sementes.contains(&s);
            self.sementes.push(s);
        }
        repetida.then_some(codigo::SEMENTE_REPETIDA)
    }
}

/// Semente e número de entradas de cada cálculo da árvore de `c`, que está `nivel` níveis abaixo do topo; falso
/// além de `PROFUNDIDADE_MAX` (a origem direta é o nível 1).
fn nos_da_origem(c: &ProcCalculo, nivel: u32, nos: &mut Vec<(u64, usize)>) -> bool {
    if nivel > PROFUNDIDADE_MAX {
        return false;
    }
    nos.push((c.semente, c.entradas.len()));
    c.entradas.iter().all(|e| match &e.procedencia {
        Procedencia::Calculo(o) => nos_da_origem(o, nivel + 1, nos),
        _ => true,
    })
}

/// A cópia é a de um cálculo válido lido inteiro: modelo conhecido; a saída existe e tem a grandeza da entrada;
/// as entradas dela passam pela mesma tabela e não falta nenhuma; uma linha de resumo por entrada, na ordem
/// canônica; todo aviso pericial com ciência. A profundidade já foi conferida no topo.
fn copia_coerente(c: &ProcCalculo, d: &DescricaoEntrada, achar: Achar) -> bool {
    let Some(m) = achar(&c.modelo_id, c.modelo_versao) else { return false };
    let od = m.descricao();
    let Ok(forma) = forma_de(&od, &c.entradas) else { return false };
    c.semente <= SEMENTE_MAX
        && super::ponte::encadeavel(&c.modelo_id, &c.saida)
        && od.saidas.iter().any(|s| s.chave == c.saida && s.grandeza == d.grandeza)
        && forma.saida(&c.saida, c.item).is_some()
        && (0..c.entradas.len()).all(|k| erro_da_entrada(&c.entradas, k, &od, &forma, achar, None).is_none())
        && forma.entradas().iter().all(|(ch, it)| c.entradas.iter().any(|e| &e.chave == ch && e.item == *it))
        && c.resumo.len() == forma.entradas().len()
        && c.resumo.iter().zip(forma.entradas()).all(|(r, (ch, it))| &r.chave == ch && r.item == *it)
        && c.avisos.iter().all(|a| a.nivel != Nivel::Pericial || ciente(a, &c.ciencias))
}

// ---------------------------------------------------------------------------
// Problema do motor

/// Problema de um cálculo (o de topo em `nivel` 0; a origem de uma entrada encadeada, um nível abaixo, com a
/// semente e as entradas da cópia).
pub(super) fn problema_de(id: &str, versao: u32, entradas: &[EntradaVinculada], semente: u64, achar: Achar, nivel: u32) -> Result<Problema> {
    if nivel > PROFUNDIDADE_MAX {
        return Err(avisos::erro(codigo::ENCADEAMENTO, ""));
    }
    let modelo = achar(id, versao).ok_or_else(|| avisos::erro(codigo::MODELO_DESCONHECIDO, id))?;
    let desc = modelo.descricao();
    let forma = forma_de(&desc, entradas)?;
    let mut lista = Vec::with_capacity(forma.entradas().len());
    for (chave, item) in forma.entradas() {
        let e = entradas.iter().find(|e| &e.chave == chave && e.item == *item).ok_or_else(|| avisos::erro(codigo::FALTA_ENTRADA, chave))?;
        let d = desc.entradas.iter().find(|d| &d.chave == chave).ok_or_else(|| avisos::erro(codigo::ENTRADA_DESCONHECIDA, chave))?;
        let fonte = match (&e.procedencia, &e.distribuicao) {
            (Procedencia::Calculo(c), Distribuicao::Encadeada) => {
                let origem = problema_de(&c.modelo_id, c.modelo_versao, &c.entradas, c.semente, achar, nivel + 1)?;
                let saida = origem.forma.saida(&c.saida, c.item).ok_or_else(|| avisos::erro(codigo::ORIGEM_INVALIDA, &c.saida))?;
                Fonte::Encadeada { origem: Box::new(origem), saida }
            }
            (Procedencia::Calculo(_), _) | (_, Distribuicao::Encadeada) => return Err(avisos::erro(codigo::ENTRADA_INVALIDA, chave)),
            (_, dist) => Fonte::Parametrica(dist.clone()),
        };
        lista.push(EntradaMotor { chave: chave.clone(), item: *item, unidade: e.unidade, fonte, dominio: d.dominio });
    }
    Ok(Problema { modelo, forma, entradas: lista, semente })
}

// ---------------------------------------------------------------------------
// Montagem (contrato, D-A e D-R)

/// Uma entrada na unidade em que a linha a mostra: a da entrada; a encadeada (em SI no motor) na primeira
/// unidade proporcional da descrição.
struct Linha<'a> {
    e: &'a EntradaVinculada,
    d: &'a DescricaoEntrada,
    m: &'a EntradaMotor,
    encadeada: bool,
    unidade: Unidade,
    /// valor central e incerteza-padrão na `unidade`
    x: f64,
    u: f64,
    x_si: f64,
    /// faixa do `Bruto` (a da encadeada em SI)
    faixa: (f64, f64),
    /// casas pela incerteza (D-A); `None` sem incerteza
    casas: Option<i32>,
}

impl<'a> Linha<'a> {
    fn nova(e: &'a EntradaVinculada, d: &'a DescricaoEntrada, m: &'a EntradaMotor, b: &Bruto, i: usize) -> Self {
        let encadeada = matches!(e.procedencia, Procedencia::Calculo(_));
        let unidade = if encadeada {
            d.unidades.iter().copied().find(|u| grandeza::linear(*u)).unwrap_or_else(|| grandeza::si_de(d.grandeza))
        } else {
            e.unidade
        };
        let exibir = |v: f64| if encadeada { grandeza::de_si(unidade, v) } else { v };
        let x = if encadeada { exibir(b.centrais_si[i]) } else { b.centrais[i] };
        let u = exibir(b.gum.linhas[i].incerteza);
        Linha { e, d, m, encadeada, unidade, x, u, x_si: b.centrais_si[i], faixa: b.faixas[i], casas: formato::casas_pela_incerteza(u) }
    }

    /// Valor do `Bruto` na unidade da entrada (SI na encadeada) para a unidade da linha.
    fn exibir(&self, v: f64) -> f64 {
        if self.encadeada {
            grandeza::de_si(self.unidade, v)
        } else {
            v
        }
    }

    fn resumo(&self) -> EntradaResumo {
        let medida_lida = matches!(self.e.procedencia, Procedencia::Croqui(_) | Procedencia::Video(_) | Procedencia::Calculo(_));
        let (central, incerteza) = match self.casas {
            Some(c) => (formato::arredondar(self.x, c), formato::arredondar(self.u, c)),
            // sem incerteza: o digitado como foi digitado; o calculado, nas casas da unidade
            None if medida_lida => (formato::arredondar(self.x, grandeza::casas(self.unidade)), "0".to_string()),
            None => (formato::curto(self.x), "0".to_string()),
        };
        let casas = self.casas.unwrap_or_else(|| grandeza::casas(self.unidade));
        let faixa = match self.e.distribuicao {
            Distribuicao::Fixo { .. } => "fixo".to_string(),
            Distribuicao::Uniforme { min, max } | Distribuicao::Triangular { min, max, .. } => formato::faixa(&formato::curto(min), &formato::curto(max)),
            // o intervalo de 95 % adotado para a medida do vídeo
            Distribuicao::Normal { media, desvio, .. } if self.do_video() => {
                formato::faixa(&formato::arredondar(media - Z_975 * desvio, casas), &formato::arredondar(media + Z_975 * desvio, casas))
            }
            Distribuicao::Normal { .. } => format!("u = {incerteza}"),
            Distribuicao::Encadeada => {
                formato::faixa(&formato::arredondar(self.exibir(self.faixa.0), casas), &formato::arredondar(self.exibir(self.faixa.1), casas))
            }
        };
        EntradaResumo {
            chave: self.e.chave.clone(),
            item: self.e.item,
            unidade: self.unidade,
            central: Numero { v: self.x, t: central },
            faixa,
            incerteza: incerteza_da_entrada(self.e),
            incerteza_padrao: Numero { v: self.u, t: incerteza },
        }
    }

    fn do_video(&self) -> bool {
        matches!(&self.e.procedencia, Procedencia::Video(v) if medida::intervalo_util(v).is_some() && self.e.distribuicao == medida::distribuicao_do_video(v))
    }

    /// Símbolo da saída do cálculo de origem ("v"; saída de grupo com o índice do item, "v₂").
    fn simbolo_da_origem(&self) -> String {
        let Fonte::Encadeada { origem, saida } = &self.m.fonte else { return String::new() };
        let Some((chave, item)) = origem.forma.saidas().get(*saida) else { return String::new() };
        origem.modelo.descricao().saidas.into_iter().find(|s| &s.chave == chave).map_or_else(
            || chave.clone(),
            |s| simbolo_no_item(&s.simbolo, s.grupo.is_some().then_some(*item)).0,
        )
    }

    /// Passos de entrada da memória (D-R): o valor central, se a distribuição não é fixa nem normal sem corte, e a
    /// conversão para a unidade que os passos do modelo mostram. Entrada de grupo (F1): símbolo com o índice do item
    /// ("μ₁"; em Typst "μ_1") e rótulo com o item ("Distância · Trecho 2"); fora de grupo, como na F0.
    fn passos(&self, desc: &DescricaoModelo) -> Vec<PassoMemoria> {
        let item = self.d.grupo.is_some().then_some(self.e.item);
        let (s, st) = simbolo_no_item(&self.d.simbolo, item);
        let (s, st) = (s.as_str(), st.as_str());
        let descricao = if item.is_some() { rotulo_da_entrada(desc, &self.d.chave, self.e.item) } else { self.d.rotulo.clone() };
        let passo = |expressao: String, substituido: String, resultado: &str, typst: String| PassoMemoria {
            simbolo: s.to_string(),
            descricao: descricao.clone(),
            expressao,
            substituido,
            resultado: resultado.to_string(),
            typst,
        };
        let un = self.e.unidade;
        let xt = formato::memoria(if self.encadeada { self.x_si } else { self.x });
        let central = formato::com_unidade(&xt, un);
        let mut passos = Vec::new();
        match self.e.distribuicao {
            Distribuicao::Uniforme { min, max } => {
                let (a, b) = (formato::memoria(min), formato::memoria(max));
                passos.push(passo(
                    format!("{s} = (mín + máx)/2"),
                    format!("{s} = ({a} + {})/2", parenteses(&b)),
                    &central,
                    format!("{st} = ({} + {}) / 2 = {}", aspas(&a), aspas_e_parenteses(&b), aspas(&central)),
                ));
            }
            Distribuicao::Triangular { min, moda, max } => {
                let (a, m, b) = (formato::memoria(min), formato::memoria(moda), formato::memoria(max));
                passos.push(passo(
                    format!("{s} = (mín + mais provável + máx)/3"),
                    format!("{s} = ({a} + {} + {})/3", parenteses(&m), parenteses(&b)),
                    &central,
                    format!("{st} = ({} + {} + {}) / 3 = {}", aspas(&a), aspas_e_parenteses(&m), aspas_e_parenteses(&b), aspas(&central)),
                ));
            }
            Distribuicao::Normal { media, desvio, min, max } if min.is_some() || max.is_some() => {
                let corte = match (min, max) {
                    (Some(a), Some(b)) => format!("truncada de {} a {}", formato::memoria(a), formato::memoria(b)),
                    (Some(a), None) => format!("truncada no mínimo {}", formato::memoria(a)),
                    (None, Some(b)) => format!("truncada no máximo {}", formato::memoria(b)),
                    (None, None) => String::new(),
                };
                let substituido = format!("normal de média {} e desvio-padrão {}, {corte}", formato::memoria(media), formato::memoria(desvio));
                passos.push(passo(format!("{s} = média da normal truncada"), substituido, &central, format!("{st} = {}", aspas(&central))));
            }
            Distribuicao::Encadeada => {
                let substituido = format!("{s} = {} do cálculo de origem", self.simbolo_da_origem());
                passos.push(passo(format!("{s} = saída do cálculo de origem"), substituido, &central, format!("{st} = {}", aspas(&central))));
            }
            Distribuicao::Fixo { .. } | Distribuicao::Normal { .. } => {}
        }
        let graus = || formato::com_unidade(&formato::memoria(grandeza::de_si(Unidade::Grau, self.x_si)), Unidade::Grau);
        // fecho F4 (pendência 1): a superelevação da guinada e da curva mostra o e = tan φ que o passo da velocidade
        // usa (o mesmo texto: `formato::memoria` da mesma tangente); a θ dos outros modelos segue em arctan
        if self.d.chave == "e" && (desc.id == modelos::guinada::ID || desc.id == modelos::curva::ID) && matches!(un, Unidade::RampaPct | Unidade::Grau) {
            let r = formato::memoria(super::mat::tan(self.x_si));
            if un == Unidade::RampaPct {
                let typst = format!("{st} = {} div 100 = {}", aspas(&xt), aspas(&r));
                passos.push(passo(format!("{s} = rampa ÷ 100"), format!("{s} = {xt} ÷ 100"), &r, typst));
            } else {
                let typst = format!("{st} = tan({}) = {}", aspas(&central), aspas(&r));
                passos.push(passo(format!("{s} = tan φ"), format!("{s} = tan({central})"), &r, typst));
            }
            return passos;
        }
        match un {
            Unidade::KmH => {
                let r = formato::com_unidade(&formato::memoria(self.x_si), Unidade::MS);
                let typst = format!("{st} = {} div \"3,6\" = {}", aspas(&xt), aspas(&r));
                passos.push(passo(format!("{s} [m/s] = {s} [km/h] ÷ 3,6"), format!("{s} = {xt} ÷ 3,6"), &r, typst));
            }
            Unidade::Pct => {
                let r = formato::memoria(self.x_si);
                let typst = format!("{st} = {} div 100 = {}", aspas(&xt), aspas(&r));
                passos.push(passo(format!("{s} = {s} [%] ÷ 100"), format!("{s} = {xt} ÷ 100"), &r, typst));
            }
            Unidade::RampaPct => {
                let r = graus();
                let typst = format!("{st} = arctan({} div 100) = {}", aspas(&xt), aspas(&r));
                passos.push(passo(format!("{s} = arctan(rampa ÷ 100)"), format!("{s} = arctan({xt} ÷ 100)"), &r, typst));
            }
            Unidade::Rad => {
                let r = graus();
                let typst = format!("{st} = {} times 180 div pi = {}", aspas(&xt), aspas(&r));
                passos.push(passo(format!("{s} [°] = {s} [rad] × 180 ÷ π"), format!("{s} = {xt} × 180 ÷ π"), &r, typst));
            }
            // F4 (crítica): a flecha em cm
            Unidade::Cm => {
                let r = formato::com_unidade(&formato::memoria(self.x_si), Unidade::M);
                let typst = format!("{st} = {} div 100 = {}", aspas(&xt), aspas(&r));
                passos.push(passo(format!("{s} [m] = {s} [cm] ÷ 100"), format!("{s} = {xt} ÷ 100"), &r, typst));
            }
            // F5 (M7): rigidez e energia para o SI (lb/in e lb/in²: 1 lbf = 4,44822 N, 1 in = 0,0254 m)
            Unidade::KnM | Unidade::KnM2 | Unidade::Kj => {
                let (de, para) = match un {
                    Unidade::KnM => ("kN/m", Unidade::NM),
                    Unidade::KnM2 => ("kN/m²", Unidade::NM2),
                    _ => ("kJ", Unidade::J),
                };
                let r = formato::com_unidade(&formato::memoria(self.x_si), para);
                let typst = format!("{st} = {} times 1000 = {}", aspas(&xt), aspas(&r));
                passos.push(passo(format!("{s} [{}] = {s} [{de}] × 1000", grandeza::simbolo(para)), format!("{s} = {xt} × 1000"), &r, typst));
            }
            Unidade::LbIn => {
                let r = formato::com_unidade(&formato::memoria(self.x_si), Unidade::NM);
                let typst = format!("{st} = {} times \"4,44822\" div \"0,0254\" = {}", aspas(&xt), aspas(&r));
                passos.push(passo(format!("{s} [N/m] = {s} [lb/in] × 4,44822 ÷ 0,0254"), format!("{s} = {xt} × 4,44822 ÷ 0,0254"), &r, typst));
            }
            Unidade::LbIn2 => {
                let r = formato::com_unidade(&formato::memoria(self.x_si), Unidade::NM2);
                let typst = format!("{st} = {} times \"4,44822\" div \"0,0254\"^2 = {}", aspas(&xt), aspas(&r));
                passos.push(passo(format!("{s} [N/m²] = {s} [lb/in²] × 4,44822 ÷ 0,0254²"), format!("{s} = {xt} × 4,44822 ÷ 0,0254²"), &r, typst));
            }
            _ => {}
        }
        passos
    }
}

/// Número negativo que não abre a expressão nem um parêntese vai entre parênteses (D-R).
fn parenteses(t: &str) -> String {
    if t.starts_with(formato::MENOS) {
        format!("({t})")
    } else {
        t.to_string()
    }
}

/// Número e unidade na linha Typst: texto entre aspas (a vírgula não vira pontuação).
fn aspas(t: &str) -> String {
    format!("\"{t}\"")
}

fn aspas_e_parenteses(t: &str) -> String {
    if t.starts_with(formato::MENOS) {
        format!("({})", aspas(t))
    } else {
        aspas(t)
    }
}

/// Uma saída na unidade de exibição, todos os números nas casas de D-A; o histograma em toda saída principal
/// (o GUM e o balanço, na principal do motor, entram depois).
fn saida(chave: &str, item: u32, un: Unidade, b: &motor::SaidaBruta, principal: bool) -> ResultadoSaida {
    let x = |v: f64| grandeza::de_si(un, v);
    let (central, desvio) = (x(b.central), x(b.resumo.desvio));
    let casas = formato::casas_do_valor(central, desvio);
    let n = |v: f64| formato::numero(x(v), casas);
    let p = &b.resumo.percentis;
    ResultadoSaida {
        chave: chave.to_string(),
        item,
        unidade: un,
        central: formato::numero(central, casas),
        media: n(b.resumo.media),
        desvio: formato::numero(desvio, casas),
        minimo: n(b.resumo.minimo),
        maximo: n(b.resumo.maximo),
        percentis: Percentis { p2_5: n(p[0]), p5: n(p[1]), p25: n(p[2]), p50: n(p[3]), p75: n(p[4]), p95: n(p[5]), p97_5: n(p[6]) },
        histograma: principal.then(|| Histograma { min: x(b.histograma.0), max: x(b.histograma.1), contagens: b.histograma.2.clone() }),
        gum: None,
        balanco: Vec::new(),
    }
}

/// Conferência pelo GUM na unidade da saída: u_c e o intervalo `y_c ± Z_975·u_c` (D-P), nas casas da saída.
fn gum_da_saida(g: &motor::GumBruto, un: Unidade, casas: i32) -> ResumoGum {
    let n = |v: f64| formato::numero(grandeza::de_si(un, v), casas);
    let (min, max) = (g.central - Z_975 * g.incerteza_combinada, g.central + Z_975 * g.incerteza_combinada);
    ResumoGum { incerteza_combinada: n(g.incerteza_combinada), intervalo_min: n(min), intervalo_max: n(max) }
}

/// Balanço de incerteza (D-P, D-A): contribuição |Zᵢ| na unidade da saída; fração Zᵢ²/ΣZ² (0 com soma 0);
/// sensibilidade Zᵢ/u, com u na unidade em que a linha mostra a incerteza.
fn balanco(g: &motor::GumBruto, entradas: &[EntradaResumo], un: Unidade, casas: i32) -> Vec<LinhaBalanco> {
    let mut soma = 0.0;
    for z in g.linhas.iter().filter_map(|l| l.z) {
        soma += z * z;
    }
    g.linhas
        .iter()
        .zip(entradas)
        .map(|(l, e)| {
            let z = l.z.map(|z| grandeza::de_si(un, z));
            let u = e.incerteza_padrao.v;
            let sensibilidade = z.filter(|_| u > 0.0).map(|z| z / u);
            let fracao = match l.z {
                Some(z) if soma > 0.0 => z * z / soma,
                _ => 0.0,
            };
            LinhaBalanco {
                chave: e.chave.clone(),
                item: e.item,
                incerteza_padrao: e.incerteza_padrao.clone(),
                sensibilidade,
                sensibilidade_texto: sensibilidade.map(|c| formato::por_unidade(&formato::significativos(c, 3), un, e.unidade)),
                contribuicao: formato::numero(z.map_or(0.0, f64::abs), casas),
                fracao,
                fracao_texto: formato::fracao(fracao),
            }
        })
        .collect()
}

/// Probabilidade da condição `chave`: `k` favoráveis em `m` válidas, com o erro-padrão da simulação (D-E, D-A).
fn probabilidade(chave: &str, k: u32, m: u32) -> ResultadoCondicao {
    let p = if m > 0 { f64::from(k) / f64::from(m) } else { 0.0 };
    let erro_padrao = super::estatistica::erro_padrao_da_proporcao(k, m);
    // uma probabilidade estimada não tem erro zero: com nenhuma ou todas favoráveis o PDF mostra só "k de M"
    let erro_padrao_texto = if k == 0 || k == m { "—".to_string() } else { format!("{} %", formato::significativos(erro_padrao * 100.0, 2)) };
    ResultadoCondicao { chave: chave.to_string(), favoraveis: k, validas: m, p, erro_padrao, texto: formato::porcento(p), erro_padrao_texto }
}

/// Avisos do resultado, na ordem de (c): os do cálculo (regras de C1 e do modelo) por nível, código e entrada;
/// depois os das cópias das origens, com o título delas.
/// Grandezas de entrada com incerteza. F1 (E-1): a entrada que usa o sorteio de outra não é outra grandeza
/// (identidade sem grupo: nada muda). A ressalva `entradas_independentes` e a frase da conclusão usam esta conta.
fn grandezas_incertas(problema: &Problema, linhas: &[Linha]) -> usize {
    linhas.iter().enumerate().filter(|(i, l)| incerteza_da_entrada(l.e) != OrigemIncerteza::Nenhuma && problema.forma.comum(*i) == *i).count()
}

fn avisos_do_resultado(problema: &Problema, bruto: &Bruto, linhas: &[Linha], principal: usize, outras: &[(usize, &motor::GumBruto)]) -> Vec<Aviso> {
    let com_incerteza = |l: &Linha| incerteza_da_entrada(l.e) != OrigemIncerteza::Nenhuma;
    let incertas = grandezas_incertas(problema, linhas);
    let mut lista = Vec::new();
    for l in linhas {
        let (e, d) = (l.e, l.d);
        let mut sobre = |c: &str| lista.push(avisos::aviso_da_entrada(c, &e.chave, e.item));
        let no_padrao = matches!(e.procedencia, Procedencia::Padrao);
        let esperada = match d.incerteza_esperada {
            IncertezaEsperada::Sempre => true,
            IncertezaEsperada::ForaDoPadrao => !no_padrao,
            IncertezaEsperada::Nunca => false,
        };
        if esperada && matches!(e.distribuicao, Distribuicao::Fixo { .. }) {
            sobre(codigo::SEM_INCERTEZA);
        }
        match &e.procedencia {
            Procedencia::Informado(i) if i.fonte.trim().is_empty() => sobre(codigo::SEM_FONTE),
            Procedencia::Biblioteca(b) if b.entrada.conferencia == NivelConferencia::NaoConferida => sobre(codigo::NAO_CONFERIDA),
            Procedencia::Croqui(c) => {
                if c.marcas == Some(4) && c.medida == MedidaCroqui::Tracado {
                    sobre(codigo::MARCA_SEM_DESCONTO);
                }
                if matches!(c.medida, MedidaCroqui::Descontado { padrao: true, .. }) {
                    sobre(codigo::ENTRE_EIXOS_PADRAO);
                }
            }
            Procedencia::Video(v) => {
                if medida::intervalo_util(v).is_some() {
                    if medida::assimetria_do_video(v).is_some_and(|a| a > medida::ASSIMETRIA_VIDEO_MAX) {
                        sobre(codigo::VIDEO_ASSIMETRICA);
                    }
                    sobre(codigo::VIDEO_NORMAL_APROXIMADA);
                }
                if !v.ressalvas.is_empty() {
                    sobre(codigo::VIDEO_COM_RESSALVAS);
                }
            }
            _ => {}
        }
        let repetida = |o: &Linha| match (&o.e.procedencia, &o.m.fonte) {
            (Procedencia::Calculo(c), Fonte::Encadeada { origem, .. }) => origem_com_grandeza(c, origem, &d.biblioteca),
            _ => false,
        };
        if com_incerteza(l) && !d.biblioteca.is_empty() && linhas.iter().any(repetida) {
            sobre(codigo::GRANDEZA_REPETIDA);
        }
    }
    let falhas: u64 = bruto.falhas.iter().map(|(_, n)| u64::from(*n)).sum();
    if falhas > 0 {
        lista.push(Aviso { n: Some(falhas), ..avisos::aviso(codigo::SIMULACOES_FORA_DO_DOMINIO) });
    }
    // D-N, em SI: média e u_c do GUM contra o desvio s do Monte Carlo
    // F3: um aviso só, se qualquer das principais diverge (com uma principal, a regra da F0)
    let diverge = |j: usize, g: &motor::GumBruto| {
        let r = &bruto.saidas[j].resumo;
        let (s, yc, uc) = (r.desvio, g.central, g.incerteza_combinada);
        s > 0.0 && ((r.media - yc).abs() > LIMIAR_GUM * s || (uc - s).abs() > LIMIAR_GUM * s)
    };
    if diverge(principal, &bruto.gum) || outras.iter().any(|(j, g)| diverge(*j, g)) {
        lista.push(avisos::aviso(codigo::GUM_DIVERGE));
    }
    lista.extend(mesma_grandeza_nas_origens(problema, linhas));
    if incertas > 0 && bruto.validas < N_PADRAO {
        lista.push(avisos::aviso(codigo::POUCAS_ITERACOES));
    }
    if incertas >= 2 {
        lista.push(avisos::aviso(codigo::ENTRADAS_INDEPENDENTES));
    }
    // F1 (E-1): uma ressalva por entrada que usa o sorteio de outra (identidade em modelo sem grupo: nada muda)
    for (i, (chave, item)) in problema.forma.entradas().iter().enumerate() {
        if problema.forma.comum(i) != i {
            lista.push(avisos::aviso_da_entrada(codigo::COEFICIENTE_COMUM, chave, *item));
        }
    }
    let sem_incerteza: Vec<bool> = linhas.iter().map(|l| !com_incerteza(l)).collect();
    let no_padrao: Vec<bool> = linhas.iter().map(|l| matches!(l.e.procedencia, Procedencia::Padrao)).collect();
    let ctx = ContextoAvisos { centrais: &bruto.centrais_si, sem_incerteza: &sem_incerteza, no_padrao: &no_padrao };
    lista.extend(problema.modelo.avisos(&problema.forma, &ctx));
    // F5 (M7): A ou B da biblioteca → a ressalva da frota (o modelo não vê a procedência)
    let rigidez = [modelos::energia::BIB_RIGIDEZ_A, modelos::energia::BIB_RIGIDEZ_B];
    if linhas.iter().any(|l| matches!(l.e.procedencia, Procedencia::Biblioteca(_)) && l.d.biblioteca.iter().any(|g| rigidez.contains(&g.as_str()))) {
        lista.push(avisos::aviso(codigo::RIGIDEZ_DA_FROTA));
    }
    // fecho F5 (pendência 3): no ΔV, a massa de cada veículo contra a do cálculo de energia de origem da mesma linha
    // (pelo caso central; mais de 0,1 %): pega massa diferente e linhas trocadas
    if problema.modelo.descricao().id == modelos::delta_v::ID {
        for l in linhas.iter().filter(|l| l.e.chave == "e") {
            let Procedencia::Calculo(c) = &l.e.procedencia else { continue };
            let Some(mo) = c.resumo.iter().find(|r| r.chave == "m" && r.item == 0).filter(|_| modelos::energia::da_energia(&c.modelo_id)) else { continue };
            let mo = grandeza::para_si(mo.unidade, mo.central.v);
            if let Some(ml) = linhas.iter().find(|x| x.e.chave == "m" && x.e.item == l.e.item) {
                if (ml.x_si - mo).abs() > MASSA_TOLERANCIA * mo.abs() {
                    lista.push(avisos::aviso_da_entrada(codigo::MASSA_DIFERE_DA_ORIGEM, "m", l.e.item));
                }
            }
        }
    }
    // F4 (contrato-f4, (d)): regras que olham a incerteza das saídas (raios por estação); vazio nos modelos antigos
    let centrais_saidas: Vec<f64> = bruto.saidas.iter().map(|s| s.central).collect();
    let desvios_saidas: Vec<f64> = bruto.saidas.iter().map(|s| s.resumo.desvio).collect();
    lista.extend(problema.modelo.avisos_das_saidas(&problema.forma, &ctx, &centrais_saidas, &desvios_saidas));
    ordenar(&mut lista, &problema.forma);
    for l in linhas {
        if let Procedencia::Calculo(c) = &l.e.procedencia {
            // o que já veio com origem (de um neto) fica com a dele
            lista.extend(c.avisos.iter().map(|a| Aviso { origem: Some(a.origem.clone().unwrap_or_else(|| c.titulo.clone())), ..a.clone() }));
        }
    }
    lista
}

/// F3 (contrato-f3, (g); dono: M4): o aviso pericial `mesma_grandeza_nas_origens`, um por entrada de topo de
/// procedência `calculo` com incerteza cuja árvore de origem tem entrada com incerteza de grandeza de biblioteca em
/// comum com a árvore de origem de OUTRA entrada de topo de procedência `calculo` com incerteza.
/// Grandeza informada sem biblioteca não conta (o programa não sabe que é a mesma). Ordem: a das linhas.
fn mesma_grandeza_nas_origens(_problema: &Problema, linhas: &[Linha]) -> Vec<Aviso> {
    /// As grandezas de biblioteca das entradas com incerteza de toda a árvore de origens de `c` (todos os níveis; a
    /// descrição de cada nível vem do modelo do problema daquele nível, como em `origem_com_grandeza`).
    fn grandezas_da_origem(c: &ProcCalculo, origem: &Problema, saida: &mut Vec<String>) {
        let od = origem.modelo.descricao();
        for e in &c.entradas {
            if incerteza_da_entrada(e) != OrigemIncerteza::Nenhuma {
                if let Some(d) = od.entradas.iter().find(|d| d.chave == e.chave) {
                    saida.extend(d.biblioteca.iter().filter(|g| !saida.contains(g)).cloned().collect::<Vec<_>>());
                }
            }
            if let (Procedencia::Calculo(o), Some(Fonte::Encadeada { origem: oo, .. })) =
                (&e.procedencia, origem.entradas.iter().find(|m| m.chave == e.chave && m.item == e.item).map(|m| &m.fonte))
            {
                grandezas_da_origem(o, oo, saida);
            }
        }
    }

    // por linha de topo vinda de outro cálculo, com incerteza: as grandezas de biblioteca com incerteza da árvore
    let arvores: Vec<Option<Vec<String>>> = linhas
        .iter()
        .map(|l| match (&l.e.procedencia, &l.m.fonte) {
            (Procedencia::Calculo(c), Fonte::Encadeada { origem, .. }) if incerteza_da_entrada(l.e) != OrigemIncerteza::Nenhuma => {
                let mut g = Vec::new();
                grandezas_da_origem(c, origem, &mut g);
                Some(g)
            }
            _ => None,
        })
        .collect();
    let mut lista = Vec::new();
    for (i, l) in linhas.iter().enumerate() {
        let Some(gi) = &arvores[i] else { continue };
        let em_comum = arvores.iter().enumerate().any(|(j, gj)| j != i && gj.as_ref().is_some_and(|gj| gj.iter().any(|g| gi.contains(g))));
        if em_comum {
            lista.push(avisos::aviso_da_entrada(codigo::MESMA_GRANDEZA_NAS_ORIGENS, &l.e.chave, l.e.item));
        }
    }
    lista
}

/// Fecho F3 (pendência 1): a árvore de origem passa por modelo cuja saída não cresce sempre com a grandeza comum.
/// Crescem: frenagem e trechos (fases anteriores) e, na F4 (contrato-f4, (f)), guinada e curva, em que
/// `∂/∂μ [(μ + e)/(1 − μ·e)] = (1 + e²)/(1 − μ·e)² > 0`.
// CONTRATO: `pub(super)` para o teste direto em `m6_testes`; a assinatura não muda.
pub(super) fn passa_por_modelo_que_nao_cresce(c: &ProcCalculo) -> bool {
    const CRESCEM: [&str; 4] = [modelos::frenagem::ID, modelos::trechos::ID, modelos::guinada::ID, modelos::curva::ID];
    !CRESCEM.contains(&c.modelo_id.as_str())
        || c.entradas.iter().any(|e| matches!(&e.procedencia, Procedencia::Calculo(o) if passa_por_modelo_que_nao_cresce(o)))
}

/// Pericial, aviso, ressalva; no nível, a ordem do catálogo; no código, a ordem canônica (sem entrada primeiro).
fn ordenar(lista: &mut [Aviso], forma: &Forma) {
    let peso = |n: Nivel| match n {
        Nivel::Erro => 0,
        Nivel::Pericial => 1,
        Nivel::Aviso => 2,
        Nivel::Ressalva => 3,
    };
    let posicao = |a: &Aviso| a.chave.as_deref().and_then(|c| forma.entrada(c, a.item.unwrap_or(0))).map_or(0, |p| p + 1);
    lista.sort_by_key(|a| (peso(a.nivel), avisos::ordem(&a.codigo), posicao(a)));
}

/// A árvore de origens tem entrada com incerteza abastecida por alguma das `grandezas` de biblioteca (a descrição
/// de cada nível vem do modelo do problema daquele nível).
fn origem_com_grandeza(c: &ProcCalculo, origem: &Problema, grandezas: &[String]) -> bool {
    let od = origem.modelo.descricao();
    c.entradas.iter().any(|e| {
        let d = od.entradas.iter().find(|d| d.chave == e.chave);
        let comum = incerteza_da_entrada(e) != OrigemIncerteza::Nenhuma && d.is_some_and(|d| d.biblioteca.iter().any(|g| grandezas.contains(g)));
        let abaixo = match (&e.procedencia, origem.entradas.iter().find(|m| m.chave == e.chave && m.item == e.item).map(|m| &m.fonte)) {
            (Procedencia::Calculo(o), Some(Fonte::Encadeada { origem: oo, .. })) => origem_com_grandeza(o, oo, grandezas),
            _ => false,
        };
        comum || abaixo
    })
}

#[cfg(test)]
mod testes_da_emenda {
    use super::*;
    use crate::models::reconstrucao::{CalculoDoc, EntradaLida, Unidade};
    use crate::reconstrucao::modelos;
    use chrono::TimeZone;
    use std::path::Path;

    fn fixture<T: serde::de::DeserializeOwned>(nome: &str) -> T {
        let p = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/reconstrucao").join(nome);
        serde_json::from_str(&std::fs::read_to_string(p).unwrap()).unwrap()
    }

    fn doc() -> CalculoDoc {
        fixture("calculo-forma.json")
    }

    fn modelo() -> DescricaoModelo {
        modelos::achar(modelos::frenagem::ID, 1).unwrap().descricao()
    }

    /// Cada linha da tabela das procedências (contrato, (c)).
    #[test]
    fn origem_da_incerteza_por_procedencia() {
        use OrigemIncerteza::{DaFonte, Informada, Nenhuma};
        let d = doc();
        let de = |chave: &str| d.entradas.iter().find(|e| e.chave == chave).unwrap().clone();
        // documento: croqui com ± do perito; biblioteca com a faixa da fonte; padrão; informado; outro cálculo
        for (chave, esperado) in [("d", Informada), ("mu", DaFonte), ("eta", Nenhuma), ("theta", Informada), ("v_f", DaFonte), ("g", Nenhuma)] {
            assert_eq!(incerteza_da_entrada(&de(chave)), esperado, "{chave}");
        }
        let fixo = |valor: f64| Distribuicao::Fixo { valor };
        // croqui e informado fixos: nenhuma
        assert_eq!(incerteza_da_entrada(&EntradaVinculada { distribuicao: fixo(27.5), ..de("d") }), Nenhuma);
        assert_eq!(incerteza_da_entrada(&EntradaVinculada { distribuicao: fixo(-2.0), ..de("theta") }), Nenhuma);
        // biblioteca de valor fixo: nenhuma; com a incerteza do perito por cima do centro fixo: informada
        let mut mu = de("mu");
        let Procedencia::Biblioteca(b) = &mut mu.procedencia else { panic!() };
        b.entrada.distribuicao = fixo(0.8);
        mu.distribuicao = fixo(0.8);
        assert_eq!(incerteza_da_entrada(&mu), Nenhuma);
        mu.distribuicao = Distribuicao::Uniforme { min: 0.75, max: 0.85 };
        assert_eq!(incerteza_da_entrada(&mu), Informada);
        // vídeo: com intervalo útil é da fonte; sem intervalo, fixo ou a incerteza do perito
        let lidas: Vec<EntradaLida> = fixture("lidas-forma.json");
        let video: Vec<&EntradaLida> = lidas.iter().filter(|l| matches!(l.procedencia, Procedencia::Video(_))).collect();
        let entrada = |l: &EntradaLida, distribuicao: Distribuicao| EntradaVinculada {
            chave: "v_f".into(),
            item: 0,
            unidade: Unidade::KmH,
            distribuicao,
            procedencia: l.procedencia.clone(),
        };
        let com = video.iter().find(|l| matches!(&l.procedencia, Procedencia::Video(v) if v.intervalo.is_some())).unwrap();
        let sem = video.iter().find(|l| matches!(&l.procedencia, Procedencia::Video(v) if v.intervalo.is_none())).unwrap();
        assert_eq!(incerteza_da_entrada(&entrada(com, com.distribuicao.clone())), DaFonte);
        assert_eq!(incerteza_da_entrada(&entrada(sem, sem.distribuicao.clone())), Nenhuma);
        assert_eq!(incerteza_da_entrada(&entrada(sem, Distribuicao::Normal { media: 68.0, desvio: 2.0, min: None, max: None })), Informada);
    }

    #[test]
    fn destaque_da_lista() {
        let (d, m) = (doc(), modelo());
        let r = d.resultado.as_ref().unwrap();
        assert_eq!(destaque(r, &m).as_deref(), Some("91,0 km/h · 84,9–97,1"));
        // sem incerteza: só o central
        let mut fixo = r.clone();
        fixo.cenarios[0].saidas[0].desvio.v = 0.0;
        assert_eq!(destaque(&fixo, &m).as_deref(), Some("91,0 km/h"));
        // faixa com negativo não usa travessão
        let mut negativo = r.clone();
        negativo.cenarios[0].saidas[0].percentis.p2_5.t = "−5,1".into();
        assert_eq!(destaque(&negativo, &m).as_deref(), Some("91,0 km/h · −5,1 a 97,1"));
        // sem cenário base, ou sem a saída principal no resultado
        let mut sem = r.clone();
        sem.cenarios[0].chave = "limite".into();
        assert_eq!(destaque(&sem, &m), None);
        let mut sem = r.clone();
        sem.cenarios[0].saidas.remove(0);
        assert_eq!(destaque(&sem, &m), None);
        assert_eq!(saida_principal(cenario_base(r).unwrap(), &m).map(|s| s.chave.as_str()), Some("v"));
    }

    fn ciencia(codigo: &str, chave: Option<&str>, n: Option<u64>) -> Ciencia {
        Ciencia { codigo: codigo.into(), chave: chave.map(str::to_string), item: chave.map(|_| 0), n, ciente_em: String::new() }
    }

    /// O defeito que a crítica apontou: "Ciente" dado numa entrada não vale para outra entrada do mesmo código, e
    /// o dado para 3 falhas não vale para 40 000.
    #[test]
    fn ciencia_vale_por_aviso() {
        let d = doc();
        let mut r = d.resultado.clone().unwrap();
        assert_eq!(pendentes(&r, &d.ciencias), 0);
        assert_eq!(pendentes(&r, &[]), 2, "nao_conferida e grandeza_repetida, as duas em mu");
        assert_eq!(pendentes(&r, &d.ciencias[..1]), 1);
        // ressalva e aviso não pedem ciência; aviso que veio da origem também não
        assert!(r.avisos.iter().any(|a| a.nivel == Nivel::Ressalva) && r.avisos.iter().any(|a| a.origem.is_some()));
        let mut da_origem = avisos::aviso_da_entrada(codigo::SEM_INCERTEZA, "d", 0);
        da_origem.origem = Some("Arrasto depois do impacto".into());
        r.avisos.push(da_origem.clone());
        assert_eq!(pendentes(&r, &d.ciencias), 0);
        assert!(ciente(&da_origem, &[]));
        // sem_incerteza na marca, com ciência; depois o atrito também fica fixo: o aviso novo nasce pendente
        r.avisos.push(avisos::aviso_da_entrada(codigo::SEM_INCERTEZA, "d", 0));
        let mut cs = d.ciencias.clone();
        cs.push(ciencia(codigo::SEM_INCERTEZA, Some("d"), None));
        assert_eq!(pendentes(&r, &cs), 0);
        r.avisos.push(avisos::aviso_da_entrada(codigo::SEM_INCERTEZA, "mu", 0));
        assert_eq!(pendentes(&r, &cs), 1);
        // ciência sem entrada não cobre aviso de entrada, nem o contrário
        assert!(!ciente(&avisos::aviso_da_entrada(codigo::SEM_INCERTEZA, "g", 0), &[ciencia(codigo::SEM_INCERTEZA, None, None)]));
        assert!(!ciente(&avisos::aviso(codigo::SIMULACOES_FORA_DO_DOMINIO), &[ciencia(codigo::SIMULACOES_FORA_DO_DOMINIO, Some("d"), None)]));
        // contagem: ciente de 3 falhas cobre 3 e 2, não 40 000; ciência sem contagem não cobre aviso com contagem
        let falhas = |n: u64| Aviso { n: Some(n), ..avisos::aviso(codigo::SIMULACOES_FORA_DO_DOMINIO) };
        let viu3 = [ciencia(codigo::SIMULACOES_FORA_DO_DOMINIO, None, Some(3))];
        assert!(ciente(&falhas(3), &viu3) && ciente(&falhas(2), &viu3) && !ciente(&falhas(40_000), &viu3));
        assert!(!ciente(&falhas(3), &[ciencia(codigo::SIMULACOES_FORA_DO_DOMINIO, None, None)]));
    }

    #[test]
    fn ciencias_de_uma_gravacao() {
        let d = doc();
        let r = d.resultado.as_ref().unwrap();
        let agora = Utc.with_ymd_and_hms(2026, 11, 26, 9, 0, 0).unwrap();
        // as gravadas ficam com a data delas
        assert_eq!(ciencias_que_ficam(&d.ciencias, &d.ciencias, Some(&r.avisos), agora), d.ciencias);
        // ciência nova: carimbada agora, seja o que for que o pedido trouxe
        let mut pedido = d.ciencias.clone();
        pedido[0].ciente_em = String::new();
        pedido[1].ciente_em = "1999-01-01T00:00:00Z".into();
        let ficam = ciencias_que_ficam(&pedido, &d.ciencias[..1], Some(&r.avisos), agora);
        assert_eq!((ficam[0].ciente_em.as_str(), ficam[1].ciente_em.as_str()), ("2026-11-25T14:31:00Z", "2026-11-26T09:00:00Z"));
        // aviso sumiu do resultado: a ciência cai; repetida entra uma vez; a de código que não é pericial cai
        let so_um: Vec<Aviso> = r.avisos.iter().filter(|a| a.codigo != codigo::GRANDEZA_REPETIDA).cloned().collect();
        let mut pedido = d.ciencias.clone();
        pedido.push(d.ciencias[0].clone());
        pedido.push(ciencia(codigo::ENTRADAS_INDEPENDENTES, None, None));
        let ficam = ciencias_que_ficam(&pedido, &d.ciencias, Some(&so_um), agora);
        assert_eq!(ficam, d.ciencias[..1]);
        // sem resultado não há contra o que conferir: ficam todas, sem repetir, a nova com o carimbo
        let ficam = ciencias_que_ficam(&pedido, &d.ciencias, None, agora);
        assert_eq!(ficam.len(), 3);
        assert_eq!((&ficam[..2], ficam[2].codigo.as_str(), ficam[2].ciente_em.as_str()), (&d.ciencias[..], codigo::ENTRADAS_INDEPENDENTES, "2026-11-26T09:00:00Z"));
        // aviso de estado (origem alterada) também segura a ciência dele
        let estado = [avisos::aviso_da_entrada(codigo::ORIGEM_DESATUALIZADA, "d", 0)];
        let c = ciencia(codigo::ORIGEM_DESATUALIZADA, Some("d"), None);
        assert_eq!(ciencias_que_ficam(&[c.clone()], &[], Some(&estado), agora).len(), 1);
        assert!(ciencias_que_ficam(&[c], &[], Some(&r.avisos), agora).is_empty());
    }

    #[test]
    fn valor_fora_das_faixas_da_biblioteca() {
        let (mut d, m) = (doc(), modelo());
        let faixa = |min: f64, max: f64| vec![FaixaBiblioteca { grandeza: modelos::frenagem::BIB_ATRITO.into(), min, max }];
        let r = d.resultado.clone().unwrap();
        // μ veio da biblioteca: a regra só olha o que o perito informou
        assert!(fora_da_biblioteca(&d.entradas, &r, &m, &faixa(0.1, 0.2)).is_empty());
        let mu = d.entradas.iter_mut().find(|e| e.chave == "mu").unwrap();
        mu.procedencia = Procedencia::Informado(crate::models::reconstrucao::ProcInformado { fonte: "ensaio".into() });
        // central 0,75: fora de [0,8; 0,9] e de [0,5; 0,7]; dentro de [0,7; 0,8] e nas pontas
        for (min, max, fora) in [(0.8, 0.9, true), (0.5, 0.7, true), (0.7, 0.8, false), (0.75, 0.9, false), (0.5, 0.75, false)] {
            let a = fora_da_biblioteca(&d.entradas, &r, &m, &faixa(min, max));
            assert_eq!(a.len(), usize::from(fora), "{min} {max}");
            if fora {
                assert_eq!((a[0].codigo.as_str(), a[0].nivel, a[0].chave.as_deref()), (codigo::FORA_DA_BIBLIOTECA, Nivel::Aviso, Some("mu")));
            }
        }
        // sem faixa para a grandeza, ou faixa de outra grandeza: nada
        assert!(fora_da_biblioteca(&d.entradas, &r, &m, &[]).is_empty());
        let outra = vec![FaixaBiblioteca { grandeza: "arrasto_capotamento".into(), min: 0.1, max: 0.2 }];
        assert!(fora_da_biblioteca(&d.entradas, &r, &m, &outra).is_empty());
        // θ informado não tem grandeza de biblioteca: nunca avisa
        assert!(m.entradas.iter().find(|e| e.chave == "theta").unwrap().biblioteca.is_empty());
    }
}
