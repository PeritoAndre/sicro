/**
 * Só para testes e para a bancada do T12: as fixtures da F5 (sem resultado, contrato-f5 (m)) com um resultado na
 * forma do Rust. Números ilustrativos, próximos do script 10 do contrato; os textos `t` são o que a tela mostra.
 * Dono: T12.
 */

import type { Aviso, CalculoDoc, LinhaBalanco, Numero, ResultadoCalculo, ResultadoSaida, Unidade } from "@domain/reconstrucao";
import { MENSAGEM } from "../rotulos";

const n = (v: number, t: string): Numero => ({ v, t });
const CONTAGENS = [2, 5, 8, 28, 41, 99, 163, 265, 446, 636, 1101, 1535, 2184, 3094, 4132, 5262, 6684, 8325, 9823, 10785, 12274, 12965, 13910, 13666, 13602, 12880, 12095, 10711, 9434, 7931, 6470, 5178, 4071, 3062, 2262, 1656, 1112, 841, 494, 309, 163, 133, 81, 41, 20, 10, 4, 4, 2, 1];

/** [central, p2,5, p97,5, desvio] com os textos; mín e máx ao lado da faixa. */
type Faixa = [number, string, number, string, number, string, number, string];

function saida(chave: string, unidade: Unidade, f: Faixa, principal: boolean, item?: number, balanco: LinhaBalanco[] = []): ResultadoSaida {
  const [c, ct, lo, lot, hi, hit, u, ut] = f;
  const larg = hi - lo;
  return {
    chave,
    ...(item != null ? { item } : {}),
    unidade,
    central: n(c, ct),
    media: n(c, ct),
    desvio: n(u, ut),
    minimo: n(lo - larg * 0.3, ""),
    maximo: n(hi + larg * 0.3, ""),
    percentis: { p2_5: n(lo, lot), p5: n(lo, lot), p25: n(c, ct), p50: n(c, ct), p75: n(c, ct), p95: n(hi, hit), p97_5: n(hi, hit) },
    histograma: principal ? { min: lo - larg * 0.3, max: hi + larg * 0.3, contagens: [...CONTAGENS] } : null,
    gum: principal ? { incerteza_combinada: n(u, ut), intervalo_min: n(lo, lot), intervalo_max: n(hi, hit) } : null,
    balanco,
  };
}

function peso(chave: string, item: number, fracao: number, texto: string): LinhaBalanco {
  return { chave, item, incerteza_padrao: n(1, "1"), sensibilidade: 1, sensibilidade_texto: "1", contribuicao: n(fracao, ""), fracao, fracao_texto: texto };
}

const aviso = (nivel: Aviso["nivel"], codigo: string, chave: string | null = null, origem: string | null = null): Aviso => ({
  nivel,
  codigo,
  mensagem: MENSAGEM[codigo] ?? codigo,
  chave,
  item: chave ? 0 : null,
  n: null,
  origem,
});

const RESSALVAS_ENERGIA = ["entradas_independentes", "premissas_da_energia", "ebs_nao_e_velocidade", "restituicao_ignorada", "exatidao_do_metodo"];

function comResultado(doc: CalculoDoc, saidas: ResultadoSaida[], avisos: Aviso[], conclusao: string): CalculoDoc {
  const resultado: ResultadoCalculo = {
    n: doc.config.n,
    cenarios: [{ chave: "base", validas: doc.config.n, falhas: [], entradas: [], saidas, probabilidades: [], viradas: [], memoria: [], falhas_texto: "0" }],
    avisos,
    conclusao,
  };
  return { ...doc, estado: "calculado", resultado, problemas: [] };
}

const PESOS_ENERGIA = [peso("c", 2, 0.31, "31 %"), peso("c", 3, 0.24, "24 %"), peso("l", 0, 0.19, "19 %"), peso("c", 1, 0.14, "14 %"), peso("m", 0, 0.12, "12 %")];

/** Energia com A e B dados: EBS e energia. `frota` = A e B da biblioteca (acrescenta `rigidez_da_frota`). */
export function energiaCalculada(doc: CalculoDoc, frota = true): CalculoDoc {
  return comResultado(
    doc,
    [saida("ebs", "km_h", [27.06, "27,1", 26.16, "26,2", 28.0, "28,0", 0.47, "0,47"], true, undefined, PESOS_ENERGIA), saida("e", "kj", [36.73, "36,73", 34.32, "34,32", 39.22, "39,22", 1.25, "1,25"], false)],
    [aviso("pericial", "rigidez_sem_incerteza", "a"), ...(frota ? [aviso("ressalva", "rigidez_da_frota")] : []), ...RESSALVAS_ENERGIA.map((c) => aviso("ressalva", c))],
    "",
  );
}

/** Energia pelo ensaio: EBS, energia, A e B. */
export function ensaioCalculado(doc: CalculoDoc): CalculoDoc {
  return comResultado(
    doc,
    [
      saida("ebs", "km_h", [42.78, "42,8", 40.99, "41,0", 44.55, "44,6", 0.91, "0,91"], true, undefined, [peso("c", 2, 0.4, "40 %"), peso("b0", 0, 0.08, "8 %")]),
      saida("e", "kj", [87.63, "87,63", 81.53, "81,53", 95.07, "95,07", 3.45, "3,45"], false),
      saida("a", "kn_m", [55.31, "55,31", 37.9, "37,90", 75.2, "75,20", 9.5, "9,50"], false),
      saida("b", "kn_m2", [663.7, "663,7", 562.0, "562,0", 744.0, "744,0", 46.4, "46,4"], false),
    ],
    [aviso("ressalva", "rigidez_do_ensaio"), ...RESSALVAS_ENERGIA.map((c) => aviso("ressalva", c))],
    "",
  );
}

/** ΔV dos dois veículos; com `deTabela`, o aviso da rigidez sem incerteza vem das energias (origem). */
export function deltaVCalculado(doc: CalculoDoc, deTabela = true): CalculoDoc {
  const pesos = (a: number) => [peso("e", a, 0.7, "70 %"), peso("e", 1 - a, 0.22, "22 %"), peso("m", a, 0.08, "8 %")];
  return comResultado(
    doc,
    [
      saida("dv", "km_h", [36.25, "36,2", 34.7, "34,7", 37.81, "37,8", 0.79, "0,79"], true, 0, pesos(0)),
      saida("dv", "km_h", [34.86, "34,9", 33.37, "33,4", 36.34, "36,3", 0.76, "0,76"], true, 1, pesos(1)),
    ],
    [
      ...["entradas_independentes", "colisao_central", "restituicao_ignorada", "dv_nao_e_velocidade", "exatidao_do_metodo", "intervalos_dependentes"].map((c) => aviso("ressalva", c)),
      ...(deTabela ? [aviso("pericial", "rigidez_sem_incerteza", "a", "Energia do veículo 2"), aviso("ressalva", "rigidez_da_frota", null, "Energia do veículo 2")] : []),
    ],
    "",
  );
}
