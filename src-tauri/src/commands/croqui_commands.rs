//! Comandos Tauri do módulo Croqui (viário, corporal e planta). O schema do
//! `doc` vive no frontend; Rust trata o envelope como JSON opaco.

use std::path::{Path, PathBuf};

use base64::Engine as _;
use chrono::Utc;
use uuid::Uuid;

use crate::database::connection::open_connection;
use crate::database::migrations::run_migrations;
use crate::database::repositories::{croqui_repo, occurrence_repo};
use crate::error::{Result, SicroError};
use crate::filesystem::atomic_write_bytes;
use crate::hashing::sha256::{sha256_bytes, sha256_file};
use crate::image_processing::lens_correction::{
    apply_radial_correction, coefficients_for_intensity, crop as crop_image, CropRect,
};
use crate::models::{Croqui, CroquiDoc, CroquiStatus, ExportCroquiPngInput, NewCroquiInput};
use crate::workspace::manifest::Manifest;
use crate::workspace::paths::{REL_CROQUIS_BACKGROUNDS, REL_CROQUIS_DOCS, REL_CROQUIS_EXPORTS, REL_CROQUIS_THUMBS, dir_croquis_backgrounds, dir_croquis_exports, dir_croquis_thumbs, resolver_relativo, sqlite_path};

const CURRENT_SCHEMA_VERSION: &str = "0.1";

#[tauri::command]
pub async fn create_croqui(
    workspace_path: String,
    input: NewCroquiInput,
) -> Result<CroquiDoc> {
    let ws = PathBuf::from(&workspace_path);
    let manifest = Manifest::read(&ws)?;

    let mut conn = open_connection(&sqlite_path(&ws))?;
    run_migrations(&mut conn)?;

    let now = Utc::now();
    let id = Uuid::new_v4();

    // "corporal" = carta de lesões (.sicrocorpo); "planta" = planta baixa
    // (.sicroplanta); "odonto" = odontograma (.sicroodonto); "veterinaria" =
    // croqui veterinário (.sicrovet); "viario" (default) = croqui de via (.sicrocroqui).
    let kind = match input.kind.as_deref() {
        Some("corporal") => "corporal",
        Some("planta") => "planta",
        Some("odonto") => "odonto",
        Some("veterinaria") => "veterinaria",
        _ => "viario",
    };
    let (relative_path, default_title) = match kind {
        "corporal" => (
            format!("{REL_CROQUIS_DOCS}/corpo_{}.sicrocorpo", id),
            format!("Croqui de Medicina Legal {}", &id.to_string()[..8]),
        ),
        "veterinaria" => (
            format!("{REL_CROQUIS_DOCS}/vet_{}.sicrovet", id),
            format!("Croqui de Medicina Veterinária {}", &id.to_string()[..8]),
        ),
        "odonto" => (
            format!("{REL_CROQUIS_DOCS}/odonto_{}.sicroodonto", id),
            format!("Croqui de Odontologia Legal {}", &id.to_string()[..8]),
        ),
        "planta" => (
            format!("{REL_CROQUIS_DOCS}/planta_{}.sicroplanta", id),
            format!("Croqui de planta {}", &id.to_string()[..8]),
        ),
        _ => (
            format!("{REL_CROQUIS_DOCS}/croqui_{}.sicrocroqui", id),
            format!("Croqui {}", &id.to_string()[..8]),
        ),
    };

    let croqui = Croqui {
        id,
        occurrence_id: manifest.occurrence_id,
        title: if input.title.trim().is_empty() {
            default_title
        } else {
            input.title.trim().to_string()
        },
        relative_path: relative_path.clone(),
        status: CroquiStatus::Draft,
        schema_version: CURRENT_SCHEMA_VERSION.to_string(),
        last_export_relative_path: None,
        kind: kind.to_string(),
        created_at: now,
        updated_at: now,
    };

    croqui_repo::insert(&conn, &croqui)?;
    occurrence_repo::record_audit(
        &conn,
        Some(&croqui.occurrence_id),
        match kind {
            "corporal" => "croqui.corporal.created",
            "planta" => "croqui.planta.created",
            "odonto" => "croqui.odonto.created",
            "veterinaria" => "croqui.veterinaria.created",
            _ => "croqui.created",
        },
        Some("croqui"),
        Some("croqui"),
        Some(&croqui.id),
        None,
    )?;

    // Envelope vazio para read-after-create nunca falhar; o frontend preenche ao abrir.
    let envelope = match kind {
        "corporal" => empty_corpo_envelope(&croqui),
        "planta" => empty_planta_envelope(&croqui),
        "odonto" => empty_odonto_envelope(&croqui),
        "veterinaria" => empty_vet_envelope(&croqui),
        _ => empty_envelope(&croqui),
    };
    let target = resolver_relativo(&ws, &relative_path);
    write_doc(&target, &envelope)?;

    Ok(CroquiDoc {
        croqui,
        doc: envelope,
    })
}

#[tauri::command]
pub async fn list_croquis(workspace_path: String) -> Result<Vec<Croqui>> {
    let ws = PathBuf::from(&workspace_path);
    let manifest = Manifest::read(&ws)?;

    let mut conn = open_connection(&sqlite_path(&ws))?;
    run_migrations(&mut conn)?;

    croqui_repo::list_by_occurrence(&conn, &manifest.occurrence_id)
}

#[tauri::command]
pub async fn read_croqui(workspace_path: String, croqui_id: String) -> Result<CroquiDoc> {
    let ws = PathBuf::from(&workspace_path);
    let id = Uuid::parse_str(&croqui_id)
        .map_err(|e| SicroError::Validation(format!("invalid croqui id: {e}")))?;

    let mut conn = open_connection(&sqlite_path(&ws))?;
    run_migrations(&mut conn)?;

    let croqui = croqui_repo::find_by_id(&conn, &id)?
        .ok_or_else(|| SicroError::Validation(format!("croqui {} not found", id)))?;

    let target = resolver_relativo(&ws, &croqui.relative_path);
    let bytes = std::fs::read(&target).map_err(|e| {
        SicroError::Workspace(format!(
            "could not read croqui at {}: {}",
            target.display(),
            e
        ))
    })?;
    let doc: serde_json::Value = serde_json::from_slice(&bytes)?;

    Ok(CroquiDoc { croqui, doc })
}

#[tauri::command]
pub async fn save_croqui(
    workspace_path: String,
    croqui_id: String,
    doc: serde_json::Value,
) -> Result<Croqui> {
    let ws = PathBuf::from(&workspace_path);
    let id = Uuid::parse_str(&croqui_id)
        .map_err(|e| SicroError::Validation(format!("invalid croqui id: {e}")))?;

    let mut conn = open_connection(&sqlite_path(&ws))?;
    run_migrations(&mut conn)?;

    let mut croqui = croqui_repo::find_by_id(&conn, &id)?
        .ok_or_else(|| SicroError::Validation(format!("croqui {} not found", id)))?;

    let target = resolver_relativo(&ws, &croqui.relative_path);
    write_doc(&target, &doc)?;

    let now = Utc::now();
    croqui_repo::touch(&conn, &croqui.id, now, None, None)?;
    croqui.updated_at = now;

    occurrence_repo::record_audit(
        &conn,
        Some(&croqui.occurrence_id),
        "croqui.saved",
        Some("croqui"),
        Some("croqui"),
        Some(&croqui.id),
        None,
    )?;

    Ok(croqui)
}

/// Apaga a linha e o arquivo (NotFound é silencioso). O PNG exportado NÃO é
/// removido: continua em `croquis/exports/` como artefato pericial.
#[tauri::command]
pub async fn delete_croqui(
    workspace_path: String,
    croqui_id: String,
) -> Result<()> {
    let ws = PathBuf::from(&workspace_path);
    let id = Uuid::parse_str(&croqui_id)
        .map_err(|e| SicroError::Validation(format!("invalid croqui id: {e}")))?;

    let mut conn = open_connection(&sqlite_path(&ws))?;
    run_migrations(&mut conn)?;

    let croqui = croqui_repo::find_by_id(&conn, &id)?
        .ok_or_else(|| SicroError::Validation(format!("croqui {} not found", id)))?;

    occurrence_repo::record_audit(
        &conn,
        Some(&croqui.occurrence_id),
        "croqui.deleted",
        Some("croqui"),
        Some("croqui"),
        Some(&croqui.id),
        Some(&croqui.relative_path),
    )?;

    croqui_repo::delete(&conn, &id)?;

    let target = resolver_relativo(&ws, &croqui.relative_path);
    match std::fs::remove_file(&target) {
        Ok(()) => Ok(()),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(e) => Err(SicroError::Filesystem(format!(
            "could not delete croqui file at {}: {}",
            target.display(),
            e
        ))),
    }
}

/// Grava o PNG exportado (Konva `toDataURL()`, base64) em `croquis/exports/`
/// e atualiza a linha.
#[tauri::command]
pub async fn export_croqui_png(
    workspace_path: String,
    croqui_id: String,
    input: ExportCroquiPngInput,
) -> Result<String> {
    gravar_exportacao(&workspace_path, &croqui_id, &input.png_base64, b"\x89PNG\r\n\x1a\n", "png")
}

/// PDF de uma página do croqui (odontograma), base64, ao lado dos PNGs exportados.
#[tauri::command]
pub async fn export_croqui_pdf(
    workspace_path: String,
    croqui_id: String,
    pdf_base64: String,
) -> Result<String> {
    gravar_exportacao(&workspace_path, &croqui_id, &pdf_base64, b"%PDF-", "pdf")
}

fn gravar_exportacao(
    workspace_path: &str,
    croqui_id: &str,
    base64_in: &str,
    magica: &[u8],
    ext: &str,
) -> Result<String> {
    let ws = PathBuf::from(workspace_path);
    let id = Uuid::parse_str(&croqui_id)
        .map_err(|e| SicroError::Validation(format!("invalid croqui id: {e}")))?;

    let mut conn = open_connection(&sqlite_path(&ws))?;
    run_migrations(&mut conn)?;

    let croqui = croqui_repo::find_by_id(&conn, &id)?
        .ok_or_else(|| SicroError::Validation(format!("croqui {} not found", id)))?;

    // Aceita base64 cru ou com prefixo `data:…;base64,`.
    let cleaned = base64_in.split(',').last().unwrap_or(base64_in);
    let bytes = base64::engine::general_purpose::STANDARD
        .decode(cleaned.trim())
        .map_err(|e| SicroError::Validation(format!("invalid base64 {ext}: {e}")))?;
    if !bytes.starts_with(magica) {
        return Err(SicroError::Validation(format!(
            "payload does not start with {ext} magic bytes"
        )));
    }

    let exports_dir = dir_croquis_exports(&ws);
    std::fs::create_dir_all(&exports_dir).map_err(|e| {
        SicroError::Filesystem(format!(
            "cannot create exports dir {}: {}",
            exports_dir.display(),
            e
        ))
    })?;

    let ts = Utc::now().format("%Y%m%d_%H%M%S");
    let filename = format!("croqui_{}_{}.{}", id, ts, ext);
    let target = exports_dir.join(&filename);
    atomic_write_bytes(&target, &bytes)?;

    let relative_path = format!("{REL_CROQUIS_EXPORTS}/{filename}");
    let now = Utc::now();
    croqui_repo::touch(
        &conn,
        &croqui.id,
        now,
        Some(&relative_path),
        Some(CroquiStatus::Ready),
    )?;

    occurrence_repo::record_audit(
        &conn,
        Some(&croqui.occurrence_id),
        &format!("croqui.exported.{ext}"),
        Some("croqui"),
        Some("croqui"),
        Some(&croqui.id),
        Some(&relative_path),
    )?;

    Ok(relative_path)
}

// ---------------------------------------------------------------------------
// Importação de foto de drone: correção radial de lente + recorte → PNG em
// `croquis/backgrounds/` com sidecar JSON (hashes + parâmetros). O original
// nunca é alterado.

#[derive(Debug, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct CropRectInput {
    pub x: u32,
    pub y: u32,
    pub width: u32,
    pub height: u32,
}

#[derive(Debug, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct DroneImportInput {
    /// Caminho absoluto da imagem de origem.
    pub source_absolute_path: String,
    /// 0.0..=1.0; 0 desliga a correção.
    pub intensity: f32,
    /// Recorte aplicado à SAÍDA da correção (mesmas dimensões da entrada).
    pub crop: CropRectInput,
    /// Opcionais; vão para o sidecar (auditoria).
    pub croqui_id: Option<String>,
    pub occurrence_id: Option<String>,
}

#[derive(Debug, serde::Serialize)]
#[serde(rename_all = "snake_case")]
pub struct DroneImportResult {
    /// PNG corrigido + recortado, relativo ao workspace (vira fundo do croqui).
    pub output_relative_path: String,
    /// Sidecar JSON com o pipeline (reproduzível/auditável).
    pub sidecar_relative_path: String,
    pub output_width: u32,
    pub output_height: u32,
    pub output_hash_sha256: String,
}

#[tauri::command]
pub async fn import_drone_image(
    workspace_path: String,
    input: DroneImportInput,
) -> Result<DroneImportResult> {
    let ws = PathBuf::from(&workspace_path);
    let source = PathBuf::from(&input.source_absolute_path);
    if !source.exists() {
        return Err(SicroError::Validation(format!(
            "drone source file does not exist: {}",
            source.display()
        )));
    }

    // Hash do original antes de qualquer coisa: vai para o sidecar (custódia).
    let original_hash = sha256_file(&source)?;

    let dyn_img = image::open(&source).map_err(|e| {
        SicroError::Filesystem(format!(
            "failed to decode drone image {}: {}",
            source.display(),
            e
        ))
    })?;
    let coeffs = coefficients_for_intensity(input.intensity);
    let corrected = apply_radial_correction(&dyn_img, coeffs);

    let crop_rect = CropRect {
        x: input.crop.x,
        y: input.crop.y,
        width: input.crop.width,
        height: input.crop.height,
    };
    let final_img = crop_image(corrected, crop_rect).ok_or_else(|| {
        SicroError::Validation(
            "crop rectangle produced an empty image — adjust the crop and try again"
                .to_string(),
        )
    })?;
    let (out_w, out_h) = final_img.dimensions();

    // PNG em memória: grava e faz hash sem reler.
    let mut png_bytes: Vec<u8> = Vec::new();
    {
        let mut cursor = std::io::Cursor::new(&mut png_bytes);
        final_img
            .write_to(&mut cursor, image::ImageFormat::Png)
            .map_err(|e| {
                SicroError::Filesystem(format!("failed to encode PNG: {e}"))
            })?;
    }

    // Mesmo timestamp no PNG e no sidecar: prefixo comum.
    let ts = Utc::now().format("%Y%m%d_%H%M%S").to_string();
    let png_filename = format!("drone_corrigido_{ts}.png");
    let sidecar_filename = format!("drone_corrigido_{ts}.sidecar.json");

    let backgrounds_dir = dir_croquis_backgrounds(&ws);
    std::fs::create_dir_all(&backgrounds_dir).map_err(|e| {
        SicroError::Filesystem(format!(
            "cannot create backgrounds dir {}: {}",
            backgrounds_dir.display(),
            e
        ))
    })?;
    let png_path = backgrounds_dir.join(&png_filename);
    atomic_write_bytes(&png_path, &png_bytes)?;

    let output_hash = sha256_bytes(&png_bytes);

    // `original_relative_path` é best-effort: só quando a origem já está dentro
    // do workspace; o caminho absoluto vai sempre.
    let original_relative = source
        .strip_prefix(&ws)
        .ok()
        .map(|p| p.to_string_lossy().replace('\\', "/"));
    let sidecar = serde_json::json!({
        "software": "SICRO Desktop — Croqui Drone Import",
        "schema_version": "1",
        "created_at": Utc::now().to_rfc3339(),
        "original_absolute_path": source.to_string_lossy(),
        "original_relative_path": original_relative,
        "original_hash_sha256": original_hash,
        "output_relative_path": format!(
            "{REL_CROQUIS_BACKGROUNDS}/{png_filename}"
        ),
        "output_hash_sha256": output_hash,
        "output_width": out_w,
        "output_height": out_h,
        "lens_correction": {
            "enabled": !coeffs.is_identity(),
            "intensity": input.intensity,
            "k1": coeffs.k1,
            "k2": coeffs.k2,
            "k3": coeffs.k3,
        },
        "crop": {
            "x": input.crop.x,
            "y": input.crop.y,
            "width": input.crop.width,
            "height": input.crop.height,
        },
        "croqui_id": input.croqui_id,
        "occurrence_id": input.occurrence_id,
    });
    let sidecar_path = backgrounds_dir.join(&sidecar_filename);
    let sidecar_bytes = serde_json::to_vec_pretty(&sidecar)?;
    atomic_write_bytes(&sidecar_path, &sidecar_bytes)?;

    if let Some(occ_id) = &input.occurrence_id {
        if let Ok(occ_uuid) = Uuid::parse_str(occ_id) {
            let conn = open_connection(&sqlite_path(&ws))?;
            occurrence_repo::record_audit(
                &conn,
                Some(&occ_uuid),
                "croqui.background.drone_imported",
                Some("croqui"),
                Some("background"),
                None,
                Some(&png_filename),
            )?;
        }
    }

    Ok(DroneImportResult {
        output_relative_path: format!(
            "{REL_CROQUIS_BACKGROUNDS}/{png_filename}"
        ),
        sidecar_relative_path: format!(
            "{REL_CROQUIS_BACKGROUNDS}/{sidecar_filename}"
        ),
        output_width: out_w,
        output_height: out_h,
        output_hash_sha256: output_hash,
    })
}

// ---------------------------------------------------------------------------
// Helpers

fn write_doc(target: &Path, doc: &serde_json::Value) -> Result<()> {
    let bytes = serde_json::to_vec_pretty(doc)?;
    atomic_write_bytes(target, &bytes)?;
    Ok(())
}

/// Envelope `.sicrocroqui` vazio que o engine do frontend abre direto; o
/// serializer de lá sobrescreve no primeiro save.
fn empty_envelope(c: &Croqui) -> serde_json::Value {
    serde_json::json!({
        "schema_version": c.schema_version,
        "croqui_id": c.id.to_string(),
        "occurrence_id": c.occurrence_id.to_string(),
        "title": c.title,
        "created_at": c.created_at.to_rfc3339(),
        "updated_at": c.updated_at.to_rfc3339(),
        "canvas": {
            "width_px": 1600,
            "height_px": 1000,
            "background_color": "#ffffff",
            "grid": { "enabled": true, "size_px": 50 }
        },
        "scale": null,
        "background_image": null,
        "layers": [
            { "id": "layer_background", "name": "Imagem de fundo", "visible": true, "locked": true, "kind": "background" },
            { "id": "layer_objects", "name": "Objetos", "visible": true, "locked": false, "kind": "objects" }
        ],
        "objects": []
    })
}

/// Envelope `.sicrocorpo` vazio (Medicina Legal 1.0): `coerceMedicinaDoc` completa o resto;
/// documentos antigos (0.1) migram ao abrir.
fn empty_corpo_envelope(c: &Croqui) -> serde_json::Value {
    serde_json::json!({
        "schema_version": "1.0.0",
        "corpo_id": c.id.to_string(),
        "occurrence_id": c.occurrence_id.to_string(),
        "title": c.title,
        "created_at": c.created_at.to_rfc3339(),
        "updated_at": c.updated_at.to_rfc3339(),
        "modo": "externo",
        "pranchas": { "externo": "corpo_masc", "necropsia": "esqueleto_anterior" },
        "marcas": [],
        "exportar": "marcadas"
    })
}

/// Envelope `.sicroplanta` vazio no schema 2 (planta 5.0); folha, paredes e
/// opções são completadas pelo `coercePlanta` do frontend.
fn empty_planta_envelope(c: &Croqui) -> serde_json::Value {
    serde_json::json!({
        "schema_version": "2.0.0",
        "planta_id": c.id.to_string(),
        "occurrence_id": c.occurrence_id.to_string(),
        "title": c.title,
        "created_at": c.created_at.to_rfc3339(),
        "updated_at": c.updated_at.to_rfc3339()
    })
}

/// Envelope `.sicroodonto` vazio (odontograma permanente, todos hígidos);
/// `coerceOdontoDoc` do frontend completa o resto.
fn empty_odonto_envelope(c: &Croqui) -> serde_json::Value {
    serde_json::json!({
        "schema_version": "1.0.0",
        "odonto_id": c.id.to_string(),
        "occurrence_id": c.occurrence_id.to_string(),
        "title": c.title,
        "created_at": c.created_at.to_rfc3339(),
        "updated_at": c.updated_at.to_rfc3339(),
        "denticao": "permanente",
        "deciduos": [],
        "dentes": {}
    })
}

/// Envelope `.sicrovet` vazio (cão, sem marcas); `coerceVetDoc` do frontend completa o resto.
fn empty_vet_envelope(c: &Croqui) -> serde_json::Value {
    serde_json::json!({
        "schema_version": "1.0.0",
        "vet_id": c.id.to_string(),
        "occurrence_id": c.occurrence_id.to_string(),
        "title": c.title,
        "created_at": c.created_at.to_rfc3339(),
        "updated_at": c.updated_at.to_rfc3339(),
        "especie": "cao",
        "marcas": []
    })
}

/// Agente HTTP para o que o croqui busca na internet (Overpass, tiles do OSM):
/// TLS nativo e User-Agent que a política do OSM exige.
fn osm_agent() -> Result<ureq::Agent> {
    osm_agent_em(40)
}

fn osm_agent_em(segundos: u64) -> Result<ureq::Agent> {
    let connector = native_tls::TlsConnector::new()
        .map_err(|e| SicroError::Validation(format!("TLS indisponível: {e}")))?;
    Ok(ureq::AgentBuilder::new()
        .timeout(std::time::Duration::from_secs(segundos))
        .tls_connector(std::sync::Arc::new(connector))
        .user_agent(concat!(
            "SICRO/",
            env!("CARGO_PKG_VERSION"),
            " (+https://github.com/PeritoAndre/sicro)"
        ))
        .build())
}

/// Overpass com o Amapá no TrueNAS do André, pelo Tailscale Funnel.
const ESPELHO_OVERPASS: &str = "https://truenas.tail23e061.ts.net/overpass/api/interpreter";

/// Consulta o Overpass pelo Rust. Do WebView não dá: no Linux o esquema do app
/// é "local" no WebKit (para o vídeo tocar via file://) e página local não pode
/// carregar nada de outra origem ("Load failed"). Só a bbox sai do app.
/// O servidor público vive sobrecarregado (504): tenta os três nós oficiais.
#[tauri::command]
pub async fn fetch_overpass(query: String) -> Result<String> {
    // O público (overpass-api.de) vive saturado em 2026 (502 "at capacity"); os espelhos seguram.
    // O espelho próprio (Overpass com o Amapá, no TrueNAS do André via Tailscale Funnel) vem primeiro; qualquer
    // erro nele passa ao seguinte. Ordem dos públicos pelo que respondeu em 13/11/2026: o .fr em 1 s; kumi e
    // private.coffee nem abriram conexão daqui.
    const ENDPOINTS: [&str; 8] = [
        ESPELHO_OVERPASS,
        "https://overpass-api.de/api/interpreter",
        "https://overpass.openstreetmap.fr/api/interpreter",
        "https://lz4.overpass-api.de/api/interpreter",
        "https://z.overpass-api.de/api/interpreter",
        "https://overpass.kumi.systems/api/interpreter",
        "https://overpass.private.coffee/api/interpreter",
        "https://maps.mail.ru/osm/tools/overpass/api/interpreter",
    ];
    tauri::async_runtime::spawn_blocking(move || {
        let agent = osm_agent()?;
        let mut last = String::new();
        for url in ENDPOINTS {
            match agent
                .post(url)
                .set("Accept", "application/json")
                .send_form(&[("data", query.as_str())])
            {
                Ok(r) => {
                    let mut body = String::new();
                    std::io::Read::read_to_string(&mut r.into_reader(), &mut body).map_err(
                        |e| SicroError::Validation(format!("resposta do Overpass ilegível: {e}")),
                    )?;
                    // O espelho só tem o Amapá: fora dele responde vazio, e aí o mundo inteiro vem do público.
                    if url == ENDPOINTS[0] && resposta_vazia(&body) {
                        last = "espelho do Amapá sem dados nessa região".to_string();
                        continue;
                    }
                    return Ok(body);
                }
                // 429/502/503/504 = nó cheio; o próximo costuma responder.
                Err(ureq::Error::Status(code @ (429 | 502 | 503 | 504), _)) => {
                    last = format!("Overpass respondeu com status {code}");
                }
                // Outro status (400 de consulta inválida, 404 de espelho sem a região…): o próximo pode servir.
                Err(ureq::Error::Status(code, _)) => {
                    last = format!("Overpass respondeu com status {code}");
                }
                Err(ureq::Error::Transport(t)) => {
                    last = format!("falha de rede ao consultar o Overpass: {t}");
                }
            }
        }
        Err(SicroError::Validation(format!(
            "{last}. Os servidores do Overpass estão ocupados; tente de novo em alguns segundos."
        )))
    })
    .await
    .map_err(|e| SicroError::Validation(format!("consulta interrompida: {e}")))?
}

/// `elements` vazio na resposta do Overpass (JSON).
fn resposta_vazia(body: &str) -> bool {
    serde_json::from_str::<serde_json::Value>(body)
        .ok()
        .and_then(|v| v.get("elements").and_then(|e| e.as_array().map(|a| a.is_empty())))
        .unwrap_or(false)
}

/// Tile do mapa de referência (OSM) pelo Rust, em PNG base64 — mesmo motivo do
/// `fetch_overpass`: a página não pode carregar imagem de outra origem.
#[tauri::command]
pub async fn fetch_osm_tile(z: u32, x: u32, y: u32) -> Result<String> {
    if z > 19 {
        return Err(SicroError::Validation(format!("zoom de tile inválido: {z}")));
    }
    tauri::async_runtime::spawn_blocking(move || {
        let agent = osm_agent()?;
        let url = format!("https://tile.openstreetmap.org/{z}/{x}/{y}.png");
        let resp = agent.get(&url).call().map_err(|e| {
            tracing::warn!("tile {z}/{x}/{y}: {e}");
            SicroError::Validation(format!("tile do mapa indisponível: {e}"))
        })?;
        let mut bytes = Vec::new();
        std::io::Read::read_to_end(&mut resp.into_reader(), &mut bytes)
            .map_err(|e| SicroError::Validation(format!("tile do mapa ilegível: {e}")))?;
        Ok(base64::engine::general_purpose::STANDARD.encode(bytes))
    })
    .await
    .map_err(|e| SicroError::Validation(format!("consulta interrompida: {e}")))?
}

// ---------------------------------------------------------------------------
// Novo croqui a partir de mapa: tiles de qualquer fornecedor da lista, busca de
// endereço e gravação do fundo montado no frontend.

/// Hosts aceitos em `fetch_map_tile` (a lista é a do `mapasBase.ts`; nada fora dela sai do app).
const TILE_HOSTS: &[&str] = &[
    "tile.openstreetmap.org",
    "google.com",
    "arcgisonline.com",
    "arcgis.com",
    "virtualearth.net",
    "earthdata.nasa.gov",
    "maps.eox.at",
    "opentopomap.org",
];

#[tauri::command]
pub async fn fetch_map_tile(url: String) -> Result<String> {
    let host = url
        .strip_prefix("https://")
        .and_then(|r| r.split('/').next())
        .unwrap_or("");
    if !TILE_HOSTS.iter().any(|h| host == *h || host.ends_with(&format!(".{h}"))) {
        return Err(SicroError::Validation(format!("fornecedor de tiles não permitido: {host}")));
    }
    tauri::async_runtime::spawn_blocking(move || {
        let agent = osm_agent()?;
        let resp = agent.get(&url).call().map_err(|e| {
            tracing::warn!("tile {url}: {e}");
            SicroError::Validation(format!("tile do mapa indisponível: {e}"))
        })?;
        let mut bytes = Vec::new();
        std::io::Read::read_to_end(&mut resp.into_reader(), &mut bytes)
            .map_err(|e| SicroError::Validation(format!("tile do mapa ilegível: {e}")))?;
        Ok(base64::engine::general_purpose::STANDARD.encode(bytes))
    })
    .await
    .map_err(|e| SicroError::Validation(format!("consulta interrompida: {e}")))?
}

#[derive(Debug, Clone, serde::Serialize)]
pub struct LugarEncontrado {
    pub nome: String,
    pub lat: f64,
    pub lon: f64,
}

/// Busca de endereço: espelho Overpass do Amapá primeiro; o Nominatim só se ele falhar ou não achar.
#[tauri::command]
pub async fn geocode_place(query: String) -> Result<Vec<LugarEncontrado>> {
    let q = query.trim().to_string();
    if q.chars().count() < 3 {
        return Ok(Vec::new());
    }
    if q.chars().count() > 200 {
        return Err(SicroError::Validation("busca de endereço longa demais".into()));
    }
    tauri::async_runtime::spawn_blocking(move || {
        match buscar_no_espelho(&q) {
            Some(v) if !v.is_empty() => Ok(v),
            _ => buscar_no_nominatim(&q),
        }
    })
    .await
    .map_err(|e| SicroError::Validation(format!("consulta interrompida: {e}")))?
}

/// `None` se o espelho falhou; vazio se não achou.
fn buscar_no_espelho(q: &str) -> Option<Vec<LugarEncontrado>> {
    use super::busca_endereco as be;
    let (nome, _) = be::separar(q);
    if nome.chars().count() < 3 {
        return None;
    }
    let resp = osm_agent_em(15)
        .ok()?
        .post(ESPELHO_OVERPASS)
        .set("Accept", "application/json")
        .send_form(&[("data", be::consulta(&nome).as_str())])
        .map_err(|e| tracing::warn!("espelho Overpass na busca de endereço: {e}"))
        .ok()?;
    let v: serde_json::Value = serde_json::from_reader(std::io::Read::take(resp.into_reader(), 8 << 20)).ok()?;
    Some(be::agrupar(q, &v).into_iter().map(|a| LugarEncontrado { nome: a.nome, lat: a.lat, lon: a.lon }).collect())
}

/// Nominatim (OSM) de reserva; exige User-Agent identificado, que o `osm_agent` já manda.
fn buscar_no_nominatim(q: &str) -> Result<Vec<LugarEncontrado>> {
    let agent = osm_agent()?;
    let resp = agent
        .get("https://nominatim.openstreetmap.org/search")
        .query("format", "jsonv2")
        .query("limit", "6")
        .query("accept-language", "pt-BR")
        .query("q", q)
        .call()
        .map_err(|e| SicroError::Validation(format!("busca de endereço indisponível: {e}")))?;
    let body: serde_json::Value = resp
        .into_json()
        .map_err(|e| SicroError::Validation(format!("resposta da busca ilegível: {e}")))?;
    let itens = body.as_array().cloned().unwrap_or_default();
    Ok(itens
        .iter()
        .filter_map(|it| {
            let lat = it.get("lat")?.as_str()?.parse::<f64>().ok()?;
            let lon = it.get("lon")?.as_str()?.parse::<f64>().ok()?;
            let nome = it.get("display_name")?.as_str()?.to_string();
            Some(LugarEncontrado { nome, lat, lon })
        })
        .collect())
}

/// Grava o PNG do fundo de mapa em `croquis/backgrounds/` e devolve o caminho relativo ao workspace.
#[tauri::command]
pub async fn save_croqui_background(
    workspace_path: String,
    png_base64: String,
    nome: String,
) -> Result<String> {
    let ws = PathBuf::from(&workspace_path);
    Manifest::read(&ws)?;
    let bytes = base64::engine::general_purpose::STANDARD
        .decode(png_base64.as_bytes())
        .map_err(|e| SicroError::Validation(format!("PNG do fundo inválido: {e}")))?;
    let slug: String = nome
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c.to_ascii_lowercase() } else { '_' })
        .collect();
    let ts = Utc::now().format("%Y%m%d_%H%M%S").to_string();
    let filename = format!("mapa_{slug}_{ts}.png");
    let dir = dir_croquis_backgrounds(&ws);
    std::fs::create_dir_all(&dir)
        .map_err(|e| SicroError::Filesystem(format!("cannot create backgrounds dir {}: {}", dir.display(), e)))?;
    atomic_write_bytes(&dir.join(&filename), &bytes)?;
    Ok(format!("{REL_CROQUIS_BACKGROUNDS}/{filename}"))
}


/// Grava a miniatura PNG da lista em `croquis/thumbs/<croqui_id>.png`; devolve o caminho relativo.
#[tauri::command]
pub async fn save_croqui_thumbnail(
    workspace_path: String,
    croqui_id: String,
    png_base64: String,
) -> Result<String> {
    let ws = PathBuf::from(&workspace_path);
    let id = Uuid::parse_str(&croqui_id)
        .map_err(|e| SicroError::Validation(format!("invalid croqui id: {e}")))?;
    let bytes = base64::engine::general_purpose::STANDARD
        .decode(png_base64.as_bytes())
        .map_err(|e| SicroError::Validation(format!("PNG da miniatura inválido: {e}")))?;
    let dir = dir_croquis_thumbs(&ws);
    std::fs::create_dir_all(&dir)
        .map_err(|e| SicroError::Filesystem(format!("cannot create thumbs dir {}: {}", dir.display(), e)))?;
    atomic_write_bytes(&dir.join(format!("{id}.png")), &bytes)?;
    Ok(format!("{REL_CROQUIS_THUMBS}/{id}.png"))
}
