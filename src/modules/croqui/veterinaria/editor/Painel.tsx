/** Ficha lateral: achados marcados, escore de condição corporal, PPBEA e o texto para o laudo. */

import { useMemo, useState } from "react";
import { Check, Copy } from "lucide-react";
import {
  ECC5,
  ECC9,
  GRUPOS_PPBEA,
  NIVEIS,
  NOME_GRAU,
  TIPOS_ACHADO,
  comSofrimento,
  descreverVeterinario,
  fraseDoGrau,
  grauPpbea,
  nomeTipo,
  vista as vistaDoCatalogo,
  type EscalaEcc,
  type GrupoPpbea,
  type NivelPpbea,
  type SicroVetDoc,
  type TipoAchado,
} from "../modelo";
import styles from "./veterinaria.module.css";

export interface AcoesDoPainel {
  selecionar: (n: number | null) => void;
  apagar: (n: number) => void;
  editar: (n: number, c: { tipo?: TipoAchado; obs?: string; medida?: string }) => void;
  ecc: (escala: EscalaEcc, valor: number | null) => void;
  ppbea: (g: GrupoPpbea, n: NivelPpbea | null) => void;
  agressao: (sim: boolean) => void;
}

const NOME_NIVEL: Record<NivelPpbea, string> = { inadequado: "Inadequado", regular: "Regular", adequado: "Adequado" };

async function copiar(t: string): Promise<void> {
  try {
    await navigator.clipboard.writeText(t);
  } catch {
    const ta = document.createElement("textarea");
    ta.value = t;
    ta.style.position = "fixed";
    ta.style.opacity = "0";
    document.body.appendChild(ta);
    ta.select();
    document.execCommand("copy");
    ta.remove();
  }
}

export function Painel({ doc, sel, acoes, somenteLeitura }: { doc: SicroVetDoc; sel: number | null; acoes: AcoesDoPainel; somenteLeitura?: boolean }) {
  const texto = useMemo(() => descreverVeterinario(doc), [doc]);
  const g = grauPpbea(doc);
  const [copiado, setCopiado] = useState(false);
  const nomes = doc.ecc.escala === 9 ? ECC9 : ECC5;
  return (
    <section className={styles.painel} aria-label="Ficha do exame">
      <div className={styles.secao}>
        <h3 className={styles.secaoTitulo}>Achados</h3>
        {doc.marcas.length === 0 ? (
          <p className={styles.vazio}>Nenhum achado marcado.</p>
        ) : (
          <ul className={styles.lista}>
            {doc.marcas.map((m, i) => {
              const n = i + 1;
              const vNome = vistaDoCatalogo(m.especie, m.vista)?.nome ?? m.vista;
              return (
                <li key={i}>
                  <div className={styles.item} aria-selected={sel === n} onClick={() => acoes.selecionar(sel === n ? null : n)}>
                    <span className={styles.num}>{n}</span>
                    <span className={styles.itemTexto}>
                      {nomeTipo(m.tipo)}
                      <small>
                        {m.nome} · {vNome.toLowerCase()}
                      </small>
                    </span>
                    {!somenteLeitura && (
                      <button
                        type="button"
                        className={styles.x}
                        aria-label={`Apagar marca ${n}`}
                        onClick={(e) => {
                          e.stopPropagation();
                          acoes.apagar(n);
                        }}
                      >
                        ×
                      </button>
                    )}
                  </div>
                  {sel === n && (
                    <fieldset className={styles.edicao} disabled={somenteLeitura} style={{ border: 0, margin: 0 }}>
                      <label className={styles.campo}>
                        <span className={styles.rotulo}>Achado</span>
                        <select value={m.tipo} onChange={(e) => acoes.editar(n, { tipo: e.target.value as TipoAchado })}>
                          {TIPOS_ACHADO.map((t) => (
                            <option key={t.id} value={t.id}>
                              {t.nome}
                            </option>
                          ))}
                        </select>
                      </label>
                      <label className={styles.campo}>
                        <span className={styles.rotulo}>Medida</span>
                        <input value={m.medida ?? ""} placeholder="3,0 cm × 1,5 cm" onChange={(e) => acoes.editar(n, { medida: e.target.value })} />
                      </label>
                      <label className={styles.campo}>
                        <span className={styles.rotulo}>Observação</span>
                        <textarea rows={2} value={m.obs ?? ""} onChange={(e) => acoes.editar(n, { obs: e.target.value })} />
                      </label>
                    </fieldset>
                  )}
                </li>
              );
            })}
          </ul>
        )}
      </div>

      <fieldset className={styles.secao} disabled={somenteLeitura} style={{ margin: 0 }}>
        <h3 className={styles.secaoTitulo}>Condição corporal</h3>
        <div className={styles.linhaEcc}>
          <select aria-label="Escala" value={doc.ecc.escala} onChange={(e) => acoes.ecc(Number(e.target.value) as EscalaEcc, null)}>
            <option value={5}>POP 1.02, Anexo 3 (1–5)</option>
            <option value={9}>WSAVA / Henneke (1–9)</option>
          </select>
          <select aria-label="Escore" value={doc.ecc.valor ?? ""} onChange={(e) => acoes.ecc(doc.ecc.escala, e.target.value ? Number(e.target.value) : null)}>
            <option value="">—</option>
            {nomes.map((t, i) => (
              <option key={i} value={i + 1}>
                {i + 1} – {t}
              </option>
            ))}
          </select>
        </div>
      </fieldset>

      <fieldset className={styles.secao} disabled={somenteLeitura} style={{ margin: 0 }}>
        <h3 className={styles.secaoTitulo}>Bem-estar (PPBEA)</h3>
        {GRUPOS_PPBEA.map((gr) => (
          <div key={gr.id} className={styles.grupo}>
            <span>{gr.nome}</span>
            <div className={styles.nivel} role="group" aria-label={gr.nome}>
              {NIVEIS.map((nv) => (
                <button key={nv} type="button" data-n={nv} aria-pressed={doc.ppbea[gr.id] === nv} onClick={() => acoes.ppbea(gr.id, doc.ppbea[gr.id] === nv ? null : nv)}>
                  {NOME_NIVEL[nv]}
                </button>
              ))}
            </div>
          </div>
        ))}
        <label className={styles.chk}>
          <input type="checkbox" checked={doc.ppbea.agressao} onChange={(e) => acoes.agressao(e.target.checked)} /> Agressão física intencional evidente
        </label>
        <div className={styles.grau}>
          <span className={styles.rotulo}>Grau</span>
          <span className={styles.pill} data-c={g ? (comSofrimento(g) ? "ruim" : "ok") : undefined}>
            {g ? NOME_GRAU[g] : "—"}
          </span>
          {g && <span className={styles.frase}>{fraseDoGrau(g)}</span>}
        </div>
      </fieldset>

      <div className={styles.secao}>
        <div className={styles.secaoTopo}>
          <h3 className={styles.secaoTitulo}>Texto para o laudo</h3>
          <button
            type="button"
            className={styles.botao}
            onClick={() =>
              void copiar(texto).then(() => {
                setCopiado(true);
                window.setTimeout(() => setCopiado(false), 1600);
              })
            }
          >
            {copiado ? <Check size={14} aria-hidden /> : <Copy size={14} aria-hidden />} Copiar texto
          </button>
        </div>
        <p className={styles.texto}>{texto}</p>
      </div>
    </section>
  );
}
