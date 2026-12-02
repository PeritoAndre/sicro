/// <reference types="vite/client" />

declare module "*.module.css" {
  const classes: Record<string, string>;
  export default classes;
}

declare module "*.css" {
  const content: string;
  export default content;
}

/** Versão do SICRO no bundle web do croqui (definida no vite.croqui-web.config.ts). */
declare const __SICRO_VERSAO__: string;
