//! Tabela `reconstrucao_calculos` (migration 028). As colunas `*_json` são (de)serializadas para os tipos de
//! `models::reconstrucao`; a lista sai só das colunas estruturadas. Contrato, (g). Dono: P1.

use chrono::{DateTime, SecondsFormat, Utc};
use rusqlite::{params, Connection, OptionalExtension, Row};
use serde::de::DeserializeOwned;
use uuid::Uuid;

use crate::error::{Result, SicroError};
use crate::models::reconstrucao::{CalculoDoc, EstadoCalculo, ResumoCalculo, ESQUEMA};
use crate::reconstrucao::avisos::{self, codigo};

/// O que a linha guarda além do documento: o que a lista mostra.
#[derive(Debug, Clone, PartialEq)]
pub struct Indice {
    pub pergunta: String,
    pub destaque: Option<String>,
    pub pendentes: u32,
}

const COLUNAS: &str = "id, occurrence_id, esquema, revisao, titulo, modelo_id, modelo_versao, pergunta, estado, destaque, pendentes, n, \
                       semente, entradas_json, cenarios_json, config_json, ciencias_json, resultado_json, problemas_json, versoes_json, \
                       autor_json, criado_em, atualizado_em";

/// Data na coluna: largura fixa (nanossegundos, "Z"), para a ordem do texto ser a do tempo e a ida e volta exata.
fn data(d: &DateTime<Utc>) -> String {
    d.to_rfc3339_opts(SecondsFormat::Nanos, true)
}

fn estado_texto(e: EstadoCalculo) -> &'static str {
    match e {
        EstadoCalculo::Incompleto => "incompleto",
        EstadoCalculo::Calculado => "calculado",
        EstadoCalculo::Invalido => "invalido",
    }
}

fn conversao(e: impl std::error::Error + Send + Sync + 'static) -> rusqlite::Error {
    rusqlite::Error::FromSqlConversionFailure(0, rusqlite::types::Type::Text, Box::new(e))
}

fn estado_de(s: &str) -> rusqlite::Result<EstadoCalculo> {
    match s {
        "incompleto" => Ok(EstadoCalculo::Incompleto),
        "calculado" => Ok(EstadoCalculo::Calculado),
        "invalido" => Ok(EstadoCalculo::Invalido),
        _ => Err(conversao(SicroError::Database(format!("estado desconhecido: {s}")))),
    }
}

fn uuid_de(row: &Row<'_>, col: &str) -> rusqlite::Result<Uuid> {
    Uuid::parse_str(&row.get::<_, String>(col)?).map_err(conversao)
}

fn data_de(row: &Row<'_>, col: &str) -> rusqlite::Result<DateTime<Utc>> {
    DateTime::parse_from_rfc3339(&row.get::<_, String>(col)?).map(|d| d.with_timezone(&Utc)).map_err(conversao)
}

fn json<T: serde::Serialize>(v: &T) -> Result<String> {
    Ok(serde_json::to_string(v)?)
}

fn de_json<T: DeserializeOwned>(s: &str) -> Result<T> {
    Ok(serde_json::from_str(s)?)
}

fn semente_sql(s: u64) -> Result<i64> {
    i64::try_from(s).map_err(|_| avisos::erro(codigo::CONFIG_INVALIDA, "semente"))
}

/// Grava um cálculo novo.
pub fn inserir(conn: &Connection, doc: &CalculoDoc, indice: &Indice) -> Result<()> {
    conn.execute(
        &format!("INSERT INTO reconstrucao_calculos ({COLUNAS}) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16, ?17, ?18, ?19, ?20, ?21, ?22, ?23)"),
        params![
            doc.id.to_string(),
            doc.occurrence_id.to_string(),
            doc.esquema,
            doc.revisao,
            doc.titulo,
            doc.modelo_id,
            doc.modelo_versao,
            indice.pergunta,
            estado_texto(doc.estado),
            indice.destaque,
            indice.pendentes,
            doc.config.n,
            semente_sql(doc.config.semente)?,
            json(&doc.entradas)?,
            json(&doc.cenarios)?,
            json(&doc.config)?,
            json(&doc.ciencias)?,
            doc.resultado.as_ref().map(json).transpose()?,
            json(&doc.problemas)?,
            json(&doc.versoes)?,
            json(&doc.autor)?,
            data(&doc.criado_em),
            data(&doc.atualizado_em),
        ],
    )?;
    Ok(())
}

/// Regrava o cálculo se a revisão gravada for `revisao_lida`; `false` = outra gravação chegou antes.
/// `indice.pergunta` vazia mantém a gravada (modelo que este programa não conhece).
pub fn atualizar(conn: &Connection, doc: &CalculoDoc, indice: &Indice, revisao_lida: u32) -> Result<bool> {
    let n = conn.execute(
        "UPDATE reconstrucao_calculos SET esquema = ?3, revisao = ?4, titulo = ?5, modelo_id = ?6, modelo_versao = ?7,
             pergunta = COALESCE(NULLIF(?8, ''), pergunta), estado = ?9, destaque = ?10, pendentes = ?11, n = ?12, semente = ?13,
             entradas_json = ?14, cenarios_json = ?15, config_json = ?16, ciencias_json = ?17, resultado_json = ?18,
             problemas_json = ?19, versoes_json = ?20, autor_json = ?21, criado_em = ?22, atualizado_em = ?23
         WHERE id = ?1 AND occurrence_id = ?2 AND revisao = ?24",
        params![
            doc.id.to_string(),
            doc.occurrence_id.to_string(),
            doc.esquema,
            doc.revisao,
            doc.titulo,
            doc.modelo_id,
            doc.modelo_versao,
            indice.pergunta,
            estado_texto(doc.estado),
            indice.destaque,
            indice.pendentes,
            doc.config.n,
            semente_sql(doc.config.semente)?,
            json(&doc.entradas)?,
            json(&doc.cenarios)?,
            json(&doc.config)?,
            json(&doc.ciencias)?,
            doc.resultado.as_ref().map(json).transpose()?,
            json(&doc.problemas)?,
            json(&doc.versoes)?,
            json(&doc.autor)?,
            data(&doc.criado_em),
            data(&doc.atualizado_em),
            revisao_lida,
        ],
    )?;
    Ok(n == 1)
}

/// Colunas da linha, sem abrir o JSON (o esquema é conferido antes).
struct Linha {
    id: Uuid,
    occurrence_id: Uuid,
    esquema: u32,
    revisao: u32,
    titulo: String,
    modelo_id: String,
    modelo_versao: u32,
    estado: EstadoCalculo,
    entradas: String,
    cenarios: String,
    config: String,
    ciencias: String,
    resultado: Option<String>,
    problemas: String,
    versoes: String,
    autor: String,
    criado_em: DateTime<Utc>,
    atualizado_em: DateTime<Utc>,
}

fn linha(row: &Row<'_>) -> rusqlite::Result<Linha> {
    Ok(Linha {
        id: uuid_de(row, "id")?,
        occurrence_id: uuid_de(row, "occurrence_id")?,
        esquema: row.get("esquema")?,
        revisao: row.get("revisao")?,
        titulo: row.get("titulo")?,
        modelo_id: row.get("modelo_id")?,
        modelo_versao: row.get("modelo_versao")?,
        estado: estado_de(&row.get::<_, String>("estado")?)?,
        entradas: row.get("entradas_json")?,
        cenarios: row.get("cenarios_json")?,
        config: row.get("config_json")?,
        ciencias: row.get("ciencias_json")?,
        resultado: row.get("resultado_json")?,
        problemas: row.get("problemas_json")?,
        versoes: row.get("versoes_json")?,
        autor: row.get("autor_json")?,
        criado_em: data_de(row, "criado_em")?,
        atualizado_em: data_de(row, "atualizado_em")?,
    })
}

/// O documento inteiro. Erro `esquema` se a linha pede leitor mais novo.
pub fn achar(conn: &Connection, occurrence_id: &Uuid, id: &Uuid) -> Result<Option<CalculoDoc>> {
    let esquema: Option<u32> = conn
        .query_row(
            "SELECT esquema FROM reconstrucao_calculos WHERE id = ?1 AND occurrence_id = ?2",
            params![id.to_string(), occurrence_id.to_string()],
            |r| r.get(0),
        )
        .optional()?;
    match esquema {
        None => return Ok(None),
        Some(e) if e > ESQUEMA => return Err(avisos::erro(codigo::ESQUEMA, &e.to_string())),
        Some(_) => {}
    }
    let l = conn.query_row(
        &format!("SELECT {COLUNAS} FROM reconstrucao_calculos WHERE id = ?1 AND occurrence_id = ?2"),
        params![id.to_string(), occurrence_id.to_string()],
        linha,
    )?;
    Ok(Some(CalculoDoc {
        esquema: l.esquema,
        id: l.id,
        occurrence_id: l.occurrence_id,
        revisao: l.revisao,
        titulo: l.titulo,
        modelo_id: l.modelo_id,
        modelo_versao: l.modelo_versao,
        entradas: de_json(&l.entradas)?,
        cenarios: de_json(&l.cenarios)?,
        config: de_json(&l.config)?,
        ciencias: de_json(&l.ciencias)?,
        estado: l.estado,
        resultado: l.resultado.as_deref().map(de_json).transpose()?,
        problemas: de_json(&l.problemas)?,
        versoes: de_json(&l.versoes)?,
        autor: de_json(&l.autor)?,
        criado_em: l.criado_em,
        atualizado_em: l.atualizado_em,
    }))
}

/// Linhas do caso, da mais recente para a mais antiga, sem abrir o JSON.
pub fn listar(conn: &Connection, occurrence_id: &Uuid) -> Result<Vec<ResumoCalculo>> {
    let mut stmt = conn.prepare(
        "SELECT id, titulo, modelo_id, modelo_versao, pergunta, estado, destaque, pendentes, esquema, atualizado_em
         FROM reconstrucao_calculos WHERE occurrence_id = ?1 ORDER BY atualizado_em DESC, id",
    )?;
    let linhas = stmt
        .query_map([occurrence_id.to_string()], |row| {
            let esquema: u32 = row.get("esquema")?;
            Ok(ResumoCalculo {
                id: uuid_de(row, "id")?,
                titulo: row.get("titulo")?,
                modelo_id: row.get("modelo_id")?,
                modelo_versao: row.get("modelo_versao")?,
                pergunta: row.get("pergunta")?,
                estado: estado_de(&row.get::<_, String>("estado")?)?,
                destaque: row.get("destaque")?,
                pendentes: row.get("pendentes")?,
                esquema,
                legivel: esquema <= ESQUEMA,
                atualizado_em: data_de(row, "atualizado_em")?,
            })
        })?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    Ok(linhas)
}

/// Apaga; `false` se não havia.
pub fn excluir(conn: &Connection, occurrence_id: &Uuid, id: &Uuid) -> Result<bool> {
    let n = conn.execute(
        "DELETE FROM reconstrucao_calculos WHERE id = ?1 AND occurrence_id = ?2",
        params![id.to_string(), occurrence_id.to_string()],
    )?;
    Ok(n > 0)
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::database::migrations::run_migrations;
    use crate::models::reconstrucao::ResumoCalculo;
    use std::path::Path;

    fn fixture() -> CalculoDoc {
        let p = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/reconstrucao/calculo-forma.json");
        serde_json::from_str(&std::fs::read_to_string(p).unwrap()).unwrap()
    }

    fn banco_com(occs: &[Uuid]) -> Connection {
        let mut conn = Connection::open_in_memory().unwrap();
        conn.execute_batch("PRAGMA foreign_keys = ON;").unwrap();
        run_migrations(&mut conn).unwrap();
        for o in occs {
            conn.execute("INSERT INTO occurrences (id, created_at, updated_at) VALUES (?1, 'x', 'x')", [o.to_string()]).unwrap();
        }
        conn
    }

    fn indice() -> Indice {
        Indice { pergunta: "velocidade".into(), destaque: Some("91,0 km/h · 84,9–97,1".into()), pendentes: 0 }
    }

    /// Linha escrita à mão por um programa mais novo: só as colunas e JSON que este não lê.
    fn linha_futura(conn: &Connection, occ: &Uuid, id: &Uuid, esquema: u32) {
        conn.execute(
            "INSERT INTO reconstrucao_calculos
             (id, occurrence_id, esquema, titulo, modelo_id, modelo_versao, pergunta, estado, n, semente, entradas_json, config_json,
              versoes_json, autor_json, criado_em, atualizado_em)
             VALUES (?1, ?2, ?3, 'Evitabilidade', 'evitabilidade', 1, 'evitabilidade', 'calculado', 200000, 1, '[{\"novo\": true}]',
                     '{\"n\": 200000, \"semente\": 1, \"futuro\": {}}', '{\"sicro\": \"9.0.0\", \"motor\": 2, \"biblioteca\": \"2030.1\"}',
                     '{\"nome\": \"Fulano\", \"matricula\": \"1\", \"cargo\": \"Perito\"}', '2026-11-25T14:00:00Z', '2026-11-25T14:00:00Z')",
            params![id.to_string(), occ.to_string(), esquema],
        )
        .unwrap();
    }

    #[test]
    fn inserir_e_achar_ida_e_volta() {
        let doc = fixture();
        let conn = banco_com(&[doc.occurrence_id]);
        inserir(&conn, &doc, &indice()).unwrap();
        assert_eq!(achar(&conn, &doc.occurrence_id, &doc.id).unwrap().as_ref(), Some(&doc));
        // sem resultado (coluna nula) e datas com fração de segundo
        let mut outro = doc.clone();
        outro.id = Uuid::new_v4();
        outro.resultado = None;
        outro.estado = EstadoCalculo::Incompleto;
        outro.atualizado_em = DateTime::parse_from_rfc3339("2026-11-25T14:30:00.123456789Z").unwrap().with_timezone(&Utc);
        inserir(&conn, &outro, &Indice { destaque: None, ..indice() }).unwrap();
        assert_eq!(achar(&conn, &doc.occurrence_id, &outro.id).unwrap(), Some(outro));
        // n e semente repetem a configuração nas colunas
        let (n, s): (u32, i64) =
            conn.query_row("SELECT n, semente FROM reconstrucao_calculos WHERE id = ?1", [doc.id.to_string()], |r| Ok((r.get(0)?, r.get(1)?))).unwrap();
        assert_eq!((n, s as u64), (doc.config.n, doc.config.semente));
    }

    #[test]
    fn outra_ocorrencia_nao_acha() {
        let doc = fixture();
        let outra = Uuid::new_v4();
        let conn = banco_com(&[doc.occurrence_id, outra]);
        inserir(&conn, &doc, &indice()).unwrap();
        assert_eq!(achar(&conn, &outra, &doc.id).unwrap(), None);
        assert_eq!(achar(&conn, &doc.occurrence_id, &Uuid::new_v4()).unwrap(), None);
        assert!(listar(&conn, &outra).unwrap().is_empty());
        assert!(!excluir(&conn, &outra, &doc.id).unwrap());
        // regravar como se fosse de outro caso não grava
        let mut alheio = doc.clone();
        (alheio.occurrence_id, alheio.revisao, alheio.titulo) = (outra, doc.revisao + 1, "Alheio".into());
        assert!(!atualizar(&conn, &alheio, &indice(), doc.revisao).unwrap());
        assert_eq!(achar(&conn, &doc.occurrence_id, &doc.id).unwrap(), Some(doc));
    }

    /// A lista não abre o JSON: com o documento estragado a linha continua na lista, com o índice gravado.
    #[test]
    fn lista_so_das_colunas() {
        let doc = fixture();
        let conn = banco_com(&[doc.occurrence_id]);
        let ind = Indice { pergunta: "velocidade".into(), destaque: Some("x · y".into()), pendentes: 3 };
        inserir(&conn, &doc, &ind).unwrap();
        conn.execute("UPDATE reconstrucao_calculos SET entradas_json = '{', resultado_json = 'nada', config_json = '['", []).unwrap();
        let l = listar(&conn, &doc.occurrence_id).unwrap();
        assert_eq!(
            l,
            vec![ResumoCalculo {
                id: doc.id,
                titulo: doc.titulo.clone(),
                modelo_id: doc.modelo_id.clone(),
                modelo_versao: 1,
                pergunta: "velocidade".into(),
                estado: EstadoCalculo::Calculado,
                destaque: Some("x · y".into()),
                pendentes: 3,
                esquema: 1,
                legivel: true,
                atualizado_em: doc.atualizado_em,
            }]
        );
        assert!(achar(&conn, &doc.occurrence_id, &doc.id).is_err(), "o documento estragado não abre");
    }

    #[test]
    fn lista_da_mais_recente_para_a_mais_antiga() {
        let doc = fixture();
        let conn = banco_com(&[doc.occurrence_id]);
        let em = |s: &str| DateTime::parse_from_rfc3339(s).unwrap().with_timezone(&Utc);
        // a fração de segundo conta: 14:30:00.5 é depois de 14:30:00
        let datas = ["2026-11-25T14:30:00Z", "2026-11-25T14:30:00.5Z", "2026-11-24T23:00:00Z", "2026-11-26T01:00:00Z"];
        let mut ids = Vec::new();
        for d in datas {
            let mut x = doc.clone();
            x.id = Uuid::new_v4();
            x.atualizado_em = em(d);
            inserir(&conn, &x, &indice()).unwrap();
            ids.push(x.id);
        }
        let ordem: Vec<Uuid> = listar(&conn, &doc.occurrence_id).unwrap().iter().map(|r| r.id).collect();
        assert_eq!(ordem, vec![ids[3], ids[1], ids[0], ids[2]]);
    }

    #[test]
    fn conflito_de_revisao() {
        let doc = fixture();
        let conn = banco_com(&[doc.occurrence_id]);
        inserir(&conn, &doc, &indice()).unwrap();
        let mut novo = doc.clone();
        novo.revisao = doc.revisao + 1;
        novo.titulo = "Renomeado".into();
        let ind = Indice { pergunta: "velocidade".into(), destaque: None, pendentes: 2 };
        // outra janela leu a revisão anterior: não grava
        assert!(!atualizar(&conn, &novo, &ind, doc.revisao - 1).unwrap());
        assert_eq!(achar(&conn, &doc.occurrence_id, &doc.id).unwrap().unwrap().titulo, doc.titulo);
        assert!(atualizar(&conn, &novo, &ind, doc.revisao).unwrap());
        assert_eq!(achar(&conn, &doc.occurrence_id, &doc.id).unwrap(), Some(novo.clone()));
        let r = &listar(&conn, &doc.occurrence_id).unwrap()[0];
        assert_eq!((r.destaque.as_deref(), r.pendentes, r.titulo.as_str()), (None, 2, "Renomeado"));
        // a mesma revisão lida de novo: a gravação anterior já subiu a revisão
        assert!(!atualizar(&conn, &novo, &ind, doc.revisao).unwrap());
        // pergunta vazia mantém a gravada
        let mut mais = novo.clone();
        mais.revisao += 1;
        assert!(atualizar(&conn, &mais, &Indice { pergunta: String::new(), ..ind }, novo.revisao).unwrap());
        assert_eq!(listar(&conn, &doc.occurrence_id).unwrap()[0].pergunta, "velocidade");
    }

    #[test]
    fn cascata_com_a_ocorrencia() {
        let doc = fixture();
        let conn = banco_com(&[doc.occurrence_id]);
        inserir(&conn, &doc, &indice()).unwrap();
        conn.execute("DELETE FROM occurrences WHERE id = ?1", [doc.occurrence_id.to_string()]).unwrap();
        let n: u32 = conn.query_row("SELECT COUNT(*) FROM reconstrucao_calculos", [], |r| r.get(0)).unwrap();
        assert_eq!(n, 0);
    }

    #[test]
    fn esquema_maior_recusa_e_fica_ilegivel_na_lista() {
        let occ = Uuid::new_v4();
        let conn = banco_com(&[occ]);
        let (novo, atual) = (Uuid::new_v4(), Uuid::new_v4());
        linha_futura(&conn, &occ, &novo, ESQUEMA + 1);
        linha_futura(&conn, &occ, &atual, ESQUEMA);
        let e = achar(&conn, &occ, &novo).unwrap_err();
        assert_eq!(e.to_string(), format!("validation error: esquema: {}", ESQUEMA + 1));
        // a do esquema atual passa pela conferência do esquema e só cai no JSON (campo que falta)
        assert!(!achar(&conn, &occ, &atual).unwrap_err().to_string().contains("esquema:"));
        let l = listar(&conn, &occ).unwrap();
        let de = |id: Uuid| l.iter().find(|r| r.id == id).unwrap();
        assert_eq!((de(novo).legivel, de(novo).esquema, de(novo).pergunta.as_str()), (false, ESQUEMA + 1, "evitabilidade"));
        assert!(de(atual).legivel);
    }

    #[test]
    fn excluir_apaga() {
        let doc = fixture();
        let conn = banco_com(&[doc.occurrence_id]);
        inserir(&conn, &doc, &indice()).unwrap();
        assert!(excluir(&conn, &doc.occurrence_id, &doc.id).unwrap());
        assert!(!excluir(&conn, &doc.occurrence_id, &doc.id).unwrap());
        assert_eq!(achar(&conn, &doc.occurrence_id, &doc.id).unwrap(), None);
    }
}
