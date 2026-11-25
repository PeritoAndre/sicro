//! Tabela `reconstrucao_calculos` (migration 028). As colunas `*_json` são (de)serializadas para os tipos de
//! `models::reconstrucao`; a lista sai só das colunas estruturadas. Contrato, (g). Dono: P1.

use rusqlite::Connection;
use uuid::Uuid;

use crate::error::Result;
use crate::models::reconstrucao::{CalculoDoc, ResumoCalculo};
use crate::reconstrucao::avisos;

/// O que a linha guarda além do documento: o que a lista mostra.
#[derive(Debug, Clone, PartialEq)]
pub struct Indice {
    pub pergunta: String,
    pub destaque: Option<String>,
    pub pendentes: u32,
}

/// Grava um cálculo novo.
pub fn inserir(_conn: &Connection, _doc: &CalculoDoc, _indice: &Indice) -> Result<()> {
    Err(avisos::nao_implementado("reconstrucao_repo::inserir"))
}

/// Regrava o cálculo se a revisão gravada for `revisao_lida`; `false` = outra gravação chegou antes.
pub fn atualizar(_conn: &Connection, _doc: &CalculoDoc, _indice: &Indice, _revisao_lida: u32) -> Result<bool> {
    Err(avisos::nao_implementado("reconstrucao_repo::atualizar"))
}

/// O documento inteiro. Erro `esquema` se a linha pede leitor mais novo.
pub fn achar(_conn: &Connection, _occurrence_id: &Uuid, _id: &Uuid) -> Result<Option<CalculoDoc>> {
    Err(avisos::nao_implementado("reconstrucao_repo::achar"))
}

/// Linhas do caso, da mais recente para a mais antiga, sem abrir o JSON.
pub fn listar(_conn: &Connection, _occurrence_id: &Uuid) -> Result<Vec<ResumoCalculo>> {
    Err(avisos::nao_implementado("reconstrucao_repo::listar"))
}

/// Apaga; `false` se não havia.
pub fn excluir(_conn: &Connection, _occurrence_id: &Uuid, _id: &Uuid) -> Result<bool> {
    Err(avisos::nao_implementado("reconstrucao_repo::excluir"))
}
