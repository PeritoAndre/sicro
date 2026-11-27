//! Ponte com a evidência: transforma o que o SICRO já mediu (croqui, vídeo, outro cálculo) ou a biblioteca numa
//! medida com procedência e cópia do que foi lido. Sem SQLite: quem chama (`reconstrucao_commands`) busca as
//! linhas. As regras numéricas estão em `medida`. Contrato, (c) e (g). Dono: P1.

use chrono::{DateTime, Utc};

use crate::error::Result;
use crate::models::reconstrucao::{
    Biblioteca, CalculoDoc, Distribuicao, EntradaLida, EntradaVinculada, EstadoCalculo, IntervaloVideo, LeituraCroqui, MedidaVideo, Nivel, OrigemIntervalo,
    ProcBiblioteca, ProcCalculo, ProcCroqui, ProcVideo, Procedencia, ResultadoSaida, SaidaDeCalculo, TipoMedidaVideo, Unidade, ENTRADAS_MAX, ESQUEMA,
    PROFUNDIDADE_MAX,
};
use crate::models::{VideoDistanceMeasurement, VideoSpeedCalculation};

use super::avisos::{self, codigo};
use super::calculo;
use super::formato;
use super::grandeza;
use super::medida;
use super::modelo::rotulo_da_saida;
use super::modelos;

/// Medida do croqui: fixa, na distância de `medida::distancia_da_leitura` (o traçado, ou o traçado menos o
/// entre-eixos), em metros; a cópia leva `marcas`, `medida` e `tracado_m`. `croqui_titulo` vem do banco e
/// `carimbo` é "sha256:" + SHA-256 do arquivo do croqui (quem chama lê o arquivo).
pub fn de_croqui(leitura: &LeituraCroqui, croqui_titulo: &str, carimbo: &str, agora: DateTime<Utc>) -> Result<EntradaLida> {
    let d = medida::distancia_da_leitura(leitura)?;
    Ok(EntradaLida {
        unidade: Unidade::M,
        valor_texto: formato::arredondar(d.distancia_m, grandeza::casas(Unidade::M)),
        distribuicao: Distribuicao::Fixo { valor: d.distancia_m },
        procedencia: Procedencia::Croqui(ProcCroqui {
            croqui_id: leitura.croqui_id,
            croqui_titulo: croqui_titulo.to_string(),
            objeto_id: leitura.objeto_id.clone(),
            objeto_rotulo: leitura.objeto_rotulo.clone(),
            objeto_tipo: leitura.objeto_tipo,
            pontos: leitura.pontos.clone(),
            px_por_m: leitura.px_por_m,
            marcas: leitura.marcas,
            medida: leitura.medida,
            tracado_m: d.tracado_m,
            carimbo: carimbo.to_string(),
            lido_em: agora,
        }),
    })
}

/// O valor lido de uma entrada já gravada, formatado como na leitura (`EntradaLida.valor_texto`): a distância da
/// cópia do croqui e o valor da medida do vídeo, nas casas da unidade. Vazio nas demais procedências e na cópia
/// que `medida` recusa.
pub fn valor_texto_da_copia(e: &EntradaVinculada) -> String {
    match &e.procedencia {
        Procedencia::Croqui(p) => medida::distancia_da_copia(p).map(|d| formato::arredondar(d.distancia_m, grandeza::casas(Unidade::M))).unwrap_or_default(),
        Procedencia::Video(p) => formato::arredondar(p.valor, grandeza::casas(e.unidade)),
        _ => String::new(),
    }
}

/// Os dois limites, se os dois foram gravados.
fn par(a: Option<f64>, b: Option<f64>, origem: OrigemIntervalo) -> Option<IntervaloVideo> {
    Some(IntervaloVideo { min: a?, max: b?, origem })
}

fn intervalo_da_velocidade(c: &VideoSpeedCalculation) -> Option<IntervaloVideo> {
    par(c.mc_p2_5_kmh, c.mc_p97_5_kmh, OrigemIntervalo::MonteCarlo).or_else(|| par(c.ci_low, c.ci_high, OrigemIntervalo::Regressao))
}

fn intervalo_da_distancia(m: &VideoDistanceMeasurement) -> Option<IntervaloVideo> {
    par(m.mc_p2_5_m, m.mc_p97_5_m, OrigemIntervalo::MonteCarlo)
}

fn lida_do_video(p: ProcVideo, unidade: Unidade) -> EntradaLida {
    let valor_texto = formato::arredondar(p.valor, grandeza::casas(unidade));
    EntradaLida { unidade, distribuicao: medida::distribuicao_do_video(&p), procedencia: Procedencia::Video(p), valor_texto }
}

/// Velocidade medida no vídeo, em km/h: o valor em destaque e o intervalo de 95 % (percentis do Monte Carlo; sem
/// eles, o do ajuste); a distribuição é a de `medida::distribuicao_do_video`; `ressalvas` = as `limitations`.
pub fn de_video_velocidade(c: &VideoSpeedCalculation, agora: DateTime<Utc>) -> EntradaLida {
    let p = ProcVideo {
        medida: TipoMedidaVideo::Velocidade,
        id: c.id,
        media_hash: c.media_hash.clone(),
        valor: c.velocity_kmh,
        intervalo: intervalo_da_velocidade(c),
        ressalvas: c.limitations.clone(),
        criado_em: c.created_at,
        lido_em: agora,
    };
    lida_do_video(p, Unidade::KmH)
}

/// Distância medida no vídeo, em metros.
pub fn de_video_distancia(m: &VideoDistanceMeasurement, agora: DateTime<Utc>) -> EntradaLida {
    let p = ProcVideo {
        medida: TipoMedidaVideo::Distancia,
        id: m.id,
        media_hash: m.media_hash.clone(),
        valor: m.distance_m,
        intervalo: intervalo_da_distancia(m),
        ressalvas: m.limitations.clone(),
        criado_em: m.created_at,
        lido_em: agora,
    };
    lida_do_video(p, Unidade::M)
}

/// Entrada da biblioteca, com a cópia da entrada e a versão.
pub fn de_biblioteca(b: &Biblioteca, id: &str) -> Result<EntradaLida> {
    let e = b.entradas.iter().find(|e| e.id == id).ok_or_else(|| avisos::erro(codigo::ORIGEM_INVALIDA, "entrada da biblioteca"))?;
    Ok(EntradaLida {
        unidade: e.unidade,
        distribuicao: e.distribuicao.clone(),
        procedencia: Procedencia::Biblioteca(ProcBiblioteca { versao: b.versao.clone(), entrada: e.clone() }),
        // valor de convenção da fonte: como foi escrito nela
        valor_texto: match e.distribuicao {
            Distribuicao::Fixo { valor } => formato::curto(valor),
            _ => String::new(),
        },
    })
}

/// Entradas de todos os cálculos da árvore destas entradas (estas incluídas), como o `validar` do C1 conta.
pub fn entradas_na_arvore(entradas: &[EntradaVinculada]) -> usize {
    arvore(entradas).1
}

/// Níveis de cálculo de origem abaixo destas entradas e total de entradas na árvore (estas incluídas).
fn arvore(entradas: &[EntradaVinculada]) -> (u32, usize) {
    let (mut niveis, mut total) = (0, entradas.len());
    for e in entradas {
        if let Procedencia::Calculo(c) = &e.procedencia {
            let (n, t) = arvore(&c.entradas);
            niveis = niveis.max(n + 1);
            total += t;
        }
    }
    (niveis, total)
}

/// Saída de outro cálculo: `Distribuicao::Encadeada` e a cópia do cálculo de origem (modelo, versão, semente,
/// entradas, revisão, e o resumo das entradas, os avisos e as ciências dele). Erros: `sem_resultado`,
/// `entrada_desconhecida` (saída), `encadeamento` (profundidade), `ciencia` (origem com aviso pericial pendente).
pub fn de_calculo(origem: &CalculoDoc, saida: &str, item: u32, agora: DateTime<Utc>) -> Result<EntradaLida> {
    if origem.esquema > ESQUEMA {
        return Err(avisos::erro(codigo::ESQUEMA, &origem.esquema.to_string()));
    }
    let r = match (&origem.resultado, origem.estado) {
        (Some(r), EstadoCalculo::Calculado) => r,
        _ => return Err(avisos::erro(codigo::SEM_RESULTADO, "")),
    };
    // CONTRATO: origem de modelo fora do registro não está na lista de erros de (g); vai `modelo_desconhecido`.
    let modelo = modelos::achar(&origem.modelo_id, origem.modelo_versao)
        .ok_or_else(|| avisos::erro(codigo::MODELO_DESCONHECIDO, &origem.modelo_id))?
        .descricao();
    let desc = modelo.saidas.iter().find(|s| s.chave == saida).ok_or_else(|| avisos::erro(codigo::ENTRADA_DESCONHECIDA, saida))?;
    if !encadeavel(&origem.modelo_id, saida) {
        return Err(avisos::erro(codigo::PROCEDENCIA_INVALIDA, saida));
    }
    let base = calculo::cenario_base(r).ok_or_else(|| avisos::erro(codigo::SEM_RESULTADO, ""))?;
    if !base.saidas.iter().any(|s| s.chave == saida && s.item == item) {
        return Err(avisos::erro(codigo::ENTRADA_DESCONHECIDA, &format!("{saida}[{item}]")));
    }
    // CONTRATO: o cálculo que lê é o nível 0 e a origem o 1; recusa acima de PROFUNDIDADE_MAX níveis abaixo de quem
    // lê, ou mais de ENTRADAS_MAX entradas na árvore da origem. O `validar` do C1 tem de contar igual.
    let (niveis, total) = arvore(&origem.entradas);
    if niveis + 1 > PROFUNDIDADE_MAX || total > ENTRADAS_MAX {
        return Err(avisos::erro(codigo::ENCADEAMENTO, ""));
    }
    let mut pendentes: Vec<&str> = Vec::new();
    for a in r.avisos.iter().filter(|a| a.nivel == Nivel::Pericial && !calculo::ciente(a, &origem.ciencias)) {
        if !pendentes.contains(&a.codigo.as_str()) {
            pendentes.push(&a.codigo);
        }
    }
    if !pendentes.is_empty() {
        return Err(avisos::erro(codigo::CIENCIA, &pendentes.join(", ")));
    }
    Ok(EntradaLida {
        unidade: grandeza::si_de(desc.grandeza),
        valor_texto: String::new(),
        distribuicao: Distribuicao::Encadeada,
        procedencia: Procedencia::Calculo(ProcCalculo {
            calculo_id: origem.id,
            titulo: origem.titulo.clone(),
            saida: saida.to_string(),
            item,
            revisao: origem.revisao,
            modelo_id: origem.modelo_id.clone(),
            modelo_versao: origem.modelo_versao,
            semente: origem.config.semente,
            entradas: origem.entradas.clone(),
            resumo: base.entradas.clone(),
            avisos: r.avisos.clone(),
            ciencias: origem.ciencias.clone(),
            lido_em: agora,
        }),
    })
}

/// "68,0 km/h · 64,0–72,0": valor e intervalo gravado nas casas da unidade (D-A).
fn medida_de_video(medida: TipoMedidaVideo, id: uuid::Uuid, media_hash: &str, valor: f64, i: Option<IntervaloVideo>, unidade: Unidade, criado_em: DateTime<Utc>) -> MedidaVideo {
    let casas = grandeza::casas(unidade);
    let mut resumo = formato::com_unidade(&formato::arredondar(valor, casas), unidade);
    if let Some(i) = i {
        resumo = format!("{resumo} · {}", formato::faixa_curta(&formato::arredondar(i.min, casas), &formato::arredondar(i.max, casas)));
    }
    let nome = match medida {
        TipoMedidaVideo::Velocidade => "Velocidade",
        TipoMedidaVideo::Distancia => "Distância",
    };
    MedidaVideo {
        medida,
        id,
        media_hash: media_hash.to_string(),
        rotulo: format!("{nome} · {}", formato::data_hora(criado_em)),
        resumo,
        // CONTRATO: `tem_intervalo` = há intervalo gravado (o do resumo), útil ou não
        tem_intervalo: i.is_some(),
        criado_em,
    }
}

/// Linha da lista de medidas do vídeo.
pub fn resumo_da_velocidade(c: &VideoSpeedCalculation) -> MedidaVideo {
    medida_de_video(TipoMedidaVideo::Velocidade, c.id, &c.media_hash, c.velocity_kmh, intervalo_da_velocidade(c), Unidade::KmH, c.created_at)
}

pub fn resumo_da_distancia(m: &VideoDistanceMeasurement) -> MedidaVideo {
    medida_de_video(TipoMedidaVideo::Distancia, m.id, &m.media_hash, m.distance_m, intervalo_da_distancia(m), Unidade::M, m.created_at)
}

/// O texto do destaque (`calculo::destaque`) para uma saída qualquer.
fn destaque_da_saida(s: &ResultadoSaida) -> String {
    let central = formato::com_unidade(&s.central.t, s.unidade);
    if s.desvio.v > 0.0 {
        format!("{central} · {}", formato::faixa_curta(&s.percentis.p2_5.t, &s.percentis.p97_5.t))
    } else {
        central
    }
}

/// Fecho F3 (pendência 5): a saída pode abastecer outro cálculo? O ΔV dos dois modelos de momentum não é velocidade
/// de veículo e não pode; as velocidades no impacto podem (colisões em sequência).
pub fn encadeavel(modelo_id: &str, saida: &str) -> bool {
    !((modelo_id == modelos::momentum_plano::ID || modelo_id == modelos::momentum_colinear::ID) && saida == SAIDA_DV)
        // F4 (contrato-f4, (d)): o raio da guinada não é distância percorrida; as velocidades seguem encadeáveis
        && !(modelo_id == modelos::guinada::ID && saida == modelos::guinada::SAIDA_RAIO)
        // F4 (crítica): a velocidade crítica da curva é da via, não de veículo
        && modelo_id != modelos::curva::ID
        // F5 (contrato-f5, (d)): da energia só a energia (a EBS não é velocidade de veículo); do ΔV, nada
        && (!modelos::energia::da_energia(modelo_id) || saida == modelos::energia::SAIDA_E)
        && modelo_id != modelos::delta_v::ID
}

/// A chave da saída ΔV nos dois modelos de momentum.
const SAIDA_DV: &str = "dv";

/// Saídas de um cálculo com resultado, oferecidas como entrada de outro.
pub fn saidas_de(doc: &CalculoDoc) -> Vec<SaidaDeCalculo> {
    let (Some(r), Some(m)) = (&doc.resultado, modelos::achar(&doc.modelo_id, doc.modelo_versao)) else { return Vec::new() };
    let Some(base) = calculo::cenario_base(r) else { return Vec::new() };
    let modelo = m.descricao();
    base.saidas
        .iter()
        .filter(|s| encadeavel(&doc.modelo_id, &s.chave))
        .filter_map(|s| {
            let d = modelo.saidas.iter().find(|d| d.chave == s.chave)?;
            Some(SaidaDeCalculo {
                calculo_id: doc.id,
                titulo: doc.titulo.clone(),
                saida: s.chave.clone(),
                item: s.item,
                // saída de grupo com o item ("Velocidade no impacto · Veículo 2"): as duas de um momentum não se confundem
                rotulo: rotulo_da_saida(&modelo, &s.chave, s.item),
                grandeza: d.grandeza,
                resumo: destaque_da_saida(s),
            })
        })
        .collect()
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::models::reconstrucao::{Grandeza, MedidaCroqui, TipoObjetoCroqui, ENTRE_EIXOS_PADRAO_M};
    use chrono::TimeZone;
    use std::path::Path;
    use uuid::Uuid;

    fn fixture<T: serde::de::DeserializeOwned>(nome: &str) -> T {
        let p = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/reconstrucao").join(nome);
        serde_json::from_str(&std::fs::read_to_string(p).unwrap()).unwrap()
    }

    fn agora() -> DateTime<Utc> {
        Utc.with_ymd_and_hms(2026, 11, 25, 15, 0, 0).unwrap()
    }

    fn criado() -> DateTime<Utc> {
        Utc.with_ymd_and_hms(2026, 11, 25, 14, 0, 0).unwrap()
    }

    fn velocidade() -> VideoSpeedCalculation {
        VideoSpeedCalculation {
            id: Uuid::parse_str("4fae8e96-b142-4da5-8a5f-7e913c6d5a05").unwrap(),
            occurrence_id: Uuid::nil(),
            media_hash: "9f2c".repeat(16),
            calibration_id: Uuid::nil(),
            points: Vec::new(),
            velocity_kmh: 68.0,
            vx_m_per_s: 0.0,
            vy_m_per_s: 0.0,
            se_m_per_s: None,
            ci_low: Some(64.0),
            ci_high: Some(72.0),
            confidence: Some(0.95),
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
            limitations: vec!["Marcação manual da posição do veículo (sem tracking automático).".into()],
            audit: serde_json::Value::Null,
            author: "x".into(),
            created_at: criado(),
        }
    }

    fn distancia() -> VideoDistanceMeasurement {
        VideoDistanceMeasurement {
            id: Uuid::parse_str("3e9d7d85-a031-4c94-bf4e-6d802b5c4f04").unwrap(),
            occurrence_id: Uuid::nil(),
            media_hash: "9f2c".repeat(16),
            calibration_id: Uuid::nil(),
            p1_px: 0.0,
            p1_py: 0.0,
            p2_px: 1.0,
            p2_py: 1.0,
            distance_m: 25.0,
            mc_seed: Some(7),
            mc_sigmas: None,
            mc_n: Some(10_000),
            mc_failed: Some(0),
            mc_mean_m: Some(25.01),
            mc_median_m: Some(25.0),
            mc_p2_5_m: Some(24.2),
            mc_p97_5_m: Some(25.8),
            limitations: vec!["Marcação manual dos dois pontos (sem detecção automática).".into(), "Possível erro de paralaxe.".into()],
            audit: serde_json::Value::Null,
            author: "x".into(),
            created_at: criado(),
        }
    }

    fn proc_video(l: &EntradaLida) -> &ProcVideo {
        let Procedencia::Video(p) = &l.procedencia else { panic!("não é vídeo") };
        p
    }

    #[test]
    fn video_velocidade_com_percentis_com_ajuste_e_sem_nada() {
        // só o ajuste (regressão)
        let c = velocidade();
        let l = de_video_velocidade(&c, agora());
        let p = proc_video(&l);
        assert_eq!(l.unidade, Unidade::KmH);
        assert_eq!(p.intervalo, Some(IntervaloVideo { min: 64.0, max: 72.0, origem: OrigemIntervalo::Regressao }));
        assert_eq!((p.valor, p.id, p.medida, p.criado_em, p.lido_em), (68.0, c.id, TipoMedidaVideo::Velocidade, criado(), agora()));
        assert_eq!(p.ressalvas, c.limitations);
        assert_eq!(l.distribuicao, Distribuicao::Normal { media: 68.0, desvio: 8.0 / (2.0 * medida::Z_975), min: None, max: None });
        // com os percentis do Monte Carlo: eles valem, mesmo com o ajuste gravado
        let mc = VideoSpeedCalculation { mc_p2_5_kmh: Some(63.0), mc_p97_5_kmh: Some(71.0), ..velocidade() };
        let l = de_video_velocidade(&mc, agora());
        assert_eq!(proc_video(&l).intervalo, Some(IntervaloVideo { min: 63.0, max: 71.0, origem: OrigemIntervalo::MonteCarlo }));
        assert_eq!(l.distribuicao, medida::distribuicao_do_video(proc_video(&l)));
        // um percentil só não é intervalo: cai no ajuste
        let meio = VideoSpeedCalculation { mc_p2_5_kmh: Some(63.0), ..velocidade() };
        assert_eq!(proc_video(&de_video_velocidade(&meio, agora())).intervalo.unwrap().origem, OrigemIntervalo::Regressao);
        // sem nada: fixa no valor
        let nada = VideoSpeedCalculation { ci_low: None, ci_high: None, limitations: Vec::new(), ..velocidade() };
        let l = de_video_velocidade(&nada, agora());
        assert_eq!((proc_video(&l).intervalo, l.distribuicao.clone()), (None, Distribuicao::Fixo { valor: 68.0 }));
        assert!(proc_video(&l).ressalvas.is_empty());
        // valor fora do próprio intervalo: fica gravado na cópia, a distribuição é fixa
        let fora = VideoSpeedCalculation { velocity_kmh: 75.0, ..velocidade() };
        let l = de_video_velocidade(&fora, agora());
        assert!(proc_video(&l).intervalo.is_some());
        assert_eq!(l.distribuicao, Distribuicao::Fixo { valor: 75.0 });
    }

    #[test]
    fn video_distancia_igual_a_fixture() {
        let lidas: Vec<EntradaLida> = fixture("lidas-forma.json");
        let esperada = lidas.iter().find(|l| matches!(&l.procedencia, Procedencia::Video(v) if v.medida == TipoMedidaVideo::Distancia)).unwrap();
        let mut m = distancia();
        m.limitations = proc_video(esperada).ressalvas.clone();
        let l = de_video_distancia(&m, Utc.with_ymd_and_hms(2026, 11, 25, 14, 30, 0).unwrap());
        assert_eq!(&l, esperada);
        // sem Monte Carlo: sem intervalo
        let sem = VideoDistanceMeasurement { mc_p2_5_m: None, mc_p97_5_m: None, ..distancia() };
        let l = de_video_distancia(&sem, agora());
        assert_eq!((proc_video(&l).intervalo, l.unidade, l.distribuicao), (None, Unidade::M, Distribuicao::Fixo { valor: 25.0 }));
    }

    fn leitura(medida: MedidaCroqui, marcas: Option<u32>) -> LeituraCroqui {
        let mut l: LeituraCroqui = {
            let v: Vec<serde_json::Value> = fixture("leituras-forma.json");
            serde_json::from_value(v[0].clone()).unwrap()
        };
        l.medida = medida;
        l.marcas = marcas;
        l
    }

    fn proc_croqui(l: &EntradaLida) -> &ProcCroqui {
        let Procedencia::Croqui(p) = &l.procedencia else { panic!("não é croqui") };
        p
    }

    #[test]
    fn croqui_pelo_tracado_e_descontado() {
        let carimbo = "sha256:abc";
        // traçado: 602 px a 20 px/m
        let l = de_croqui(&leitura(MedidaCroqui::Tracado, Some(4)), "Croqui do local", carimbo, agora()).unwrap();
        let t = 602.0 / 20.0;
        assert_eq!((l.unidade, l.distribuicao.clone()), (Unidade::M, Distribuicao::Fixo { valor: t }));
        let p = proc_croqui(&l);
        assert_eq!((p.tracado_m, p.marcas, p.medida, p.carimbo.as_str(), p.croqui_titulo.as_str(), p.lido_em), (t, Some(4), MedidaCroqui::Tracado, carimbo, "Croqui do local", agora()));
        // descontado: T − e, uma subtração; a cópia guarda o traçado inteiro e a escolha
        let desc = MedidaCroqui::Descontado { entre_eixos_m: ENTRE_EIXOS_PADRAO_M, padrao: true };
        let l = de_croqui(&leitura(desc, Some(4)), "Croqui do local", carimbo, agora()).unwrap();
        assert_eq!(l.distribuicao, Distribuicao::Fixo { valor: t - ENTRE_EIXOS_PADRAO_M });
        assert_eq!(l.distribuicao, Distribuicao::Fixo { valor: 27.5 });
        let p = proc_croqui(&l);
        assert_eq!((p.tracado_m, p.marcas, p.medida, p.pontos.len()), (t, Some(4), desc, 2));
        assert_eq!(medida::distancia_da_copia(p).unwrap().distancia_m, 27.5, "a cópia refaz o mesmo número");
        // entre-eixos editado
        let ed = MedidaCroqui::Descontado { entre_eixos_m: 2.9, padrao: false };
        assert_eq!(de_croqui(&leitura(ed, Some(4)), "c", carimbo, agora()).unwrap().distribuicao, Distribuicao::Fixo { valor: t - 2.9 });
        // o que `medida` recusa: desconto sem 4 marcas, entre-eixos ≥ traçado, padrão com outro valor, sem escala
        let erro = |l: LeituraCroqui| de_croqui(&l, "c", carimbo, agora()).unwrap_err().to_string();
        assert!(erro(leitura(desc, Some(2))).starts_with("validation error: origem_invalida"));
        assert!(erro(leitura(MedidaCroqui::Descontado { entre_eixos_m: t, padrao: false }, Some(4))).starts_with("validation error: origem_invalida"));
        assert!(erro(leitura(MedidaCroqui::Descontado { entre_eixos_m: 2.9, padrao: true }, Some(4))).starts_with("validation error: origem_invalida"));
        let mut sem_escala = leitura(MedidaCroqui::Tracado, None);
        sem_escala.px_por_m = 0.0;
        assert!(erro(sem_escala).starts_with("validation error: origem_invalida"));
        // cota: marcas nulo, pelo traçado
        let mut cota = leitura(MedidaCroqui::Tracado, None);
        cota.objeto_tipo = TipoObjetoCroqui::Cota;
        assert_eq!(proc_croqui(&de_croqui(&cota, "c", carimbo, agora()).unwrap()).objeto_tipo, TipoObjetoCroqui::Cota);
    }

    #[test]
    fn biblioteca_copia_a_entrada_e_recusa_id_ausente() {
        let b: Biblioteca = fixture("biblioteca-forma.json");
        let e = &b.entradas[0];
        let l = de_biblioteca(&b, &e.id).unwrap();
        assert_eq!((l.unidade, &l.distribuicao), (e.unidade, &e.distribuicao));
        assert_eq!(l.procedencia, Procedencia::Biblioteca(ProcBiblioteca { versao: b.versao.clone(), entrada: e.clone() }));
        assert_eq!(de_biblioteca(&b, "nao_existe").unwrap_err().to_string(), "validation error: origem_invalida: entrada da biblioteca");
    }

    fn origem() -> CalculoDoc {
        fixture("calculo-forma.json")
    }

    #[test]
    fn calculo_copia_a_origem() {
        let o = origem();
        let l = de_calculo(&o, "v", 0, agora()).unwrap();
        assert_eq!((l.unidade, l.distribuicao.clone()), (Unidade::MS, Distribuicao::Encadeada));
        let Procedencia::Calculo(c) = &l.procedencia else { panic!() };
        let r = o.resultado.as_ref().unwrap();
        assert_eq!((c.calculo_id, c.titulo.as_str(), c.saida.as_str(), c.item, c.revisao), (o.id, o.titulo.as_str(), "v", 0, 7));
        assert_eq!((c.modelo_id.as_str(), c.modelo_versao, c.semente), (o.modelo_id.as_str(), 1, o.config.semente));
        assert_eq!(c.entradas, o.entradas);
        assert_eq!(c.resumo, r.cenarios[0].entradas);
        assert_eq!((&c.avisos, &c.ciencias, c.lido_em), (&r.avisos, &o.ciencias, agora()));
        // saída adimensional: unidade SI da grandeza
        assert_eq!(de_calculo(&o, "f", 0, agora()).unwrap().unidade, Unidade::Adim);
    }

    #[test]
    fn calculo_recusa() {
        let erro = |o: &CalculoDoc, saida: &str| de_calculo(o, saida, 0, agora()).unwrap_err().to_string();
        // sem resultado
        let mut sem = origem();
        sem.resultado = None;
        sem.estado = EstadoCalculo::Incompleto;
        assert_eq!(erro(&sem, "v"), "validation error: sem_resultado");
        let mut invalido = origem();
        invalido.estado = EstadoCalculo::Invalido;
        assert_eq!(erro(&invalido, "v"), "validation error: sem_resultado");
        // saída que o modelo não tem; item que o resultado não tem
        assert_eq!(erro(&origem(), "x"), "validation error: entrada_desconhecida: x");
        assert!(de_calculo(&origem(), "v", 1, agora()).unwrap_err().to_string().starts_with("validation error: entrada_desconhecida"));
        // aviso pericial sem ciência
        let mut pend = origem();
        pend.ciencias.remove(0);
        assert_eq!(erro(&pend, "v"), "validation error: ciencia: nao_conferida");
        pend.ciencias.clear();
        assert_eq!(erro(&pend, "v"), "validation error: ciencia: nao_conferida, grandeza_repetida");
        // aviso pericial que veio da origem da origem não pede ciência aqui
        let mut neto = origem();
        let mut a = avisos::aviso_da_entrada(codigo::SEM_INCERTEZA, "d", 0);
        a.origem = Some("Neto".into());
        neto.resultado.as_mut().unwrap().avisos.push(a);
        assert!(de_calculo(&neto, "v", 0, agora()).is_ok());
        // esquema mais novo
        let mut futuro = origem();
        futuro.esquema = ESQUEMA + 1;
        assert_eq!(erro(&futuro, "v"), format!("validation error: esquema: {}", ESQUEMA + 1));
    }

    /// A origem já tem `niveis` cálculos encadeados abaixo dela (a fixture tem 1: o `v_f`).
    fn com_niveis(niveis: u32) -> CalculoDoc {
        let mut o = origem();
        let vf = o.entradas.iter().position(|e| e.chave == "v_f").unwrap();
        for _ in 1..niveis {
            let mut copia = o.entradas[vf].clone();
            let Procedencia::Calculo(c) = &mut copia.procedencia else { panic!() };
            c.entradas = o.entradas.clone();
            o.entradas[vf] = copia;
        }
        o
    }

    #[test]
    fn calculo_profundidade() {
        assert_eq!(arvore(&origem().entradas).0, 1);
        assert_eq!(arvore(&com_niveis(3).entradas).0, 3);
        // a origem com 3 níveis abaixo dá 4 abaixo de quem lê: o limite
        assert!(de_calculo(&com_niveis(3), "v", 0, agora()).is_ok());
        assert_eq!(de_calculo(&com_niveis(4), "v", 0, agora()).unwrap_err().to_string(), "validation error: encadeamento");
        // entradas demais na árvore
        let mut larga = origem();
        let vf = larga.entradas.iter().position(|e| e.chave == "v_f").unwrap();
        let Procedencia::Calculo(c) = &mut larga.entradas[vf].procedencia else { panic!() };
        let mais = c.entradas[0].clone();
        c.entradas.resize(ENTRADAS_MAX, mais);
        assert_eq!(de_calculo(&larga, "v", 0, agora()).unwrap_err().to_string(), "validation error: encadeamento");
    }

    #[test]
    fn medidas_de_video_na_lista() {
        let m = resumo_da_velocidade(&velocidade());
        let medidas: serde_json::Value = fixture("medidas-forma.json");
        let esperado: MedidaVideo = serde_json::from_value(medidas["video"][0].clone()).unwrap();
        assert_eq!(m, esperado);
        let d = resumo_da_distancia(&distancia());
        assert_eq!(d, serde_json::from_value::<MedidaVideo>(medidas["video"][1].clone()).unwrap());
        // casas da unidade, sem intervalo
        let sem = resumo_da_velocidade(&VideoSpeedCalculation { velocity_kmh: 68.04, ci_low: None, ci_high: None, ..velocidade() });
        assert_eq!((sem.resumo.as_str(), sem.tem_intervalo), ("68,0 km/h", false));
        let d = resumo_da_distancia(&VideoDistanceMeasurement { distance_m: 27.93542536231921, mc_p2_5_m: None, ..distancia() });
        assert_eq!((d.resumo.as_str(), d.tem_intervalo), ("27,94 m", false));
        // a data em −03:00, qualquer que seja o fuso da máquina
        let tarde = resumo_da_velocidade(&VideoSpeedCalculation { created_at: Utc.with_ymd_and_hms(2026, 11, 26, 2, 5, 0).unwrap(), ..velocidade() });
        assert_eq!(tarde.rotulo, "Velocidade · 25/11/2026 23:05");
    }

    #[test]
    fn saidas_do_calculo() {
        let o = origem();
        let s = saidas_de(&o);
        let medidas: serde_json::Value = fixture("medidas-forma.json");
        let esperado: SaidaDeCalculo = serde_json::from_value(medidas["calculos"][0].clone()).unwrap();
        assert_eq!(s.len(), 2);
        assert_eq!((s[0].saida.as_str(), s[0].resumo.as_str(), s[0].grandeza, s[0].rotulo.as_str()), ("v", "91,0 km/h · 84,9–97,1", Grandeza::Velocidade, esperado.rotulo.as_str()));
        assert_eq!(s[0].resumo, calculo::destaque(o.resultado.as_ref().unwrap(), &modelos::achar(&o.modelo_id, 1).unwrap().descricao()).unwrap());
        assert_eq!((s[1].saida.as_str(), s[1].resumo.as_str(), s[1].grandeza), ("f", "0,730 · 0,682–0,777", Grandeza::Coeficiente));
        assert!(s.iter().all(|x| x.calculo_id == o.id && x.titulo == o.titulo));
        // sem incerteza: só o central
        let mut fixo = o.clone();
        fixo.resultado.as_mut().unwrap().cenarios[0].saidas[0].desvio.v = 0.0;
        assert_eq!(saidas_de(&fixo)[0].resumo, "91,0 km/h");
        // sem resultado ou com modelo desconhecido: nada
        let mut sem = o.clone();
        sem.resultado = None;
        assert!(saidas_de(&sem).is_empty());
        let mut outro = o;
        outro.modelo_id = "nao_existe".into();
        assert!(saidas_de(&outro).is_empty());
    }
}
