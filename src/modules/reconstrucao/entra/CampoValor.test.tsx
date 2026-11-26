// @vitest-environment happy-dom
/**
 * `CampoValor` (contrato-f0.md, M21 e (j) T2): o que o perito digita é o que se grava, sem arredondar, e é o que
 * a tela mostra; confirma no Enter e ao sair; texto que não é número não grava; campo travado não edita.
 */

import { act, useState } from "react";
import { afterEach, describe, expect, it, vi } from "vitest";
import { desmontarTudo, digitar, entradaDe, montar, sair, tecla } from "@modules/edicao/inspetor/testeTela";
import { CampoValor } from "./CampoValor";

function Campo({ inicial, onChange, travado }: { inicial: number | null; onChange(v: number | null): void; travado?: boolean }) {
  const [v, setV] = useState(inicial);
  return (
    <CampoValor
      rotulo="Valor"
      valor={v}
      unidade="m"
      travado={travado}
      onChange={(n) => {
        onChange(n);
        setV(n);
      }}
    />
  );
}

async function campo(inicial: number | null, travado = false) {
  const onChange = vi.fn();
  const tela = await montar(<Campo inicial={inicial} onChange={onChange} travado={travado} />);
  return { onChange, input: entradaDe(tela.raiz, "Valor") as HTMLInputElement, raiz: tela.raiz };
}

describe("CampoValor", () => {
  afterEach(desmontarTudo);

  it.each([
    ["0,725", 0.725],
    ["9,80665", 9.80665],
    ["0,7255", 0.7255],
  ])("digitar %s devolve exatamente %s e mostra o que foi digitado", async (texto, numero) => {
    const { onChange, input } = await campo(null);
    await digitar(input, texto);
    expect(onChange).not.toHaveBeenCalled(); // nunca a cada tecla
    await tecla(input, "Enter");
    expect(onChange).toHaveBeenCalledTimes(1);
    expect(Object.is(onChange.mock.calls[0]![0], numero)).toBe(true);
    expect(input.value).toBe(texto);
    // sair do campo depois do Enter não grava de novo
    await sair(input);
    expect(onChange).toHaveBeenCalledTimes(1);
    expect(input.value).toBe(texto);
  });

  it("confirma ao sair; aceita ponto e o menos U+2212; vazio = nulo", async () => {
    const { onChange, input } = await campo(1);
    expect(input.value).toBe("1");
    await digitar(input, "9.80665");
    await sair(input);
    expect(onChange).toHaveBeenLastCalledWith(9.80665);
    expect(input.value).toBe("9,80665");
    await digitar(input, "−2,5");
    await tecla(input, "Enter");
    expect(onChange).toHaveBeenLastCalledWith(-2.5);
    expect(input.value).toBe("−2,5");
    await digitar(input, "");
    await tecla(input, "Enter");
    expect(onChange).toHaveBeenLastCalledWith(null);
    expect(input.value).toBe("");
  });

  it("texto que não é número não grava e volta ao valor", async () => {
    const { onChange, input } = await campo(0.8);
    await digitar(input, "0,8x");
    await sair(input);
    expect(onChange).not.toHaveBeenCalled();
    expect(input.value).toBe("0,8");
    // o mesmo número não grava de novo
    await digitar(input, "0,80");
    await tecla(input, "Enter");
    expect(onChange).not.toHaveBeenCalled();
    expect(input.value).toBe("0,8");
  });

  it("travado: não edita o centro", async () => {
    const { onChange, input } = await campo(27.93542536231921, true);
    expect(input.readOnly).toBe(true);
    expect(input.value).toBe("27,93542536231921");
    await digitar(input, "30");
    await tecla(input, "Enter");
    await sair(input);
    expect(onChange).not.toHaveBeenCalled();
    expect(input.value).toBe("27,93542536231921");
  });

  it("valor novo de fora (outra leitura) aparece; durante a digitação não atropela", async () => {
    let trocar: (v: number) => void = () => {};
    function DeFora() {
      const [v, setV] = useState<number | null>(27.5);
      trocar = setV;
      return <CampoValor rotulo="Valor" valor={v} unidade="m" onChange={() => {}} />;
    }
    const tela = await montar(<DeFora />);
    const input = entradaDe(tela.raiz, "Valor") as HTMLInputElement;
    await act(async () => trocar(29.9));
    expect(input.value).toBe("29,9");
    await digitar(input, "3");
    await act(async () => trocar(31));
    expect(input.value).toBe("3");
  });

  it("sem texto de exemplo; rótulo e unidade ao lado", async () => {
    const { input, raiz } = await campo(null);
    expect(input.hasAttribute("placeholder")).toBe(false);
    expect(raiz.textContent).toBe("Valorm");
  });
});
