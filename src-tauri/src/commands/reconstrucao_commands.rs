//! Comandos da Reconstrução (`reconstrucao_*`). O `occurrence_id` vem sempre do manifesto. A lógica fica nos
//! `*_impl` (testáveis, sem Tauri); o resultado numérico vem de `reconstrucao::calculo`. Erro de comando =
//! `Validation("<código>[: detalhe]")`, códigos de `reconstrucao::avisos`. Contrato, (g). Dono: P1.
//! Na abertura todo comando existe e responde `nao_implementado`.

use crate::error::Result;
use crate::models::reconstrucao::{
    Biblioteca, CalculoAberto, Comparacao, DescricaoModelo, EntradaLida, MedidasDisponiveis, PedidoCriar, PedidoLeitura, PedidoSalvar, RelatorioGerado,
    ResumoCalculo,
};
use crate::reconstrucao::avisos::nao_implementado;

/// Modelos disponíveis (o registro estático), na ordem da tela.
#[tauri::command]
pub async fn reconstrucao_modelos() -> Result<Vec<DescricaoModelo>> {
    Err(nao_implementado("reconstrucao_modelos"))
}

/// A biblioteca de coeficientes embutida.
#[tauri::command]
pub async fn reconstrucao_biblioteca() -> Result<Biblioteca> {
    Err(nao_implementado("reconstrucao_biblioteca"))
}

/// Cálculos do caso, do mais recente para o mais antigo.
#[tauri::command]
pub async fn reconstrucao_listar(workspace_path: String) -> Result<Vec<ResumoCalculo>> {
    let _ = workspace_path;
    Err(nao_implementado("reconstrucao_listar"))
}

/// Cálculo novo na versão atual do modelo: semente sorteada, entradas no padrão do modelo, `incompleto`.
#[tauri::command]
pub async fn reconstrucao_criar(workspace_path: String, pedido: PedidoCriar) -> Result<CalculoAberto> {
    let _ = (workspace_path, pedido);
    Err(nao_implementado("reconstrucao_criar"))
}

/// O documento, o estado da origem de cada entrada lida de croqui, vídeo ou outro cálculo e os avisos de estado.
#[tauri::command]
pub async fn reconstrucao_abrir(workspace_path: String, id: String) -> Result<CalculoAberto> {
    let _ = (workspace_path, id);
    Err(nao_implementado("reconstrucao_abrir"))
}

/// Valida e grava; recalcula só se entradas, cenários ou configuração mudaram (título e ciência não tocam o
/// resultado). Devolve o documento novo com as origens.
#[tauri::command]
pub async fn reconstrucao_salvar(workspace_path: String, pedido: PedidoSalvar) -> Result<CalculoAberto> {
    let _ = (workspace_path, pedido);
    Err(nao_implementado("reconstrucao_salvar"))
}

#[tauri::command]
pub async fn reconstrucao_excluir(workspace_path: String, id: String) -> Result<()> {
    let _ = (workspace_path, id);
    Err(nao_implementado("reconstrucao_excluir"))
}

/// Cópia do cálculo com id e semente novos.
#[tauri::command]
pub async fn reconstrucao_duplicar(workspace_path: String, id: String) -> Result<CalculoAberto> {
    let _ = (workspace_path, id);
    Err(nao_implementado("reconstrucao_duplicar"))
}

/// Recalcula do zero (mesmo modelo, versão, entradas, semente e N) e compara os números com os gravados. Não grava.
#[tauri::command]
pub async fn reconstrucao_refazer(workspace_path: String, id: String) -> Result<Comparacao> {
    let _ = (workspace_path, id);
    Err(nao_implementado("reconstrucao_refazer"))
}

/// Medidas do caso oferecidas como entrada do cálculo `id`: as do vídeo e as saídas dos outros cálculos.
#[tauri::command]
pub async fn reconstrucao_medidas(workspace_path: String, id: String) -> Result<MedidasDisponiveis> {
    let _ = (workspace_path, id);
    Err(nao_implementado("reconstrucao_medidas"))
}

/// Lê uma medida da origem e devolve a distribuição com a procedência e a cópia do que foi lido.
#[tauri::command]
pub async fn reconstrucao_ler_origem(workspace_path: String, pedido: PedidoLeitura) -> Result<EntradaLida> {
    let _ = (workspace_path, pedido);
    Err(nao_implementado("reconstrucao_ler_origem"))
}

/// Gera o relatório de cálculo em PDF em `Exportações/Reconstrução/`. Erro `ciencia` com aviso pericial pendente
/// (do resultado ou de estado: origem alterada ou ausente).
#[tauri::command]
pub async fn reconstrucao_relatorio(workspace_path: String, id: String) -> Result<RelatorioGerado> {
    let _ = (workspace_path, id);
    Err(nao_implementado("reconstrucao_relatorio"))
}

#[cfg(test)]
mod testes {
    use super::*;

    /// A lista do `invoke_handler` (o teste `comandos_da_reconstrucao_registrados` de `lib.rs` lê daqui).
    #[test]
    fn comandos_registraveis() {
        let _h: Box<dyn Fn(tauri::ipc::Invoke<tauri::Wry>) -> bool + Send + Sync> = Box::new(tauri::generate_handler![
            reconstrucao_modelos,
            reconstrucao_biblioteca,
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

    /// Na abertura nenhum comando derruba o app: todos devolvem o erro `nao_implementado` do tipo do repositório.
    #[test]
    fn comandos_da_abertura_respondem_nao_implementado() {
        let espera = |e: crate::error::SicroError, nome: &str| {
            assert_eq!(e.kind(), "validation");
            assert_eq!(e.to_string(), format!("validation error: nao_implementado: {nome}"));
        };
        let ws = || "/caso/que/nao/existe".to_string();
        let id = || "00000000-0000-4000-8000-000000000001".to_string();
        tauri::async_runtime::block_on(async {
            espera(reconstrucao_modelos().await.unwrap_err(), "reconstrucao_modelos");
            espera(reconstrucao_biblioteca().await.unwrap_err(), "reconstrucao_biblioteca");
            espera(reconstrucao_listar(ws()).await.unwrap_err(), "reconstrucao_listar");
            espera(reconstrucao_abrir(ws(), id()).await.unwrap_err(), "reconstrucao_abrir");
            espera(reconstrucao_excluir(ws(), id()).await.unwrap_err(), "reconstrucao_excluir");
            espera(reconstrucao_duplicar(ws(), id()).await.unwrap_err(), "reconstrucao_duplicar");
            espera(reconstrucao_refazer(ws(), id()).await.unwrap_err(), "reconstrucao_refazer");
            espera(reconstrucao_medidas(ws(), id()).await.unwrap_err(), "reconstrucao_medidas");
            espera(reconstrucao_relatorio(ws(), id()).await.unwrap_err(), "reconstrucao_relatorio");
        });
    }
}
