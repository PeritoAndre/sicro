/**
 * Editor do croqui viário: orquestra Toolbar + CanvasStage + InspectorPanel
 * + StatusBar. O `.sicrocroqui` é a fonte da verdade; o PNG é só exportação.
 */

import { useCallback, useEffect, useMemo, useRef, useState } from "react";
import { flushSync } from "react-dom";
import { useImmersive } from "@stores/immersiveStore";
import {
  selectActiveOccurrence,
  selectActiveWorkspacePath,
  useWorkspaceStore,
} from "@stores/workspaceStore";
import { toSicroError } from "@core/errors";
import { useCroquiStore } from "../store/croquiStore";
import {
  cloneObject,
  computePxPerMeter,
  distancePx,
  formatArea,
  formatMeasurement,
  fatorDaFolha,
  inferCategory,
  makeArea,
  nextAreaLabel,
  polygonAreaPx,
  polygonPerimeterPx,
  makeLine,
  makeMarker,
  makeMeasurement,
  makeText,
  makeTrace,
  acharReferencial,
  corDoReferencial,
  peDaPerpendicular,
  makeFixture,
  makePerson,
  PERSON_POSICOES,
  makeVehicle,
  makeImage,
  isTraceSubtype,
  isFixtureSubtype,
  TRACE_SPECS,
  FIXTURE_SPECS,
  type LineSubtype,
  type MarkerSubtype,
  type SicroCroquiBackgroundImage,
  type SicroCroquiDoc,
  type SicroObject,
  type SicroPoint,
  type VehicleBodyType,
} from "../engine";
import {
  makeParityRoad,
  makeParityRoundabout,
  type ParityMarcacao,
  type ParitySuperficie,
  type ParityEixo,
  type ParityStyle,
} from "../engine/road-parity";
import { useNavGuard } from "@app/navGuard";
import { useShortcuts } from "@core/useShortcuts";
import { Palette } from "./palette/Palette";
import { InspectorPanel } from "./InspectorPanel";
import { CROQUI_EXPORT_WIDTH_PX_DEFAULT, type SicroCroquiCanvas, type SicroCroquiExportSettings } from "../engine/schema";
import { getObjectBoundsStagePx } from "./bounds";
import {
  BACKGROUND_SELECTION_ID,
  CanvasStage,
  CROQUI_ZOOM_MAX,
  CROQUI_ZOOM_MIN,
  SHEET_SELECTION_ID,
  type CanvasStageHandle,
  type RetanguloMundo,
} from "./CanvasStage";
import { comUltimoEstilo, lembrarEstilo } from "./ultimoEstilo";
import { useSalvamentoAutomatico } from "./useSalvamentoAutomatico";
import { salvarMiniatura, THUMB_LARGURA } from "../thumb";
import { DEFAULT_VIEWPORT, useEditorState, type Tool } from "./useEditorState";
import { UnsavedChangesModal } from "./UnsavedChangesModal";
import { DroneImportModal } from "./DroneImportModal";
import { ligarAoObjeto, objetoSob, resolverCotasVivas } from "./cotasVivas";
import { OsmImportModal, type OsmImportResult } from "./OsmImportModal";
import styles from "./CroquiEditor.module.css";
import { askText } from "@components/Dialog/ask";
import { hospedeiro } from "../hospedeiro";
import { usePonteDoEditor } from "../ponte";

/** Área de transferência do croqui: dura a sessão, vale entre croquis e casos. */
let croquiClipboard: SicroObject[] = [];

export function CroquiEditor() {
  useImmersive();
  const workspacePath = useWorkspaceStore(selectActiveWorkspacePath);
  const occurrence = useWorkspaceStore(selectActiveOccurrence);
  const activeCroqui = useCroquiStore((s) => s.activeCroqui);
  const activeDoc = useCroquiStore((s) => s.activeDoc);
  const saveCurrent = useCroquiStore((s) => s.saveCurrent);
  const exportPng = useCroquiStore((s) => s.exportPng);
  const clearCurrent = useCroquiStore((s) => s.clearCurrent);
  const isExportStale = useCroquiStore((s) => s.isExportStale);
  const lastExportedAt = useCroquiStore((s) => s.lastExportedAt);

  const registerNavGuard = useNavGuard((s) => s.register);
  const unregisterNavGuard = useNavGuard((s) => s.unregister);

  const [doc, setDoc] = useState<SicroCroquiDoc | null>(activeDoc);
  const [saving, setSaving] = useState(false);
  const [exporting, setExporting] = useState(false);
  const [feedback, setFeedback] = useState<string | null>(null);
  const [showDroneImport, setShowDroneImport] = useState(false);
  // Corte em andamento: alvo (fundo = BACKGROUND_SELECTION_ID, ou id de imagem solta) e retângulo em px de mundo.
  const [corte, setCorte] = useState<{ alvo: string; rect: RetanguloMundo } | null>(null);
  const [aplicandoCorte, setAplicandoCorte] = useState(false);
  const [showOsmImport, setShowOsmImport] = useState(false);
  const editor = useEditorState();
  const canvasRef = useRef<HTMLDivElement | null>(null);
  const stageRef = useRef<CanvasStageHandle | null>(null);
  const [canvasSize, setCanvasSize] = useState({ width: 800, height: 600 });

  // Dirty = JSON do doc difere do snapshot salvo; evita instrumentar
  // cada caminho de mutação.
  const [lastSavedJson, setLastSavedJson] = useState<string | null>(null);
  // Fundo (drone, foto) sem escala: Escala em destaque até a primeira calibração.
  const [faixaEscalaFechada, setFaixaEscalaFechada] = useState(false);
  const cotasRef = useMemo(() => {
    const r1 = doc ? acharReferencial(doc.objects, "r1") : null;
    const r2 = doc ? acharReferencial(doc.objects, "r2") : null;
    return { r1: r1 ? corDoReferencial(r1) : null, r2: r2 ? corDoReferencial(r2) : null };
  }, [doc]);
  const escalaPendente = !!doc && !doc.scale && !!doc.background_image;
  const dirty = useMemo(() => {
    if (!doc || !lastSavedJson) return false;
    return JSON.stringify(doc) !== lastSavedJson;
  }, [doc, lastSavedJson]);

  // Navegação pendente enquanto o modal "salvar antes de sair?" está aberto.
  const [pendingNav, setPendingNav] = useState<null | {
    proceed: () => void;
    /** Destino, para o texto do modal. */
    label?: string;
    /** Presente quando veio do nav guard global (ActivityRail). */
    resolve?: (proceed: boolean) => void;
  }>(null);

  useEffect(() => {
    if (activeDoc) {
      setDoc(activeDoc);
      setLastSavedJson(JSON.stringify(activeDoc));
    }
  }, [activeDoc]);

  useEffect(() => {
    const el = canvasRef.current;
    if (!el) return;
    const ro = new ResizeObserver(() => {
      const rect = el.getBoundingClientRect();
      setCanvasSize({
        width: Math.max(200, rect.width),
        height: Math.max(200, rect.height),
      });
    });
    ro.observe(el);
    return () => ro.disconnect();
  }, []);

  // ----- Mutações (com undo/redo) -----

  const mutateObjects = useCallback(
    (mutator: (objs: SicroObject[]) => SicroObject[]) => {
      setDoc((prev) => {
        if (!prev) return prev;
        editor.pushHistory(prev);
        const ppm = prev.scale?.px_per_m && prev.scale.px_per_m > 0 ? prev.scale.px_per_m : 10;
        return { ...prev, objects: resolverCotasVivas(mutator(prev.objects), ppm) };
      });
    },
    [editor],
  );

  const addObject = (obj: SicroObject) => {
    mutateObjects((objs) => [...objs, obj]);
    editor.setSelectedId(obj.id);
  };

  /** Folha (tamanho, origem, grade) — `doc.canvas`. */
  const handleCanvasChange = (patch: Partial<SicroCroquiCanvas>) => {
    setDoc((prev) => {
      if (!prev) return prev;
      editor.pushHistory(prev);
      return { ...prev, canvas: { ...prev.canvas, ...patch } };
    });
  };

  const handleExportSettingsChange = (patch: Partial<SicroCroquiExportSettings>) => {
    setDoc((prev) =>
      prev
        ? {
            ...prev,
            export_settings: {
              with_stamp: true,
              with_background: true,
              with_legend: false,
              default_kind: "tecnico",
              ...(prev.export_settings ?? {}),
              ...patch,
            },
          }
        : prev,
    );
  };

  /** Passo da grade em px de mundo. */
  const sheetGridPx = (d: SicroCroquiDoc) =>
    d.canvas.grid?.size_m && d.scale
      ? d.canvas.grid.size_m * d.scale.px_per_m
      : (d.canvas.grid?.size_px ?? 50);

  /** Leva a folha (tamanho mantido) para o centro do que está na tela. */
  const handleCenterSheet = () => {
    if (!doc) return;
    const vp = editor.viewport;
    const cx = (canvasSize.width / 2 - vp.x) / vp.scale;
    const cy = (canvasSize.height / 2 - vp.y) / vp.scale;
    const grid = sheetGridPx(doc);
    handleCanvasChange({
      origin_x: Math.round((cx - doc.canvas.width_px / 2) / grid) * grid,
      origin_y: Math.round((cy - doc.canvas.height_px / 2) / grid) * grid,
    });
  };

  /** Folha em volta de tudo que há na cena, com folga e alinhada à grade. */
  const handleFitSheet = () => {
    if (!doc) return;
    const ppm = doc.scale?.px_per_m ?? 10;
    let minX = Infinity;
    let minY = Infinity;
    let maxX = -Infinity;
    let maxY = -Infinity;
    const take = (b: { x: number; y: number; width: number; height: number }) => {
      if (b.width <= 0 && b.height <= 0) return;
      minX = Math.min(minX, b.x);
      minY = Math.min(minY, b.y);
      maxX = Math.max(maxX, b.x + b.width);
      maxY = Math.max(maxY, b.y + b.height);
    };
    for (const o of doc.objects) take(getObjectBoundsStagePx(o, ppm));
    if (doc.background_image) {
      const bg = doc.background_image;
      take({ x: bg.x, y: bg.y, width: bg.width, height: bg.height });
    }
    if (!Number.isFinite(minX)) return;
    const grid = sheetGridPx(doc);
    const margin = Math.max(2 * ppm, 0.08 * Math.max(maxX - minX, maxY - minY));
    const snapDown = (v: number) => Math.floor(v / grid) * grid;
    const snapUp = (v: number) => Math.ceil(v / grid) * grid;
    const x0 = snapDown(minX - margin);
    const y0 = snapDown(minY - margin);
    handleCanvasChange({
      origin_x: x0,
      origin_y: y0,
      width_px: Math.max(grid, snapUp(maxX + margin) - x0),
      height_px: Math.max(grid, snapUp(maxY + margin) - y0),
    });
  };

  /** Estilo das vias do croqui (tema, cores, cadência); vira `doc.style`. */
  const handleStyleChange = (patch: Partial<ParityStyle>) => {
    setDoc((prev) => (prev ? { ...prev, style: { ...(prev.style ?? {}), ...patch } } : prev));
  };

  const handleObjectChange = (id: string, patch: Partial<SicroObject>) => {
    const alvo = doc?.objects.find((o) => o.id === id);
    if (alvo && doc) lembrarEstilo(alvo, patch, fatorDaFolha(doc.canvas));
    mutateObjects((objs) =>
      objs.map((o) => (o.id === id ? ({ ...o, ...patch } as SicroObject) : o)),
    );
  };

  /** Patch de objeto parity preservando o `kind` discriminante. */
  const handleParityObjectChange = useCallback(
    (
      id: string,
      patch: Partial<import("../engine/road-parity").SicroParityObject>,
    ) => {
      setDoc((prev) => {
        if (!prev) return prev;
        editor.pushHistory(prev);
        const next = prev.objects.map((o) => {
          if (o.id !== id) return o;
          if (o.kind === "road_parity") {
            return { ...o, ...patch, kind: "road_parity" as const };
          }
          if (o.kind === "roundabout_parity") {
            return { ...o, ...patch, kind: "roundabout_parity" as const };
          }
          return o;
        });
        return { ...prev, objects: next };
      });
    },
    [editor],
  );

  const handleDelete = useCallback(() => {
    const ids = editor.selectedIds.filter((id) => id !== SHEET_SELECTION_ID);
    if (ids.length === 0) return;
    // O sentinela do fundo nunca entra no marquee, então vem sempre sozinho.
    if (ids.length === 1 && ids[0] === BACKGROUND_SELECTION_ID) {
      setDoc((prev) => {
        if (!prev) return prev;
        editor.pushHistory(prev);
        return { ...prev, background_image: null };
      });
      editor.setSelectedId(null);
      return;
    }
    const idSet = new Set(ids);
    mutateObjects((objs) => objs.filter((o) => !idSet.has(o.id)));
    editor.setSelectedId(null);
  }, [editor, mutateObjects]);

  // Só para a prateleira reagir ao Copiar (a área de transferência vive fora do React).
  const [clipboardN, setClipboardN] = useState(croquiClipboard.length);
  const handleCopy = useCallback(() => {
    if (!doc || editor.selectedIds.length === 0) return;
    const sel = new Set(editor.selectedIds);
    croquiClipboard = doc.objects.filter((o) => sel.has(o.id)).map((o) => JSON.parse(JSON.stringify(o)) as SicroObject);
    setClipboardN(croquiClipboard.length);
  }, [doc, editor.selectedIds]);

  const handlePaste = useCallback(() => {
    if (!doc || croquiClipboard.length === 0) return;
    const pasted = croquiClipboard.map((o) => cloneObject(o));
    // Colar de novo desloca mais um passo.
    croquiClipboard = pasted;
    mutateObjects((cur) => [...cur, ...pasted]);
    editor.setSelectedIds(pasted.map((o) => o.id));
  }, [doc, editor, mutateObjects]);

  const handleDuplicate = useCallback(() => {
    const id = editor.selectedId;
    if (!id || !doc) return;
    const src = doc.objects.find((o) => o.id === id);
    if (!src) return;
    const dup = cloneObject(src);
    mutateObjects((cur) => [...cur, dup]);
    editor.setSelectedId(dup.id);
  }, [doc, editor, mutateObjects]);

  const handleUndo = useCallback(() => {
    const prev = editor.popHistory();
    setDoc((d) => {
      if (!d || !prev) return d;
      editor.pushRedo(d);
      return { ...d, ...prev };
    });
  }, [editor]);

  const handleRedo = useCallback(() => {
    const next = editor.popRedo();
    setDoc((d) => {
      if (!d || !next) return d;
      editor.pushHistory(d);
      return { ...d, ...next };
    });
  }, [editor]);

  const handleReorderObject = (id: string, toIndex: number) => {
    mutateObjects((objs) => {
      const idx = objs.findIndex((o) => o.id === id);
      if (idx < 0) return objs;
      const next = [...objs];
      const [obj] = next.splice(idx, 1);
      next.splice(Math.max(0, Math.min(next.length, toIndex)), 0, obj!);
      return next;
    });
  };

  const handleSelectTool = useCallback(
    (t: Tool) => {
      editor.setTool(t);
      editor.setPending(null);
      editor.setAreaDraft(null);
      if (t === "area") {
        setFeedback("Área: clique os vértices · feche no 1º ponto, Enter ou duplo clique · Backspace desfaz o último · Esc cancela.");
      }
    },
    [editor],
  );

  // ----- Zoom por teclado (o da roda fica no CanvasStage) -----
  // Ancorado no centro do canvas visível para o enquadramento não pular.

  const zoomAroundCenter = useCallback(
    (factor: number) => {
      editor.setViewport((vp) => {
        const cx = canvasSize.width / 2;
        const cy = canvasSize.height / 2;
        const newScale = Math.max(
          CROQUI_ZOOM_MIN,
          Math.min(CROQUI_ZOOM_MAX, vp.scale * factor),
        );
        const worldX = (cx - vp.x) / vp.scale;
        const worldY = (cy - vp.y) / vp.scale;
        return {
          scale: newScale,
          x: cx - worldX * newScale,
          y: cy - worldY * newScale,
        };
      });
    },
    [editor, canvasSize.width, canvasSize.height],
  );

  const handleZoomIn = useCallback(() => zoomAroundCenter(1.2), [zoomAroundCenter]);
  const handleZoomOut = useCallback(() => zoomAroundCenter(1 / 1.2), [zoomAroundCenter]);
  const handleZoomReset = useCallback(() => {
    editor.setViewport(DEFAULT_VIEWPORT);
  }, [editor]);

  /** Folha inteira centralizada com ~8 % de folga. */
  const fitViewportFor = useCallback(
    (c: SicroCroquiDoc["canvas"]): typeof DEFAULT_VIEWPORT => {
      const margin = 0.92;
      const sx = (canvasSize.width / c.width_px) * margin;
      const sy = (canvasSize.height / c.height_px) * margin;
      const scale = Math.max(CROQUI_ZOOM_MIN, Math.min(CROQUI_ZOOM_MAX, Math.min(sx, sy)));
      return {
        scale,
        x: (canvasSize.width - c.width_px * scale) / 2 - (c.origin_x ?? 0) * scale,
        y: (canvasSize.height - c.height_px * scale) / 2 - (c.origin_y ?? 0) * scale,
      };
    },
    [canvasSize.width, canvasSize.height],
  );
  const fitViewport = useCallback(
    (): typeof DEFAULT_VIEWPORT | null => (doc ? fitViewportFor(doc.canvas) : null),
    [doc, fitViewportFor],
  );

  const handleFitView = useCallback(() => {
    const vp = fitViewport();
    if (vp) editor.setViewport(vp);
  }, [fitViewport, editor]);

  // Ao abrir, a folha vem enquadrada; refaz enquanto o usuário não mexeu no zoom/pan
  // (a área do canvas só é medida depois do primeiro render).
  const autoFitRef = useRef<typeof DEFAULT_VIEWPORT | null>(null);
  useEffect(() => {
    if (!doc || canvasSize.width <= 0 || canvasSize.height <= 0) return;
    const vp = editor.viewport;
    if (vp !== DEFAULT_VIEWPORT && vp !== autoFitRef.current) return;
    const next = fitViewport();
    if (!next || (next.scale === vp.scale && next.x === vp.x && next.y === vp.y)) return;
    autoFitRef.current = next;
    editor.setViewport(next);
  }, [doc, editor, canvasSize.width, canvasSize.height, fitViewport]);

  const handleToggleGrid = useCallback(() => {
    setDoc((prev) => {
      if (!prev) return prev;
      const grid = prev.canvas.grid ?? { enabled: true, size_px: 50 };
      return {
        ...prev,
        canvas: { ...prev.canvas, grid: { ...grid, enabled: !grid.enabled } },
      };
    });
  }, []);

  // ----- Imagem de fundo -----

  /** Caminho relativo ao workspace, absoluto ou arquivo do servidor → URL (o hospedeiro resolve). */
  const resolveBackgroundUrl = useCallback(
    (sourcePath: string): string => hospedeiro().urlArquivo(workspacePath ?? "", sourcePath) ?? "",
    [workspacePath],
  );

  /**
   * Define o fundo em tamanho original (1 px da imagem = 1 px do croqui, senão as
   * medidas em px encolhem), centrado na folha; a folha cresce até cobrir a imagem.
   * `preMeasured` (drone) pula a medição.
   */
  const setBackgroundFromPath = useCallback(
    (
      sourcePath: string,
      extra?: {
        preMeasured?: { width: number; height: number };
        sidecar_path?: string;
        original_path?: string;
        opacity?: number;
      },
    ) => {
      if (!doc) return;
      const apply = (imgW: number, imgH: number) => {
        const c = doc.canvas;
        const ox = c.origin_x ?? 0;
        const oy = c.origin_y ?? 0;
        const x = ox + (c.width_px - imgW) / 2;
        const y = oy + (c.height_px - imgH) / 2;
        const grid = sheetGridPx(doc);
        const x0 = Math.min(ox, Math.floor(x / grid) * grid);
        const y0 = Math.min(oy, Math.floor(y / grid) * grid);
        const canvas = {
          ...c,
          origin_x: x0,
          origin_y: y0,
          width_px: Math.max(ox + c.width_px, Math.ceil((x + imgW) / grid) * grid) - x0,
          height_px: Math.max(oy + c.height_px, Math.ceil((y + imgH) / grid) * grid) - y0,
        };
        setDoc((prev) =>
          prev
            ? {
                ...prev,
                canvas: { ...prev.canvas, ...canvas },
                background_image: {
                  source_path: sourcePath,
                  x,
                  y,
                  width: imgW,
                  height: imgH,
                  opacity: extra?.opacity ?? 0.6,
                  locked: false,
                  rotation: 0,
                  ...(extra?.sidecar_path
                    ? { sidecar_path: extra.sidecar_path }
                    : {}),
                  ...(extra?.original_path
                    ? { original_path: extra.original_path }
                    : {}),
                },
              }
            : prev,
        );
        editor.setViewport(fitViewportFor(canvas));
        // Já seleciona para os handles do Transformer aparecerem.
        editor.setSelectedId(BACKGROUND_SELECTION_ID);
        setFeedback(
          `Fundo aplicado em tamanho original (${Math.round(imgW)}×${Math.round(imgH)} px).`,
        );
      };
      if (extra?.preMeasured) {
        apply(extra.preMeasured.width, extra.preMeasured.height);
        return;
      }
      const url = resolveBackgroundUrl(sourcePath);
      const probe = new window.Image();
      probe.crossOrigin = "anonymous";
      probe.src = url;
      probe.onload = () => {
        const w = probe.naturalWidth || doc.canvas.width_px;
        const h = probe.naturalHeight || doc.canvas.height_px;
        apply(w, h);
      };
      probe.onerror = () => {
        // Sem medida, insere no tamanho do canvas para o usuário reenquadrar.
        apply(doc.canvas.width_px, doc.canvas.height_px);
      };
    },
    [doc, resolveBackgroundUrl, fitViewportFor],
  );

  const handleBackgroundChange = useCallback(
    (patch: Partial<SicroCroquiBackgroundImage>) => {
      setDoc((prev) => {
        if (!prev || !prev.background_image) return prev;
        editor.pushHistory(prev);
        return { ...prev, background_image: { ...prev.background_image, ...patch } };
      });
    },
    [editor],
  );

  const handleCenterBackground = useCallback(() => {
    if (!doc?.background_image) return;
    const bg = doc.background_image;
    handleBackgroundChange({
      x: (doc.canvas.origin_x ?? 0) + (doc.canvas.width_px - bg.width) / 2,
      y: (doc.canvas.origin_y ?? 0) + (doc.canvas.height_px - bg.height) / 2,
    });
    setFeedback("Fundo centralizado.");
  }, [doc, handleBackgroundChange]);

  /** Volta o fundo ao tamanho original da imagem, mantendo o centro. */
  const handleFitBackground = useCallback(() => {
    const bg = doc?.background_image;
    if (!bg) return;
    const probe = new window.Image();
    probe.crossOrigin = "anonymous";
    probe.onload = () => {
      const w = probe.naturalWidth;
      const h = probe.naturalHeight;
      if (!w || !h) return;
      handleBackgroundChange({
        x: bg.x + (bg.width - w) / 2,
        y: bg.y + (bg.height - h) / 2,
        width: w,
        height: h,
      });
      setFeedback(`Fundo em tamanho original (${w}×${h} px).`);
    };
    probe.src = resolveBackgroundUrl(bg.source_path);
  }, [doc, handleBackgroundChange, resolveBackgroundUrl]);

  const handleResetBackgroundRotation = useCallback(() => {
    handleBackgroundChange({ rotation: 0 });
    setFeedback("Rotação do fundo reiniciada.");
  }, [handleBackgroundChange]);

  /** Import OSM confirmado: troca as vias OSM anteriores e registra a sessão. */
  const handleOsmImportConfirm = useCallback(
    (result: OsmImportResult) => {
      if (!doc) return;

      setDoc((prev) => {
        if (!prev) return prev;
        editor.pushHistory(prev);
        const nextImports = [
          ...(prev.osm_imports ?? []),
          result.session,
        ];
        // Só substitui parity vindo do OSM; o criado à mão fica.
        const isOsmParity = (o: SicroObject): boolean => {
          if (o.kind !== "road_parity" && o.kind !== "roundabout_parity") {
            return false;
          }
          if (!o.metadata_json) return false;
          try {
            const m = JSON.parse(o.metadata_json) as { source?: unknown };
            return m.source === "osm";
          } catch {
            return false;
          }
        };
        const keptObjects = prev.objects.filter((o) => !isOsmParity(o));
        // O adapter assume `pxPerM = suggested_px_per_m`; com outra escala
        // os objetos saem do canvas. Por isso o import sobrescreve a escala.
        const importedScale: SicroCroquiDoc["scale"] = result.session
          .suggested_px_per_m
          ? {
              px_per_m: Math.max(result.session.suggested_px_per_m, 1),
            }
          : { px_per_m: 10 };
        return {
          ...prev,
          objects: [
            ...keptObjects,
            ...result.parity_roads,
            ...result.parity_roundabouts,
          ],
          osm_imports: nextImports,
          scale: importedScale,
        };
      });

      const firstParitySelectable =
        result.parity_roads[0] ?? result.parity_roundabouts[0];
      if (firstParitySelectable)
        editor.setSelectedId(firstParitySelectable.id);
      setShowOsmImport(false);
      const parityScaleMsg = result.session.suggested_px_per_m
        ? ` Escala sugerida: ${result.session.suggested_px_per_m.toFixed(2)} px/m.`
        : "";
      const parityRbMsg =
        result.parity_roundabouts.length > 0
          ? ` · ${result.parity_roundabouts.length} rotatória(s)`
          : "";
      const parityWarnMsg =
        result.warnings.length > 0
          ? ` · ${result.warnings.length} aviso(s) — veja o console`
          : "";
      if (result.warnings.length > 0) {
        for (const w of result.warnings) console.warn("[OSM-parity]", w);
      }
      setFeedback(
        `Importadas ${result.parity_roads.length} via(s)${parityRbMsg} do OSM (centro ${result.session.center_lat.toFixed(5)}, ${result.session.center_lon.toFixed(5)} · raio ${result.session.radius_m} m). Vias OSM anteriores foram substituídas.${parityScaleMsg}${parityWarnMsg}`,
      );
    },
    [doc, editor],
  );

  const handleRemoveBackground = useCallback(() => {
    setDoc((prev) => {
      if (!prev) return prev;
      editor.pushHistory(prev);
      return { ...prev, background_image: null };
    });
    setFeedback("Fundo removido.");
  }, [editor]);

  /** Imagens soltas como objetos (várias por croqui). O fundo global é só drone/mapa. */
  const handleImportBackground = async () => {
    try {
      const lista = await hospedeiro().escolherArquivos({
        multiplo: true,
        titulo: "Imagens para o croqui",
        extensoes: ["png", "jpg", "jpeg", "webp"],
      });
      if (!doc || !workspacePath || lista.length === 0) return;
      const c = doc.canvas;
      const ox = c.origin_x ?? 0;
      const oy = c.origin_y ?? 0;
      let i = 0;
      for (const caminho of lista) {
        const dims = await new Promise<{ w: number; h: number }>((resolve, reject) => {
          const img = new Image();
          img.onload = () => resolve({ w: img.naturalWidth, h: img.naturalHeight });
          img.onerror = () => reject(new Error(`não foi possível ler ${caminho}`));
          img.src = hospedeiro().urlArquivo(workspacePath, caminho) ?? "";
        });
        const guardado = await hospedeiro().guardarImagem(workspacePath, caminho);
        // Cabe em 60% da folha, centrada; várias entram em cascata.
        const k = Math.min(1, (c.width_px * 0.6) / dims.w, (c.height_px * 0.6) / dims.h);
        const w = Math.round(dims.w * k);
        const h = Math.round(dims.h * k);
        addObject(makeImage(guardado, Math.round(ox + (c.width_px - w) / 2 + i * 24), Math.round(oy + (c.height_px - h) / 2 + i * 24), w, h));
        i++;
      }
      setFeedback(lista.length === 1 ? "Imagem inserida." : `${lista.length} imagens inseridas.`);
    } catch (e) {
      setFeedback(`Falha ao importar imagem: ${toSicroError(e).message}`);
    }
  };

  const iniciarCorte = useCallback(
    (alvo: string = BACKGROUND_SELECTION_ID) => {
      if (alvo === BACKGROUND_SELECTION_ID) {
        const bg = doc?.background_image;
        if (!bg) return;
        setCorte({ alvo, rect: { x: bg.x, y: bg.y, w: bg.width, h: bg.height } });
      } else {
        const o = doc?.objects.find((x) => x.id === alvo);
        if (!o || o.kind !== "image") return;
        setCorte({ alvo, rect: { x: o.x, y: o.y, w: o.width, h: o.height } });
      }
      editor.setSelectedId(alvo);
    },
    [doc, editor],
  );

  const cancelarCorte = useCallback(() => setCorte(null), []);

  /** Recorta o arquivo (Rust, mesma rotina do drone, lente a 0) e troca o fundo ou a imagem solta pelo derivado. */
  const aplicarCorte = useCallback(async () => {
    if (!doc || !corte || !activeCroqui || !workspacePath) return;
    const alvoImg = corte.alvo !== BACKGROUND_SELECTION_ID ? doc.objects.find((o) => o.id === corte.alvo) : null;
    const bg = corte.alvo === BACKGROUND_SELECTION_ID ? doc.background_image : alvoImg && alvoImg.kind === "image" ? alvoImg : null;
    if (!bg) return;
    const rc = corte.rect;
    setAplicandoCorte(true);
    try {
      const url = resolveBackgroundUrl(bg.source_path);
      const natural = await new Promise<{ w: number; h: number }>((resolve, reject) => {
        const img = new Image();
        img.onload = () => resolve({ w: img.naturalWidth, h: img.naturalHeight });
        img.onerror = () => reject(new Error("não foi possível ler a imagem do fundo"));
        img.src = url;
      });
      const kx = natural.w / bg.width;
      const ky = natural.h / bg.height;
      const x0 = Math.max(0, Math.round((rc.x - bg.x) * kx));
      const y0 = Math.max(0, Math.round((rc.y - bg.y) * ky));
      const x1 = Math.min(natural.w, Math.round((rc.x + rc.w - bg.x) * kx));
      const y1 = Math.min(natural.h, Math.round((rc.y + rc.h - bg.y) * ky));
      if (x1 - x0 < 16 || y1 - y0 < 16) throw new Error("o corte precisa ficar sobre a imagem");
      const r = await hospedeiro().importDroneImage(workspacePath, {
        source_absolute_path: bg.source_path,
        intensity: 0,
        crop: { x: x0, y: y0, width: x1 - x0, height: y1 - y0 },
        croqui_id: activeCroqui.id,
        occurrence_id: activeCroqui.occurrence_id,
      });
      // O derivado ocupa no mundo exatamente o que as alças mostravam.
      const geo = { x: bg.x + x0 / kx, y: bg.y + y0 / ky, width: (x1 - x0) / kx, height: (y1 - y0) / ky };
      if (corte.alvo === BACKGROUND_SELECTION_ID) {
        setDoc((prev) => {
          if (!prev || !prev.background_image) return prev;
          editor.pushHistory(prev);
          return {
            ...prev,
            background_image: {
              ...prev.background_image,
              source_path: r.output_relative_path,
              sidecar_path: r.sidecar_relative_path,
              original_path: prev.background_image.original_path ?? prev.background_image.source_path,
              ...geo,
            },
          };
        });
      } else {
        const id = corte.alvo;
        mutateObjects((objs) => objs.map((o) => (o.id === id && o.kind === "image" ? { ...o, source_path: r.output_relative_path, ...geo } : o)));
      }
      setCorte(null);
      setFeedback(`Fundo cortado: ${r.output_width}×${r.output_height} px.`);
    } catch (e) {
      setFeedback(`Falha ao cortar: ${(e as Error).message}`);
    } finally {
      setAplicandoCorte(false);
    }
  }, [doc, corte, activeCroqui, workspacePath, resolveBackgroundUrl, editor, mutateObjects]);

  // Alvo sumiu (fundo removido, imagem apagada): corte cancelado.
  useEffect(() => {
    if (!corte) return;
    const existe = corte.alvo === BACKGROUND_SELECTION_ID ? !!doc?.background_image : !!doc?.objects.some((o) => o.id === corte.alvo);
    if (!existe) setCorte(null);
  }, [corte, doc?.background_image, doc?.objects]);
  const handleChangeBackgroundOpacity = (v: number) => {
    setDoc((prev) =>
      prev && prev.background_image
        ? {
            ...prev,
            background_image: { ...prev.background_image, opacity: v },
          }
        : prev,
    );
  };

  // ----- Cliques no canvas -----

  /** Fecha o polígono em desenho; precisa de 3 vértices. */
  const finishArea = (points: SicroPoint[]) => {
    if (!doc) return;
    if (points.length < 3) {
      setFeedback("A área precisa de pelo menos 3 pontos.");
      return;
    }
    const obj = makeArea(points, nextAreaLabel(doc.objects));
    addObject(obj);
    editor.setAreaDraft(null);
    editor.setTool("select");
    const ppm = doc.scale?.px_per_m;
    const msg = `${obj.label}: ${formatArea(polygonAreaPx(points), ppm)} · perímetro ${formatMeasurement(polygonPerimeterPx(points), ppm)}`;
    setFeedback(doc.scale ? msg : `${msg} · aviso: escala ainda não foi definida.`);
  };

  const handleCanvasDblClick = () => {
    if (editor.tool === "area" && editor.areaDraft) finishArea(editor.areaDraft);
  };

  /** Insere com `tool` em `p`. `dropped` = veio da prateleira: dois pontos viram 10 m na horizontal. */
  const placeTool = (tool: Tool, p: SicroPoint, dropped = false) => {
    if (!doc) return;
    const twoPoints = (): [SicroPoint, SicroPoint] | null => {
      if (dropped) {
        const half = 5 * (doc.scale?.px_per_m ?? 10);
        return [{ x: p.x - half, y: p.y }, { x: p.x + half, y: p.y }];
      }
      if (!editor.pending) {
        editor.setPending({ tool, first: p });
        return null;
      }
      const first = editor.pending.first;
      editor.setPending(null);
      return [first, p];
    };

    // Parity guarda metros; o renderer multiplica por pxPerM.
    const pxToM = (pt: SicroPoint): SicroPoint => {
      const pxPerM = doc.scale?.px_per_m ?? 10;
      return { x: pt.x / pxPerM, y: pt.y / pxPerM };
    };

    if (tool === "area") {
      if (dropped) {
        handleSelectTool("area");
        return;
      }
      const draft = editor.areaDraft ?? [];
      const zoom = editor.viewport.scale;
      // Clique no 1º vértice fecha; o 2º clique do duplo clique cai no mesmo lugar e é ignorado.
      if (draft.length >= 3 && distancePx(p, draft[0]!) * zoom <= 8) {
        finishArea(draft);
        return;
      }
      const last = draft[draft.length - 1];
      if (last && distancePx(p, last) * zoom <= 4) return;
      editor.setAreaDraft([...draft, p]);
      return;
    }

    if (tool === "roundabout") {
      const pm = pxToM(p);
      const rb = makeParityRoundabout(pm.x, pm.y, 15, {
        largura_m: 7,
        label: nextRoundaboutLabel(doc.objects),
      });
      addObject(rb);
      editor.setTool("select");
      return;
    }

    // Via em dois cliques; o preset da ferramenta é ajustado depois no Inspector.
    const roadPreset = roadToolToParityPreset(tool);
    if (roadPreset) {
      const pts = twoPoints();
      if (!pts) return;
      const p1 = pxToM(pts[0]);
      const p2 = pxToM(pts[1]);
      const road = makeParityRoad(p1.x, p1.y, p2.x, p2.y, roadPreset);
      addObject(road);
      editor.setTool("select");
      return;
    }

    if (tool.startsWith("trace_")) {
      const sub = tool.slice("trace_".length);
      if (!isTraceSubtype(sub)) return;
      const ppm = doc.scale?.px_per_m && doc.scale.px_per_m > 0 ? doc.scale.px_per_m : 10;
      const lenPx = TRACE_SPECS[sub].len_m * ppm;
      let pts: [SicroPoint, SicroPoint] | null;
      if (sub === "colisao") pts = [p, p];
      else if (dropped || sub === "arma") pts = [{ x: p.x - lenPx / 2, y: p.y }, { x: p.x + lenPx / 2, y: p.y }];
      else pts = twoPoints();
      if (!pts) return;
      const [a, b0] = pts;
      // Dois cliques no mesmo lugar: comprimento padrão do tipo.
      const b = sub !== "colisao" && Math.hypot(b0.x - a.x, b0.y - a.y) < 0.3 * ppm ? { x: a.x + lenPx, y: a.y } : b0;
      addObject(makeTrace(sub, a, b, ppm));
      editor.setTool("select");
      return;
    }

    if (tool.startsWith("person_")) {
      const pos = PERSON_POSICOES.find(([k]) => `person_${k}` === tool)?.[0];
      if (!pos) return;
      addObject(makePerson(pos, p));
      editor.setTool("select");
      return;
    }

    if (tool.startsWith("fixture_")) {
      const sub = tool.slice("fixture_".length);
      if (!isFixtureSubtype(sub)) return;
      const ppm = doc.scale?.px_per_m && doc.scale.px_per_m > 0 ? doc.scale.px_per_m : 10;
      const spec = FIXTURE_SPECS[sub];
      if (spec.forma === "linha") {
        const lenPx = spec.len_m * ppm;
        const pts = dropped ? ([{ x: p.x - lenPx / 2, y: p.y }, { x: p.x + lenPx / 2, y: p.y }] as [SicroPoint, SicroPoint]) : twoPoints();
        if (!pts) return;
        addObject(makeFixture(sub, pts[0], pts[1], ppm));
      } else {
        addObject(makeFixture(sub, p, null, ppm));
      }
      editor.setTool("select");
      return;
    }

    const vehicleType = toolToVehicleBody(tool);
    if (vehicleType) {
      const nextLabel = nextVehicleLabel(doc.objects);
      // Com escala, o veículo entra em tamanho real (arte desenhada em
      // 1 mm = 1 m); sem escala, presets em px.
      addObject(
        makeVehicle(p, nextLabel, vehicleType, doc.scale?.px_per_m ?? null),
      );
      editor.setTool("select");
      return;
    }
    const markerSubtype = toolToMarkerSubtype(tool);
    if (markerSubtype) {
      // Pedestres com arte entram na altura humana real se houver escala.
      addObject(
        makeMarker(p, markerSubtype, undefined, doc.scale?.px_per_m ?? null),
      );
      editor.setTool("select");
      return;
    }
    if (tool === "text") {
      void askText({ title: "Texto", defaultValue: "Anotação", confirmLabel: "Inserir" }).then((text) => {
        if (text == null || text.trim() === "") return;
        const txt = makeText(p, text.trim());
        addObject({ ...txt, font_size: Math.round(txt.font_size * fatorDaFolha(doc.canvas)) });
        editor.setTool("select");
      });
      return;
    }
    const lineSubtype = toolToLineSubtype(tool);
    if (lineSubtype) {
      const pts = twoPoints();
      if (!pts) return;
      const [p1, p2] = pts;
      const ln = makeLine(p1, p2, lineSubtype);
      const fator = fatorDaFolha(doc.canvas);
      addObject(comUltimoEstilo({ ...ln, stroke_width: Math.round(ln.stroke_width * fator * 10) / 10 }, fator));
      editor.setTool("select");
      return;
    }
    if (tool === "measurement_r1" || tool === "measurement_r2") {
      const qual: "r1" | "r2" = tool === "measurement_r1" ? "r1" : "r2";
      const ref = acharReferencial(doc.objects, qual);
      if (!ref) {
        setFeedback(`O croqui não tem ${qual.toUpperCase()}.`);
        editor.setTool("select");
        return;
      }
      const pe = peDaPerpendicular(ref.points, p);
      // Viva: perpendicular ao referencial e, se clicou sobre um objeto, presa a ele.
      const ppmCota = doc.scale?.px_per_m && doc.scale.px_per_m > 0 ? doc.scale.px_per_m : 10;
      const alvo = objetoSob(doc.objects, p, ppmCota);
      const base = { ...comUltimoEstilo(makeMeasurement(pe, p), fatorDaFolha(doc.canvas)), color: corDoReferencial(ref), ref_linha: qual };
      const cota = alvo ? { ...base, ...ligarAoObjeto(base, alvo, ppmCota) } : base;
      addObject(cota);
      // Fica na ferramenta: um clique por ponto medido; Esc sai.
      setFeedback(`Cota ${qual.toUpperCase()}: ${formatMeasurement(distancePx(pe, p), doc.scale?.px_per_m)}`);
      return;
    }
    if (tool === "measurement") {
      const pts = twoPoints();
      if (!pts) return;
      const [p1, p2] = pts;
      addObject(comUltimoEstilo(makeMeasurement(p1, p2), fatorDaFolha(doc.canvas)));
      editor.setTool("select");
      const label = formatMeasurement(distancePx(p1, p2), doc.scale?.px_per_m);
      setFeedback(
        doc.scale
          ? `Medida: ${label}`
          : `Medida: ${label} · aviso: escala ainda não foi definida.`,
      );
      return;
    }
    if (tool === "set_scale") {
      const pts = twoPoints();
      if (!pts) return;
      const [p1, p2] = pts;
      const px = distancePx(p1, p2);
      void askText({
        title: "Definir escala",
        message: `Distância real entre os dois pontos, em metros.\nMedido na tela: ${px.toFixed(1)} px.`,
        defaultValue: "10",
        numeric: true,
        confirmLabel: "Definir",
      }).then((declared) => {
      if (!declared) return;
      const real = Number(declared.replace(",", "."));
      if (!Number.isFinite(real) || real <= 0) {
        setFeedback("Valor inválido — escala não atualizada.");
        return;
      }
      try {
        const pxPerM = computePxPerMeter(p1, p2, real);
        setDoc((prev) =>
          prev
            ? {
                ...prev,
                scale: {
                  px_per_m: pxPerM,
                  definition: { p1, p2, real_distance_m: real },
                },
              }
            : prev,
        );
        setFeedback(`Escala definida: ${pxPerM.toFixed(2)} px/m (1 m = ${(pxPerM).toFixed(2)} px).`);
        editor.setTool("select");
      } catch (e) {
        setFeedback(`Falha ao calibrar: ${(e as Error).message}`);
      }
      });
    }
  };

  const handleCanvasClick = (p: SicroPoint) => placeTool(editor.tool, p);

  /** Miniatura solta sobre a cena. */
  const handleDropTool = (tool: Tool, clientX: number, clientY: number) => {
    const p = stageRef.current?.clientToWorld(clientX, clientY);
    if (!p) {
      setFeedback("Solte sobre a cena para inserir.");
      return;
    }
    if (tool === "set_scale") {
      handleSelectTool(tool);
      return;
    }
    placeTool(tool, p, true);
  };

  // ----- Atalhos (escopo `croqui`) -----
  // handleSave/handleExportPng são declarados mais abaixo: só são lidos
  // quando a tecla dispara, nunca no render, então a ordem não importa.
  // Área em desenho: Enter fecha, Backspace desfaz o último vértice.
  const areaDraft = editor.areaDraft;
  useEffect(() => {
    if (!areaDraft) return;
    const onKey = (e: KeyboardEvent) => {
      const t = e.target as HTMLElement | null;
      if (t && (t.tagName === "INPUT" || t.tagName === "TEXTAREA" || t.isContentEditable)) return;
      if (e.key === "Enter") {
        e.preventDefault();
        finishArea(areaDraft);
      } else if (e.key === "Backspace") {
        e.preventDefault();
        editor.setAreaDraft(areaDraft.length > 1 ? areaDraft.slice(0, -1) : null);
      }
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  });

  useShortcuts({
    "croqui.cancel": () => {
      editor.setPending(null);
      editor.setRoadDraft(null);
      editor.setAreaDraft(null);
      editor.setSelectedId(null);
      editor.setTool("select");
    },
    // Ferramentas.
    "croqui.tool.select": () => handleSelectTool("select"),
    "croqui.tool.pan": () => handleSelectTool("pan"),
    "croqui.tool.measure": () => handleSelectTool("measurement"),
    "croqui.tool.area": () => handleSelectTool("area"),
    "croqui.tool.scale": () => handleSelectTool("set_scale"),
    "croqui.tool.text": () => handleSelectTool("text"),
    "croqui.tool.r1": () => handleSelectTool("line_r1"),
    "croqui.tool.r2": () => handleSelectTool("line_r2"),
    "croqui.tool.roadUrban": () => handleSelectTool("road_urban"),
    "croqui.tool.roadAvenue": () => handleSelectTool("road_avenue"),
    "croqui.tool.roadHighway": () => handleSelectTool("road_highway"),
    "croqui.tool.roadDirt": () => handleSelectTool("road_dirt"),
    "croqui.tool.roadParking": () => handleSelectTool("road_parking"),
    "croqui.tool.roundabout": () => handleSelectTool("roundabout"),
    "croqui.tool.vehicle": () => handleSelectTool("vehicle_sedan"),
    "croqui.tool.vestigio": () => handleSelectTool("trace_colisao"),
    "croqui.tool.mobiliario": () => handleSelectTool("fixture_placa"),
    "croqui.tool.pessoa": () => handleSelectTool("person_dorsal"),
    "croqui.tool.arrow": () => handleSelectTool("line_arrow"),
    "croqui.tool.callout": () => handleSelectTool("line_callout"),
    "croqui.tool.trajectory": () => handleSelectTool("line_trajetoria"),
    // Edição.
    "croqui.delete": () => {
      if (editor.selectedIds.length > 0) handleDelete();
    },
    "croqui.duplicate": handleDuplicate,
    "croqui.copy": handleCopy,
    "croqui.paste": handlePaste,
    "croqui.undo": handleUndo,
    "croqui.redo": handleRedo,
    "croqui.save": () => void handleSave(),
    // Vista.
    "croqui.zoomIn": handleZoomIn,
    "croqui.zoomOut": handleZoomOut,
    "croqui.zoomReset": handleZoomReset,
    "croqui.fit": handleFitView,
    "croqui.toggleGrid": handleToggleGrid,
    // Imagem de fundo.
    "croqui.bg.import": () => void handleImportBackground(),
    "croqui.bg.toggleLock": () => {
      if (doc?.background_image) handleBackgroundChange({ locked: !doc.background_image.locked });
    },
    "croqui.bg.fit": () => {
      if (doc?.background_image) handleFitBackground();
    },
    "croqui.importDrone": () => setShowDroneImport(true),
    "croqui.importOsm": () => setShowOsmImport(true),
    // Exportação.
    "croqui.exportPng": () => void handleExportPng("tecnico"),
    "croqui.exportPngClean": () => void handleExportPng("limpo"),
  });

  if (!workspacePath || !activeCroqui || !doc) {
    return <div className={styles.empty}>Sem croqui aberto.</div>;
  }

  const handleSave = async (opts?: { silencioso?: boolean }): Promise<boolean> => {
    if (!workspacePath || !doc) return false;
    setSaving(true);
    if (!opts?.silencioso) setFeedback(null);
    try {
      await saveCurrent(workspacePath, doc);
      // O store guarda o doc carimbado (updated_at novo) e o efeito do activeDoc o copia; o snapshot
      // tem de ser esse, senão, se o efeito rodar antes desta linha, o doc fica "sujo" e salva em laço.
      setLastSavedJson(JSON.stringify(useCroquiStore.getState().activeDoc ?? doc));
      const folha = {
        x: doc.canvas.origin_x ?? 0,
        y: doc.canvas.origin_y ?? 0,
        width: doc.canvas.width_px,
        height: doc.canvas.height_px,
      };
      salvarMiniatura(workspacePath, activeCroqui.id, () => stageRef.current?.toPng(folha, THUMB_LARGURA) ?? null);
      if (!opts?.silencioso) {
        setFeedback("Croqui salvo.");
        setTimeout(() => setFeedback(null), 2500);
      }
      return true;
    } catch (err) {
      setFeedback(`Falha ao salvar: ${toSicroError(err).message}`);
      return false;
    } finally {
      setSaving(false);
    }
  };

  // Salva sozinho 3 s depois da última mudança (sem o aviso "Croqui salvo.").
  useSalvamentoAutomatico(dirty, () => handleSave({ silencioso: true }), !saving && !pendingNav);

  // Único ponto de saída do editor: sem dirty executa direto, com dirty
  // guarda o destino e abre o modal.
  const tryNavigateAway = useCallback(
    (target: () => void, label?: string) => {
      if (!dirty) {
        target();
        return;
      }
      setPendingNav({ proceed: target, label });
    },
    [dirty],
  );

  // Guard global para o ActivityRail: a Promise resolve com a escolha do modal.
  useEffect(() => {
    if (!dirty) {
      unregisterNavGuard();
      return;
    }
    registerNavGuard(
      () =>
        new Promise<boolean>((resolve) => {
          setPendingNav({
            proceed: () => resolve(true),
            label: "outro módulo",
            resolve,
          });
        }),
    );
    return () => unregisterNavGuard();
  }, [dirty, registerNavGuard, unregisterNavGuard]);

  /** PNG final da folha (sem seleção nem gesto pendente); "limpo" sai sem carimbo. */
  const gerarPngFinal = async (variant: "tecnico" | "limpo"): Promise<string> => {
    if (!stageRef.current) throw new Error("folha indisponível");
    // O PNG é o produto final: sem seleção, alças, gesto pendente nem laço. flushSync aplica
    // tudo no Konva antes da captura; os dois frames são folga para a pintura.
    flushSync(() => {
      editor.setSelectedId(null);
      editor.setPending(null);
      editor.setRoadDraft(null);
      editor.setAreaDraft(null);
      editor.setMarquee(null);
    });
    await new Promise<void>((r) => requestAnimationFrame(() => requestAnimationFrame(() => r())));
    const targetWidth = doc.export_settings?.png_width_px ?? CROQUI_EXPORT_WIDTH_PX_DEFAULT;
    const sheet = {
      x: doc.canvas.origin_x ?? 0,
      y: doc.canvas.origin_y ?? 0,
      width: doc.canvas.width_px,
      height: doc.canvas.height_px,
    };
    const rawDataUrl = stageRef.current.toPng(sheet, targetWidth);
    if (!rawDataUrl) throw new Error("toDataURL retornou null");
    const ratio = Math.min(targetWidth, 8000) / sheet.width;
    const ppm = doc.scale?.px_per_m ?? null;
    const sheetLabel = ppm
      ? `Folha ${(sheet.width / ppm).toFixed(0)} × ${(sheet.height / ppm).toFixed(0)} m`
      : "Escala não definida";
    // "limpo" = sem carimbo, para o corpo do laudo onde o cabeçalho já existe.
    return variant === "limpo"
      ? rawDataUrl
      : stampPng(rawDataUrl, {
          occurrence,
          scaleLabel: sheetLabel,
          // 10 m em px do PNG, para a barra de escala gráfica.
          scaleBarPx: ppm ? 10 * ppm * ratio : null,
          timestamp: new Date(),
        });
  };

  const handleExportPng = async (variant: "tecnico" | "limpo" = "tecnico") => {
    if (!workspacePath || !doc || !stageRef.current) return;
    setExporting(true);
    setFeedback(null);
    try {
      await saveCurrent(workspacePath, doc);
      const final = await gerarPngFinal(variant);
      const path = await exportPng(workspacePath, final);
      hospedeiro().revelarExportado(workspacePath, path);
      setFeedback(
        variant === "limpo"
          ? `PNG limpo salvo em ${path}`
          : `PNG técnico salvo em ${path}`,
      );
    } catch (err) {
      setFeedback(`Falha ao exportar: ${toSicroError(err).message}`);
    } finally {
      setExporting(false);
    }
  };

  usePonteDoEditor({
    salvar: () => handleSave({ silencioso: true }),
    gerarPng: gerarPngFinal,
    desfazer: handleUndo,
    refazer: handleRedo,
    sujo: dirty,
    salvando: saving,
    podeDesfazer: editor.history.length > 0,
    podeRefazer: editor.redoStack.length > 0,
  });

  const handleToggleLayerVisibility = (layerId: string) => {
    setDoc((prev) =>
      prev
        ? {
            ...prev,
            layers: prev.layers.map((l) =>
              l.id === layerId ? { ...l, visible: !l.visible } : l,
            ),
          }
        : prev,
    );
  };

  const visibleObjects = useMemo(() => {
    const hiddenLayers = new Set(
      doc.layers.filter((l) => !l.visible).map((l) => l.id),
    );
    return doc.objects.filter(
      (o) => o.visible !== false && !hiddenLayers.has(o.layer_id),
    );
  }, [doc.layers, doc.objects]);

  // Olhinho da camada "Imagem de fundo" esconde o fundo só na tela.
  const fundoVisivel = doc.layers.find((l) => l.kind === "background")?.visible !== false;
  const docForStage: SicroCroquiDoc = useMemo(
    () => ({ ...doc, objects: visibleObjects, background_image: fundoVisivel ? doc.background_image : null }),
    [doc, visibleObjects, fundoVisivel],
  );

  const totalsByCategory = useMemo(() => {
    const counts: Record<string, number> = {};
    for (const o of doc.objects) {
      const cat = o.category ?? inferCategory(o);
      counts[cat] = (counts[cat] ?? 0) + 1;
    }
    return counts;
  }, [doc.objects]);

  const handleBackToList = () =>
    tryNavigateAway(() => clearCurrent(), "a lista de croquis");

  // ----- Modal de alterações não salvas -----
  const handleModalSaveAndLeave = async () => {
    if (!pendingNav) return;
    const ok = await handleSave();
    if (!ok) return; // fica no editor para tentar de novo
    const { proceed, resolve } = pendingNav;
    setPendingNav(null);
    proceed();
    resolve?.(true);
  };

  const handleModalDiscardAndLeave = () => {
    if (!pendingNav) return;
    const { proceed, resolve } = pendingNav;
    setPendingNav(null);
    proceed();
    resolve?.(true);
  };

  const handleModalCancel = () => {
    if (!pendingNav) return;
    const { resolve } = pendingNav;
    setPendingNav(null);
    resolve?.(false);
  };

  const temObjetoSelecionado = editor.selectedIds.some((id) => id !== SHEET_SELECTION_ID && id !== BACKGROUND_SELECTION_ID);

  return (
    <div className={styles.wrap}>
      <Palette
        activeTool={editor.tool}
        onSelectTool={handleSelectTool}
        onDropTool={handleDropTool}
        destacarEscala={escalaPendente}
        cotasRef={cotasRef}
        canDelete={editor.selectedIds.some((id) => id !== SHEET_SELECTION_ID)}
        onDelete={handleDelete}
        canUndo={editor.history.length > 0}
        onUndo={handleUndo}
        canRedo={editor.redoStack.length > 0}
        onRedo={handleRedo}
        canDuplicate={temObjetoSelecionado}
        onDuplicate={handleDuplicate}
        canCopy={temObjetoSelecionado}
        onCopy={handleCopy}
        canPaste={clipboardN > 0}
        onPaste={handlePaste}
        onImportBackground={() => void handleImportBackground()}
        onImportDrone={() => setShowDroneImport(true)}
        onImportOsm={() => setShowOsmImport(true)}
        onSave={() => void handleSave()}
        onExportPng={() => void handleExportPng("tecnico")}
        onExportPngClean={() => void handleExportPng("limpo")}
        onBackToList={handleBackToList}
        saving={saving}
        exporting={exporting}
      />
      <div className={styles.canvasArea} ref={canvasRef}>
        <CanvasStage
          ref={stageRef}
          doc={docForStage}
          editor={editor}
          containerWidth={canvasSize.width}
          containerHeight={canvasSize.height}
          onCanvasClick={handleCanvasClick}
          onCanvasDblClick={handleCanvasDblClick}
          onObjectChange={handleObjectChange}
          onParityObjectChange={handleParityObjectChange}
          onBackgroundChange={handleBackgroundChange}
          onCanvasChange={handleCanvasChange}
          corte={corte ? { rect: corte.rect, alvo: corte.alvo, onChange: (rect) => setCorte((c) => (c ? { ...c, rect } : c)) } : null}
          onSelect={(id) => {
            // Durante um corte a seleção fica presa no alvo, senão o painel de corte some.
            if (corte) return;
            editor.setSelectedId(id);
          }}
          workspacePath={workspacePath}
        />
        {escalaPendente && !faixaEscalaFechada && (
          <div className={styles.faixaEscala}>
            <button type="button" className={styles.faixaEscalaBtn} onClick={() => handleSelectTool("set_scale")}>
              Sem escala · clique em Escala e marque dois pontos de distância conhecida
            </button>
            <button type="button" className={styles.faixaEscalaFechar} aria-label="Fechar aviso" onClick={() => setFaixaEscalaFechada(true)}>
              ×
            </button>
          </div>
        )}
        <StatusBar
          tool={editor.tool}
          pointer={editor.pointerWorld}
          viewport={editor.viewport}
          scale={doc.scale}
          objectCount={doc.objects.length}
          totalsByCategory={totalsByCategory}
          saving={saving}
          exporting={exporting}
          dirty={dirty}
          exportStale={
            activeCroqui ? isExportStale(activeCroqui.id) : true
          }
          hasAnyExport={
            (activeCroqui?.last_export_relative_path != null) ||
            (activeCroqui ? Boolean(lastExportedAt[activeCroqui.id]) : false)
          }
          feedback={feedback}
          croquiTitle={activeCroqui.title}
        />
      </div>
      <InspectorPanel
        layers={doc.layers}
        objects={doc.objects}
        selectedId={editor.selectedId}
        scale={doc.scale}
        onSelectObject={(id) => {
          if (corte) return;
          editor.setSelectedId(id);
        }}
        onToggleLayerVisibility={handleToggleLayerVisibility}
        onUpdateObject={handleObjectChange}
        onDeleteObject={(id) => {
          editor.setSelectedId(id);
          handleDelete();
        }}
        onReorderObject={handleReorderObject}
        style={doc.style}
        onUpdateStyle={handleStyleChange}
        canvas={doc.canvas}
        exportSettings={doc.export_settings}
        onUpdateCanvas={handleCanvasChange}
        onUpdateExportSettings={handleExportSettingsChange}
        onFitSheet={handleFitSheet}
        onCenterSheet={handleCenterSheet}
        background={doc.background_image}
        onUpdateBackground={handleBackgroundChange}
        onChangeBackgroundOpacity={handleChangeBackgroundOpacity}
        onCenterBackground={handleCenterBackground}
        onFitBackground={handleFitBackground}
        onResetBackgroundRotation={handleResetBackgroundRotation}
        onRemoveBackground={handleRemoveBackground}
        corteAtivo={!!corte}
        corteAlvo={corte?.alvo ?? null}
        aplicandoCorte={aplicandoCorte}
        onIniciarCorte={iniciarCorte}
        onAplicarCorte={() => void aplicarCorte()}
        onCancelarCorte={cancelarCorte}
      />


      {showDroneImport && (
        <DroneImportModal
          workspacePath={workspacePath}
          croquiId={activeCroqui.id}
          occurrenceId={activeCroqui.occurrence_id}
          onConfirm={(result) => {
            // O sidecar (parâmetros de lente/crop) vai junto no doc para
            // manter a cadeia de custódia.
            setBackgroundFromPath(result.output_relative_path, {
              preMeasured: {
                width: result.output_width,
                height: result.output_height,
              },
              sidecar_path: result.sidecar_relative_path,
            });
            setShowDroneImport(false);
            setFeedback(
              `Drone: imagem corrigida (${result.output_width}×${result.output_height}px) ` +
                `centralizada e dimensionada para a área útil. Ajuste a posição/tamanho ` +
                `arrastando a imagem — depois bloqueie e defina a escala.`,
            );
          }}
          onCancel={() => setShowDroneImport(false)}
        />
      )}

      {showOsmImport && (
        <OsmImportModal
          canvasWidth={doc.canvas.width_px}
          canvasHeight={doc.canvas.height_px}
          ocorrenciaCoords={
            occurrence?.latitude != null && occurrence?.longitude != null
              ? { lat: occurrence.latitude, lon: occurrence.longitude }
              : null
          }
          onConfirm={handleOsmImportConfirm}
          onCancel={() => setShowOsmImport(false)}
        />
      )}

      {pendingNav && (
        <UnsavedChangesModal
          saving={saving}
          exporting={exporting}
          destinationLabel={pendingNav.label}
          onSaveAndLeave={() => void handleModalSaveAndLeave()}
          onDiscardAndLeave={handleModalDiscardAndLeave}
          onCancel={handleModalCancel}
        />
      )}
    </div>
  );
}

// ---------------------------------------------------------------------------
// Ferramenta → subtipo

function toolToVehicleBody(tool: Tool): VehicleBodyType | null {
  switch (tool) {
    case "vehicle":
    case "vehicle_car":
      return "car";
    case "vehicle_sedan":
      return "sedan";
    case "vehicle_suv":
      return "suv";
    case "vehicle_hatch":
      return "hatch";
    case "vehicle_truck":
      return "truck";
    case "vehicle_moto":
      return "moto";
    case "vehicle_bike":
      return "bike";
    case "vehicle_pickup":
      return "pickup";
    case "vehicle_van":
      return "van";
    case "vehicle_onibus":
      return "onibus";
    case "vehicle_moto_esportiva":
      return "moto_esportiva";
    case "vehicle_moto_carga":
      return "moto_carga";
    case "vehicle_caminhao_pesado":
      return "caminhao_pesado";
    case "vehicle_carreta":
      return "carreta";
    case "vehicle_van_furgao":
      return "van_furgao";
    case "vehicle_micro_onibus":
      return "micro_onibus";
    case "vehicle_onibus_leito":
      return "onibus_leito";
    case "vehicle_reboque_guincho":
      return "reboque_guincho";
    case "vehicle_trator":
      return "trator";
    case "vehicle_bike_estrada":
      return "bike_estrada";
    case "vehicle_bike_cargueira":
      return "bike_cargueira";
    // Viaturas/especiais
    case "vehicle_ambulancia":
      return "ambulancia";
    case "vehicle_taxi":
      return "taxi";
    case "vehicle_vtr_pm":
      return "vtr_pm";
    case "vehicle_vtr_pc":
      return "vtr_pc";
    case "vehicle_vtr_pci":
      return "vtr_pci";
    case "vehicle_vtr_bm":
      return "vtr_bm";
    case "vehicle_vtr_pp":
      return "vtr_pp";
    default:
      return null;
  }
}

function toolToMarkerSubtype(tool: Tool): MarkerSubtype | null {
  switch (tool) {
    case "marker_x":
      return "collision_x";
    case "marker_brake":
      return "brake_mark";
    case "marker_drag":
      return "drag_mark";
    case "marker_fluid":
      return "fluid";
    case "marker_blood":
      return "blood";
    case "marker_debris":
      return "debris";
    case "marker_pedestrian":
      return "pedestrian";
    case "marker_body":
      return "body";
    // Pedestres em decúbito
    case "marker_pedestre_m_dorsal":
      return "pedestre_m_dorsal";
    case "marker_pedestre_m_lateral":
      return "pedestre_m_lateral";
    case "marker_pedestre_m_ventral":
      return "pedestre_m_ventral";
    case "marker_pedestre_f_dorsal":
      return "pedestre_f_dorsal";
    case "marker_pedestre_f_lateral":
      return "pedestre_f_lateral";
    case "marker_pedestre_f_ventral":
      return "pedestre_f_ventral";
    // Vestígios
    case "marker_skid_curve":
      return "skid_curve";
    case "marker_sulcagem":
      return "sulcagem";
    case "marker_ranhura":
      return "ranhura";
    case "marker_impact_area":
      return "impact_area";
    case "marker_rest_position":
      return "rest_position";
    // Mobiliário urbano
    case "marker_semaforo":
      return "semaforo";
    case "marker_placa_pare":
      return "placa_pare";
    case "marker_placa_preferencia":
      return "placa_preferencia";
    case "marker_poste":
      return "poste";
    case "marker_arvore":
      return "arvore";
    case "marker_guia":
      return "guia";
    case "marker_faixa_pedestre":
      return "faixa_pedestre";
    default:
      return null;
  }
}

function toolToLineSubtype(tool: Tool): LineSubtype | null {
  switch (tool) {
    case "line_road":
      return "road";
    case "line_r1":
      return "r1";
    case "line_r2":
      return "r2";
    case "line_lane":
      return "lane";
    case "line_lane_separator":
      return "lane_separator";
    case "line_sidewalk":
      return "sidewalk";
    case "line_arrow":
      return "arrow";
    case "line_canteiro":
      return "canteiro";
    case "line_acostamento":
      return "acostamento";
    case "line_trajetoria":
      return "trajetoria";
    case "line_callout":
      return "callout";
    default:
      return null;
  }
}

/** Próximo rótulo "V1", "V2", … livre. */
function nextVehicleLabel(objs: SicroObject[]): string {
  const taken = new Set<number>();
  for (const o of objs) {
    if (o.kind !== "vehicle" || !o.label) continue;
    const m = /^V(\d+)$/.exec(o.label);
    if (m) taken.add(Number(m[1]));
  }
  for (let i = 1; i < 100; i++) {
    if (!taken.has(i)) return `V${i}`;
  }
  return "V";
}

function nextRoundaboutLabel(objs: SicroObject[]): string {
  const taken = new Set<number>();
  for (const o of objs) {
    if (o.kind !== "roundabout_parity" || !o.label) continue;
    const m = /^Rotatória (\d+)$/.exec(o.label);
    if (m) taken.add(Number(m[1]));
  }
  for (let i = 1; i < 100; i++) {
    if (!taken.has(i)) return `Rotatória ${i}`;
  }
  return "Rotatória";
}

/** Preset de via parity por ferramenta `road_*`; o perito refina no Inspector. */
function roadToolToParityPreset(
  tool: Tool,
):
  | {
      largura_m: number;
      superficie: ParitySuperficie;
      mao_dupla: boolean;
      marcacao: ParityMarcacao;
      eixo?: ParityEixo;
      faixas?: number | null;
      acostamento_m?: number;
    }
  | null {
  switch (tool) {
    case "road_urban":
      return {
        largura_m: 10,
        superficie: "asfalto",
        mao_dupla: true,
        marcacao: "amarela",
        eixo: "amarela_trac",
      };
    case "road_avenue":
      return {
        largura_m: 14,
        superficie: "asfalto",
        mao_dupla: true,
        marcacao: "amarela",
        eixo: "amarela_dupla",
        faixas: 2,
      };
    case "road_highway":
      return {
        largura_m: 7,
        superficie: "asfalto",
        mao_dupla: true,
        marcacao: "amarela",
        eixo: "amarela_dupla",
        acostamento_m: 2.5,
      };
    case "road_dirt":
      return {
        largura_m: 5,
        superficie: "terra",
        mao_dupla: false,
        marcacao: "nenhuma",
      };
    case "road_parking":
      return {
        largura_m: 6,
        superficie: "asfalto",
        mao_dupla: false,
        marcacao: "nenhuma",
      };
    default:
      return null;
  }
}

// ---------------------------------------------------------------------------
// Barra de status

function StatusBar({
  tool,
  pointer,
  viewport,
  scale,
  objectCount,
  totalsByCategory,
  saving,
  exporting,
  dirty,
  exportStale,
  hasAnyExport,
  feedback,
  croquiTitle,
}: {
  tool: Tool;
  pointer: SicroPoint;
  viewport: { scale: number; x: number; y: number };
  scale: SicroCroquiDoc["scale"];
  objectCount: number;
  totalsByCategory: Record<string, number>;
  saving: boolean;
  exporting: boolean;
  dirty: boolean;
  exportStale: boolean;
  hasAnyExport: boolean;
  feedback: string | null;
  croquiTitle: string;
}) {
  const saveLabel = saving
    ? "salvando…"
    : dirty
      ? "alterações não salvas"
      : "salvo";
  const saveColor = saving
    ? "#f59e0b"
    : dirty
      ? "#dc2626"
      : "#16a34a";

  const exportLabel = exporting
    ? "exportando…"
    : !hasAnyExport
      ? "sem exportação"
      : exportStale
        ? "exportação desatualizada"
        : "exportação atualizada";
  const exportColor = exporting
    ? "#f59e0b"
    : exportStale || !hasAnyExport
      ? "#dc2626"
      : "#16a34a";

  return (
    <div className={styles.statusBar} data-croqui-rodape>
      <span className={styles.statusTitle}>{croquiTitle}</span>
      <span>
        Ferramenta: <code>{tool}</code>
      </span>
      <span>
        x={pointer.x.toFixed(0)} · y={pointer.y.toFixed(0)}
      </span>
      <span>zoom {(viewport.scale * 100).toFixed(0)}%</span>
      <span>
        {scale ? `escala ${scale.px_per_m.toFixed(2)} px/m` : "escala indefinida"}
      </span>
      <span>
        {objectCount} obj
        {Object.entries(totalsByCategory).length > 0 && (
          <span className={styles.statusCounts}>
            {" "}
            ({Object.entries(totalsByCategory)
              .map(([cat, n]) => `${cat}:${n}`)
              .join(" · ")})
          </span>
        )}
      </span>
      <span style={{ color: saveColor, fontWeight: 600 }}>
        ● {saveLabel}
      </span>
      <span style={{ color: exportColor, fontWeight: 600 }}>
        ● {exportLabel}
      </span>
      {/* Indicador estático do motor de via; não é clicável. */}
      <span className={styles.statusFeedback}>{feedback}</span>
    </div>
  );
}

// ---------------------------------------------------------------------------
// Carimbo técnico do PNG

/** Cabeçalho (tipo · BO · escala · data, sem título do croqui) e rodapé em canvas 2D off-screen. */
async function stampPng(
  rawDataUrl: string,
  meta: {
    occurrence:
      | { numero_bo?: string | null; tipo_pericia?: string | null; municipio?: string | null }
      | null;
    scaleLabel: string;
    /** Comprimento de 10 m em px da imagem; null sem escala. */
    scaleBarPx?: number | null;
    timestamp: Date;
  },
): Promise<string> {
  const img = await loadImage(rawDataUrl);
  // Carimbo proporcional à largura (3508 px = A4 a 300 dpi ⇒ k ≈ 2,5).
  const k = Math.max(1, img.width / 1400);
  const headerH = Math.round(64 * k);
  const footerH = Math.round(28 * k);
  const pad = Math.round(18 * k);
  const canvas = document.createElement("canvas");
  canvas.width = img.width;
  canvas.height = img.height + headerH + footerH;
  const ctx = canvas.getContext("2d");
  if (!ctx) return rawDataUrl;

  ctx.fillStyle = "#ffffff";
  ctx.fillRect(0, 0, canvas.width, canvas.height);

  // Cabeçalho
  ctx.fillStyle = "#0f172a";
  ctx.fillRect(0, 0, canvas.width, headerH);
  ctx.fillStyle = "#f8fafc";
  ctx.textBaseline = "middle";
  const subtitleParts: string[] = [];
  const occ = meta.occurrence;
  if (occ?.numero_bo) subtitleParts.push(`BO ${occ.numero_bo}`);
  if (occ?.tipo_pericia) subtitleParts.push(occ.tipo_pericia);
  if (occ?.municipio) subtitleParts.push(occ.municipio);
  // Sem o título do croqui (o padrão leva um código aleatório): só o tipo do documento.
  ctx.font = `bold ${Math.round(18 * k)}px Inter, system-ui, sans-serif`;
  ctx.fillText("Croqui viário", pad, subtitleParts.length > 0 ? headerH / 2 - 8 * k : headerH / 2);
  ctx.font = `${Math.round(12 * k)}px Inter, system-ui, sans-serif`;
  if (subtitleParts.length > 0) {
    ctx.fillText(subtitleParts.join(" · "), pad, headerH / 2 + 12 * k);
  }
  ctx.textAlign = "right";
  ctx.fillText(meta.scaleLabel, canvas.width - pad, headerH / 2 - 8 * k);
  ctx.fillText(
    `Exportado em ${formatStampDate(meta.timestamp)}`,
    canvas.width - pad,
    headerH / 2 + 12 * k,
  );
  ctx.textAlign = "left";

  ctx.drawImage(img, 0, headerH);

  // Barra de escala gráfica (10 m) no canto inferior direito do desenho.
  if (meta.scaleBarPx && meta.scaleBarPx > 8) {
    const bar = meta.scaleBarPx;
    const h = Math.max(6, Math.round(img.width / 400));
    const pad = Math.round(h * 1.5);
    const font = Math.max(11, Math.round(img.width / 110));
    const x1 = img.width - bar - pad * 3;
    const y1 = headerH + img.height - pad * 3 - h;
    ctx.fillStyle = "rgba(255,255,255,0.92)";
    ctx.fillRect(x1 - pad, y1 - font - pad, bar + pad * 2, h + font + pad * 2);
    ctx.fillStyle = "#111111";
    ctx.strokeStyle = "#111111";
    ctx.lineWidth = Math.max(1, h / 6);
    ctx.fillRect(x1, y1, bar / 2, h);
    ctx.strokeRect(x1, y1, bar, h);
    ctx.font = `${font}px Inter, system-ui, sans-serif`;
    ctx.textAlign = "center";
    ctx.textBaseline = "alphabetic";
    ctx.fillText("10 m", x1 + bar / 2, y1 - Math.round(font * 0.35));
    ctx.textAlign = "left";
    ctx.textBaseline = "middle";
  }

  // Rodapé
  ctx.fillStyle = "#1f2937";
  ctx.fillRect(0, headerH + img.height, canvas.width, footerH);
  ctx.fillStyle = "#94a3b8";
  ctx.font = `${Math.round(11 * k)}px Inter, system-ui, sans-serif`;
  ctx.textBaseline = "middle";
  ctx.fillText(
    "SICRO — croqui pericial · documento técnico, sujeito a revisão pelo perito.",
    pad,
    headerH + img.height + footerH / 2,
  );

  return canvas.toDataURL("image/png");
}

function loadImage(src: string): Promise<HTMLImageElement> {
  return new Promise((resolve, reject) => {
    const img = new Image();
    img.onload = () => resolve(img);
    img.onerror = (e) => reject(e);
    img.src = src;
  });
}

function formatStampDate(d: Date): string {
  const pad = (n: number) => String(n).padStart(2, "0");
  return `${pad(d.getDate())}/${pad(d.getMonth() + 1)}/${d.getFullYear()} ${pad(
    d.getHours(),
  )}:${pad(d.getMinutes())}`;
}
