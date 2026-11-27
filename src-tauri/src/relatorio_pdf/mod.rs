//! Relatórios em PDF sem programa externo (§10.3; protótipo e medições em `p4/integracao/src-tauri/src/relatorio_pdf/`):
//! modelo Typst embutido (`juri.typ`) + dados em JSON, fontes dentro do binário, nada lê relógio nem sistema
//! (mesma entrada, mesmos bytes). O texto do perito entra como dado, nunca como código Typst. Dono: P1.R.
//! As fontes são as de `edicao/camada/fontes/` (as mesmas do texto do vídeo; licenças lá).

use std::collections::HashMap;

use chrono::{DateTime, Datelike, Timelike, Utc};
use typst::diag::{FileError, FileResult, SourceDiagnostic};
use typst::foundations::{Bytes, Datetime, Duration, Smart};
use typst::syntax::{FileId, RootedPath, Source, VirtualPath, VirtualRoot};
use typst::text::{Font, FontBook};
use typst::utils::LazyHash;
use typst::{Library, LibraryExt, World};
use typst_layout::PagedDocument;
use typst_pdf::{PdfOptions, PdfStandard, PdfStandards, Timestamp};

use crate::error::{Result, SicroError};

const FONTES: &[&[u8]] = &[
    include_bytes!("../edicao/camada/fontes/LibertinusSerif-Regular.otf"),
    include_bytes!("../edicao/camada/fontes/LibertinusSerif-Bold.otf"),
    include_bytes!("../edicao/camada/fontes/LibertinusSerif-Italic.otf"),
    include_bytes!("../edicao/camada/fontes/LibertinusSerif-BoldItalic.otf"),
    include_bytes!("../edicao/camada/fontes/DejaVuSansMono.ttf"),
    include_bytes!("../edicao/camada/fontes/DejaVuSansMono-Bold.ttf"),
    // títulos e marca: a letra do app
    include_bytes!("../edicao/camada/fontes/Inter-Regular.ttf"),
    include_bytes!("../edicao/camada/fontes/Inter-Bold.ttf"),
];

/// Fonte de matemática (New Computer Modern Math; licença em `fontes/LICENCAS.txt`): só o relatório da
/// Reconstrução tem fórmula. Fica fora das fontes de texto: o `sanear` continua decidindo pelo que as de texto
/// desenham, igual nos dois modelos (a de matemática cobre invisíveis como o U+2060, que o PDF/A recusa).
const FONTE_DE_MATEMATICA: &[u8] = include_bytes!("fontes/NewCMMath-Regular.otf");

const SUBSTITUTO: char = '\u{25A1}'; // □

/// Modelo do documento.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Modelo {
    /// Relatório do pacote do júri.
    Juri,
    /// Relatório de cálculo da Reconstrução (`dados` no contrato `reconstrucao::relatorio::ESQUEMA_RELATORIO`).
    Reconstrucao,
}

impl Modelo {
    fn fonte(self) -> &'static str {
        match self {
            Modelo::Juri => include_str!("juri.typ"),
            Modelo::Reconstrucao => include_str!("reconstrucao.typ"),
        }
    }

    /// Fontes além das de texto (`FONTES`).
    fn fontes_extras(self) -> &'static [&'static [u8]] {
        match self {
            Modelo::Juri => &[],
            Modelo::Reconstrucao => &[FONTE_DE_MATEMATICA],
        }
    }
}

/// O que vira o PDF. `dados` vira `dados.json` (contrato `relatorio::juri::ESQUEMA_JURI`); `arquivos` = (caminho
/// virtual com `/`, bytes): miniaturas (`img/1.jpg`) e anexos (`tecnico.json`, `projeto.json`); `momento` = data do
/// documento (a do render); `ident` = SHA-256 do vídeo. `pdf_a` = arquivável: PDF/A-3a + PDF/UA-1 quando `dados.anexos`
/// traz arquivo anexado, PDF/A-2b + PDF/UA-1 sem anexos; `false` = PDF 1.7 comum (a saída de emergência do §10.3).
pub struct Entrada {
    pub modelo: Modelo,
    pub dados: serde_json::Value,
    pub arquivos: Vec<(String, Vec<u8>)>,
    pub momento: DateTime<Utc>,
    pub ident: String,
    pub pdf_a: bool,
}

/// PDF pronto; `avisos` = o que mostrar ao perito (caractere sem glifo trocado por □; PDF/A que não saiu).
#[derive(Debug)]
pub struct Saida {
    pub pdf: Vec<u8>,
    pub paginas: usize,
    pub avisos: Vec<String>,
}

struct Mundo {
    library: LazyHash<Library>,
    book: LazyHash<FontBook>,
    fontes: Vec<Font>,
    principal: Source,
    arquivos: HashMap<FileId, Bytes>,
    hoje: Datetime,
}

fn id(caminho: &str) -> Result<FileId> {
    // No Windows quem chama pode montar o caminho com `\`; o Typst só aceita `/`.
    let caminho = &caminho.replace('\\', "/");
    let v = VirtualPath::new(caminho).map_err(|e| SicroError::Validation(format!("caminho inválido no relatório ({caminho}): {e}")))?;
    Ok(RootedPath::new(VirtualRoot::Project, v).intern())
}

impl World for Mundo {
    fn library(&self) -> &LazyHash<Library> {
        &self.library
    }
    fn book(&self) -> &LazyHash<FontBook> {
        &self.book
    }
    fn main(&self) -> FileId {
        self.principal.id()
    }
    fn source(&self, id: FileId) -> FileResult<Source> {
        if id == self.principal.id() {
            Ok(self.principal.clone())
        } else {
            Err(FileError::NotSource)
        }
    }
    fn file(&self, id: FileId) -> FileResult<Bytes> {
        self.arquivos.get(&id).cloned().ok_or_else(|| FileError::NotFound(id.vpath().get_without_slash().into()))
    }
    fn font(&self, index: usize) -> Option<Font> {
        self.fontes.get(index).cloned()
    }
    fn today(&self, _offset: Option<Duration>) -> Option<Datetime> {
        Some(self.hoje)
    }
}

/// Caractere que não se vê (controle, marca de formatação, seletor de variante): vem de texto colado de outro
/// programa e não é conteúdo.
fn invisivel(c: char) -> bool {
    matches!(c, '\u{00AD}' | '\u{180E}' | '\u{200B}'..='\u{200F}' | '\u{202A}'..='\u{202E}' | '\u{2060}'..='\u{2069}' | '\u{FE00}'..='\u{FE0F}' | '\u{FEFF}')
}

/// Código de uso privado: a fonte pode ter desenho para ele, mas o PDF/A não aceita texto sem significado público.
fn uso_privado(c: char) -> bool {
    matches!(c, '\u{E000}'..='\u{F8FF}' | '\u{F0000}'..='\u{10FFFF}')
}

/// Troca por □ o que nenhuma fonte embutida desenha (emoji, ideogramas) e o código de uso privado. Sem isso o PDF/A
/// recusa a exportação e o PDF comum sai com um buraco sem aviso. Sai sem troca o que não se vê e o PDF/A recusa
/// mesmo com a fonte dizendo que cobre: controle (menos quebra de linha e tabulação), U+FEFF, U+FFFE, U+FFFF; e o
/// invisível que a fonte não tem.
fn sanear(v: &mut serde_json::Value, fontes: &[Font], trocados: &mut Vec<char>) {
    match v {
        serde_json::Value::String(s) => {
            let fora = |c: char| (c.is_control() && c != '\n' && c != '\t') || matches!(c, '\u{FEFF}' | '\u{FFFE}' | '\u{FFFF}');
            let falta = |c: char| uso_privado(c) || (!c.is_whitespace() && !fontes.iter().any(|f| f.info().coverage.contains(c as u32)));
            if s.chars().any(|c| fora(c) || falta(c)) {
                *s = s
                    .chars()
                    .filter(|&c| !fora(c) && !(invisivel(c) && falta(c)))
                    .map(|c| {
                        if falta(c) {
                            trocados.push(c);
                            SUBSTITUTO
                        } else {
                            c
                        }
                    })
                    .collect();
            }
        }
        serde_json::Value::Array(a) => a.iter_mut().for_each(|x| sanear(x, fontes, trocados)),
        serde_json::Value::Object(o) => o.values_mut().for_each(|x| sanear(x, fontes, trocados)),
        _ => {}
    }
}

/// Imagem que o modelo vai desenhar (`.jpg`, `.png`): tem de decodificar e, no JPEG, ir até a marca de fim. O
/// decodificador aceita JPEG cortado no meio (sai meia imagem sem aviso) e o erro dele não diz qual arquivo foi.
fn conferir_imagem(nome: &str, bytes: &[u8]) -> Result<()> {
    let baixo = nome.to_ascii_lowercase();
    let jpeg = baixo.ends_with(".jpg") || baixo.ends_with(".jpeg");
    if !(jpeg || baixo.ends_with(".png")) {
        return Ok(());
    }
    let motivo = if jpeg && !(bytes.starts_with(&[0xFF, 0xD8]) && bytes.ends_with(&[0xFF, 0xD9])) {
        Some("arquivo incompleto".to_string())
    } else {
        image::load_from_memory(bytes).err().map(|e| e.to_string())
    };
    match motivo {
        Some(m) => Err(SicroError::Workspace(format!("relatório em PDF: imagem inválida ({nome}): {}", m.trim()))),
        None => Ok(()),
    }
}

fn erros(lista: &[SourceDiagnostic]) -> String {
    lista
        .iter()
        .map(|d| {
            let dicas: Vec<&str> = d.hints.iter().map(|h| h.v.as_str()).collect();
            if dicas.is_empty() {
                d.message.to_string()
            } else {
                format!("{} ({})", d.message, dicas.join("; "))
            }
        })
        .collect::<Vec<_>>()
        .join(" | ")
}

/// Compila o modelo e devolve o PDF em memória. Bloqueia (dezenas de ms; ~1 s com centenas de miniaturas): chamar de
/// `spawn_blocking`. Se a exportação em PDF/A falhar, sai o PDF comum com o motivo em `avisos`: o pacote não deixa
/// de sair por causa do padrão do PDF.
pub fn gerar(e: &Entrada) -> Result<Saida> {
    let r = compilar(e).and_then(|(doc, avisos)| exportar(e, &doc, avisos));
    // O Typst memoriza a compilação num cache global; sem isto a memória fica presa no app.
    typst::comemo::evict(0);
    r
}

fn data_invalida() -> SicroError {
    SicroError::Validation("data do relatório inválida".into())
}

/// Documento paginado e os avisos (do Typst e dos caracteres trocados).
fn compilar(e: &Entrada) -> Result<(PagedDocument, Vec<String>)> {
    let mut fontes: Vec<Font> = FONTES.iter().flat_map(|b| Font::iter(Bytes::new(*b))).collect();

    let mut dados = e.dados.clone();
    let mut trocados = Vec::new();
    // só as fontes de texto contam para o que o texto do perito pode trazer
    sanear(&mut dados, &fontes, &mut trocados);
    fontes.extend(e.modelo.fontes_extras().iter().flat_map(|b| Font::iter(Bytes::new(*b))));

    let mut arquivos = HashMap::new();
    arquivos.insert(id("dados.json")?, Bytes::new(serde_json::to_vec(&dados)?));
    for (caminho, bytes) in &e.arquivos {
        conferir_imagem(caminho, bytes)?;
        arquivos.insert(id(caminho)?, Bytes::new(bytes.clone()));
    }
    let m = e.momento;
    let mundo = Mundo {
        library: LazyHash::new(Library::default()),
        book: LazyHash::new(FontBook::from_fonts(&fontes)),
        fontes,
        principal: Source::new(id("relatorio.typ")?, e.modelo.fonte().to_string()),
        arquivos,
        hoje: Datetime::from_ymd(m.year(), m.month() as u8, m.day() as u8).ok_or_else(data_invalida)?,
    };

    let r = typst::compile::<PagedDocument>(&mundo);
    let mut avisos: Vec<String> = r.warnings.iter().map(|d| d.message.to_string()).collect();
    let doc = r.output.map_err(|x| SicroError::Workspace(format!("relatório em PDF: {}", erros(&x))))?;
    if !trocados.is_empty() {
        trocados.sort_unstable();
        trocados.dedup();
        let lista: String = trocados.iter().collect();
        avisos.push(format!("caracteres que as fontes do relatório não desenham foram trocados por {SUBSTITUTO}: {lista}"));
    }
    Ok((doc, avisos))
}

/// Padrões do PDF arquivável: com anexo só o PDF/A-3 serve; sem anexo, PDF/A-2b (§10.1).
fn padroes(e: &Entrada) -> &'static [PdfStandard] {
    let com_anexos = e.dados.get("anexos").and_then(serde_json::Value::as_array).is_some_and(|a| !a.is_empty());
    match (e.pdf_a, com_anexos) {
        (false, _) => &[],
        (true, true) => &[PdfStandard::A_3a, PdfStandard::Ua_1],
        (true, false) => &[PdfStandard::A_2b, PdfStandard::Ua_1],
    }
}

fn exportar(e: &Entrada, doc: &PagedDocument, avisos: Vec<String>) -> Result<Saida> {
    exportar_com(e, doc, avisos, padroes(e))
}

/// Exporta nos `padroes` dados; recusados, e com `pdf_a` pedido, sai o PDF comum com o motivo em `avisos`.
fn exportar_com(e: &Entrada, doc: &PagedDocument, mut avisos: Vec<String>, padroes: &[PdfStandard]) -> Result<Saida> {
    let m = e.momento;
    let quando = Datetime::from_ymd_hms(m.year(), m.month() as u8, m.day() as u8, m.hour() as u8, m.minute() as u8, m.second() as u8)
        .ok_or_else(data_invalida)?;
    let com = |padroes: &[PdfStandard]| -> std::result::Result<Vec<u8>, String> {
        let opcoes = PdfOptions {
            ident: Smart::Custom(e.ident.clone()),
            creator: Smart::Custom(Some(format!("SICRO {}", env!("CARGO_PKG_VERSION")))),
            timestamp: Some(Timestamp::new_utc(quando)),
            standards: PdfStandards::new(padroes).map_err(|x| x.message().to_string())?,
            ..PdfOptions::default()
        };
        typst_pdf::pdf(doc, &opcoes).map_err(|x| erros(&x))
    };
    let pdf = match com(padroes) {
        Ok(pdf) => pdf,
        // PDF/A recusado por motivo não previsto: sai o PDF comum, com aviso
        Err(motivo) if e.pdf_a => {
            let pdf = com(&[]).map_err(|x| SicroError::Workspace(format!("relatório em PDF (exportação): {x}")))?;
            avisos.push(format!("o relatório saiu em PDF comum, fora do padrão de arquivo (PDF/A): {motivo}"));
            pdf
        }
        Err(motivo) => return Err(SicroError::Workspace(format!("relatório em PDF (exportação): {motivo}"))),
    };
    Ok(Saida { pdf, paginas: doc.pages().len(), avisos })
}

/// Texto corrido do documento, página a página (só para os testes: os fluxos do PDF saem comprimidos).
#[cfg(test)]
pub(crate) fn texto(e: &Entrada) -> Result<String> {
    use typst::layout::{Frame, FrameItem};
    fn junta(f: &Frame, saida: &mut String) {
        for (_, item) in f.items() {
            match item {
                FrameItem::Group(g) => junta(&g.frame, saida),
                FrameItem::Text(t) => {
                    saida.push_str(&t.text);
                    saida.push(' ');
                }
                _ => {}
            }
        }
    }
    let r = compilar(e).map(|(doc, _)| {
        let mut s = String::new();
        for p in doc.pages() {
            junta(&p.frame, &mut s);
            s.push('\n');
        }
        // espaços simples: a quebra de linha do parágrafo não separa a frase procurada
        s.split_whitespace().collect::<Vec<_>>().join(" ")
    });
    typst::comemo::evict(0);
    r
}

#[cfg(test)]
pub(crate) mod testes {
    use super::*;
    use chrono::TimeZone;

    /// O exemplo do protótipo (`p4`), no contrato `/2`.
    pub(crate) fn entrada() -> Entrada {
        let img: &[(&str, &[u8])] = &[
            ("img/1.jpg", include_bytes!("exemplo/img/1.jpg")),
            ("img/2.jpg", include_bytes!("exemplo/img/2.jpg")),
            ("img/4.jpg", include_bytes!("exemplo/img/4.jpg")),
            ("img/5.jpg", include_bytes!("exemplo/img/5.jpg")),
            ("img/6.png", include_bytes!("exemplo/img/6.png")),
            ("tecnico.json", include_bytes!("exemplo/tecnico.json")),
        ];
        Entrada {
            modelo: Modelo::Juri,
            dados: serde_json::from_slice(include_bytes!("exemplo/dados.json")).unwrap(),
            arquivos: img.iter().map(|(n, b)| (n.to_string(), b.to_vec())).collect(),
            momento: Utc.with_ymd_and_hms(2026, 11, 13, 23, 40, 12).unwrap(),
            ident: "teste".into(),
            pdf_a: true,
        }
    }

    pub(crate) fn contem(pdf: &[u8], agulha: &[u8]) -> bool {
        pdf.windows(agulha.len()).any(|w| w == agulha)
    }

    /// Textos do documento paginado que passam da margem direita (2,2 cm): (página, texto, quanto passou em pt). Não
    /// contam o espaço no fim da linha nem a pontuação que o texto justificado pendura na margem (até meio em).
    pub(crate) fn transbordos(e: &Entrada) -> Vec<(usize, String, f64)> {
        use typst::layout::{Abs, Em, Frame, FrameItem, Point, Transform};
        fn andar(f: &Frame, ts: Transform, limite: Abs, pagina: usize, saida: &mut Vec<(usize, String, f64)>) {
            for (pos, item) in f.items() {
                let ts = ts.pre_concat(Transform::translate(pos.x, pos.y));
                match item {
                    FrameItem::Group(g) => andar(&g.frame, ts.pre_concat(g.transform), limite, pagina, saida),
                    FrameItem::Text(t) => {
                        let txt = |g: &typst::text::Glyph| t.text.get(g.range()).unwrap_or("");
                        let visiveis = t.glyphs.iter().rposition(|g| !txt(g).trim().is_empty()).map_or(0, |i| i + 1);
                        let largura = t.glyphs[..visiveis].iter().map(|g| g.x_advance).sum::<Em>().at(t.size);
                        let pendura = t.glyphs[..visiveis].last().is_some_and(|g| txt(g).chars().all(|c| ".,;:-\u{ad}–—)»”’\"'".contains(c)));
                        let folga = if pendura { t.size * 0.5 } else { Abs::zero() };
                        let fim = Point::new(largura, Abs::zero()).transform(ts).x;
                        if fim > limite + folga {
                            saida.push((pagina, t.text.to_string(), (fim - limite).to_pt()));
                        }
                    }
                    _ => {}
                }
            }
        }
        let (doc, _) = compilar(e).unwrap();
        let mut v = Vec::new();
        for (i, p) in doc.pages().iter().enumerate() {
            // meio ponto de folga: o arredondamento do avanço dos glifos
            let limite = p.frame.width() - Abs::cm(2.2) + Abs::pt(0.5);
            andar(&p.frame, Transform::identity(), limite, i + 1, &mut v);
        }
        typst::comemo::evict(0);
        v
    }

    /// Linhas de texto do documento paginado: (página, altura da linha de base em pt, os textos da linha juntos na
    /// ordem horizontal). Para saber onde uma linha quebrou (o texto extraído do PDF não diz).
    pub(crate) fn linhas(e: &Entrada) -> Vec<(usize, i64, String)> {
        use typst::layout::{Frame, FrameItem, Point, Transform};
        fn andar(f: &Frame, ts: Transform, pagina: usize, saida: &mut Vec<(usize, i64, f64, String)>) {
            for (pos, item) in f.items() {
                let ts = ts.pre_concat(Transform::translate(pos.x, pos.y));
                match item {
                    FrameItem::Group(g) => andar(&g.frame, ts.pre_concat(g.transform), pagina, saida),
                    FrameItem::Text(t) => {
                        let p = Point::zero().transform(ts);
                        saida.push((pagina, p.y.to_pt().round() as i64, p.x.to_pt(), t.text.to_string()));
                    }
                    _ => {}
                }
            }
        }
        let (doc, _) = compilar(e).unwrap();
        let mut v = Vec::new();
        for (i, p) in doc.pages().iter().enumerate() {
            andar(&p.frame, Transform::identity(), i + 1, &mut v);
        }
        typst::comemo::evict(0);
        v.sort_by(|a, b| (a.0, a.1).cmp(&(b.0, b.1)).then(a.2.total_cmp(&b.2)));
        let mut out: Vec<(usize, i64, String)> = Vec::new();
        for (pg, y, _, t) in v {
            match out.last_mut() {
                Some(l) if l.0 == pg && l.1 == y => {
                    l.2.push(' ');
                    l.2.push_str(&t);
                }
                _ => out.push((pg, y, t)),
            }
        }
        out
    }

    /// Formas desenhadas no documento (retângulos, linhas, curvas): (página, largura, altura) da caixa de cada
    /// uma, em pt, na ordem do desenho. Para contar o que não é texto (as barras de um histograma).
    /// Linhas de texto abaixo da área útil (margem inferior `margem`), por página: (página, altura da linha de base
    /// em pt). O rodapé fica ali, numa linha só; texto que não coube e vazou da folha aparece em outras alturas.
    pub(crate) fn abaixo_da_margem(e: &Entrada, margem: typst::layout::Abs) -> Vec<(usize, i64)> {
        use typst::layout::{Frame, FrameItem, Point, Transform};
        fn andar(f: &Frame, ts: Transform, limite: f64, pagina: usize, saida: &mut Vec<(usize, i64)>) {
            for (pos, item) in f.items() {
                let ts = ts.pre_concat(Transform::translate(pos.x, pos.y));
                match item {
                    FrameItem::Group(g) => andar(&g.frame, ts.pre_concat(g.transform), limite, pagina, saida),
                    FrameItem::Text(_) => {
                        let y = Point::zero().transform(ts).y.to_pt();
                        if y > limite {
                            saida.push((pagina, y.round() as i64));
                        }
                    }
                    _ => {}
                }
            }
        }
        let (doc, _) = compilar(e).unwrap();
        let mut v = Vec::new();
        for (i, p) in doc.pages().iter().enumerate() {
            andar(&p.frame, Transform::identity(), (p.frame.height() - margem).to_pt() + 1.0, i + 1, &mut v);
        }
        typst::comemo::evict(0);
        v.sort_unstable();
        v.dedup();
        v
    }

    pub(crate) fn formas(e: &Entrada) -> Vec<(usize, f64, f64)> {
        use typst::layout::{Frame, FrameItem};
        fn andar(f: &Frame, pagina: usize, saida: &mut Vec<(usize, f64, f64)>) {
            for (_, item) in f.items() {
                match item {
                    FrameItem::Group(g) => andar(&g.frame, pagina, saida),
                    FrameItem::Shape(s, _) => {
                        let t = s.geometry.bbox(None).size();
                        saida.push((pagina, t.x.to_pt(), t.y.to_pt()));
                    }
                    _ => {}
                }
            }
        }
        let (doc, _) = compilar(e).unwrap();
        let mut v = Vec::new();
        for (i, p) in doc.pages().iter().enumerate() {
            andar(&p.frame, i + 1, &mut v);
        }
        typst::comemo::evict(0);
        v
    }

    /// Nada passa da margem, nem com nome de arquivo, caminho e texto do perito longos e sem pausa.
    #[test]
    fn nada_passa_da_margem() {
        let mut e = entrada();
        assert_eq!(transbordos(&e), vec![]);
        let longo = "Camera_portaria_entrada_principal_gravacao_original_do_DVR-canal-01_2026-11-14_10h00m00s_ate_10h59m59s.mp4";
        e.dados["saida"]["arquivo"] = longo.into();
        e.dados["originais"][0]["arquivo"] = longo.into();
        e.dados["originais"][0]["rotulo"] = longo.into();
        e.dados["originais"][0]["tecnico"]["conteiner"] = "mov,mp4,m4a,3gp,3g2,mj2,mov,mp4,m4a,3gp,3g2,mj2,mov,mp4,m4a,3gp,3g2,mj2,mov,mp4".into();
        e.dados["roteiro"][1]["descricao"] = format!("Texto do perito: {}", "x".repeat(300)).into();
        e.dados["roteiro"][0]["textos"][0]["texto"] = "y".repeat(200).into();
        e.dados["pacote"][0]["arquivo"] = format!("projeto/rastreios/970beb7c-4d61-432a-96e2-d4caf444bc11/{}.json", "7af28fe4".repeat(8)).into();
        e.dados["processamentos"][0]["parametros"] = format!("rótulo «{}» · segue o rastreio R4", "z".repeat(150)).into();
        e.dados["codificacao"][0][1] = format!("libx264; argumentos: -c:v libx264 -preset slow -crf 22 -maxrate 456k -bufsize 912k {}", "-x".repeat(60)).into();
        let t = transbordos(&e);
        assert_eq!(t, vec![], "{t:?}");
    }

    // ---- os 7 testes do protótipo

    #[test]
    fn gera_pdf_a_com_anexo() {
        let s = gerar(&entrada()).unwrap();
        assert!(s.pdf.starts_with(b"%PDF-1.7"));
        assert!(s.paginas >= 5, "páginas: {}", s.paginas);
        assert!(s.avisos.is_empty(), "{:?}", s.avisos);
        // O XMP do PDF/A fica sem compressão.
        assert!(contem(&s.pdf, b"<pdfaid:part>3</pdfaid:part>"));
        assert!(contem(&s.pdf, b"<pdfaid:conformance>A</pdfaid:conformance>"));
        assert!(contem(&s.pdf, b"<pdfuaid:part>1</pdfuaid:part>"));
        assert!(contem(&s.pdf, b"/AFRelationship"));
    }

    #[test]
    fn mesma_entrada_mesmos_bytes() {
        let a = gerar(&entrada()).unwrap().pdf;
        let b = gerar(&entrada()).unwrap().pdf;
        assert!(a == b);
        let mut outra = entrada();
        outra.dados["saida"]["duracao"] = "38,0 segundos".into();
        assert!(gerar(&outra).unwrap().pdf != a);
    }

    #[test]
    fn texto_do_perito_nao_vira_codigo() {
        let mut e = entrada();
        let perigoso = r##"#panic("x") *a* _b_ $c$ @d <e> [f] \ // `g`"##;
        e.dados["roteiro"][1]["descricao"] = perigoso.into();
        e.dados["limitacoes"][0] = "#import \"nada.typ\": *".into();
        assert!(gerar(&e).is_ok());
        // e sai escrito como foi digitado
        let t = texto(&e).unwrap();
        assert!(t.contains(r##"#panic("x") *a* _b_ $c$ @d <e> [f]"##), "{t}");
        assert!(t.contains("#import \"nada.typ\": *"));
    }

    #[test]
    fn caractere_sem_glifo_vira_quadrado_com_aviso() {
        let mut e = entrada();
        e.dados["roteiro"][1]["descricao"] = "emoji 😀 e ideograma 中".into();
        let s = gerar(&e).unwrap();
        assert_eq!(s.avisos.len(), 1);
        assert!(s.avisos[0].contains('😀') && s.avisos[0].contains('中'));
        assert!(texto(&e).unwrap().contains("emoji □ e ideograma □"));
    }

    #[test]
    fn miniatura_ausente_da_erro_legivel() {
        let mut e = entrada();
        e.arquivos.retain(|(n, _)| n != "img/2.jpg");
        let erro = gerar(&e).unwrap_err().to_string();
        assert!(erro.contains("img/2.jpg"), "{erro}");
    }

    #[test]
    fn relatorio_minimo_sem_listas() {
        let mut e = entrada();
        for k in [
            "acrescimos", "mudancas", "sincronizacao", "processamentos", "diferencas", "ocultacoes", "limitacoes", "anexos", "pacote",
            "selos_desligados", "relogios", "medidas", "modelos_ia", "rastreios", "ia_resumo", "referencias",
        ] {
            e.dados[k] = serde_json::json!([]);
        }
        let primeiro = e.dados["roteiro"][0].clone();
        e.dados["roteiro"] = serde_json::json!([primeiro]);
        e.arquivos.clear();
        let s = gerar(&e).unwrap();
        assert!(s.paginas >= 2);
        assert!(s.avisos.is_empty(), "{:?}", s.avisos);
        // sem anexos, o arquivável é o PDF/A-2b
        assert!(contem(&s.pdf, b"<pdfaid:part>2</pdfaid:part>") && contem(&s.pdf, b"<pdfaid:conformance>B</pdfaid:conformance>"));
        assert!(!contem(&s.pdf, b"/AFRelationship"));
    }

    #[test]
    fn sem_pdf_a_tambem_gera() {
        let mut e = entrada();
        e.pdf_a = false;
        let s = gerar(&e).unwrap();
        assert!(!contem(&s.pdf, b"pdfaid:part"));
    }

    // ---- além do protótipo

    /// Anexo pedido no modelo sem o arquivo: o erro diz qual.
    #[test]
    fn anexo_ausente_da_erro_com_o_nome() {
        let mut e = entrada();
        e.arquivos.retain(|(n, _)| n != "tecnico.json");
        let erro = gerar(&e).unwrap_err().to_string();
        assert!(erro.contains("tecnico.json"), "{erro}");
    }

    /// Saída de emergência (§10.3): padrão de arquivo recusado na exportação (aqui, PDF/A-2b com anexo, que o
    /// PDF/A-2 não aceita) não derruba o pacote: sai o PDF comum, com o motivo para o perito.
    #[test]
    fn pdf_a_recusado_sai_em_pdf_comum_com_aviso() {
        let e = entrada();
        let (doc, avisos) = compilar(&e).unwrap();
        assert!(avisos.is_empty());
        let s = exportar_com(&e, &doc, avisos, &[PdfStandard::A_2b]).unwrap();
        typst::comemo::evict(0);
        assert_eq!(s.avisos.len(), 1, "{:?}", s.avisos);
        assert!(s.avisos[0].starts_with("o relatório saiu em PDF comum, fora do padrão de arquivo (PDF/A): "), "{}", s.avisos[0]);
        assert!(s.pdf.starts_with(b"%PDF-") && !contem(&s.pdf, b"pdfaid:part") && s.paginas >= 5);
        // sem PDF/A pedido não há segunda tentativa: o erro sobe
        let mut comum = entrada();
        comum.pdf_a = false;
        let (doc, avisos) = compilar(&comum).unwrap();
        let erro = exportar_com(&comum, &doc, avisos, &[PdfStandard::A_2b]).unwrap_err().to_string();
        typst::comemo::evict(0);
        assert!(erro.contains("relatório em PDF (exportação)"), "{erro}");
    }

    /// Miniatura de 0 bytes, que não é imagem ou cortada no meio (render interrompido): erro com o nome do arquivo,
    /// nunca meia imagem no relatório.
    #[test]
    fn miniatura_invalida_da_erro_com_o_nome() {
        let inteira: &[u8] = include_bytes!("exemplo/img/2.jpg");
        let png: &[u8] = include_bytes!("exemplo/img/6.png");
        for (nome, bytes) in [("img/2.jpg", &inteira[..0]), ("img/2.jpg", b"lixo".as_slice()), ("img/2.jpg", &inteira[..2000]), ("img/2.jpg", &inteira[..inteira.len() - 2]), ("img/6.png", &png[..png.len() / 2])] {
            let mut e = entrada();
            e.arquivos.iter_mut().filter(|a| a.0 == nome).for_each(|a| a.1 = bytes.to_vec());
            let erro = gerar(&e).unwrap_err().to_string();
            assert!(erro.contains(&format!("imagem inválida ({nome})")), "{} bytes: {erro}", bytes.len());
        }
        // o que não é imagem não passa por essa conferência
        assert!(conferir_imagem("tecnico.json", b"").is_ok() && conferir_imagem("img/2.jpg", inteira).is_ok() && conferir_imagem("IMG/6.PNG", png).is_ok());
    }

    /// Texto colado de outro programa: controle e marca invisível não derrubam o PDF/A nem viram □; quebra de linha
    /// e tabulação ficam; o que tem desenho fica como está.
    #[test]
    fn controle_e_invisivel_saem_sem_derrubar_o_pdf_a() {
        let mut e = entrada();
        e.dados["roteiro"][1]["descricao"] = "a\u{0}b\u{7}c\u{2060}d\u{FE0F}e\r\nf\tg \u{200B}h\u{AD}i 😀\u{FE0F}".into();
        e.dados["caso"]["requisitante"] = "\u{FEFF}1ª Vara\u{1b}\u{FFFE} \u{E000}".into();
        let s = gerar(&e).unwrap();
        // só o que tinha desenho a mostrar vira □ com aviso
        assert_eq!(s.avisos, ["caracteres que as fontes do relatório não desenham foram trocados por □: \u{E000}😀"], "{:?}", s.avisos);
        assert!(contem(&s.pdf, b"<pdfaid:part>3</pdfaid:part>"), "saiu fora do PDF/A");
        let mut d = e.dados.clone();
        sanear(&mut d, &FONTES.iter().flat_map(|b| Font::iter(Bytes::new(*b))).collect::<Vec<_>>(), &mut Vec::new());
        assert_eq!(d["roteiro"][1]["descricao"], "abcde\nf\tg \u{200B}h\u{AD}i □");
        assert_eq!(d["caso"]["requisitante"], "1ª Vara □");
    }

    /// A data e o identificador vêm de quem chama: outro momento ou outro vídeo, outros bytes.
    #[test]
    fn momento_e_ident_entram_no_arquivo() {
        let a = gerar(&entrada()).unwrap().pdf;
        let mut e = entrada();
        e.momento = Utc.with_ymd_and_hms(2026, 11, 14, 0, 0, 0).unwrap();
        assert!(gerar(&e).unwrap().pdf != a);
        let mut e = entrada();
        e.ident = "outro".into();
        assert!(gerar(&e).unwrap().pdf != a);
    }
}
