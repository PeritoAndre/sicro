// Relatório de cálculo da Reconstrução. Casca da abertura da F0: o modelo inteiro é do pacote R1
// (seções e rótulos no contrato-f0.md, (i)). Os dados chegam em dados.json; texto do perito é dado, nunca código.

#let d = json("dados.json")

#set document(title: "Relatório de cálculo")
#set page(paper: "a4", margin: 2.2cm)
#set text(font: "Libertinus Serif", size: 11pt, lang: "pt", region: "br")

= Relatório de cálculo

#d.at("esquema", default: "")
