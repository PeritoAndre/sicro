//! Do documento ao resultado: valida as entradas contra o modelo, monta o problema do motor, e transforma o
//! resultado bruto (SI) no `ResultadoCalculo` (unidades de exibição, textos pt-BR, avisos, conclusão).
//! `calcular` = `validar` → `preparar` → `motor::resolver` → `montar`. Contrato, (c). Dono: C1.

use crate::error::Result;
use crate::models::reconstrucao::{
    Aviso, Biblioteca, Cenario, Ciencia, ConfigCalculo, DescricaoModelo, EntradaVinculada, EstadoCalculo, OrigemIncerteza, ResultadoCalculo, Versoes,
};

use super::avisos;
use super::motor::{Bruto, Problema};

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

/// Erros do pedido, sem rodar nada: modelo, entradas que faltam ou sobram, unidade, procedência, valor que
/// difere do lido, distribuição, configuração, cenários e correlações (não suportados na F0).
pub fn validar(_pedido: &PedidoCalculo, _ctx: &Contexto) -> Vec<Aviso> {
    todo!("fecho F0: C1 (calculo::validar)")
}

/// Problema do motor a partir de um pedido sem erros (o "outro cálculo" vira `Fonte::Encadeada`, recursivo).
pub fn preparar(_pedido: &PedidoCalculo) -> Result<Problema> {
    Err(avisos::nao_implementado("calculo::preparar"))
}

/// Resultado para a tela e o PDF a partir do resultado bruto.
pub fn montar(_pedido: &PedidoCalculo, _problema: &Problema, _bruto: &Bruto, _ctx: &Contexto) -> Result<ResultadoCalculo> {
    Err(avisos::nao_implementado("calculo::montar"))
}

/// O cálculo inteiro. `Err` só para falha que não é do pedido.
pub fn calcular(_pedido: &PedidoCalculo, _ctx: &Contexto) -> Result<Calculado> {
    Err(avisos::nao_implementado("calculo::calcular"))
}

/// De onde vem a incerteza de uma entrada (contrato, (c) regra das procedências).
pub fn incerteza_da_entrada(_e: &EntradaVinculada) -> OrigemIncerteza {
    todo!("fecho F0: C1 (calculo::incerteza_da_entrada)")
}

/// Resumo da linha da lista ("113 km/h · 104–122"); `None` sem saída principal.
pub fn destaque(_r: &ResultadoCalculo, _modelo: &DescricaoModelo) -> Option<String> {
    todo!("fecho F0: C1 (calculo::destaque)")
}

/// Avisos periciais do resultado sem ciência (por código).
pub fn pendentes(_r: &ResultadoCalculo, _ciencias: &[Ciencia]) -> u32 {
    todo!("fecho F0: C1 (calculo::pendentes)")
}
