/**
 * Só para testes: lê as fixtures de forma que o Rust confere em `src-tauri/tests/fixtures/reconstrucao/`
 * (`reconstrucao::contrato_testes`). Os números são ilustrativos. Dono: abertura.
 */

import { readFileSync } from "node:fs";
import { join } from "node:path";
import type {
  Aviso,
  Biblioteca,
  CalculoAberto,
  CalculoDoc,
  Comparacao,
  DescricaoModelo,
  EntradaLida,
  EstadoOrigem,
  MedidasDisponiveis,
  PedidoLeitura,
  PedidoSalvar,
  RelatorioGerado,
  ResumoCalculo,
} from "@domain/reconstrucao";

/** A partir da raiz do repositório (onde o vitest roda): vale no ambiente node e no happy-dom. */
export const PASTA_FIXTURES = join(process.cwd(), "src-tauri/tests/fixtures/reconstrucao");

export function lerFixture<T>(nome: string): T {
  return JSON.parse(readFileSync(join(PASTA_FIXTURES, nome), "utf8")) as T;
}

export const fixtures = {
  /** Cálculo completo, com entrada de cada procedência e resultado. */
  calculo: () => lerFixture<CalculoDoc>("calculo-forma.json"),
  /** Cálculo recém-criado: só os padrões, sem resultado. */
  incompleto: () => lerFixture<CalculoDoc>("calculo-incompleto.json"),
  origens: () => lerFixture<EstadoOrigem[]>("origens-forma.json"),
  /** Avisos de estado (`CalculoAberto.avisos`): origem alterada (pericial) e valor fora das faixas (aviso). */
  avisosDeEstado: () => lerFixture<Aviso[]>("avisos-de-estado-forma.json"),
  /** O cálculo aberto sem aviso de estado (pode emitir). */
  aberto: (): CalculoAberto => ({ doc: fixtures.calculo(), origens: fixtures.origens(), avisos: [] }),
  /** O mesmo com a origem do croqui alterada depois da leitura. */
  abertoComEstado: (): CalculoAberto => ({ doc: fixtures.calculo(), origens: fixtures.origens(), avisos: fixtures.avisosDeEstado() }),
  resumos: () => lerFixture<ResumoCalculo[]>("resumos-forma.json"),
  modelos: () => lerFixture<DescricaoModelo[]>("modelos.json"),
  biblioteca: () => lerFixture<Biblioteca>("biblioteca-forma.json"),
  medidas: () => lerFixture<MedidasDisponiveis>("medidas-forma.json"),
  leituras: () => lerFixture<PedidoLeitura[]>("leituras-forma.json"),
  lidas: () => lerFixture<EntradaLida[]>("lidas-forma.json"),
  comparacoes: () => lerFixture<Comparacao[]>("comparacoes-forma.json"),
  pedidoSalvar: () => lerFixture<PedidoSalvar>("pedido-salvar-forma.json"),
  relatorio: () => lerFixture<RelatorioGerado>("relatorio-gerado-forma.json"),
  /** F1: cálculo de dois trechos (frenagem e fator de arrasto), com resultado ilustrativo. */
  trechos: () => lerFixture<CalculoDoc>("f1-trechos-forma.json"),
  /** F1: o mesmo cálculo aberto, sem aviso de estado. */
  abertoTrechos: (): CalculoAberto => ({ doc: fixtures.trechos(), origens: [], avisos: [] }),
  /** F2: evitabilidade (o caso de Silva e Fernandes com a DR dada, E6), com o resultado do motor (L6 do fecho). */
  evitabilidade: () => lerFixture<CalculoDoc>("f2-evitabilidade-forma.json"),
  abertoEvitabilidade: (): CalculoAberto => ({ doc: fixtures.evitabilidade(), origens: [], avisos: [] }),
  /** F3: momentum em 2D (o caso de Gloekler 2022 com incerteza), resultado do motor (fecho F3, L6). */
  momentum: () => lerFixture<CalculoDoc>("f3-momentum-forma.json"),
  abertoMomentum: (): CalculoAberto => ({ doc: fixtures.momentum(), origens: [], avisos: [] }),
  /** F4: guinada com duas estações (a 1 lida do croqui: corda e flecha do vestígio "D1"), resultado do motor (fecho F4, L6). */
  guinada: () => lerFixture<CalculoDoc>("f4-guinada-forma.json"),
  abertoGuinada: (): CalculoAberto => ({ doc: fixtures.guinada(), origens: [], avisos: [] }),
  /** F5: energia (A e B dados, 6 estações em cm), energia pelo ensaio (b₀ em faixa, 4 estações) e ΔV; sem resultado
   *  (o fecho da F5 regrava com o motor). */
  energia: () => lerFixture<CalculoDoc>("f5-energia-forma.json"),
  energiaEnsaio: () => lerFixture<CalculoDoc>("f5-energia-ensaio-forma.json"),
  deltaV: () => lerFixture<CalculoDoc>("f5-delta-v-forma.json"),
  /** F1: cálculo gravado pelo código da F0 (`f796d80`), com resultado de verdade. */
  gravadoF0: () => lerFixture<CalculoDoc>("f0-gravado-frenagem.json"),
};
