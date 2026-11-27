/**
 * "O que entra": uma linha por entrada do modelo, com o valor, a faixa e o chip de procedência; entrada que falta
 * mostra "Escolher". Lê o cálculo aberto da store. Um clique abre o editor da entrada logo abaixo dela.
 * "Ler de novo": lê a mesma origem como está agora (o croqui com a mesma medida da cópia) e grava; objeto que
 * sumiu do croqui marca a linha "Origem não encontrada"; croqui que não se lê ou não se mede e erro do Rust marcam
 * a linha com o erro; nos dois casos a entrada
 * fica como está. Recusa da leitura de outro cálculo leva o título dele ("<mensagem> · <título>").
 * F1: o grupo repetível (trechos) vira um bloco no lugar da primeira entrada dele (`BlocoGrupo`); o estado de cada
 * linha é pela chave e pelo item ("<chave>:<item>"). F3: grupo fixo (os veículos) com o rodapé do editor fixo.
 * F5: o par A/B da biblioteca grava as duas entradas numa gravação (`definirItens`) e o estado do par vai às
 * linhas dos membros. Dono: T2; F1: T4; F3: T8; F5: T11.
 */

import { useEffect, useState, type ReactNode } from "react";
import { toSicroError } from "@core/errors";
import type { DescricaoEntrada, EntradaVinculada, PedidoLeitura } from "@domain/reconstrucao";
import { comEntrada, entradaDe, grupoDe, modeloDe, resumoDaEntrada, situacaoDaOrigem, textoLidoDaOrigem } from "../documento";
import { ENTRA, mensagemDe } from "../rotulos";
import { useReconstrucaoStore } from "../store/reconstrucaoStore";
import { EditorEntrada } from "./EditorEntrada";
import { BlocoGrupo } from "./BlocoGrupo";
import { aplicarReleitura, codigoDe, comLeitor, estadoDoPar, membrosDoPar, pedidoDeReleitura, saidaDaOrigem } from "./entrada";
import { lerCroqui, releituraOuMotivo } from "./leitorCroqui";
import { LinhaEntrada } from "./LinhaEntrada";
import styles from "./Entra.module.css";
import veiculos from "./Veiculos.module.css";

export interface PainelEntradasProps {
  workspacePath: string;
}

/** Chave de estado de uma linha: a entrada e o item. */
const chaveDe = (chave: string, item = 0) => `${chave}:${item}`;

/**
 * Resultado do "Ler de novo" do croqui antes do Rust: o pedido; `ausente` (croqui ou objeto apagado); ou
 * `invalida` (o croqui existe e não se lê ou não se mede: arquivo ilegível, sem escala, marca que mudou).
 */
async function pedidoDoCroqui(workspacePath: string, e: EntradaVinculada): Promise<PedidoLeitura | "ausente" | "invalida"> {
  const p = e.procedencia;
  if (p.tipo !== "croqui") return "ausente";
  let doc;
  try {
    doc = await lerCroqui(workspacePath, p.croqui_id);
  } catch (err) {
    // o Rust diz "not found" quando a linha do croqui sumiu; o resto é arquivo que não se lê
    return /not found/i.test(toSicroError(err).message) ? "ausente" : "invalida";
  }
  const r = releituraOuMotivo(p.croqui_id, doc, p.objeto_id, p.medida);
  return typeof r === "string" ? r : { tipo: "croqui", ...r };
}

export function PainelEntradas({ workspacePath }: PainelEntradasProps) {
  const aberto = useReconstrucaoStore((s) => s.aberto);
  const modelos = useReconstrucaoStore((s) => s.modelos);
  const lerOrigem = useReconstrucaoStore((s) => s.lerOrigem);
  const definirEntrada = useReconstrucaoStore((s) => s.definirEntrada);
  const definirItens = useReconstrucaoStore((s) => s.definirItens);
  const biblioteca = useReconstrucaoStore((s) => s.biblioteca);
  const [editando, setEditando] = useState<string | null>(null);
  const [ausentes, setAusentes] = useState<ReadonlySet<string>>(new Set());
  const [erros, setErros] = useState<Readonly<Record<string, string>>>({});
  const [lendo, setLendo] = useState<string | null>(null);
  const id = aberto?.doc.id ?? null;

  // outro cálculo aberto: nada do anterior fica na tela
  useEffect(() => {
    setEditando(null);
    setAusentes(new Set());
    setErros({});
  }, [id]);

  const modelo = aberto ? modeloDe(modelos, aberto.doc) : null;
  if (!aberto || !modelo) return null;
  const doc = aberto.doc;

  /** `erro` = o texto do ícone (já com a mensagem do código). */
  const marcar = (chave: string, erro: string | null, ausente = false) => {
    setErros((x) => {
      const n = { ...x };
      if (erro) n[chave] = erro;
      else delete n[chave];
      return n;
    });
    setAusentes((x) => {
      const n = new Set(x);
      if (ausente) n.add(chave);
      else n.delete(chave);
      return n;
    });
  };

  const aplicar = async (e: EntradaVinculada, par?: EntradaVinculada) => {
    const k = chaveDe(e.chave, e.item ?? 0);
    try {
      // F5: o par A/B numa gravação só (as duas entradas, sobre o documento aberto na hora de gravar)
      if (par) await definirItens(workspacePath, (m, d) => ({ entradas: comEntrada(m, comEntrada(m, d.entradas, e), par), ciencias: d.ciencias ?? [], config: d.config }));
      else await definirEntrada(workspacePath, e);
      marcar(k, null);
      setEditando(null);
    } catch (err) {
      const c = codigoDe(err);
      if (c) marcar(k, mensagemDe(c));
    }
  };

  const lerDeNovo = async (e: EntradaVinculada) => {
    const k = chaveDe(e.chave, e.item ?? 0);
    const p = e.procedencia;
    let lendoOrigem = false;
    // a leitura do croqui corre fora da store: um trecho tirado ou movido nesse meio põe outra entrada neste item
    const ainda = () => {
      const agora = useReconstrucaoStore.getState().aberto?.doc;
      const x = agora?.id === doc.id ? entradaDe(agora, e.chave, e.item ?? 0) : null;
      return x != null && JSON.stringify(x) === JSON.stringify(e);
    };
    setLendo(k);
    try {
      const pedido = p.tipo === "croqui" ? await pedidoDoCroqui(workspacePath, e) : pedidoDeReleitura(e);
      if (!ainda()) return;
      if (pedido === "ausente") {
        marcar(k, null, true);
        return;
      }
      if (pedido === "invalida") {
        marcar(k, mensagemDe("origem_invalida"));
        return;
      }
      if (!pedido) return;
      lendoOrigem = true;
      const lida = await lerOrigem(workspacePath, comLeitor(pedido, doc.id, e.chave, e.item ?? 0));
      lendoOrigem = false;
      if (!ainda()) return;
      await definirEntrada(workspacePath, aplicarReleitura(e, lida));
      marcar(k, null);
    } catch (err) {
      const c = codigoDe(err);
      // recusa por pendência na origem (contrato-f1 (h)): o título do cálculo de origem, como dado da cópia
      if (c && ainda()) marcar(k, lendoOrigem && p.tipo === "calculo" && c === "ciencia" ? `${mensagemDe(c)} · ${p.titulo}` : mensagemDe(c));
    } finally {
      setLendo(null);
    }
  };

  /** Os itens do grupo vão mudar de número: editor, erros e "não encontrada" das linhas do grupo saem. */
  const limparGrupo = (grupo: string) => {
    const doGrupo = (k: string) => modelo.entradas.some((d) => d.grupo === grupo && k.startsWith(`${d.chave}:`));
    if (editando && doGrupo(editando)) setEditando(null);
    setErros((x) => Object.fromEntries(Object.entries(x).filter(([k]) => !doGrupo(k))));
    setAusentes((x) => new Set([...x].filter((k) => !doGrupo(k))));
  };

  // F3: no modelo de blocos fixos (os veículos) "Cancelar"/"Aplicar" grudam no fim da coluna; os outros, como estão
  const fixo = modelo.grupos.some((g) => g.min === g.max);
  const rodapeFixo = (editor: ReactNode) => (fixo ? <div className={veiculos.rodapeFixo}>{editor}</div> : editor);

  // F5: o par A/B à vista nas linhas dos membros
  const par = estadoDoPar(modelo, biblioteca, doc);
  const membros = par ? membrosDoPar(modelo, biblioteca, doc) : [];

  const linha = (d: DescricaoEntrada, item: number): ReactNode => {
    const k = chaveDe(d.chave, item);
    const entrada = entradaDe(doc, d.chave, item);
    const aberta = editando === k;
    const textoLido = textoLidoDaOrigem(aberto.origens, d.chave, item);
    return (
      <li key={k} className={styles.item}>
        <LinhaEntrada
          descricao={d}
          entrada={entrada}
          item={d.grupo ? item : undefined}
          saidaDaOrigem={saidaDaOrigem(modelos, entrada)}
          resumo={resumoDaEntrada(doc, d.chave, item)}
          origem={ausentes.has(k) ? "ausente" : situacaoDaOrigem(aberto.origens, d.chave, item)}
          textoLido={textoLido}
          avisos={aberto.avisos.filter((a) => a.chave === d.chave && (a.item ?? 0) === item)}
          erro={erros[k] ?? null}
          aberta={aberta}
          ocupada={lendo === k}
          onEditar={() => setEditando(aberta ? null : k)}
          onLerDeNovo={() => entrada && void lerDeNovo(entrada)}
          {...(par && membros.includes(d.chave) ? { par } : {})}
        />
        {aberta ? rodapeFixo(
          <EditorEntrada
            workspacePath={workspacePath}
            descricao={d}
            item={item}
            atual={entrada}
            textoLido={textoLido}
            onAplicar={(e, p) => void aplicar(e, p)}
            onCancelar={() => setEditando(null)}
          />,
        ) : null}
      </li>
    );
  };

  // o bloco do grupo fica no lugar da primeira entrada dele
  const blocos: ReactNode[] = [];
  const grupos = new Set<string>();
  for (const d of modelo.entradas) {
    if (!d.grupo) {
      blocos.push(linha(d, 0));
      continue;
    }
    const g = grupoDe(modelo, d.grupo);
    if (!g || grupos.has(g.chave)) continue;
    grupos.add(g.chave);
    blocos.push(
      <li key={`grupo:${g.chave}`} className={styles.item}>
        <BlocoGrupo workspacePath={workspacePath} modelo={modelo} doc={doc} grupo={g} linha={linha} onMudar={() => limparGrupo(g.chave)} />
      </li>,
    );
  }

  return (
    <section className={styles.painel} aria-label={ENTRA.titulo}>
      <h3 className={styles.cabecalho}>{ENTRA.titulo}</h3>
      <ul className={styles.lista}>{blocos}</ul>
    </section>
  );
}
