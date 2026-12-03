/** Ficha lateral: a marca selecionada (controles do desenho e medidas), a lista das marcas e o texto do laudo. */

import { useMemo, useState } from "react";
import { Check, Copy } from "lucide-react";
import {
  ACHADOS_NECROPSIA,
  ESPECTRO,
  comOutroTipo,
  descreverMedicinaLegal,
  ehOsso,
  espectro,
  familiaDaVista,
  nomeDaMarca,
  nomeDaPrancha,
  regiao as regiaoDoCatalogo,
  tipoLesao,
  tipoNaVista,
  vista as vistaDoCatalogo,
  type MarcaML,
  type SicroMedicinaDoc,
  type Valor,
} from "../modelo";
import styles from "./medicina.module.css";

export interface AcoesDoPainel {
  selecionar: (n: number | null) => void;
  apagar: (n: number) => void;
  limpar: () => void;
  /** Muda a marca n; `chave` junta os passos de um mesmo controle num desfazer só. */
  mudar: (n: number, fn: (m: MarcaML) => MarcaML, chave?: string) => void;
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

const numeroDe = (t: string): number | undefined => {
  const v = Number(t.trim().replace(",", "."));
  return t.trim() && Number.isFinite(v) && v >= 0 ? v : undefined;
};

/** Texto com [medida] e [região] destacados (CONFERIR). */
function Laudo({ texto }: { texto: string }) {
  return (
    <div className={styles.laudo}>
      {texto.split("\n\n").map((par, i) => (
        <p key={i}>
          {par.split(/(\[medida\]|\[região\])/).map((t, j) => (j % 2 ? <mark key={j}>{t}</mark> : t))}
        </p>
      ))}
    </div>
  );
}

function Controles({ m, n, acoes }: { m: MarcaML; n: number; acoes: AcoesDoPainel }) {
  const t = tipoNaVista(m.vista, m.tipo);
  const v = vistaDoCatalogo(m.vista);
  if (!t || !v) return null;
  const S = Math.min(v.largura, v.altura);
  const p = m.p;
  const pôr = (k: string, val: Valor, chave?: string) => acoes.mudar(n, (x) => ({ ...x, p: { ...x.p, [k]: val } }), chave);
  return (
    <div className={styles.controles}>
      {t.ctl.map(([k, rot, a, b, passo]) => {
        if (k === "raio_tat" && !p.tatuagem && !p.esfumacamento) return null;
        if ((k === "rx" || k === "ry") && m.pts) return null;
        if (k === "bisel" && !ehOsso(m.vista)) return null;
        if (a === "b")
          return (
            <label key={k} className={styles.chk}>
              <input type="checkbox" checked={!!p[k]} onChange={(e) => pôr(k, e.target.checked)} /> {rot}
            </label>
          );
        if (a === "s")
          return (
            <div key={k} className={styles.ctl}>
              <span>{rot}</span>
              <div className={styles.fila}>
                {(b as [string | number, string][]).map(([val, nome]) => (
                  <button key={String(val)} type="button" className={styles.chip} aria-pressed={p[k] === val} onClick={() => pôr(k, val)}>
                    {nome}
                  </button>
                ))}
              </div>
            </div>
          );
        if (a === "c") {
          const e = espectro(p.cor);
          return (
            <div key={k} className={styles.ctl}>
              <span>{rot}</span>
              <div className={styles.fila}>
                {ESPECTRO.map((x) => (
                  <button key={x.id} type="button" className={styles.sw} title={x.nome} aria-label={x.nome} aria-pressed={p.cor === x.id} style={{ background: x.cor }} onClick={() => pôr("cor", x.id)} />
                ))}
                <span className={styles.mudo}>
                  {e.nome} · {e.tempo}
                </span>
              </div>
            </div>
          );
        }
        if (a === "a")
          return (
            <label key={k} className={styles.ctl}>
              <span>{rot}</span>
              <input type="range" min={-90} max={90} step={1} value={Number(p[k] ?? 0)} onChange={(e) => pôr(k, Number(e.target.value), `${n}:${k}`)} />
            </label>
          );
        const fixo = k === "obliq" || k === "irreg" || k === "curv";
        const val = Number(p[k] ?? 0);
        const mn = fixo ? (a as number) : Math.min((a as number) * S, val * 0.5);
        const mx = fixo ? (b as number) : Math.max((b as number) * S, val);
        const st = fixo ? (passo ?? 0.01) : Math.max(0.1, (mx - mn) / 200);
        return (
          <label key={k} className={styles.ctl}>
            <span>{rot}</span>
            <input
              type="range"
              min={mn}
              max={mx}
              step={st}
              value={val}
              onChange={(e) => {
                const x = Number(e.target.value);
                acoes.mudar(
                  n,
                  (q) => {
                    const np = { ...q.p, [k]: x };
                    if (k === "d" && q.tipo === "faf_entrada" && (np.raio_tat as number) < x * 1.5) np.raio_tat = x * 3.4;
                    return { ...q, p: np };
                  },
                  `${n}:${k}`,
                );
              }}
            />
          </label>
        );
      })}
      <label className={styles.ctl}>
        <span>Rotação</span>
        <input type="range" min={-180} max={180} step={1} value={Math.round((((m.rot + 540) % 360) + 360) % 360 - 180)} onChange={(e) => acoes.mudar(n, (q) => ({ ...q, rot: Number(e.target.value) }), `${n}:rot`)} />
      </label>
      <div className={styles.sep} />
      <span className={styles.rotulo}>Medidas para o laudo</span>
      <div className={styles.medidas}>
        {t.med.map(([k, rot]) => (
          <Medida key={`${n}-${k}`} rotulo={rot} valor={m.med[k as "a" | "b"]} aoMudar={(v) => acoes.mudar(n, (q) => {
            const med = { ...q.med };
            if (v === undefined) delete med[k as "a" | "b"];
            else med[k as "a" | "b"] = v;
            return { ...q, med };
          }, `${n}:med${k}`)} />
        ))}
      </div>
    </div>
  );
}

/** Campo numérico que aceita vírgula e não briga com o que se digita. */
function Medida({ rotulo, valor, aoMudar }: { rotulo: string; valor: number | undefined; aoMudar: (v: number | undefined) => void }) {
  const [txt, setTxt] = useState(valor === undefined ? "" : String(valor).replace(".", ","));
  return (
    <label className={styles.medida}>
      {rotulo}
      <input
        inputMode="decimal"
        value={txt}
        onChange={(e) => {
          setTxt(e.target.value);
          aoMudar(numeroDe(e.target.value));
        }}
      />
    </label>
  );
}

function Obs({ valor, aoMudar }: { valor: string; aoMudar: (t: string) => void }) {
  return (
    <label className={styles.campo}>
      <span className={styles.rotulo}>Observação</span>
      <textarea rows={2} value={valor} onChange={(e) => aoMudar(e.target.value)} />
    </label>
  );
}

function Selecionada({ doc, n, acoes }: { doc: SicroMedicinaDoc; n: number; acoes: AcoesDoPainel }) {
  const m = doc.marcas[n - 1];
  // Medida em texto só nos documentos que já a têm (antes das medidas em cm).
  const [comTexto] = useState(!!m?.medida);
  if (!m) return null;
  const f = familiaDaVista(m.vista);
  const ri = regiaoDoCatalogo(m.vista, m.regiao);
  const ini = regiaoDoCatalogo(m.vista, m.reg_ini);
  const fim = regiaoDoCatalogo(m.vista, m.reg_fim);
  return (
    <div className={styles.secao}>
      <div className={styles.secaoTopo}>
        <h3 className={styles.titulo}>
          Marca {n} · {f === "externo" ? (tipoLesao(m.tipo)?.nome ?? "") : nomeDaMarca(m)}
        </h3>
        <button type="button" className={`${styles.botao} ${styles.perigo}`} onClick={() => acoes.apagar(n)}>
          Apagar
        </button>
      </div>
      <div className={styles.reg}>
        {ini && fim && ini.id !== fim.id ? `${ini.nome} → ${fim.nome}` : (ri?.nome ?? "Fora das regiões")}
      </div>
      {f === "necropsia" && (
        <label className={styles.campo}>
          <span className={styles.rotulo}>Achado</span>
          <select value={m.tipo} onChange={(e) => acoes.mudar(n, (q) => comOutroTipo(q, e.target.value))}>
            {ACHADOS_NECROPSIA.map((t) => (
              <option key={t.id} value={t.id}>
                {t.nome}
              </option>
            ))}
          </select>
        </label>
      )}
      <Controles m={m} n={n} acoes={acoes} />
      {f === "necropsia" && comTexto && (
        <label className={styles.campo}>
          <span className={styles.rotulo}>Medida (texto)</span>
          <input value={m.medida ?? ""} onChange={(e) => acoes.mudar(n, (q) => ({ ...q, medida: e.target.value.slice(0, 80) || undefined }), `${n}:medida`)} />
        </label>
      )}
      <Obs valor={m.obs ?? ""} aoMudar={(t) => acoes.mudar(n, (q) => ({ ...q, obs: t.slice(0, 500) || undefined }), `${n}:obs`)} />
    </div>
  );
}

export function Painel({ doc, sel, acoes }: { doc: SicroMedicinaDoc; sel: number | null; acoes: AcoesDoPainel }) {
  const texto = useMemo(() => descreverMedicinaLegal(doc), [doc]);
  const [copiado, setCopiado] = useState(false);
  return (
    <section className={styles.painel} aria-label="Ficha">
      {sel != null && doc.marcas[sel - 1] && <Selecionada key={sel} doc={doc} n={sel} acoes={acoes} />}

      <div className={styles.secao}>
        <div className={styles.secaoTopo}>
          <h3 className={styles.titulo}>Lesões marcadas</h3>
          {doc.marcas.length > 0 && (
            <button type="button" className={styles.botao} onClick={acoes.limpar}>
              Limpar
            </button>
          )}
        </div>
        {doc.marcas.length === 0 ? (
          <p className={styles.vazio}>Nenhuma marca.</p>
        ) : (
          <ul className={styles.lista}>
            {doc.marcas.map((m, i) => {
              const n = i + 1;
              const v = vistaDoCatalogo(m.vista);
              const ri = regiaoDoCatalogo(m.vista, m.regiao);
              return (
                <li key={i} className={styles.item} aria-selected={sel === n} onClick={() => acoes.selecionar(sel === n ? null : n)}>
                  <span className={styles.num} data-f={v?.familia}>
                    {n}
                  </span>
                  <span className={styles.itemTexto}>
                    {m.tipo === "outro" && m.obs ? m.obs.charAt(0).toUpperCase() + m.obs.slice(1) : nomeDaMarca(m)}
                    <small>
                      {ri?.nome ?? "—"} · {v ? `${nomeDaPrancha(v.prancha)}${v.familia === "externo" ? `, ${v.titulo.toLowerCase()}` : ""}` : m.vista}
                    </small>
                  </span>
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
                </li>
              );
            })}
          </ul>
        )}
      </div>

      <div className={styles.secao}>
        <div className={styles.secaoTopo}>
          <h3 className={styles.titulo}>Texto para o laudo</h3>
          <button
            type="button"
            className={`${styles.botao} ${styles.primario}`}
            onClick={() =>
              void copiar(texto).then(() => {
                setCopiado(true);
                window.setTimeout(() => setCopiado(false), 1600);
              })
            }
          >
            {copiado ? <Check size={14} aria-hidden /> : <Copy size={14} aria-hidden />} {copiado ? "Copiado" : "Copiar texto"}
          </button>
        </div>
        <Laudo texto={texto} />
      </div>
    </section>
  );
}
