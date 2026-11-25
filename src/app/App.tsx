import { lazy, Suspense, useEffect } from "react";
import { HashRouter, Navigate, Route, Routes } from "react-router-dom";
import { AppShell } from "./AppShell";
import { WorkspaceProvider } from "./WorkspaceProvider";
import { HomeView } from "@modules/home/HomeView";
import { IntegridadeModule } from "@modules/integridade/IntegridadeModule";
import { lastMidiaAba } from "@modules/midia/midiaNav";
import { ConfiguracoesModule } from "@modules/configuracoes/ConfiguracoesModule";
import { useSettingsStore } from "@stores/settingsStore";
import { Toaster } from "@/components/toast/Toaster";
import { UpdateDialog } from "@/core/updater/UpdateDialog";
import { verificarAtualizacao } from "@/core/updater/updaterStore";
import { installAutoBackupWatcher } from "@core/autoBackup";
import { installContextMenuGuard } from "@components/ContextMenu/ContextMenu";

// Módulos pesados (Konva, Leaflet, marked) ficam fora do bundle principal.
const CroquiModule = lazy(() =>
  import("@modules/croqui/CroquiModule").then((m) => ({
    default: m.CroquiModule,
  })),
);
const VideoModule = lazy(() =>
  import("@modules/video/VideoModule").then((m) => ({
    default: m.VideoModule,
  })),
);
const ImagemModule = lazy(() =>
  import("@modules/imagem/ImagemModule").then((m) => ({
    default: m.ImagemModule,
  })),
);
const AudioModule = lazy(() =>
  import("@modules/audio/AudioModule").then((m) => ({
    default: m.AudioModule,
  })),
);
const DegravacaoView = lazy(() =>
  import("@modules/audio/DegravacaoView").then((m) => ({
    default: m.DegravacaoView,
  })),
);
const AjudaModule = lazy(() =>
  import("@modules/ajuda/AjudaModule").then((m) => ({
    default: m.AjudaModule,
  })),
);
const ReconstrucaoModule = lazy(() =>
  import("@modules/reconstrucao/ReconstrucaoModule").then((m) => ({
    default: m.ReconstrucaoModule,
  })),
);
function ModuleLoading() {
  return (
    <div
      style={{
        display: "flex",
        alignItems: "center",
        justifyContent: "center",
        height: "100%",
        color: "var(--sicro-fg-dim, #94a3b8)",
        fontSize: 13,
      }}
    >
      Carregando módulo…
    </div>
  );
}

function MidiaRedirect() {
  return <Navigate to={lastMidiaAba()} replace />;
}

export function App() {
  useEffect(() => {
    void useSettingsStore.getState().load();
  }, []);

  useEffect(() => installAutoBackupWatcher(), []);

  // Bloqueia o menu de navegador do WebKit no botão direito; os menus do SICRO continuam.
  useEffect(() => installContextMenuGuard(), []);

  // Versão nova? Pergunta em silêncio alguns segundos depois de abrir (não no dev server).
  useEffect(() => {
    if (import.meta.env.DEV) return;
    const t = setTimeout(() => void verificarAtualizacao(true), 4000);
    return () => clearTimeout(t);
  }, []);

  return (
    <WorkspaceProvider>
      <Toaster />
      <UpdateDialog />
      <HashRouter>
        <AppShell>
          <Suspense fallback={<ModuleLoading />}>
            <Routes>
              <Route path="/" element={<HomeView />} />
              <Route path="/integridade" element={<IntegridadeModule />} />
              <Route path="/croqui" element={<CroquiModule />} />
              {/* /midia volta à aba (Vídeos/Áudios) usada por último. */}
              <Route path="/midia" element={<MidiaRedirect />} />
              <Route path="/video" element={<VideoModule />} />
              <Route path="/audio" element={<AudioModule />} />
              <Route
                path="/audio/degravacao/:audioId"
                element={<DegravacaoView />}
              />
              <Route path="/imagem" element={<ImagemModule />} />
              <Route path="/reconstrucao" element={<ReconstrucaoModule />} />
              {/* Endereços antigos de módulos renomeados/removidos. */}
              <Route path="/imagens" element={<Navigate to="/imagem" replace />} />
              <Route path="/evidencias" element={<Navigate to="/integridade" replace />} />
              <Route path="/midias" element={<Navigate to="/integridade" replace />} />
              <Route path="/configuracoes" element={<ConfiguracoesModule />} />
              <Route path="/ajuda" element={<AjudaModule />} />
              <Route path="*" element={<Navigate to="/" replace />} />
            </Routes>
          </Suspense>
        </AppShell>
      </HashRouter>
    </WorkspaceProvider>
  );
}
