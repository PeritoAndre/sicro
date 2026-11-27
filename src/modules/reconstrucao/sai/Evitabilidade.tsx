/**
 * F2: "O que sai" da evitabilidade (contrato-f2, (h)): a resposta (ícone pelo lado, `ladoDaResposta`, e a
 * probabilidade do critério), a margem (destaque e histograma com a marca no 0), as distâncias DR × DNE (`DrDne`),
 * "O que mais pesa" e os pontos de virada do critério com o lado. Sem "Limite". Só desenha: todo número vem pronto
 * do Rust. Dono: T6.
 */

import { CircleCheck, CircleHelp, CircleX } from "lucide-react";
import type { CalculoDoc, DescricaoModelo, ResultadoCondicao, ResultadoSaida } from "@domain/reconstrucao";
import { cenarioBase, ladoDaResposta, mesmoItem, probabilidadeEvitavel, resultadoPrincipal, viradasEvitavel } from "../documento";
import { EVITABILIDADE } from "../rotulos";
import { Destaque } from "./Destaque";
import { DrDne } from "./DrDne";
import { Histograma } from "./Histograma";
import { OQueMaisPesa } from "./OQueMaisPesa";
import { PontosDeVirada } from "./PontosDeVirada";
import styles from "./Evitabilidade.module.css";

export interface EvitabilidadeProps {
  modelo: DescricaoModelo;
  doc: CalculoDoc;
}

export type Lado = ReturnType<typeof ladoDaResposta>;

/** Nome acessível do ícone de cada lado. */
export const NOME_DO_LADO: Record<Lado, string> = {
  para: EVITABILIDADE.para,
  nao_para: EVITABILIDADE.naoPara,
  indefinido: EVITABILIDADE.inconclusivo,
};

function IconeDoLado({ lado }: { lado: Lado }) {
  const p = { size: 22, role: "img", "aria-label": NOME_DO_LADO[lado], "data-lado": lado };
  if (lado === "para") return <CircleCheck {...p} />;
  if (lado === "nao_para") return <CircleX {...p} />;
  return <CircleHelp {...p} />;
}

// CONTRATO: T6-4 (revisão): sem incerteza na margem, sem a probabilidade (como `calculo::destaque`); o lado é o do sinal.
function Resposta({ p, lado, comIncerteza }: { p: ResultadoCondicao; lado: Lado; comIncerteza: boolean }) {
  return (
    <section className={styles.resposta} data-lado={lado} data-testid="resposta">
      <IconeDoLado lado={lado} />
      <span className={styles.respostaRotulo}>{EVITABILIDADE.probabilidade}</span>{" "}
      {comIncerteza && <span className={styles.respostaValor}>{p.texto}</span>}
    </section>
  );
}

/**
 * A marca do 0 só quando o 0 está no eixo do histograma: fora dele o `Histograma` a prenderia na borda, sobre o
 * mínimo ou o máximo, e ela pareceria um valor da margem.
 */
// CONTRATO: (h) diz "a marca no 0 (limite = 0)"; com o 0 fora do eixo, a marca fica fora (o lado já diz tudo).
export const zeroNoEixo = (s: ResultadoSaida) => s.histograma != null && s.histograma.min <= 0 && s.histograma.max >= 0;

export function Evitabilidade({ modelo, doc }: EvitabilidadeProps) {
  const principal = resultadoPrincipal(modelo, doc);
  const base = cenarioBase(doc);
  if (!principal || !base) return null;
  const p = probabilidadeEvitavel(doc);
  // sem incerteza na margem, o lado é o do sinal estrito (fecho, Q-F2-10)
  const lado = p ? ladoDaResposta(p, principal.saida) : "indefinido";
  const saida = (chave: string) => base.saidas.find((s) => mesmoItem(s, chave)) ?? null;
  const dr = saida("dr");
  const dne = saida("dne");
  return (
    <>
      {p && <Resposta p={p} lado={lado} comIncerteza={principal.saida.desvio.v > 0} />}
      <Destaque descricao={principal.descricao} saida={principal.saida} />
      <Histograma saida={principal.saida} limite={zeroNoEixo(principal.saida) ? 0 : null} tituloDoLimite={null} />
      {dr && dne && <DrDne modelo={modelo} dr={dr} dne={dne} lado={lado} />}
      <OQueMaisPesa modelo={modelo} balanco={principal.saida.balanco} />
      <PontosDeVirada modelo={modelo} viradas={viradasEvitavel(doc)} entradas={base.entradas} />
    </>
  );
}
