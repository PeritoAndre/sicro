//! Busca de endereço no espelho Overpass do Amapá (importado sem áreas: só caixa e regex).
//! Mesmo arquivo no LUPA (`servidor/src/busca_endereco.rs`) e no SICRO (`src-tauri/src/commands/busca_endereco.rs`).

use serde_json::Value;
use std::collections::{HashMap, HashSet};

/// Caixa do espelho: sul, oeste, norte, leste.
pub const CAIXA: [f64; 4] = [-1.5, -55.1, 4.6, -49.6];
pub const MAX_RESULTADOS: usize = 6;
/// Trechos da mesma rua mais perto que isso viram um resultado só.
const JUNTAR_M: f64 = 1500.0;
/// Cidade mais próxima (sem cidade nas tags) só até essa distância.
const CIDADE_M: f64 = 30_000.0;

#[derive(Debug, Clone, PartialEq)]
pub struct Achado {
    pub nome: String,
    pub lat: f64,
    pub lon: f64,
}

/// "Rua tal, Santana" → ("Rua tal", Some("Santana")).
pub fn separar(q: &str) -> (String, Option<String>) {
    let mut it = q.splitn(2, ',');
    let nome = it.next().unwrap_or("").split_whitespace().collect::<Vec<_>>().join(" ");
    let resto = it.next().map(|r| r.trim().to_string()).filter(|r| !r.is_empty());
    (nome, resto)
}

/// Minúsculas, sem acento e com espaços simples.
pub fn normalizar(s: &str) -> String {
    let sem = |c: char| match c {
        'á' | 'à' | 'â' | 'ã' | 'ä' => 'a',
        'é' | 'è' | 'ê' | 'ë' => 'e',
        'í' | 'ì' | 'î' | 'ï' => 'i',
        'ó' | 'ò' | 'ô' | 'õ' | 'ö' => 'o',
        'ú' | 'ù' | 'û' | 'ü' => 'u',
        'ç' => 'c',
        c => c,
    };
    s.split_whitespace().map(|p| p.chars().flat_map(char::to_lowercase).map(sem).collect::<String>()).collect::<Vec<_>>().join(" ")
}

/// Regex POSIX que ignora acento (as maiúsculas ficam com o `,i` da consulta).
pub fn regex_sem_acento(nome: &str) -> String {
    let mut r = String::new();
    for c in normalizar(nome).chars() {
        match c {
            'a' => r.push_str("[aáàâã]"),
            'e' => r.push_str("[eéê]"),
            'i' => r.push_str("[ií]"),
            'o' => r.push_str("[oóôõ]"),
            'u' => r.push_str("[uúü]"),
            'c' => r.push_str("[cç]"),
            c if c.is_control() => {}
            c => {
                if ".^$*+?()[]{}|\\".contains(c) {
                    r.push('\\');
                }
                r.push(c);
            }
        }
    }
    r
}

/// Texto entre aspas na Overpass QL.
fn ql(s: &str) -> String {
    s.replace('\\', "\\\\").replace('"', "\\\"")
}

/// Lugares, vias e pontos com o nome na caixa; mais cidades para dar o nome da mais próxima.
pub fn consulta(nome: &str) -> String {
    let re = ql(&regex_sem_acento(nome));
    let [s, o, n, l] = CAIXA;
    format!(
        "[out:json][timeout:10][bbox:{s},{o},{n},{l}];\n\
         nwr[\"place\"][\"name\"~\"{re}\",i];out center tags 30;\n\
         way[\"highway\"][\"name\"~\"{re}\",i];out center tags 120;\n\
         nwr[~\"^(amenity|shop|building|landuse)$\"~\".\"][\"name\"~\"{re}\",i];out center tags 40;\n\
         node[\"place\"~\"^(city|town)$\"];out center tags 60;\n"
    )
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Tipo {
    Lugar,
    Via,
    Ponto,
}

struct Item {
    nome: String,
    chave: String,
    tipo: Tipo,
    place: String,
    cidade: Option<String>,
    p: (f64, f64),
}

fn metros(a: (f64, f64), b: (f64, f64)) -> f64 {
    let (la1, la2) = (a.0.to_radians(), b.0.to_radians());
    let (dla, dlo) = (la2 - la1, (b.1 - a.1).to_radians());
    let h = (dla / 2.0).sin().powi(2) + la1.cos() * la2.cos() * (dlo / 2.0).sin().powi(2);
    2.0 * 6_371_000.0 * h.sqrt().asin()
}

fn coordenadas(e: &Value) -> Option<(f64, f64)> {
    let c = e.get("center").unwrap_or(e);
    Some((c.get("lat")?.as_f64()?, c.get("lon")?.as_f64()?))
}

fn cidade_das_tags(t: &Value) -> Option<String> {
    ["addr:city", "is_in:city", "is_in"].iter().find_map(|k| t.get(*k)?.as_str()).map(|s| s.split([',', ';']).next().unwrap_or("").trim().to_string()).filter(|s| !s.is_empty())
}

fn nome_do_lugar(place: &str) -> &'static str {
    match place {
        "city" | "town" => "cidade",
        "municipality" => "município",
        "village" => "vila",
        "hamlet" => "povoado",
        "suburb" | "neighbourhood" | "quarter" => "bairro",
        "island" | "islet" => "ilha",
        "farm" => "fazenda",
        _ => "localidade",
    }
}

fn ordem_do_lugar(place: &str) -> u8 {
    match place {
        "" | "city" | "town" | "municipality" => 0,
        "suburb" | "neighbourhood" | "quarter" | "village" => 1,
        _ => 2,
    }
}

/// Junta os trechos, ordena (exato, cidade pedida, lugar, via, ponto) e devolve até `MAX_RESULTADOS`.
pub fn agrupar(q: &str, resposta: &Value) -> Vec<Achado> {
    let (nome, resto) = separar(q);
    let termo = normalizar(&nome);
    if termo.is_empty() {
        return vec![];
    }
    let alvos: Vec<String> = resto.iter().flat_map(|r| r.split(',')).map(normalizar).filter(|s| s.chars().count() >= 2).collect();
    let mut vistos = HashSet::new();
    let mut cidades: Vec<(String, (f64, f64))> = vec![];
    let mut itens: Vec<Item> = vec![];
    for e in resposta.get("elements").and_then(Value::as_array).into_iter().flatten() {
        let (Some(t), Some(p)) = (e.get("tags"), coordenadas(e)) else { continue };
        let Some(n) = t.get("name").and_then(Value::as_str) else { continue };
        let tipo_osm = e.get("type").and_then(Value::as_str).unwrap_or("");
        if !vistos.insert((tipo_osm.to_string(), e.get("id").and_then(Value::as_u64).unwrap_or(0))) {
            continue;
        }
        let place = t.get("place").and_then(Value::as_str).unwrap_or("");
        if matches!(place, "city" | "town") {
            cidades.push((n.to_string(), p));
        }
        let chave = normalizar(n);
        // As cidades vêm todas; só entra o que tem o nome procurado.
        if !chave.contains(&termo) {
            continue;
        }
        let tipo = if !place.is_empty() {
            Tipo::Lugar
        } else if tipo_osm == "way" && t.get("highway").is_some() {
            Tipo::Via
        } else {
            Tipo::Ponto
        };
        itens.push(Item { nome: n.to_string(), chave, tipo, place: place.to_string(), cidade: cidade_das_tags(t), p });
    }

    // Trechos do mesmo nome encadeados a menos de JUNTAR_M.
    let mut pai: Vec<usize> = (0..itens.len()).collect();
    fn raiz(pai: &mut [usize], mut i: usize) -> usize {
        while pai[i] != i {
            pai[i] = pai[pai[i]];
            i = pai[i];
        }
        i
    }
    for i in 0..itens.len() {
        for j in i + 1..itens.len() {
            let (a, b) = (&itens[i], &itens[j]);
            if a.tipo == b.tipo && a.chave == b.chave && metros(a.p, b.p) < JUNTAR_M {
                let (ri, rj) = (raiz(&mut pai, i), raiz(&mut pai, j));
                pai[rj] = ri;
            }
        }
    }
    let mut grupos: Vec<Vec<usize>> = vec![];
    let mut onde: HashMap<usize, usize> = HashMap::new();
    for i in 0..itens.len() {
        let r = raiz(&mut pai, i);
        let g = *onde.entry(r).or_insert_with(|| {
            grupos.push(vec![]);
            grupos.len() - 1
        });
        grupos[g].push(i);
    }

    let palavra = |chave: &str| format!(" {chave} ").contains(&format!(" {termo} "));
    let mut saida: Vec<((u8, u8, Tipo, u8, u8, usize), Achado, Option<String>)> = grupos
        .iter()
        .map(|g| {
            let n = g.len() as f64;
            let media = (g.iter().map(|&i| itens[i].p.0).sum::<f64>() / n, g.iter().map(|&i| itens[i].p.1).sum::<f64>() / n);
            // Ponto central: o trecho mais perto da média, para cair em cima da via.
            let centro = g.iter().map(|&i| itens[i].p).min_by(|a, b| metros(*a, media).total_cmp(&metros(*b, media))).unwrap_or(media);
            let it = &itens[g[0]];
            let diferente = |c: &String| normalizar(c) != it.chave;
            let da_tag = g.iter().find_map(|&i| itens[i].cidade.clone()).filter(diferente);
            // A mais próxima erra perto da divisa: só ordena e desempata rótulo igual.
            let proxima = cidades.iter().map(|(c, p)| (metros(*p, centro), c)).filter(|(d, _)| *d <= CIDADE_M).min_by(|a, b| a.0.total_cmp(&b.0)).map(|(_, c)| c.clone()).filter(diferente);
            let bate = da_tag.as_ref().or(proxima.as_ref()).map(|c| normalizar(c)).is_some_and(|c| alvos.iter().any(|a| c.contains(a.as_str())));
            let mut rotulo = it.nome.clone();
            if it.tipo == Tipo::Lugar {
                rotulo = format!("{rotulo} ({})", nome_do_lugar(&it.place));
            }
            if let Some(c) = &da_tag {
                rotulo = format!("{rotulo} — {c}");
            }
            let chave = ((it.chave != termo) as u8, !bate as u8, it.tipo, ordem_do_lugar(&it.place), !palavra(&it.chave) as u8, it.nome.chars().count());
            (chave, Achado { nome: rotulo, lat: centro.0, lon: centro.1 }, if da_tag.is_none() { proxima } else { None })
        })
        .collect();
    saida.sort_by(|a, b| a.0.cmp(&b.0).then_with(|| a.1.nome.cmp(&b.1.nome)));
    saida.truncate(MAX_RESULTADOS);
    let repetidos: Vec<bool> = saida.iter().map(|(_, a, _)| saida.iter().filter(|(_, b, _)| b.nome == a.nome).count() > 1).collect();
    saida
        .into_iter()
        .zip(repetidos)
        .map(|((_, mut a, perto), rep)| {
            if let (true, Some(c)) = (rep, perto) {
                a.nome = format!("{} — perto de {c}", a.nome);
            }
            a
        })
        .collect()
}

#[cfg(test)]
mod testes {
    use super::*;
    use serde_json::json;

    #[test]
    fn separa_nome_e_cidade() {
        assert_eq!(separar("  Rua  das Acácias ,  Santana, AP "), ("Rua das Acácias".into(), Some("Santana, AP".into())));
        assert_eq!(separar("Santana"), ("Santana".into(), None));
        assert_eq!(separar("Fonte Nova,  "), ("Fonte Nova".into(), None));
    }

    #[test]
    fn regex_ignora_acento_e_escapa() {
        assert_eq!(regex_sem_acento("Cláudio"), "[cç]l[aáàâã][uúü]d[ií][oóôõ]");
        assert_eq!(regex_sem_acento("AÇÃO"), "[aáàâã][cç][aáàâã][oóôõ]");
        assert_eq!(regex_sem_acento("Av. (13) [x]|y*"), "[aáàâã]v\\. \\(13\\) \\[x\\]\\|y\\*");
        assert_eq!(regex_sem_acento("S\\b$^+?{}"), "s\\\\b\\$\\^\\+\\?\\{\\}");
        // Na QL a barra dobra e a aspa não fecha o texto.
        let q = consulta("Av. \"X\"");
        assert!(q.contains("[\"name\"~\"[aáàâã]v\\\\. \\\"x\\\"\",i]"), "{q}");
        assert!(q.starts_with("[out:json][timeout:10][bbox:-1.5,-55.1,4.6,-49.6];"));
        assert_eq!(q.matches("out center tags").count(), 4);
    }

    fn via(id: u64, nome: &str, lat: f64, lon: f64) -> Value {
        json!({ "type": "way", "id": id, "center": { "lat": lat, "lon": lon }, "tags": { "highway": "residential", "name": nome } })
    }

    fn resposta() -> Value {
        json!({ "elements": [
            { "type": "node", "id": 1, "lat": -0.0307, "lon": -51.1789, "tags": { "place": "city", "name": "Santana" } },
            { "type": "node", "id": 2, "lat": 0.0401, "lon": -51.0569, "tags": { "place": "city", "name": "Macapá" } },
            { "type": "node", "id": 3, "lat": -0.035, "lon": -51.170, "tags": { "place": "suburb", "name": "Acácias", "is_in": "Santana, Amapá" } },
            via(10, "Rua das Acácias", -0.0400, -51.1700),
            via(11, "Rua das Acácias", -0.0410, -51.1720),
            via(12, "Rua das Acacias", -0.0420, -51.1830),
            via(13, "Rua das Acácias", 0.0450, -51.0600),
            via(10, "Rua das Acácias", -0.0400, -51.1700),
            via(14, "Rua Sem Relação", -0.0400, -51.1700),
            { "type": "way", "id": 20, "center": { "lat": 0.0400, "lon": -51.0600 }, "tags": { "amenity": "school", "name": "Escola das Acácias", "addr:city": "Macapá" } },
            { "type": "way", "id": 21, "tags": { "amenity": "school", "name": "Escola Acácias sem centro" } }
        ]})
    }

    #[test]
    fn junta_trechos_e_ordena() {
        let r = agrupar("acacias, Santana", &resposta());
        let nomes: Vec<&str> = r.iter().map(|a| a.nome.as_str()).collect();
        assert_eq!(nomes, ["Acácias (bairro) — Santana", "Rua das Acácias — perto de Santana", "Rua das Acácias — perto de Macapá", "Escola das Acácias — Macapá"]);
        // Três trechos encadeados (o do meio liga os outros dois); ponto num deles.
        let santana = &r[1];
        assert!([(-0.0400, -51.1700), (-0.0410, -51.1720), (-0.0420, -51.1830)].contains(&(santana.lat, santana.lon)));
        assert_eq!((r[2].lat, r[2].lon), (0.0450, -51.0600));
        // Sem cidade pedida, a ordem fica a da resposta; a cidade mais próxima só aparece para desempatar rótulo igual.
        let r = agrupar("Rua das Acácias", &resposta());
        assert_eq!(r.iter().map(|a| a.nome.as_str()).collect::<Vec<_>>(), ["Rua das Acácias — perto de Santana", "Rua das Acácias — perto de Macapá"]);
        let r = agrupar("Rua das Acácias", &json!({ "elements": [via(13, "Rua das Acácias", 0.0450, -51.0600), { "type": "node", "id": 2, "lat": 0.0401, "lon": -51.0569, "tags": { "place": "city", "name": "Macapá" } }] }));
        assert_eq!(r[0].nome, "Rua das Acácias");
        // Cidade como lugar e limite de resultados.
        let r = agrupar("Santana", &resposta());
        assert_eq!(r[0].nome, "Santana (cidade)");
        let mut muitas = vec![];
        for i in 0..20 {
            muitas.push(via(100 + i, &format!("Rua Acácia {i}"), -0.04 + i as f64 * 0.1, -51.17));
        }
        assert_eq!(agrupar("acacia", &json!({ "elements": muitas })).len(), MAX_RESULTADOS);
        assert!(agrupar("nada", &json!({ "remark": "runtime error" })).is_empty());
    }

    #[test]
    fn trechos_longe_nao_juntam() {
        let r = agrupar("Avenida FAB", &json!({ "elements": [via(1, "Avenida FAB", 0.0, -51.0), via(2, "Avenida FAB", 0.0, -51.0 + 2.0 / 111.32)] }));
        assert_eq!(r.len(), 2);
        let r = agrupar("Avenida FAB", &json!({ "elements": [via(1, "Avenida FAB", 0.0, -51.0), via(2, "Avenida FAB", 0.0, -51.0 + 1.0 / 111.32)] }));
        assert_eq!(r.len(), 1);
    }
}
