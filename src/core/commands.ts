/**
 * Wrappers tipados do `invoke` do Tauri. A UI não chama `invoke` direto:
 * os nomes dos comandos ficam centralizados aqui e os erros normalizados.
 */

import { invoke } from "@tauri-apps/api/core";
import type {
  LoadedOccurrence,
  NewOccurrenceInput,
  Occurrence,
  OccurrenceEdit,
  OccurrenceStatus,
  RecentOccurrence,
} from "@domain/occurrence";
import type { AppSettings } from "@domain/app_settings";
import type { CaseIndexEntry } from "@domain/case_index";
import type {
  Import,
  ImportReport,
  ImportResult,
  ImportSicroappInput,
} from "@domain/import";
import type {
  Croqui,
  CroquiDocPayload,
  DroneImportInput,
  DroneImportResult,
  ExportCroquiPngInput,
  NewCroquiInput,
} from "@domain/croqui";
import type {
  CollectFrameInput,
  CollectFrameResult,
  CopiaGravador,
  CreateVideoEventInput,
  ExportClipInput,
  ExportClipResult,
  RegisterVideoInput,
  UpdateStoryboardFrameInput,
  SetVideoClockInput,
  UpdateVideoEventInput,
  FormatoGravador,
  PreparoGravador,
  VideoBundle,
  VideoClockCalibration,
  VideoEvent,
  VideoMedia,
  VideoOperationLog,
  VideoStoryboardFrame,
} from "@domain/video";
import type {
  ComputeSpeedInput,
  CreateSpeedCalibrationInput,
  VideoSpeedCalculation,
  VideoSpeedCalibration,
} from "@domain/video_speed";
import type {
  CreateDistanceMeasurementInput,
  VideoDistanceMeasurement,
} from "@domain/video_distance";
import type {
  Biblioteca,
  ResumoBiblioteca,
  CalculoAberto,
  Comparacao,
  DescricaoModelo,
  EntradaLida,
  MedidasDisponiveis,
  PedidoCriar,
  PedidoLeitura,
  PedidoSalvar,
  RelatorioGerado,
  ResumoCalculo,
} from "@domain/reconstrucao";
import type {
  ArquivoGerado,
  ClasseInfo,
  EdicaoPessoa,
  MarcaMancha,
  ResultadoMancha,
  OpcoesDesenho,
  OpcoesRastreio,
  PessoasEstado,
  QuadroPessoas,
  TabelaGerada,
} from "@domain/video_pessoas";
import type {
  ArquivoRealce,
  EstadoEstabilizacao,
  ParamsEstabilizar,
  ParamsMedia,
  ParamsPerspectiva,
  ParamsSuperRes,
  PerfilDeVideo,
  PerfilLente,
  PreviaLente,
  QuadroTrabalho,
  ResultadoMedia,
  ResultadoPerspectiva,
  ResultadoSuperRes,
  ResultadoSuperResImagem,
  Roi,
  VideoDerivado,
} from "@domain/video_realce";
import type { EvidenceLink } from "@domain/evidence";
import type {
  IntegrityReportArtifact,
  VerifyOptions,
  WorkspaceIntegrityReport,
} from "@domain/evidence_registry";
import type {
  ApplyOperationPreviewResult,
  ApplyOperationStackInput,
  ApplyOperationStackResult,
  CreateImageAnalysisInput,
  ExportImageInput,
  ImageAnalysis,
  ImageAnalysisPayload,
  ImageAnalysisReportArtifact,
  ImageAssetBytes,
  ImageExport,
  ImageHistogram,
  ImageMetadata,
  ImageOperationLog,
  ImportLocalImageInput,
  SaveImageAnalysisInput,
} from "@domain/image_analysis";
import type {
  BackupArtifact,
  GlobalBackupReport,
  GlobalCaseInput,
  HealthReportArtifact,
  RestoreReport,
  SystemHealthSnapshot,
  WorkspaceCounters,
} from "@domain/alpha";
import type {
  AudioMarker,
  AudioMeasurements,
  AudioMedia,
  AudioTranscriptSegment,
  EnfResult,
  SpectrumResult,
  TranscriptCandidate,
  WhisperStatus,
  AudioDiarization,
  AuthenticityReport,
  EnfComparison,
  SpectroImage,
  TranscriptAi,
} from "@domain/audio";
import type { AiCatalog, AiStatus, AiUpdateInfo, EstadoIa } from "@domain/ai";
// --- Edição ---
import type {
  AlvoQuadro,
  AlvoRender,
  Analise,
  ArquivoDenso,
  AtlasCarimbo,
  Caixa,
  Chave,
  Degravacao,
  Editado,
  EscolhaMotor,
  EstadoOrigem,
  EstiloTexto,
  MidiaInfo,
  MidiaRef,
  Onda,
  OpRastreio,
  PedidoSprite,
  PedidoTira,
  PreviaMidia,
  ProjetoAberto,
  ProjetoEdicao,
  ProvenienciaMidia,
  QuadroEm,
  QuadroFinal,
  Rastreio,
  RespostaTira,
  ResumoCapacidades,
  ResumoProjeto,
  RetratoCalculo,
  RetratoCalibracao,
  SaidaRegistrada,
  Salvo,
  SentidoPedido,
  SpriteTexto,
  TabelaQuadros,
  Tarefa,
  TarefaFundo,
  TrechoConferencia,
  PedidoDetectar,
  Tira,
  UsoMidia,
} from "@domain/edicao";
import { toSicroError } from "./errors";

async function safeInvoke<T>(cmd: string, args?: Record<string, unknown>): Promise<T> {
  try {
    return await invoke<T>(cmd, args ?? {});
  } catch (err) {
    throw toSicroError(err);
  }
}

export const commands = {
  getOccurrence(workspacePath: string): Promise<Occurrence> {
    return safeInvoke<Occurrence>("get_occurrence", {
      workspacePath,
    });
  },

  createOccurrence(input: NewOccurrenceInput): Promise<LoadedOccurrence> {
    return safeInvoke<LoadedOccurrence>("create_occurrence", { input });
  },

  openOccurrence(workspacePath: string): Promise<LoadedOccurrence> {
    return safeInvoke<LoadedOccurrence>("open_occurrence", {
      workspacePath,
    });
  },

  updateOccurrence(
    workspacePath: string,
    edit: OccurrenceEdit,
  ): Promise<Occurrence> {
    return safeInvoke<Occurrence>("update_occurrence", { workspacePath, edit });
  },

  /** Só o status: um patch parcial em update_occurrence zeraria os campos não enviados. */
  setOccurrenceStatus(
    workspacePath: string,
    status: OccurrenceStatus,
  ): Promise<Occurrence> {
    return safeInvoke<Occurrence>("set_occurrence_status", {
      workspacePath,
      status,
    });
  },

  listRecentOccurrences(): Promise<RecentOccurrence[]> {
    return safeInvoke<RecentOccurrence[]>("list_recent_occurrences");
  },

  /** Só tira da lista de recentes; não apaga o workspace do disco. */
  forgetRecentOccurrence(workspaceId: string): Promise<void> {
    return safeInvoke<void>("forget_recent_occurrence", { workspaceId });
  },

  /** Apaga a pasta .sicro do disco (irreversível); o backend recusa se não for um workspace válido. */
  deleteOccurrence(workspacePath: string): Promise<void> {
    return safeInvoke<void>("delete_occurrence", { workspacePath });
  },

  /** Abre o explorador do SO na pasta do arquivo, selecionando-o (o SIGDOC bloqueia Ctrl+V). */
  revealPathInExplorer(absolutePath: string): Promise<void> {
    return safeInvoke("reveal_path_in_explorer", { absolutePath });
  },

  // ----- Configurações globais do app -----

  /** Ausente/corrompido → defaults. */
  getAppSettings(): Promise<AppSettings> {
    return safeInvoke<AppSettings>("get_app_settings", {});
  },

  saveAppSettings(settings: AppSettings): Promise<void> {
    return safeInvoke("save_app_settings", { settings });
  },

  getSettingsFilePath(): Promise<string> {
    return safeInvoke<string>("get_settings_file_path", {});
  },

  /** Posições da numeração POP do croqui corporal (`{ "tpl_vista_n_idx": [nx, ny] }`); global, ausente → `{}`. */
  loadPopCalibration(): Promise<Record<string, readonly [number, number]>> {
    return safeInvoke<Record<string, readonly [number, number]>>(
      "load_pop_calibration",
      {},
    );
  },

  savePopCalibration(
    calibration: Record<string, readonly [number, number]>,
  ): Promise<void> {
    return safeInvoke("save_pop_calibration", { calibration });
  },

  // ----- Índice global de casos -----

  getCaseIndex(): Promise<CaseIndexEntry[]> {
    return safeInvoke<CaseIndexEntry[]>("get_case_index", {});
  },

  upsertCaseIndex(entry: CaseIndexEntry): Promise<void> {
    return safeInvoke("upsert_case_index", { entry });
  },

  /** Só tira do índice (nada é apagado do disco); o caso reaparece se for reaberto. */
  removeCaseIndex(workspaceId: string): Promise<void> {
    return safeInvoke<void>("remove_case_index", { workspaceId });
  },

  // ----- Importação (.sicroapp) -----

  /** Valida o .sicroapp e materializa num .sicro novo; já devolve o ImportReport completo. */
  importSicroapp(input: ImportSicroappInput): Promise<ImportResult> {
    return safeInvoke<ImportResult>("import_sicroapp", { input });
  },

  listWorkspaceImports(workspacePath: string): Promise<Import[]> {
    return safeInvoke<Import[]>("list_workspace_imports", { workspacePath });
  },

  readImportReport(
    workspacePath: string,
    importId: string,
  ): Promise<ImportReport> {
    return safeInvoke<ImportReport>("read_import_report", {
      workspacePath,
      importId,
    });
  },


  // ----- Croqui -----
  /** Consulta Overpass QL pelo Rust (do WebView o fetch falha no Linux). Devolve o JSON cru. */
  fetchOverpass(query: string): Promise<string> {
    return safeInvoke<string>("fetch_overpass", { query });
  },
  /** Tile do mapa de referência do OSM, PNG em base64 (pelo Rust, idem). */
  fetchOsmTile(z: number, x: number, y: number): Promise<string> {
    return safeInvoke<string>("fetch_osm_tile", { z, x, y });
  },
  /** Tile de qualquer fornecedor da lista de mapas base (`mapasBase.ts`), imagem em base64. */
  fetchMapTile(url: string): Promise<string> {
    return safeInvoke<string>("fetch_map_tile", { url });
  },
  /** Endereço → coordenadas (Nominatim). */
  geocodePlace(query: string): Promise<{ nome: string; lat: number; lon: number }[]> {
    return safeInvoke("geocode_place", { query });
  },
  /** Grava o PNG do fundo de mapa no caso; devolve o caminho relativo. */
  saveCroquiBackground(workspacePath: string, pngBase64: string, nome: string): Promise<string> {
    return safeInvoke<string>("save_croqui_background", { workspacePath, pngBase64, nome });
  },

  saveCroquiThumbnail(workspacePath: string, croquiId: string, pngBase64: string): Promise<string> {
    return safeInvoke<string>("save_croqui_thumbnail", { workspacePath, croquiId, pngBase64 });
  },

  /** ~/SICRO/Casos (ou equivalente): onde os casos nascem. */
  defaultWorkspaceParent(): Promise<string> {
    return safeInvoke<string>("default_workspace_parent", {});
  },

  createCroqui(
    workspacePath: string,
    input: NewCroquiInput,
  ): Promise<CroquiDocPayload> {
    return safeInvoke<CroquiDocPayload>("create_croqui", {
      workspacePath,
      input,
    });
  },

  listCroquis(workspacePath: string): Promise<Croqui[]> {
    return safeInvoke<Croqui[]>("list_croquis", { workspacePath });
  },

  readCroqui(workspacePath: string, croquiId: string): Promise<CroquiDocPayload> {
    return safeInvoke<CroquiDocPayload>("read_croqui", {
      workspacePath,
      croquiId,
    });
  },

  saveCroqui(
    workspacePath: string,
    croquiId: string,
    doc: unknown,
  ): Promise<Croqui> {
    return safeInvoke<Croqui>("save_croqui", {
      workspacePath,
      croquiId,
      doc,
    });
  },

  /** Apaga a linha e o .sicrocroqui; PNGs já exportados ficam (histórico pericial). */
  deleteCroqui(workspacePath: string, croquiId: string): Promise<void> {
    return safeInvoke<void>("delete_croqui", {
      workspacePath,
      croquiId,
    });
  },

  /** Devolve o caminho do PNG relativo ao workspace. */
  exportCroquiPng(
    workspacePath: string,
    croquiId: string,
    input: ExportCroquiPngInput,
  ): Promise<string> {
    return safeInvoke<string>("export_croqui_png", {
      workspacePath,
      croquiId,
      input,
    });
  },

  /** PDF (base64) em `croquis/exports/`; devolve o caminho relativo. */
  exportCroquiPdf(workspacePath: string, croquiId: string, pdfBase64: string): Promise<string> {
    return safeInvoke<string>("export_croqui_pdf", { workspacePath, croquiId, pdfBase64 });
  },

  /** Corrige a lente, recorta o retângulo escolhido e grava derivado + sidecar no workspace. */
  importDroneImage(
    workspacePath: string,
    input: DroneImportInput,
  ): Promise<DroneImportResult> {
    return safeInvoke<DroneImportResult>("import_drone_image", {
      workspacePath,
      input,
    });
  },

  // ----- Vídeo -----

  /** Remove o vídeo e o que foi marcado nele (o log de operações fica). */
  deleteVideoMedia(workspacePath: string, mediaId: string): Promise<void> {
    return safeInvoke<void>("delete_video_media", { workspacePath, mediaId });
  },

  /** Copia para videos/originais/, calcula SHA-256 e roda ffprobe. */
  registerVideoMedia(
    workspacePath: string,
    input: RegisterVideoInput,
  ): Promise<VideoMedia> {
    return safeInvoke<VideoMedia>("register_video_media", {
      workspacePath,
      input,
    });
  },

  listVideoClocks(workspacePath: string): Promise<VideoClockCalibration[]> {
    return safeInvoke<VideoClockCalibration[]>("list_video_clocks", { workspacePath });
  },

  setVideoClock(
    workspacePath: string,
    input: SetVideoClockInput,
  ): Promise<VideoClockCalibration> {
    return safeInvoke<VideoClockCalibration>("set_video_clock", { workspacePath, input });
  },

  deleteVideoClock(workspacePath: string, mediaHash: string): Promise<void> {
    return safeInvoke<void>("delete_video_clock", { workspacePath, mediaHash });
  },

  /** Exporta o trecho como cópia registrada no caso; o original não muda. */
  exportVideoClip(workspacePath: string, input: ExportClipInput): Promise<ExportClipResult> {
    return safeInvoke<ExportClipResult>("export_video_clip", { workspacePath, input });
  },

  /** Caminho absoluto da miniatura (gerada na 1ª vez, no cache do app). */
  videoThumbnail(workspacePath: string, mediaId: string): Promise<string> {
    return safeInvoke<string>("video_thumbnail", { workspacePath, mediaId });
  },

  listVideoMedia(workspacePath: string): Promise<VideoMedia[]> {
    return safeInvoke<VideoMedia[]>("list_video_media", { workspacePath });
  },

  /** Mídia + eventos + exportações + storyboard. */
  openVideoMedia(workspacePath: string, mediaId: string): Promise<VideoBundle> {
    return safeInvoke<VideoBundle>("open_video_media", {
      workspacePath,
      mediaId,
    });
  },

  createVideoEvent(
    workspacePath: string,
    input: CreateVideoEventInput,
  ): Promise<VideoEvent> {
    return safeInvoke<VideoEvent>("create_video_event", {
      workspacePath,
      input,
    });
  },

  updateVideoEvent(
    workspacePath: string,
    eventId: string,
    input: UpdateVideoEventInput,
  ): Promise<VideoEvent> {
    return safeInvoke<VideoEvent>("update_video_event", {
      workspacePath,
      eventId,
      input,
    });
  },

  deleteVideoEvent(workspacePath: string, eventId: string): Promise<void> {
    return safeInvoke<void>("delete_video_event", { workspacePath, eventId });
  },

  /** Extrai o quadro via FFmpeg (não é captura do player) e persiste PNG + sidecar. */
  collectVideoFrame(
    workspacePath: string,
    input: CollectFrameInput,
  ): Promise<CollectFrameResult> {
    return safeInvoke<CollectFrameResult>("collect_video_frame", {
      workspacePath,
      input,
    });
  },

  /** Põe a imagem do quadro (arquivo do registro, resolução cheia) na área de transferência. */
  copyStoryboardFrameImage(workspacePath: string, frameId: string): Promise<void> {
    return safeInvoke<void>("copy_storyboard_frame_image", { workspacePath, frameId });
  },

  updateStoryboardFrame(
    workspacePath: string,
    frameId: string,
    input: UpdateStoryboardFrameInput,
  ): Promise<VideoStoryboardFrame> {
    return safeInvoke<VideoStoryboardFrame>("update_storyboard_frame", {
      workspacePath,
      frameId,
      input,
    });
  },

  deleteStoryboardFrame(
    workspacePath: string,
    frameId: string,
    deletePng?: boolean,
  ): Promise<void> {
    return safeInvoke<void>("delete_storyboard_frame", {
      workspacePath,
      frameId,
      deletePng,
    });
  },

  listVideoOperationLogs(
    workspacePath: string,
    mediaHash: string,
    limit?: number,
  ): Promise<VideoOperationLog[]> {
    return safeInvoke<VideoOperationLog[]>("list_video_operation_logs", {
      workspacePath,
      mediaHash,
      limit,
    });
  },

  // ----- Velocidade (vídeo) -----

  /** Resolve a homografia (DLT 4 pts para "plane", afim 2 pts para "line"), calcula o RMS e persiste. */
  createSpeedCalibration(
    workspacePath: string,
    input: CreateSpeedCalibrationInput,
  ): Promise<VideoSpeedCalibration> {
    return safeInvoke<VideoSpeedCalibration>("create_speed_calibration", {
      workspacePath,
      input,
    });
  },

  /** Projeta a trajetória pela homografia; regressão + Monte Carlo com ≥3 pts, média sem IC com 2. */
  computeSpeed(
    workspacePath: string,
    input: ComputeSpeedInput,
  ): Promise<VideoSpeedCalculation> {
    return safeInvoke<VideoSpeedCalculation>("compute_speed", {
      workspacePath,
      input,
    });
  },

  listSpeedCalibrations(
    workspacePath: string,
    mediaHash: string,
  ): Promise<VideoSpeedCalibration[]> {
    return safeInvoke<VideoSpeedCalibration[]>("list_speed_calibrations", {
      workspacePath,
      mediaHash,
    });
  },

  listSpeedCalculations(
    workspacePath: string,
    mediaHash: string,
  ): Promise<VideoSpeedCalculation[]> {
    return safeInvoke<VideoSpeedCalculation[]>("list_speed_calculations", {
      workspacePath,
      mediaHash,
    });
  },

  listSpeedCalculationsForOccurrence(
    workspacePath: string,
  ): Promise<VideoSpeedCalculation[]> {
    return safeInvoke<VideoSpeedCalculation[]>(
      "list_speed_calculations_for_occurrence",
      { workspacePath },
    );
  },

  getSpeedCalibration(
    workspacePath: string,
    id: string,
  ): Promise<VideoSpeedCalibration> {
    return safeInvoke<VideoSpeedCalibration>("get_speed_calibration", {
      workspacePath,
      id,
    });
  },

  // ----- Medição de distância (vídeo) -----

  /** Usa a MESMA homografia da velocidade; Monte Carlo só com σ (2 pontos não têm IC de regressão). */
  createDistanceMeasurement(
    workspacePath: string,
    input: CreateDistanceMeasurementInput,
  ): Promise<VideoDistanceMeasurement> {
    return safeInvoke<VideoDistanceMeasurement>("create_distance_measurement", {
      workspacePath,
      input,
    });
  },

  listDistanceMeasurements(
    workspacePath: string,
    mediaHash: string,
  ): Promise<VideoDistanceMeasurement[]> {
    return safeInvoke<VideoDistanceMeasurement[]>("list_distance_measurements", {
      workspacePath,
      mediaHash,
    });
  },

  listDistanceMeasurementsForOccurrence(
    workspacePath: string,
  ): Promise<VideoDistanceMeasurement[]> {
    return safeInvoke<VideoDistanceMeasurement[]>(
      "list_distance_measurements_for_occurrence",
      { workspacePath },
    );
  },

  // ----- Central de Evidências + Integridade -----

  /** `{ deep: true }` recalcula o SHA-256 dos itens com hash (lento em vídeos grandes). */
  verifyWorkspaceIntegrity(
    workspacePath: string,
    options?: VerifyOptions,
  ): Promise<WorkspaceIntegrityReport> {
    return safeInvoke<WorkspaceIntegrityReport>(
      "verify_workspace_integrity",
      { workspacePath, options: options ?? null },
    );
  },

  listEvidenceLinks(workspacePath: string): Promise<EvidenceLink[]> {
    return safeInvoke<EvidenceLink[]>("list_evidence_links", {
      workspacePath,
    });
  },

  openEvidenceFile(
    workspacePath: string,
    relativePath: string,
  ): Promise<void> {
    return safeInvoke<void>("open_evidence_file", {
      workspacePath,
      relativePath,
    });
  },

  revealEvidenceInFolder(
    workspacePath: string,
    relativePath: string,
  ): Promise<void> {
    return safeInvoke<void>("reveal_evidence_in_folder", {
      workspacePath,
      relativePath,
    });
  },

  /** Verifica e grava o relatório HTML em reports/. */
  generateWorkspaceIntegrityReport(
    workspacePath: string,
    options?: VerifyOptions,
  ): Promise<IntegrityReportArtifact> {
    return safeInvoke<IntegrityReportArtifact>(
      "generate_workspace_integrity_report",
      { workspacePath, options: options ?? null },
    );
  },

  // ----- Imagem -----

  createImageAnalysisFromEvidence(
    workspacePath: string,
    input: CreateImageAnalysisInput,
  ): Promise<ImageAnalysis> {
    return safeInvoke<ImageAnalysis>(
      "create_image_analysis_from_evidence",
      { workspacePath, input },
    );
  },

  createImageAnalysisFromFile(
    workspacePath: string,
    input: ImportLocalImageInput,
  ): Promise<ImageAnalysis> {
    return safeInvoke<ImageAnalysis>("create_image_analysis_from_file", {
      workspacePath,
      input,
    });
  },

  listImageAnalyses(workspacePath: string): Promise<ImageAnalysis[]> {
    return safeInvoke<ImageAnalysis[]>("list_image_analyses", {
      workspacePath,
    });
  },

  readImageAnalysis(
    workspacePath: string,
    analysisId: string,
  ): Promise<ImageAnalysisPayload> {
    return safeInvoke<ImageAnalysisPayload>("read_image_analysis", {
      workspacePath,
      analysisId,
    });
  },

  saveImageAnalysis(
    workspacePath: string,
    analysisId: string,
    input: SaveImageAnalysisInput,
  ): Promise<ImageAnalysis> {
    return safeInvoke<ImageAnalysis>("save_image_analysis", {
      workspacePath,
      analysisId,
      input,
    });
  },

  exportImageDerivative(
    workspacePath: string,
    analysisId: string,
    input: ExportImageInput,
  ): Promise<ImageExport> {
    return safeInvoke<ImageExport>("export_image_derivative", {
      workspacePath,
      analysisId,
      input,
    });
  },

  readImageAsset(
    workspacePath: string,
    relativePath: string,
  ): Promise<ImageAssetBytes> {
    return safeInvoke<ImageAssetBytes>("read_image_asset", {
      workspacePath,
      relativePath,
    });
  },

  /** Todos os metadados (exiftool quando instalado; senão EXIF + XMP internos). */
  readAllImageMetadata(
    workspacePath: string,
    relativePath: string,
  ): Promise<{ source: string; entries: { group: string; tag: string; value: string }[] }> {
    return safeInvoke("read_all_image_metadata", { workspacePath, relativePath });
  },
  getImageMetadata(
    workspacePath: string,
    relativePath: string,
    computeHash?: boolean,
  ): Promise<ImageMetadata> {
    return safeInvoke<ImageMetadata>("get_image_metadata", {
      workspacePath,
      relativePath,
      computeHash: computeHash ?? false,
    });
  },

  listImageOperationLogs(
    workspacePath: string,
    analysisId: string,
    limit?: number,
  ): Promise<ImageOperationLog[]> {
    return safeInvoke<ImageOperationLog[]>("list_image_operation_logs", {
      workspacePath,
      analysisId,
      limit,
    });
  },

  /** 256 bins R/G/B/Lum + estatísticas. */
  computeImageHistogram(
    workspacePath: string,
    relativePath: string,
  ): Promise<ImageHistogram> {
    return safeInvoke<ImageHistogram>("compute_image_histogram", {
      workspacePath,
      relativePath,
    });
  },

  applyOperationStack(
    workspacePath: string,
    input: ApplyOperationStackInput,
  ): Promise<ApplyOperationStackResult> {
    return safeInvoke<ApplyOperationStackResult>("apply_operation_stack", {
      workspacePath,
      input,
    });
  },

  /** Preview sobre um bitmap já reduzido no cliente (base64): não abre o original, por isso é rápido. */
  /** Miniaturas da galeria de filtros: pilha atual + cada candidato (JPEG base64; "" se falhar). */
  filterThumbnails(input: {
    image_base64: string;
    operations: ApplyOperationStackInput["operations"];
    adjustments?: ApplyOperationStackInput["adjustments"];
    candidates: ApplyOperationStackInput["operations"];
  }): Promise<string[]> {
    return safeInvoke<string[]>("filter_thumbnails", { input });
  },
  applyOperationStackPreview(input: {
    image_base64: string;
    operations: ApplyOperationStackInput["operations"];
    adjustments?: ApplyOperationStackInput["adjustments"];
  }): Promise<ApplyOperationPreviewResult> {
    return safeInvoke<ApplyOperationPreviewResult>(
      "apply_operation_stack_preview",
      { input },
    );
  },

  /** Grava a região da seleção como camada PNG; `apply_processing` recorta do resultado em vez do original. */
  copyRegionToLayer(
    workspacePath: string,
    input: {
      relative_path: string;
      mask: Record<string, unknown>;
      layer_id: string;
      apply_processing?: boolean;
      adjustments?: ApplyOperationStackInput["adjustments"];
      operations?: ApplyOperationStackInput["operations"];
    },
  ): Promise<{
    relative_path: string;
    x: number;
    y: number;
    width: number;
    height: number;
    hash_sha256: string;
    base64: string;
    mime: string;
  }> {
    return safeInvoke("copy_region_to_layer", { workspacePath, input });
  },

  /** HTML autocontido em imagens/relatorios/. */
  generateImageAnalysisReport(
    workspacePath: string,
    analysisId: string,
  ): Promise<ImageAnalysisReportArtifact> {
    return safeInvoke<ImageAnalysisReportArtifact>(
      "generate_image_analysis_report",
      { workspacePath, analysisId },
    );
  },

  // ----- Backup, saúde do sistema e contadores -----

  /** ZIP .sicrobackup; `destination` padrão é <workspace>/backups/. */
  generateWorkspaceBackup(
    workspacePath: string,
    destination?: string,
    boLabel?: string,
  ): Promise<BackupArtifact> {
    return safeInvoke<BackupArtifact>("generate_workspace_backup", {
      workspacePath,
      destination: destination ?? null,
      boLabel: boLabel ?? null,
    });
  },

  /** Incremental, 1 .sicrobackup por caso; emite `global-backup-progress` por caso. */
  generateGlobalBackup(
    cases: GlobalCaseInput[],
    destination: string,
  ): Promise<GlobalBackupReport> {
    return safeInvoke<GlobalBackupReport>("generate_global_backup", {
      cases,
      destination,
    });
  },

  /** Não sobrescreve casos existentes sem `overwrite`; emite `restore-backup-progress` por caso. */
  restoreBackup(
    sourceDir: string,
    options?: {
      casesParent?: string | null;
      restoreConfig?: boolean;
      overwrite?: boolean;
    },
  ): Promise<RestoreReport> {
    return safeInvoke<RestoreReport>("restore_backup", {
      sourceDir,
      casesParent: options?.casesParent ?? null,
      restoreConfig: options?.restoreConfig ?? true,
      overwrite: options?.overwrite ?? false,
    });
  },

  getSystemHealthSnapshot(
    workspacePath?: string | null,
  ): Promise<SystemHealthSnapshot> {
    return safeInvoke<SystemHealthSnapshot>("get_system_health_snapshot", {
      workspacePath: workspacePath ?? null,
    });
  },

  getOccurrenceCounts(workspacePath: string): Promise<WorkspaceCounters> {
    return safeInvoke<WorkspaceCounters>("get_occurrence_counts", {
      workspacePath,
    });
  },

  /** HTML em <workspace>/reports/system_health_<TS>.html. */
  generateSystemHealthReport(
    workspacePath?: string | null,
  ): Promise<HealthReportArtifact> {
    return safeInvoke<HealthReportArtifact>(
      "generate_system_health_report",
      { workspacePath: workspacePath ?? null },
    );
  },

  // ----- Áudio -----

  /** Extrai a trilha para WAV de análise, com hash e custódia. */
  extractAudioFromVideo(
    workspacePath: string,
    videoPath: string,
    sourceVideoSha256?: string | null,
  ): Promise<AudioMedia> {
    return safeInvoke<AudioMedia>("extract_audio_from_video", {
      workspacePath,
      videoPath,
      sourceVideoSha256: sourceVideoSha256 ?? null,
    });
  },

  /** Preserva o original e gera o WAV de análise. */
  importAudioFile(workspacePath: string, sourcePath: string): Promise<AudioMedia> {
    return safeInvoke<AudioMedia>("import_audio_file", {
      workspacePath,
      sourcePath,
    });
  },

  listAudioMedia(workspacePath: string): Promise<AudioMedia[]> {
    return safeInvoke<AudioMedia[]>("list_audio_media", { workspacePath });
  },

  openAudioMedia(workspacePath: string, audioId: string): Promise<AudioMedia> {
    return safeInvoke<AudioMedia>("open_audio_media", { workspacePath, audioId });
  },

  /** PNG via FFmpeg; devolve o caminho relativo. */
  audioSpectrogram(workspacePath: string, audioId: string): Promise<string> {
    return safeInvoke<string>("audio_spectrogram", { workspacePath, audioId });
  },

  /** Pico/RMS/DC/clipping do WAV de análise. */
  audioMeasure(
    workspacePath: string,
    audioId: string,
  ): Promise<AudioMeasurements> {
    return safeInvoke<AudioMeasurements>("audio_measure", {
      workspacePath,
      audioId,
    });
  },

  /** Espectrograma da janela [t0, t1] no tamanho da tela. */
  audioSpectrogramData(
    workspacePath: string,
    audioId: string,
    opts: { t0: number; t1: number; width: number; height: number; fftSize: number; logFreq: boolean; fMax: number | null },
  ): Promise<SpectroImage> {
    return safeInvoke<SpectroImage>("audio_spectrogram_data", {
      workspacePath,
      audioId,
      t0: opts.t0,
      t1: opts.t1,
      width: opts.width,
      height: opts.height,
      fftSize: opts.fftSize,
      logFreq: opts.logFreq,
      fMax: opts.fMax,
    });
  },

  /** Welch FFT; `fftSize` potência de 2 (padrão 4096). */
  audioSpectrum(
    workspacePath: string,
    audioId: string,
    fftSize?: number,
  ): Promise<SpectrumResult> {
    return safeInvoke<SpectrumResult>("audio_spectrum", {
      workspacePath,
      audioId,
      fftSize: fftSize ?? null,
    });
  },

  audioAuthenticity(workspacePath: string, audioId: string): Promise<AuthenticityReport> {
    return safeInvoke<AuthenticityReport>("audio_authenticity", { workspacePath, audioId });
  },

  /** Compara o ENF com uma gravação de referência da rede. */
  audioEnfCompare(
    workspacePath: string,
    audioId: string,
    referenceAudioId: string,
    nominalHz: number | null,
  ): Promise<EnfComparison> {
    return safeInvoke<EnfComparison>("audio_enf_compare", {
      workspacePath,
      audioId,
      referenceAudioId,
      nominalHz,
    });
  },

  /** `nominalHz` null/ausente = automático (50/60). */
  audioEnf(
    workspacePath: string,
    audioId: string,
    nominalHz?: number | null,
  ): Promise<EnfResult> {
    return safeInvoke<EnfResult>("audio_enf", {
      workspacePath,
      audioId,
      nominalHz: nominalHz ?? null,
    });
  },

  /** Novo clipe derivado (kind "recorte") com hash + custódia; o original não muda. */
  extractAudioClip(
    workspacePath: string,
    audioId: string,
    startS: number,
    endS: number,
  ): Promise<AudioMedia> {
    return safeInvoke<AudioMedia>("extract_audio_clip", {
      workspacePath,
      audioId,
      startS,
      endS,
    });
  },

  /** Novo derivado (kind "compilacao") com manifesto .compilacao.json; `segments` em snake_case (struct serde). */
  compileAudioClips(
    workspacePath: string,
    segments: {
      audio_id: string;
      start_s: number;
      end_s: number;
      label: string;
    }[],
    gapMs?: number,
  ): Promise<AudioMedia> {
    return safeInvoke<AudioMedia>("compile_audio_clips", {
      workspacePath,
      segments,
      gapMs,
    });
  },

  addAudioMarker(
    workspacePath: string,
    audioSha256: string,
    tSeconds: number,
    label: string,
  ): Promise<AudioMarker> {
    return safeInvoke<AudioMarker>("add_audio_marker", {
      workspacePath,
      audioSha256,
      tSeconds,
      label,
    });
  },

  listAudioMarkers(
    workspacePath: string,
    audioSha256: string,
  ): Promise<AudioMarker[]> {
    return safeInvoke<AudioMarker[]>("list_audio_markers", {
      workspacePath,
      audioSha256,
    });
  },

  deleteAudioMarker(workspacePath: string, markerId: string): Promise<void> {
    return safeInvoke<void>("delete_audio_marker", { workspacePath, markerId });
  },

  /** Derivado realçado (kind "realce") por filtros FFmpeg: "denoise" | "highpass" | "lowpass" | "normalize". */
  enhanceAudio(
    workspacePath: string,
    sourceAudioId: string,
    filters: string[],
    /** Trecho só de ruído (A–B) para a redução por amostra. */
    noiseProfile?: { start_s: number; end_s: number } | null,
  ): Promise<AudioMedia> {
    return safeInvoke<AudioMedia>("enhance_audio", {
      workspacePath,
      sourceAudioId,
      filters,
      noiseProfile: noiseProfile ?? null,
    });
  },

  listAudioTranscript(
    workspacePath: string,
    audioSha256: string,
  ): Promise<AudioTranscriptSegment[]> {
    return safeInvoke<AudioTranscriptSegment[]>("list_audio_transcript", {
      workspacePath,
      audioSha256,
    });
  },

  /** Replace-all; devolve os segmentos com os ids gerados pelo backend. */
  saveAudioTranscript(
    workspacePath: string,
    audioSha256: string,
    segments: {
      idx: number;
      t_start: number;
      t_end: number | null;
      speaker: string;
      text: string;
      ai: TranscriptAi | null;
    }[],
  ): Promise<AudioTranscriptSegment[]> {
    return safeInvoke<AudioTranscriptSegment[]>("save_audio_transcript", {
      workspacePath,
      audioSha256,
      segments,
    });
  },

  whisperStatus(whisperBin?: string): Promise<WhisperStatus> {
    return safeInvoke<WhisperStatus>("whisper_status", {
      whisperBin: whisperBin ?? null,
    });
  },

  /** Rascunho local (whisper.cpp, offline); não persiste — o perito revisa. */
  transcribeAudio(
    workspacePath: string,
    audioId: string,
    opts: {
      modelPath: string;
      whisperBin?: string | null;
      language?: string | null;
      vadModelPath?: string | null;
    },
  ): Promise<TranscriptCandidate[]> {
    return safeInvoke<TranscriptCandidate[]>("transcribe_audio", {
      workspacePath,
      audioId,
      options: {
        model_path: opts.modelPath,
        whisper_bin: opts.whisperBin ?? null,
        language: opts.language ?? null,
        vad_model_path: opts.vadModelPath ?? null,
      },
    });
  },

  // ----- Gerenciador de IA -----

  /** Builds do whisper.cpp + modelos + se há GPU NVIDIA. */
  getAiCatalog(): Promise<AiCatalog> {
    return safeInvoke<AiCatalog>("get_ai_catalog", {});
  },

  getAiStatus(): Promise<AiStatus> {
    return safeInvoke<AiStatus>("get_ai_status", {});
  },

  /** Progresso via evento "ai-download-progress"; auto-configura os caminhos. */
  installAiAsset(assetId: string): Promise<AiStatus> {
    return safeInvoke<AiStatus>("install_ai_asset", { assetId });
  },

  removeAiAsset(assetId: string): Promise<AiStatus> {
    return safeInvoke<AiStatus>("remove_ai_asset", { assetId });
  },

  /** sherpa-onnx + 2 modelos, hash fixo. */
  installDiarization(): Promise<AiStatus> {
    return safeInvoke<AiStatus>("install_diarization", {});
  },

  removeDiarization(): Promise<AiStatus> {
    return safeInvoke<AiStatus>("remove_diarization", {});
  },

  installPessoas(): Promise<AiStatus> {
    return safeInvoke<AiStatus>("install_pessoas", {});
  },

  removePessoas(): Promise<AiStatus> {
    return safeInvoke<AiStatus>("remove_pessoas", {});
  },

  // --- IA da Fase 2 (contratos-fase2.md; `ia_commands.rs`, P2.1). Progresso: "ai-download-progress", id "gpu" | "rastreador" ---
  iaEstado(): Promise<EstadoIa> {
    return safeInvoke<EstadoIa>("ia_estado", {});
  },

  /** Baixa a aceleração por GPU e roda o autoteste em processo filho. */
  iaGpuInstalar(): Promise<EstadoIa> {
    return safeInvoke<EstadoIa>("ia_gpu_instalar", {});
  },

  iaGpuRemover(): Promise<EstadoIa> {
    return safeInvoke<EstadoIa>("ia_gpu_remover", {});
  },

  /** "Testar de novo". */
  iaGpuAutoteste(): Promise<EstadoIa> {
    return safeInvoke<EstadoIa>("ia_gpu_autoteste", {});
  },

  iaRastreadorInstalar(): Promise<EstadoIa> {
    return safeInvoke<EstadoIa>("ia_rastreador_instalar", {});
  },

  iaRastreadorRemover(): Promise<EstadoIa> {
    return safeInvoke<EstadoIa>("ia_rastreador_remover", {});
  },

  /** Item "Ocultação" (P4.5): os 6 modelos da redação, SHA-256 conferido. */
  iaRedacaoInstalar(): Promise<EstadoIa> {
    return safeInvoke<EstadoIa>("ia_redacao_instalar", {});
  },

  iaRedacaoRemover(): Promise<EstadoIa> {
    return safeInvoke<EstadoIa>("ia_redacao_remover", {});
  },

  // --- Rastreio no vídeo ---
  pessoasClasses(): Promise<ClasseInfo[]> {
    return safeInvoke<ClasseInfo[]>("pessoas_classes", {});
  },

  pessoasSeguirMancha(workspacePath: string, mediaHash: string, marca: MarcaMancha): Promise<ResultadoMancha> {
    return safeInvoke<ResultadoMancha>("pessoas_seguir_mancha", { workspacePath, mediaHash, marca });
  },

  installSuperres(): Promise<AiStatus> {
    return safeInvoke<AiStatus>("install_superres", {});
  },

  removeSuperres(): Promise<AiStatus> {
    return safeInvoke<AiStatus>("remove_superres", {});
  },

  // --- Leitura e realce de imagem (5.3) ---
  realceCancelar(): Promise<void> {
    return safeInvoke<void>("realce_cancelar", {});
  },

  realceListar(workspacePath: string, mediaHash: string): Promise<ArquivoRealce[]> {
    return safeInvoke<ArquivoRealce[]>("realce_listar", { workspacePath, mediaHash });
  },

  realceParaStoryboard(
    workspacePath: string,
    mediaHash: string,
    resultadoId: string,
    titulo?: string,
  ): Promise<VideoStoryboardFrame> {
    return safeInvoke<VideoStoryboardFrame>("realce_para_storyboard", { workspacePath, mediaHash, resultadoId, titulo });
  },

  realceQuadro(workspacePath: string, mediaHash: string, t: number, comLente: boolean): Promise<QuadroTrabalho> {
    return safeInvoke<QuadroTrabalho>("realce_quadro", { workspacePath, mediaHash, t, comLente });
  },

  realceMedia(workspacePath: string, mediaHash: string, params: ParamsMedia): Promise<ResultadoMedia> {
    return safeInvoke<ResultadoMedia>("realce_media", { workspacePath, mediaHash, params });
  },

  realceSuperres(workspacePath: string, mediaHash: string, params: ParamsSuperRes): Promise<ResultadoSuperRes> {
    return safeInvoke<ResultadoSuperRes>("realce_superres", { workspacePath, mediaHash, params });
  },

  realceSuperresImagem(
    workspacePath: string,
    params: { relative_path: string; roi: Roi | null; escala: 2 | 4 },
  ): Promise<ResultadoSuperResImagem> {
    return safeInvoke<ResultadoSuperResImagem>("realce_superres_imagem", { workspacePath, params });
  },

  realceLenteObter(workspacePath: string, mediaHash: string): Promise<PerfilLente | null> {
    return safeInvoke<PerfilLente | null>("realce_lente_obter", { workspacePath, mediaHash });
  },

  realceLenteSalvar(workspacePath: string, mediaHash: string, perfil: PerfilLente): Promise<void> {
    return safeInvoke<void>("realce_lente_salvar", { workspacePath, mediaHash, perfil });
  },

  realceLenteApagar(workspacePath: string, mediaHash: string): Promise<void> {
    return safeInvoke<void>("realce_lente_apagar", { workspacePath, mediaHash });
  },

  realceLenteListar(workspacePath: string): Promise<PerfilDeVideo[]> {
    return safeInvoke<PerfilDeVideo[]>("realce_lente_listar", { workspacePath });
  },

  realceLentePrevia(
    workspacePath: string,
    mediaHash: string,
    t: number,
    perfil: PerfilLente,
    maxLado?: number,
  ): Promise<PreviaLente> {
    return safeInvoke<PreviaLente>("realce_lente_previa", { workspacePath, mediaHash, t, perfil, maxLado });
  },

  realceQuadroCorrigido(workspacePath: string, mediaHash: string, t: number): Promise<ArquivoRealce> {
    return safeInvoke<ArquivoRealce>("realce_quadro_corrigido", { workspacePath, mediaHash, t });
  },

  realcePerspectiva(workspacePath: string, mediaHash: string, params: ParamsPerspectiva): Promise<ResultadoPerspectiva> {
    return safeInvoke<ResultadoPerspectiva>("realce_perspectiva", { workspacePath, mediaHash, params });
  },

  realceEstabilizacaoDisponivel(): Promise<EstadoEstabilizacao> {
    return safeInvoke<EstadoEstabilizacao>("realce_estabilizacao_disponivel", {});
  },

  realceEstabilizar(workspacePath: string, mediaHash: string, params: ParamsEstabilizar): Promise<VideoDerivado> {
    return safeInvoke<VideoDerivado>("realce_estabilizar", { workspacePath, mediaHash, params });
  },

  realceLenteVideo(workspacePath: string, mediaHash: string): Promise<VideoDerivado> {
    return safeInvoke<VideoDerivado>("realce_lente_video", { workspacePath, mediaHash });
  },

  // --- Pessoas no vídeo ---
  pessoasListar(workspacePath: string, mediaHash: string): Promise<PessoasEstado> {
    return safeInvoke<PessoasEstado>("pessoas_listar", { workspacePath, mediaHash });
  },

  pessoasRastrear(
    workspacePath: string,
    mediaHash: string,
    opcoes: OpcoesRastreio,
  ): Promise<PessoasEstado> {
    return safeInvoke<PessoasEstado>("pessoas_rastrear", { workspacePath, mediaHash, opcoes });
  },

  /** `daAnalise` = só as esperas do "Da análise" da Edição (a tarefa da análise segue). */
  pessoasCancelar(daAnalise?: boolean): Promise<void> {
    return safeInvoke<void>("pessoas_cancelar", daAnalise ? { daAnalise: true } : {});
  },

  pessoasEditar(workspacePath: string, mediaHash: string, edicao: EdicaoPessoa): Promise<PessoasEstado> {
    return safeInvoke<PessoasEstado>("pessoas_editar", { workspacePath, mediaHash, edicao });
  },

  pessoasExportarVideo(
    workspacePath: string,
    mediaHash: string,
    desenho: OpcoesDesenho,
    comAudio: boolean,
  ): Promise<ArquivoGerado> {
    return safeInvoke<ArquivoGerado>("pessoas_exportar_video", { workspacePath, mediaHash, desenho, comAudio });
  },

  pessoasExportarQuadros(
    workspacePath: string,
    mediaHash: string,
    tempos: number[],
    desenho: OpcoesDesenho,
  ): Promise<QuadroPessoas[]> {
    return safeInvoke<QuadroPessoas[]>("pessoas_exportar_quadros", { workspacePath, mediaHash, tempos, desenho });
  },

  pessoasExportarTabela(workspacePath: string, mediaHash: string): Promise<TabelaGerada> {
    return safeInvoke<TabelaGerada>("pessoas_exportar_tabela", { workspacePath, mediaHash });
  },

  /** `numSpeakers` null = automático. */
  diarizeAudio(
    workspacePath: string,
    audioId: string,
    numSpeakers: number | null,
  ): Promise<AudioDiarization> {
    return safeInvoke<AudioDiarization>("diarize_audio", { workspacePath, audioId, numSpeakers });
  },

  getAudioDiarization(workspacePath: string, audioSha256: string): Promise<AudioDiarization | null> {
    return safeInvoke<AudioDiarization | null>("get_audio_diarization", { workspacePath, audioSha256 });
  },

  saveDiarizationNames(workspacePath: string, audioSha256: string, names: string[]): Promise<void> {
    return safeInvoke<void>("save_diarization_names", { workspacePath, audioSha256, names });
  },

  /** Opt-in: só informa a última release do whisper.cpp. */
  checkAiUpdates(): Promise<AiUpdateInfo> {
    return safeInvoke<AiUpdateInfo>("check_ai_updates", {});
  },
  /** Opt-in: atualiza o motor para a última release upstream. */
  updateWhisperEngine(): Promise<AiStatus> {
    return safeInvoke<AiStatus>("update_whisper_engine", {});
  },

  // ===== Edição (Fase 0): comandos edicao_* (arquitetura §5.12). Registro no backend: P0.1, ao fechar a fase. =====
  edicaoListar(workspacePath: string): Promise<ResumoProjeto[]> {
    return safeInvoke<ResumoProjeto[]>("edicao_listar", { workspacePath });
  },

  edicaoAbrir(workspacePath: string, projetoId: string): Promise<ProjetoAberto> {
    return safeInvoke<ProjetoAberto>("edicao_abrir", { workspacePath, projetoId });
  },

  /** Só o front grava o projeto.json; o backend carimba updated_at e gravado_por. */
  edicaoSalvar(workspacePath: string, projeto: ProjetoEdicao): Promise<Salvo> {
    return safeInvoke<Salvo>("edicao_salvar", { workspacePath, projeto });
  },

  edicaoExcluir(workspacePath: string, projetoId: string): Promise<void> {
    return safeInvoke<void>("edicao_excluir", { workspacePath, projetoId });
  },

  edicaoDuplicar(workspacePath: string, projetoId: string): Promise<ResumoProjeto> {
    return safeInvoke<ResumoProjeto>("edicao_duplicar", { workspacePath, projetoId });
  },

  edicaoAnalisar(workspacePath: string, projeto: ProjetoEdicao): Promise<Analise> {
    return safeInvoke<Analise>("edicao_analisar", { workspacePath, projeto });
  },

  edicaoMidiaInfo(workspacePath: string, sha256: string): Promise<MidiaInfo> {
    return safeInvoke<MidiaInfo>("edicao_midia_info", { workspacePath, sha256 });
  },

  edicaoMidiaPrevia(workspacePath: string, sha256: string): Promise<PreviaMidia> {
    return safeInvoke<PreviaMidia>("edicao_midia_previa", { workspacePath, sha256 });
  },

  edicaoTabelaQuadros(workspacePath: string, sha256: string): Promise<TabelaQuadros> {
    return safeInvoke<TabelaQuadros>("edicao_tabela_quadros", { workspacePath, sha256 });
  },

  edicaoQuadroEm(workspacePath: string, sha256: string, alvo: AlvoQuadro): Promise<QuadroEm> {
    return safeInvoke<QuadroEm>("edicao_quadro_em", { workspacePath, sha256, alvo });
  },

  /** `origem` = caminho absoluto do arquivo escolhido. */
  edicaoMidiaImportar(
    workspacePath: string,
    projetoId: string,
    origem: string,
    tipo: MidiaRef["tipo"],
  ): Promise<MidiaRef> {
    return safeInvoke<MidiaRef>("edicao_midia_importar", { workspacePath, projetoId, origem, tipo });
  },

  edicaoUsos(workspacePath: string, sha256: string): Promise<UsoMidia[]> {
    return safeInvoke<UsoMidia[]>("edicao_usos", { workspacePath, sha256 });
  },

  /** Corpo = bytes crus da narração; o resto vai em cabeçalhos com escape de URL (cabeçalho não leva acento). */
  async edicaoGravacaoSalvar(
    workspacePath: string,
    projetoId: string,
    mime: string,
    dados: Uint8Array,
  ): Promise<MidiaRef> {
    try {
      return await invoke<MidiaRef>("edicao_gravacao_salvar", dados, {
        headers: {
          workspace_path: encodeURIComponent(workspacePath),
          projeto_id: encodeURIComponent(projetoId),
          mime: encodeURIComponent(mime),
        },
      });
    } catch (err) {
      throw toSicroError(err);
    }
  },

  edicaoSpriteTexto(workspacePath: string, pedido: PedidoSprite): Promise<SpriteTexto> {
    return safeInvoke<SpriteTexto>("edicao_sprite_texto", { workspacePath, pedido });
  },

  edicaoAtlasCarimbo(workspacePath: string, estilo: EstiloTexto, alturaCanvas: number): Promise<AtlasCarimbo> {
    return safeInvoke<AtlasCarimbo>("edicao_atlas_carimbo", { workspacePath, estilo, alturaCanvas });
  },

  edicaoCapacidades(testarDeNovo: boolean): Promise<ResumoCapacidades> {
    return safeInvoke<ResumoCapacidades>("edicao_capacidades", { testarDeNovo });
  },

  /** Devolve o id da tarefa. `ciencias` = códigos dos avisos periciais aceitos. */
  edicaoEnfileirar(
    workspacePath: string,
    projeto: ProjetoEdicao,
    alvo: AlvoRender,
    ciencias: string[],
  ): Promise<string> {
    return safeInvoke<string>("edicao_enfileirar", { workspacePath, projeto, alvo, ciencias });
  },

  edicaoQuadroFinal(workspacePath: string, projeto: ProjetoEdicao, q: number, largura: number): Promise<QuadroFinal> {
    return safeInvoke<QuadroFinal>("edicao_quadro_final", { workspacePath, projeto, q, largura });
  },

  edicaoConferir(workspacePath: string, saidaId: string, conferida: boolean): Promise<SaidaRegistrada> {
    return safeInvoke<SaidaRegistrada>("edicao_conferir", { workspacePath, saidaId, conferida });
  },

  edicaoCancelar(tarefaId: string): Promise<void> {
    return safeInvoke<void>("edicao_cancelar", { tarefaId });
  },

  edicaoFila(): Promise<Tarefa[]> {
    return safeInvoke<Tarefa[]>("edicao_fila", {});
  },

  edicaoFilaLimpar(): Promise<Tarefa[]> {
    return safeInvoke<Tarefa[]>("edicao_fila_limpar", {});
  },

  edicaoFundo(): Promise<TarefaFundo[]> {
    return safeInvoke<TarefaFundo[]>("edicao_fundo", {});
  },

  /** Sem `projetoId`: todas as saídas do caso. */
  edicaoSaidas(workspacePath: string, projetoId?: string): Promise<SaidaRegistrada[]> {
    return safeInvoke<SaidaRegistrada[]>("edicao_saidas", { workspacePath, projetoId });
  },

  edicaoSaidaExcluir(workspacePath: string, saidaId: string): Promise<void> {
    return safeInvoke<void>("edicao_saida_excluir", { workspacePath, saidaId });
  },

  edicaoRefazer(workspacePath: string, saidaId: string): Promise<string> {
    return safeInvoke<string>("edicao_refazer", { workspacePath, saidaId });
  },

  // ----- Fase 1 (contratos-fase1.md): o integrador declara; o corpo no Rust é do pacote dono -----
  /** Intermediário de origem do clipe (P1.4). */
  edicaoOrigemPedir(workspacePath: string, projeto: ProjetoEdicao, clipeId: string): Promise<EstadoOrigem> {
    return safeInvoke<EstadoOrigem>("edicao_origem_pedir", { workspacePath, projeto, clipeId });
  },

  /** Forma de onda (P1.9); null = pedida à fila de fundo (pedir de novo quando `edicao:fundo` disser pronta). */
  edicaoOnda(workspacePath: string, sha256: string): Promise<Onda | null> {
    return safeInvoke<Onda | null>("edicao_onda", { workspacePath, sha256 });
  },

  /** Degravação do som da mídia, em tempo de fonte (P1.6; usada também pelo P1.5). */
  edicaoDegravacao(workspacePath: string, sha256: string): Promise<Degravacao> {
    return safeInvoke<Degravacao>("edicao_degravacao", { workspacePath, sha256 });
  },

  edicaoRetratoCalibracao(workspacePath: string, calibracaoId: string): Promise<RetratoCalibracao> {
    return safeInvoke<RetratoCalibracao>("edicao_retrato_calibracao", { workspacePath, calibracaoId });
  },

  edicaoRetratoCalculo(workspacePath: string, calculoId: string): Promise<RetratoCalculo> {
    return safeInvoke<RetratoCalculo>("edicao_retrato_calculo", { workspacePath, calculoId });
  },

  // CONTRATO: fecho da Fase 1 (contratos-fase1 (g)).
  /** Situação do intermediário de origem do clipe SEM pedir (o cartão e o palco perguntam); null = nem pronto nem na fila. */
  edicaoOrigemEstado(workspacePath: string, projeto: ProjetoEdicao, clipeId: string): Promise<EstadoOrigem | null> {
    return safeInvoke<EstadoOrigem | null>("edicao_origem_estado", { workspacePath, projeto, clipeId });
  },

  /** Prévia do clipe para o palco (§7.6): com busca lenta medida (p50 de 3 buscas pausadas, ms; null = sem medição)
   *  ou clipe com rampa, ré ou abaixo de 0,25×, pede o proxy à fila de fundo; devolve o que toca agora. */
  edicaoProxyPedir(workspacePath: string, projeto: ProjetoEdicao, clipeId: string, buscaP50Ms: number | null): Promise<PreviaMidia> {
    return safeInvoke<PreviaMidia>("edicao_proxy_pedir", { workspacePath, projeto, clipeId, buscaP50Ms });
  },

  /** Proveniência da mídia na análise (P1.10; `video_proveniencia_commands.rs`). */
  videoProveniencia(workspacePath: string, mediaId: string): Promise<ProvenienciaMidia> {
    return safeInvoke<ProvenienciaMidia>("video_proveniencia", { workspacePath, mediaId });
  },

  videoProvenienciaSalvar(workspacePath: string, mediaId: string, proveniencia: ProvenienciaMidia): Promise<ProvenienciaMidia> {
    return safeInvoke<ProvenienciaMidia>("video_proveniencia_salvar", { workspacePath, mediaId, proveniencia });
  },

  /** Gravadores (P4.6; `video_dvr_commands.rs`): formato do arquivo antes de registrar (null = vídeo comum);
   *  Hikvision antigo volta como erro `gravador_nao_suportado`. */
  videoDvrConferir(sourcePath: string): Promise<FormatoGravador | null> {
    return safeInvoke<FormatoGravador | null>("video_dvr_conferir", { sourcePath });
  },

  /** Cópia de trabalho (MKV, mesma lista framemd5) do vídeo de gravador já registrado; a que já existe volta igual. */
  videoDvrCopia(workspacePath: string, mediaId: string): Promise<CopiaGravador> {
    return safeInvoke<CopiaGravador>("video_dvr_copia", { workspacePath, mediaId });
  },

  /** P4.6b: cópia de trabalho do arquivo escolhido, provada antes de o original entrar no caso (avanço no evento
   *  "dvr-progress"); cancelada, erro "cancelado" e nada no caso. */
  videoDvrPreparar(workspacePath: string, sourcePath: string): Promise<PreparoGravador> {
    return safeInvoke<PreparoGravador>("video_dvr_preparar", { workspacePath, sourcePath });
  },

  /** P4.6b: registra a cópia preparada para o original já registrado. */
  videoDvrRegistrar(workspacePath: string, mediaId: string, chave: string): Promise<CopiaGravador> {
    return safeInvoke<CopiaGravador>("video_dvr_registrar", { workspacePath, mediaId, chave });
  },

  /** P4.6b: esquece a cópia preparada cujo original não entrou no caso (o `.parcial` some). */
  videoDvrDescartar(workspacePath: string, chave: string): Promise<void> {
    return safeInvoke<void>("video_dvr_descartar", { workspacePath, chave });
  },

  /** P4.6b: cancela a cópia em curso. */
  videoDvrCancelar(): Promise<void> {
    return safeInvoke<void>("video_dvr_cancelar", {});
  },

  // --- Fase 2 (contratos-fase2.md): rastreio e conferência das ocultações (`edicao_rastreio_commands.rs`) ---
  /** Arquivo denso do rastreio (§6.1), SHA-256 conferido. */
  edicaoRastreioLer(workspacePath: string, projetoId: string, rastreioId: string, sha256: string): Promise<ArquivoDenso> {
    return safeInvoke<ArquivoDenso>("edicao_rastreio_ler", { workspacePath, projetoId, rastreioId, sha256 });
  },

  /** "Seguir" (§6.3): devolve o `tarefa_id`; andamento e fim pelo evento `edicao:rastreio`. Não grava no projeto. */
  edicaoRastreioSeguir(
    workspacePath: string,
    projeto: ProjetoEdicao,
    rastreioId: string,
    clipeId: string,
    ancora: Chave<Caixa>,
    sentido: SentidoPedido,
    ateS: number | null,
    motor: EscolhaMotor,
  ): Promise<string> {
    return safeInvoke<string>("edicao_rastreio_seguir", { workspacePath, projeto, rastreioId, clipeId, ancora, sentido, ateS, motor });
  },

  edicaoRastreioCancelar(tarefaId: string): Promise<void> {
    return safeInvoke<void>("edicao_rastreio_cancelar", { tarefaId });
  },

  /** "Apagar daqui em diante" e "Simplificar": o front aplica `Editado` por alterar(). */
  edicaoRastreioEditar(workspacePath: string, projeto: ProjetoEdicao, rastreioId: string, op: OpRastreio): Promise<Editado> {
    return safeInvoke<Editado>("edicao_rastreio_editar", { workspacePath, projeto, rastreioId, op });
  },

  /** "Da análise" (§6.4): a trilha da pessoa vira rastreio com denso copiado para o projeto. */
  edicaoRastreioDePessoas(workspacePath: string, projetoId: string, midiaId: string, mediaSha256: string, pessoaId: string): Promise<Rastreio> {
    return safeInvoke<Rastreio>("edicao_rastreio_de_pessoas", { workspacePath, projetoId, midiaId, mediaSha256, pessoaId });
  },

  /** "Conferir ocultações": intervalos ocultados no arquivo exportado, fracos primeiro. */
  edicaoConferenciaTrechos(workspacePath: string, saidaId: string): Promise<TrechoConferencia[]> {
    return safeInvoke<TrechoConferencia[]>("edicao_conferencia_trechos", { workspacePath, saidaId });
  },

  // --- Fase 4 (P4.5): ocultação assistida ---
  /** "Sugestões": devolve o `tarefa_id`; andamento e fim pelo evento `edicao:deteccao`. Não grava no projeto. */
  edicaoDetectar(workspacePath: string, projeto: ProjetoEdicao, pedido: PedidoDetectar): Promise<string> {
    return safeInvoke<string>("edicao_detectar", { workspacePath, projeto, pedido });
  },

  edicaoDetectarCancelar(tarefaId: string): Promise<void> {
    return safeInvoke<void>("edicao_detectar_cancelar", { tarefaId });
  },

  /** Folha de contato do denso: recortes do alvo em `n` instantes, os trechos fracos sempre. */
  edicaoRastreioTira(workspacePath: string, projetoId: string, midiaSha256: string, densoSha256: string, n: number): Promise<Tira> {
    return safeInvoke<Tira>("edicao_rastreio_tira", { workspacePath, projetoId, midiaSha256, densoSha256, n });
  },

  // --- Fase 4 (P4.3): tiras de miniaturas (`tiras.rs`) ---
  /** Tira de miniaturas; `tira` null = pedida à fila de fundo (pedir de novo quando `edicao:fundo` der `pronta`, ou
   *  `cancelada` se ainda for a última do canal, para `chave`). O pedido novo do mesmo `canal` cancela o anterior. Erro `tabela_pendente` (MPEG-PS,
   *  H.264 cru): pedir de novo quando `tabela:<sha256>` ficar pronta. */
  edicaoTira(workspacePath: string, pedido: PedidoTira): Promise<RespostaTira> {
    return safeInvoke<RespostaTira>("edicao_tira", { workspacePath, pedido });
  },
  // ===== fim da Edição (Fase 0) =====

  // ===== Reconstrução (F0): comandos reconstrucao_* (contrato-f0.md, (g)) =====
  reconstrucaoModelos(): Promise<DescricaoModelo[]> {
    return safeInvoke<DescricaoModelo[]>("reconstrucao_modelos", {});
  },

  reconstrucaoBiblioteca(): Promise<Biblioteca> {
    return safeInvoke<Biblioteca>("reconstrucao_biblioteca", {});
  },

  /** F1: o valor de cada entrada da biblioteca pronto para a lista de escolha. */
  reconstrucaoResumosBiblioteca(): Promise<ResumoBiblioteca[]> {
    return safeInvoke<ResumoBiblioteca[]>("reconstrucao_resumos_biblioteca", {});
  },

  reconstrucaoListar(workspacePath: string): Promise<ResumoCalculo[]> {
    return safeInvoke<ResumoCalculo[]>("reconstrucao_listar", { workspacePath });
  },

  reconstrucaoCriar(workspacePath: string, pedido: PedidoCriar): Promise<CalculoAberto> {
    return safeInvoke<CalculoAberto>("reconstrucao_criar", { workspacePath, pedido });
  },

  reconstrucaoAbrir(workspacePath: string, id: string): Promise<CalculoAberto> {
    return safeInvoke<CalculoAberto>("reconstrucao_abrir", { workspacePath, id });
  },

  /** Valida, recalcula se a conta mudou e grava; devolve o documento novo com o estado das origens. */
  reconstrucaoSalvar(workspacePath: string, pedido: PedidoSalvar): Promise<CalculoAberto> {
    return safeInvoke<CalculoAberto>("reconstrucao_salvar", { workspacePath, pedido });
  },

  reconstrucaoExcluir(workspacePath: string, id: string): Promise<void> {
    return safeInvoke<void>("reconstrucao_excluir", { workspacePath, id });
  },

  reconstrucaoDuplicar(workspacePath: string, id: string): Promise<CalculoAberto> {
    return safeInvoke<CalculoAberto>("reconstrucao_duplicar", { workspacePath, id });
  },

  /** Recalcula do zero e compara os números com os do resultado gravado. */
  reconstrucaoRefazer(workspacePath: string, id: string): Promise<Comparacao> {
    return safeInvoke<Comparacao>("reconstrucao_refazer", { workspacePath, id });
  },

  /** Medidas do caso oferecidas como entrada do cálculo `id` (vídeo e saídas de outros cálculos). */
  reconstrucaoMedidas(workspacePath: string, id: string): Promise<MedidasDisponiveis> {
    return safeInvoke<MedidasDisponiveis>("reconstrucao_medidas", { workspacePath, id });
  },

  reconstrucaoLerOrigem(workspacePath: string, pedido: PedidoLeitura): Promise<EntradaLida> {
    return safeInvoke<EntradaLida>("reconstrucao_ler_origem", { workspacePath, pedido });
  },

  /** Relatório de cálculo em PDF, gravado em `Exportações/Reconstrução/`. */
  reconstrucaoRelatorio(workspacePath: string, id: string): Promise<RelatorioGerado> {
    return safeInvoke<RelatorioGerado>("reconstrucao_relatorio", { workspacePath, id });
  },
  // ===== fim da Reconstrução =====
} as const;
