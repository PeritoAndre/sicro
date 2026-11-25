//! Relatório de cálculo em PDF: monta os dados do modelo Typst `relatorio_pdf/reconstrucao.typ` a partir do
//! documento. Nenhum número é refeito aqui: os textos vêm do `ResultadoCalculo`. O texto do perito entra como
//! dado, nunca como código Typst. Contrato, (i). Dono: R1.

use chrono::{DateTime, Utc};
use serde::Serialize;

use crate::error::Result;
use crate::models::reconstrucao::{AutorCalculo, CalculoAberto, DescricaoModelo};
use crate::relatorio_pdf::Saida;

use super::avisos;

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

/// `dados.json` do relatório (forma em (i) do contrato). `aberto` traz o documento e o estado das origens na
/// emissão (`origens` e `avisos` de estado). Erro `sem_resultado` se o cálculo não tem resultado.
pub fn dados(_aberto: &CalculoAberto, _modelo: &DescricaoModelo, _ident: &Identificacao, _momento: DateTime<Utc>) -> Result<serde_json::Value> {
    Err(avisos::nao_implementado("relatorio::dados"))
}

/// O PDF em memória (`relatorio_pdf::gerar` com `Modelo::Reconstrucao`). Bloqueia: chamar de `spawn_blocking`.
pub fn gerar(_aberto: &CalculoAberto, _modelo: &DescricaoModelo, _ident: &Identificacao, _momento: DateTime<Utc>) -> Result<Saida> {
    Err(avisos::nao_implementado("relatorio::gerar"))
}
