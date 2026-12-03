/** Uma prancha: a arte de fundo, as regiões clicáveis por cima e as marcas numeradas. */

import { useCallback, useEffect, useRef, useState } from "react";
import type { Especie, MarcaVet, Vista } from "../modelo";
import { urlDaPrancha } from "./arte";

export const COR_MARCA = "#b3261e";

/** Raio da marca nas coordenadas da prancha (a prancha maior ganha marca maior). */
export const raioDaMarca = (v: { largura: number; altura: number }) => 13 * (Math.max(v.largura, v.altura) / 900);

interface Props {
  especie: Especie;
  vista: Vista;
  /** Todas as marcas do documento (o número é a posição + 1); só as desta vista aparecem. */
  marcas: MarcaVet[];
  selecionada?: number | null;
  /** Clique numa região: ponto nas coordenadas da prancha. */
  aoMarcar?: (regiao: string, x: number, y: number) => void;
  /** Clique numa marca (número 1…). */
  aoSelecionar?: (n: number | null) => void;
  /** Contorno das regiões sempre visível (prévia). */
  contornos?: boolean;
  className?: string;
}

export function VistaAnimal({ especie, vista, marcas, selecionada, aoMarcar, aoSelecionar, contornos, className }: Props) {
  const svgRef = useRef<SVGSVGElement | null>(null);
  const [dica, setDica] = useState<string | null>(null);
  // Na tela pequena a marca não fica menor que ~11 px de raio (dá para tocar).
  const [escalaTela, setEscalaTela] = useState(1);
  useEffect(() => {
    const el = svgRef.current;
    if (!el) return;
    const medir = () => {
      const r = el.getBoundingClientRect();
      if (r.width > 0 && r.height > 0) setEscalaTela(Math.min(r.width / vista.largura, r.height / vista.altura));
    };
    const ro = new ResizeObserver(medir);
    ro.observe(el);
    medir();
    return () => ro.disconnect();
  }, [vista.largura, vista.altura]);
  const k = Math.max(raioDaMarca(vista) / 13, 11 / 13 / Math.max(escalaTela, 0.01));
  const marcadas = new Set(marcas.filter((m) => m.especie === especie && m.vista === vista.id).map((m) => m.regiao));
  const url = urlDaPrancha(vista.imagem);

  const onClick = useCallback(
    (e: React.MouseEvent<SVGSVGElement>) => {
      const alvo = e.target as Element;
      const marca = alvo.closest("[data-marca]");
      if (marca) {
        aoSelecionar?.(Number(marca.getAttribute("data-marca")));
        return;
      }
      const reg = alvo.closest("[data-regiao]");
      const svg = svgRef.current;
      if (!reg || !svg || !aoMarcar) {
        aoSelecionar?.(null);
        return;
      }
      const ctm = svg.getScreenCTM();
      if (!ctm) return;
      const p = new DOMPoint(e.clientX, e.clientY).matrixTransform(ctm.inverse());
      aoMarcar(reg.getAttribute("data-regiao")!, p.x, p.y);
    },
    [aoMarcar, aoSelecionar],
  );

  return (
    <div className={className} style={{ position: "relative" }}>
      <svg
        ref={svgRef}
        viewBox={`0 0 ${vista.largura} ${vista.altura}`}
        preserveAspectRatio="xMidYMid meet"
        role="img"
        aria-label={vista.nome}
        style={{ width: "100%", height: "100%", display: "block" }}
        onClick={aoMarcar || aoSelecionar ? onClick : undefined}
        onMouseLeave={() => setDica(null)}
      >
        {url && <image href={url} x={0} y={0} width={vista.largura} height={vista.altura} />}
        <g
          data-vet-regioes=""
          onMouseOver={(e) => {
            const r = (e.target as Element).closest("[data-regiao]");
            setDica(r?.getAttribute("data-nome") ?? null);
          }}
        >
          {vista.regioes.map((r) => (
            <path
              key={r.id}
              d={r.d}
              data-regiao={r.id}
              data-nome={r.nome}
              className={`vet-regiao${marcadas.has(r.id) ? " vet-regiao-marcada" : ""}`}
              fill={contornos ? "rgba(31,73,125,0.05)" : "transparent"}
              stroke={contornos ? "rgba(31,73,125,0.45)" : "none"}
              strokeWidth={contornos ? 1.2 * k : 0}
              style={{ cursor: aoMarcar ? "crosshair" : undefined }}
            />
          ))}
        </g>
        <g>
          {marcas.map((m, i) => {
            if (m.especie !== especie || m.vista !== vista.id) return null;
            const n = i + 1;
            const sel = selecionada === n;
            return (
              <g key={i} data-marca={n} transform={`translate(${m.x} ${m.y}) scale(${k})`} style={{ cursor: aoSelecionar ? "pointer" : undefined }}>
                {sel && <circle r={19} fill="none" stroke="#1f497d" strokeWidth={3} />}
                <circle r={13} fill={COR_MARCA} stroke="#fff" strokeWidth={2.5} />
                <text y={4.6} textAnchor="middle" fontFamily="Inter, 'Segoe UI', Arial, sans-serif" fontSize={n > 99 ? 10 : 13} fontWeight={700} fill="#fff">
                  {n}
                </text>
              </g>
            );
          })}
        </g>
      </svg>
      {dica && aoMarcar && (
        <div
          style={{
            position: "absolute",
            left: 10,
            bottom: 10,
            background: "rgba(20,35,58,.88)",
            color: "#fff",
            fontSize: 13,
            padding: "5px 10px",
            borderRadius: 6,
            pointerEvents: "none",
          }}
        >
          {dica}
        </div>
      )}
    </div>
  );
}
