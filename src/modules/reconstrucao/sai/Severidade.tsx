/**
 * F5 (T12): "O que sai" da pergunta da severidade (contrato-f5, (j)). Energia (dados e ensaio): o destaque da EBS
 * com o rótulo inteiro, o histograma, as intermediárias (energia; no ensaio, A e B) e o que mais pesa, sem "Limite"
 * (um limite em km/h ao lado da EBS se lê como limite de velocidade). ΔV: as duas principais, no painel do
 * momentum. O aviso pericial da rigidez sem incerteza fica junto de cada número. Todo número vem do Rust. Dono: T12.
 */

import type { ReactNode } from "react";
import { ShieldAlert } from "lucide-react";
import type { Aviso, CalculoDoc, DescricaoModelo, ResultadoCenario, ResultadoSaida } from "@domain/reconstrucao";
import { cenarioBase, MODELO_ENERGIA, MODELO_ENERGIA_ENSAIO, mesmoItem } from "../documento";
import { NIVEL, SAI } from "../rotulos";
import { ComUnidade, Destaque, separadorDaFaixa } from "./Destaque";
import { Histograma } from "./Histograma";
import { OQueMaisPesa } from "./OQueMaisPesa";
import styles from "./Sai.module.css";
import sev from "./Severidade.module.css";

/** Código do aviso pericial dos A e B dados (`avisos::codigos::RIGIDEZ_SEM_INCERTEZA`). */
export const AVISO_SEM_RIGIDEZ = "rigidez_sem_incerteza";

export const ehEnergia = (modelo: DescricaoModelo): boolean => modelo.id === MODELO_ENERGIA || modelo.id === MODELO_ENERGIA_ENSAIO;
export const ehDeltaV = (modelo: DescricaoModelo): boolean => modelo.conclusao === "delta_v";

/** O primeiro aviso da rigidez sem incerteza, do próprio cálculo ou de uma origem (no ΔV, o das energias). */
export const avisoSemRigidez = (avisos: readonly Aviso[]): Aviso | null => avisos.find((a) => a.codigo === AVISO_SEM_RIGIDEZ) ?? null;

/** Ícone e texto do catálogo junto do número. */
export function MarcaSemRigidez({ aviso }: { aviso: Aviso }) {
  return (
    <div className={sev.marca} data-aviso-junto={aviso.codigo}>
      <ShieldAlert size={14} role="img" aria-label={NIVEL.pericial} className={styles.pericial} />
      <span>{aviso.mensagem}</span>
    </div>
  );
}

/** As intermediárias fora de grupo, na ordem do modelo, com o resultado do cenário. */
export function intermediarias(modelo: DescricaoModelo, base: ResultadoCenario | null): { rotulo: string; saida: ResultadoSaida }[] {
  if (!base) return [];
  return modelo.saidas.flatMap((d) => {
    if (d.papel !== "intermediaria" || d.grupo) return [];
    const saida = base.saidas.find((s) => mesmoItem(s, d.chave));
    return saida ? [{ rotulo: d.rotulo, saida }] : [];
  });
}

export function Intermediarias({ modelo, base }: { modelo: DescricaoModelo; base: ResultadoCenario | null }) {
  const linhas = intermediarias(modelo, base);
  if (linhas.length === 0) return null;
  const comIncerteza = linhas.some((l) => l.saida.desvio.v > 0);
  return (
    <section className={styles.cartao} data-testid="intermediarias">
      <table className={styles.porItem}>
        {comIncerteza && (
          <thead>
            <tr>
              <td />
              <td />
              <th scope="col" className={styles.porItemIntervalo}>
                {/* o "%" não fica sozinho na segunda linha */}
                {SAI.intervalo.replace(/ %$/, "\u00a0%")}
              </th>
            </tr>
          </thead>
        )}
        <tbody>
          {linhas.map(({ rotulo, saida: s }) => (
            <tr key={s.chave} data-saida={s.chave}>
              <th scope="row">{rotulo}</th>
              <td className={sev.semQuebra}>
                <ComUnidade texto={s.central.t} unidade={s.unidade} classe={styles.numero} />
              </td>
              {comIncerteza && (
                <td className={styles.porItemIntervalo}>
                  {s.desvio.v > 0 && (
                    <span className={`${styles.numero} ${sev.semQuebra}`}>
                      <span>{s.percentis.p2_5.t}</span>
                      <span>{separadorDaFaixa(s.percentis.p2_5.t, s.percentis.p97_5.t)}</span>
                      <ComUnidade texto={s.percentis.p97_5.t} unidade={s.unidade} />
                    </span>
                  )}
                </td>
              )}
            </tr>
          ))}
        </tbody>
      </table>
    </section>
  );
}

export interface EnergiaProps {
  modelo: DescricaoModelo;
  doc: CalculoDoc;
  principal: { descricao: DescricaoModelo["saidas"][number]; saida: ResultadoSaida };
  semRigidez: Aviso | null;
  /** Revisão T12: condição gravada por comando (o PDF e a conclusão a trazem): o valor dela, o campo e os pontos de virada. */
  gravada?: { valor: number; limite: ReactNode; viradas: ReactNode } | null;
}

// CONTRATO: (j) "o painel da F0": sem "Limite" e, por isso, sem pontos de virada (dependem da condição do limite).
// Revisão T12: a tela não cria a condição, mas a que já está gravada aparece (nada no PDF que a tela não mostre).
export function Energia({ modelo, doc, principal, semRigidez, gravada }: EnergiaProps) {
  return (
    <>
      <Destaque descricao={principal.descricao} saida={principal.saida} marca={semRigidez && <MarcaSemRigidez aviso={semRigidez} />} />
      <Histograma saida={principal.saida} limite={gravada?.valor ?? null} />
      {gravada?.limite}
      <Intermediarias modelo={modelo} base={cenarioBase(doc)} />
      <OQueMaisPesa modelo={modelo} balanco={principal.saida.balanco} />
      {gravada?.viradas}
    </>
  );
}
