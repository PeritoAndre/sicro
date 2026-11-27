/**
 * Campo de número das entradas do cálculo. Não é o `CampoNumero` do app: aquele mostra o valor com casas fixas e
 * devolve o número lido do texto arredondado (0,725 vira 0,72), e aqui o que o perito digita é o que se grava.
 * Aceita vírgula ou ponto; confirma em Enter e ao sair do campo; mostra o número como digitado (a menor escrita
 * que volta ao mesmo valor, com vírgula); texto que não é número não chama `onChange` e volta ao valor ao sair.
 * Sem texto de exemplo. Aparência do `CampoNumero` (tokens `--sicro-*`), sem os botões de passo.
 * Dono: T2 (`textoDoValor` e `valorDoTexto` são da emenda da abertura).
 */

import { useEffect, useRef, useState, type KeyboardEvent, type ReactNode } from "react";
import { CircleAlert } from "lucide-react";
import styles from "./Entra.module.css";
import veiculos from "./Veiculos.module.css";

export interface CampoValorProps {
  rotulo: ReactNode;
  /** `null` = campo vazio (valor ainda não informado). */
  valor: number | null;
  /** Chamado ao confirmar, com o número exato do texto (`null` se o campo ficou vazio). */
  onChange(valor: number | null): void;
  /** Símbolo ao lado (`rotulos.UNIDADE`). */
  unidade?: string;
  /** O centro de uma medida lida da evidência não se edita. */
  travado?: boolean;
  /** Travado: o texto do valor lido que o Rust formatou (`EntradaLida.valor_texto`), mostrado no lugar do número cru. */
  textoTravado?: string;
  // CONTRATO: F3 (T8), dois opcionais a mais; ausentes, o campo é o de antes.
  /** Valor fora do domínio: o nome acessível do ícone de estado ao lado do campo. */
  invalido?: string;
  /** Ícone depois da unidade (o sentido positivo do ângulo). */
  sufixo?: ReactNode;
}

/** O número como digitado: "0,725", "9,80665", "100". */
export function textoDoValor(valor: number | null): string {
  return valor == null || !Number.isFinite(valor) ? "" : String(valor).replace(".", ",").replace("-", "\u2212");
}

/** O número do texto (vírgula ou ponto, menos com hífen ou U+2212); `null` se vazio; `NaN` se não é número. */
export function valorDoTexto(texto: string): number | null {
  const t = texto.trim().replace("\u2212", "-").replace(",", ".");
  if (t === "") return null;
  return /^-?(\d+\.?\d*|\.\d+)$/.test(t) ? Number(t) : Number.NaN;
}

const finitoOuNulo = (v: number | null) => (v != null && Number.isFinite(v) ? v : null);

export function CampoValor({ rotulo, valor, onChange, unidade, travado = false, textoTravado, invalido, sufixo }: CampoValorProps) {
  const [texto, setTexto] = useState(() => textoDoValor(valor));
  const editando = useRef(false);
  // valor novo de fora (outra leitura, outra forma) só entra quando o perito não está digitando
  useEffect(() => {
    if (!editando.current) setTexto(textoDoValor(valor));
  }, [valor]);

  // só o que foi digitado desde a última confirmação conta (Enter seguido de saída do campo confirma uma vez)
  const confirmar = () => {
    if (!editando.current) return;
    editando.current = false;
    const n = valorDoTexto(texto);
    if (n != null && Number.isNaN(n)) {
      setTexto(textoDoValor(valor));
      return;
    }
    setTexto(textoDoValor(n));
    if (!Object.is(n, finitoOuNulo(valor))) onChange(n);
  };

  const tecla = (e: KeyboardEvent<HTMLInputElement>) => {
    if (e.key === "Enter") {
      e.preventDefault();
      confirmar();
    } else if (e.key === "Escape") {
      editando.current = false;
      setTexto(textoDoValor(valor));
    }
  };

  return (
    <label className={styles.campo}>
      <span>{rotulo}</span>
      <span className={`${styles.caixa} ${travado ? styles.travado : ""}`}>
        <input
          type="text"
          inputMode="decimal"
          autoComplete="off"
          spellCheck={false}
          value={travado && textoTravado ? textoTravado : texto}
          readOnly={travado}
          aria-readonly={travado || undefined}
          aria-invalid={invalido ? true : undefined}
          onChange={(e) => {
            if (travado) return;
            editando.current = true;
            setTexto(e.target.value);
          }}
          onBlur={confirmar}
          onKeyDown={tecla}
        />
        {unidade ? <span className={styles.unidade}>{unidade}</span> : null}
        {sufixo}
        {invalido ? (
          <span className={`${styles.icone} ${styles.i_erro} ${veiculos.campoIcone}`} role="img" aria-label={invalido} title={invalido} data-fora="">
            <CircleAlert size={14} aria-hidden />
          </span>
        ) : null}
      </span>
    </label>
  );
}
