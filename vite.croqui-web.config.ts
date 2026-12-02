/**
 * Bundle web do croqui para o LUPA: `pnpm build:croqui-web` → dist-croqui-web/croqui.js + croqui.css (+ chunks e assets).
 * Tudo relativo ao script (base "./"); React, Konva e Leaflet vão dentro.
 */

import { defineConfig } from "vite";
import react from "@vitejs/plugin-react";
import path from "node:path";
import { readFileSync } from "node:fs";

/** O pedaço do PostCSS que o plugin usa (o pacote não é dependência direta). */
interface Regra {
  selectors: string[];
  parent?: { type: string; name?: string };
  __escopo?: boolean;
}

const ESCOPO = "[data-sicro-croqui]";

/** Prefixa todo seletor com o elemento montado; `:root`, `html`, `body` e `#root` viram ele. O CSS não vaza para a página. */
function escopoDoCroqui() {
  const raiz = /^(:root|html|body|#root)(?![\w-])/;
  return {
    postcssPlugin: "escopo-do-croqui",
    Rule(rule: Regra) {
      if (rule.__escopo) return;
      const pai = rule.parent;
      if (pai?.type === "atrule" && /keyframes$/i.test(pai.name ?? "")) return;
      const seletores = rule.selectors.map((s) => {
        const t = s.trim();
        if (t.startsWith(ESCOPO)) return t;
        if (raiz.test(t)) return t.replace(raiz, ESCOPO);
        return `${ESCOPO} ${t}`;
      });
      rule.selectors = [...new Set(seletores)];
      rule.__escopo = true;
    },
  };
}
escopoDoCroqui.postcss = true;

const versao = (JSON.parse(readFileSync(path.resolve(__dirname, "package.json"), "utf8")) as { version: string }).version;

export default defineConfig({
  plugins: [react()],
  base: "./",
  publicDir: false,
  define: {
    __SICRO_VERSAO__: JSON.stringify(versao),
  },
  resolve: {
    alias: {
      "@tauri-apps/api/core": path.resolve(__dirname, "src/modules/croqui/web/semTauri.ts"),
      "@tauri-apps/api/webview": path.resolve(__dirname, "src/modules/croqui/web/semTauri.ts"),
      "@tauri-apps/plugin-dialog": path.resolve(__dirname, "src/modules/croqui/web/semTauri.ts"),
      "@": path.resolve(__dirname, "src"),
      "@app": path.resolve(__dirname, "src/app"),
      "@core": path.resolve(__dirname, "src/core"),
      "@ds": path.resolve(__dirname, "src/design-system"),
      "@components": path.resolve(__dirname, "src/components"),
      "@modules": path.resolve(__dirname, "src/modules"),
      "@stores": path.resolve(__dirname, "src/stores"),
      "@domain": path.resolve(__dirname, "src/types"),
    },
  },
  css: {
    postcss: { plugins: [escopoDoCroqui()] },
  },
  build: {
    outDir: "dist-croqui-web",
    emptyOutDir: true,
    target: ["es2022", "chrome105", "safari15"],
    cssCodeSplit: false,
    // Mesma origem que o LUPA: sem o problema de canvas contaminado do WebKit do desktop.
    assetsInlineLimit: 4096,
    modulePreload: false,
    rollupOptions: {
      input: path.resolve(__dirname, "src/modules/croqui/web/entrada.tsx"),
      // Sem fachada: o croqui.js é o próprio módulo (o import.meta.url dele acha o croqui.css).
      preserveEntrySignatures: false,
      output: {
        format: "es",
        entryFileNames: "croqui.js",
        chunkFileNames: "chunks/[name]-[hash].js",
        assetFileNames: (a) => (a.name?.endsWith(".css") ? "croqui.css" : "assets/[name]-[hash][extname]"),
      },
    },
    chunkSizeWarningLimit: 1500,
  },
});
