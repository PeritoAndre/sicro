/**
 * "O que sai": o destaque (valor e intervalo de 95 %), o histograma, o limite com a probabilidade, o que mais
 * pesa, os pontos de virada, os avisos com "Ciente", as ações e a simulação. Lê o cálculo aberto da store; todo
 * texto de número vem pronto do Rust. Sem resultado (incompleto ou inválido), só os avisos e a simulação.
 * Erro de ação fica com a store (`erro`, mostrado pelo T1). Os campos (limite, simulação) renascem a cada cálculo
 * aberto: texto digitado e não confirmado num cálculo não passa para outro. Dono: T3.
 *
 * F1 (T5): a saída de grupo (velocidade no início de cada trecho) vem depois do limite, para o destaque e o
 * histograma ficarem no lugar; "Copiar conclusão" que falha avisa (toast e ícone no botão até a próxima
 * tentativa, D9); a simulação trava com `ocupado` (D10).
 *
 * F2 (T6): o modelo de evitabilidade troca o bloco do resultado por `Evitabilidade` (sem "Limite").
 *
 * F3 (T7): o momentum em ângulo troca o bloco por `Momentum` (duas principais, sem "Limite"); o alinhado fica com o
 * painel da F0 e ganha "Por veículo" abaixo, no lugar da saída por item do ΔV.
 *
 * F5 (T12): a energia de deformação troca o bloco por `Energia` (sem "Limite"); o ΔV de dois veículos usa o bloco do
 * momentum (as duas principais), não o do alinhado. O aviso da rigidez sem incerteza vai junto de cada número.
 */

import { useRef, useState } from "react";
import { writeText } from "@tauri-apps/plugin-clipboard-manager";
import { pushToast } from "@components/toast/toastStore";
import { revealExported } from "@core/reveal";
import type { Aviso, Condicao } from "@domain/reconstrucao";
import { avisosDe, cenarioBase, CONDICAO_LIMITE, ehEvitabilidade, ehMomentum, modeloDe, podeEmitir, resultadoPrincipal } from "../documento";
import { ACOES, SAI } from "../rotulos";
import { useReconstrucaoStore } from "../store/reconstrucaoStore";
import { Acoes } from "./Acoes";
import { Avisos } from "./Avisos";
import { Destaque } from "./Destaque";
import { Evitabilidade } from "./Evitabilidade";
import { Histograma } from "./Histograma";
import { Limite, limiteDaPrincipal } from "./Limite";
import { Memoria } from "./Memoria";
import { Momentum } from "./Momentum";
import { OQueMaisPesa } from "./OQueMaisPesa";
import { PontosDeVirada } from "./PontosDeVirada";
import { grupoPorVeiculo, PorVeiculo, SAIDA_DV } from "./PorVeiculo";
import { PorTrecho, saidasPorItem } from "./PorTrecho";
import { avisoSemRigidez, ehDeltaV, ehEnergia, Energia, MarcaSemRigidez } from "./Severidade";
import { Simulacao } from "./Simulacao";
import styles from "./Sai.module.css";

export interface PainelResultadoProps {
  workspacePath: string;
}

/** A store recusa e guarda o erro; aqui só não deixa a promessa solta. */
const engolir = (p: Promise<unknown>) => p.catch(() => undefined);

/** "Copiar conclusão": o plugin do app; sem ele (navegador), a área de transferência da página. */
export async function copiarTexto(texto: string): Promise<boolean> {
  try {
    await writeText(texto);
    return true;
  } catch {
    try {
      await navigator.clipboard.writeText(texto);
      return true;
    } catch {
      return false;
    }
  }
}

export function PainelResultado({ workspacePath: ws }: PainelResultadoProps) {
  const aberto = useReconstrucaoStore((s) => s.aberto);
  const modelos = useReconstrucaoStore((s) => s.modelos);
  const refeito = useReconstrucaoStore((s) => s.refeito);
  const ocupado = useReconstrucaoStore((s) => s.ocupado);
  const [memoria, setMemoria] = useState(false);
  // id do cálculo cuja última cópia falhou: o ícone fica até a próxima tentativa e não passa para outro cálculo
  const [copiaFalhou, setCopiaFalhou] = useState<string | null>(null);
  // só a última tentativa responde: uma anterior que volta depois não troca o ícone nem avisa
  const tentativa = useRef(0);
  if (!aberto) return null;
  const doc = aberto.doc;
  const modelo = modeloDe(modelos, doc);
  if (!modelo) return null;

  const acao = () => useReconstrucaoStore.getState();
  const base = cenarioBase(doc);
  const principal = doc.estado === "calculado" ? resultadoPrincipal(modelo, doc) : null;
  // F2 (crítica): a condição do campo pela função do P3 (O2); o T6 não muda esta linha
  const saidaPrincipal = modelo.saidas.find((s) => s.papel === "principal");
  const condicao = saidaPrincipal ? limiteDaPrincipal(doc.config.condicoes, saidaPrincipal) : null;
  const probabilidade = base?.probabilidades.find((p) => p.chave === CONDICAO_LIMITE) ?? null;
  const viradas = condicao ? (base?.viradas.filter((v) => v.condicao === CONDICAO_LIMITE) ?? []) : [];
  // F3: bloco próprio do momentum em ângulo; "Por veículo" no alinhado (o ΔV sai dele, não da saída por item)
  // CONTRATO: (j) no alinhado, "Por veículo" vai depois do painel da F0 e a saída por item do ΔV (F1) não aparece.
  const momentum = ehMomentum(modelo);
  // F5: o ΔV tem as duas principais (nenhuma é "o" resultado) e o grupo `veiculo`; sem isso cairia no alinhado
  const duas = momentum || ehDeltaV(modelo);
  const energia = ehEnergia(modelo);
  const porVeiculo = !duas && !energia && grupoPorVeiculo(modelo) != null;
  const avisos = avisosDe(doc, aberto.avisos);
  const semRigidez = duas || energia ? avisoSemRigidez(avisos) : null;

  const mudarLimite = (c: Condicao | null) => acao().definirCondicao(ws, CONDICAO_LIMITE, c);
  const darCiencia = (a: Aviso) => void engolir(acao().darCiencia(ws, a));
  const relatorio = async () => {
    try {
      const r = await acao().relatorio(ws);
      pushToast("success", ACOES.relatorioGerado, { acao: { rotulo: ACOES.abrirPasta, fazer: () => revealExported(ws, r.relativo) } });
      for (const a of r.avisos) pushToast("warn", a);
    } catch {
      // erro na store
    }
  };
  const copiar = async () => {
    const conclusao = doc.resultado?.conclusao;
    if (!conclusao) return;
    const esta = ++tentativa.current;
    setCopiaFalhou(null);
    const copiou = await copiarTexto(conclusao);
    if (esta !== tentativa.current) return;
    if (copiou) pushToast("success", ACOES.copiado);
    else {
      setCopiaFalhou(doc.id);
      pushToast("error", ACOES.naoCopiado);
    }
  };

  return (
    <div className={styles.painel} data-testid="painel-resultado">
      <h3 className={styles.titulo}>{SAI.titulo}</h3>
      {principal && doc.resultado && ehEvitabilidade(modelo) && <Evitabilidade modelo={modelo} doc={doc} />}
      {principal && doc.resultado && duas && <Momentum modelo={modelo} doc={doc} marca={semRigidez && <MarcaSemRigidez aviso={semRigidez} />} />}
      {principal && doc.resultado && energia && (
        <Energia
          modelo={modelo}
          doc={doc}
          principal={principal}
          semRigidez={semRigidez}
          gravada={
            condicao && {
              valor: condicao.valor,
              limite: <Limite key={doc.id} descricao={principal.descricao} condicao={condicao} resultado={probabilidade} onMudar={mudarLimite} />,
              viradas: <PontosDeVirada modelo={modelo} viradas={viradas} />,
            }
          }
        />
      )}
      {principal && doc.resultado && !ehEvitabilidade(modelo) && !duas && !energia && (
        <>
          <Destaque descricao={principal.descricao} saida={principal.saida} />
          <Histograma saida={principal.saida} limite={condicao?.valor ?? null} />
          <Limite key={doc.id} descricao={principal.descricao} condicao={condicao} resultado={probabilidade} onMudar={mudarLimite} />
          {saidasPorItem(modelo, base)
            .filter((s) => !porVeiculo || s.descricao.chave !== SAIDA_DV)
            .map((s) => (
              <PorTrecho key={s.descricao.chave} saida={s} />
            ))}
          <OQueMaisPesa modelo={modelo} balanco={principal.saida.balanco} />
          <PontosDeVirada modelo={modelo} viradas={viradas} />
          {porVeiculo && base && <PorVeiculo modelo={modelo} base={base} />}
        </>
      )}
      <Avisos avisos={avisos} ciencias={doc.ciencias ?? []} onCiente={darCiencia} modelo={modelo} ocupado={ocupado} entradas={doc.entradas} modelos={modelos} />
      {principal && doc.resultado && (
        <Acoes
          podeEmitir={podeEmitir(aberto)}
          ocupado={ocupado}
          refeito={refeito}
          copiaFalhou={copiaFalhou === doc.id}
          onRelatorio={() => void relatorio()}
          onCopiar={() => void copiar()}
          onMemoria={() => setMemoria(true)}
          onRefazer={() => void engolir(acao().refazer(ws))}
        />
      )}
      <Simulacao
        key={doc.id}
        n={doc.config.n}
        semente={doc.config.semente}
        validas={base?.validas ?? null}
        falhas={base?.falhas ?? []}
        falhasTexto={base?.falhas_texto ?? ""}
        ocupado={ocupado}
        onIteracoes={(n) => acao().definirIteracoes(ws, n)}
        onSemente={(s) => acao().definirSemente(ws, s)}
      />
      {memoria && base && <Memoria modelo={modelo} passos={base.memoria} onFechar={() => setMemoria(false)} />}
    </div>
  );
}
