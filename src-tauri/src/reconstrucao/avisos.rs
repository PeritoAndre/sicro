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
    /// F3: momentum em 2D, caso central com as direções de aproximação a menos de 20° do alinhamento.
    pub const APROXIMACAO_QUASE_COLINEAR: &str = "aproximacao_quase_colinear";
    /// F3: momentum, caso central com mais energia cinética depois do impacto que antes.
    pub const ENERGIA_CRESCE: &str = "energia_cresce";
    /// F3: duas entradas de outro cálculo cujas origens têm, com incerteza, a mesma grandeza de biblioteca.
    pub const MESMA_GRANDEZA_NAS_ORIGENS: &str = "mesma_grandeza_nas_origens";
    /// Fecho F3 (pendência 2): colisão alinhada, caso central com o veículo 1 saindo mais rápido que o 2.
    // CONTRATO: a decisão dizia `saida_do_1_maior`; código de catálogo só tem minúsculas e `_` (teste da F0).
    pub const SAIDA_DO_VEICULO_UM_MAIOR: &str = "saida_do_veiculo_um_maior";
    /// F4: guinada, estação cuja flecha central é tão pequena que 1 cm de erro muda o raio em 10 % ou mais.
    pub const FLECHA_PEQUENA: &str = "flecha_pequena";
    /// F4: guinada, raio de uma estação maior que o da anterior além da incerteza das duas.
    pub const RAIOS_NAO_DECRESCEM: &str = "raios_nao_decrescem";
    /// F5: energia com A e B dados (biblioteca ou informados), que entram sem incerteza.
    pub const RIGIDEZ_SEM_INCERTEZA: &str = "rigidez_sem_incerteza";
    /// Fecho F5 (pendência 3): ΔV, massa do veículo diferente (mais de 0,1 %) da do cálculo de energia de origem.
    pub const MASSA_DIFERE_DA_ORIGEM: &str = "massa_difere_da_origem";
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
    /// F4: guinada, estação com corda central abaixo de `guinada::CORDA_CURTA_M`.
    pub const CORDA_CURTA: &str = "corda_curta";
    /// F5: perfil de esmagamento com 3 ou 5 estações (o protocolo usa 2, 4 ou 6).
    pub const PERFIL_FORA_DO_PROTOCOLO: &str = "perfil_fora_do_protocolo";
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
    /// F3: momentum, sempre: conservação no impacto, sem forças externas, veículos como pontos.
    pub const MOMENTUM_SEM_FORCAS_EXTERNAS: &str = "momentum_sem_forcas_externas";
    /// F3: momentum, sempre: a velocidade é a do instante do impacto.
    pub const VELOCIDADE_NO_IMPACTO: &str = "velocidade_no_impacto";
    /// F3: momentum em 2D, sempre: a PDOF medida a partir da direção de aproximação.
    pub const PDOF_PELA_APROXIMACAO: &str = "pdof_pela_aproximacao";
    /// F3: momentum em 2D, sempre: as duas velocidades saem das mesmas entradas (intervalos não independentes).
    pub const INTERVALOS_DEPENDENTES: &str = "intervalos_dependentes";
    /// F3: momentum alinhado, sempre: os dois seguem no sentido de marcha do veículo 1.
    pub const SAIDA_NO_SENTIDO_DO_VEICULO_UM: &str = "saida_no_sentido_do_veiculo_um";
    /// F4: guinada, sempre: as premissas do método (limite de aderência, sem frenagem, guinada por esterçamento).
    pub const PREMISSAS_DA_GUINADA: &str = "premissas_da_guinada";
    /// F4: guinada, sempre: o raio da marca entra como o da trajetória do centro de massa.
    pub const RAIO_DA_MARCA: &str = "raio_da_marca";
    /// F4: guinada e curva, sempre: o coeficiente é o atrito disponível pneu–pavimento, na direção transversal.
    pub const ATRITO_TRANSVERSAL: &str = "atrito_transversal";
    /// F4: guinada com uma estação só (sem a conferência dos raios).
    pub const UMA_ESTACAO: &str = "uma_estacao";
    /// F4: velocidade crítica da curva, sempre: veículo como ponto, sem tombamento.
    pub const CURVA_SEM_TOMBAMENTO: &str = "curva_sem_tombamento";
    /// F5 (contrato-f5, (e) e (k)): ressalvas da energia de deformação e do ΔV.
    pub const PREMISSAS_DA_ENERGIA: &str = "premissas_da_energia";
    pub const EBS_NAO_E_VELOCIDADE: &str = "ebs_nao_e_velocidade";
    pub const RIGIDEZ_DA_FROTA: &str = "rigidez_da_frota";
    pub const RIGIDEZ_DO_ENSAIO: &str = "rigidez_do_ensaio";
    pub const FORCA_OBLIQUA: &str = "forca_obliqua";
    pub const RESTITUICAO_IGNORADA: &str = "restituicao_ignorada";
    pub const COLISAO_CENTRAL: &str = "colisao_central";
    pub const DV_NAO_E_VELOCIDADE: &str = "dv_nao_e_velocidade";
    /// Crítica da F5: o erro do método em colisões encenadas, fora do intervalo (nos três modelos da F5).
    pub const EXATIDAO_DO_METODO: &str = "exatidao_do_metodo";
}

/// Falhas de uma iteração (o `codigo` de `ContagemFalha`).
pub mod falha {
    pub const ENTRADA_FORA_DO_DOMINIO: &str = "entrada_fora_do_dominio";
    pub const ARRASTO_NAO_POSITIVO: &str = "arrasto_nao_positivo";
    pub const NAO_FINITO: &str = "nao_finito";
    pub const ORIGEM: &str = "origem";
    /// F3: |sen(θ₂ − θ₁)| abaixo de `momentum_plano::SEN_DELTA_FALHA` (10°).
    pub const QUASE_COLINEAR: &str = "quase_colinear";
    /// F3: velocidade de impacto calculada negativa (sentido contrário ao informado).
    pub const VELOCIDADE_NEGATIVA: &str = "velocidade_negativa";
    /// F3: momentum alinhado, veículo 1 sem velocidade para alcançar o veículo 2 (v₁ ≤ v₂).
    pub const SEM_APROXIMACAO: &str = "sem_aproximacao";
    /// F4: μ + e ≤ 0 ou 1 − μ·e ≤ 0 (sem limite de aderência lateral a modelar).
    pub const ADERENCIA_NAO_POSITIVA: &str = "aderencia_nao_positiva";
    /// F4: flecha maior que meia corda (o arco passaria do semicírculo).
    pub const FLECHA_ALEM_DA_MEIA_CORDA: &str = "flecha_alem_da_meia_corda";
    /// F5: energia pelo ensaio com b₀ igual ou maior que a velocidade do ensaio (b₁ ≤ 0).
    pub const LIMIAR_ACIMA_DO_ENSAIO: &str = "limiar_acima_do_ensaio";
    /// F5: ΔV com a soma das energias nula (nada a repartir).
    pub const ENERGIA_NAO_POSITIVA: &str = "energia_nao_positiva";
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
        codigo::APROXIMACAO_QUASE_COLINEAR,
        Nivel::Pericial,
        "Direções de aproximação quase alinhadas",
        "No caso central, as direções de aproximação dos dois veículos ficam a menos de 20° do alinhamento. Perto dele a conta do momentum em duas dimensões perde condição: 1° de erro na direção de saída muda as velocidades calculadas em 10 % ou mais, e 5°, em 50 % ou mais (conta de sensibilidade do programa); as iterações a menos de 10° do alinhamento são descartadas. A conta da colisão alinhada serve quando a velocidade de um dos veículos é conhecida.",
    ),
    (
        codigo::ENERGIA_CRESCE,
        Nivel::Pericial,
        "Energia cinética maior depois do impacto",
        "Com os valores centrais, a energia cinética dos dois veículos logo depois do impacto é maior que a de antes dele, o que a colisão não produz sem outra fonte de energia: massas, direções ou velocidades de saída são incoerentes entre si.",
    ),
    (
        codigo::MESMA_GRANDEZA_NAS_ORIGENS,
        Nivel::Pericial,
        "Mesma grandeza com incerteza em duas origens",
        "Duas entradas vêm de cálculos de origem que têm, com incerteza, a mesma grandeza (o atrito do mesmo pavimento, por exemplo), sorteada em separado em cada um. Se for a mesma grandeza física, o intervalo de um resultado em que as duas entradas pesam no mesmo sentido fica mais estreito que o correto (incerteza subestimada) e, em sentidos opostos, mais largo; a conclusão diz o sentido de cada resultado.",
    ),
    (
        codigo::SAIDA_DO_VEICULO_UM_MAIOR,
        Nivel::Pericial,
        "Veículo 1 sai mais rápido que o veículo 2",
        "Com os valores centrais, a velocidade de saída do veículo 1 é maior que a do veículo 2. Numa colisão alinhada, o veículo que alcança não ultrapassa o outro: as velocidades de saída podem estar trocadas entre os veículos.",
    ),
    (
        codigo::FLECHA_PEQUENA,
        Nivel::Pericial,
        "Flecha pequena para a medida",
        "Numa estação, a flecha é tão pequena que 1 cm de erro na medida dela muda o raio em 10 % ou mais e a velocidade em cerca de 5 % (conta de sensibilidade do programa; abaixo de cerca de 10 cm de flecha). Com corda mais longa a flecha medida é maior e esse efeito diminui.",
    ),
    (
        codigo::RAIOS_NAO_DECRESCEM,
        Nivel::Pericial,
        "Raios não decrescem ao longo da marca",
        "O raio de uma estação é maior que o da estação anterior além da incerteza das duas (diferença acima de 1,96 vez a incerteza-padrão combinada). Na marca de guinada de um veículo no limite de aderência o raio diminui ao longo da marca; raio que cresce indica marca que pode não ser de guinada, estações fora de ordem (a estação 1 é a do início da marca) ou erro de medida.",
    ),
    (
        codigo::RIGIDEZ_SEM_INCERTEZA,
        Nivel::Pericial,
        "Rigidez sem incerteza",
        "Os coeficientes de rigidez A e B entraram como exatos: o intervalo não inclui a incerteza deles, que costuma ser a que mais pesa. A e B dependem da velocidade sem deformação permanente (b₀) admitida para os ensaios de origem, e, quando o esmagamento do caso se afasta muito do dos ensaios, o resultado pode depender muito dessa escolha (Hicks, 1993, p. 55). O cálculo pelo ensaio de barreira sorteia b₀ e deriva A e B juntos.",
    ),
    (
        codigo::MASSA_DIFERE_DA_ORIGEM,
        Nivel::Pericial,
        "Massa diferente da do cálculo de energia",
        "A massa do veículo neste cálculo difere da massa usada no cálculo de energia de origem; a variação de velocidade de cada veículo depende da massa atribuída a ele.",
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
        codigo::CORDA_CURTA,
        Nivel::Aviso,
        "Corda curta",
        "Corda inferior a 15 m numa estação. Nos ensaios publicados, a corda de cerca de 10 m não deu resultado confiável e as de 15 a 20 m deram (Lambourn et al., 2007, p. 38); com corda de 10 m a velocidade calculada saiu 13 % acima da medida, e com cerca de 15 m, dentro de ±10 % (Zębala et al., 2018).",
    ),
    (
        codigo::PERFIL_FORA_DO_PROTOCOLO,
        Nivel::Aviso,
        "Perfil fora de 2, 4 ou 6 estações",
        "Perfil de esmagamento medido em 3 ou 5 estações. O CRASH3 define o perfil por 2, 4 ou 6 estações igualmente espaçadas na largura do dano (NHTSA, 1986, p. 2.28 a 2.30); a conta do programa, que integra o perfil reta a reta, vale para qualquer número de estações igualmente espaçadas.",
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
    (
        codigo::MOMENTUM_SEM_FORCAS_EXTERNAS,
        Nivel::Ressalva,
        "Forças externas desprezadas no impacto",
        "A conta admite que, durante o contato, as forças externas (pneu–pavimento) são desprezíveis frente às do impacto, de modo que a quantidade de movimento dos dois veículos se conserva, e trata cada veículo como um ponto, sem rotação. Com rotação relevante depois do impacto, a direção e a velocidade de saída medidas podem não ser as da separação.",
    ),
    (
        codigo::VELOCIDADE_NO_IMPACTO,
        Nivel::Ressalva,
        "Velocidades no instante do impacto",
        "A conta dá as velocidades no instante do impacto. A velocidade antes de uma frenagem anterior ao impacto se calcula à parte, com a velocidade no impacto como velocidade no fim da marca.",
    ),
    (
        codigo::PDOF_PELA_APROXIMACAO,
        Nivel::Ressalva,
        "PDOF medida pela direção de aproximação",
        "A direção principal da força (PDOF) de cada veículo é a direção oposta à da variação de velocidade dele (de onde vem a força), medida a partir da direção de aproximação do próprio veículo, positiva para a direita, como no relógio (0° de frente, 90° pela direita, −90° pela esquerda; 30° por hora): admite o veículo alinhado com a trajetória no impacto.",
    ),
    (
        codigo::INTERVALOS_DEPENDENTES,
        Nivel::Ressalva,
        "Intervalos dependentes entre si",
        "As duas velocidades no impacto saem das mesmas entradas, iteração a iteração: os dois intervalos não são independentes entre si e não se combinam como se fossem (na velocidade relativa, por exemplo).",
    ),
    (
        codigo::SAIDA_NO_SENTIDO_DO_VEICULO_UM,
        Nivel::Ressalva,
        "Saídas no sentido de marcha do veículo 1",
        "A conta admite os dois veículos, logo depois do impacto, movendo-se no sentido de marcha do veículo 1 antes dele, ou parados. A velocidade do veículo 2 no impacto entra com sinal: negativa quando ele vinha no sentido oposto.",
    ),
    (
        codigo::PREMISSAS_DA_GUINADA,
        Nivel::Ressalva,
        "Premissas do método da guinada",
        "A conta admite o veículo no limite de aderência lateral ao longo da marca medida, sem frenagem nem aceleração relevantes, em guinada provocada pelo esterçamento (não por colisão anterior, buraco ou mudança de pavimento), com a marca de guinada verdadeira (estrias diagonais) e o atrito constante no trecho, e as marcas dianteira e traseira sem se afastar mais que cerca de meia bitola no trecho medido (Royal Society, 2022, p. 17; Zębala et al., 2018, p. 17). Fora dessas condições o método erra num sentido que a conta não diz. Com mais de uma estação, as velocidades delas partem do mesmo atrito, da mesma superelevação e da mesma gravidade: não são estimativas independentes e não se combinam como se fossem.",
    ),
    (
        codigo::RAIO_DA_MARCA,
        Nivel::Ressalva,
        "Raio da marca tomado como o do centro de massa",
        "O raio calculado é o da marca medida (a do pneu dianteiro externo), tomado como o da trajetória do veículo, sem correção pela bitola: \"The radius of curvature of the offside front tyre mark of a car at critical speed has been found to reflect the radius of the path of the vehicle as a whole with sufficient accuracy, provided certain guidelines are met for the appearance of the marks over the section to be measured\" (Royal Society, 2022, p. 17, citando Lambourn, 1989).",
    ),
    (
        codigo::ATRITO_TRANSVERSAL,
        Nivel::Ressalva,
        "Atrito na direção transversal",
        "A conta usa o coeficiente de atrito pneu–pavimento informado como o da direção transversal. O usual é o de deslizamento, medido em frenagem com as rodas travadas (Royal Society, 2022, p. 18); os valores da biblioteca do programa vêm de tabelas de frenagem que não dizem se o ensaio foi com as rodas travadas ou com ABS. Nos ensaios do TRL ele subestimou a velocidade, muitas vezes em mais de 10 %, e o de pico a superestimou, por menos (Lambourn et al., 2007, p. 20 e 38). Sem considerar a forma de condução, a velocidade calculada pelo método pode ficar até 13,5 % abaixo ou até 10 % acima da real (norma SAE J2969, citada pela Royal Society, 2022, p. 17).",
    ),
    (
        codigo::UMA_ESTACAO,
        Nivel::Ressalva,
        "Uma estação só",
        "O raio foi medido numa estação só: sem uma segunda estação, a conta não confere se os raios diminuem ao longo da marca.",
    ),
    (
        codigo::CURVA_SEM_TOMBAMENTO,
        Nivel::Ressalva,
        "Curva pelo atrito, sem tombamento",
        // fecho F4 (pendência 5): a velocidade é da curva, não do veículo do caso
        "A velocidade crítica é da curva, não de um veículo do caso: a conta trata um veículo qualquer como ponto material no limite de aderência lateral, com o atrito disponível adotado (não o atrito de projeto da via, que é de conforto: NCHRP 774, p. 11), e não examina o tombamento, que em veículo alto pode ocorrer antes da derrapagem.",
    ),
    (
        codigo::PREMISSAS_DA_ENERGIA,
        Nivel::Ressalva,
        "Premissas do método da energia de deformação",
        "A conta admite a força de deformação por unidade de largura linear no esmagamento residual (F = A + B·C), a rigidez uniforme ao longo da largura do dano e na altura, o esmagamento medido na perpendicular à superfície original em estações igualmente espaçadas, unidas por retas, e inclui a energia elástica do limiar (G = A²/2B por unidade de largura) (NHTSA, 1986, p. 2.21 a 2.30; Hicks, 1993, p. 56). Estruturas reais não são lineares nem uniformes: rodas, longarinas e colunas são mais rígidas que a lataria, e o dano por cima ou por baixo da estrutura (encaixe) foge do modelo (NHTSA, 1986, p. 2.22 e 2.25).",
    ),
    (
        codigo::EBS_NAO_E_VELOCIDADE,
        Nivel::Ressalva,
        "EBS não é velocidade de tráfego nem de impacto",
        "A velocidade equivalente de barreira é aquela com que o veículo, num choque contra uma barreira rígida e fixa, na face danificada, absorveria a mesma energia de deformação. Não é a velocidade do veículo no tráfego nem a de impacto, e não é a variação de velocidade na colisão (NHTSA, 1986, p. 2.31).",
    ),
    (
        codigo::RIGIDEZ_DA_FROTA,
        Nivel::Ressalva,
        // fecho F5 (pendência 4): verdadeiro para a Tab. 1 (anos 1970, sem b₀) e a Tab. 3 (1970–84; b₀ 5 ou 2½ mph)
        "Coeficientes de veículos americanos antigos",
        "Os coeficientes A e B de tabela são médias por classe de entre-eixos de ensaios de veículos americanos das décadas de 1970 e 1980 (Hicks, 1993, p. 54, 57 e 58). A entrada escolhida na biblioteca diz a tabela, os anos e a velocidade sem deformação permanente (b₀) admitida, quando a fonte os informa. Nas tabelas de pesquisa, A e B foram promediados em separado: \"there is no particular technical basis for averaging them independently\" (Hicks, 1993, p. 54). Não representam a frota atual nem a brasileira, e a média da classe esconde a dispersão entre modelos.",
    ),
    (
        codigo::RIGIDEZ_DO_ENSAIO,
        Nivel::Ressalva,
        "Rigidez de um ensaio de barreira",
        "A e B saem de um ensaio contra barreira rígida e fixa e da velocidade sem deformação permanente (b₀) admitida (Hicks, 1993, p. 55 e 60 a 64). Se o esmagamento do caso é próximo do esmagamento do ensaio, b₀ pesa pouco; se é muito diferente, o resultado pode depender muito dele (Hicks, 1993, p. 55). O ensaio vale para a face ensaiada do mesmo modelo de veículo.",
    ),
    (
        codigo::FORCA_OBLIQUA,
        Nivel::Ressalva,
        "Energia corrigida pela força oblíqua",
        "A energia foi multiplicada por (1 + tan²α), com α o ângulo entre a força principal e a normal à superfície danificada (NHTSA, 1986, eq. 2.58), aceito até 45°, quando o fator chega a 2 (NHTSA, 1986, p. 2.38). O próprio manual registra a crítica de que o fator é grande demais (p. 2.37); com ângulo mal estimado, a energia erra no mesmo sentido do fator.",
    ),
    (
        codigo::RESTITUICAO_IGNORADA,
        Nivel::Ressalva,
        "Restituição não modelada",
        "A restituição (o retorno elástico das estruturas) não entra na conta como grandeza própria: os coeficientes A e B, tirados do esmagamento residual de ensaios, só a incorporam de modo empírico (NHTSA, 1986, p. 2.15 e 2.16). Sem dado melhor sobre ela, o manual registra que o procedimento tende a subestimar a variação de velocidade nas colisões de baixa velocidade (NHTSA, 1986, p. 2.31).",
    ),
    (
        codigo::COLISAO_CENTRAL,
        Nivel::Ressalva,
        "Colisão central, sem massa efetiva",
        "A conta admite a força da colisão passando pelos centros de massa dos dois veículos e a velocidade comum no fim da aproximação (colisão central; NHTSA, 1986, eqs. 2.18 e 2.19). Numa colisão excêntrica parte da energia vai para a rotação e a variação de velocidade do centro de massa é menor que a calculada (NHTSA, 1986, p. 2.16 a 2.21).",
    ),
    (
        codigo::DV_NAO_E_VELOCIDADE,
        Nivel::Ressalva,
        "ΔV não é velocidade de tráfego nem de impacto",
        "A variação de velocidade é a mudança de velocidade de cada veículo durante a colisão. Não é a velocidade do veículo no tráfego nem a de impacto: chegar a elas exige outra informação, como a velocidade de um dos veículos depois da colisão. As duas variações saem da mesma energia total, iteração a iteração, e não se combinam como se fossem independentes.",
    ),
    (
        codigo::EXATIDAO_DO_METODO,
        Nivel::Ressalva,
        "Exatidão do método em colisões encenadas",
        "Em 27 colisões encenadas, com 53 veículos, a variação de velocidade estimada pelo método a partir do dano diferiu da medida, em média, em cerca de 10 %, e, caso a caso, em até 40 % a 45 % (Smith e Noga, apud NHTSA, 1986, p. 1.5 e 2.103 a 2.106). O intervalo de abrangência deste relatório vem só das entradas e das distribuições informadas e não inclui esse erro do método.",
    ),
];

/// Texto de cada falha de iteração (PDF e detalhe do aviso `simulacoes_fora_do_dominio`).
pub const FALHAS: &[(&str, &str)] = &[
    (falha::ENTRADA_FORA_DO_DOMINIO, "entrada sorteada fora do domínio"),
    (falha::ARRASTO_NAO_POSITIVO, "fator de arrasto não positivo"),
    (falha::NAO_FINITO, "resultado não finito"),
    (falha::ORIGEM, "falha no cálculo de origem"),
    (falha::QUASE_COLINEAR, "direções de aproximação quase alinhadas"),
    (falha::VELOCIDADE_NEGATIVA, "velocidade de impacto negativa"),
    (falha::SEM_APROXIMACAO, "veículo 1 sem velocidade para alcançar o veículo 2"),
    (falha::ADERENCIA_NAO_POSITIVA, "sem limite de aderência lateral"),
    (falha::FLECHA_ALEM_DA_MEIA_CORDA, "flecha maior que meia corda"),
    (falha::LIMIAR_ACIMA_DO_ENSAIO, "velocidade sem deformação permanente não menor que a do ensaio"),
    (falha::ENERGIA_NAO_POSITIVA, "energia total não positiva"),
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

/// Fecho F4 (pendência 6): o texto de `atrito_transversal` na velocidade crítica da curva (o da guinada fala da
/// velocidade do veículo na marca). O que o TRL mediu (marcas de guinada) separado da curva, em que o sentido não foi medido.
pub const ATRITO_TRANSVERSAL_NA_CURVA: &str = "A conta usa o coeficiente de atrito pneu–pavimento adotado como o atrito lateral disponível na curva. Os valores da biblioteca do programa vêm de tabelas de frenagem, que não dizem se o ensaio foi com as rodas travadas ou com ABS, e não medem a aderência lateral disponível. Nos ensaios de marcas de guinada do TRL, a velocidade calculada com o coeficiente de deslizamento medido em frenagem ficou abaixo da velocidade medida, muitas vezes em mais de 10 %, e com o de pico ficou acima, por menos (Lambourn et al., 2007, p. 20 e 38). Esses ensaios mediram a velocidade de veículos em marcas de guinada; para a velocidade crítica de uma curva, o sentido do erro não foi medido.";

/// `texto_pdf` no modelo do aviso: igual, salvo `atrito_transversal` na curva.
pub fn texto_pdf_no_modelo<'a>(codigo: &'a str, modelo_id: Option<&str>) -> &'a str {
    if codigo == codigo::ATRITO_TRANSVERSAL && modelo_id == Some(super::modelos::curva::ID) {
        return ATRITO_TRANSVERSAL_NA_CURVA;
    }
    texto_pdf(codigo)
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
