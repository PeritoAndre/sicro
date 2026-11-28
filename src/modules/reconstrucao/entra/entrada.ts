/**
 * Regras puras de "O que entra": que origens o editor oferece, a forma da incerteza, o "Ler de novo" e o código
 * do erro de uma ação. Só monta e copia números: nenhuma conta (o valor lido vem do Rust). Dono: T2.
 */

import type { SicroError } from "@core/errors";
import type {
  Biblioteca,
  CalculoDoc,
  DescricaoEntrada,
  DescricaoModelo,
  Distribuicao,
  EntradaBiblioteca,
  EntradaLida,
  EntradaVinculada,
  MedidasDisponiveis,
  MedidaVideo,
  PedidoLeitura,
  ProcVideo,
  SaidaDeCalculo,
  TipoProcedencia,
  Unidade,
} from "@domain/reconstrucao";
import { codigoDoErro, entradaDe, grupoDe, MODELO_ENERGIA, MODELO_ENERGIA_ENSAIO, modeloDe, rotuloDaSaida } from "../documento";
import type { CroquiLido } from "./leitorCroqui";

/** Forma da incerteza no editor (as abas "Fixo", "Faixa", "±", "Mais provável"). */
export type FormaIncerteza = "fixo" | "uniforme" | "normal" | "triangular";
export const FORMAS: readonly FormaIncerteza[] = ["fixo", "uniforme", "normal", "triangular"];

/** O que o caso tem para oferecer a uma entrada. `croquis` nulo = ainda lendo. */
export interface OfertaDoCaso {
  croquis: readonly CroquiLido[] | null;
  medidas: MedidasDisponiveis | null;
  biblioteca: Biblioteca | null;
}

export function videosPara(medidas: MedidasDisponiveis | null, grandeza: DescricaoEntrada["grandeza"]): MedidaVideo[] {
  const tipo = grandeza === "velocidade" ? "velocidade" : grandeza === "comprimento" ? "distancia" : null;
  return tipo ? (medidas?.video ?? []).filter((v) => v.medida === tipo) : [];
}

/** Saída de grupo do cálculo de origem: o rótulo dela com o item ("Velocidade no impacto · Veículo 2") e o item
 * sozinho ("Veículo 2"); fora de grupo ou sem a descrição do modelo, vazios. */
export function saidaDaOrigem(modelos: readonly DescricaoModelo[], e: EntradaVinculada | null): { rotulo: string; item: string } {
  const p = e?.procedencia;
  const vazio = { rotulo: "", item: "" };
  if (p?.tipo !== "calculo") return vazio;
  const m = modeloDe(modelos, p);
  const s = m?.saidas.find((x) => x.chave === p.saida);
  const g = m && s?.grupo ? grupoDe(m, s.grupo) : null;
  if (!m || !g) return vazio;
  return { rotulo: rotuloDaSaida(m, p.saida, p.item ?? 0), item: `${g.rotulo} ${(p.item ?? 0) + 1}` };
}

export function calculosPara(medidas: MedidasDisponiveis | null, grandeza: DescricaoEntrada["grandeza"]): SaidaDeCalculo[] {
  return (medidas?.calculos ?? []).filter((c) => c.grandeza === grandeza);
}

/** Entradas conferidas da biblioteca que abastecem a entrada (a `nao_conferida` não se oferece). */
export function bibliotecaPara(biblioteca: Biblioteca | null, grandezas: readonly string[]): EntradaBiblioteca[] {
  return (biblioteca?.entradas ?? []).filter((e) => grandezas.includes(e.grandeza) && e.conferencia !== "nao_conferida");
}

/** Origens do modelo que têm o que escolher no caso, na ordem da descrição. A de `atual` fica sempre. */
export function origensDisponiveis(d: DescricaoEntrada, oferta: OfertaDoCaso, atual: TipoProcedencia | null = null): TipoProcedencia[] {
  const tem: Record<TipoProcedencia, boolean> = {
    croqui: (oferta.croquis ?? []).some((c) => c.medidas.length > 0),
    video: videosPara(oferta.medidas, d.grandeza).length > 0,
    biblioteca: bibliotecaPara(oferta.biblioteca, d.biblioteca).length > 0,
    calculo: calculosPara(oferta.medidas, d.grandeza).length > 0,
    informado: true,
    padrao: d.padrao != null,
  };
  return d.procedencias.filter((p) => tem[p] || p === atual);
}

/** Valor que a origem leu (o centro travado no editor): só quando a leitura é um valor fixo. */
export function centroLido(lida: EntradaLida | null): number | null {
  return lida?.distribuicao.tipo === "fixo" ? lida.distribuicao.valor : null;
}

/** O intervalo gravado com a medida do vídeo serve (a mesma regra de `medida::intervalo_util`; só comparações). */
export function intervaloUtil(p: ProcVideo): boolean {
  const i = p.intervalo;
  return i != null && Number.isFinite(i.min) && Number.isFinite(i.max) && i.min < i.max && i.min <= p.valor && p.valor <= i.max;
}

/**
 * A leitura de uma entrada já gravada, para o editor reabrir com ela, sem conta: a cópia guarda o valor lido no
 * vídeo e a entrada da biblioteca; no croqui, o valor sai do fixo, da média da normal ou do traçado sem desconto.
 * Faixa ou "mais provável" sobre um traçado descontado não guarda o valor: `null` (o perito escolhe de novo).
 */
export function leituraGravada(e: EntradaVinculada): EntradaLida | null {
  const p = e.procedencia;
  const fixo = (valor: number): EntradaLida => ({ unidade: e.unidade, distribuicao: { tipo: "fixo", valor }, procedencia: p });
  switch (p.tipo) {
    case "video":
      return intervaloUtil(p) ? { unidade: e.unidade, distribuicao: e.distribuicao, procedencia: p } : fixo(p.valor);
    case "biblioteca":
      return { unidade: e.unidade, distribuicao: p.entrada.distribuicao, procedencia: p };
    case "calculo":
      return { unidade: e.unidade, distribuicao: e.distribuicao, procedencia: p };
    case "croqui": {
      const d = e.distribuicao;
      if (d.tipo === "fixo") return fixo(d.valor);
      if (d.tipo === "normal") return fixo(d.media);
      return p.medida.tipo === "tracado" ? fixo(p.tracado_m) : null;
    }
    default:
      return null;
  }
}

/** O centro digitado de uma distribuição (sem conta): o valor, a média ou o mais provável. */
function centroDigitado(d: Distribuicao): number {
  return d.tipo === "fixo" ? d.valor : d.tipo === "normal" ? d.media : d.tipo === "triangular" ? d.moda : Number.NaN;
}

/**
 * Troca a forma da incerteza aproveitando o que já foi digitado. `travado` = valor lido da evidência, que vira o
 * valor, a média ou o mais provável e não se edita. Campo que falta fica `NaN` (o editor não aplica).
 */
export function trocarForma(d: Distribuicao, forma: FormaIncerteza, travado: number | null): Distribuicao {
  const centro = travado ?? centroDigitado(d);
  const lim = d.tipo === "uniforme" || d.tipo === "triangular" ? { min: d.min, max: d.max } : { min: Number.NaN, max: Number.NaN };
  switch (forma) {
    case "fixo":
      return { tipo: "fixo", valor: centro };
    case "uniforme":
      return { tipo: "uniforme", ...lim };
    case "normal":
      return d.tipo === "normal"
        ? { ...d, media: centro }
        : { tipo: "normal", media: centro, desvio: Number.NaN, min: null, max: null };
    case "triangular":
      return { tipo: "triangular", min: lim.min, moda: centro, max: lim.max };
  }
}

/** Todo número que a forma pede está preenchido (o limite da normal é opcional). A ordem quem confere é o Rust. */
export function distribuicaoCompleta(d: Distribuicao): boolean {
  const f = Number.isFinite;
  switch (d.tipo) {
    case "fixo":
      return f(d.valor);
    case "uniforme":
      return f(d.min) && f(d.max);
    case "normal":
      return f(d.media) && f(d.desvio) && (d.min == null || f(d.min)) && (d.max == null || f(d.max));
    case "triangular":
      return f(d.min) && f(d.moda) && f(d.max);
    case "encadeada":
      return true;
  }
}

/** A entrada no padrão do modelo ("Voltar ao padrão"). */
export function entradaPadrao(d: DescricaoEntrada, item = 0): EntradaVinculada | null {
  return d.padrao ? { chave: d.chave, item, unidade: d.padrao.unidade, distribuicao: d.padrao.distribuicao, procedencia: { tipo: "padrao" } } : null;
}

/** Campo de uma distribuição no editor. */
export type CampoDaDistribuicao = "valor" | "media" | "moda" | "min" | "max";

/** O ângulo em rad como o Rust converte (`grandeza::para_si`), para comparar com o domínio do modelo. */
const PARA_RAD: Partial<Record<Unidade, (x: number) => number>> = { grau: (x) => (x * Math.PI) / 180, rad: (x) => x };
const VOLTA = 2 * Math.PI;

/** Campos do centro (valor, média, mais provável): fora do domínio, o motor diz `centro_fora_do_dominio`. */
export const CENTROS: readonly CampoDaDistribuicao[] = ["valor", "media", "moda"];

/**
 * F3: campos de um ângulo fora do domínio do modelo, [−360°, 360°] (rad: [−2π, 2π]), o mesmo que o motor confere
 * (seno e cosseno: 200° e −160° são a mesma direção; (−180°, 180°] é a convenção de leitura, não trava). A conversão
 * do Rust e comparações; campo vazio não conta (o editor já não aplica). Outra unidade: nenhum.
 */
export function angulosForaDoDominio(d: Distribuicao, unidade: Unidade): CampoDaDistribuicao[] {
  const rad = PARA_RAD[unidade];
  if (!rad) return [];
  const limite = (x: number | null | undefined) => x != null && Number.isFinite(x) && !(rad(x) >= -VOLTA && rad(x) <= VOLTA);
  const centro = limite;
  const fora: CampoDaDistribuicao[] = [];
  const marcar = (c: CampoDaDistribuicao, f: boolean) => {
    if (f) fora.push(c);
  };
  switch (d.tipo) {
    case "fixo":
      marcar("valor", centro(d.valor));
      break;
    case "normal":
      marcar("media", centro(d.media));
      marcar("min", limite(d.min));
      marcar("max", limite(d.max));
      break;
    case "triangular":
      marcar("min", limite(d.min));
      marcar("moda", centro(d.moda));
      marcar("max", limite(d.max));
      break;
    case "uniforme":
      marcar("min", limite(d.min));
      marcar("max", limite(d.max));
      break;
    case "encadeada":
      break;
  }
  return fora;
}

// ---------------------------------------------------------------------------
// F5 (T11): A e B só fixos, o par A/B da biblioteca e o mesmo cálculo nos dois veículos do ΔV

/**
 * CONTRATO: F5, M-F5-2. Espelho de `Modelo::entradas_sem_incerteza` (o Rust recusa outra distribuição): o editor
 * dessas entradas só mostra "Valor". A descrição não leva o gancho; a lista fica aqui, pelo modelo.
 */
// CONTRATO: VF5-1 (verificação final): os dados do ensaio de barreira também só fixos
export const SEM_INCERTEZA: Readonly<Record<string, readonly string[]>> = {
  [MODELO_ENERGIA]: ["a", "b"],
  [MODELO_ENERGIA_ENSAIO]: ["v_t", "m_t", "c_t", "l_t"],
};
export const soFixo = (modeloId: string, chave: string): boolean => SEM_INCERTEZA[modeloId]?.includes(chave) ?? false;

/** A outra entrada do mesmo conjunto da biblioteca e a entrada do modelo que ela abastece (fora de grupo). */
export function parceiraNaBiblioteca(
  biblioteca: Biblioteca | null,
  modelo: DescricaoModelo,
  chave: string,
  id: string,
): { descricao: DescricaoEntrada; entrada: EntradaBiblioteca } | null {
  const lista = biblioteca?.entradas ?? [];
  const conjunto = lista.find((e) => e.id === id)?.conjunto;
  if (!conjunto) return null;
  for (const e of lista) {
    if (e.id === id || e.conjunto !== conjunto || e.conferencia === "nao_conferida") continue;
    const d = modelo.entradas.find((x) => x.chave !== chave && !x.grupo && x.biblioteca.includes(e.grandeza));
    if (d) return { descricao: d, entrada: e };
  }
  return null;
}

/** Entradas do modelo que formam par na biblioteca: as que uma grandeza com `conjunto` abastece (A e B). */
export function membrosDoPar(modelo: DescricaoModelo, biblioteca: Biblioteca | null, doc: CalculoDoc): string[] {
  const g = new Set<string>();
  for (const e of biblioteca?.entradas ?? []) if (e.conjunto) g.add(e.grandeza);
  for (const e of doc.entradas) if (e.procedencia.tipo === "biblioteca" && e.procedencia.entrada.conjunto) g.add(e.procedencia.entrada.grandeza);
  const m = modelo.entradas.filter((d) => !d.grupo && d.biblioteca.some((x) => g.has(x))).map((d) => d.chave);
  return m.length >= 2 ? m : [];
}

export type EstadoDoPar = "par" | "desfeito";

/**
 * O par à vista: nenhum membro da biblioteca com conjunto → nada; todos do mesmo conjunto → "par"; senão (um
 * informado, faltando, ou de outro conjunto) → "desfeito" em todos os membros.
 */
export function estadoDoPar(modelo: DescricaoModelo, biblioteca: Biblioteca | null, doc: CalculoDoc): EstadoDoPar | null {
  const membros = membrosDoPar(modelo, biblioteca, doc);
  const conjuntos = membros.map((c) => {
    const p = entradaDe(doc, c, 0)?.procedencia;
    return p?.tipo === "biblioteca" ? (p.entrada.conjunto ?? null) : null;
  });
  if (!conjuntos.some((c) => c != null)) return null;
  return conjuntos.every((c) => c != null && c === conjuntos[0]) ? "par" : "desfeito";
}

/** O item de outra entrada da mesma chave que já lê o cálculo `id` (o ΔV: o mesmo cálculo nos dois veículos). */
export function itemQueJaLe(doc: CalculoDoc, chave: string, item: number, id: string): number | null {
  const e = doc.entradas.find((x) => x.chave === chave && (x.item ?? 0) !== item && x.procedencia.tipo === "calculo" && x.procedencia.calculo_id === id);
  return e ? (e.item ?? 0) : null;
}

/** O pedido de outro cálculo leva quem lê e a entrada que recebe a leitura (o Rust conta o teto de entradas como na validação). */
export function comLeitor(p: PedidoLeitura, leitor: string, chave: string, item: number): PedidoLeitura {
  return p.tipo === "calculo" ? { ...p, leitor, para: { chave, item } } : p;
}

/** Pedido de "Ler de novo" do vídeo e do outro cálculo (o do croqui precisa do croqui: `releituraDoCroqui`). */
export function pedidoDeReleitura(e: EntradaVinculada): PedidoLeitura | null {
  const p = e.procedencia;
  if (p.tipo === "video") return { tipo: p.medida === "velocidade" ? "video_velocidade" : "video_distancia", id: p.id };
  if (p.tipo === "calculo") return { tipo: "calculo", id: p.calculo_id, saida: p.saida, ...(p.item == null ? {} : { item: p.item }) };
  return null;
}

/**
 * A entrada com a leitura nova `L'` (contrato-f0.md, (j) T2): fixo → fixo{L'}; normal → a mesma incerteza em torno
 * de `L'`; faixa ou mais provável → fica se `min ≤ L' ≤ max`, senão volta a fixo{L'}. Leitura que não é um valor
 * (normal do vídeo, saída de outro cálculo) entra como veio.
 */
export function aplicarReleitura(atual: EntradaVinculada, lida: EntradaLida): EntradaVinculada {
  const base = { chave: atual.chave, item: atual.item ?? 0, unidade: lida.unidade, procedencia: lida.procedencia };
  if (lida.distribuicao.tipo !== "fixo") return { ...base, distribuicao: lida.distribuicao };
  const L = lida.distribuicao.valor;
  const fixo: Distribuicao = { tipo: "fixo", valor: L };
  const d = atual.distribuicao;
  switch (d.tipo) {
    case "normal": {
      // CONTRATO: a normal truncada só fica se o valor novo cabe no truncamento (o contrato não diz; senão o Rust recusa).
      const cabe = (d.min == null || d.min <= L) && (d.max == null || L <= d.max);
      return { ...base, distribuicao: cabe ? { ...d, media: L } : fixo };
    }
    case "uniforme":
    case "triangular":
      return { ...base, distribuicao: d.min <= L && L <= d.max ? d : fixo };
    default:
      return { ...base, distribuicao: fixo };
  }
}

/**
 * Código do erro de uma ação da store (que rejeita com o erro do comando). `null` = recusa por `ocupado`, que não
 * é erro para mostrar.
 */
export function codigoDe(e: unknown): string | null {
  if (e && typeof e === "object" && "kind" in e && "message" in e) return codigoDoErro(e as SicroError).codigo;
  const msg = e instanceof Error ? e.message : String(e);
  if (msg === "ocupado") return null;
  return /^([a-z_]+)(?::|$)/.exec(msg)?.[1] ?? "erro";
}
