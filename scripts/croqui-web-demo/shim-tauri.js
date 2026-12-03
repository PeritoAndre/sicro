// Tauri de mentira para abrir o build normal do SICRO (dist/) no navegador, com o caso 263 da demo.
// Só o que o caminho Início → caso → Croquis → editor pede; o resto rejeita. Serve à comparação de desempenho.
(() => {
  const WS = "/caso263";
  const P = "263";
  const agora = new Date().toISOString();
  let cidAtual = null;
  const callbacks = new Map();
  let seq = 1;
  const occ = {
    id: P, titulo: "Perícia 263", numero_bo: null, protocolo: null, requisicao: null, oficio: null, delegacia: null,
    tipo_pericia: null, natureza: null, municipio: null, bairro: null, logradouro: null, referencia: null,
    latitude: null, longitude: null, data_fato: null, data_acionamento: null, data_chegada: null, data_encerramento: null,
    peritos: [], status: "em_andamento", created_at: agora, updated_at: agora,
  };
  const KIND = { transito: "viario", planta: "planta", corporal: "corporal", odonto: "odonto", veterinaria: "veterinaria" };
  const linha = (c) => ({
    id: c.id, occurrence_id: P, title: c.nome, relative_path: "", status: "draft", schema_version: "",
    last_export_relative_path: null, kind: KIND[c.tipo], created_at: c.alterado_em, updated_at: c.alterado_em,
  });
  const lista = async () => (await (await fetch(`/api/laudo/${P}/croquis`)).json()).map(linha);
  const H = {
    list_recent_occurrences: async () => [{ workspace_id: P, workspace_path: WS, occurrence_label: "Perícia 263", tipo_pericia: null, municipio: null, status: "em_andamento", last_opened_at: agora }],
    open_occurrence: async () => ({ occurrence: occ, workspace_path: WS }),
    list_croquis: lista,
    read_croqui: async ({ croquiId }) => {
      cidAtual = croquiId;
      const doc = await (await fetch(`/api/laudo/${P}/croqui/${croquiId}`)).json();
      return { croqui: (await lista()).find((c) => c.id === croquiId), doc };
    },
    save_croqui: async ({ croquiId }) => (await lista()).find((c) => c.id === croquiId),
    get_case_index: async () => [],
    upsert_case_index: async () => null,
    get_occurrence_counts: async () => ({}),
    "plugin:event|listen": async () => seq++,
    "plugin:event|unlisten": async () => null,
  };
  window.__TAURI_INTERNALS__ = {
    metadata: { currentWindow: { label: "main" }, currentWebview: { windowLabel: "main", label: "main" } },
    invoke: (cmd, args) => (H[cmd] ? H[cmd](args ?? {}) : Promise.reject({ kind: "unknown", message: `sem Tauri: ${cmd}` })),
    transformCallback: (cb) => {
      const id = seq++;
      callbacks.set(id, cb);
      return id;
    },
    convertFileSrc: (p) => {
      const m = /\/arquivo\/([0-9a-f]{64})$/.exec(p);
      return m && cidAtual ? `/api/laudo/${P}/croqui/${cidAtual}/arquivo/${m[1]}` : p;
    },
  };
  window.__TAURI_EVENT_PLUGIN_INTERNALS__ = { unregisterListener: () => {} };
})();
