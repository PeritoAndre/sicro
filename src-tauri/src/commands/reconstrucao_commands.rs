//! Comandos da Reconstrução (`reconstrucao_*`). O `occurrence_id` vem sempre do manifesto. A lógica fica nos
//! `*_impl` (testáveis, sem Tauri); o resultado numérico vem de `reconstrucao::calculo`. Erro de comando =
//! `Validation("<código>[: detalhe]")`, códigos de `reconstrucao::avisos`. Contrato, (g). Dono: P1.

use std::cell::RefCell;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::rc::Rc;

use chrono::{DateTime, Utc};
use rusqlite::Connection;
use serde_json::Value;
use uuid::Uuid;

use crate::commands::settings_commands::{self, InstitutionSettings, PeritoProfile};
use crate::database::connection::open_connection;
use crate::database::migrations::run_migrations;
use crate::database::repositories::reconstrucao_repo::{self as repo, Indice};
use crate::database::repositories::{croqui_repo, occurrence_repo, video_distance_repo, video_speed_repo};
use crate::error::{Result, SicroError};
use crate::filesystem::{atomic_write_bytes, sanitize_folder_name};
use crate::hashing::sha256::{sha256_bytes, sha256_file};
use crate::models::reconstrucao::{
    AutorCalculo, Aviso, Biblioteca, CalculoAberto, CalculoDoc, Comparacao, ConfigCalculo, DescricaoModelo, Diferenca, EntradaLida, EntradaVinculada,
    EstadoCalculo, EstadoOrigem, MedidasDisponiveis, Nivel, PedidoCriar, PedidoLeitura, PedidoSalvar, Procedencia, RelatorioGerado, ResumoCalculo,
    ResumoBiblioteca, SituacaoOrigem, TipoMedidaVideo, Versoes, ENTRADAS_MAX, N_PADRAO, PROFUNDIDADE_MAX, VERSAO_MOTOR,
};
use crate::reconstrucao::avisos::{self, codigo};
use crate::reconstrucao::calculo::{self, Calculadora, Contexto, PedidoCalculo};
use crate::reconstrucao::modelo::Forma;
use crate::reconstrucao::relatorio::{self, CasoCalculo, Identificacao};
use crate::reconstrucao::{biblioteca, formato, modelos, ponte};
use crate::relatorio_pdf::Saida;
use crate::workspace::manifest::{Manifest, APP_VERSION};
use crate::workspace::paths::{resolver_relativo, sqlite_path, REL_RECONSTRUCAO_SAIDA};

/// Esquema que a F0 grava (menor leitor que entende o documento; contrato, (b)).
const ESQUEMA_GRAVADO: u32 = 1;
/// Diferenças que o Refazer devolve, no máximo.
const DIFERENCAS_MAX: usize = 20;
/// Chaves de texto que o Refazer não compara (D-A, M19): só os números contam.
const SO_TEXTO: &[&str] = &["t", "texto", "fracao_texto", "erro_padrao_texto", "sensibilidade_texto", "falhas_texto", "faixa", "mensagem", "conclusao", "memoria"];

/// O que os comandos usam de fora do banco: quem calcula, a biblioteca, a hora e o perfil das Configurações.
pub(crate) struct Meio<'a> {
    pub calcular: Calculadora,
    pub biblioteca: &'a Biblioteca,
    pub versao_sicro: &'a str,
    pub agora: DateTime<Utc>,
    pub perfil: PeritoProfile,
    pub instituicao: InstitutionSettings,
}

/// Gera o PDF (o comando passa `relatorio::gerar`; o teste, um de mentira).
pub(crate) type Gerador = fn(&CalculoAberto, &DescricaoModelo, &Identificacao, DateTime<Utc>) -> Result<Saida>;

fn meio() -> Meio<'static> {
    let (perfil, instituicao) = settings_commands::perfil_configurado();
    Meio { calcular: calculo::calcular, biblioteca: biblioteca::biblioteca(), versao_sicro: APP_VERSION, agora: Utc::now(), perfil, instituicao }
}

fn banco(workspace_path: &str) -> Result<(PathBuf, Connection, Uuid)> {
    let ws = PathBuf::from(workspace_path);
    let occ = Manifest::read(&ws)?.occurrence_id;
    let mut conn = open_connection(&sqlite_path(&ws))?;
    run_migrations(&mut conn)?;
    Ok((ws, conn, occ))
}

fn ausente() -> SicroError {
    avisos::erro(codigo::CALCULO_AUSENTE, "")
}

fn id_de(id: &str) -> Result<Uuid> {
    Uuid::parse_str(id.trim()).map_err(|_| ausente())
}

fn documento(conn: &Connection, occ: &Uuid, id: &Uuid) -> Result<CalculoDoc> {
    repo::achar(conn, occ, id)?.ok_or_else(ausente)
}

fn auditar(conn: &Connection, occ: &Uuid, acao: &str, id: &Uuid, detalhes: Option<Value>) -> Result<()> {
    let detalhes = detalhes.map(|d| d.to_string());
    occurrence_repo::record_audit(conn, Some(occ), acao, Some("reconstrucao"), Some("reconstrucao_calculo"), Some(id), detalhes.as_deref())
}

/// `rand::random::<u64>() >> 11`: 0..=2⁵³ − 1 (cabe no número do JavaScript).
fn sortear_semente() -> u64 {
    rand::random::<u64>() >> 11
}

fn modelo_do(doc: &CalculoDoc) -> Option<DescricaoModelo> {
    modelos::achar(&doc.modelo_id, doc.modelo_versao).map(|m| m.descricao())
}

fn conta(doc: &CalculoDoc, meio: &Meio) -> Result<calculo::Calculado> {
    let pedido = PedidoCalculo { modelo_id: &doc.modelo_id, modelo_versao: doc.modelo_versao, entradas: &doc.entradas, cenarios: &doc.cenarios, config: &doc.config };
    (meio.calcular)(&pedido, &Contexto { biblioteca: meio.biblioteca, versao_sicro: meio.versao_sicro })
}

fn calcular(doc: &mut CalculoDoc, meio: &Meio) -> Result<()> {
    let c = conta(doc, meio)?;
    // F4: o documento com corda ou flecha do croqui grava esquema 2; os outros seguem com 1 (contrato-f4, (k))
    // F5: o de modelo da energia ou com unidade nova grava 3 (contrato-f5, (g))
    doc.esquema = calculo::esquema_do(&doc.modelo_id, &doc.entradas);
    doc.estado = c.estado;
    doc.resultado = c.resultado;
    doc.problemas = c.problemas;
    doc.versoes = c.versoes;
    Ok(())
}

fn indice(doc: &CalculoDoc, modelo: Option<&DescricaoModelo>) -> Indice {
    Indice {
        pergunta: modelo.map(|m| m.pergunta.clone()).unwrap_or_default(),
        destaque: doc.resultado.as_ref().zip(modelo).and_then(|(r, m)| calculo::destaque(r, m)),
        pendentes: doc.resultado.as_ref().map_or(0, |r| calculo::pendentes(r, &doc.ciencias)),
    }
}

/// Perito e caso pela regra do relatório do júri (`edicao::fila::quem_e_onde`).
fn identidade(conn: &Connection, occ: &Uuid, meio: &Meio) -> (AutorCalculo, CasoCalculo) {
    let o = occurrence_repo::find_by_id(conn, occ).ok().flatten();
    let (a, c) = crate::edicao::fila::quem_e_onde(o.as_ref(), &meio.perfil, &meio.instituicao);
    (
        AutorCalculo { nome: a.nome, matricula: a.matricula, cargo: a.cargo },
        CasoCalculo { numero: c.numero, referencia: c.referencia, orgao: c.orgao, requisitante: c.requisitante },
    )
}

/// Ordem canônica de uma entrada (contrato, (c)): fora de grupo na ordem da descrição; depois por grupo, item e
/// descrição. Entrada que o modelo não tem vai para o fim.
fn posicao(m: Option<&DescricaoModelo>, chave: &str, item: u32) -> (u8, usize, u32, usize) {
    let Some((i, d)) = m.and_then(|m| m.entradas.iter().enumerate().find(|(_, e)| e.chave == chave)) else { return (2, 0, item, 0) };
    match &d.grupo {
        None => (0, i, 0, 0),
        Some(g) => (1, m.and_then(|m| m.grupos.iter().position(|x| &x.chave == g)).unwrap_or(usize::MAX), item, i),
    }
}

/// As entradas de um cálculo novo: as que têm padrão na forma do modelo sem itens informados (grupo com o mínimo
/// de itens, do primeiro tipo; contrato-f1 (g)), na ordem canônica.
fn padroes(d: &DescricaoModelo) -> Result<Vec<EntradaVinculada>> {
    let forma = Forma::com_tipos(d, &[])?;
    Ok(forma
        .entradas()
        .iter()
        .filter_map(|(chave, item)| {
            let p = d.entradas.iter().find(|e| &e.chave == chave)?.padrao.as_ref()?;
            Some(EntradaVinculada { chave: chave.clone(), item: *item, unidade: p.unidade, distribuicao: p.distribuicao.clone(), procedencia: Procedencia::Padrao })
        })
        .collect())
}

/// "sha256:" + SHA-256 do arquivo; `None` se não há arquivo legível.
fn carimbo_do_arquivo(p: &Path) -> Option<String> {
    p.is_file().then(|| sha256_file(p).ok()).flatten().map(|h| format!("sha256:{h}"))
}

/// Estado da origem pela árvore inteira (M18 em qualquer nível): um cálculo de origem em dia herda o pior estado
/// das origens dele (ausente acima de alterada), sem olhar a ciência dada lá.
fn situacao(conn: &Connection, occ: &Uuid, ws: &Path, p: &Procedencia, memo: &Memo) -> Option<SituacaoOrigem> {
    situacao_em(conn, occ, ws, p, 1, memo)
}

/// Leituras de uma passada (uma abertura ou a lista inteira): cada documento de origem e cada arquivo de croqui
/// uma vez só. Sem isto a lista relia a cadeia de origens e refazia o SHA-256 do croqui por linha.
#[derive(Default)]
struct Memo {
    docs: RefCell<HashMap<Uuid, Option<Rc<CalculoDoc>>>>,
    carimbos: RefCell<HashMap<PathBuf, Option<String>>>,
}

impl Memo {
    /// O documento legível, ou `None` (ausente, esquema mais novo, JSON estragado).
    fn doc(&self, conn: &Connection, occ: &Uuid, id: &Uuid) -> Option<Rc<CalculoDoc>> {
        if let Some(d) = self.docs.borrow().get(id) {
            return d.clone();
        }
        let d = repo::achar(conn, occ, id).ok().flatten().map(Rc::new);
        self.docs.borrow_mut().insert(*id, d.clone());
        d
    }

    fn carimbo(&self, p: PathBuf) -> Option<String> {
        if let Some(k) = self.carimbos.borrow().get(&p) {
            return k.clone();
        }
        let k = carimbo_do_arquivo(&p);
        self.carimbos.borrow_mut().insert(p, k.clone());
        k
    }
}

fn pior(v: impl Iterator<Item = SituacaoOrigem>) -> SituacaoOrigem {
    v.fold(SituacaoOrigem::Atual, |a, b| match (a, b) {
        (SituacaoOrigem::Ausente, _) | (_, SituacaoOrigem::Ausente) => SituacaoOrigem::Ausente,
        (SituacaoOrigem::Desatualizada, _) | (_, SituacaoOrigem::Desatualizada) => SituacaoOrigem::Desatualizada,
        _ => SituacaoOrigem::Atual,
    })
}

fn situacao_em(conn: &Connection, occ: &Uuid, ws: &Path, p: &Procedencia, nivel: u32, memo: &Memo) -> Option<SituacaoOrigem> {
    use SituacaoOrigem::{Atual, Ausente, Desatualizada};
    Some(match p {
        Procedencia::Croqui(c) => match croqui_repo::find_by_id(conn, &c.croqui_id) {
            Ok(Some(cr)) if cr.occurrence_id == *occ => match memo.carimbo(resolver_relativo(ws, &cr.relative_path)) {
                Some(k) if k == c.carimbo => Atual,
                Some(_) => Desatualizada,
                None => Ausente,
            },
            _ => Ausente,
        },
        Procedencia::Video(v) => {
            let existe = match v.medida {
                TipoMedidaVideo::Velocidade => matches!(video_speed_repo::find_calculation_by_id(conn, &v.id), Ok(Some(x)) if x.occurrence_id == *occ),
                TipoMedidaVideo::Distancia => matches!(video_distance_repo::find_measurement_by_id(conn, &v.id), Ok(Some(x)) if x.occurrence_id == *occ),
            };
            if existe {
                Atual
            } else {
                Ausente
            }
        }
        // ilegível (esquema mais novo, JSON estragado) conta como ausente
        Procedencia::Calculo(c) => match memo.doc(conn, occ, &c.calculo_id) {
            // a mesma revisão: as entradas do banco são as da cópia; o nível fica no limite do encadeamento
            Some(o) if o.revisao == c.revisao && nivel <= PROFUNDIDADE_MAX => {
                pior(o.entradas.iter().filter_map(|e| situacao_em(conn, occ, ws, &e.procedencia, nivel + 1, memo)))
            }
            Some(o) if o.revisao == c.revisao => Atual,
            Some(_) => Desatualizada,
            None => Ausente,
        },
        Procedencia::Padrao | Procedencia::Informado(_) | Procedencia::Biblioteca(_) => return None,
    })
}

/// Uma linha por entrada lida de croqui, vídeo ou outro cálculo, na ordem canônica.
fn origens_de(conn: &Connection, occ: &Uuid, ws: &Path, doc: &CalculoDoc, modelo: Option<&DescricaoModelo>) -> Vec<EstadoOrigem> {
    origens_com(conn, occ, ws, doc, modelo, &Memo::default())
}

fn origens_com(conn: &Connection, occ: &Uuid, ws: &Path, doc: &CalculoDoc, modelo: Option<&DescricaoModelo>, memo: &Memo) -> Vec<EstadoOrigem> {
    let mut v: Vec<EstadoOrigem> = doc
        .entradas
        .iter()
        .filter_map(|e| {
            situacao(conn, occ, ws, &e.procedencia, memo).map(|situacao| EstadoOrigem { chave: e.chave.clone(), item: e.item, situacao, valor_texto: ponte::valor_texto_da_copia(e) })
        })
        .collect();
    v.sort_by_key(|o| posicao(modelo, &o.chave, o.item));
    v
}

/// Avisos de estado (contrato, (c)): origem alterada ou ausente e valor fora das faixas da biblioteca; ordem do
/// catálogo e, dentro, a canônica.
fn avisos_de_estado(doc: &CalculoDoc, origens: &[EstadoOrigem], modelo: Option<&DescricaoModelo>, biblioteca: &Biblioteca) -> Vec<Aviso> {
    let mut v: Vec<Aviso> = origens.iter().filter_map(aviso_da_origem).collect();
    if let (Some(r), Some(m)) = (&doc.resultado, modelo) {
        v.extend(calculo::fora_da_biblioteca(&doc.entradas, r, m, &biblioteca::faixas_de(biblioteca)));
    }
    v.sort_by_key(|a| (avisos::ordem(&a.codigo), posicao(modelo, a.chave.as_deref().unwrap_or(""), a.item.unwrap_or(0))));
    v
}

fn aberto(conn: &Connection, occ: &Uuid, ws: &Path, doc: CalculoDoc, meio: &Meio) -> CalculoAberto {
    let modelo = modelo_do(&doc);
    let origens = origens_de(conn, occ, ws, &doc, modelo.as_ref());
    let avisos = avisos_de_estado(&doc, &origens, modelo.as_ref(), meio.biblioteca);
    CalculoAberto { doc, origens, avisos }
}

/// Códigos dos avisos periciais sem ciência, do resultado e de estado, sem repetir.
fn pendencias(a: &CalculoAberto) -> Vec<String> {
    let mut cods: Vec<String> = Vec::new();
    let do_resultado = a.doc.resultado.iter().flat_map(|r| r.avisos.iter());
    for x in do_resultado.chain(a.avisos.iter()) {
        if x.nivel == Nivel::Pericial && !calculo::ciente(x, &a.doc.ciencias) && !cods.contains(&x.codigo) {
            cods.push(x.codigo.clone());
        }
    }
    cods
}

// ---------------------------------------------------------------------------
// Lógica dos comandos

pub(crate) fn modelos_impl() -> Vec<DescricaoModelo> {
    modelos::registro().iter().map(|m| m.descricao()).collect()
}

pub(crate) fn listar_impl(conn: &Connection, occ: &Uuid) -> Result<Vec<ResumoCalculo>> {
    // fecho F5 (pendência 1): "Veículo 1 … · Veículo 2 …" só na leitura (a coluna gravada não muda)
    let mut lista = repo::listar(conn, occ)?;
    for r in &mut lista {
        r.destaque = calculo::destaque_na_lista(&r.modelo_id, r.destaque.take());
    }
    Ok(lista)
}

/// A lista com o estado das origens (D11): a linha de um cálculo `calculado` e legível soma em `pendentes` uma por
/// origem alterada ou ausente sem ciência (o índice só guarda os do resultado).
pub(crate) fn listar_com_estado_impl(conn: &Connection, occ: &Uuid, ws: &Path) -> Result<Vec<ResumoCalculo>> {
    let mut lista = listar_impl(conn, occ)?;
    let memo = Memo::default();
    for r in lista.iter_mut().filter(|r| r.legivel && r.estado == EstadoCalculo::Calculado) {
        if let Some(doc) = memo.doc(conn, occ, &r.id) {
            let modelo = modelo_do(&doc);
            let sem_ciencia = origens_com(conn, occ, ws, &doc, modelo.as_ref(), &memo).iter().filter_map(aviso_da_origem).filter(|a| !calculo::ciente(a, &doc.ciencias)).count();
            r.pendentes = r.pendentes.saturating_add(sem_ciencia as u32);
        }
    }
    Ok(lista)
}

pub(crate) fn criar_impl(conn: &Connection, occ: &Uuid, ws: &Path, pedido: &PedidoCriar, meio: &Meio) -> Result<CalculoAberto> {
    let d = modelos::atual(&pedido.modelo_id).ok_or_else(|| avisos::erro(codigo::MODELO_DESCONHECIDO, &pedido.modelo_id))?.descricao();
    let titulo = match pedido.titulo.trim() {
        "" => d.titulo.clone(),
        t => t.to_string(),
    };
    let mut doc = CalculoDoc {
        esquema: ESQUEMA_GRAVADO,
        id: Uuid::new_v4(),
        occurrence_id: *occ,
        revisao: 1,
        titulo,
        modelo_id: d.id.clone(),
        modelo_versao: d.versao,
        entradas: padroes(&d)?,
        cenarios: Vec::new(),
        config: ConfigCalculo { n: N_PADRAO, semente: sortear_semente(), condicoes: Vec::new(), correlacoes: Vec::new() },
        ciencias: Vec::new(),
        estado: EstadoCalculo::Incompleto,
        resultado: None,
        problemas: Vec::new(),
        versoes: Versoes::default(),
        autor: identidade(conn, occ, meio).0,
        criado_em: meio.agora,
        atualizado_em: meio.agora,
    };
    calcular(&mut doc, meio)?;
    repo::inserir(conn, &doc, &indice(&doc, Some(&d)))?;
    auditar(conn, occ, "reconstrucao.criado", &doc.id, None)?;
    Ok(aberto(conn, occ, ws, doc, meio))
}

pub(crate) fn abrir_impl(conn: &Connection, occ: &Uuid, ws: &Path, id: &str, meio: &Meio) -> Result<CalculoAberto> {
    let doc = documento(conn, occ, &id_de(id)?)?;
    Ok(aberto(conn, occ, ws, doc, meio))
}

pub(crate) fn salvar_impl(conn: &Connection, occ: &Uuid, ws: &Path, pedido: PedidoSalvar, meio: &Meio) -> Result<CalculoAberto> {
    let mut doc = documento(conn, occ, &pedido.id)?;
    if pedido.revisao != doc.revisao {
        return Err(avisos::erro(codigo::REVISAO, ""));
    }
    let titulo = pedido.titulo.trim();
    if !titulo.is_empty() {
        doc.titulo = titulo.to_string();
    }
    // título e ciência não tocam o resultado (M19)
    if pedido.entradas != doc.entradas || pedido.cenarios != doc.cenarios || pedido.config != doc.config {
        doc.entradas = pedido.entradas;
        doc.cenarios = pedido.cenarios;
        doc.config = pedido.config;
        calcular(&mut doc, meio)?;
    }
    let modelo = modelo_do(&doc);
    let origens = origens_de(conn, occ, ws, &doc, modelo.as_ref());
    let estado = avisos_de_estado(&doc, &origens, modelo.as_ref(), meio.biblioteca);
    let todos: Option<Vec<Aviso>> = doc.resultado.as_ref().map(|r| r.avisos.iter().chain(&estado).cloned().collect());
    doc.ciencias = calculo::ciencias_que_ficam(&pedido.ciencias, &doc.ciencias, todos.as_deref(), meio.agora);
    doc.revisao += 1;
    doc.atualizado_em = meio.agora;
    if !repo::atualizar(conn, &doc, &indice(&doc, modelo.as_ref()), pedido.revisao)? {
        return Err(avisos::erro(codigo::REVISAO, ""));
    }
    auditar(conn, occ, "reconstrucao.salvo", &doc.id, None)?;
    Ok(CalculoAberto { doc, origens, avisos: estado })
}

pub(crate) fn excluir_impl(conn: &Connection, occ: &Uuid, id: &str) -> Result<()> {
    let id = id_de(id)?;
    if !repo::excluir(conn, occ, &id)? {
        return Err(ausente());
    }
    auditar(conn, occ, "reconstrucao.excluido", &id, None)
}

pub(crate) fn duplicar_impl(conn: &Connection, occ: &Uuid, ws: &Path, id: &str, meio: &Meio) -> Result<CalculoAberto> {
    let original = documento(conn, occ, &id_de(id)?)?;
    let mut doc = original.clone();
    doc.id = Uuid::new_v4();
    doc.revisao = 1;
    doc.titulo = format!("{} (cópia)", original.titulo);
    doc.ciencias.clear();
    // semente nova: com a mesma, cópia e original encadeados sorteariam igual (Q10)
    doc.config.semente = loop {
        let s = sortear_semente();
        if s != original.config.semente {
            break s;
        }
    };
    doc.criado_em = meio.agora;
    doc.atualizado_em = meio.agora;
    calcular(&mut doc, meio)?;
    let modelo = modelo_do(&doc);
    repo::inserir(conn, &doc, &indice(&doc, modelo.as_ref()))?;
    auditar(conn, occ, "reconstrucao.duplicado", &doc.id, Some(serde_json::json!({ "de": original.id })))?;
    Ok(aberto(conn, occ, ws, doc, meio))
}

fn texto_do_valor(v: &Value) -> String {
    match v {
        Value::Number(n) => n.as_f64().map_or_else(|| n.to_string(), formato::curto),
        outro => outro.to_string(),
    }
}

/// Compara dois resultados em JSON, menos as chaves de texto; caminho como "cenarios[0].saidas[0].media.v".
fn comparar(campo: &str, a: &Value, b: &Value, saida: &mut Vec<Diferenca>) {
    if saida.len() >= DIFERENCAS_MAX {
        return;
    }
    let filho = |k: &str| if campo.is_empty() { k.to_string() } else { format!("{campo}.{k}") };
    match (a, b) {
        (Value::Object(x), Value::Object(y)) => {
            for (k, va) in x.iter().filter(|(k, _)| !SO_TEXTO.contains(&k.as_str())) {
                comparar(&filho(k), va, y.get(k).unwrap_or(&Value::Null), saida);
            }
            for (k, vb) in y.iter().filter(|(k, _)| !SO_TEXTO.contains(&k.as_str()) && !x.contains_key(*k)) {
                comparar(&filho(k), &Value::Null, vb, saida);
            }
        }
        (Value::Array(x), Value::Array(y)) => {
            for i in 0..x.len().max(y.len()) {
                comparar(&format!("{campo}[{i}]"), x.get(i).unwrap_or(&Value::Null), y.get(i).unwrap_or(&Value::Null), saida);
            }
        }
        (Value::Number(x), Value::Number(y)) if x.as_f64() == y.as_f64() => {}
        _ if a == b => {}
        _ => saida.push(Diferenca { campo: campo.to_string(), gravado: texto_do_valor(a), refeito: texto_do_valor(b) }),
    }
}

fn nao_comparavel(motivo: &str) -> Comparacao {
    Comparacao::NaoComparavel { motivo: motivo.to_string() }
}

pub(crate) fn refazer_impl(conn: &Connection, occ: &Uuid, id: &str, meio: &Meio) -> Result<Comparacao> {
    let doc = documento(conn, occ, &id_de(id)?)?;
    let Some(gravado) = &doc.resultado else { return Ok(nao_comparavel(codigo::SEM_RESULTADO)) };
    if modelos::achar(&doc.modelo_id, doc.modelo_versao).is_none() {
        return Ok(nao_comparavel(codigo::MODELO_DESCONHECIDO));
    }
    if doc.versoes.motor != VERSAO_MOTOR {
        return Ok(nao_comparavel(codigo::MOTOR));
    }
    let refeito = match conta(&doc, meio) {
        // CONTRATO: erro do pedido vira o código; falha que não é do pedido sobe como erro
        Err(SicroError::Validation(m)) => return Ok(nao_comparavel(m.split(':').next().unwrap_or("").trim())),
        Err(e) => return Err(e),
        Ok(c) => match c.resultado {
            Some(r) => r,
            None => return Ok(nao_comparavel(c.problemas.first().map_or(codigo::SEM_RESULTADO, |a| a.codigo.as_str()))),
        },
    };
    let mut dif = Vec::new();
    comparar("", &serde_json::to_value(gravado)?, &serde_json::to_value(&refeito)?, &mut dif);
    auditar(conn, occ, "reconstrucao.refeito", &doc.id, Some(serde_json::json!({ "igual": dif.is_empty() })))?;
    Ok(if dif.is_empty() { Comparacao::Igual } else { Comparacao::Diferente { diferencas: dif } })
}

/// Aviso pericial de estado de uma origem alterada ou ausente.
fn aviso_da_origem(o: &EstadoOrigem) -> Option<Aviso> {
    match o.situacao {
        SituacaoOrigem::Desatualizada => Some(avisos::aviso_da_entrada(codigo::ORIGEM_DESATUALIZADA, &o.chave, o.item)),
        SituacaoOrigem::Ausente => Some(avisos::aviso_da_entrada(codigo::ORIGEM_AUSENTE, &o.chave, o.item)),
        SituacaoOrigem::Atual => None,
    }
}

/// Avisos periciais de estado sem ciência de um cálculo (origem alterada ou ausente em algum nível).
fn pendencias_de_estado(conn: &Connection, occ: &Uuid, ws: &Path, doc: &CalculoDoc) -> Vec<String> {
    let modelo = modelo_do(doc);
    let origens = origens_de(conn, occ, ws, doc, modelo.as_ref());
    let mut cods: Vec<String> = Vec::new();
    for a in origens.iter().filter_map(aviso_da_origem) {
        if !calculo::ciente(&a, &doc.ciencias) && !cods.contains(&a.codigo) {
            cods.push(a.codigo);
        }
    }
    cods
}

pub(crate) fn medidas_impl(conn: &Connection, occ: &Uuid, ws: &Path, id: &str) -> Result<MedidasDisponiveis> {
    let proprio = id_de(id)?;
    let mut video: Vec<_> = video_speed_repo::list_calculations_for_occurrence(conn, occ)?.iter().map(ponte::resumo_da_velocidade).collect();
    video.extend(video_distance_repo::list_measurements_for_occurrence(conn, occ)?.iter().map(ponte::resumo_da_distancia));
    video.sort_by(|a, b| b.criado_em.cmp(&a.criado_em));
    let mut calculos = Vec::new();
    for r in repo::listar(conn, occ)? {
        if r.id == proprio || !r.legivel || r.estado != EstadoCalculo::Calculado {
            continue;
        }
        let Ok(Some(doc)) = repo::achar(conn, occ, &r.id) else { continue };
        if doc.resultado.as_ref().is_some_and(|res| calculo::pendentes(res, &doc.ciencias) == 0) && pendencias_de_estado(conn, occ, ws, &doc).is_empty() {
            calculos.extend(ponte::saidas_de(&doc));
        }
    }
    Ok(MedidasDisponiveis { video, calculos })
}

fn origem_invalida(o_que: &str) -> SicroError {
    avisos::erro(codigo::ORIGEM_INVALIDA, o_que)
}

pub(crate) fn ler_origem_impl(conn: &Connection, occ: &Uuid, ws: &Path, pedido: &PedidoLeitura, meio: &Meio) -> Result<EntradaLida> {
    match pedido {
        PedidoLeitura::Croqui(l) => {
            let c = croqui_repo::find_by_id(conn, &l.croqui_id)?.filter(|c| c.occurrence_id == *occ).ok_or_else(|| origem_invalida("croqui"))?;
            let carimbo = carimbo_do_arquivo(&resolver_relativo(ws, &c.relative_path)).ok_or_else(|| origem_invalida("arquivo do croqui"))?;
            ponte::de_croqui(l, &c.title, &carimbo, meio.agora)
        }
        PedidoLeitura::VideoVelocidade(v) => {
            let c = video_speed_repo::find_calculation_by_id(conn, &v.id)?.filter(|c| c.occurrence_id == *occ).ok_or_else(|| origem_invalida("vídeo"))?;
            Ok(ponte::de_video_velocidade(&c, meio.agora))
        }
        PedidoLeitura::VideoDistancia(v) => {
            let m = video_distance_repo::find_measurement_by_id(conn, &v.id)?.filter(|m| m.occurrence_id == *occ).ok_or_else(|| origem_invalida("vídeo"))?;
            Ok(ponte::de_video_distancia(&m, meio.agora))
        }
        PedidoLeitura::Calculo(c) => {
            let origem = documento(conn, occ, &c.id)?;
            let lida = ponte::de_calculo(&origem, &c.saida, c.item, meio.agora)?;
            // teto de entradas contado como no `validar`: as entradas de quem lê (a que recebe a leitura conta uma
            // vez) mais a árvore de cada origem dele, com a nova no lugar da que estava na entrada
            if let (Some(quem), Some(para)) = (c.leitor.and_then(|l| repo::achar(conn, occ, &l).ok().flatten()), &c.para) {
                let mesma = |e: &EntradaVinculada| e.chave == para.chave && e.item == para.item;
                let mut total = quem.entradas.iter().filter(|e| !mesma(e)).count() + 1 + ponte::entradas_na_arvore(&origem.entradas);
                for e in quem.entradas.iter().filter(|e| !mesma(e)) {
                    if let Procedencia::Calculo(p) = &e.procedencia {
                        total += ponte::entradas_na_arvore(&p.entradas);
                    }
                }
                if total > ENTRADAS_MAX {
                    return Err(avisos::erro(codigo::ENCADEAMENTO, ""));
                }
            }
            // CONTRATO: a origem com aviso pericial de estado sem ciência também é recusada (M18 em qualquer nível)
            let estado = pendencias_de_estado(conn, occ, ws, &origem);
            if !estado.is_empty() {
                return Err(avisos::erro(codigo::CIENCIA, &estado.join(", ")));
            }
            Ok(lida)
        }
        PedidoLeitura::Biblioteca(b) => ponte::de_biblioteca(meio.biblioteca, &b.id),
    }
}

/// `<base>.pdf`, ou `<base> (2).pdf`… se já existe.
fn nome_livre(pasta: &Path, base: &str) -> String {
    let mut nome = format!("{base}.pdf");
    let mut n = 2;
    while pasta.join(&nome).exists() {
        nome = format!("{base} ({n}).pdf");
        n += 1;
    }
    nome
}

pub(crate) fn relatorio_impl(conn: &Connection, occ: &Uuid, ws: &Path, id: &str, meio: &Meio, gerar: Gerador) -> Result<RelatorioGerado> {
    let doc = documento(conn, occ, &id_de(id)?)?;
    if doc.estado != EstadoCalculo::Calculado || doc.resultado.is_none() {
        return Err(avisos::erro(codigo::SEM_RESULTADO, ""));
    }
    // CONTRATO: sem o modelo no registro não há descrição para o relatório: `modelo_desconhecido`
    let modelo = modelo_do(&doc).ok_or_else(|| avisos::erro(codigo::MODELO_DESCONHECIDO, &doc.modelo_id))?;
    // origens e avisos de estado do momento da emissão
    let aberto = aberto(conn, occ, ws, doc, meio);
    let pendentes = pendencias(&aberto);
    if !pendentes.is_empty() {
        return Err(avisos::erro(codigo::CIENCIA, &pendentes.join(", ")));
    }
    let (perito, caso) = identidade(conn, occ, meio);
    if perito.nome.trim().is_empty() {
        return Err(avisos::erro(codigo::PERITO_AUSENTE, ""));
    }
    let ident = Identificacao { perito, caso, sicro_versao: meio.versao_sicro.to_string(), sicro_commit: option_env!("SICRO_COMMIT").unwrap_or("").to_string() };
    let saida = gerar(&aberto, &modelo, &ident, meio.agora)?;
    let pasta = REL_RECONSTRUCAO_SAIDA.split('/').fold(ws.to_path_buf(), |p, c| p.join(c));
    std::fs::create_dir_all(&pasta)?;
    let nome = nome_livre(&pasta, &format!("{} - {}", sanitize_folder_name(&aberto.doc.titulo), formato::data_hora_de_arquivo(meio.agora)));
    atomic_write_bytes(&pasta.join(&nome), &saida.pdf)?;
    let relativo = format!("{REL_RECONSTRUCAO_SAIDA}/{nome}");
    let sha256 = sha256_bytes(&saida.pdf);
    auditar(conn, occ, "reconstrucao.relatorio", &aberto.doc.id, Some(serde_json::json!({ "relativo": relativo, "sha256": sha256 })))?;
    Ok(RelatorioGerado { relativo, sha256, paginas: saida.paginas as u32, avisos: saida.avisos })
}

// ---------------------------------------------------------------------------
// Comandos

/// Modelos disponíveis (o registro estático), na ordem da tela.
#[tauri::command]
pub async fn reconstrucao_modelos() -> Result<Vec<DescricaoModelo>> {
    Ok(modelos_impl())
}

/// A biblioteca de coeficientes embutida.
#[tauri::command]
pub async fn reconstrucao_biblioteca() -> Result<Biblioteca> {
    Ok(biblioteca::biblioteca().clone())
}

/// O valor de cada entrada da biblioteca pronto para a lista de escolha (F1).
#[tauri::command]
pub async fn reconstrucao_resumos_biblioteca() -> Result<Vec<ResumoBiblioteca>> {
    Ok(biblioteca::resumos(biblioteca::biblioteca()))
}

/// Cálculos do caso, do mais recente para o mais antigo, com as origens alteradas sem ciência em `pendentes`.
#[tauri::command]
pub async fn reconstrucao_listar(workspace_path: String) -> Result<Vec<ResumoCalculo>> {
    let (ws, conn, occ) = banco(&workspace_path)?;
    listar_com_estado_impl(&conn, &occ, &ws)
}

/// Cálculo novo na versão atual do modelo: semente sorteada, entradas no padrão do modelo, `incompleto`.
#[tauri::command]
pub async fn reconstrucao_criar(workspace_path: String, pedido: PedidoCriar) -> Result<CalculoAberto> {
    let (ws, conn, occ) = banco(&workspace_path)?;
    criar_impl(&conn, &occ, &ws, &pedido, &meio())
}

/// O documento, o estado da origem de cada entrada lida de croqui, vídeo ou outro cálculo e os avisos de estado.
#[tauri::command]
pub async fn reconstrucao_abrir(workspace_path: String, id: String) -> Result<CalculoAberto> {
    let (ws, conn, occ) = banco(&workspace_path)?;
    abrir_impl(&conn, &occ, &ws, &id, &meio())
}

/// Valida e grava; recalcula só se entradas, cenários ou configuração mudaram (título e ciência não tocam o
/// resultado). Devolve o documento novo com as origens.
#[tauri::command]
pub async fn reconstrucao_salvar(workspace_path: String, pedido: PedidoSalvar) -> Result<CalculoAberto> {
    let (ws, conn, occ) = banco(&workspace_path)?;
    salvar_impl(&conn, &occ, &ws, pedido, &meio())
}

#[tauri::command]
pub async fn reconstrucao_excluir(workspace_path: String, id: String) -> Result<()> {
    let (_, conn, occ) = banco(&workspace_path)?;
    excluir_impl(&conn, &occ, &id)
}

/// Cópia do cálculo com id e semente novos.
#[tauri::command]
pub async fn reconstrucao_duplicar(workspace_path: String, id: String) -> Result<CalculoAberto> {
    let (ws, conn, occ) = banco(&workspace_path)?;
    duplicar_impl(&conn, &occ, &ws, &id, &meio())
}

/// Recalcula do zero (mesmo modelo, versão, entradas, semente e N) e compara os números com os gravados. Não grava.
#[tauri::command]
pub async fn reconstrucao_refazer(workspace_path: String, id: String) -> Result<Comparacao> {
    let (_, conn, occ) = banco(&workspace_path)?;
    refazer_impl(&conn, &occ, &id, &meio())
}

/// Medidas do caso oferecidas como entrada do cálculo `id`: as do vídeo e as saídas dos outros cálculos.
#[tauri::command]
pub async fn reconstrucao_medidas(workspace_path: String, id: String) -> Result<MedidasDisponiveis> {
    let (ws, conn, occ) = banco(&workspace_path)?;
    medidas_impl(&conn, &occ, &ws, &id)
}

/// Lê uma medida da origem e devolve a distribuição com a procedência e a cópia do que foi lido.
#[tauri::command]
pub async fn reconstrucao_ler_origem(workspace_path: String, pedido: PedidoLeitura) -> Result<EntradaLida> {
    let (ws, conn, occ) = banco(&workspace_path)?;
    ler_origem_impl(&conn, &occ, &ws, &pedido, &meio())
}

/// Gera o relatório de cálculo em PDF em `Exportações/Reconstrução/`. Erro `ciencia` com aviso pericial pendente
/// (do resultado ou de estado: origem alterada ou ausente).
#[tauri::command]
pub async fn reconstrucao_relatorio(workspace_path: String, id: String) -> Result<RelatorioGerado> {
    tauri::async_runtime::spawn_blocking(move || {
        let (ws, conn, occ) = banco(&workspace_path)?;
        relatorio_impl(&conn, &occ, &ws, &id, &meio(), relatorio::gerar)
    })
    .await
    .map_err(|e| SicroError::Workspace(format!("relatório: {e}")))?
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::models::reconstrucao::{
        Cenario, Ciencia, Distribuicao, EstadoVirada, LeituraBiblioteca, LeituraCalculo, NivelConferencia, ProcInformado, ResultadoCalculo, Unidade, ESQUEMA,
        SEMENTE_MAX,
    };
    use crate::models::{Croqui, CroquiStatus, NewOccurrenceInput, VideoDistanceMeasurement, VideoSpeedCalculation};
    use crate::reconstrucao::calculo::Calculado;
    use crate::reconstrucao::modelos::frenagem;
    use chrono::TimeZone;
    use std::cell::Cell;

    /// A lista do `invoke_handler` (o teste `comandos_da_reconstrucao_registrados` de `lib.rs` lê daqui).
    #[test]
    fn comandos_registraveis() {
        let _h: Box<dyn Fn(tauri::ipc::Invoke<tauri::Wry>) -> bool + Send + Sync> = Box::new(tauri::generate_handler![
            reconstrucao_modelos,
            reconstrucao_biblioteca,
            // CONTRATO: M-F1-2 (inventário): o comando novo da F1 (abertura)
            reconstrucao_resumos_biblioteca,
            reconstrucao_listar,
            reconstrucao_criar,
            reconstrucao_abrir,
            reconstrucao_salvar,
            reconstrucao_excluir,
            reconstrucao_duplicar,
            reconstrucao_refazer,
            reconstrucao_medidas,
            reconstrucao_ler_origem,
            reconstrucao_relatorio,
        ]);
    }

    // ------------------------------------------------------------------ ambiente de teste

    thread_local! {
        static CONTAS: Cell<u32> = const { Cell::new(0) };
        static PDFS: Cell<u32> = const { Cell::new(0) };
    }

    fn contas() -> u32 {
        CONTAS.with(Cell::get)
    }

    fn pdfs() -> u32 {
        PDFS.with(Cell::get)
    }

    const CROQUI: &str = "2d8c6c74-9f20-4b83-ae3d-5c7f1a4b3e03";
    const ORIGEM: &str = "1c7b5b63-8e1f-4a72-9d2c-4b6e0f3a2d02";
    const VELOCIDADE: &str = "4fae8e96-b142-4da5-8a5f-7e913c6d5a05";
    const DISTANCIA: &str = "3e9d7d85-a031-4c94-bf4e-6d802b5c4f04";

    fn uuid(s: &str) -> Uuid {
        Uuid::parse_str(s).unwrap()
    }

    fn fixture<T: serde::de::DeserializeOwned>(nome: &str) -> T {
        let p = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/reconstrucao").join(nome);
        serde_json::from_str(&std::fs::read_to_string(p).unwrap()).unwrap()
    }

    /// Documento da fixture: `d` do croqui `CROQUI`, `mu` da biblioteca, `v_f` do cálculo `ORIGEM` (revisão 3),
    /// revisão 7, com as duas ciências que o resultado pede.
    fn fixture_doc() -> CalculoDoc {
        fixture("calculo-forma.json")
    }

    fn bib() -> Biblioteca {
        fixture("biblioteca-forma.json")
    }

    fn agora() -> DateTime<Utc> {
        Utc.with_ymd_and_hms(2026, 11, 25, 15, 0, 0).unwrap()
    }

    fn versoes(ctx: &Contexto) -> Versoes {
        Versoes { sicro: ctx.versao_sicro.to_string(), motor: VERSAO_MOTOR, biblioteca: ctx.biblioteca.versao.clone() }
    }

    fn com_resultado(ctx: &Contexto, muda: impl FnOnce(&mut ResultadoCalculo)) -> Result<Calculado> {
        CONTAS.with(|c| c.set(c.get() + 1));
        let mut r = fixture_doc().resultado.unwrap();
        muda(&mut r);
        Ok(Calculado { estado: EstadoCalculo::Calculado, resultado: Some(r), problemas: Vec::new(), versoes: versoes(ctx) })
    }

    /// Calculadora de mentira: conta as chamadas; sem `d` ou `mu`, `incompleto`; com eles, o resultado da fixture.
    fn calc_fixture(p: &PedidoCalculo, ctx: &Contexto) -> Result<Calculado> {
        let falta: Vec<Aviso> =
            ["d", "mu"].iter().filter(|k| !p.entradas.iter().any(|e| e.chave == **k)).map(|k| avisos::aviso_da_entrada(codigo::FALTA_ENTRADA, k, 0)).collect();
        if falta.is_empty() {
            return com_resultado(ctx, |_| {});
        }
        CONTAS.with(|c| c.set(c.get() + 1));
        Ok(Calculado { estado: EstadoCalculo::Incompleto, resultado: None, problemas: falta, versoes: versoes(ctx) })
    }

    fn calc_sem_grandeza_repetida(_: &PedidoCalculo, ctx: &Contexto) -> Result<Calculado> {
        com_resultado(ctx, |r| r.avisos.retain(|a| a.codigo != codigo::GRANDEZA_REPETIDA))
    }

    /// Muda só textos: os que o Refazer não compara.
    fn calc_so_textos(_: &PedidoCalculo, ctx: &Contexto) -> Result<Calculado> {
        com_resultado(ctx, |r| {
            r.conclusao.push_str(" Outra frase.");
            r.avisos.iter_mut().for_each(|a| a.mensagem = "outra".into());
            let c = &mut r.cenarios[0];
            c.memoria.truncate(1);
            c.memoria[0].resultado = "?".into();
            for e in &mut c.entradas {
                (e.faixa, e.central.t, e.incerteza_padrao.t) = ("?".into(), "?".into(), "?".into());
            }
            for s in &mut c.saidas {
                (s.central.t, s.media.t, s.percentis.p2_5.t) = ("?".into(), "?".into(), "?".into());
                if let Some(g) = &mut s.gum {
                    g.incerteza_combinada.t = "?".into();
                }
                for l in &mut s.balanco {
                    (l.fracao_texto, l.sensibilidade_texto, l.contribuicao.t) = ("?".into(), Some("?".into()), "?".into());
                }
            }
            for p in &mut c.probabilidades {
                (p.texto, p.erro_padrao_texto) = ("?".into(), "?".into());
            }
            for v in c.viradas.iter_mut().filter_map(|v| v.valor.as_mut()) {
                v.t = "?".into();
            }
        })
    }

    fn calc_um_numero(_: &PedidoCalculo, ctx: &Contexto) -> Result<Calculado> {
        com_resultado(ctx, |r| r.cenarios[0].saidas[0].media.v = 90.9713)
    }

    fn calc_estado_da_virada(_: &PedidoCalculo, ctx: &Contexto) -> Result<Calculado> {
        com_resultado(ctx, |r| r.cenarios[0].viradas[0].estado = EstadoVirada::ForaDaFaixa)
    }

    fn calc_histograma(_: &PedidoCalculo, ctx: &Contexto) -> Result<Calculado> {
        com_resultado(ctx, |r| r.cenarios[0].saidas[0].histograma.as_mut().unwrap().contagens.iter_mut().for_each(|k| *k += 1))
    }

    fn calc_falha(_: &PedidoCalculo, _: &Contexto) -> Result<Calculado> {
        Err(avisos::erro(codigo::AMOSTRAS_INSUFICIENTES, "12 válidas"))
    }

    fn calc_invalido(_: &PedidoCalculo, ctx: &Contexto) -> Result<Calculado> {
        Ok(Calculado { estado: EstadoCalculo::Invalido, resultado: None, problemas: vec![avisos::aviso(codigo::CENTRO_FORA_DO_DOMINIO)], versoes: versoes(ctx) })
    }

    fn calc_quebrada(_: &PedidoCalculo, _: &Contexto) -> Result<Calculado> {
        Err(SicroError::Database("disco".into()))
    }

    fn gerar_falso(a: &CalculoAberto, m: &DescricaoModelo, i: &Identificacao, momento: DateTime<Utc>) -> Result<Saida> {
        PDFS.with(|c| c.set(c.get() + 1));
        let pdf = format!("%PDF falso {} {} {} {}", a.doc.id, m.id, i.perito.nome, momento.to_rfc3339()).into_bytes();
        Ok(Saida { pdf, paginas: 3, avisos: vec!["aviso do gerador".into()] })
    }

    fn meio_com(biblioteca: &Biblioteca, calcular: Calculadora) -> Meio<'_> {
        let perfil = PeritoProfile { full_name: "André".into(), registration: "123".into(), role: "Perito Criminal".into(), ..Default::default() };
        Meio { calcular, biblioteca, versao_sicro: "teste", agora: agora(), perfil, instituicao: InstitutionSettings::default() }
    }

    /// Um caso de verdade numa pasta temporária (manifesto, banco migrado, ocorrência).
    struct Caso {
        _pasta: tempfile::TempDir,
        ws: PathBuf,
        conn: Connection,
        occ: Uuid,
    }

    fn caso_com(peritos: &[&str]) -> Caso {
        let pasta = tempfile::tempdir().unwrap();
        let entrada = NewOccurrenceInput { peritos: peritos.iter().map(|p| p.to_string()).collect(), ..Default::default() };
        let ws = crate::workspace::create::create_workspace(entrada, pasta.path()).unwrap().path;
        let (ws, conn, occ) = banco(ws.to_str().unwrap()).unwrap();
        Caso { _pasta: pasta, ws, conn, occ }
    }

    fn caso() -> Caso {
        caso_com(&[])
    }

    fn outro_caso(c: &Caso) -> Uuid {
        let o = Uuid::new_v4();
        c.conn.execute("INSERT INTO occurrences (id, created_at, updated_at) VALUES (?1, 'x', 'x')", [o.to_string()]).unwrap();
        o
    }

    /// Grava o documento no caso (o `occurrence_id` passa a ser o do caso).
    fn gravar(c: &Caso, mut doc: CalculoDoc) -> CalculoDoc {
        doc.occurrence_id = c.occ;
        repo::inserir(&c.conn, &doc, &indice(&doc, modelo_do(&doc).as_ref())).unwrap();
        doc
    }

    fn pedido_de(doc: &CalculoDoc) -> PedidoSalvar {
        PedidoSalvar {
            id: doc.id,
            revisao: doc.revisao,
            titulo: doc.titulo.clone(),
            entradas: doc.entradas.clone(),
            cenarios: doc.cenarios.clone(),
            config: doc.config.clone(),
            ciencias: doc.ciencias.clone(),
        }
    }

    fn erro_de<T: std::fmt::Debug>(r: Result<T>) -> String {
        r.unwrap_err().to_string()
    }

    fn croqui(c: &Caso, id: Uuid, occ: Uuid, conteudo: &str) -> Croqui {
        let relative_path = format!("{}/croqui_{id}.sicrocroqui", crate::workspace::paths::REL_CROQUIS_DOCS);
        let p = c.ws.join(&relative_path);
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(&p, conteudo).unwrap();
        let cr = Croqui {
            id,
            occurrence_id: occ,
            title: "Croqui do local".into(),
            relative_path,
            status: CroquiStatus::Draft,
            schema_version: "0.1".into(),
            last_export_relative_path: None,
            kind: "viario".into(),
            created_at: agora(),
            updated_at: agora(),
        };
        croqui_repo::insert(&c.conn, &cr).unwrap();
        cr
    }

    fn carimbo(c: &Caso, cr: &Croqui) -> String {
        format!("sha256:{}", sha256_file(&c.ws.join(&cr.relative_path)).unwrap())
    }

    fn com_carimbo(doc: &mut CalculoDoc, k: &str) {
        let Procedencia::Croqui(p) = &mut doc.entradas.iter_mut().find(|e| e.chave == "d").unwrap().procedencia else { panic!() };
        p.carimbo = k.to_string();
    }

    /// O documento da fixture sem origens próprias (d informado, v_f no padrão): o estado de quem o lê como origem
    /// vale pela árvore inteira (pendência 3 do fecho), e os testes do primeiro nível não querem o nível de baixo.
    fn sem_origens(mut doc: CalculoDoc) -> CalculoDoc {
        doc.entradas.retain(|e| e.chave != "v_f");
        for e in doc.entradas.iter_mut().filter(|e| matches!(e.procedencia, Procedencia::Croqui(_))) {
            e.procedencia = Procedencia::Informado(ProcInformado { fonte: "Trena".into() });
        }
        doc
    }

    /// O documento da fixture com as duas origens em dia: o croqui (arquivo com o carimbo da entrada `d`) e o
    /// cálculo do `v_f` na revisão da cópia.
    fn com_origens(c: &Caso) -> (CalculoDoc, Croqui) {
        let cr = croqui(c, uuid(CROQUI), c.occ, "{\"croqui\": 1}");
        let mut origem = fixture_doc();
        (origem.id, origem.revisao, origem.titulo) = (uuid(ORIGEM), 3, "Arrasto depois do impacto".into());
        gravar(c, sem_origens(origem));
        let mut doc = fixture_doc();
        com_carimbo(&mut doc, &carimbo(c, &cr));
        (gravar(c, doc), cr)
    }

    fn calibracao(c: &Caso, occ: Uuid) -> Uuid {
        let id = Uuid::new_v4();
        c.conn
            .execute(
                "INSERT INTO video_speed_calibrations (id, occurrence_id, media_hash, method, reference_source, homography_json, author, created_at)
                 VALUES (?1, ?2, 'h', 'plane', 'campo', '[1,0,0,0,1,0,0,0,1]', 'x', '2026-11-25T13:00:00Z')",
                [id.to_string(), occ.to_string()],
            )
            .unwrap();
        id
    }

    fn velocidade(id: Uuid, occ: Uuid, calibracao: Uuid, criado: DateTime<Utc>, intervalo: Option<(f64, f64)>) -> VideoSpeedCalculation {
        VideoSpeedCalculation {
            id,
            occurrence_id: occ,
            media_hash: "9f2c".repeat(16),
            calibration_id: calibracao,
            points: Vec::new(),
            velocity_kmh: 68.0,
            vx_m_per_s: 0.0,
            vy_m_per_s: 0.0,
            se_m_per_s: None,
            ci_low: intervalo.map(|i| i.0),
            ci_high: intervalo.map(|i| i.1),
            confidence: None,
            r_squared: None,
            residuals: Vec::new(),
            mc_seed: None,
            mc_sigmas: None,
            mc_n: None,
            mc_failed: None,
            mc_mean_kmh: None,
            mc_median_kmh: None,
            mc_p2_5_kmh: None,
            mc_p97_5_kmh: None,
            limitations: vec!["Marcação manual.".into()],
            audit: serde_json::json!({}),
            author: "x".into(),
            created_at: criado,
        }
    }

    fn distancia(id: Uuid, occ: Uuid, calibracao: Uuid, criado: DateTime<Utc>) -> VideoDistanceMeasurement {
        VideoDistanceMeasurement {
            id,
            occurrence_id: occ,
            media_hash: "9f2c".repeat(16),
            calibration_id: calibracao,
            p1_px: 0.0,
            p1_py: 0.0,
            p2_px: 1.0,
            p2_py: 1.0,
            distance_m: 25.0,
            mc_seed: Some(1),
            mc_sigmas: None,
            mc_n: Some(1000),
            mc_failed: Some(0),
            mc_mean_m: Some(25.0),
            mc_median_m: Some(25.0),
            mc_p2_5_m: Some(24.2),
            mc_p97_5_m: Some(25.8),
            limitations: vec!["Paralaxe.".into()],
            audit: serde_json::json!({}),
            author: "x".into(),
            created_at: criado,
        }
    }

    fn auditorias(c: &Caso, acao: &str) -> u32 {
        c.conn.query_row("SELECT COUNT(*) FROM audit_logs WHERE action = ?1 AND module = 'reconstrucao'", [acao], |r| r.get(0)).unwrap()
    }

    fn situacoes(a: &CalculoAberto) -> Vec<(&str, SituacaoOrigem)> {
        a.origens.iter().map(|o| (o.chave.as_str(), o.situacao)).collect()
    }

    fn codigos(v: &[Aviso]) -> Vec<(&str, Option<&str>)> {
        v.iter().map(|a| (a.codigo.as_str(), a.chave.as_deref())).collect()
    }

    /// Ligações do fecho da F0 (contrato, (k)).
    mod fecho {
        include!("reconstrucao_fecho_testes.rs");
    }

    /// Ligações do fecho da F1 (contrato-f1, (l)).
    mod fecho_f1 {
        include!("reconstrucao_fecho_f1_testes.rs");
    }

    /// Ligações do fecho da F2 (contrato-f2, (l)).
    mod fecho_f2 {
        include!("reconstrucao_fecho_f2_testes.rs");
    }

    /// Ligações do fecho da F3 (contrato-f3, (p)).
    mod fecho_f3 {
        include!("reconstrucao_fecho_f3_testes.rs");
    }

    /// Ligações do fecho da F4 (contrato-f4, (o)).
    mod fecho_f4 {
        include!("reconstrucao_fecho_f4_testes.rs");
    }

    /// Ligações do fecho da F5 (contrato-f5, (o)).
    mod fecho_f5 {
        include!("reconstrucao_fecho_f5_testes.rs");
    }

    // ------------------------------------------------------------------ testes

    #[test]
    fn comandos_abrem_o_caso_pelo_manifesto() {
        let c = caso();
        let ws = c.ws.to_string_lossy().to_string();
        tauri::async_runtime::block_on(async {
            assert!(reconstrucao_listar(ws.clone()).await.unwrap().is_empty());
            let ms = reconstrucao_modelos().await.unwrap();
            // CONTRATO: F1 acrescenta o modelo de vários trechos ao registro (contrato-f1, (a) M-F1-2); M-F2-6: e a F2, o de evitabilidade; M-F3-7: e a F3, os dois de momentum; M-F4-6: e a F4, a guinada e a curva; M-F5-12: e a F5, as duas energias e o ΔV
            assert_eq!(ms.iter().map(|m| (m.id.as_str(), m.versao)).collect::<Vec<_>>(), [(frenagem::ID, 1), (crate::reconstrucao::modelos::trechos::ID, 1), (crate::reconstrucao::modelos::evitabilidade::ID, 1), (crate::reconstrucao::modelos::momentum_plano::ID, 1), (crate::reconstrucao::modelos::momentum_colinear::ID, 1), (crate::reconstrucao::modelos::guinada::ID, 1), (crate::reconstrucao::modelos::curva::ID, 1), (crate::reconstrucao::modelos::energia::ID, 1), (crate::reconstrucao::modelos::energia::ID_ENSAIO, 1), (crate::reconstrucao::modelos::delta_v::ID, 1)]);
            assert_eq!(&reconstrucao_biblioteca().await.unwrap(), biblioteca::biblioteca());
            assert_eq!(erro_de(reconstrucao_abrir(ws.clone(), "x".into()).await), "validation error: calculo_ausente");
            assert_eq!(erro_de(reconstrucao_excluir(ws.clone(), Uuid::new_v4().to_string()).await), "validation error: calculo_ausente");
            assert!(reconstrucao_listar("/caso/que/nao/existe".into()).await.is_err());
        });
        // o comando lê do mesmo banco que os testes gravam
        gravar(&c, fixture_doc());
        let l = tauri::async_runtime::block_on(reconstrucao_listar(ws)).unwrap();
        assert_eq!((l.len(), l[0].id), (1, fixture_doc().id));
    }

    #[test]
    fn id_que_nao_e_uuid_e_calculo_ausente() {
        let c = caso();
        let b = bib();
        let m = meio_com(&b, calc_fixture);
        let aus = "validation error: calculo_ausente";
        let novo = Uuid::new_v4().to_string();
        for id in ["", "abc", "0b6a4a52-7d0e", novo.as_str()] {
            assert_eq!(erro_de(abrir_impl(&c.conn, &c.occ, &c.ws, id, &m)), aus, "{id}");
            assert_eq!(erro_de(excluir_impl(&c.conn, &c.occ, id)), aus);
            assert_eq!(erro_de(duplicar_impl(&c.conn, &c.occ, &c.ws, id, &m)), aus);
            assert_eq!(erro_de(refazer_impl(&c.conn, &c.occ, id, &m)), aus);
            assert_eq!(erro_de(relatorio_impl(&c.conn, &c.occ, &c.ws, id, &m, gerar_falso)), aus);
        }
        for id in ["", "abc"] {
            assert_eq!(erro_de(medidas_impl(&c.conn, &c.occ, &c.ws, id)), aus);
        }
        let mut p = pedido_de(&fixture_doc());
        p.id = Uuid::new_v4();
        assert_eq!(erro_de(salvar_impl(&c.conn, &c.occ, &c.ws, p, &m)), aus);
        let ler = PedidoLeitura::Calculo(LeituraCalculo { id: Uuid::new_v4(), saida: "v".into(), item: 0, leitor: None, para: None });
        assert_eq!(erro_de(ler_origem_impl(&c.conn, &c.occ, &c.ws, &ler, &m)), aus);
    }

    /// `rand::random::<u64>() >> 11`: cabe em 53 bits e usa a faixa inteira.
    #[test]
    fn semente_sorteada_cabe_no_javascript() {
        let s: Vec<u64> = (0..2000).map(|_| sortear_semente()).collect();
        assert!(s.iter().all(|&x| x <= SEMENTE_MAX));
        assert!(s.iter().any(|&x| x > SEMENTE_MAX / 2), "metade de cima da faixa");
    }

    #[test]
    fn criar_com_os_padroes_do_modelo() {
        let c = caso();
        let b = bib();
        let m = meio_com(&b, calc_fixture);
        let antes = contas();
        let a = criar_impl(&c.conn, &c.occ, &c.ws, &PedidoCriar { modelo_id: frenagem::ID.into(), titulo: "  ".into() }, &m).unwrap();
        assert_eq!(contas(), antes + 1, "calcula ao criar");
        let d = modelos::atual(frenagem::ID).unwrap().descricao();
        let doc = &a.doc;
        assert_eq!(doc.titulo, d.titulo, "título vazio vira o do modelo");
        // os padrões do modelo, na ordem da descrição, com procedência padrão
        let esperadas: Vec<(String, Unidade, Distribuicao)> =
            d.entradas.iter().filter_map(|e| e.padrao.as_ref().map(|p| (e.chave.clone(), p.unidade, p.distribuicao.clone()))).collect();
        assert_eq!(esperadas.iter().map(|e| e.0.as_str()).collect::<Vec<_>>(), ["eta", "theta", "v_f", "g"]);
        assert_eq!(doc.entradas.iter().map(|e| (e.chave.clone(), e.unidade, e.distribuicao.clone())).collect::<Vec<_>>(), esperadas);
        assert!(doc.entradas.iter().all(|e| e.procedencia == Procedencia::Padrao && e.item == 0));
        assert_eq!((doc.config.n, doc.config.condicoes.len(), doc.config.correlacoes.len(), doc.cenarios.len()), (N_PADRAO, 0, 0, 0));
        assert!(doc.config.semente <= SEMENTE_MAX);
        assert_eq!((doc.revisao, doc.esquema, doc.estado, doc.criado_em, doc.atualizado_em), (1, 1, EstadoCalculo::Incompleto, agora(), agora()));
        assert_eq!(codigos(&doc.problemas), [(codigo::FALTA_ENTRADA, Some("d")), (codigo::FALTA_ENTRADA, Some("mu"))]);
        assert_eq!((doc.versoes.sicro.as_str(), doc.ciencias.len()), ("teste", 0));
        // perito do perfil (o caso não tem): nome, matrícula e cargo
        assert_eq!(doc.autor, AutorCalculo { nome: "André".into(), matricula: "123".into(), cargo: "Perito Criminal".into() });
        assert!(a.origens.is_empty() && a.avisos.is_empty());
        // gravado: documento e índice
        assert_eq!(repo::achar(&c.conn, &c.occ, &doc.id).unwrap().as_ref(), Some(doc));
        let l = listar_impl(&c.conn, &c.occ).unwrap();
        assert_eq!((l.len(), l[0].pergunta.as_str(), l[0].destaque.as_deref(), l[0].pendentes, l[0].estado), (1, "velocidade", None, 0, EstadoCalculo::Incompleto));
        // título informado, aparado; outra semente
        let b2 = criar_impl(&c.conn, &c.occ, &c.ws, &PedidoCriar { modelo_id: frenagem::ID.into(), titulo: " Veículo 2 ".into() }, &m).unwrap();
        assert_eq!(b2.doc.titulo, "Veículo 2");
        assert_ne!(b2.doc.config.semente, doc.config.semente);
        assert_ne!(b2.doc.id, doc.id);
        assert_eq!(auditorias(&c, "reconstrucao.criado"), 2);
        // modelo desconhecido: nada gravado
        let e = criar_impl(&c.conn, &c.occ, &c.ws, &PedidoCriar { modelo_id: "nao_existe".into(), titulo: String::new() }, &m);
        assert_eq!(erro_de(e), "validation error: modelo_desconhecido: nao_existe");
        assert_eq!(listar_impl(&c.conn, &c.occ).unwrap().len(), 2);
    }

    /// Regra do relatório do júri: o caso manda; o perito do caso que não é o do perfil fica sem cargo e matrícula.
    #[test]
    fn criar_com_o_autor_pela_regra_do_juri() {
        let pedido = PedidoCriar { modelo_id: frenagem::ID.into(), titulo: String::new() };
        let b = bib();
        let c = caso_com(&["Fulana de Tal"]);
        let a = criar_impl(&c.conn, &c.occ, &c.ws, &pedido, &meio_com(&b, calc_fixture)).unwrap();
        assert_eq!(a.doc.autor, AutorCalculo { nome: "Fulana de Tal".into(), matricula: String::new(), cargo: String::new() });
        let c = caso_com(&["andré"]);
        let a = criar_impl(&c.conn, &c.occ, &c.ws, &pedido, &meio_com(&b, calc_fixture)).unwrap();
        assert_eq!((a.doc.autor.matricula.as_str(), a.doc.autor.cargo.as_str()), ("123", "Perito Criminal"));
        let c = caso();
        let sem = Meio { perfil: PeritoProfile::default(), ..meio_com(&b, calc_fixture) };
        assert_eq!(criar_impl(&c.conn, &c.occ, &c.ws, &pedido, &sem).unwrap().doc.autor, AutorCalculo::default());
    }

    #[test]
    fn abrir_devolve_o_documento_com_as_origens() {
        let c = caso();
        let b = bib();
        let m = meio_com(&b, calc_fixture);
        let (doc, _) = com_origens(&c);
        let antes = contas();
        let a = abrir_impl(&c.conn, &c.occ, &c.ws, &doc.id.to_string(), &m).unwrap();
        assert_eq!(contas(), antes, "abrir não calcula");
        assert_eq!(a.doc, doc);
        assert_eq!(situacoes(&a), [("d", SituacaoOrigem::Atual), ("v_f", SituacaoOrigem::Atual)]);
        assert!(a.avisos.is_empty());
        // esquema mais novo
        c.conn.execute("UPDATE reconstrucao_calculos SET esquema = ?1 WHERE id = ?2", rusqlite::params![ESQUEMA + 1, doc.id.to_string()]).unwrap();
        assert_eq!(erro_de(abrir_impl(&c.conn, &c.occ, &c.ws, &doc.id.to_string(), &m)), format!("validation error: esquema: {}", ESQUEMA + 1));
        // de outro caso não abre
        let outro = outro_caso(&c);
        assert_eq!(erro_de(abrir_impl(&c.conn, &outro, &c.ws, &uuid(ORIGEM).to_string(), &m)), "validation error: calculo_ausente");
    }

    #[test]
    fn salvar_renomear_e_ciente_nao_recalculam() {
        let c = caso();
        let b = bib();
        let m = meio_com(&b, calc_fixture);
        let mut f = fixture_doc();
        f.ciencias.clear();
        let doc = gravar(&c, f);
        assert_eq!(listar_impl(&c.conn, &c.occ).unwrap()[0].pendentes, 2);
        let antes = contas();
        let mut p = pedido_de(&doc);
        p.titulo = " Novo nome ".into();
        p.ciencias = vec![Ciencia { codigo: codigo::NAO_CONFERIDA.into(), chave: Some("mu".into()), item: Some(0), n: None, ciente_em: "1999-01-01T00:00:00Z".into() }];
        let a = salvar_impl(&c.conn, &c.occ, &c.ws, p, &m).unwrap();
        assert_eq!(contas(), antes, "renomear e dar Ciente não chamam a calculadora");
        assert_eq!((&a.doc.resultado, &a.doc.versoes, a.doc.estado, &a.doc.problemas), (&doc.resultado, &doc.versoes, doc.estado, &doc.problemas));
        assert_eq!((a.doc.revisao, a.doc.titulo.as_str(), a.doc.atualizado_em, a.doc.criado_em), (doc.revisao + 1, "Novo nome", agora(), doc.criado_em));
        // a ciência nova é carimbada agora, não com o que veio
        assert_eq!(a.doc.ciencias.len(), 1);
        assert_eq!(a.doc.ciencias[0].ciente_em, "2026-11-25T15:00:00Z");
        assert_eq!(repo::achar(&c.conn, &c.occ, &doc.id).unwrap().as_ref(), Some(&a.doc));
        let l = &listar_impl(&c.conn, &c.occ).unwrap()[0];
        assert_eq!((l.pendentes, l.destaque.as_deref(), l.titulo.as_str()), (1, Some("91,0 km/h · 84,9–97,1"), "Novo nome"));
        // título vazio mantém o gravado
        let mut p = pedido_de(&a.doc);
        p.titulo = "   ".into();
        let a2 = salvar_impl(&c.conn, &c.occ, &c.ws, p, &m).unwrap();
        assert_eq!((a2.doc.titulo.as_str(), a2.doc.revisao), ("Novo nome", doc.revisao + 2));
        assert_eq!(contas(), antes);
        // revisão que outra janela já passou: recusa e não grava
        let mut velho = pedido_de(&a.doc);
        velho.titulo = "Outro".into();
        assert_eq!(erro_de(salvar_impl(&c.conn, &c.occ, &c.ws, velho, &m)), "validation error: revisao");
        assert_eq!(repo::achar(&c.conn, &c.occ, &doc.id).unwrap().unwrap().titulo, "Novo nome");
        assert_eq!(auditorias(&c, "reconstrucao.salvo"), 2);
    }

    #[test]
    fn salvar_com_entrada_n_ou_semente_recalcula() {
        let c = caso();
        let b = bib();
        let m = meio_com(&b, calc_fixture);
        let mut atual = gravar(&c, fixture_doc());
        assert_eq!(atual.versoes.sicro, "6.4.0");
        let mudancas: [(&str, fn(&mut PedidoSalvar)); 5] = [
            ("entrada", |p| p.entradas[0].distribuicao = Distribuicao::Normal { media: 27.5, desvio: 0.6, min: None, max: None }),
            ("n", |p| p.config.n = 100_000),
            ("semente", |p| p.config.semente += 1),
            ("condição", |p| p.config.condicoes.clear()),
            ("cenário", |p| p.cenarios.push(Cenario { chave: "limite_60".into(), rotulo: "60 km/h".into(), substituicoes: Vec::new() })),
        ];
        for (o_que, muda) in mudancas {
            let antes = contas();
            let mut p = pedido_de(&atual);
            muda(&mut p);
            let (entradas, cenarios, config) = (p.entradas.clone(), p.cenarios.clone(), p.config.clone());
            let a = salvar_impl(&c.conn, &c.occ, &c.ws, p, &m).unwrap();
            assert_eq!(contas(), antes + 1, "{o_que}");
            assert_eq!(
                (&a.doc.entradas, &a.doc.cenarios, &a.doc.config, a.doc.versoes.sicro.as_str(), a.doc.revisao),
                (&entradas, &cenarios, &config, "teste", atual.revisao + 1),
                "{o_que}"
            );
            atual = a.doc;
        }
        // calculadora que falha: nada gravado
        let mut p = pedido_de(&atual);
        p.config.n = 50_000;
        assert_eq!(erro_de(salvar_impl(&c.conn, &c.occ, &c.ws, p, &meio_com(&b, calc_quebrada))), "database error: disco");
        assert_eq!(repo::achar(&c.conn, &c.occ, &atual.id).unwrap().unwrap(), atual);
    }

    #[test]
    fn ciencias_ao_salvar() {
        let b = bib();
        // a de aviso que sumiu do resultado cai; a que fica guarda a data dela
        let c = caso();
        let doc = gravar(&c, fixture_doc());
        let mut p = pedido_de(&doc);
        p.config.n = 150_000;
        let a = salvar_impl(&c.conn, &c.occ, &c.ws, p, &meio_com(&b, calc_sem_grandeza_repetida)).unwrap();
        assert_eq!(a.doc.ciencias, doc.ciencias[..1]);
        assert_eq!(a.doc.ciencias[0].ciente_em, "2026-11-25T14:31:00Z");
        // a de aviso de estado fica enquanto o estado durar
        let c = caso();
        let m = meio_com(&b, calc_fixture);
        let (doc, cr) = com_origens(&c);
        std::fs::write(c.ws.join(&cr.relative_path), "alterado").unwrap();
        let mut p = pedido_de(&doc);
        p.ciencias.push(Ciencia { codigo: codigo::ORIGEM_DESATUALIZADA.into(), chave: Some("d".into()), item: Some(0), n: None, ciente_em: String::new() });
        let a = salvar_impl(&c.conn, &c.occ, &c.ws, p, &m).unwrap();
        assert_eq!(codigos(&a.avisos), [(codigo::ORIGEM_DESATUALIZADA, Some("d"))]);
        assert_eq!(a.doc.ciencias.len(), 3);
        assert_eq!(a.doc.ciencias[2].ciente_em, "2026-11-25T15:00:00Z");
        let a = salvar_impl(&c.conn, &c.occ, &c.ws, pedido_de(&a.doc), &m).unwrap();
        assert_eq!(a.doc.ciencias.len(), 3, "o estado continua: a ciência fica");
        // "Ler de novo": a entrada passa a ter o carimbo do arquivo; o aviso some e a ciência cai
        let mut p = pedido_de(&a.doc);
        let mut lido = a.doc.clone();
        com_carimbo(&mut lido, &carimbo(&c, &cr));
        p.entradas = lido.entradas;
        let a = salvar_impl(&c.conn, &c.occ, &c.ws, p, &m).unwrap();
        assert!(a.avisos.is_empty());
        assert_eq!(a.doc.ciencias, doc.ciencias);
        // sem resultado não há contra o que conferir: ficam as do pedido, carimbadas
        let novo = criar_impl(&c.conn, &c.occ, &c.ws, &PedidoCriar { modelo_id: frenagem::ID.into(), titulo: String::new() }, &m).unwrap().doc;
        let mut p = pedido_de(&novo);
        p.ciencias = vec![Ciencia { codigo: codigo::SEM_INCERTEZA.into(), chave: Some("d".into()), item: Some(0), n: None, ciente_em: String::new() }];
        let a = salvar_impl(&c.conn, &c.occ, &c.ws, p, &m).unwrap();
        assert_eq!((a.doc.ciencias.len(), a.doc.ciencias[0].ciente_em.as_str()), (1, "2026-11-25T15:00:00Z"));
    }

    #[test]
    fn excluir_apaga_a_linha() {
        let c = caso();
        let b = bib();
        let doc = gravar(&c, fixture_doc());
        let outro = outro_caso(&c);
        assert_eq!(erro_de(excluir_impl(&c.conn, &outro, &doc.id.to_string())), "validation error: calculo_ausente");
        excluir_impl(&c.conn, &c.occ, &doc.id.to_string()).unwrap();
        assert!(listar_impl(&c.conn, &c.occ).unwrap().is_empty());
        assert_eq!(erro_de(abrir_impl(&c.conn, &c.occ, &c.ws, &doc.id.to_string(), &meio_com(&b, calc_fixture))), "validation error: calculo_ausente");
        assert_eq!(erro_de(excluir_impl(&c.conn, &c.occ, &doc.id.to_string())), "validation error: calculo_ausente");
        assert_eq!(auditorias(&c, "reconstrucao.excluido"), 1);
    }

    #[test]
    fn duplicar_com_semente_nova() {
        let c = caso();
        let b = bib();
        let m = meio_com(&b, calc_fixture);
        let doc = gravar(&c, fixture_doc());
        let antes = contas();
        let a = duplicar_impl(&c.conn, &c.occ, &c.ws, &doc.id.to_string(), &m).unwrap();
        assert_eq!(contas(), antes + 1, "recalcula");
        assert_ne!(a.doc.id, doc.id);
        assert_ne!(a.doc.config.semente, doc.config.semente);
        assert!(a.doc.config.semente <= SEMENTE_MAX);
        assert_eq!((a.doc.titulo.as_str(), a.doc.revisao, a.doc.ciencias.len()), ("Velocidade — Veículo 1 (cópia)", 1, 0));
        assert_eq!((&a.doc.entradas, a.doc.config.n, &a.doc.config.condicoes, &a.doc.autor), (&doc.entradas, doc.config.n, &doc.config.condicoes, &doc.autor));
        assert_eq!((a.doc.versoes.sicro.as_str(), a.doc.criado_em), ("teste", agora()));
        assert_eq!(repo::achar(&c.conn, &c.occ, &doc.id).unwrap().unwrap(), doc, "o original fica como estava");
        assert_eq!(repo::achar(&c.conn, &c.occ, &a.doc.id).unwrap().unwrap(), a.doc);
        let l = listar_impl(&c.conn, &c.occ).unwrap();
        assert_eq!(l.iter().find(|r| r.id == a.doc.id).unwrap().pendentes, 2, "as ciências não vêm junto");
        assert_eq!(auditorias(&c, "reconstrucao.duplicado"), 1);
    }

    #[test]
    fn refazer_compara_os_numeros() {
        let c = caso();
        let b = bib();
        let doc = gravar(&c, fixture_doc());
        let id = doc.id.to_string();
        let refaz = |calc: Calculadora| refazer_impl(&c.conn, &c.occ, &id, &meio_com(&b, calc)).unwrap();
        assert_eq!(refaz(calc_fixture), Comparacao::Igual);
        assert_eq!(refaz(calc_so_textos), Comparacao::Igual, "t, mensagem, conclusão, memória e demais textos não contam");
        let esperado: Vec<Comparacao> = fixture("comparacoes-forma.json");
        assert_eq!(refaz(calc_um_numero), esperado[1]);
        // valor que não é número nem texto de exibição conta, com o texto JSON
        let dif = |campo: &str, gravado: &str, refeito: &str| Diferenca { campo: campo.into(), gravado: gravado.into(), refeito: refeito.into() };
        assert_eq!(refaz(calc_estado_da_virada), Comparacao::Diferente { diferencas: vec![dif("cenarios[0].viradas[0].estado", "\"na_faixa\"", "\"fora_da_faixa\"")] });
        // até 20 diferenças
        let Comparacao::Diferente { diferencas } = refaz(calc_histograma) else { panic!() };
        assert_eq!(diferencas.len(), DIFERENCAS_MAX);
        assert_eq!(diferencas[0], dif("cenarios[0].saidas[0].histograma.contagens[0]", "51", "52"));
        // não grava nada
        assert_eq!(repo::achar(&c.conn, &c.occ, &doc.id).unwrap().unwrap(), doc);
        assert_eq!(auditorias(&c, "reconstrucao.refeito"), 5);
    }

    /// O banco adulterado: o Refazer recalcula das entradas e acusa o número trocado no resultado gravado; um texto
    /// trocado não conta.
    #[test]
    fn refazer_acusa_o_gravado_adulterado() {
        let c = caso();
        let b = bib();
        let m = meio_com(&b, calc_fixture);
        let doc = gravar(&c, fixture_doc());
        let id = doc.id.to_string();
        let adultera = |muda: fn(&mut ResultadoCalculo)| {
            let mut r = fixture_doc().resultado.unwrap();
            muda(&mut r);
            c.conn
                .execute("UPDATE reconstrucao_calculos SET resultado_json = ?1 WHERE id = ?2", rusqlite::params![serde_json::to_string(&r).unwrap(), id])
                .unwrap();
        };
        adultera(|r| r.cenarios[0].saidas[0].percentis.p97_5.v = 97.2);
        let certo = formato::curto(doc.resultado.as_ref().unwrap().cenarios[0].saidas[0].percentis.p97_5.v);
        assert_eq!(
            refazer_impl(&c.conn, &c.occ, &id, &m).unwrap(),
            Comparacao::Diferente {
                diferencas: vec![Diferenca { campo: "cenarios[0].saidas[0].percentis.p97_5.v".into(), gravado: "97,2".into(), refeito: certo }]
            }
        );
        adultera(|r| {
            r.cenarios[0].saidas[0].percentis.p97_5.t = "97,2".into();
            r.avisos[0].mensagem = "outra".into();
        });
        assert_eq!(refazer_impl(&c.conn, &c.occ, &id, &m).unwrap(), Comparacao::Igual);
    }

    #[test]
    fn refazer_nao_comparavel() {
        let c = caso();
        let b = bib();
        let motivo = |doc: &CalculoDoc, calc: Calculadora| refazer_impl(&c.conn, &c.occ, &doc.id.to_string(), &meio_com(&b, calc));
        let nc = |m: &str| Comparacao::NaoComparavel { motivo: m.into() };
        let variante = |muda: fn(&mut CalculoDoc)| {
            let mut d = fixture_doc();
            d.id = Uuid::new_v4();
            muda(&mut d);
            gravar(&c, d)
        };
        let antes = contas();
        let sem = variante(|d| (d.resultado, d.estado) = (None, EstadoCalculo::Incompleto));
        assert_eq!(motivo(&sem, calc_fixture).unwrap(), nc("sem_resultado"));
        let desconhecido = variante(|d| d.modelo_versao = 99);
        assert_eq!(motivo(&desconhecido, calc_fixture).unwrap(), nc("modelo_desconhecido"));
        let motor = variante(|d| d.versoes.motor = VERSAO_MOTOR + 1);
        assert_eq!(motivo(&motor, calc_fixture).unwrap(), nc("motor"));
        assert_eq!(contas(), antes, "nos três, nada é recalculado");
        // erro do recálculo: o código
        let doc = gravar(&c, fixture_doc());
        assert_eq!(motivo(&doc, calc_falha).unwrap(), nc("amostras_insuficientes"));
        assert_eq!(motivo(&doc, calc_invalido).unwrap(), nc("centro_fora_do_dominio"));
        // falha que não é do pedido sobe como erro
        assert_eq!(erro_de(motivo(&doc, calc_quebrada)), "database error: disco");
    }

    #[test]
    fn medidas_do_caso() {
        let c = caso();
        let as_ = |h: u32| Utc.with_ymd_and_hms(2026, 11, 25, h, 0, 0).unwrap();
        let cal = calibracao(&c, c.occ);
        video_speed_repo::insert_calculation(&c.conn, &velocidade(Uuid::new_v4(), c.occ, cal, as_(13), None)).unwrap();
        video_speed_repo::insert_calculation(&c.conn, &velocidade(uuid(VELOCIDADE), c.occ, cal, as_(14), Some((64.0, 72.0)))).unwrap();
        video_distance_repo::insert_measurement(&c.conn, &distancia(uuid(DISTANCIA), c.occ, cal, as_(14))).unwrap();
        // medida de outro caso não entra
        let outro = outro_caso(&c);
        let cal2 = calibracao(&c, outro);
        video_distance_repo::insert_measurement(&c.conn, &distancia(Uuid::new_v4(), outro, cal2, as_(16))).unwrap();
        // cálculos: A e E completos; B com aviso pericial sem ciência; C incompleto; D de esquema mais novo
        let a = gravar(&c, sem_origens(fixture_doc()));
        let mut e = sem_origens(fixture_doc());
        (e.id, e.titulo) = (uuid(ORIGEM), "Arrasto depois do impacto".into());
        let e = gravar(&c, e);
        let mut bb = fixture_doc();
        (bb.id, bb.ciencias) = (Uuid::new_v4(), Vec::new());
        gravar(&c, bb);
        let mut cc = fixture_doc();
        (cc.id, cc.resultado, cc.estado) = (Uuid::new_v4(), None, EstadoCalculo::Incompleto);
        gravar(&c, cc);
        let mut dd = fixture_doc();
        dd.id = Uuid::new_v4();
        gravar(&c, dd.clone());
        // CONTRATO: M-F4-6: "mais novo" = ESQUEMA + 1 (a F4 lê o esquema 2)
        c.conn.execute("UPDATE reconstrucao_calculos SET esquema = ?1 WHERE id = ?2", rusqlite::params![ESQUEMA + 1, dd.id.to_string()]).unwrap();

        let md = medidas_impl(&c.conn, &c.occ, &c.ws, &a.id.to_string()).unwrap();
        let forma: MedidasDisponiveis = fixture("medidas-forma.json");
        assert_eq!(md.video.len(), 3);
        assert_eq!(md.video[..2], forma.video[..], "as mais novas primeiro; rótulo e resumo de D-A");
        assert_eq!((md.video[2].resumo.as_str(), md.video[2].rotulo.as_str(), md.video[2].tem_intervalo), ("68,0 km/h", "Velocidade · 25/11/2026 10:00", false));
        assert_eq!(md.calculos, ponte::saidas_de(&e), "sem o próprio, sem pendência, sem incompleto, sem ilegível");
        assert_eq!(md.calculos.iter().map(|s| (s.saida.as_str(), s.calculo_id)).collect::<Vec<_>>(), [("v", e.id), ("f", e.id)]);
        // do ponto de vista do E, o A aparece
        let md = medidas_impl(&c.conn, &c.occ, &c.ws, &e.id.to_string()).unwrap();
        assert!(!md.calculos.is_empty() && md.calculos.iter().all(|s| s.calculo_id == a.id));
    }

    #[test]
    fn ler_origem_de_cada_tipo() {
        let c = caso();
        let b = bib();
        let m = meio_com(&b, calc_fixture);
        let leituras: Vec<PedidoLeitura> = fixture("leituras-forma.json");
        let ler = |p: &PedidoLeitura| ler_origem_impl(&c.conn, &c.occ, &c.ws, p, &m);
        // croqui: o título do banco; o carimbo é o SHA-256 do arquivo (os hex abaixo saíram do hashlib do Python)
        let cr = croqui(&c, uuid(CROQUI), c.occ, "conteúdo 1");
        let l = ler(&leituras[0]).unwrap();
        let Procedencia::Croqui(p) = &l.procedencia else { panic!() };
        assert_eq!(p.carimbo, "sha256:35ec656de6bd9a33f279459e42eaba26616900730d4bde3c258db9f346a3176e");
        assert_eq!((p.croqui_titulo.as_str(), &l.distribuicao, p.lido_em, p.tracado_m), ("Croqui do local", &Distribuicao::Fixo { valor: 27.5 }, agora(), 30.1));
        // só o updated_at muda (exportar o PNG): o carimbo fica
        croqui_repo::touch(&c.conn, &cr.id, agora() + chrono::Duration::hours(1), Some("x.png"), None).unwrap();
        assert_eq!(ler(&leituras[0]).unwrap(), l);
        // o arquivo muda: o carimbo muda
        std::fs::write(c.ws.join(&cr.relative_path), "conteúdo 2").unwrap();
        let Procedencia::Croqui(p2) = ler(&leituras[0]).unwrap().procedencia else { panic!() };
        assert_eq!(p2.carimbo, "sha256:e62b9b0fcc1aa8ed0bedfc5f1ccfba5d687efd79177f8a5b8e134f37702f5a42");
        // arquivo que sumiu; croqui de outro caso; croqui que não existe
        std::fs::remove_file(c.ws.join(&cr.relative_path)).unwrap();
        assert_eq!(erro_de(ler(&leituras[0])), "validation error: origem_invalida: arquivo do croqui");
        let outro = outro_caso(&c);
        let alheio = croqui(&c, Uuid::new_v4(), outro, "do outro caso");
        let PedidoLeitura::Croqui(mut lc) = leituras[0].clone() else { panic!() };
        lc.croqui_id = alheio.id;
        assert_eq!(erro_de(ler(&PedidoLeitura::Croqui(lc.clone()))), "validation error: origem_invalida: croqui");
        lc.croqui_id = Uuid::new_v4();
        assert_eq!(erro_de(ler(&PedidoLeitura::Croqui(lc))), "validation error: origem_invalida: croqui");
        // vídeo: as duas medidas; a de outro caso não
        let cal = calibracao(&c, c.occ);
        video_speed_repo::insert_calculation(&c.conn, &velocidade(uuid(VELOCIDADE), c.occ, cal, agora(), Some((64.0, 72.0)))).unwrap();
        video_distance_repo::insert_measurement(&c.conn, &distancia(uuid(DISTANCIA), c.occ, cal, agora())).unwrap();
        let v = ler(&leituras[1]).unwrap();
        assert_eq!(v, ponte::de_video_velocidade(&velocidade(uuid(VELOCIDADE), c.occ, cal, agora(), Some((64.0, 72.0))), agora()));
        assert_eq!(v.unidade, Unidade::KmH);
        let d = ler(&leituras[2]).unwrap();
        assert_eq!((d.unidade, matches!(&d.procedencia, Procedencia::Video(p) if p.id == uuid(DISTANCIA))), (Unidade::M, true));
        let cal2 = calibracao(&c, outro);
        let alheia = Uuid::new_v4();
        video_speed_repo::insert_calculation(&c.conn, &velocidade(alheia, outro, cal2, agora(), None)).unwrap();
        assert_eq!(erro_de(ler(&PedidoLeitura::VideoVelocidade(crate::models::reconstrucao::LeituraVideo { id: alheia }))), "validation error: origem_invalida: vídeo");
        assert_eq!(erro_de(ler(&PedidoLeitura::VideoDistancia(crate::models::reconstrucao::LeituraVideo { id: uuid(VELOCIDADE) }))), "validation error: origem_invalida: vídeo");
        // cálculo: a cópia; com pendência, recusa
        let mut origem = sem_origens(fixture_doc());
        (origem.id, origem.revisao) = (uuid(ORIGEM), 3);
        let origem = gravar(&c, origem);
        let lida = ler(&leituras[3]).unwrap();
        assert_eq!(lida, ponte::de_calculo(&origem, "v", 0, agora()).unwrap());
        let mut pend = fixture_doc();
        (pend.id, pend.ciencias) = (Uuid::new_v4(), Vec::new());
        let pend = gravar(&c, pend);
        let pede = |id: Uuid| PedidoLeitura::Calculo(LeituraCalculo { id, saida: "v".into(), item: 0, leitor: None, para: None });
        assert_eq!(erro_de(ler(&pede(pend.id))), "validation error: ciencia: nao_conferida, grandeza_repetida");
        let novo = criar_impl(&c.conn, &c.occ, &c.ws, &PedidoCriar { modelo_id: frenagem::ID.into(), titulo: String::new() }, &m).unwrap().doc;
        assert_eq!(erro_de(ler(&pede(novo.id))), "validation error: sem_resultado");
        // biblioteca
        let lb = ler(&leituras[4]).unwrap();
        assert_eq!(lb, ponte::de_biblioteca(&b, "fixture_atrito").unwrap());
        assert!(erro_de(ler(&PedidoLeitura::Biblioteca(LeituraBiblioteca { id: "nao_existe".into() }))).starts_with("validation error: origem_invalida"));
    }

    #[test]
    fn origens_do_croqui_e_do_calculo() {
        use SituacaoOrigem::{Atual, Ausente, Desatualizada};
        let c = caso();
        let b = bib();
        let m = meio_com(&b, calc_fixture);
        let (doc, cr) = com_origens(&c);
        let abre = || abrir_impl(&c.conn, &c.occ, &c.ws, &doc.id.to_string(), &m).unwrap();
        assert_eq!(situacoes(&abre()), [("d", Atual), ("v_f", Atual)]);
        // exportar o PNG muda o updated_at, não o arquivo
        croqui_repo::touch(&c.conn, &cr.id, agora() + chrono::Duration::hours(2), Some("x.png"), None).unwrap();
        assert_eq!(situacoes(&abre()), [("d", Atual), ("v_f", Atual)]);
        // o arquivo do croqui mudou
        let arquivo = c.ws.join(&cr.relative_path);
        std::fs::write(&arquivo, "outro desenho").unwrap();
        let a = abre();
        assert_eq!(situacoes(&a), [("d", Desatualizada), ("v_f", Atual)]);
        assert_eq!(codigos(&a.avisos), [(codigo::ORIGEM_DESATUALIZADA, Some("d"))]);
        assert_eq!((a.avisos[0].nivel, a.avisos[0].item), (Nivel::Pericial, Some(0)));
        // o cálculo de origem foi regravado (revisão nova)
        c.conn.execute("UPDATE reconstrucao_calculos SET revisao = 4 WHERE id = ?1", [ORIGEM]).unwrap();
        let a = abre();
        assert_eq!(situacoes(&a), [("d", Desatualizada), ("v_f", Desatualizada)]);
        assert_eq!(codigos(&a.avisos), [(codigo::ORIGEM_DESATUALIZADA, Some("d")), (codigo::ORIGEM_DESATUALIZADA, Some("v_f"))]);
        // o cálculo de origem sumiu; ordem do catálogo antes da canônica
        c.conn.execute("DELETE FROM reconstrucao_calculos WHERE id = ?1", [ORIGEM]).unwrap();
        let a = abre();
        assert_eq!(situacoes(&a), [("d", Desatualizada), ("v_f", Ausente)]);
        assert_eq!(codigos(&a.avisos), [(codigo::ORIGEM_DESATUALIZADA, Some("d")), (codigo::ORIGEM_AUSENTE, Some("v_f"))]);
        // o arquivo do croqui sumiu; a origem volta, mas na revisão nova
        std::fs::remove_file(&arquivo).unwrap();
        let mut origem = fixture_doc();
        (origem.id, origem.revisao) = (uuid(ORIGEM), 5);
        gravar(&c, origem);
        let a = abre();
        assert_eq!(situacoes(&a), [("d", Ausente), ("v_f", Desatualizada)]);
        assert_eq!(codigos(&a.avisos), [(codigo::ORIGEM_DESATUALIZADA, Some("v_f")), (codigo::ORIGEM_AUSENTE, Some("d"))]);
        // linha do croqui apagada; cálculo de origem ilegível (esquema mais novo)
        std::fs::write(&arquivo, "{\"croqui\": 1}").unwrap();
        croqui_repo::delete(&c.conn, &cr.id).unwrap();
        c.conn.execute("UPDATE reconstrucao_calculos SET esquema = 9 WHERE id = ?1", [ORIGEM]).unwrap();
        assert_eq!(situacoes(&abre()), [("d", Ausente), ("v_f", Ausente)]);
        // os avisos de estado não entram no documento
        assert_eq!(abre().doc, doc);
        // a ordem das origens é a canônica, não a do documento
        let mut invertido = doc.clone();
        invertido.entradas.reverse();
        let o = origens_de(&c.conn, &c.occ, &c.ws, &invertido, modelo_do(&doc).as_ref());
        assert_eq!(o.iter().map(|x| x.chave.as_str()).collect::<Vec<_>>(), ["d", "v_f"]);
    }

    #[test]
    fn origem_do_video() {
        let c = caso();
        let b = bib();
        let m = meio_com(&b, calc_fixture);
        let lidas: Vec<EntradaLida> = fixture("lidas-forma.json");
        let video = lidas.iter().find(|l| matches!(&l.procedencia, Procedencia::Video(v) if v.medida == TipoMedidaVideo::Distancia)).unwrap();
        let mut doc = fixture_doc();
        let d = doc.entradas.iter_mut().find(|e| e.chave == "d").unwrap();
        (d.distribuicao, d.procedencia) = (video.distribuicao.clone(), video.procedencia.clone());
        let doc = gravar(&c, doc);
        let estado = || situacoes(&abrir_impl(&c.conn, &c.occ, &c.ws, &doc.id.to_string(), &m).unwrap())[0].1;
        assert_eq!(estado(), SituacaoOrigem::Ausente);
        // a medida de outro caso não conta
        let outro = outro_caso(&c);
        let cal = calibracao(&c, outro);
        video_distance_repo::insert_measurement(&c.conn, &distancia(uuid(DISTANCIA), outro, cal, agora())).unwrap();
        assert_eq!(estado(), SituacaoOrigem::Ausente);
        c.conn.execute("UPDATE video_distance_measurements SET occurrence_id = ?1 WHERE id = ?2", [c.occ.to_string(), DISTANCIA.to_string()]).unwrap();
        assert_eq!(estado(), SituacaoOrigem::Atual);
    }

    #[test]
    fn fora_da_biblioteca_so_na_tela() {
        let c = caso();
        let mut f = fixture_doc();
        f.entradas.iter_mut().find(|e| e.chave == "mu").unwrap().procedencia = Procedencia::Informado(ProcInformado { fonte: "ensaio".into() });
        let doc = gravar(&c, f);
        // biblioteca de mentira: atrito conferido de 0,8 a 0,9; o central de μ é 0,75
        let faixa = |min: f64, max: f64| {
            let mut b = bib();
            b.entradas[0].conferencia = NivelConferencia::PrimariaAberta;
            b.entradas[0].distribuicao = Distribuicao::Uniforme { min, max };
            b
        };
        let fora = faixa(0.8, 0.9);
        let a = abrir_impl(&c.conn, &c.occ, &c.ws, &doc.id.to_string(), &meio_com(&fora, calc_fixture)).unwrap();
        // depois dos de origem (as duas origens não existem neste caso)
        assert_eq!(codigos(&a.avisos), [(codigo::ORIGEM_AUSENTE, Some("d")), (codigo::ORIGEM_AUSENTE, Some("v_f")), (codigo::FORA_DA_BIBLIOTECA, Some("mu"))]);
        assert_eq!(a.avisos[2].nivel, Nivel::Aviso);
        assert!(a.doc.resultado.as_ref().unwrap().avisos.iter().all(|x| x.codigo != codigo::FORA_DA_BIBLIOTECA), "não entra no resultado");
        assert_eq!(repo::achar(&c.conn, &c.occ, &doc.id).unwrap().unwrap(), doc);
        let dentro = faixa(0.7, 0.8);
        let a = abrir_impl(&c.conn, &c.occ, &c.ws, &doc.id.to_string(), &meio_com(&dentro, calc_fixture)).unwrap();
        assert!(a.avisos.iter().all(|x| x.codigo != codigo::FORA_DA_BIBLIOTECA));
        // salvar devolve os mesmos avisos de estado
        let s = salvar_impl(&c.conn, &c.occ, &c.ws, pedido_de(&doc), &meio_com(&fora, calc_fixture)).unwrap();
        assert_eq!(codigos(&s.avisos)[2], (codigo::FORA_DA_BIBLIOTECA, Some("mu")));
    }

    #[test]
    fn relatorio_grava_o_pdf() {
        let c = caso();
        let b = bib();
        let m = meio_com(&b, calc_fixture);
        let (doc, _) = com_origens(&c);
        let id = doc.id.to_string();
        let r = relatorio_impl(&c.conn, &c.occ, &c.ws, &id, &m, gerar_falso).unwrap();
        // 15:00 UTC = 12:00 em Brasília
        let nome = "Velocidade — Veículo 1 - 2026-11-25 1200.pdf";
        assert_eq!(r.relativo, format!("Exportações/Reconstrução/{nome}"));
        let bytes = std::fs::read(c.ws.join("Exportações").join("Reconstrução").join(nome)).unwrap();
        assert_eq!(r.sha256, sha256_bytes(&bytes));
        assert!(String::from_utf8(bytes).unwrap().starts_with(&format!("%PDF falso {} {} André", doc.id, frenagem::ID)));
        assert_eq!((r.paginas, r.avisos.clone()), (3, vec!["aviso do gerador".to_string()]));
        // o mesmo minuto de novo: não sobrescreve
        let r2 = relatorio_impl(&c.conn, &c.occ, &c.ws, &id, &m, gerar_falso).unwrap();
        assert_eq!(r2.relativo, "Exportações/Reconstrução/Velocidade — Veículo 1 - 2026-11-25 1200 (2).pdf");
        // título com caractere proibido em nome de arquivo
        let mut p = pedido_de(&doc);
        p.titulo = "V1: frenagem/arrasto".into();
        salvar_impl(&c.conn, &c.occ, &c.ws, p, &m).unwrap();
        let r3 = relatorio_impl(&c.conn, &c.occ, &c.ws, &id, &m, gerar_falso).unwrap();
        assert_eq!(r3.relativo, "Exportações/Reconstrução/V1_ frenagem_arrasto - 2026-11-25 1200.pdf");
        assert!(c.ws.join("Exportações").join("Reconstrução").join("V1_ frenagem_arrasto - 2026-11-25 1200.pdf").is_file());
        assert_eq!(auditorias(&c, "reconstrucao.relatorio"), 3);
    }

    #[test]
    fn relatorio_recusa() {
        let c = caso();
        let b = bib();
        let m = meio_com(&b, calc_fixture);
        let (doc, cr) = com_origens(&c);
        let id = doc.id.to_string();
        let antes = pdfs();
        let gera = |m: &Meio| relatorio_impl(&c.conn, &c.occ, &c.ws, &id, m, gerar_falso);
        // aviso pericial do resultado sem ciência
        let mut p = pedido_de(&doc);
        p.ciencias.truncate(1);
        let d = salvar_impl(&c.conn, &c.occ, &c.ws, p, &m).unwrap().doc;
        assert_eq!(erro_de(gera(&m)), "validation error: ciencia: grandeza_repetida");
        // aviso de estado: o croqui mudou depois da leitura
        let mut p = pedido_de(&d);
        p.ciencias = doc.ciencias.clone();
        let d = salvar_impl(&c.conn, &c.occ, &c.ws, p, &m).unwrap().doc;
        std::fs::write(c.ws.join(&cr.relative_path), "outro desenho").unwrap();
        assert_eq!(erro_de(gera(&m)), "validation error: ciencia: origem_desatualizada");
        // sem perito: nem o caso nem o perfil têm um
        let sem = Meio { perfil: PeritoProfile::default(), ..meio_com(&b, calc_fixture) };
        let mut p = pedido_de(&d);
        p.ciencias.push(Ciencia { codigo: codigo::ORIGEM_DESATUALIZADA.into(), chave: Some("d".into()), item: Some(0), n: None, ciente_em: String::new() });
        salvar_impl(&c.conn, &c.occ, &c.ws, p, &m).unwrap();
        assert_eq!(erro_de(gera(&sem)), "validation error: perito_ausente");
        assert_eq!(pdfs(), antes, "recusado antes de gerar");
        // com o Ciente na origem alterada, sai
        assert!(gera(&m).is_ok());
        // cálculo sem resultado
        let novo = criar_impl(&c.conn, &c.occ, &c.ws, &PedidoCriar { modelo_id: frenagem::ID.into(), titulo: String::new() }, &m).unwrap().doc;
        assert_eq!(erro_de(relatorio_impl(&c.conn, &c.occ, &c.ws, &novo.id.to_string(), &m, gerar_falso)), "validation error: sem_resultado");
        assert_eq!(pdfs(), antes + 1);
        let pasta = c.ws.join("Exportações").join("Reconstrução");
        assert_eq!(std::fs::read_dir(pasta).unwrap().count(), 1);
    }

    // ------------------------------------------------------------------ fecho (com as peças de verdade)

    #[test]
    fn salvar_com_a_calculadora_de_verdade() {
        let c = caso();
        let m = meio_com(biblioteca::biblioteca(), calculo::calcular);
        let a = criar_impl(&c.conn, &c.occ, &c.ws, &PedidoCriar { modelo_id: frenagem::ID.into(), titulo: String::new() }, &m).unwrap();
        assert_eq!(a.doc.estado, EstadoCalculo::Incompleto);
        let informado = |chave: &str, unidade: Unidade, valor: f64| EntradaVinculada {
            chave: chave.into(),
            item: 0,
            unidade,
            distribuicao: Distribuicao::Fixo { valor },
            procedencia: Procedencia::Informado(ProcInformado { fonte: "teste".into() }),
        };
        let mut p = pedido_de(&a.doc);
        p.entradas.insert(0, informado("mu", Unidade::Adim, 0.8));
        p.entradas.insert(0, informado("d", Unidade::M, 63.0));
        let a = salvar_impl(&c.conn, &c.occ, &c.ws, p, &m).unwrap();
        assert_eq!(a.doc.estado, EstadoCalculo::Calculado, "{:?}", a.doc.problemas);
        assert_eq!(listar_impl(&c.conn, &c.occ).unwrap()[0].destaque.as_deref(), Some("113,2 km/h"));
        assert_eq!(refazer_impl(&c.conn, &c.occ, &a.doc.id.to_string(), &m).unwrap(), Comparacao::Igual);
    }

    #[test]
    fn relatorio_com_o_pdf_de_verdade() {
        let c = caso();
        let b = bib();
        let m = meio_com(&b, calc_fixture);
        let (doc, _) = com_origens(&c);
        let r = relatorio_impl(&c.conn, &c.occ, &c.ws, &doc.id.to_string(), &m, relatorio::gerar).unwrap();
        let bytes = std::fs::read(r.relativo.split('/').fold(c.ws.clone(), |p, x| p.join(x))).unwrap();
        assert!(bytes.starts_with(b"%PDF"));
        assert_eq!(r.sha256, sha256_bytes(&bytes));
        assert!(r.paginas >= 1 && r.avisos.is_empty(), "{:?}", r.avisos);
    }

    // ------------------------------------------------------------------ F1, pacote P2

    fn chaves_e_itens(v: &[EntradaVinculada]) -> Vec<(&str, u32)> {
        v.iter().map(|e| (e.chave.as_str(), e.item)).collect()
    }

    /// contrato-f1 (g): `padroes` pela `Forma::com_tipos(desc, &[])`; o item só tem as entradas do primeiro tipo.
    #[test]
    fn p2_criar_do_modelo_de_trechos_com_os_padroes_pela_forma() {
        use crate::reconstrucao::modelos::trechos;
        let c = caso();
        let b = bib();
        let a = criar_impl(&c.conn, &c.occ, &c.ws, &PedidoCriar { modelo_id: trechos::ID.into(), titulo: String::new() }, &meio_com(&b, calc_fixture)).unwrap();
        let d = modelos::atual(trechos::ID).unwrap().descricao();
        assert_eq!(chaves_e_itens(&a.doc.entradas), [("v_f", 0), ("g", 0), ("eta", 0), ("theta", 0)]);
        for e in &a.doc.entradas {
            let p = d.entradas.iter().find(|x| x.chave == e.chave).unwrap().padrao.as_ref().unwrap();
            assert_eq!((e.procedencia.clone(), e.unidade, &e.distribuicao), (Procedencia::Padrao, p.unidade, &p.distribuicao), "{}", e.chave);
        }
        assert_eq!(repo::achar(&c.conn, &c.occ, &a.doc.id).unwrap().unwrap().entradas, a.doc.entradas);

        // a regra, não o acaso: com padrão no `fa` (só do arrasto), o item de frenagem continua sem ele
        let padrao_theta = d.entradas.iter().find(|e| e.chave == "theta").unwrap().padrao.clone();
        let mut com_fa = d.clone();
        com_fa.entradas.iter_mut().find(|e| e.chave == "fa").unwrap().padrao = padrao_theta;
        assert_eq!(chaves_e_itens(&padroes(&com_fa).unwrap()), [("v_f", 0), ("g", 0), ("eta", 0), ("theta", 0)]);
        // primeiro tipo = arrasto: o item vem com o que o arrasto tem de padrão
        let mut arrasto_antes = com_fa.clone();
        arrasto_antes.grupos[0].tipos.reverse();
        assert_eq!(chaves_e_itens(&padroes(&arrasto_antes).unwrap()), [("v_f", 0), ("g", 0), ("fa", 0), ("theta", 0)]);
        // mínimo de 2 itens: os dois, na ordem canônica
        let mut dois = d.clone();
        dois.grupos[0].min = 2;
        assert_eq!(chaves_e_itens(&padroes(&dois).unwrap()), [("v_f", 0), ("g", 0), ("eta", 0), ("theta", 0), ("eta", 1), ("theta", 1)]);
        // o modelo sem grupo segue como na F0
        let f = modelos::atual(frenagem::ID).unwrap().descricao();
        assert_eq!(chaves_e_itens(&padroes(&f).unwrap()), [("eta", 0), ("theta", 0), ("v_f", 0), ("g", 0)]);
    }

    /// D11: a lista soma uma pendência por origem alterada ou ausente sem ciência, só em cálculo `calculado`.
    #[test]
    fn p2_lista_com_origem_alterada_sem_ciencia() {
        let c = caso();
        let b = bib();
        let m = meio_com(&b, calc_fixture);
        let (doc, cr) = com_origens(&c);
        let mut incompleto = fixture_doc();
        (incompleto.id, incompleto.titulo, incompleto.estado, incompleto.resultado) = (Uuid::new_v4(), "Incompleto".into(), EstadoCalculo::Incompleto, None);
        let incompleto = gravar(&c, incompleto);
        let pendentes = |id: Uuid| listar_com_estado_impl(&c.conn, &c.occ, &c.ws).unwrap().into_iter().find(|r| r.id == id).unwrap().pendentes;
        assert_eq!((pendentes(doc.id), pendentes(uuid(ORIGEM)), pendentes(incompleto.id)), (0, 0, 0), "origens em dia");
        // o arquivo do croqui mudou: uma pendência; o índice sozinho não vê
        std::fs::write(c.ws.join(&cr.relative_path), "outro desenho").unwrap();
        assert_eq!(pendentes(doc.id), 1);
        assert_eq!(listar_impl(&c.conn, &c.occ).unwrap().iter().find(|r| r.id == doc.id).unwrap().pendentes, 0);
        // pelo comando
        let l = tauri::async_runtime::block_on(reconstrucao_listar(c.ws.to_string_lossy().to_string())).unwrap();
        assert_eq!(l.iter().find(|r| r.id == doc.id).unwrap().pendentes, 1);
        // a origem de cálculo regravada: uma por origem (o mesmo código duas vezes conta dois)
        c.conn.execute("UPDATE reconstrucao_calculos SET revisao = 4 WHERE id = ?1", [ORIGEM]).unwrap();
        assert_eq!(pendentes(doc.id), 2);
        // cálculo que não está `calculado` não ganha pendência de estado
        assert_eq!(pendentes(incompleto.id), 0);
        // Ciente numa: 1; nas duas: 0
        let ciencia = |chave: &str| Ciencia { codigo: codigo::ORIGEM_DESATUALIZADA.into(), chave: Some(chave.into()), item: Some(0), n: None, ciente_em: String::new() };
        let mut p = pedido_de(&doc);
        p.ciencias.push(ciencia("d"));
        let a = salvar_impl(&c.conn, &c.occ, &c.ws, p, &m).unwrap();
        assert_eq!(pendentes(doc.id), 1);
        let mut p = pedido_de(&a.doc);
        p.ciencias.push(ciencia("v_f"));
        salvar_impl(&c.conn, &c.occ, &c.ws, p, &m).unwrap();
        assert_eq!(pendentes(doc.id), 0);
        // a origem some: aviso novo (ausente), sem ciência
        c.conn.execute("DELETE FROM reconstrucao_calculos WHERE id = ?1", [ORIGEM]).unwrap();
        assert_eq!(pendentes(doc.id), 1);
    }

    /// Custo de `listar` com 50 cálculos calculados, cada um com um croqui (SHA-256 do arquivo) e um cálculo de
    /// origem (com a árvore dele). Medida para o relato; o teto é folgado (build de teste).
    #[test]
    fn p2_custo_de_listar_com_50_calculos() {
        let c = caso();
        let (doc, cr) = com_origens(&c);
        // croqui de ~200 kB, como um desenho grande
        std::fs::write(c.ws.join(&cr.relative_path), "x".repeat(200_000)).unwrap();
        for i in 1..50 {
            let mut d = doc.clone();
            (d.id, d.titulo) = (Uuid::new_v4(), format!("Cálculo {i}"));
            gravar(&c, d);
        }
        let medir = |f: &dyn Fn() -> usize| {
            let mut t: Vec<f64> = (0..5)
                .map(|_| {
                    let t0 = std::time::Instant::now();
                    assert_eq!(f(), 51);
                    t0.elapsed().as_secs_f64() * 1e3
                })
                .collect();
            t.sort_by(f64::total_cmp);
            t[2]
        };
        let so_indice = medir(&|| listar_impl(&c.conn, &c.occ).unwrap().len());
        let com_estado = medir(&|| listar_com_estado_impl(&c.conn, &c.occ, &c.ws).unwrap().len());
        let l = listar_com_estado_impl(&c.conn, &c.occ, &c.ws).unwrap();
        assert_eq!(l.iter().filter(|r| r.pendentes == 1).count(), 50, "o croqui mudou nos 50");
        println!("listar 51 cálculos (50 com 2 origens): só o índice {so_indice:.1} ms; com o estado das origens {com_estado:.1} ms (medianas de 5)");
        assert!(com_estado < 5_000.0, "{com_estado} ms");
    }

    /// Revisão do P2: 500 cálculos em cadeia (o `v_f` de cada um vem do anterior), um par em ciclo, um documento
    /// estragado e um de esquema mais novo. A lista não falha, os ilegíveis ficam com o índice, a cadeia herda o
    /// estado do croqui e o custo vai para o relato.
    #[test]
    fn p2_lista_com_500_em_cadeia_ciclo_estragado_e_esquema_novo() {
        let c = caso();
        let (doc0, cr) = com_origens(&c);
        let de = |o: &CalculoDoc| -> CalculoDoc {
            let mut d = doc0.clone();
            d.id = Uuid::new_v4();
            let Procedencia::Calculo(p) = &mut d.entradas.iter_mut().find(|e| e.chave == "v_f").unwrap().procedencia else { panic!() };
            (p.calculo_id, p.revisao) = (o.id, o.revisao);
            d
        };
        let mut ant = doc0.clone();
        for _ in 1..500 {
            ant = gravar(&c, de(&ant));
        }
        // ciclo: x lê y e y lê x, nas revisões gravadas
        let (mut x, mut y) = (de(&doc0), de(&doc0));
        let (xid, yid) = (x.id, y.id);
        for (a, b) in [(&mut x, yid), (&mut y, xid)] {
            let Procedencia::Calculo(p) = &mut a.entradas.iter_mut().find(|e| e.chave == "v_f").unwrap().procedencia else { panic!() };
            p.calculo_id = b;
        }
        let (x, y) = (gravar(&c, x), gravar(&c, y));
        let estragado = gravar(&c, de(&doc0));
        c.conn.execute("UPDATE reconstrucao_calculos SET entradas_json = '[' WHERE id = ?1", [estragado.id.to_string()]).unwrap();
        let novo = gravar(&c, de(&doc0));
        c.conn.execute("UPDATE reconstrucao_calculos SET esquema = ?2, pendentes = 5 WHERE id = ?1", rusqlite::params![novo.id.to_string(), ESQUEMA + 1]).unwrap();

        let l = listar_com_estado_impl(&c.conn, &c.occ, &c.ws).unwrap();
        assert_eq!(l.len(), 505);
        let p = |id: Uuid| l.iter().find(|r| r.id == id).unwrap().pendentes;
        assert_eq!((p(ant.id), p(x.id), p(y.id), p(estragado.id), p(novo.id)), (0, 0, 0, 0, 5));
        std::fs::write(c.ws.join(&cr.relative_path), "outro desenho").unwrap();
        let t0 = std::time::Instant::now();
        let l = listar_com_estado_impl(&c.conn, &c.occ, &c.ws).unwrap();
        let ms = t0.elapsed().as_secs_f64() * 1e3;
        let p = |id: Uuid| l.iter().find(|r| r.id == id).unwrap().pendentes;
        // o próprio `d` e o `v_f` que herda o croqui de baixo; o primeiro lê ORIGEM (sem croqui): só o `d`
        assert_eq!((p(doc0.id), p(ant.id), p(x.id), p(y.id), p(estragado.id), p(novo.id)), (1, 2, 2, 2, 0, 5));
        println!("listar 505 cálculos (500 em cadeia, ciclo, estragado, esquema novo): {ms:.1} ms");
    }
}
