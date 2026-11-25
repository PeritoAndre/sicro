// Relatório de cálculo da Reconstrução. Casca da abertura da F0: o modelo inteiro é do pacote R1
// (seções e rótulos no contrato-f0.md, (i)). Os dados chegam em dados.json; texto do perito é dado, nunca código.
// A casca já prova o que o R1 precisa do gerador: fórmula em modo matemático com a fonte de matemática embutida
// (PDF/A-2b e PDF/UA-1 sem aviso), número entre aspas dentro da fórmula, texto alternativo em cada equação, e
// forma desenhada (as barras do histograma).

#let d = json("dados.json")

#set document(title: "Relatório de cálculo")
#set page(paper: "a4", margin: 2.2cm)
#set text(font: "Libertinus Serif", size: 11pt, lang: "pt", region: "br")
#show math.equation: set text(font: "New Computer Modern Math")

= Relatório de cálculo

#d.at("esquema", default: "")

// Fórmulas e passos da memória: só o modelo e o `calculo` escrevem estes textos (nunca o perito).
// Toda equação leva `alt` (a mesma fórmula em texto): sem ele o PDF/UA-1 recusa o documento.
#for e in d.at("equacoes", default: ()) [
  #math.equation(block: true, alt: e.at("alt", default: none), eval(e.typst, mode: "math"))
]

// Barras: altura proporcional à contagem (a única conta do modelo Typst).
#let barras = d.at("barras", default: ())
#if barras.len() > 0 {
  let maior = calc.max(..barras)
  box(height: 3cm, width: 100%, {
    for (i, n) in barras.enumerate() {
      place(bottom + left, dx: i * 3mm, rect(width: 2.6mm, height: 3cm * n / maior, fill: luma(60%), stroke: none))
    }
  })
}
