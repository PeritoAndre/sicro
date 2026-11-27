/**
 * Listas de onde uma entrada pode vir: objetos medidos de um croqui com escala, medidas do vídeo, entradas da
 * biblioteca (as `nao_conferida` não aparecem) e saídas de outros cálculos. Cada escolha devolve o
 * `PedidoLeitura`; quem lê é o Rust (`store.lerOrigem`). F1: a biblioteca mostra a faixa (resumo do Rust) ao lado do
 * rótulo; fecho F1: a condição da fonte na linha de baixo de cada item (fora
 * do botão: o nome acessível dele fica o da F0) e a observação do item escolhido abaixo da lista. Dono:
 * T2; F1: T4. F2 (O1, P3): a condição descreve o botão (`aria-describedby`), a observação é anunciada
 * (`aria-live`), e lista e observação rolam em alturas fixas (`Seletores.module.css`).
 */

import { useEffect, useId, useState } from "react";
import { commands } from "@core/commands";
import { ENTRE_EIXOS_PADRAO_M, type Biblioteca, type EntradaBiblioteca, type Grandeza, type LeituraCroqui, type MedidaCroqui, type MedidasDisponiveis, type PedidoLeitura } from "@domain/reconstrucao";
import { ENTRA, UNIDADE } from "../rotulos";
import { CampoValor } from "./CampoValor";
import { bibliotecaPara, calculosPara, videosPara } from "./entrada";
import { croquisComMedidas, type CroquiLido, type MedidaPedida } from "./leitorCroqui";
import styles from "./Entra.module.css";
// folha do P3 (contrato-f2, (o) P3-1): rolagem e rodapé fixo do seletor da biblioteca
import sel from "./Seletores.module.css";

export interface SeletorProps {
  onEscolher(pedido: PedidoLeitura): void;
  /** A escolha anterior deixou de valer e ainda não há outra (marca de 4 rodas tocada, medida por escolher). */
  onLimpar?(): void;
}

/**
 * Lista as medidas de `medidasDoCroqui`. Marca de 4 rodas (`marcas === 4`): oferece "Traçado" e "Descontado o
 * entre-eixos" (`ENTRA.medidaCroqui`), com o campo "Entre-eixos" (`ENTRA.entreEixos`, em metros, nascendo em
 * `ENTRE_EIXOS_PADRAO_M` com `padrao: true`; editado vira `padrao: false`). Nas demais medidas, só o traçado.
 * O pedido leva sempre o traçado inteiro em `pontos` e a escolha em `medida`.
 */
export interface SeletorCroquiProps extends SeletorProps {
  workspacePath: string;
  // CONTRATO: prop opcional a mais (relatada ao integrador).
  /** Croquis já lidos (o editor lê uma vez para saber se há o que oferecer); ausente = o seletor lê. */
  croquis?: readonly CroquiLido[] | null;
  /** A escolha da entrada gravada (objeto e medida da cópia): o seletor reabre com ela realçada, sem ler de novo. */
  atual?: Pick<LeituraCroqui, "croqui_id" | "objeto_id" | "medida"> | null;
  // CONTRATO: F4 (T10), opcional a mais.
  /** A medida que a entrada pede (`documento.medidaPedida`): só a derrapagem, lida com ela. */
  pedida?: MedidaPedida | null;
}

const chaveDe = (l: Pick<LeituraCroqui, "croqui_id" | "objeto_id">) => `${l.croqui_id}/${l.objeto_id}`;

export function SeletorCroqui({ workspacePath, onEscolher, onLimpar, croquis: dados, atual, pedida = null }: SeletorCroquiProps) {
  const [lidos, setLidos] = useState<readonly CroquiLido[] | null>(dados ?? null);
  const [escolhido, setEscolhido] = useState<string | null>(atual ? chaveDe(atual) : null);
  const [medida, setMedida] = useState<MedidaCroqui | null>(atual?.medida ?? null);
  // o tipo, não o objeto: `medidaPedida` devolve um objeto novo a cada desenho
  const tipoPedido = pedida?.tipo ?? null;

  useEffect(() => {
    if (dados !== undefined) {
      setLidos(dados);
      return;
    }
    let vivo = true;
    croquisComMedidas(workspacePath, tipoPedido ? { tipo: tipoPedido } : null).then(
      (l) => vivo && setLidos(l),
      () => vivo && setLidos([]),
    );
    return () => {
      vivo = false;
    };
  }, [workspacePath, dados, tipoPedido]);

  const pedir = (l: LeituraCroqui, m: MedidaCroqui) => {
    setMedida(m);
    onEscolher({ tipo: "croqui", ...l, medida: m });
  };

  const tocar = (l: LeituraCroqui) => {
    setEscolhido(chaveDe(l));
    setMedida(null);
    // só a marca de 4 rodas tem as duas medidas: o perito escolhe antes de ler, e a leitura de outro objeto sai da tela
    if (l.marcas !== 4) pedir(l, pedida ?? { tipo: "tracado" });
    else onLimpar?.();
  };

  return (
    <div className={styles.opcoes}>
      {(lidos ?? []).map(({ croqui, medidas }) => (
        <div key={croqui.id} className={styles.opcoes}>
          <span className={styles.grupo} data-dado>
            {croqui.title}
          </span>
          <ul className={styles.opcoes}>
            {medidas.map(({ leitura, resumo }) => {
              const aqui = escolhido === chaveDe(leitura);
              return (
                <li key={leitura.objeto_id}>
                  <button type="button" className={styles.opcao} aria-pressed={aqui} onClick={() => tocar(leitura)}>
                    <span data-dado>{resumo}</span>
                  </button>
                  {aqui && leitura.marcas === 4 ? <Medidas4 leitura={leitura} medida={medida} onPedir={pedir} /> : null}
                </li>
              );
            })}
          </ul>
        </div>
      ))}
    </div>
  );
}

/** As duas medidas da marca de 4 rodas e o entre-eixos do desconto. */
function Medidas4({ leitura, medida, onPedir }: { leitura: LeituraCroqui; medida: MedidaCroqui | null; onPedir(l: LeituraCroqui, m: MedidaCroqui): void }) {
  const nome = `medida-${leitura.croqui_id}-${leitura.objeto_id}`;
  const descontado = medida?.tipo === "descontado" ? medida : null;
  return (
    <div className={styles.medidas4} role="radiogroup">
      <label className={styles.radio}>
        <input type="radio" name={nome} checked={medida?.tipo === "tracado"} onChange={() => onPedir(leitura, { tipo: "tracado" })} />
        {ENTRA.medidaCroqui.tracado}
      </label>
      <label className={styles.radio}>
        <input
          type="radio"
          name={nome}
          checked={descontado != null}
          onChange={() => onPedir(leitura, { tipo: "descontado", entre_eixos_m: ENTRE_EIXOS_PADRAO_M, padrao: true })}
        />
        {ENTRA.medidaCroqui.descontado}
      </label>
      {descontado ? (
        <div className={styles.campos}>
          <CampoValor
            rotulo={ENTRA.entreEixos}
            valor={descontado.entre_eixos_m}
            unidade={UNIDADE.m}
            onChange={(v) => v != null && onPedir(leitura, { tipo: "descontado", entre_eixos_m: v, padrao: false })}
          />
        </div>
      ) : null}
    </div>
  );
}

export interface SeletorVideoProps extends SeletorProps {
  medidas: MedidasDisponiveis | null;
  /** `velocidade` lista as velocidades; `comprimento`, as distâncias. */
  grandeza: Grandeza;
  /** Id da medida da entrada gravada: reabre realçada. */
  atual?: string | null;
}

export function SeletorVideo({ medidas, grandeza, onEscolher, atual }: SeletorVideoProps) {
  const [escolhido, setEscolhido] = useState<string | null>(atual ?? null);
  return (
    <ul className={styles.opcoes}>
      {videosPara(medidas, grandeza).map((v) => (
        <li key={`${v.medida}/${v.id}`}>
          <button
            type="button"
            className={styles.opcao}
            aria-pressed={escolhido === v.id}
            onClick={() => {
              setEscolhido(v.id);
              onEscolher({ tipo: v.medida === "velocidade" ? "video_velocidade" : "video_distancia", id: v.id });
            }}
          >
            <span data-dado>{v.rotulo}</span>
            <small data-dado>{v.resumo}</small>
          </button>
        </li>
      ))}
    </ul>
  );
}

export interface SeletorBibliotecaProps extends SeletorProps {
  biblioteca: Biblioteca | null;
  /** Grandezas da biblioteca que abastecem a entrada (`DescricaoEntrada.biblioteca`). */
  grandezas: readonly string[];
  /** Id da entrada da biblioteca gravada: reabre realçada. */
  atual?: string | null;
  // CONTRATO: F5 (T11), opcional a mais; ausente, a lista é a de antes.
  /** O par A/B: os dois resumos do item, na ordem do modelo ("A 259,4 lb/in · B 43,2 lb/in²"). */
  par?: ParNaLista;
}

/** Os símbolos e a outra entrada do par de cada item da lista. */
export interface ParNaLista {
  simbolo: string;
  /** A outra entrada do mesmo conjunto, o símbolo dela e se vem antes deste item na ordem do modelo. */
  parceira(e: EntradaBiblioteca): { entrada: EntradaBiblioteca; simbolo: string; antes: boolean } | null;
}

/** "A 259,4 lb/in · B 43,2 lb/in²": os dois resumos do Rust, na ordem do modelo; falta um, nada. */
export function resumoDoPar(par: ParNaLista, e: EntradaBiblioteca, resumos: ReadonlyMap<string, string>): string {
  const p = par.parceira(e);
  const meu = resumos.get(e.id);
  const outro = p ? resumos.get(p.entrada.id) : undefined;
  if (!p || !meu || !outro) return "";
  const a = `${par.simbolo} ${meu}`;
  const b = `${p.simbolo} ${outro}`;
  return p.antes ? `${b} · ${a}` : `${a} · ${b}`;
}

/** F1: a faixa de cada entrada da biblioteca, no texto do Rust; lida uma vez por montagem. Falha = sem o texto. */
function useResumosBiblioteca(): ReadonlyMap<string, string> {
  const [resumos, setResumos] = useState<ReadonlyMap<string, string>>(new Map());
  useEffect(() => {
    let vivo = true;
    Promise.resolve()
      .then(() => commands.reconstrucaoResumosBiblioteca())
      .then(
        (l) => vivo && setResumos(new Map(l.map((r) => [r.id, r.texto]))),
        () => {},
      );
    return () => {
      vivo = false;
    };
  }, []);
  return resumos;
}

export function SeletorBiblioteca({ biblioteca, grandezas, onEscolher, atual, par }: SeletorBibliotecaProps) {
  const [escolhido, setEscolhido] = useState<string | null>(atual ?? null);
  const resumos = useResumosBiblioteca();
  const lista = bibliotecaPara(biblioteca, grandezas);
  const base = useId();
  // fecho F1: a observação da fonte, inteira, do item escolhido
  const observacao = lista.find((e) => e.id === escolhido)?.observacao.trim() ?? "";
  return (
    <div className={sel.blocoBiblioteca}>
    <div className={sel.rolaLista} data-rolagem="lista">
    <ul className={`${styles.opcoes} ${sel.itensBiblioteca}`}>
      {lista.map((e, i) => (
        <li key={e.id}>
          <button
            type="button"
            className={styles.opcao}
            aria-pressed={escolhido === e.id}
            aria-describedby={e.condicao.length > 0 ? `${base}-condicao-${i}` : undefined}
            onClick={() => {
              setEscolhido(e.id);
              onEscolher({ tipo: "biblioteca", id: e.id });
            }}
          >
            <span className={styles.opcaoTopo}>
              <span data-dado>{e.rotulo}</span>
              {par ? (
                resumoDoPar(par, e, resumos) ? (
                  <span className={styles.opcaoFaixa} data-dado data-par="">
                    {resumoDoPar(par, e, resumos)}
                  </span>
                ) : null
              ) : resumos.get(e.id) ? (
                <span className={styles.opcaoFaixa} data-dado>
                  {resumos.get(e.id)}
                </span>
              ) : null}
            </span>
            <small data-dado>{`${e.fonte.autores}, ${e.fonte.ano}`}</small>
          </button>
          {e.condicao.length > 0 ? (
            <small id={`${base}-condicao-${i}`} className={styles.opcaoCondicao} data-dado data-condicao>
              {e.condicao.map((c) => c.valor).join("; ")}
            </small>
          ) : null}
        </li>
      ))}
    </ul>
    </div>
    {/* a região viva fica montada: o leitor de tela anuncia a observação quando ela entra ou muda */}
    <div aria-live="polite" data-rolagem="observacao">
      {observacao ? (
        // focável: a observação longa rola pelo teclado
        <p className={`${styles.observacaoBiblioteca} ${sel.rolaObservacao}`} tabIndex={0} data-dado data-observacao>
          {observacao}
        </p>
      ) : null}
    </div>
    </div>
  );
}

export interface SeletorCalculoProps extends SeletorProps {
  medidas: MedidasDisponiveis | null;
  grandeza: Grandeza;
  /** "<cálculo>/<saída>/<item>" da entrada gravada: reabre realçada. */
  atual?: string | null;
  // CONTRATO: F5 (T11), opcional a mais; ausente, a lista é a de antes.
  /** Cálculos já lidos por outro item do mesmo grupo (o ΔV): id → "Veículo 1", à vista no item. */
  usados?: ReadonlyMap<string, string>;
}

export function SeletorCalculo({ medidas, grandeza, onEscolher, atual, usados }: SeletorCalculoProps) {
  const [escolhido, setEscolhido] = useState<string | null>(atual ?? null);
  return (
    <ul className={styles.opcoes}>
      {calculosPara(medidas, grandeza).map((c) => {
        const k = `${c.calculo_id}/${c.saida}/${c.item ?? 0}`;
        return (
          <li key={k}>
            <button
              type="button"
              className={styles.opcao}
              aria-pressed={escolhido === k}
              onClick={() => {
                setEscolhido(k);
                onEscolher({ tipo: "calculo", id: c.calculo_id, saida: c.saida, ...(c.item == null ? {} : { item: c.item }) });
              }}
            >
              <span data-dado>{`${c.titulo} · ${c.rotulo}`}</span>
              <small data-dado>{c.resumo}</small>
              {usados?.get(c.calculo_id) ? (
                <small data-dado data-usado="">
                  {usados.get(c.calculo_id)}
                </small>
              ) : null}
            </button>
          </li>
        );
      })}
    </ul>
  );
}
