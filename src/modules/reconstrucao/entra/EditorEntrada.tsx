/**
 * Editor de uma entrada: escolhe a origem (as que o modelo aceita: croqui, vídeo, biblioteca, outro cálculo,
 * informar, padrão) e, onde cabe, a incerteza ("Fixo", "Faixa", "±", "Mais provável"). Origem sem nada para
 * escolher no caso (nenhum croqui com escala, nenhuma medida de vídeo, nenhuma entrada conferida da biblioteca,
 * nenhum outro cálculo) não aparece. Sem texto de exemplo nos campos. "Aplicar" devolve a `EntradaVinculada`.
 * A medida lida (croqui, vídeo, biblioteca, outro cálculo) é a que o Rust devolve (`store.lerOrigem`): o valor lido
 * trava o centro, e a incerteza do perito vai em volta dele. Dono: T2. F4 (T10): na corda e na flecha da guinada a
 * aba "Croqui" lista só a derrapagem e lê a medida de `documento.medidaPedida`. F5 (T11): A e B dados só com
 * "Valor"; a escolha de um par na biblioteca lê as duas entradas do conjunto e "Aplicar" grava as duas; no ΔV, o
 * cálculo que o outro veículo já lê é recusado antes da leitura.
 */

import { useEffect, useRef, useState, type KeyboardEvent } from "react";
import { CircleAlert } from "lucide-react";
import type { DescricaoEntrada, Distribuicao, EntradaLida, EntradaVinculada, PedidoLeitura, TipoProcedencia, Unidade } from "@domain/reconstrucao";
import { grupoDe, medidaPedida, MODELO_DELTA_V, MODELO_ENERGIA, modeloDe } from "../documento";
import { ENTRA, mensagemDe } from "../rotulos";
import { useReconstrucaoStore } from "../store/reconstrucaoStore";
import { CampoDistribuicao } from "./CampoDistribuicao";
import {
  angulosForaDoDominio,
  centroLido,
  codigoDe,
  comLeitor,
  distribuicaoCompleta,
  entradaPadrao,
  itemQueJaLe,
  leituraGravada,
  membrosDoPar,
  origensDisponiveis,
  parceiraNaBiblioteca,
  soFixo,
} from "./entrada";
import { croquisComMedidas, type CroquiLido } from "./leitorCroqui";
import { SeletorBiblioteca, SeletorCalculo, SeletorCroqui, SeletorVideo, type ParNaLista } from "./Seletores";
import styles from "./Entra.module.css";

export interface EditorEntradaProps {
  workspacePath: string;
  descricao: DescricaoEntrada;
  atual: EntradaVinculada | null;
  // CONTRATO: F1, opcional a mais: o item da entrada em grupo (a entrada que falta num trecho não tem `atual`).
  /** Item da entrada; ausente = o de `atual`, ou 0. */
  item?: number;
  /** O valor lido de `atual` (croqui, vídeo) como o Rust formatou (`EstadoOrigem.valor_texto`). */
  textoLido?: string;
  // CONTRATO: F5 (T11), segundo argumento opcional: a outra entrada do par A/B, gravada junto (uma gravação).
  onAplicar(entrada: EntradaVinculada, par?: EntradaVinculada): void;
  onCancelar(): void;
}

interface Rascunho {
  origem: TipoProcedencia;
  lida: EntradaLida | null;
  distribuicao: Distribuicao;
  unidade: Unidade;
  fonte: string;
  /** F5: a outra entrada do par A/B lida da biblioteca junto com esta. */
  par?: EntradaVinculada | null;
}

const VAZIO: Distribuicao = { tipo: "fixo", valor: Number.NaN };

/** O rascunho de uma origem: o da entrada gravada, se é dela; senão vazio. */
function rascunhoDe(origem: TipoProcedencia, d: DescricaoEntrada, atual: EntradaVinculada | null, textoLido = ""): Rascunho {
  if (atual && atual.procedencia.tipo === origem) {
    const lida = leituraGravada(atual);
    return {
      origem,
      lida: lida && textoLido ? { ...lida, valor_texto: textoLido } : lida,
      distribuicao: atual.distribuicao,
      unidade: atual.unidade,
      fonte: atual.procedencia.tipo === "informado" ? atual.procedencia.fonte : "",
    };
  }
  return { origem, lida: null, distribuicao: VAZIO, unidade: d.unidades[0]!, fonte: "" };
}

export function EditorEntrada({ workspacePath, descricao, atual, item: itemDado, textoLido, onAplicar, onCancelar }: EditorEntradaProps) {
  const item = itemDado ?? atual?.item ?? 0;
  const biblioteca = useReconstrucaoStore((s) => s.biblioteca);
  const medidas = useReconstrucaoStore((s) => s.medidas);
  const lerOrigem = useReconstrucaoStore((s) => s.lerOrigem);
  const querCroqui = descricao.procedencias.includes("croqui");
  const modeloId = useReconstrucaoStore((s) => s.aberto?.doc.modelo_id ?? "");
  // o tipo (texto) nas dependências: o objeto de `medidaPedida` é novo a cada desenho
  const tipoPedido = medidaPedida(modeloId, descricao.chave)?.tipo ?? null;
  const pedida = tipoPedido ? { tipo: tipoPedido } : null;
  const [croquis, setCroquis] = useState<readonly CroquiLido[] | null>(querCroqui ? null : []);
  const [rascunho, setRascunho] = useState<Rascunho | null>(null);
  const [erro, setErro] = useState<string | null>(null);
  // F5: o item que já lê o cálculo escolhido ("Veículo 1"), junto do nome do erro
  const [jaLido, setJaLido] = useState<string | null>(null);
  const modelos = useReconstrucaoStore((s) => s.modelos);
  const doc = useReconstrucaoStore((s) => s.aberto?.doc ?? null);
  const modelo = doc ? modeloDe(modelos, doc) : null;
  const semIncerteza = soFixo(modeloId, descricao.chave);
  const pedido = useRef(0);
  const raiz = useRef<HTMLDivElement>(null);
  const carregando = rascunho == null && croquis == null;

  // fecho da F2: com a linha no pé da coluna o editor abria fora da vista; ao aparecer, ele rola para dentro dela
  useEffect(() => {
    if (!carregando) raiz.current?.scrollIntoView?.({ block: "nearest" });
  }, [carregando]);

  useEffect(() => {
    if (!querCroqui) return;
    let vivo = true;
    croquisComMedidas(workspacePath, tipoPedido ? { tipo: tipoPedido } : null).then(
      (l) => vivo && setCroquis(l),
      () => vivo && setCroquis([]),
    );
    return () => {
      vivo = false;
    };
  }, [workspacePath, querCroqui, tipoPedido]);

  const atualTipo = atual?.procedencia.tipo ?? null;
  const origens = origensDisponiveis(descricao, { croquis, medidas, biblioteca }, atualTipo);
  // entrada no padrão abre na primeira outra origem (quem clica nela quer trocar)
  const inicial = atualTipo && atualTipo !== "padrao" && origens.includes(atualTipo) ? atualTipo : (origens.find((o) => o !== "padrao") ?? "informado");
  const r = rascunho ?? rascunhoDe(inicial, descricao, atual, textoLido);

  const trocarOrigem = (o: TipoProcedencia) => {
    pedido.current++;
    setErro(null);
    setJaLido(null);
    setRascunho(rascunhoDe(o, descricao, atual, textoLido));
  };

  const escolher = async (p: PedidoLeitura) => {
    const meu = ++pedido.current;
    const origem = r.origem;
    setErro(null);
    setJaLido(null);
    setRascunho({ ...r, lida: null, par: null });
    // F5: no ΔV, o cálculo que o outro veículo já lê (o motor recusaria: `semente_repetida`) não se lê
    const aberto = useReconstrucaoStore.getState().aberto?.doc;
    if (p.tipo === "calculo" && aberto?.modelo_id === MODELO_DELTA_V && modelo) {
      const k = itemQueJaLe(aberto, descricao.chave, item, p.id);
      if (k != null) {
        setErro("semente_repetida");
        setJaLido(`${grupoDe(modelo, descricao.grupo ?? "")?.rotulo ?? ""} ${k + 1}`.trim());
        return;
      }
    }
    // F5: o par A/B: a outra entrada do mesmo conjunto, lida junto
    const parceira = p.tipo === "biblioteca" && modelo ? parceiraNaBiblioteca(useReconstrucaoStore.getState().biblioteca, modelo, descricao.chave, p.id) : null;
    try {
      const leitor = useReconstrucaoStore.getState().aberto?.doc.id;
      // uma leitura por vez: a store recusa a segunda enquanto a primeira corre (`ocupado`)
      const lida = await lerOrigem(workspacePath, leitor ? comLeitor(p, leitor, descricao.chave, item) : p);
      if (meu !== pedido.current) return;
      const outra = parceira ? await lerOrigem(workspacePath, { tipo: "biblioteca", id: parceira.entrada.id }) : null;
      if (meu !== pedido.current) return;
      const par: EntradaVinculada | null =
        parceira && outra ? { chave: parceira.descricao.chave, item: 0, unidade: outra.unidade, distribuicao: outra.distribuicao, procedencia: outra.procedencia } : null;
      setRascunho({ origem, lida, distribuicao: lida.distribuicao, unidade: lida.unidade, fonte: "", par });
    } catch (e) {
      if (meu === pedido.current) setErro(codigoDe(e));
    }
  };

  // objeto realçado sem medida escolhida: a leitura anterior não pode ficar na tela nem ser aplicada
  const limpar = () => {
    pedido.current++;
    setErro(null);
    setRascunho({ ...r, lida: null, distribuicao: VAZIO, par: null });
  };

  const lida = r.lida;
  const travado = centroLido(lida);
  const lendo = r.origem !== "informado" && r.origem !== "padrao";
  // incerteza do perito: no informado, e em volta de um valor lido (croqui, vídeo sem intervalo, biblioteca fixa)
  const editaIncerteza = r.origem === "informado" || (lendo && travado != null);

  const entrada: EntradaVinculada | null = (() => {
    const base = { chave: descricao.chave, item };
    if (r.origem === "padrao") return entradaPadrao(descricao, base.item);
    if (r.origem === "informado") return { ...base, unidade: r.unidade, distribuicao: r.distribuicao, procedencia: { tipo: "informado", fonte: r.fonte } };
    if (!lida) return null;
    return { ...base, unidade: lida.unidade, distribuicao: editaIncerteza ? r.distribuicao : lida.distribuicao, procedencia: lida.procedencia };
  })();
  // F3: ângulo fora do domínio (contrato-f3, (c)) não se aplica; o campo mostra o estado
  const angulo = descricao.grandeza === "angulo";
  const fora = angulo && editaIncerteza ? angulosForaDoDominio(r.distribuicao, lendo && lida ? lida.unidade : r.unidade) : [];
  const pronta = entrada != null && distribuicaoCompleta(entrada.distribuicao) && fora.length === 0;

  const tecla = (e: KeyboardEvent) => {
    if (e.key === "Escape") onCancelar();
  };

  // a origem inicial depende de haver croqui: sem esperar a leitura, a aba trocaria sob o perito
  if (carregando) return <div className={styles.editor} aria-busy="true" onKeyDown={tecla} />;

  // a escolha da entrada gravada: o seletor reabre com ela realçada (o objeto do croqui, a medida da marca de 4 rodas)
  const p = atual?.procedencia;
  // F5: a lista da biblioteca com os dois resumos do par; a do outro cálculo com o veículo que já lê cada um
  const parNaLista: ParNaLista | undefined =
    modelo && doc && membrosDoPar(modelo, biblioteca, doc).includes(descricao.chave)
      ? {
          simbolo: descricao.simbolo,
          parceira: (e) => {
            const x = parceiraNaBiblioteca(biblioteca, modelo, descricao.chave, e.id);
            if (!x) return null;
            const ordem = (c: string) => modelo.entradas.findIndex((d) => d.chave === c);
            return { entrada: x.entrada, simbolo: x.descricao.simbolo, antes: ordem(x.descricao.chave) < ordem(descricao.chave) };
          },
        }
      : undefined;
  const usados =
    modelo && doc?.modelo_id === MODELO_DELTA_V
      ? new Map(
          doc.entradas
            .filter((e) => e.chave === descricao.chave && (e.item ?? 0) !== item && e.procedencia.tipo === "calculo")
            .map((e) => [e.procedencia.tipo === "calculo" ? e.procedencia.calculo_id : "", `${grupoDe(modelo, descricao.grupo ?? "")?.rotulo ?? ""} ${(e.item ?? 0) + 1}`.trim()]),
        )
      : undefined;
  const seletor = (() => {
    switch (r.origem) {
      case "croqui":
        return <SeletorCroqui workspacePath={workspacePath} croquis={croquis} atual={p?.tipo === "croqui" ? p : null} pedida={pedida} onEscolher={escolher} onLimpar={limpar} />;
      case "video":
        return <SeletorVideo medidas={medidas} grandeza={descricao.grandeza} atual={p?.tipo === "video" ? p.id : null} onEscolher={escolher} />;
      case "biblioteca":
        return <SeletorBiblioteca biblioteca={biblioteca} grandezas={descricao.biblioteca} atual={p?.tipo === "biblioteca" ? p.entrada.id : null} onEscolher={escolher} {...(parNaLista ? { par: parNaLista } : {})} />;
      case "calculo":
        return (
          <SeletorCalculo
            medidas={medidas}
            grandeza={descricao.grandeza}
            atual={p?.tipo === "calculo" ? `${p.calculo_id}/${p.saida}/${p.item ?? 0}` : null}
            onEscolher={escolher}
            {...(usados ? { usados } : {})}
          />
        );
      default:
        return null;
    }
  })();

  return (
    <div ref={raiz} className={styles.editor} onKeyDown={tecla}>
      <div className={styles.abas} role="group">
        {origens.map((o) => (
          <button key={o} type="button" className={styles.aba} aria-pressed={o === r.origem} onClick={() => o !== r.origem && trocarOrigem(o)}>
            {ENTRA.origem[o]}
          </button>
        ))}
      </div>

      {seletor}

      {erro ? (
        <span
          className={`${styles.icone} ${styles.i_erro}`}
          role="img"
          aria-label={jaLido ? `${mensagemDe(erro)} · ${jaLido}` : mensagemDe(erro)}
          title={jaLido ? `${mensagemDe(erro)} · ${jaLido}` : mensagemDe(erro)}
        >
          <CircleAlert size={16} aria-hidden />
        </span>
      ) : null}

      {editaIncerteza ? (
        <CampoDistribuicao
          valor={r.distribuicao}
          unidade={lendo && lida ? lida.unidade : r.unidade}
          unidades={lendo && lida ? [lida.unidade] : descricao.unidades}
          travado={lendo ? travado : null}
          textoTravado={lendo ? lida?.valor_texto : undefined}
          onMudar={(distribuicao, unidade) => setRascunho({ ...r, distribuicao, unidade })}
          {...(angulo ? { fora, angulo } : {})}
          {...(semIncerteza ? { soValor: mensagemDe(modeloId === MODELO_ENERGIA ? "rigidez_sem_incerteza" : "sem_incerteza") } : {})}
        />
      ) : null}

      {r.origem === "informado" ? (
        <label className={styles.campo}>
          <span>{ENTRA.campo.fonte}</span>
          <span className={styles.caixa}>
            <input type="text" className={styles.texto} autoComplete="off" value={r.fonte} onChange={(e) => setRascunho({ ...r, fonte: e.target.value })} />
          </span>
        </label>
      ) : null}

      <div className={styles.acoes}>
        <button type="button" className={styles.botao} onClick={onCancelar}>
          {ENTRA.cancelar}
        </button>
        {r.origem === "padrao" ? (
          <button type="button" className={`${styles.botao} ${styles.primario}`} disabled={!entrada} onClick={() => entrada && onAplicar(entrada)}>
            {ENTRA.voltarAoPadrao}
          </button>
        ) : (
          <button
            type="button"
            className={`${styles.botao} ${styles.primario}`}
            disabled={!pronta}
            onClick={() => pronta && entrada && (r.par && r.origem === "biblioteca" ? onAplicar(entrada, r.par) : onAplicar(entrada))}
          >
            {ENTRA.aplicar}
          </button>
        )}
      </div>
    </div>
  );
}
