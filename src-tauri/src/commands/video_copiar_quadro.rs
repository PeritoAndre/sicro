//! Copiar a imagem de um quadro do storyboard para a área de transferência do sistema.
//! Os pixels saem do arquivo do quadro (resolução cheia), lido pelo registro no banco do caso.
//! Linux com Wayland e controle de dados: pelo `wl-copy` (a oferta sobrevive ao leitor que corta e ao fim do SICRO);
//! todo o resto, e toda falha do `wl-copy`, pelo plugin (contrato-f1 (h), E-7).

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
    // decodificar, codificar e esperar o `wl-copy` fora da thread do runtime
    tauri::async_runtime::spawn_blocking(move || {
        let hoje = |q: &QuadroRgba| -> Result<()> {
            app.clipboard()
                .write_image(&tauri::image::Image::new(&q.rgba, q.largura, q.altura))
                .map_err(|e| SicroError::Io(std::io::Error::other(format!("área de transferência: {e}"))))
        };
        copiar_quadro(&PathBuf::from(&workspace_path), &frame_id, &|q| escrever_no_sistema(q, &hoje))
    })
    .await
    .map_err(|e| SicroError::Io(std::io::Error::other(format!("copiar quadro: {e}"))))?
}

#[cfg(target_os = "linux")]
fn escrever_no_sistema(q: &QuadroRgba, hoje: Escrever<'_>) -> Result<()> {
    let caminho = wl::escolher(&wl::Ambiente::do_processo(), &wl::sonda_real);
    wl::escrever(q, &caminho, wl::PRAZO, hoje).map(|_| ())
}

#[cfg(not(target_os = "linux"))]
fn escrever_no_sistema(q: &QuadroRgba, hoje: Escrever<'_>) -> Result<()> {
    hoje(q)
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

/// O caminho pelo `wl-copy` (só Linux). Ambiente, sonda e escritor entram por parâmetro: os testes passam os de
/// mentira e nunca tocam a área de transferência nem o compositor.
#[cfg(target_os = "linux")]
pub(crate) mod wl {
    use std::ffi::{OsStr, OsString};
    use std::io::Write;
    use std::os::unix::ffi::{OsStrExt, OsStringExt};
    use std::os::unix::fs::PermissionsExt;
    use std::path::{Path, PathBuf};
    use std::process::{Command, ExitStatus, Stdio};
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::mpsc;
    use std::time::{Duration, Instant};

    use wl_clipboard_rs::utils::PrimarySelectionCheckError;

    use super::{Escrever, QuadroRgba};
    use crate::error::{Result, SicroError};

    /// Prazo único para a escrita do PNG e a saída do processo de frente.
    pub(crate) const PRAZO: Duration = Duration::from_secs(5);
    /// Compositor que não responde à sonda = sem controle de dados.
    const PRAZO_SONDA: Duration = Duration::from_secs(2);

    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub(crate) enum Controle {
        Com,
        Sem,
    }

    /// `Ok(_)` ou sem assento: o protocolo está lá; faltar o protocolo ou qualquer outro erro: sem.
    pub(crate) fn controle_de(r: &std::result::Result<bool, PrimarySelectionCheckError>) -> Controle {
        match r {
            Ok(_) | Err(PrimarySelectionCheckError::NoSeats) => Controle::Com,
            Err(_) => Controle::Sem,
        }
    }

    /// Uma sonda viva por vez: a que ficou presa num compositor mudo não se acumula a cada cópia.
    static SONDA_VIVA: AtomicBool = AtomicBool::new(false);

    pub(crate) fn sonda_real() -> Controle {
        sonda_com(&|| controle_de(&wl_clipboard_rs::utils::is_primary_selection_supported()), PRAZO_SONDA)
    }

    pub(crate) fn sonda_com(perguntar: &'static (dyn Fn() -> Controle + Sync), prazo: Duration) -> Controle {
        if SONDA_VIVA.swap(true, Ordering::AcqRel) {
            return Controle::Sem;
        }
        let (tx, rx) = mpsc::channel();
        let sonda = std::thread::Builder::new().name("sonda-wayland".into()).spawn(move || {
            let _ = tx.send(perguntar());
            SONDA_VIVA.store(false, Ordering::Release);
        });
        if sonda.is_err() {
            SONDA_VIVA.store(false, Ordering::Release);
            return Controle::Sem;
        }
        rx.recv_timeout(prazo).unwrap_or(Controle::Sem)
    }

    #[derive(Default)]
    pub(crate) struct Ambiente {
        pub wayland_display: Option<OsString>,
        pub path: Option<OsString>,
        /// AppImage: a montagem some quando o SICRO fecha, e o `wl-copy` de fundo fica (fecho F1, item 3)
        pub appdir: Option<OsString>,
        pub ld_library_path: Option<OsString>,
        pub ld_preload: Option<OsString>,
    }

    impl Ambiente {
        pub(crate) fn do_processo() -> Ambiente {
            let v = std::env::var_os;
            Ambiente { wayland_display: v("WAYLAND_DISPLAY"), path: v("PATH"), appdir: v("APPDIR"), ld_library_path: v("LD_LIBRARY_PATH"), ld_preload: v("LD_PRELOAD") }
        }
    }

    /// Variáveis que o filho recebe diferentes do SICRO (`None` = sem a variável): com `APPDIR`, `LD_LIBRARY_PATH` e
    /// `LD_PRELOAD` sem as entradas de dentro da montagem. O resto do ambiente fica (`WAYLAND_DISPLAY`,
    /// `XDG_RUNTIME_DIR`).
    pub(crate) fn ambiente_do_filho(amb: &Ambiente) -> Vec<(OsString, Option<OsString>)> {
        let Some(appdir) = amb.appdir.as_deref().filter(|a| !a.is_empty()).map(Path::new) else { return Vec::new() };
        let fora = |p: &[u8]| !p.is_empty() && !Path::new(OsStr::from_bytes(p)).starts_with(appdir);
        // LD_LIBRARY_PATH separa por ':' (e ';'); LD_PRELOAD por ':' ou espaço (ld.so(8))
        let filtrar = |nome: &str, valor: &Option<OsString>, seps: &[u8]| {
            valor.as_ref().map(|v| {
                let resto: Vec<&[u8]> = v.as_bytes().split(|b| seps.contains(b)).filter(|p| fora(p)).collect();
                (OsString::from(nome), (!resto.is_empty()).then(|| OsString::from_vec(resto.join(&b':'))))
            })
        };
        [filtrar("LD_LIBRARY_PATH", &amb.ld_library_path, b":;"), filtrar("LD_PRELOAD", &amb.ld_preload, b": ")].into_iter().flatten().collect()
    }

    #[derive(Debug, Clone, Default, PartialEq, Eq)]
    pub(crate) struct WlCopy {
        /// caminho absoluto do executável
        pub bin: PathBuf,
        /// `PATH` do filho: só as entradas absolutas (o `wl-copy` chama `cat` por ele)
        pub path: OsString,
        /// `ambiente_do_filho`
        pub ambiente: Vec<(OsString, Option<OsString>)>,
    }

    #[derive(Debug, Clone, PartialEq, Eq)]
    pub(crate) enum Caminho {
        WlCopy(WlCopy),
        Hoje,
    }

    /// O primeiro arquivo regular executável `wl-copy` nas entradas absolutas do `PATH` (vazia, "." e relativas
    /// saltam: nada da pasta corrente, que pode ser a do caso).
    pub(crate) fn achar(path: Option<&OsStr>) -> Option<WlCopy> {
        let absolutas: Vec<PathBuf> = std::env::split_paths(path?).filter(|p| p.is_absolute()).collect();
        let executavel = |p: &PathBuf| std::fs::metadata(p).is_ok_and(|m| m.is_file() && m.permissions().mode() & 0o111 != 0);
        let bin = absolutas.iter().map(|d| d.join("wl-copy")).find(executavel)?;
        Some(WlCopy { bin, path: std::env::join_paths(&absolutas).ok()?, ambiente: Vec::new() })
    }

    /// `wl-copy` só com Wayland, controle de dados e o binário achado; a sonda só roda se o resto já serve.
    pub(crate) fn escolher(amb: &Ambiente, sonda: &dyn Fn() -> Controle) -> Caminho {
        if amb.wayland_display.as_deref().is_none_or(OsStr::is_empty) {
            return Caminho::Hoje;
        }
        match achar(amb.path.as_deref()) {
            Some(w) if sonda() == Controle::Com => Caminho::WlCopy(WlCopy { ambiente: ambiente_do_filho(amb), ..w }),
            _ => Caminho::Hoje,
        }
    }

    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub(crate) enum Via {
        WlCopy,
        Hoje,
    }

    /// Os campos vão no log, pelo `Debug`.
    #[derive(Debug)]
    #[allow(dead_code)]
    pub(crate) enum Falha {
        Executar(std::io::Error),
        Escrita(std::io::Error),
        Saida(ExitStatus),
        Prazo,
    }

    pub(crate) fn png_de(q: &QuadroRgba) -> Result<Vec<u8>> {
        use image::ImageEncoder as _;
        let mut png = Vec::new();
        image::codecs::png::PngEncoder::new(&mut png)
            .write_image(&q.rgba, q.largura, q.altura, image::ExtendedColorType::Rgba8)
            .map_err(|e| SicroError::Io(std::io::Error::other(format!("PNG do quadro: {e}"))))?;
        Ok(png)
    }

    /// Pelo caminho escolhido; qualquer falha do `wl-copy` cai no caminho de hoje.
    pub(crate) fn escrever(q: &QuadroRgba, caminho: &Caminho, prazo: Duration, hoje: Escrever<'_>) -> Result<Via> {
        if let Caminho::WlCopy(w) = caminho {
            match png_de(q).map(|png| rodar(w, png, prazo)) {
                Ok(Ok(())) => return Ok(Via::WlCopy),
                Ok(Err(f)) => tracing::warn!("wl-copy falhou ({f:?}); cópia pelo plugin"),
                Err(e) => tracing::warn!("{e}; cópia pelo plugin"),
            }
        }
        hoje(q).map(|_| Via::Hoje)
    }

    /// `wl-copy --type image/png` pelo caminho absoluto, em "/", com o `PATH` filtrado; stdout e stderr nulos (o
    /// processo de fundo herda o stderr: ler dele prenderia até outra cópia). O PNG vai por uma thread; o prazo
    /// cobre escrita e saída. Falha: mata o filho pelo PID e espera.
    pub(crate) fn rodar(w: &WlCopy, png: Vec<u8>, prazo: Duration) -> std::result::Result<(), Falha> {
        let inicio = Instant::now();
        let mut cmd = Command::new(&w.bin);
        for (k, v) in &w.ambiente {
            match v {
                Some(v) => cmd.env(k, v),
                None => cmd.env_remove(k),
            };
        }
        let mut filho = cmd
            .args(["--type", "image/png"])
            .current_dir("/")
            .env("PATH", &w.path)
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .map_err(Falha::Executar)?;
        let entrada = filho.stdin.take();
        let (tx, rx) = mpsc::channel();
        let escritor = std::thread::Builder::new().name("wl-copy-png".into()).spawn(move || {
            let r = match entrada {
                Some(mut e) => e.write_all(&png).and_then(|_| e.flush()),
                None => Err(std::io::Error::other("sem stdin")),
            };
            // `entrada` fecha aqui: o filho vê o fim
            let _ = tx.send(r);
        });
        let mut escrito = false;
        let r = match escritor {
            Err(e) => Err(Falha::Executar(e)),
            Ok(_) => loop {
                if !escrito {
                    match rx.try_recv() {
                        Ok(Ok(())) => escrito = true,
                        Ok(Err(e)) => break Err(Falha::Escrita(e)),
                        Err(mpsc::TryRecvError::Empty) => {}
                        Err(mpsc::TryRecvError::Disconnected) => break Err(Falha::Escrita(std::io::Error::other("escritor parou"))),
                    }
                }
                match filho.try_wait() {
                    Ok(Some(st)) if !st.success() => break Err(Falha::Saida(st)),
                    Ok(Some(_)) if escrito => break Ok(()),
                    // saiu com 0 e a escrita não acabou: o erro de escrita vem logo (pipe sem leitor)
                    Ok(_) => {}
                    Err(e) => break Err(Falha::Executar(e)),
                }
                if inicio.elapsed() >= prazo {
                    break Err(Falha::Prazo);
                }
                std::thread::sleep(Duration::from_millis(5));
            },
        };
        if r.is_err() {
            // pelo PID (o `Child` não sinaliza um PID já recolhido); o escritor, se um neto segura o pipe, fica solto
            let _ = filho.kill();
            let _ = filho.wait();
        }
        r
    }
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

/// Copiar quadro pelo `wl-copy` (contrato-f1 (k) P2). Os `wl-copy` são falsos, em `sh`, numa pasta temporária;
/// nenhum toca a área de transferência, e a sonda real nunca roda aqui.
#[cfg(all(test, target_os = "linux"))]
mod testes_wl {
    use super::wl::{self, Ambiente, Caminho, Controle, Via, WlCopy};
    use super::*;
    use std::cell::Cell;
    use std::ffi::{OsStr, OsString};
    use std::os::unix::fs::PermissionsExt;
    use std::time::{Duration, Instant};
    use wl_clipboard_rs::utils::PrimarySelectionCheckError as E;

    const PATH_FILHO: &str = "/usr/bin:/bin";

    /// Ruído: o PNG não comprime e passa do buffer do pipe (64 KiB).
    fn quadro(w: u32, h: u32) -> QuadroRgba {
        let mut x = 7u32;
        let rgba = (0..w * h * 4)
            .map(|i| {
                x = x.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                if i % 4 == 3 { 255 } else { (x >> 24) as u8 }
            })
            .collect();
        QuadroRgba { rgba, largura: w, altura: h }
    }

    fn script(caminho: &Path, corpo: &str, modo: u32) {
        std::fs::create_dir_all(caminho.parent().unwrap()).unwrap();
        std::fs::write(caminho, format!("#!/bin/sh\n{corpo}\n")).unwrap();
        std::fs::set_permissions(caminho, std::fs::Permissions::from_mode(modo)).unwrap();
    }

    fn falso(dir: &Path, corpo: &str) -> WlCopy {
        let bin = dir.join("bin").join("wl-copy");
        script(&bin, corpo, 0o755);
        WlCopy { bin, path: PATH_FILHO.into(), ..Default::default() }
    }

    /// Escreve pelo `wl-copy` falso; devolve a via, se o caminho de hoje foi chamado e o tempo.
    fn copiar(w: WlCopy, q: &QuadroRgba) -> (Via, bool, Duration) {
        let chamado = Cell::new(false);
        let t0 = Instant::now();
        let via = wl::escrever(q, &Caminho::WlCopy(w), wl::PRAZO, &|_| {
            chamado.set(true);
            Ok(())
        })
        .unwrap();
        (via, chamado.get(), t0.elapsed())
    }

    fn existe(pid: &str) -> bool {
        Path::new("/proc").join(pid.trim()).exists()
    }

    // (1) escolha pela tabela

    #[test]
    fn p2_escolha_pela_tabela() {
        let tmp = tempfile::tempdir().unwrap();
        let com = tmp.path().join("com");
        let sem = tmp.path().join("sem");
        script(&com.join("wl-copy"), "exit 0", 0o755);
        std::fs::create_dir_all(&sem).unwrap();
        let achado = WlCopy { bin: com.join("wl-copy"), path: com.clone().into_os_string(), ..Default::default() };
        for wayland in [Some("wayland-1"), Some(""), None] {
            for controle in [Ok(true), Ok(false), Err(E::NoSeats), Err(E::MissingProtocol), Err(E::SocketOpenError(std::io::Error::other("x")))] {
                for dir in [&com, &sem] {
                    let amb = Ambiente { wayland_display: wayland.map(OsString::from), path: Some(dir.clone().into_os_string()), ..Default::default() };
                    let sondas = Cell::new(0);
                    let c = wl::controle_de(&controle);
                    let escolhido = wl::escolher(&amb, &|| {
                        sondas.set(sondas.get() + 1);
                        c
                    });
                    let serve = wayland.is_some_and(|w| !w.is_empty()) && matches!(controle, Ok(_) | Err(E::NoSeats)) && dir == &com;
                    let esperado = if serve { Caminho::WlCopy(achado.clone()) } else { Caminho::Hoje };
                    assert_eq!(escolhido, esperado, "{wayland:?} {controle:?} {dir:?}");
                    // a sonda (que abre conexão com o compositor) só quando Wayland e o binário já servem
                    assert_eq!(sondas.get(), u32::from(wayland.is_some_and(|w| !w.is_empty()) && dir == &com), "{wayland:?} {dir:?}");
                }
            }
        }
        // sem PATH
        let amb = Ambiente { wayland_display: Some("wayland-1".into()), path: None, ..Default::default() };
        assert_eq!(wl::escolher(&amb, &|| Controle::Com), Caminho::Hoje);
    }

    /// Revisão do P2: a sonda presa não se acumula. Enquanto uma está viva, a próxima cópia nem abre outra (sem
    /// controle, caminho de hoje); quando ela solta, a sonda volta a perguntar.
    #[test]
    fn p2_sonda_presa_nao_acumula() {
        use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
        static CHAMADAS: AtomicU32 = AtomicU32::new(0);
        static SOLTA: AtomicBool = AtomicBool::new(false);
        fn presa() -> Controle {
            CHAMADAS.fetch_add(1, Ordering::SeqCst);
            while !SOLTA.load(Ordering::SeqCst) {
                std::thread::sleep(Duration::from_millis(5));
            }
            Controle::Com
        }
        let curto = Duration::from_millis(100);
        assert_eq!(wl::sonda_com(&presa, curto), Controle::Sem);
        assert_eq!(wl::sonda_com(&presa, curto), Controle::Sem);
        assert_eq!(CHAMADAS.load(Ordering::SeqCst), 1, "uma sonda viva só");
        SOLTA.store(true, Ordering::SeqCst);
        let t0 = Instant::now();
        loop {
            // a presa termina e libera a vaga
            if wl::sonda_com(&presa, Duration::from_secs(2)) == Controle::Com {
                break;
            }
            assert!(t0.elapsed() < Duration::from_secs(5), "a vaga não voltou");
            std::thread::sleep(Duration::from_millis(10));
        }
        assert!(CHAMADAS.load(Ordering::SeqCst) >= 2);
    }

    // (2) achar: só entradas absolutas, rodando num processo filho com a pasta corrente = a pasta dos falsos

    const FILHO: &str = "SICRO_P2_FILHO_ACHAR";

    #[test]
    fn p2_acha_so_nas_entradas_absolutas() {
        let tmp = tempfile::tempdir().unwrap();
        let d = tmp.path().canonicalize().unwrap();
        let marca = |nome: &str| format!("echo x > '{}'", d.join(nome).display());
        script(&d.join("wl-copy"), &marca("marca-corrente"), 0o755); // "" e "."
        script(&d.join("rel").join("wl-copy"), &marca("marca-relativa"), 0o755);
        script(&d.join("naoexec").join("wl-copy"), &marca("marca-naoexec"), 0o644);
        std::fs::create_dir_all(d.join("pasta").join("wl-copy")).unwrap();
        let abs = d.join("abs");
        let saida = d.join("marca-absoluta");
        script(
            &abs.join("wl-copy"),
            &format!(
                "{{ echo \"$PATH\"; pwd; echo \"$@\"; echo \"$WAYLAND_DISPLAY\"; echo \"$XDG_RUNTIME_DIR\"; }} > '{0}'; cat > /dev/null; exit 0",
                saida.display()
            ),
            0o755,
        );
        let st = std::process::Command::new(std::env::current_exe().unwrap())
            .args(["--exact", "commands::video_copiar_quadro::testes_wl::p2_filho_achar", "--test-threads=1", "--nocapture"])
            .current_dir(&d)
            .env(FILHO, &d)
            // nomes de mentira: o falso só os imprime; o de verdade precisa deles para achar o compositor
            .env("WAYLAND_DISPLAY", "sicro-p2-falso")
            .env("XDG_RUNTIME_DIR", &d)
            .status()
            .unwrap();
        assert!(st.success(), "o filho falhou: {st}");
        for m in ["marca-corrente", "marca-relativa", "marca-naoexec"] {
            assert!(!d.join(m).exists(), "{m}");
        }
        let linhas: Vec<String> = std::fs::read_to_string(&saida).unwrap().lines().map(String::from).collect();
        let path_filho = format!("{0}/naoexec:{0}/pasta:{0}/abs:/usr/bin:/bin", d.display());
        let runtime = d.display().to_string();
        assert_eq!(linhas, [path_filho.as_str(), "/", "--type image/png", "sicro-p2-falso", runtime.as_str()]);
    }

    /// Só faz algo chamado por `p2_acha_so_nas_entradas_absolutas`.
    #[test]
    fn p2_filho_achar() {
        let Some(d) = std::env::var_os(FILHO).map(PathBuf::from) else { return };
        assert_eq!(std::env::current_dir().unwrap(), d);
        let path = OsString::from(format!(":.:rel:{0}/naoexec:{0}/pasta:{0}/abs:/usr/bin:/bin", d.display()));
        let w = wl::achar(Some(&path)).expect("achado");
        assert_eq!(w.bin, d.join("abs").join("wl-copy"));
        assert_eq!(w.path, OsStr::new(&format!("{0}/naoexec:{0}/pasta:{0}/abs:/usr/bin:/bin", d.display())));
        wl::rodar(&w, vec![1, 2, 3], wl::PRAZO).unwrap();
        // só relativas: nada
        assert_eq!(wl::achar(Some(OsStr::new(":.:rel"))), None);
    }

    // fecho F1, item 3: o `wl-copy` de fundo não herda as bibliotecas da montagem do AppImage

    #[test]
    fn p2_ambiente_do_filho_sem_a_montagem_do_appimage() {
        let amb = |appdir: Option<&str>, lib: Option<&str>, pre: Option<&str>| Ambiente {
            appdir: appdir.map(OsString::from),
            ld_library_path: lib.map(OsString::from),
            ld_preload: pre.map(OsString::from),
            ..Default::default()
        };
        let o = |s: &str| Some(OsString::from(s));
        let m = "/tmp/.mount_SICROab";
        // sem APPDIR: nada muda (fora do AppImage o ambiente é o do usuário)
        assert_eq!(wl::ambiente_do_filho(&amb(None, Some("/tmp/.mount_SICROab/usr/lib"), Some("/x.so"))), []);
        assert_eq!(wl::ambiente_do_filho(&amb(Some(""), Some("/a"), None)), []);
        // com APPDIR: saem as entradas de dentro da montagem (por componente: ".mount_SICROabc" é outra pasta)
        let v = wl::ambiente_do_filho(&amb(Some(m), Some("/tmp/.mount_SICROab/usr/lib::/usr/lib:/tmp/.mount_SICROabc/lib;/tmp/.mount_SICROab"), Some("/tmp/.mount_SICROab/usr/lib/libgtk3-nocsd.so.0 /opt/x.so")));
        assert_eq!(v, [("LD_LIBRARY_PATH".into(), o("/usr/lib:/tmp/.mount_SICROabc/lib")), ("LD_PRELOAD".into(), o("/opt/x.so"))]);
        // tudo de dentro: sem a variável
        let v = wl::ambiente_do_filho(&amb(Some(m), Some("/tmp/.mount_SICROab/usr/lib"), Some("/tmp/.mount_SICROab/lib/a.so:/tmp/.mount_SICROab/lib/b.so")));
        assert_eq!(v, [("LD_LIBRARY_PATH".into(), None), ("LD_PRELOAD".into(), None)]);
        // a escolha leva o ambiente do filho
        let tmp = tempfile::tempdir().unwrap();
        script(&tmp.path().join("wl-copy"), "exit 0", 0o755);
        let a = Ambiente { wayland_display: o("wayland-1"), path: Some(tmp.path().into()), ..amb(Some(m), Some("/tmp/.mount_SICROab/usr/lib:/usr/lib"), None) };
        let Caminho::WlCopy(w) = wl::escolher(&a, &|| Controle::Com) else { panic!() };
        assert_eq!(w.ambiente, [("LD_LIBRARY_PATH".into(), o("/usr/lib"))]);
    }

    const FILHO_APPIMAGE: &str = "SICRO_P2_FILHO_APPIMAGE";

    /// O processo de verdade: um SICRO "de AppImage" (filho deste teste com `APPDIR`, `LD_LIBRARY_PATH` e `LD_PRELOAD`
    /// apontando para a montagem) chama o `wl-copy` falso, que grava o ambiente que recebeu.
    #[test]
    fn p2_wl_copy_de_fundo_sem_as_bibliotecas_da_montagem() {
        let tmp = tempfile::tempdir().unwrap();
        let d = tmp.path().canonicalize().unwrap();
        let montagem = d.join("mnt");
        let saida = d.join("ambiente");
        script(
            &d.join("abs").join("wl-copy"),
            &format!(
                "{{ echo \"L=$LD_LIBRARY_PATH\"; echo \"P=${{LD_PRELOAD-sem}}\"; echo \"W=$WAYLAND_DISPLAY\"; echo \"X=$XDG_RUNTIME_DIR\"; }} > '{}'; cat > /dev/null; exit 0",
                saida.display()
            ),
            0o755,
        );
        let st = std::process::Command::new(std::env::current_exe().unwrap())
            .args(["--exact", "commands::video_copiar_quadro::testes_wl::p2_filho_appimage", "--test-threads=1", "--nocapture"])
            .env(FILHO_APPIMAGE, &d)
            .env("PATH", format!("{}:/usr/bin:/bin", d.join("abs").display()))
            .env("APPDIR", &montagem)
            .env("LD_LIBRARY_PATH", format!("{}/usr/lib:/usr/lib", montagem.display()))
            // inexistente: o ld.so só avisa e segue
            .env("LD_PRELOAD", montagem.join("usr/lib/libgancho.so"))
            .env("WAYLAND_DISPLAY", "sicro-p2-falso")
            .env("XDG_RUNTIME_DIR", &d)
            .status()
            .unwrap();
        assert!(st.success(), "o filho falhou: {st}");
        let linhas: Vec<String> = std::fs::read_to_string(&saida).unwrap().lines().map(String::from).collect();
        assert_eq!(linhas, ["L=/usr/lib".to_string(), "P=sem".into(), "W=sicro-p2-falso".into(), format!("X={}", d.display())]);
    }

    /// Só faz algo chamado por `p2_wl_copy_de_fundo_sem_as_bibliotecas_da_montagem`.
    #[test]
    fn p2_filho_appimage() {
        if std::env::var_os(FILHO_APPIMAGE).is_none() {
            return;
        }
        let Caminho::WlCopy(w) = wl::escolher(&Ambiente::do_processo(), &|| Controle::Com) else { panic!("sem wl-copy") };
        wl::rodar(&w, vec![1, 2, 3], wl::PRAZO).unwrap();
    }

    // (3) o processo

    #[test]
    fn p2_wl_copy_le_tudo_e_sai_0() {
        let tmp = tempfile::tempdir().unwrap();
        let png = tmp.path().join("saida.png");
        let q = quadro(301, 203);
        let (via, hoje, _) = copiar(falso(tmp.path(), &format!("cat > '{}'; exit 0", png.display())), &q);
        assert_eq!((via, hoje), (Via::WlCopy, false));
        let img = image::ImageReader::open(&png).unwrap().with_guessed_format().unwrap();
        assert_eq!(img.format(), Some(image::ImageFormat::Png));
        let img = img.decode().unwrap().to_rgba8();
        assert_eq!((img.width(), img.height()), (301, 203));
        assert_eq!(img.into_raw(), q.rgba);
    }

    #[test]
    fn p2_wl_copy_sai_1() {
        let tmp = tempfile::tempdir().unwrap();
        let (via, hoje, _) = copiar(falso(tmp.path(), "cat > /dev/null; exit 1"), &quadro(301, 203));
        assert_eq!((via, hoje), (Via::Hoje, true));
    }

    #[test]
    fn p2_wl_copy_que_dorme_sem_ler_morre_no_prazo() {
        let tmp = tempfile::tempdir().unwrap();
        let pid = tmp.path().join("pid");
        let (via, hoje, t) = copiar(falso(tmp.path(), &format!("echo $$ > '{}'; exec sleep 30", pid.display())), &quadro(301, 203));
        assert_eq!((via, hoje), (Via::Hoje, true));
        assert!(t >= wl::PRAZO && t < Duration::from_secs(7), "{t:?}");
        let pid = std::fs::read_to_string(&pid).unwrap();
        assert!(!existe(&pid), "o falso {pid} continua vivo");
    }

    #[test]
    fn p2_wl_copy_sai_0_sem_ler() {
        let tmp = tempfile::tempdir().unwrap();
        let q = quadro(301, 203);
        assert!(wl::png_de(&q).unwrap().len() > 65_536, "passa do buffer do pipe");
        let (via, hoje, _) = copiar(falso(tmp.path(), "exit 0"), &q);
        assert_eq!((via, hoje), (Via::Hoje, true));
    }

    #[test]
    fn p2_wl_copy_com_neto_de_stderr_herdado() {
        let tmp = tempfile::tempdir().unwrap();
        let (png, neto) = (tmp.path().join("saida.png"), tmp.path().join("neto"));
        let corpo = format!("cat > '{}'; sleep 30 & echo $! > '{}'; exit 0", png.display(), neto.display());
        let (via, hoje, t) = copiar(falso(tmp.path(), &corpo), &quadro(301, 203));
        let neto = std::fs::read_to_string(&neto).unwrap();
        let vivo = existe(&neto);
        // o neto é nosso: morto pelo PID
        std::process::Command::new("/bin/sh").args(["-c", &format!("kill {}", neto.trim())]).status().unwrap();
        assert_eq!((via, hoje), (Via::WlCopy, false));
        assert!(t < Duration::from_secs(2), "{t:?}");
        assert!(vivo, "o neto segurava o stderr enquanto voltamos");
        assert!(image::open(&png).is_ok());
    }

    #[test]
    fn p2_sem_wl_copy_vai_pelo_caminho_de_hoje() {
        let tmp = tempfile::tempdir().unwrap();
        let chamado = Cell::new(false);
        let q = quadro(4, 4);
        assert_eq!(wl::escrever(&q, &Caminho::Hoje, wl::PRAZO, &|_| { chamado.set(true); Ok(()) }).unwrap(), Via::Hoje);
        assert!(chamado.get());
        // binário que some entre achar e rodar: erro de execução, caminho de hoje
        let w = WlCopy { bin: tmp.path().join("nao-existe"), path: PATH_FILHO.into(), ..Default::default() };
        assert_eq!(copiar(w, &q).0, Via::Hoje);
        // o caminho de hoje que falha: o erro dele volta
        let r = wl::escrever(&q, &Caminho::Hoje, wl::PRAZO, &|_| Err(SicroError::Io(std::io::Error::other("sem servidor"))));
        assert!(matches!(r, Err(SicroError::Io(_))));
    }

    // (4) quadro 4K: tamanho do PNG e tempo (build de teste)

    #[test]
    fn p2_quadro_4k_pelo_wl_copy() {
        let tmp = tempfile::tempdir().unwrap();
        let png = tmp.path().join("saida.png");
        let q = quadro(3840, 2160);
        let t0 = Instant::now();
        let bytes = wl::png_de(&q).unwrap();
        let codificar = t0.elapsed();
        let (via, hoje, t) = copiar(falso(tmp.path(), &format!("cat > '{}'; exit 0", png.display())), &q);
        assert_eq!((via, hoje), (Via::WlCopy, false));
        let img = image::open(&png).unwrap();
        assert_eq!((img.width(), img.height()), (3840, 2160));
        println!(
            "4K ruído: PNG {:.1} MB; codificar {:.0} ms; codificar + wl-copy falso {:.0} ms",
            bytes.len() as f64 / 1e6,
            codificar.as_secs_f64() * 1e3,
            t.as_secs_f64() * 1e3
        );
    }

    /// Com um compositor sem tela (weston/sway/cage), apontado por `WAYLAND_DISPLAY` só neste processo: a sonda real e
    /// o `wl-copy` de verdade; a oferta sobrevive ao leitor que corta e ao fim do processo.
    #[test]
    #[ignore = "fecho F1: compositor sem tela"]
    fn p2_compositor_sem_tela() {
        let alvo = std::env::var_os("SICRO_P2_WAYLAND_SEM_TELA").expect("aponte SICRO_P2_WAYLAND_SEM_TELA para o compositor sem tela");
        assert_eq!(std::env::var_os("WAYLAND_DISPLAY"), Some(alvo), "WAYLAND_DISPLAY tem de ser o compositor sem tela");
        assert_eq!(wl::sonda_real(), Controle::Com);
        let Caminho::WlCopy(w) = wl::escolher(&Ambiente::do_processo(), &wl::sonda_real) else { panic!("sem wl-copy") };
        assert_eq!(copiar(w, &quadro(64, 48)).0, Via::WlCopy);
    }
}
