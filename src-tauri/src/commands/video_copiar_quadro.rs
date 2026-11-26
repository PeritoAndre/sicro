//! Copiar a imagem de um quadro do storyboard para a área de transferência do sistema.
//! Os pixels saem do arquivo do quadro (resolução cheia), lido pelo registro no banco do caso.

use std::path::{Component, Path, PathBuf};

use tauri::AppHandle;
use tauri_plugin_clipboard_manager::ClipboardExt;
use uuid::Uuid;

use crate::database::connection::open_connection;
use crate::database::repositories::video_repo;
use crate::error::{Result, SicroError};
use crate::workspace::manifest::Manifest;
use crate::workspace::paths::{resolver_relativo, sqlite_path};

/// Quadro decodificado em RGBA 8 bits, como o plugin pede.
pub struct QuadroRgba {
    pub rgba: Vec<u8>,
    pub largura: u32,
    pub altura: u32,
}

#[tauri::command]
pub async fn copy_storyboard_frame_image(
    app: AppHandle,
    workspace_path: String,
    frame_id: String,
) -> Result<()> {
    copiar_quadro(&PathBuf::from(&workspace_path), &frame_id, &|q| {
        app.clipboard()
            .write_image(&tauri::image::Image::new(&q.rgba, q.largura, q.altura))
            .map_err(|e| SicroError::Io(std::io::Error::other(format!("área de transferência: {e}"))))
    })
}

type Escrever<'a> = &'a dyn Fn(&QuadroRgba) -> Result<()>;

pub(crate) fn copiar_quadro(ws: &Path, frame_id: &str, escrever: Escrever<'_>) -> Result<()> {
    let q = ler_quadro(ws, frame_id)?;
    escrever(&q)
}

pub(crate) fn ler_quadro(ws: &Path, frame_id: &str) -> Result<QuadroRgba> {
    let occ = Manifest::read(ws)?.occurrence_id;
    let conn = open_connection(&sqlite_path(ws))?;
    let id = Uuid::parse_str(frame_id)
        .map_err(|e| SicroError::Validation(format!("frame_id inválido: {e}")))?;
    let frame = video_repo::find_storyboard_by_id(&conn, &id)?
        .filter(|f| f.occurrence_id == occ)
        .ok_or_else(|| SicroError::Validation(format!("quadro {id} não encontrado neste caso")))?;
    let caminho = dentro_do_caso(ws, &frame.output_path)?;
    let ilegivel = |e: &dyn std::fmt::Display| {
        SicroError::Filesystem(format!("imagem do quadro ilegível ({}): {e}", caminho.display()))
    };
    // formato pelo conteúdo, não pela extensão
    let img = image::ImageReader::open(&caminho)?
        .with_guessed_format()?
        .decode()
        .map_err(|e| ilegivel(&e))?
        .to_rgba8();
    let (largura, altura) = img.dimensions();
    Ok(QuadroRgba { rgba: img.into_raw(), largura, altura })
}

/// Arquivo do registro, só se for relativo e ficar dentro da pasta do caso (também depois dos links).
fn dentro_do_caso(ws: &Path, rel: &str) -> Result<PathBuf> {
    let fora = || SicroError::Validation(format!("caminho do quadro fora da pasta do caso: {rel}"));
    let p = Path::new(rel);
    if rel.is_empty() || p.components().any(|c| !matches!(c, Component::Normal(_) | Component::CurDir)) {
        return Err(fora());
    }
    let abs = resolver_relativo(ws, rel);
    if !abs.is_file() {
        return Err(SicroError::Filesystem(format!("arquivo do quadro ausente: {}", abs.display())));
    }
    let (real, raiz) = (abs.canonicalize()?, ws.canonicalize()?);
    if !real.starts_with(&raiz) {
        return Err(fora());
    }
    Ok(real)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::database::migrations::run_migrations;
    use crate::models::{NewOccurrenceInput, VideoStoryboardFrame};
    use chrono::Utc;
    use std::cell::RefCell;

    fn caso() -> (tempfile::TempDir, PathBuf) {
        let tmp = tempfile::tempdir().unwrap();
        let ws = crate::workspace::create::create_workspace(NewOccurrenceInput::default(), tmp.path())
            .unwrap()
            .path;
        (tmp, ws)
    }

    /// Registra um quadro apontando para `rel`; `outro_caso` grava com outra ocorrência.
    fn registrar(ws: &Path, rel: &str, outro_caso: bool) -> Uuid {
        let mut conn = open_connection(&sqlite_path(ws)).unwrap();
        run_migrations(&mut conn).unwrap();
        let occ = if outro_caso {
            conn.pragma_update(None, "foreign_keys", "OFF").unwrap();
            Uuid::new_v4()
        } else {
            Manifest::read(ws).unwrap().occurrence_id
        };
        let agora = Utc::now();
        let f = VideoStoryboardFrame {
            id: Uuid::new_v4(),
            occurrence_id: occ,
            media_hash: "ab".repeat(32),
            event_id: None,
            export_id: None,
            title: "Frame".into(),
            caption: String::new(),
            notes: String::new(),
            requested_timestamp_s: 1.0,
            actual_timestamp_s: Some(1.0),
            delta_s: None,
            observed_frame_index: None,
            estimated_total_frames: None,
            frame_index_is_estimated: true,
            pts: None,
            time_base: None,
            output_path: rel.into(),
            sidecar_json_path: None,
            reviewed: false,
            created_at: agora,
            updated_at: agora,
        };
        video_repo::insert_storyboard_frame(&conn, &f).unwrap();
        f.id
    }

    fn gravar_png_rgb(caminho: &Path, w: u32, h: u32) -> Vec<u8> {
        std::fs::create_dir_all(caminho.parent().unwrap()).unwrap();
        let img = image::RgbImage::from_fn(w, h, |x, y| image::Rgb([(x * 40) as u8, (y * 60) as u8, 200]));
        img.save(caminho).unwrap();
        img.pixels().flat_map(|p| [p[0], p[1], p[2], 255]).collect()
    }

    fn copiado(ws: &Path, id: &Uuid) -> (Result<()>, Option<(Vec<u8>, u32, u32)>) {
        let guardado = RefCell::new(None);
        let r = copiar_quadro(ws, &id.to_string(), &|q| {
            *guardado.borrow_mut() = Some((q.rgba.clone(), q.largura, q.altura));
            Ok(())
        });
        (r, guardado.into_inner())
    }

    #[test]
    fn png_da_coleta_vai_inteiro_em_rgba_e_o_arquivo_nao_muda() {
        let (_t, ws) = caso();
        let rel = "Mídias/Vídeos/Quadros/frame_1000ms.png";
        let esperado = gravar_png_rgb(&ws.join(rel), 5, 3);
        let antes = std::fs::read(ws.join(rel)).unwrap();
        let id = registrar(&ws, rel, false);
        let (r, q) = copiado(&ws, &id);
        r.unwrap();
        assert_eq!(q, Some((esperado, 5, 3)));
        assert_eq!(std::fs::read(ws.join(rel)).unwrap(), antes);
    }

    #[test]
    fn png_de_16_bits_vira_rgba_8() {
        let (_t, ws) = caso();
        let rel = "q16.png";
        let img = image::ImageBuffer::<image::Rgb<u16>, _>::from_fn(2, 2, |x, _| image::Rgb([if x == 0 { 0 } else { 65535 }, 0, 65535]));
        img.save(ws.join(rel)).unwrap();
        let id = registrar(&ws, rel, false);
        let (r, q) = copiado(&ws, &id);
        r.unwrap();
        let (px, w, h) = q.unwrap();
        assert_eq!((w, h), (2, 2));
        assert_eq!(&px[..8], &[0, 0, 255, 255, 255, 0, 255, 255]);
    }

    #[test]
    fn quadro_de_outro_caso_e_recusado() {
        let (_t, ws) = caso();
        let rel = "q.png";
        gravar_png_rgb(&ws.join(rel), 2, 2);
        let id = registrar(&ws, rel, true);
        let (r, q) = copiado(&ws, &id);
        assert!(matches!(&r, Err(SicroError::Validation(m)) if m.contains("não encontrado")), "{r:?}");
        assert!(q.is_none());
    }

    #[test]
    fn caminho_fora_da_pasta_do_caso_e_recusado() {
        let (tmp, ws) = caso();
        let fora = tmp.path().join("fora.png");
        gravar_png_rgb(&fora, 2, 2);
        // o que não existe também: a regra vale antes de olhar o disco
        for rel in ["../fora.png".to_string(), "../nao-existe.png".into(), fora.to_string_lossy().into_owned()] {
            let id = registrar(&ws, &rel, false);
            let (r, q) = copiado(&ws, &id);
            assert!(matches!(&r, Err(SicroError::Validation(m)) if m.contains("fora da pasta")), "{rel}: {r:?}");
            assert!(q.is_none());
        }
    }

    #[cfg(unix)]
    #[test]
    fn link_que_sai_do_caso_e_recusado() {
        let (tmp, ws) = caso();
        let fora = tmp.path().join("fora.png");
        gravar_png_rgb(&fora, 2, 2);
        std::os::unix::fs::symlink(&fora, ws.join("link.png")).unwrap();
        let id = registrar(&ws, "link.png", false);
        let (r, _) = copiado(&ws, &id);
        assert!(matches!(&r, Err(SicroError::Validation(m)) if m.contains("fora da pasta")), "{r:?}");
    }

    #[test]
    fn arquivo_ausente_ou_ilegivel_da_erro_de_arquivo() {
        let (_t, ws) = caso();
        let id = registrar(&ws, "sumiu.png", false);
        let (r, q) = copiado(&ws, &id);
        assert!(matches!(&r, Err(SicroError::Filesystem(m)) if m.contains("ausente")), "{r:?}");
        assert!(q.is_none());
        std::fs::write(ws.join("lixo.png"), b"nao e png").unwrap();
        let id = registrar(&ws, "lixo.png", false);
        let (r, q) = copiado(&ws, &id);
        assert!(matches!(&r, Err(SicroError::Filesystem(m)) if m.contains("ilegível")), "{r:?}");
        assert!(q.is_none());
    }

    /// Bancada: `cargo test --lib custo_de_ler_quadro -- --ignored --nocapture`. Quadro com ruído (pior caso do
    /// PNG); mede ler+decodificar e a recodificação em PNG que o arboard faz no Linux/Windows (mesmo PngEncoder).
    #[test]
    #[ignore]
    fn custo_de_ler_quadro() {
        use image::ImageEncoder as _;
        let (_t, ws) = caso();
        for (w, h) in [(1920u32, 1080u32), (3840, 2160)] {
            let rel = format!("q{w}.png");
            let mut x = 12345u32;
            let img = image::RgbImage::from_fn(w, h, |i, j| {
                x = x.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                let base = ((i / 8 + j / 8) % 256) as u8;
                image::Rgb([base.wrapping_add((x >> 28) as u8), base, base.wrapping_sub((x >> 29) as u8)])
            });
            img.save(ws.join(&rel)).unwrap();
            let id = registrar(&ws, &rel, false);
            let mut ler = Vec::new();
            let mut cod = Vec::new();
            let mut bytes = 0;
            for _ in 0..5 {
                let t0 = std::time::Instant::now();
                let q = ler_quadro(&ws, &id.to_string()).unwrap();
                ler.push(t0.elapsed().as_secs_f64() * 1e3);
                bytes = q.rgba.len();
                let t1 = std::time::Instant::now();
                let mut png = Vec::new();
                image::codecs::png::PngEncoder::new(&mut png)
                    .write_image(&q.rgba, q.largura, q.altura, image::ExtendedColorType::Rgba8)
                    .unwrap();
                cod.push(t1.elapsed().as_secs_f64() * 1e3);
            }
            ler.sort_by(f64::total_cmp);
            cod.sort_by(f64::total_cmp);
            let arquivo = std::fs::metadata(ws.join(&rel)).unwrap().len();
            println!(
                "{w}x{h}: arquivo {:.1} MB; RGBA {:.1} MiB; ler+decodificar mediana {:.0} ms (min {:.0}, max {:.0}); recodificar PNG mediana {:.0} ms",
                arquivo as f64 / 1e6, bytes as f64 / 1048576.0, ler[2], ler[0], ler[4], cod[2]
            );
            assert_eq!(bytes, (w * h * 4) as usize);
        }
    }

    #[test]
    fn falha_da_area_de_transferencia_volta_como_erro() {
        let (_t, ws) = caso();
        gravar_png_rgb(&ws.join("q.png"), 2, 2);
        let id = registrar(&ws, "q.png", false);
        let r = copiar_quadro(&ws, &id.to_string(), &|_| Err(SicroError::Io(std::io::Error::other("sem servidor"))));
        assert!(matches!(r, Err(SicroError::Io(_))));
    }
}
