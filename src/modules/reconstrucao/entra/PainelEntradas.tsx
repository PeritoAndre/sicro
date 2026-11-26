/**
 * "O que entra": uma linha por entrada do modelo, com o valor, a faixa e o chip de procedência; entrada que falta
 * mostra "Escolher". Lê o cálculo aberto da store. Um clique abre o editor da entrada logo abaixo dela.
 * "Ler de novo": lê a mesma origem como está agora (o croqui com a mesma medida da cópia) e grava; objeto que
 * sumiu do croqui marca a linha "Origem não encontrada"; croqui que não se lê ou não se mede e erro do Rust marcam
 * a linha com o erro; nos dois casos a entrada
 * fica como está. Dono: T2.
 */

import { useEffect, useState } from "react";
import { toSicroError } from "@core/errors";
import type { EntradaVinculada, PedidoLeitura } from "@domain/reconstrucao";
import { entradaDe, modeloDe, resumoDaEntrada, situacaoDaOrigem, textoLidoDaOrigem } from "../documento";
import { ENTRA, mensagemDe } from "../rotulos";
import { useReconstrucaoStore } from "../store/reconstrucaoStore";
import { EditorEntrada } from "./EditorEntrada";
import { aplicarReleitura, codigoDe, comLeitor, pedidoDeReleitura } from "./entrada";
import { lerCroqui, releituraOuMotivo } from "./leitorCroqui";
import { LinhaEntrada } from "./LinhaEntrada";
import styles from "./Entra.module.css";

export interface PainelEntradasProps {
  workspacePath: string;
}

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

  const marcar = (chave: string, codigo: string | null, ausente = false) => {
    setErros((x) => {
      const n = { ...x };
      if (codigo) n[chave] = mensagemDe(codigo);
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

  const aplicar = async (e: EntradaVinculada) => {
    try {
      await definirEntrada(workspacePath, e);
      marcar(e.chave, null);
      setEditando(null);
    } catch (err) {
      const c = codigoDe(err);
      if (c) marcar(e.chave, c);
    }
  };

  const lerDeNovo = async (e: EntradaVinculada) => {
    setLendo(e.chave);
    try {
      const pedido = e.procedencia.tipo === "croqui" ? await pedidoDoCroqui(workspacePath, e) : pedidoDeReleitura(e);
      if (pedido === "ausente") {
        marcar(e.chave, null, true);
        return;
      }
      if (pedido === "invalida") {
        marcar(e.chave, "origem_invalida");
        return;
      }
      if (!pedido) return;
      const lida = await lerOrigem(workspacePath, comLeitor(pedido, doc.id, e.chave, e.item ?? 0));
      await definirEntrada(workspacePath, aplicarReleitura(e, lida));
      marcar(e.chave, null);
    } catch (err) {
      const c = codigoDe(err);
      if (c) marcar(e.chave, c);
    } finally {
      setLendo(null);
    }
  };

  return (
    <section className={styles.painel} aria-label={ENTRA.titulo}>
      <h3 className={styles.cabecalho}>{ENTRA.titulo}</h3>
      <ul className={styles.lista}>
        {modelo.entradas.map((d) => {
          const entrada = entradaDe(doc, d.chave);
          const aberta = editando === d.chave;
          const textoLido = textoLidoDaOrigem(aberto.origens, d.chave);
          return (
            <li key={d.chave} className={styles.item}>
              <LinhaEntrada
                descricao={d}
                entrada={entrada}
                resumo={resumoDaEntrada(doc, d.chave)}
                origem={ausentes.has(d.chave) ? "ausente" : situacaoDaOrigem(aberto.origens, d.chave)}
                textoLido={textoLido}
                avisos={aberto.avisos.filter((a) => a.chave === d.chave && (a.item ?? 0) === 0)}
                erro={erros[d.chave] ?? null}
                aberta={aberta}
                ocupada={lendo === d.chave}
                onEditar={() => setEditando(aberta ? null : d.chave)}
                onLerDeNovo={() => entrada && void lerDeNovo(entrada)}
              />
              {aberta ? (
                <EditorEntrada
                  workspacePath={workspacePath}
                  descricao={d}
                  atual={entrada}
                  textoLido={textoLido}
                  onAplicar={(e) => void aplicar(e)}
                  onCancelar={() => setEditando(null)}
                />
              ) : null}
            </li>
          );
        })}
      </ul>
    </section>
  );
}
