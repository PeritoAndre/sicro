/**
 * Campos de uma distribuição na unidade escolhida: "Fixo" (valor), "Faixa" (mínimo, máximo), "±" (valor,
 * incerteza-padrão e, opcionais, mínimo e máximo: o truncamento), "Mais provável" (mínimo, mais provável, máximo).
 * `travado` = o centro veio de uma medida e não se edita (croqui, vídeo, valor fixo da biblioteca). Números em
 * pt-BR pelo `CampoValor` (grava o que foi digitado, sem arredondar). Campo obrigatório vazio vai como `NaN`
 * (o editor não aplica). Dono: T2.
 */

import type { Distribuicao, Unidade } from "@domain/reconstrucao";
import { Lock, RotateCcw } from "lucide-react";
import { ENTRA, mensagemDe, MOMENTUM, UNIDADE } from "../rotulos";
import { CampoValor } from "./CampoValor";
import { CENTROS, FORMAS, trocarForma, type CampoDaDistribuicao, type FormaIncerteza } from "./entrada";
import styles from "./Entra.module.css";
import veiculos from "./Veiculos.module.css";

export interface CampoDistribuicaoProps {
  valor: Distribuicao;
  unidade: Unidade;
  unidades: readonly Unidade[];
  /** Valor central lido da evidência, quando há. */
  travado: number | null;
  /** O texto do valor lido, formatado pelo Rust (`EntradaLida.valor_texto`). */
  textoTravado?: string;
  onMudar(valor: Distribuicao, unidade: Unidade): void;
  // CONTRATO: F3 (T8), dois opcionais a mais; ausentes, os campos são os de antes.
  /** Campos com o valor fora do domínio (`entrada.angulosForaDoDominio`): ícone de estado em cada um. */
  fora?: readonly CampoDaDistribuicao[];
  /** Entrada de ângulo: o ícone do sentido positivo (anti-horário) depois da unidade. */
  angulo?: boolean;
  // CONTRATO: F5 (T11), opcional a mais; ausente, os campos são os de antes.
  /** Só o valor (A e B dados, M-F5-2): sem as formas da incerteza; o nome do ícone de estado ao lado do valor. */
  soValor?: string;
}

const NAN = Number.NaN;
const obrigatorio = (v: number | null) => v ?? NAN;
/**
 * Nome da opção "adimensional" no seletor de unidade: o símbolo dela é vazio (`rotulos.UNIDADE`) e a opção não pode
 * ficar sem texto. CONTRATO: rótulo fora de `rotulos.ts` (proposto ao integrador).
 */
export const SEM_UNIDADE = "—";
const simbolo = (u: Unidade) => UNIDADE[u] || SEM_UNIDADE;

export function CampoDistribuicao({ valor, unidade, unidades, travado, textoTravado, onMudar, fora = [], angulo = false, soValor }: CampoDistribuicaoProps) {
  // F3: estado do campo do ângulo (o texto do ícone é o do catálogo) e o sentido positivo
  // o nome é o erro que o motor daria: centro fora → `centro_fora_do_dominio`; limite fora → `entrada_invalida`
  const est = (c: CampoDaDistribuicao) => ({
    ...(fora.includes(c) ? { invalido: mensagemDe(CENTROS.includes(c) ? "centro_fora_do_dominio" : "entrada_invalida") } : {}),
    ...(angulo
      ? {
          sufixo: (
            <span className={veiculos.sentido} role="img" aria-label={MOMENTUM.antiHorario} title={MOMENTUM.antiHorario} data-sentido="">
              <RotateCcw size={13} aria-hidden />
            </span>
          ),
        }
      : {}),
  });
  const forma: FormaIncerteza = valor.tipo === "encadeada" ? "fixo" : valor.tipo;
  const mudar = (d: Distribuicao) => onMudar(d, unidade);
  const u = UNIDADE[unidade];
  const travar = travado != null;

  const campos = (() => {
    switch (valor.tipo) {
      case "fixo":
        return (
          <CampoValor
            rotulo={ENTRA.campo.valor}
            {...est("valor")}
            {...(soValor
              ? {
                  sufixo: (
                    <span className={styles.icone} role="img" aria-label={soValor} title={soValor} data-so-valor="">
                      <Lock size={13} aria-hidden />
                    </span>
                  ),
                }
              : {})}
            valor={valor.valor}
            unidade={u}
            travado={travar}
            textoTravado={textoTravado}
            onChange={(v) => mudar({ ...valor, valor: obrigatorio(v) })}
          />
        );
      case "uniforme":
        return (
          <>
            <CampoValor rotulo={ENTRA.campo.min} {...est("min")} valor={valor.min} unidade={u} onChange={(v) => mudar({ ...valor, min: obrigatorio(v) })} />
            <CampoValor rotulo={ENTRA.campo.max} {...est("max")} valor={valor.max} unidade={u} onChange={(v) => mudar({ ...valor, max: obrigatorio(v) })} />
          </>
        );
      case "normal":
        return (
          <>
            <CampoValor rotulo={ENTRA.campo.valor} {...est("media")} valor={valor.media} unidade={u} travado={travar} textoTravado={textoTravado} onChange={(v) => mudar({ ...valor, media: obrigatorio(v) })} />
            <CampoValor rotulo={ENTRA.campo.desvio} valor={valor.desvio} unidade={u} onChange={(v) => mudar({ ...valor, desvio: obrigatorio(v) })} />
            <CampoValor rotulo={ENTRA.campo.min} {...est("min")} valor={valor.min ?? null} unidade={u} onChange={(v) => mudar({ ...valor, min: v })} />
            <CampoValor rotulo={ENTRA.campo.max} {...est("max")} valor={valor.max ?? null} unidade={u} onChange={(v) => mudar({ ...valor, max: v })} />
          </>
        );
      case "triangular":
        return (
          <>
            <CampoValor rotulo={ENTRA.campo.min} {...est("min")} valor={valor.min} unidade={u} onChange={(v) => mudar({ ...valor, min: obrigatorio(v) })} />
            <CampoValor rotulo={ENTRA.campo.moda} {...est("moda")} valor={valor.moda} unidade={u} travado={travar} textoTravado={textoTravado} onChange={(v) => mudar({ ...valor, moda: obrigatorio(v) })} />
            <CampoValor rotulo={ENTRA.campo.max} {...est("max")} valor={valor.max} unidade={u} onChange={(v) => mudar({ ...valor, max: obrigatorio(v) })} />
          </>
        );
      case "encadeada":
        return null;
    }
  })();

  return (
    <>
      {soValor ? null : (
      <div className={styles.abas} role="group">
        {FORMAS.map((f) => (
          <button key={f} type="button" className={styles.aba} aria-pressed={f === forma} onClick={() => f !== forma && mudar(trocarForma(valor, f, travado))}>
            {ENTRA.distribuicao[f]}
          </button>
        ))}
      </div>
      )}
      <div className={styles.campos}>
        {campos}
        {unidades.length > 1 ? (
          <label className={styles.campo}>
            <span>{ENTRA.campo.unidade}</span>
            <span className={styles.caixa}>
              <select value={unidade} onChange={(e) => onMudar(valor, e.target.value as Unidade)}>
                {unidades.map((x) => (
                  <option key={x} value={x}>
                    {simbolo(x)}
                  </option>
                ))}
              </select>
            </span>
          </label>
        ) : null}
      </div>
    </>
  );
}
