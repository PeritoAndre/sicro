/** Painel à direita: o dente selecionado (estados, faces, observação) e o texto para o laudo. */

import { useMemo, useState } from "react";
import { ArrowLeftRight, Check, ClipboardList, Copy, Eraser } from "lucide-react";
import {
  ESTADOS,
  FACES,
  MATERIAIS_PROTESE,
  MATERIAIS_RESTAURACAO,
  NOME_MATERIAL_PROTESE,
  NOME_MATERIAL_RESTAURACAO,
  aceitaFaces,
  descreverOdontograma,
  ehDeciduo,
  estaNaBoca,
  nomeDente,
  nomeFace,
  resumoParaFicha,
  siglaFace,
  temDeciduo,
  textoDaFicha,
  type EstadoDente,
  type Face,
  type MaterialProtese,
  type MaterialRestauracao,
  type SicroOdontoDoc,
} from "../modelo";
import { ferramenta } from "./ferramentas";
import styles from "./odonto.module.css";

export interface AcoesDoPainel {
  alternarEstado: (fdi: number, e: EstadoDente) => void;
  higido: (fdi: number) => void;
  material: (fdi: number, m: MaterialProtese | null) => void;
  restauracao: (fdi: number, f: Face, m: MaterialRestauracao | null) => void;
  carie: (fdi: number, f: Face, sim: boolean) => void;
  obs: (fdi: number, t: string) => void;
  trocarDeciduo: (fdi: number) => void;
}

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

function BotaoCopiar({ texto, rotulo, icone }: { texto: string; rotulo: string; icone: "texto" | "ficha" }) {
  const [ok, setOk] = useState(false);
  const Ic = ok ? Check : icone === "texto" ? Copy : ClipboardList;
  return (
    <button
      type="button"
      className={styles.botao}
      onClick={() =>
        void copiar(texto).then(() => {
          setOk(true);
          window.setTimeout(() => setOk(false), 1600);
        })
      }
    >
      <Ic size={14} aria-hidden /> {rotulo}
    </button>
  );
}

export function Painel({ doc, fdi, acoes, somenteLeitura }: { doc: SicroOdontoDoc; fdi: number | null; acoes: AcoesDoPainel; somenteLeitura?: boolean }) {
  const texto = useMemo(() => descreverOdontograma(doc), [doc]);
  const ficha = useMemo(() => resumoParaFicha(doc), [doc]);
  return (
    <section className={styles.painel} aria-label="Odontograma">
      {fdi != null && <PainelDente doc={doc} fdi={fdi} acoes={acoes} somenteLeitura={somenteLeitura} />}
      <div className={styles.secao}>
        <div className={styles.secaoTopo}>
          <h3 className={styles.secaoTitulo}>Texto para o laudo</h3>
          <BotaoCopiar texto={texto} rotulo="Copiar texto" icone="texto" />
        </div>
        <p className={styles.texto}>{texto}</p>
      </div>
      <div className={styles.secao}>
        <div className={styles.secaoTopo}>
          <h3 className={styles.secaoTitulo}>Ficha clínica</h3>
          <BotaoCopiar texto={textoDaFicha(ficha)} rotulo="Copiar" icone="ficha" />
        </div>
        <dl className={styles.ficha}>
          <dt>Ausências dentárias</dt>
          <dd>{ficha.ausencias.length ? ficha.ausencias.join(", ") : "—"}</dd>
          <dt>Dentição mista</dt>
          <dd>{ficha.denticaoMista ? "Sim" : "Não"}</dd>
        </dl>
        {ficha.semElementosDeInteresse ? (
          <p className={styles.fichaVazia}>Sem elementos de interesse</p>
        ) : (
          <table className={styles.tabela}>
            <caption>Elementos de interesse</caption>
            <tbody>
              {ficha.elementosDeInteresse.map((e) => (
                <tr key={e.dente}>
                  <th scope="row">{e.dente}</th>
                  <td>{e.descricao}</td>
                </tr>
              ))}
            </tbody>
          </table>
        )}
      </div>
    </section>
  );
}

function PainelDente({ doc, fdi, acoes, somenteLeitura }: { doc: SicroOdontoDoc; fdi: number; acoes: AcoesDoPainel; somenteLeitura?: boolean }) {
  const reg = doc.dentes[String(fdi)];
  const est = new Set(reg?.estados ?? []);
  const naBoca = estaNaBoca(doc, fdi);
  const comFaces = aceitaFaces(reg?.estados ?? []);
  const temMat = est.has("coroa") || est.has("pontico");
  return (
    <div className={styles.secao} data-dente={fdi}>
      <div className={styles.denteTopo}>
        <span className={styles.denteNum}>{fdi}</span>
        <span className={styles.denteNome}>{nomeDente(fdi)}</span>
      </div>
      <fieldset className={styles.acoesDente} disabled={somenteLeitura}>
        {temDeciduo(fdi) && (
          <button type="button" className={styles.botao} onClick={() => acoes.trocarDeciduo(fdi)} title={naBoca ? "Trocar pelo par na arcada" : "Pôr na arcada"}>
            <ArrowLeftRight size={14} aria-hidden /> {naBoca ? (ehDeciduo(fdi) ? "Permanente" : "Decíduo") : "Na arcada"}
          </button>
        )}
        <button type="button" className={styles.botao} onClick={() => acoes.higido(fdi)} disabled={!reg || (!reg.estados.length && !Object.keys(reg.faces).length)}>
          <Eraser size={14} aria-hidden /> Hígido
        </button>
      </fieldset>
      <fieldset className={styles.chips} disabled={somenteLeitura}>
        <legend className={styles.rotulo}>Estado</legend>
        {ESTADOS.map((e) => {
          const f = ferramenta(e);
          const Ic = f.icone;
          const on = est.has(e);
          return (
            <button key={e} type="button" className={`${styles.chip} ${on ? styles.chipOn : ""}`} aria-pressed={on} onClick={() => acoes.alternarEstado(fdi, e)} title={f.nome}>
              <Ic size={13} aria-hidden style={{ color: f.cor }} /> {f.nome.replace(" (limpa o dente)", "")}
            </button>
          );
        })}
      </fieldset>
      {temMat && (
        <label className={styles.campo}>
          <span className={styles.rotulo}>Material</span>
          <select value={reg?.material ?? ""} disabled={somenteLeitura} onChange={(e) => acoes.material(fdi, (e.target.value || null) as MaterialProtese | null)}>
            <option value="">—</option>
            {MATERIAIS_PROTESE.map((m) => (
              <option key={m} value={m}>
                {NOME_MATERIAL_PROTESE[m]}
              </option>
            ))}
          </select>
        </label>
      )}
      <fieldset className={styles.faces} disabled={somenteLeitura || !comFaces}>
        <legend className={styles.rotulo}>Faces</legend>
        {FACES.map((f) => {
          const m = reg?.faces[f];
          return (
            <div key={f} className={styles.faceLinha}>
              <span className={styles.faceNome} title={nomeFace(fdi, f)}>
                <b>{siglaFace(fdi, f)}</b> {nomeFace(fdi, f)}
              </span>
              <select aria-label={`Restauração ${nomeFace(fdi, f)}`} value={m?.restauracao ?? ""} onChange={(e) => acoes.restauracao(fdi, f, (e.target.value || null) as MaterialRestauracao | null)}>
                <option value="">—</option>
                {MATERIAIS_RESTAURACAO.map((r) => (
                  <option key={r} value={r}>
                    {NOME_MATERIAL_RESTAURACAO[r]}
                  </option>
                ))}
              </select>
              <label className={styles.carie} title="Cárie">
                <input type="checkbox" checked={!!m?.carie} onChange={(e) => acoes.carie(fdi, f, e.target.checked)} /> Cárie
              </label>
            </div>
          );
        })}
      </fieldset>
      <label className={styles.campo}>
        <span className={styles.rotulo}>Observação</span>
        <textarea rows={2} value={reg?.obs ?? ""} readOnly={somenteLeitura} onChange={(e) => acoes.obs(fdi, e.target.value)} />
      </label>
    </div>
  );
}
