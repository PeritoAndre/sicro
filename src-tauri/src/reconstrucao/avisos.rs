//! Catálogo fixo dos códigos da Reconstrução: nível e texto (contrato, (h)). Toda mensagem que chega à tela ou ao
//! PDF sai daqui. Erro de comando = `SicroError::Validation("<código>[: detalhe]")`. Dono: abertura.

use crate::error::SicroError;
use crate::models::reconstrucao::{Aviso, Nivel};

pub mod codigo {
    // erros (impedem o cálculo ou o comando)
    pub const NAO_IMPLEMENTADO: &str = "nao_implementado";
    pub const NAO_SUPORTADO: &str = "nao_suportado";
    pub const ESQUEMA: &str = "esquema";
    pub const REVISAO: &str = "revisao";
    pub const CALCULO_AUSENTE: &str = "calculo_ausente";
    pub const MODELO_DESCONHECIDO: &str = "modelo_desconhecido";
    pub const FALTA_ENTRADA: &str = "falta_entrada";
    pub const ENTRADA_DESCONHECIDA: &str = "entrada_desconhecida";
    pub const ENTRADA_INVALIDA: &str = "entrada_invalida";
    pub const UNIDADE_INVALIDA: &str = "unidade_invalida";
    pub const PROCEDENCIA_INVALIDA: &str = "procedencia_invalida";
    pub const VALOR_ALTERADO: &str = "valor_alterado";
    pub const CENTRO_FORA_DO_DOMINIO: &str = "centro_fora_do_dominio";
    pub const CONFIG_INVALIDA: &str = "config_invalida";
    pub const ENCADEAMENTO: &str = "encadeamento";
    pub const AMOSTRAS_INSUFICIENTES: &str = "amostras_insuficientes";
    pub const MEMORIA: &str = "memoria";
    pub const ORIGEM_INVALIDA: &str = "origem_invalida";
    pub const SEM_RESULTADO: &str = "sem_resultado";
    pub const CIENCIA: &str = "ciencia";
    pub const PERITO_AUSENTE: &str = "perito_ausente";
    // periciais (pedem "Ciente" antes do relatório e da conclusão)
    pub const SEM_INCERTEZA: &str = "sem_incerteza";
    pub const FORA_DA_BIBLIOTECA: &str = "fora_da_biblioteca";
    pub const NAO_CONFERIDA: &str = "nao_conferida";
    pub const SIMULACOES_FORA_DO_DOMINIO: &str = "simulacoes_fora_do_dominio";
    // avisos
    pub const ORIGEM_DESATUALIZADA: &str = "origem_desatualizada";
    pub const ORIGEM_AUSENTE: &str = "origem_ausente";
    pub const MARCA_CURTA: &str = "marca_curta";
    pub const GUM_DIVERGE: &str = "gum_diverge";
    // ressalvas (acompanham o resultado)
    pub const ENTRADAS_INDEPENDENTES: &str = "entradas_independentes";
    pub const ENERGIA_ANTES_DA_MARCA: &str = "energia_antes_da_marca";
    pub const VIDEO_NORMAL_APROXIMADA: &str = "video_normal_aproximada";
}

/// Falhas de uma simulação (o `codigo` de `ContagemFalha`).
pub mod falha {
    pub const ENTRADA_FORA_DO_DOMINIO: &str = "entrada_fora_do_dominio";
    pub const ARRASTO_NAO_POSITIVO: &str = "arrasto_nao_positivo";
    pub const NAO_FINITO: &str = "nao_finito";
    pub const ORIGEM: &str = "origem";
}

/// (código, nível, texto). Texto curto, sem ponto final, sem explicar a tela.
pub const CATALOGO: &[(&str, Nivel, &str)] = &[
    (codigo::NAO_IMPLEMENTADO, Nivel::Erro, "Ainda não disponível"),
    (codigo::NAO_SUPORTADO, Nivel::Erro, "Recurso não suportado nesta versão"),
    (codigo::ESQUEMA, Nivel::Erro, "Cálculo gravado por versão mais nova do SICRO"),
    (codigo::REVISAO, Nivel::Erro, "Cálculo alterado em outra janela"),
    (codigo::CALCULO_AUSENTE, Nivel::Erro, "Cálculo não encontrado"),
    (codigo::MODELO_DESCONHECIDO, Nivel::Erro, "Modelo desconhecido"),
    (codigo::FALTA_ENTRADA, Nivel::Erro, "Falta entrada"),
    (codigo::ENTRADA_DESCONHECIDA, Nivel::Erro, "Entrada que o modelo não tem"),
    (codigo::ENTRADA_INVALIDA, Nivel::Erro, "Entrada inválida"),
    (codigo::UNIDADE_INVALIDA, Nivel::Erro, "Unidade não aceita"),
    (codigo::PROCEDENCIA_INVALIDA, Nivel::Erro, "Procedência não aceita"),
    (codigo::VALOR_ALTERADO, Nivel::Erro, "Valor difere do que foi lido"),
    (codigo::CENTRO_FORA_DO_DOMINIO, Nivel::Erro, "Valor fora do domínio do modelo"),
    (codigo::CONFIG_INVALIDA, Nivel::Erro, "Configuração inválida"),
    (codigo::ENCADEAMENTO, Nivel::Erro, "Encadeamento de cálculos além do limite"),
    (codigo::AMOSTRAS_INSUFICIENTES, Nivel::Erro, "Simulações válidas insuficientes"),
    (codigo::MEMORIA, Nivel::Erro, "Simulação acima do teto de memória"),
    (codigo::ORIGEM_INVALIDA, Nivel::Erro, "Medida de origem inválida"),
    (codigo::SEM_RESULTADO, Nivel::Erro, "Cálculo sem resultado"),
    (codigo::CIENCIA, Nivel::Erro, "Há aviso pericial sem ciência"),
    (codigo::PERITO_AUSENTE, Nivel::Erro, "Caso sem perito"),
    (codigo::SEM_INCERTEZA, Nivel::Pericial, "Entrada sem incerteza"),
    (codigo::FORA_DA_BIBLIOTECA, Nivel::Pericial, "Atrito fora das faixas da biblioteca"),
    (codigo::NAO_CONFERIDA, Nivel::Pericial, "Coeficiente não conferido na fonte"),
    (codigo::SIMULACOES_FORA_DO_DOMINIO, Nivel::Pericial, "Simulações fora do domínio do modelo"),
    (codigo::ORIGEM_DESATUALIZADA, Nivel::Aviso, "Origem alterada depois da leitura"),
    (codigo::ORIGEM_AUSENTE, Nivel::Aviso, "Origem não encontrada"),
    (codigo::MARCA_CURTA, Nivel::Aviso, "Marca curta"),
    (codigo::GUM_DIVERGE, Nivel::Aviso, "Monte Carlo e propagação analítica divergem"),
    (codigo::ENTRADAS_INDEPENDENTES, Nivel::Ressalva, "Entradas tratadas como independentes"),
    (codigo::ENERGIA_ANTES_DA_MARCA, Nivel::Ressalva, "Energia dissipada antes da marca visível não contabilizada"),
    (codigo::VIDEO_NORMAL_APROXIMADA, Nivel::Ressalva, "Medida do vídeo aproximada por distribuição normal"),
];

/// Texto de cada falha de simulação (PDF e detalhe do aviso `simulacoes_fora_do_dominio`).
pub const FALHAS: &[(&str, &str)] = &[
    (falha::ENTRADA_FORA_DO_DOMINIO, "entrada sorteada fora do domínio"),
    (falha::ARRASTO_NAO_POSITIVO, "fator de arrasto não positivo"),
    (falha::NAO_FINITO, "resultado não finito"),
    (falha::ORIGEM, "falha no cálculo de origem"),
];

fn achar(codigo: &str) -> Option<&'static (&'static str, Nivel, &'static str)> {
    CATALOGO.iter().find(|(c, _, _)| *c == codigo)
}

/// Nível do código; código fora do catálogo é erro.
pub fn nivel(codigo: &str) -> Nivel {
    achar(codigo).map_or(Nivel::Erro, |(_, n, _)| *n)
}

/// Texto do código; fora do catálogo devolve o próprio código.
pub fn mensagem(codigo: &str) -> &str {
    achar(codigo).map_or(codigo, |(_, _, m)| *m)
}

pub fn texto_da_falha(codigo: &str) -> &str {
    FALHAS.iter().find(|(c, _)| *c == codigo).map_or(codigo, |(_, m)| *m)
}

/// Aviso do catálogo, sem entrada citada.
pub fn aviso(codigo: &str) -> Aviso {
    Aviso { nivel: nivel(codigo), codigo: codigo.to_string(), mensagem: mensagem(codigo).to_string(), chave: None, item: None, n: None }
}

/// Aviso do catálogo sobre uma entrada.
pub fn aviso_da_entrada(codigo: &str, chave: &str, item: u32) -> Aviso {
    Aviso { chave: Some(chave.to_string()), item: Some(item), ..aviso(codigo) }
}

/// Erro de comando: `Validation("<código>")` ou `Validation("<código>: <detalhe>")`.
pub fn erro(codigo: &str, detalhe: &str) -> SicroError {
    if detalhe.is_empty() {
        SicroError::Validation(codigo.to_string())
    } else {
        SicroError::Validation(format!("{codigo}: {detalhe}"))
    }
}

/// Corpo de comando ou função ainda não entregue.
pub fn nao_implementado(o_que: &str) -> SicroError {
    erro(codigo::NAO_IMPLEMENTADO, o_que)
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn catalogo_sem_repeticao_e_sem_frase() {
        for (i, (c, _, m)) in CATALOGO.iter().enumerate() {
            assert!(CATALOGO[..i].iter().all(|(x, _, _)| x != c), "código repetido: {c}");
            assert!(c.chars().all(|ch| ch.is_ascii_lowercase() || ch == '_'), "{c}");
            assert!(!m.is_empty() && !m.ends_with('.') && m.chars().count() <= 60, "{c}: {m}");
        }
        for (i, (c, m)) in FALHAS.iter().enumerate() {
            assert!(FALHAS[..i].iter().all(|(x, _)| x != c), "falha repetida: {c}");
            assert!(!m.is_empty() && !m.ends_with('.'));
        }
        assert_eq!(nivel(codigo::SEM_INCERTEZA), Nivel::Pericial);
        assert_eq!(nivel(codigo::ENERGIA_ANTES_DA_MARCA), Nivel::Ressalva);
        assert_eq!(nivel("codigo_que_nao_existe"), Nivel::Erro);
        assert_eq!(mensagem("codigo_que_nao_existe"), "codigo_que_nao_existe");
        assert_eq!(texto_da_falha(falha::ARRASTO_NAO_POSITIVO), "fator de arrasto não positivo");
    }

    #[test]
    fn avisos_e_erros() {
        let a = aviso_da_entrada(codigo::SEM_INCERTEZA, "d", 0);
        assert_eq!((a.nivel, a.mensagem.as_str(), a.chave.as_deref(), a.item), (Nivel::Pericial, "Entrada sem incerteza", Some("d"), Some(0)));
        assert_eq!(erro(codigo::REVISAO, "").to_string(), "validation error: revisao");
        assert_eq!(nao_implementado("reconstrucao_listar").to_string(), "validation error: nao_implementado: reconstrucao_listar");
        assert_eq!(nao_implementado("x").kind(), "validation");
    }
}
