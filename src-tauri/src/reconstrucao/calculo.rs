//! Do documento ao resultado: valida as entradas contra o modelo, monta o problema do motor, e transforma o
//! resultado bruto (SI) no `ResultadoCalculo` (unidades de exibição, textos pt-BR, avisos, conclusão).
//! `calcular` = `validar` → `preparar` → `motor::resolver` → `montar`. Contrato, (c). Dono: C1.
//! Já vêm prontas da emenda da abertura (a persistência e a tela dependem delas no primeiro dia) e não mudam:
//! `incerteza_da_entrada`, `cenario_base`, `saida_principal`, `destaque`, `ciente`, `pendentes`,
//! `ciencias_que_ficam` e `fora_da_biblioteca`.

use chrono::{DateTime, Utc};

use crate::error::Result;
use crate::models::reconstrucao::{
    Aviso, Biblioteca, Cenario, Ciencia, ConfigCalculo, DescricaoModelo, Distribuicao, EntradaVinculada, EstadoCalculo, Nivel, OrigemIncerteza,
    PapelSaida, Procedencia, ResultadoCalculo, ResultadoCenario, ResultadoSaida, Versoes,
};

use super::avisos::{self, codigo};
use super::formato;
use super::grandeza;
use super::medida;
use super::modelo::FaixaBiblioteca;
use super::motor::{Bruto, Problema};

/// Chave do cenário que é o cálculo como está (`cenarios[0]`).
pub const CENARIO_BASE: &str = "base";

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

/// De onde vem a incerteza de uma entrada válida (contrato, (c) regra das procedências).
pub fn incerteza_da_entrada(e: &EntradaVinculada) -> OrigemIncerteza {
    let fixa = matches!(e.distribuicao, Distribuicao::Fixo { .. });
    let da_fonte = match &e.procedencia {
        Procedencia::Padrao => return OrigemIncerteza::Nenhuma,
        Procedencia::Calculo(_) => true,
        // a distribuição da cópia; outra por cima do centro fixo da entrada é do perito
        Procedencia::Biblioteca(b) => e.distribuicao == b.entrada.distribuicao,
        // a normal do intervalo gravado; sem intervalo útil, o que houver é do perito
        Procedencia::Video(v) => e.distribuicao == medida::distribuicao_do_video(v),
        Procedencia::Informado(_) | Procedencia::Croqui(_) => false,
    };
    match (fixa, da_fonte) {
        (true, _) => OrigemIncerteza::Nenhuma,
        (false, true) => OrigemIncerteza::DaFonte,
        (false, false) => OrigemIncerteza::Informada,
    }
}

/// O cenário "base" do resultado.
pub fn cenario_base(r: &ResultadoCalculo) -> Option<&ResultadoCenario> {
    r.cenarios.iter().find(|c| c.chave == CENARIO_BASE)
}

/// A saída principal do cenário: a primeira de papel `principal` na descrição, item 0.
pub fn saida_principal<'a>(c: &'a ResultadoCenario, modelo: &DescricaoModelo) -> Option<&'a ResultadoSaida> {
    let d = modelo.saidas.iter().find(|s| s.papel == PapelSaida::Principal)?;
    c.saidas.iter().find(|s| s.chave == d.chave && s.item == 0)
}

/// Resumo da linha da lista: "113,2 km/h · 104,1–122,3" (central e intervalo de 95 % da saída principal do
/// cenário base); sem incerteza, só "113,2 km/h". `None` sem saída principal.
pub fn destaque(r: &ResultadoCalculo, modelo: &DescricaoModelo) -> Option<String> {
    let s = saida_principal(cenario_base(r)?, modelo)?;
    let central = formato::com_unidade(&s.central.t, s.unidade);
    Some(if s.desvio.v > 0.0 { format!("{central} · {}", formato::faixa_curta(&s.percentis.p2_5.t, &s.percentis.p97_5.t)) } else { central })
}

/// A ciência cobre o aviso: mesmo código, mesma entrada (chave e item) e, se o aviso conta alguma coisa (`n`),
/// a contagem não passa da que o perito viu.
fn cobre(c: &Ciencia, a: &Aviso) -> bool {
    c.codigo == a.codigo && c.chave == a.chave && c.item == a.item && a.n.is_none_or(|n| c.n.is_some_and(|visto| visto >= n))
}

/// O aviso tem ciência. Aviso que veio de um cálculo de origem (`origem`) não pede ciência aqui: a de lá veio na cópia.
pub fn ciente(a: &Aviso, ciencias: &[Ciencia]) -> bool {
    a.origem.is_some() || ciencias.iter().any(|c| cobre(c, a))
}

fn pede_ciencia(a: &Aviso) -> bool {
    a.nivel == Nivel::Pericial && a.origem.is_none()
}

/// Avisos periciais do resultado sem ciência (um por aviso: por código e por entrada).
pub fn pendentes(r: &ResultadoCalculo, ciencias: &[Ciencia]) -> u32 {
    r.avisos.iter().filter(|a| pede_ciencia(a) && !ciente(a, ciencias)).count() as u32
}

/// As ciências que ficam numa gravação: as do pedido que cobrem algum aviso pericial de `avisos` (os do
/// resultado novo e os de estado), sem repetir; com `avisos = None` (cálculo sem resultado: não há contra o que
/// conferir) ficam todas as do pedido. A que já estava gravada igual guarda o `ciente_em` dela; a nova é
/// carimbada com `agora` (o `ciente_em` que veio no pedido é ignorado).
pub fn ciencias_que_ficam(pedido: &[Ciencia], gravadas: &[Ciencia], avisos: Option<&[Aviso]>, agora: DateTime<Utc>) -> Vec<Ciencia> {
    let mesma = |a: &Ciencia, b: &Ciencia| a.codigo == b.codigo && a.chave == b.chave && a.item == b.item && a.n == b.n;
    let mut ficam: Vec<Ciencia> = Vec::new();
    for c in pedido {
        let cobre_algum = avisos.is_none_or(|avisos| avisos.iter().any(|a| pede_ciencia(a) && cobre(c, a)));
        if !cobre_algum || ficam.iter().any(|f| mesma(f, c)) {
            continue;
        }
        let ciente_em = gravadas.iter().find(|g| mesma(g, c)).map_or_else(|| agora.to_rfc3339_opts(chrono::SecondsFormat::Secs, true), |g| g.ciente_em.clone());
        ficam.push(Ciencia { ciente_em, ..c.clone() })
    }
    ficam
}

/// Aviso de tela `fora_da_biblioteca` (de estado: não entra no resultado gravado nem no PDF): entrada de topo
/// informada pelo perito cujo valor central, em SI, cai fora da envoltória das faixas (`biblioteca::faixas_de`)
/// das grandezas de biblioteca que abastecem a entrada. Sem faixa para a entrada, nada.
pub fn fora_da_biblioteca(entradas: &[EntradaVinculada], r: &ResultadoCalculo, modelo: &DescricaoModelo, faixas: &[FaixaBiblioteca]) -> Vec<Aviso> {
    let Some(base) = cenario_base(r) else { return Vec::new() };
    let mut avisos = Vec::new();
    for e in entradas {
        let (Procedencia::Informado(_), Some(d)) = (&e.procedencia, modelo.entradas.iter().find(|d| d.chave == e.chave)) else { continue };
        let Some(resumo) = base.entradas.iter().find(|x| x.chave == e.chave && x.item == e.item) else { continue };
        let mut envoltoria: Option<(f64, f64)> = None;
        for f in faixas.iter().filter(|f| d.biblioteca.contains(&f.grandeza)) {
            envoltoria = Some(envoltoria.map_or((f.min, f.max), |(a, b)| (if f.min < a { f.min } else { a }, if f.max > b { f.max } else { b })));
        }
        let central = grandeza::para_si(resumo.unidade, resumo.central.v);
        if envoltoria.is_some_and(|(min, max)| central < min || central > max) {
            avisos.push(avisos::aviso_da_entrada(codigo::FORA_DA_BIBLIOTECA, &e.chave, e.item));
        }
    }
    avisos
}

#[cfg(test)]
mod testes_da_emenda {
    use super::*;
    use crate::models::reconstrucao::{CalculoDoc, EntradaLida, Unidade};
    use crate::reconstrucao::modelos;
    use chrono::TimeZone;
    use std::path::Path;

    fn fixture<T: serde::de::DeserializeOwned>(nome: &str) -> T {
        let p = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/reconstrucao").join(nome);
        serde_json::from_str(&std::fs::read_to_string(p).unwrap()).unwrap()
    }

    fn doc() -> CalculoDoc {
        fixture("calculo-forma.json")
    }

    fn modelo() -> DescricaoModelo {
        modelos::achar(modelos::frenagem::ID, 1).unwrap().descricao()
    }

    /// Cada linha da tabela das procedências (contrato, (c)).
    #[test]
    fn origem_da_incerteza_por_procedencia() {
        use OrigemIncerteza::{DaFonte, Informada, Nenhuma};
        let d = doc();
        let de = |chave: &str| d.entradas.iter().find(|e| e.chave == chave).unwrap().clone();
        // documento: croqui com ± do perito; biblioteca com a faixa da fonte; padrão; informado; outro cálculo
        for (chave, esperado) in [("d", Informada), ("mu", DaFonte), ("eta", Nenhuma), ("theta", Informada), ("v_f", DaFonte), ("g", Nenhuma)] {
            assert_eq!(incerteza_da_entrada(&de(chave)), esperado, "{chave}");
        }
        let fixo = |valor: f64| Distribuicao::Fixo { valor };
        // croqui e informado fixos: nenhuma
        assert_eq!(incerteza_da_entrada(&EntradaVinculada { distribuicao: fixo(27.5), ..de("d") }), Nenhuma);
        assert_eq!(incerteza_da_entrada(&EntradaVinculada { distribuicao: fixo(-2.0), ..de("theta") }), Nenhuma);
        // biblioteca de valor fixo: nenhuma; com a incerteza do perito por cima do centro fixo: informada
        let mut mu = de("mu");
        let Procedencia::Biblioteca(b) = &mut mu.procedencia else { panic!() };
        b.entrada.distribuicao = fixo(0.8);
        mu.distribuicao = fixo(0.8);
        assert_eq!(incerteza_da_entrada(&mu), Nenhuma);
        mu.distribuicao = Distribuicao::Uniforme { min: 0.75, max: 0.85 };
        assert_eq!(incerteza_da_entrada(&mu), Informada);
        // vídeo: com intervalo útil é da fonte; sem intervalo, fixo ou a incerteza do perito
        let lidas: Vec<EntradaLida> = fixture("lidas-forma.json");
        let video: Vec<&EntradaLida> = lidas.iter().filter(|l| matches!(l.procedencia, Procedencia::Video(_))).collect();
        let entrada = |l: &EntradaLida, distribuicao: Distribuicao| EntradaVinculada {
            chave: "v_f".into(),
            item: 0,
            unidade: Unidade::KmH,
            distribuicao,
            procedencia: l.procedencia.clone(),
        };
        let com = video.iter().find(|l| matches!(&l.procedencia, Procedencia::Video(v) if v.intervalo.is_some())).unwrap();
        let sem = video.iter().find(|l| matches!(&l.procedencia, Procedencia::Video(v) if v.intervalo.is_none())).unwrap();
        assert_eq!(incerteza_da_entrada(&entrada(com, com.distribuicao.clone())), DaFonte);
        assert_eq!(incerteza_da_entrada(&entrada(sem, sem.distribuicao.clone())), Nenhuma);
        assert_eq!(incerteza_da_entrada(&entrada(sem, Distribuicao::Normal { media: 68.0, desvio: 2.0, min: None, max: None })), Informada);
    }

    #[test]
    fn destaque_da_lista() {
        let (d, m) = (doc(), modelo());
        let r = d.resultado.as_ref().unwrap();
        assert_eq!(destaque(r, &m).as_deref(), Some("91,0 km/h · 84,9–97,1"));
        // sem incerteza: só o central
        let mut fixo = r.clone();
        fixo.cenarios[0].saidas[0].desvio.v = 0.0;
        assert_eq!(destaque(&fixo, &m).as_deref(), Some("91,0 km/h"));
        // faixa com negativo não usa travessão
        let mut negativo = r.clone();
        negativo.cenarios[0].saidas[0].percentis.p2_5.t = "−5,1".into();
        assert_eq!(destaque(&negativo, &m).as_deref(), Some("91,0 km/h · −5,1 a 97,1"));
        // sem cenário base, ou sem a saída principal no resultado
        let mut sem = r.clone();
        sem.cenarios[0].chave = "limite".into();
        assert_eq!(destaque(&sem, &m), None);
        let mut sem = r.clone();
        sem.cenarios[0].saidas.remove(0);
        assert_eq!(destaque(&sem, &m), None);
        assert_eq!(saida_principal(cenario_base(r).unwrap(), &m).map(|s| s.chave.as_str()), Some("v"));
    }

    fn ciencia(codigo: &str, chave: Option<&str>, n: Option<u64>) -> Ciencia {
        Ciencia { codigo: codigo.into(), chave: chave.map(str::to_string), item: chave.map(|_| 0), n, ciente_em: String::new() }
    }

    /// O defeito que a crítica apontou: "Ciente" dado numa entrada não vale para outra entrada do mesmo código, e
    /// o dado para 3 falhas não vale para 40 000.
    #[test]
    fn ciencia_vale_por_aviso() {
        let d = doc();
        let mut r = d.resultado.clone().unwrap();
        assert_eq!(pendentes(&r, &d.ciencias), 0);
        assert_eq!(pendentes(&r, &[]), 2, "nao_conferida e grandeza_repetida, as duas em mu");
        assert_eq!(pendentes(&r, &d.ciencias[..1]), 1);
        // ressalva e aviso não pedem ciência; aviso que veio da origem também não
        assert!(r.avisos.iter().any(|a| a.nivel == Nivel::Ressalva) && r.avisos.iter().any(|a| a.origem.is_some()));
        let mut da_origem = avisos::aviso_da_entrada(codigo::SEM_INCERTEZA, "d", 0);
        da_origem.origem = Some("Arrasto depois do impacto".into());
        r.avisos.push(da_origem.clone());
        assert_eq!(pendentes(&r, &d.ciencias), 0);
        assert!(ciente(&da_origem, &[]));
        // sem_incerteza na marca, com ciência; depois o atrito também fica fixo: o aviso novo nasce pendente
        r.avisos.push(avisos::aviso_da_entrada(codigo::SEM_INCERTEZA, "d", 0));
        let mut cs = d.ciencias.clone();
        cs.push(ciencia(codigo::SEM_INCERTEZA, Some("d"), None));
        assert_eq!(pendentes(&r, &cs), 0);
        r.avisos.push(avisos::aviso_da_entrada(codigo::SEM_INCERTEZA, "mu", 0));
        assert_eq!(pendentes(&r, &cs), 1);
        // ciência sem entrada não cobre aviso de entrada, nem o contrário
        assert!(!ciente(&avisos::aviso_da_entrada(codigo::SEM_INCERTEZA, "g", 0), &[ciencia(codigo::SEM_INCERTEZA, None, None)]));
        assert!(!ciente(&avisos::aviso(codigo::SIMULACOES_FORA_DO_DOMINIO), &[ciencia(codigo::SIMULACOES_FORA_DO_DOMINIO, Some("d"), None)]));
        // contagem: ciente de 3 falhas cobre 3 e 2, não 40 000; ciência sem contagem não cobre aviso com contagem
        let falhas = |n: u64| Aviso { n: Some(n), ..avisos::aviso(codigo::SIMULACOES_FORA_DO_DOMINIO) };
        let viu3 = [ciencia(codigo::SIMULACOES_FORA_DO_DOMINIO, None, Some(3))];
        assert!(ciente(&falhas(3), &viu3) && ciente(&falhas(2), &viu3) && !ciente(&falhas(40_000), &viu3));
        assert!(!ciente(&falhas(3), &[ciencia(codigo::SIMULACOES_FORA_DO_DOMINIO, None, None)]));
    }

    #[test]
    fn ciencias_de_uma_gravacao() {
        let d = doc();
        let r = d.resultado.as_ref().unwrap();
        let agora = Utc.with_ymd_and_hms(2026, 11, 26, 9, 0, 0).unwrap();
        // as gravadas ficam com a data delas
        assert_eq!(ciencias_que_ficam(&d.ciencias, &d.ciencias, Some(&r.avisos), agora), d.ciencias);
        // ciência nova: carimbada agora, seja o que for que o pedido trouxe
        let mut pedido = d.ciencias.clone();
        pedido[0].ciente_em = String::new();
        pedido[1].ciente_em = "1999-01-01T00:00:00Z".into();
        let ficam = ciencias_que_ficam(&pedido, &d.ciencias[..1], Some(&r.avisos), agora);
        assert_eq!((ficam[0].ciente_em.as_str(), ficam[1].ciente_em.as_str()), ("2026-11-25T14:31:00Z", "2026-11-26T09:00:00Z"));
        // aviso sumiu do resultado: a ciência cai; repetida entra uma vez; a de código que não é pericial cai
        let so_um: Vec<Aviso> = r.avisos.iter().filter(|a| a.codigo != codigo::GRANDEZA_REPETIDA).cloned().collect();
        let mut pedido = d.ciencias.clone();
        pedido.push(d.ciencias[0].clone());
        pedido.push(ciencia(codigo::ENTRADAS_INDEPENDENTES, None, None));
        let ficam = ciencias_que_ficam(&pedido, &d.ciencias, Some(&so_um), agora);
        assert_eq!(ficam, d.ciencias[..1]);
        // sem resultado não há contra o que conferir: ficam todas, sem repetir, a nova com o carimbo
        let ficam = ciencias_que_ficam(&pedido, &d.ciencias, None, agora);
        assert_eq!(ficam.len(), 3);
        assert_eq!((&ficam[..2], ficam[2].codigo.as_str(), ficam[2].ciente_em.as_str()), (&d.ciencias[..], codigo::ENTRADAS_INDEPENDENTES, "2026-11-26T09:00:00Z"));
        // aviso de estado (origem alterada) também segura a ciência dele
        let estado = [avisos::aviso_da_entrada(codigo::ORIGEM_DESATUALIZADA, "d", 0)];
        let c = ciencia(codigo::ORIGEM_DESATUALIZADA, Some("d"), None);
        assert_eq!(ciencias_que_ficam(&[c.clone()], &[], Some(&estado), agora).len(), 1);
        assert!(ciencias_que_ficam(&[c], &[], Some(&r.avisos), agora).is_empty());
    }

    #[test]
    fn valor_fora_das_faixas_da_biblioteca() {
        let (mut d, m) = (doc(), modelo());
        let faixa = |min: f64, max: f64| vec![FaixaBiblioteca { grandeza: modelos::frenagem::BIB_ATRITO.into(), min, max }];
        let r = d.resultado.clone().unwrap();
        // μ veio da biblioteca: a regra só olha o que o perito informou
        assert!(fora_da_biblioteca(&d.entradas, &r, &m, &faixa(0.1, 0.2)).is_empty());
        let mu = d.entradas.iter_mut().find(|e| e.chave == "mu").unwrap();
        mu.procedencia = Procedencia::Informado(crate::models::reconstrucao::ProcInformado { fonte: "ensaio".into() });
        // central 0,75: fora de [0,8; 0,9] e de [0,5; 0,7]; dentro de [0,7; 0,8] e nas pontas
        for (min, max, fora) in [(0.8, 0.9, true), (0.5, 0.7, true), (0.7, 0.8, false), (0.75, 0.9, false), (0.5, 0.75, false)] {
            let a = fora_da_biblioteca(&d.entradas, &r, &m, &faixa(min, max));
            assert_eq!(a.len(), usize::from(fora), "{min} {max}");
            if fora {
                assert_eq!((a[0].codigo.as_str(), a[0].nivel, a[0].chave.as_deref()), (codigo::FORA_DA_BIBLIOTECA, Nivel::Aviso, Some("mu")));
            }
        }
        // sem faixa para a grandeza, ou faixa de outra grandeza: nada
        assert!(fora_da_biblioteca(&d.entradas, &r, &m, &[]).is_empty());
        let outra = vec![FaixaBiblioteca { grandeza: "arrasto_capotamento".into(), min: 0.1, max: 0.2 }];
        assert!(fora_da_biblioteca(&d.entradas, &r, &m, &outra).is_empty());
        // θ informado não tem grandeza de biblioteca: nunca avisa
        assert!(m.entradas.iter().find(|e| e.chave == "theta").unwrap().biblioteca.is_empty());
    }
}
