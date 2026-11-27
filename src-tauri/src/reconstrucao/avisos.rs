//! Catálogo fixo dos códigos da Reconstrução: nível, texto de tela e texto do PDF (contrato, (h)). Toda mensagem
//! que chega à tela ou ao PDF sai daqui. Erro de comando = `SicroError::Validation("<código>[: detalhe]")`.
//! Dono: abertura.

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
    pub const SEMENTE_REPETIDA: &str = "semente_repetida";
    pub const AMOSTRAS_INSUFICIENTES: &str = "amostras_insuficientes";
    pub const MEMORIA: &str = "memoria";
    pub const ORIGEM_INVALIDA: &str = "origem_invalida";
    pub const SEM_RESULTADO: &str = "sem_resultado";
    pub const CIENCIA: &str = "ciencia";
    /// Refazer de resultado gravado por outra versão do motor (`nao_comparavel{motor}`).
    pub const MOTOR: &str = "motor";
    pub const PERITO_AUSENTE: &str = "perito_ausente";
    // periciais (pedem "Ciente" antes do relatório e da conclusão)
    pub const SEM_INCERTEZA: &str = "sem_incerteza";
    pub const SEM_FONTE: &str = "sem_fonte";
    pub const NAO_CONFERIDA: &str = "nao_conferida";
    pub const MARCA_SEM_DESCONTO: &str = "marca_sem_desconto";
    pub const GRANDEZA_REPETIDA: &str = "grandeza_repetida";
    pub const VIDEO_ASSIMETRICA: &str = "video_assimetrica";
    pub const SIMULACOES_FORA_DO_DOMINIO: &str = "simulacoes_fora_do_dominio";
    // periciais de estado (não entram no resultado gravado: `CalculoAberto.avisos`)
    pub const ORIGEM_DESATUALIZADA: &str = "origem_desatualizada";
    pub const ORIGEM_AUSENTE: &str = "origem_ausente";
    // avisos
    pub const FORA_DA_BIBLIOTECA: &str = "fora_da_biblioteca"; // de estado, só na tela
    pub const MARCA_CURTA: &str = "marca_curta";
    pub const GUM_DIVERGE: &str = "gum_diverge";
    pub const POUCAS_ITERACOES: &str = "poucas_iteracoes";
    /// F1: trecho de fator de arrasto abaixo de `trechos::ARRASTO_CURTO_M`.
    pub const ARRASTO_CURTO: &str = "arrasto_curto";
    // ressalvas (acompanham o resultado)
    pub const ENTRADAS_INDEPENDENTES: &str = "entradas_independentes";
    pub const ENERGIA_ANTES_DA_MARCA: &str = "energia_antes_da_marca";
    pub const REPOUSO_NO_FIM_DA_MARCA: &str = "repouso_no_fim_da_marca";
    pub const ETA_SEM_REFERENCIA: &str = "eta_sem_referencia";
    pub const ENTRE_EIXOS_PADRAO: &str = "entre_eixos_padrao";
    pub const VIDEO_NORMAL_APROXIMADA: &str = "video_normal_aproximada";
    pub const VIDEO_COM_RESSALVAS: &str = "video_com_ressalvas";
    /// F1: `v_f` no padrão no modelo de vários trechos.
    pub const REPOUSO_NO_FIM_DOS_TRECHOS: &str = "repouso_no_fim_dos_trechos";
    /// F1: o mesmo coeficiente em mais de um item do grupo, sorteado uma vez só (`Forma::comum`).
    pub const COEFICIENTE_COMUM: &str = "coeficiente_comum";
    /// F2: evitabilidade, sempre: a hipótese da percepção no mesmo ponto (contrato-f2, (c)).
    pub const PERCEPCAO_NO_MESMO_PONTO: &str = "percepcao_no_mesmo_ponto";
    /// F2: evitabilidade, sempre: a conta só examina a parada antes do ponto de impacto.
    pub const SO_PARADA_ANTES_DO_IMPACTO: &str = "so_parada_antes_do_impacto";
}

/// Falhas de uma iteração (o `codigo` de `ContagemFalha`).
pub mod falha {
    pub const ENTRADA_FORA_DO_DOMINIO: &str = "entrada_fora_do_dominio";
    pub const ARRASTO_NAO_POSITIVO: &str = "arrasto_nao_positivo";
    pub const NAO_FINITO: &str = "nao_finito";
    pub const ORIGEM: &str = "origem";
}

/// (código, nível, texto de tela, texto do PDF). Tela: curto, sem ponto final, sem explicar a tela. PDF: frase
/// inteira, com o sentido do efeito e a fonte quando há; vazio nos erros e no que só aparece na tela.
pub const CATALOGO: &[(&str, Nivel, &str, &str)] = &[
    (codigo::NAO_IMPLEMENTADO, Nivel::Erro, "Ainda não disponível", ""),
    (codigo::NAO_SUPORTADO, Nivel::Erro, "Recurso não suportado nesta versão", ""),
    (codigo::ESQUEMA, Nivel::Erro, "Cálculo gravado por versão mais nova do SICRO", ""),
    (codigo::REVISAO, Nivel::Erro, "Cálculo alterado em outra janela", ""),
    (codigo::CALCULO_AUSENTE, Nivel::Erro, "Cálculo não encontrado", ""),
    (codigo::MODELO_DESCONHECIDO, Nivel::Erro, "Modelo desconhecido", ""),
    (codigo::FALTA_ENTRADA, Nivel::Erro, "Falta entrada", ""),
    (codigo::ENTRADA_DESCONHECIDA, Nivel::Erro, "Entrada que o modelo não tem", ""),
    (codigo::ENTRADA_INVALIDA, Nivel::Erro, "Entrada inválida", ""),
    (codigo::UNIDADE_INVALIDA, Nivel::Erro, "Unidade não aceita", ""),
    (codigo::PROCEDENCIA_INVALIDA, Nivel::Erro, "Procedência não aceita", ""),
    (codigo::VALOR_ALTERADO, Nivel::Erro, "Valor difere do que foi lido", ""),
    (codigo::CENTRO_FORA_DO_DOMINIO, Nivel::Erro, "Valor fora do domínio do modelo", ""),
    (codigo::CONFIG_INVALIDA, Nivel::Erro, "Configuração inválida", ""),
    (codigo::ENCADEAMENTO, Nivel::Erro, "Encadeamento de cálculos além do limite", ""),
    (codigo::SEMENTE_REPETIDA, Nivel::Erro, "Cálculo de origem com a mesma semente", ""),
    (codigo::AMOSTRAS_INSUFICIENTES, Nivel::Erro, "Iterações válidas insuficientes", ""),
    (codigo::MEMORIA, Nivel::Erro, "Simulação acima do teto de memória", ""),
    (codigo::ORIGEM_INVALIDA, Nivel::Erro, "Medida de origem inválida", ""),
    (codigo::SEM_RESULTADO, Nivel::Erro, "Cálculo sem resultado", ""),
    (codigo::CIENCIA, Nivel::Erro, "Há aviso pericial sem ciência", ""),
    (codigo::PERITO_AUSENTE, Nivel::Erro, "Caso sem perito", ""),
    (codigo::MOTOR, Nivel::Erro, "Motor de outra versão", ""),
    (codigo::SEM_INCERTEZA, Nivel::Pericial, "Entrada sem incerteza", "Entrada sem incerteza informada: o valor entrou na conta como exato."),
    (codigo::SEM_FONTE, Nivel::Pericial, "Entrada informada sem fonte", "Valor informado pelo perito sem indicação da fonte."),
    (codigo::NAO_CONFERIDA, Nivel::Pericial, "Coeficiente não conferido na fonte", "Coeficiente da biblioteca ainda não conferido na fonte citada."),
    (
        codigo::MARCA_SEM_DESCONTO,
        Nivel::Pericial,
        "Marca de 4 rodas sem desconto do entre-eixos",
        "Marca de quatro rodas medida pelo comprimento do traçado, sem o desconto do entre-eixos. Se as marcas traseiras e dianteiras se sobrepõem, a distância percorrida em frenagem é menor que o traçado e a velocidade calculada fica superestimada.",
    ),
    (
        codigo::GRANDEZA_REPETIDA,
        Nivel::Pericial,
        "Mesma grandeza com incerteza no cálculo de origem",
        "A mesma grandeza entra com incerteza neste cálculo e no cálculo de origem, e foi sorteada em separado nos dois. Se for a mesma grandeza física (o mesmo pavimento, por exemplo), o intervalo calculado fica mais estreito que o correto.",
    ),
    (
        codigo::VIDEO_ASSIMETRICA,
        Nivel::Pericial,
        "Intervalo do vídeo assimétrico em torno do valor",
        "O intervalo de 95 % gravado com a medida do vídeo não é simétrico em torno do valor. A conta usa uma distribuição normal de mesma largura centrada no valor, cujos limites diferem dos gravados.",
    ),
    (
        codigo::SIMULACOES_FORA_DO_DOMINIO,
        Nivel::Pericial,
        "Iterações fora do domínio do modelo",
        "Parte das iterações do Monte Carlo caiu fora do domínio do modelo e não entrou no resultado; as contagens e os motivos estão na seção Incerteza.",
    ),
    (
        codigo::ORIGEM_DESATUALIZADA,
        Nivel::Pericial,
        "Origem alterada depois da leitura",
        "A origem da medida foi alterada depois da leitura; o cálculo usa o valor lido.",
    ),
    (
        codigo::ORIGEM_AUSENTE,
        Nivel::Pericial,
        "Origem não encontrada",
        "A origem da medida não foi encontrada no caso na emissão do relatório; o cálculo usa o valor lido.",
    ),
    (codigo::FORA_DA_BIBLIOTECA, Nivel::Aviso, "Valor fora das faixas da biblioteca", ""),
    (codigo::MARCA_CURTA, Nivel::Aviso, "Marca curta", "Distância de frenagem inferior a 5 m (limiar do programa, sem referência na literatura)."),
    (
        codigo::GUM_DIVERGE,
        Nivel::Aviso,
        "Monte Carlo e propagação analítica divergem",
        "O resultado do Monte Carlo e o da propagação analítica de primeira ordem (GUM) diferem em mais de um décimo da incerteza-padrão: o modelo não se comporta como linear na faixa das entradas. Vale o intervalo do Monte Carlo.",
    ),
    (
        codigo::POUCAS_ITERACOES,
        Nivel::Aviso,
        "Iterações abaixo do recomendado",
        "Número de iterações válidas inferior a 200.000, o mínimo recomendado para um intervalo de abrangência de 95 % (JCGM 101:2008, 7.2.2).",
    ),
    (
        codigo::ARRASTO_CURTO,
        Nivel::Aviso,
        "Trecho de arrasto curto",
        "Trecho de arrasto inferior a 5 m (limiar do programa). Em arrasto curto, o erro na posição do primeiro contato com o solo e na da parada pesa mais no fator de arrasto (Peck, Focha e Gloekler, 2014).",
    ),
    (
        codigo::ENTRADAS_INDEPENDENTES,
        Nivel::Ressalva,
        "Entradas tratadas como independentes",
        "As grandezas de entrada foram tratadas como independentes entre si.",
    ),
    (
        codigo::ENERGIA_ANTES_DA_MARCA,
        Nivel::Ressalva,
        "Energia dissipada antes da marca visível não contabilizada",
        "A conta considera só a marca visível. Parte da energia de frenagem é dissipada antes dela (Hight, 2004: de 15 a 20 %); a velocidade no início da frenagem tende a ser maior que a calculada.",
    ),
    (
        codigo::REPOUSO_NO_FIM_DA_MARCA,
        Nivel::Ressalva,
        "Velocidade nula admitida no fim da marca",
        "A conta admite o veículo parado no fim da marca. Se a marca termina numa colisão ou o veículo seguiu em movimento, a velocidade calculada é um valor mínimo.",
    ),
    (
        codigo::ETA_SEM_REFERENCIA,
        Nivel::Ressalva,
        "Eficiência de frenagem sem referência no modelo",
        "O fator de eficiência de frenagem (η) não consta da referência do modelo (Gurgel et al., 2015); vale a fonte informada pelo perito para essa entrada.",
    ),
    (
        codigo::ENTRE_EIXOS_PADRAO,
        Nivel::Ressalva,
        "Entre-eixos no valor padrão",
        "O desconto do entre-eixos usou o valor padrão do programa (2,60 m), não o entre-eixos do veículo.",
    ),
    (
        codigo::VIDEO_NORMAL_APROXIMADA,
        Nivel::Ressalva,
        "Medida do vídeo aproximada por distribuição normal",
        "A medida do vídeo entrou como distribuição normal centrada no valor medido, com a largura do intervalo de 95 % gravado (desvio-padrão = largura/3,92). É uma aproximação da distribuição da medida.",
    ),
    (
        codigo::VIDEO_COM_RESSALVAS,
        Nivel::Ressalva,
        "Medida do vídeo com ressalvas próprias",
        "A medida do vídeo foi gravada com ressalvas técnicas próprias, transcritas com a entrada.",
    ),
    (
        codigo::REPOUSO_NO_FIM_DOS_TRECHOS,
        Nivel::Ressalva,
        "Velocidade nula admitida no fim do último trecho",
        "A conta admite o veículo parado no fim do último trecho. Se o último trecho termina numa colisão ou o veículo seguiu em movimento, a velocidade calculada é um valor mínimo.",
    ),
    (
        codigo::COEFICIENTE_COMUM,
        Nivel::Ressalva,
        "Mesmo coeficiente em mais de um trecho",
        "O mesmo coeficiente, com a mesma distribuição e a mesma procedência, entra em mais de um trecho e foi tratado como uma grandeza só: um sorteio por iteração, valendo para todos esses trechos. No balanço de incerteza e nos pontos de virada, o efeito dele aparece no primeiro desses trechos.",
    ),
    (
        codigo::PERCEPCAO_NO_MESMO_PONTO,
        Nivel::Ressalva,
        "Percepção no mesmo ponto na velocidade regulamentar",
        "A conta admite que, na velocidade regulamentar, o condutor perceberia o perigo no mesmo ponto, à distância retroagida do ponto de impacto, reagiria no mesmo tempo de percepção-reação e frearia no mesmo pavimento até parar. A distância retroagida entra como medida independente das demais entradas: se foi deduzida da velocidade do veículo com o mesmo atrito ou o mesmo tempo de percepção-reação, a incerteza da margem não leva em conta essa dependência.",
    ),
    (
        codigo::SO_PARADA_ANTES_DO_IMPACTO,
        Nivel::Ressalva,
        "Só a parada antes do ponto de impacto",
        "A conta examina só se o veículo, na velocidade regulamentar, pararia antes de alcançar o ponto de impacto. Não examina o desvio da trajetória nem se, chegando mais tarde ao ponto de impacto, o veículo deixaria de encontrar a outra parte.",
    ),
];

/// Texto de cada falha de iteração (PDF e detalhe do aviso `simulacoes_fora_do_dominio`).
pub const FALHAS: &[(&str, &str)] = &[
    (falha::ENTRADA_FORA_DO_DOMINIO, "entrada sorteada fora do domínio"),
    (falha::ARRASTO_NAO_POSITIVO, "fator de arrasto não positivo"),
    (falha::NAO_FINITO, "resultado não finito"),
    (falha::ORIGEM, "falha no cálculo de origem"),
];

fn achar(codigo: &str) -> Option<&'static (&'static str, Nivel, &'static str, &'static str)> {
    CATALOGO.iter().find(|(c, _, _, _)| *c == codigo)
}

/// Nível do código; código fora do catálogo é erro.
pub fn nivel(codigo: &str) -> Nivel {
    achar(codigo).map_or(Nivel::Erro, |(_, n, _, _)| *n)
}

/// Texto de tela do código; fora do catálogo devolve o próprio código.
pub fn mensagem(codigo: &str) -> &str {
    achar(codigo).map_or(codigo, |(_, _, m, _)| *m)
}

/// Texto do código na seção "Avisos e ressalvas" do PDF; sem texto próprio, o de tela.
pub fn texto_pdf(codigo: &str) -> &str {
    match achar(codigo) {
        Some((_, _, _, pdf)) if !pdf.is_empty() => pdf,
        _ => mensagem(codigo),
    }
}

/// Nome do nível no PDF ("Aviso pericial", "Ressalva"…): o mesmo de `rotulos.NIVEL` (o conferidor compara).
pub fn nome_do_nivel(n: Nivel) -> &'static str {
    match n {
        Nivel::Erro => "Erro",
        Nivel::Pericial => "Aviso pericial",
        Nivel::Aviso => "Aviso",
        Nivel::Ressalva => "Ressalva",
    }
}

/// Posição do código no catálogo (a ordem dos avisos dentro de um nível); fora do catálogo, depois de todos.
pub fn ordem(codigo: &str) -> usize {
    CATALOGO.iter().position(|(c, _, _, _)| *c == codigo).unwrap_or(CATALOGO.len())
}

pub fn texto_da_falha(codigo: &str) -> &str {
    FALHAS.iter().find(|(c, _)| *c == codigo).map_or(codigo, |(_, m)| *m)
}

/// Aviso do catálogo, sem entrada citada.
pub fn aviso(codigo: &str) -> Aviso {
    Aviso { nivel: nivel(codigo), codigo: codigo.to_string(), mensagem: mensagem(codigo).to_string(), chave: None, item: None, n: None, origem: None }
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
    use crate::models::reconstrucao::{ENTRE_EIXOS_PADRAO_M, N_PADRAO};
    use crate::reconstrucao::{formato, modelos::frenagem};

    #[test]
    fn catalogo_sem_repeticao_e_sem_frase() {
        for (i, (c, n, m, pdf)) in CATALOGO.iter().enumerate() {
            assert!(CATALOGO[..i].iter().all(|(x, _, _, _)| x != c), "código repetido: {c}");
            assert!(c.chars().all(|ch| ch.is_ascii_lowercase() || ch == '_'), "{c}");
            assert!(!m.is_empty() && !m.ends_with('.') && m.chars().count() <= 60, "{c}: {m}");
            // PDF: frase inteira nos avisos do resultado; nada nos erros
            match n {
                Nivel::Erro => assert!(pdf.is_empty(), "{c}"),
                _ if *c == codigo::FORA_DA_BIBLIOTECA => assert!(pdf.is_empty(), "{c}: só na tela"),
                _ => assert!(pdf.ends_with('.') && pdf.chars().count() > m.chars().count(), "{c}: {pdf}"),
            }
            assert_eq!(ordem(c), i);
        }
        // níveis juntos, na ordem erro, pericial, aviso, ressalva (a ordem dos avisos do resultado)
        let niveis: Vec<Nivel> = CATALOGO.iter().map(|(_, n, _, _)| *n).collect();
        let peso = |n: &Nivel| [Nivel::Erro, Nivel::Pericial, Nivel::Aviso, Nivel::Ressalva].iter().position(|x| x == n).unwrap();
        assert!(niveis.windows(2).all(|p| peso(&p[0]) <= peso(&p[1])));
        for (i, (c, m)) in FALHAS.iter().enumerate() {
            assert!(FALHAS[..i].iter().all(|(x, _)| x != c), "falha repetida: {c}");
            assert!(!m.is_empty() && !m.ends_with('.'));
        }
        assert_eq!(nivel(codigo::SEM_INCERTEZA), Nivel::Pericial);
        assert_eq!(nivel(codigo::ENERGIA_ANTES_DA_MARCA), Nivel::Ressalva);
        assert_eq!(nivel(codigo::ORIGEM_DESATUALIZADA), Nivel::Pericial);
        assert_eq!(nivel(codigo::FORA_DA_BIBLIOTECA), Nivel::Aviso);
        assert_eq!(nivel("codigo_que_nao_existe"), Nivel::Erro);
        assert_eq!(mensagem("codigo_que_nao_existe"), "codigo_que_nao_existe");
        assert_eq!(ordem("codigo_que_nao_existe"), CATALOGO.len());
        assert_eq!(texto_da_falha(falha::ARRASTO_NAO_POSITIVO), "fator de arrasto não positivo");
        assert_eq!((nome_do_nivel(Nivel::Pericial), nome_do_nivel(Nivel::Ressalva)), ("Aviso pericial", "Ressalva"));
    }

    /// Os números escritos nos textos do PDF são os das constantes.
    #[test]
    fn textos_do_pdf_citam_as_constantes() {
        assert!(texto_pdf(codigo::MARCA_CURTA).contains(&format!("inferior a {} m", formato::curto(frenagem::MARCA_CURTA_M))));
        assert!(texto_pdf(codigo::ENTRE_EIXOS_PADRAO).contains(&format!("({} m)", formato::arredondar(ENTRE_EIXOS_PADRAO_M, 2))));
        assert!(texto_pdf(codigo::POUCAS_ITERACOES).contains(&formato::inteiro(u64::from(N_PADRAO))));
        // sem texto próprio, vale o de tela
        assert_eq!(texto_pdf(codigo::FORA_DA_BIBLIOTECA), mensagem(codigo::FORA_DA_BIBLIOTECA));
        assert_eq!(texto_pdf(codigo::REVISAO), "Cálculo alterado em outra janela");
        assert!(texto_pdf(codigo::ENERGIA_ANTES_DA_MARCA).contains("Hight, 2004"));
    }

    #[test]
    fn avisos_e_erros() {
        let a = aviso_da_entrada(codigo::SEM_INCERTEZA, "d", 0);
        assert_eq!((a.nivel, a.mensagem.as_str(), a.chave.as_deref(), a.item, a.origem), (Nivel::Pericial, "Entrada sem incerteza", Some("d"), Some(0), None));
        assert_eq!(erro(codigo::REVISAO, "").to_string(), "validation error: revisao");
        assert_eq!(nao_implementado("reconstrucao_listar").to_string(), "validation error: nao_implementado: reconstrucao_listar");
        assert_eq!(nao_implementado("x").kind(), "validation");
    }
}
