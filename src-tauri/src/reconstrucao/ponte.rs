//! Ponte com a evidência: transforma o que o SICRO já mediu (croqui, vídeo, outro cálculo) ou a biblioteca numa
//! medida com procedência e cópia do que foi lido. Sem SQLite: quem chama (`reconstrucao_commands`) busca as
//! linhas. As regras numéricas estão em `medida`. Contrato, (c) e (g). Dono: P1.

use chrono::{DateTime, Utc};

use crate::error::Result;
use crate::models::reconstrucao::{Biblioteca, CalculoDoc, EntradaLida, LeituraCroqui, MedidaVideo, SaidaDeCalculo};
use crate::models::{VideoDistanceMeasurement, VideoSpeedCalculation};

use super::avisos;

/// Medida do croqui: fixa, na distância de `medida::distancia_da_leitura` (o traçado, ou o traçado menos o
/// entre-eixos), em metros; a cópia leva `marcas`, `medida` e `tracado_m`. `croqui_titulo` vem do banco e
/// `carimbo` é "sha256:" + SHA-256 do arquivo do croqui (quem chama lê o arquivo).
pub fn de_croqui(_leitura: &LeituraCroqui, _croqui_titulo: &str, _carimbo: &str, _agora: DateTime<Utc>) -> Result<EntradaLida> {
    Err(avisos::nao_implementado("ponte::de_croqui"))
}

/// Velocidade medida no vídeo, em km/h: o valor em destaque e o intervalo de 95 % (percentis do Monte Carlo; sem
/// eles, o do ajuste); a distribuição é a de `medida::distribuicao_do_video`; `ressalvas` = as `limitations`.
pub fn de_video_velocidade(_c: &VideoSpeedCalculation, _agora: DateTime<Utc>) -> EntradaLida {
    todo!("fecho F0: P1 (ponte::de_video_velocidade)")
}

/// Distância medida no vídeo, em metros.
pub fn de_video_distancia(_m: &VideoDistanceMeasurement, _agora: DateTime<Utc>) -> EntradaLida {
    todo!("fecho F0: P1 (ponte::de_video_distancia)")
}

/// Entrada da biblioteca, com a cópia da entrada e a versão.
pub fn de_biblioteca(_b: &Biblioteca, _id: &str) -> Result<EntradaLida> {
    Err(avisos::nao_implementado("ponte::de_biblioteca"))
}

/// Saída de outro cálculo: `Distribuicao::Encadeada` e a cópia do cálculo de origem (modelo, versão, semente,
/// entradas, revisão, e o resumo das entradas, os avisos e as ciências dele). Erros: `sem_resultado`,
/// `entrada_desconhecida` (saída), `encadeamento` (profundidade), `ciencia` (origem com aviso pericial pendente).
pub fn de_calculo(_origem: &CalculoDoc, _saida: &str, _item: u32, _agora: DateTime<Utc>) -> Result<EntradaLida> {
    Err(avisos::nao_implementado("ponte::de_calculo"))
}

/// Linha da lista de medidas do vídeo.
pub fn resumo_da_velocidade(_c: &VideoSpeedCalculation) -> MedidaVideo {
    todo!("fecho F0: P1 (ponte::resumo_da_velocidade)")
}

pub fn resumo_da_distancia(_m: &VideoDistanceMeasurement) -> MedidaVideo {
    todo!("fecho F0: P1 (ponte::resumo_da_distancia)")
}

/// Saídas de um cálculo com resultado, oferecidas como entrada de outro.
pub fn saidas_de(_doc: &CalculoDoc) -> Vec<SaidaDeCalculo> {
    todo!("fecho F0: P1 (ponte::saidas_de)")
}
