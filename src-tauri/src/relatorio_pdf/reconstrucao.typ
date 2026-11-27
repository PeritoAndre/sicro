// Relatório de cálculo da Reconstrução (contrato sicro.relatorio_reconstrucao/1; contrato-f0.md, (i)). Dados em
// dados.json, já em texto: todo número veio do Rust e nada aqui arredonda. A única conta é a geometria do
// histograma. Texto do perito é dado, nunca código: só as fórmulas do modelo e da memória (escritas pelo Rust)
// passam por eval, e toda equação leva `alt` (sem ele o PDF/UA-1 recusa o documento). Com trechos (contrato-f1 (j)):
// cabeçalho por item nas entradas e uma tabela por saída de grupo, uma linha por item. Evitabilidade (contrato-f2
// (k) R3): o lado, a probabilidade e a margem no lugar do destaque, e DR e DNE juntas. Momentum (contrato-f3 (k) R4):
// as duas velocidades, cada uma com o seu bloco, e a figura de direções. Guinada e curva (contrato-f4 (k) R5): o caminho
// da F1, com as palavras de hífen inteiras. Energia de deformação e ΔV (contrato-f5 (k) R6): o nome da saída por extenso
// na seção 1 (o ΔV com as duas principais do momentum, sem direções). Dono: R1 (F0), R2 (F1), R3 (F2), R4 (F3), R5 (F4),
// R6 (F5).
#let d = json("dados.json")
#assert(d.esquema == "sicro.relatorio_reconstrucao/1", message: "dados de outro contrato: " + str(d.esquema))
// Sem "pergunta": só equações e barras soltas (a prova do gerador da abertura, teste casca_do_relatorio_compila).
#let completo = "pergunta" in d
// F2: a resposta vem pronta só na evitabilidade; nos outros modelos, o caminho da F0/F1 (os mesmos bytes)
#let resposta = d.at("resposta", default: none)
// F3: os blocos das saídas principais só no momentum em 2D; nos outros modelos, o caminho de antes (os mesmos bytes)
#let principais = if completo { d.incerteza.at("principais", default: none) } else { none }
// F4: guinada e curva (nos outros modelos nada muda: os mesmos bytes)
#let f4 = completo and d.modelo.id in ("velocidade_guinada", "velocidade_critica_curva")
// F5: energia de deformação e ΔV (nos outros modelos nada muda: os mesmos bytes)
#let f5 = completo and d.modelo.id in ("energia_deformacao", "energia_deformacao_ensaio", "delta_v_energia")

// Identidade do SICRO, a mesma do relatório do júri: marinho, filetes dourados e o logotipo em vetor.
#let marinho = rgb("#111f35")
#let ouro = rgb("#d7a84f")
#let cinza = luma(95)
#let linha = luma(190)
#let fina = luma(222)
#let fundo = rgb("#f5f6f8")
#let sans = "Inter"

#let s-logo(u, cor) = polygon(fill: cor, stroke: none,
  (0 * u, 0 * u), (560 * u, 0 * u), (560 * u, 128 * u), (128 * u, 128 * u), (128 * u, 188 * u), (560 * u, 188 * u),
  (560 * u, 504 * u), (0 * u, 504 * u), (0 * u, 376 * u), (432 * u, 376 * u), (432 * u, 316 * u), (0 * u, 316 * u))
#let logo(tam) = {
  let u = tam / 1024
  box(width: tam, height: tam, fill: rgb("#1b1f26"), radius: tam * 0.16, {
    place(top + left, dx: 220 * u, dy: 196 * u, rect(width: 320 * u, height: 14 * u, fill: rgb("#c36a3f")))
    place(top + left, dx: 232 * u, dy: 260 * u, s-logo(u, rgb("#ecece8")))
  })
}
#let marca(alt) = {
  let u = alt / 564
  box(width: 572 * u, height: alt, baseline: 12%, {
    place(top + left, rect(width: 320 * u, height: 24 * u, fill: ouro))
    place(top + left, dx: 12 * u, dy: 60 * u, s-logo(u, marinho))
  })
}

// Nada passa da margem: palavra sem pausa mais larga que `w` sai em pedaços, de preferência depois de / _ - . , : =.
#let partir(p, w) = {
  let linhas = ()
  let atual = ""
  let sep = none
  for c in p.clusters() {
    if atual != "" and measure(atual + c).width > w {
      if sep != none and measure(atual.slice(sep) + c).width <= w {
        linhas.push(atual.slice(0, sep))
        atual = atual.slice(sep)
      } else {
        linhas.push(atual)
        atual = ""
      }
      sep = none
    }
    atual += c
    if c in ("/", "\\", "_", "-", ".", ",", ":", "=") { sep = atual.len() }
  }
  linhas.push(atual)
  linhas.join(linebreak())
}
#let palavras(s, w) = s.split(" ").map(p => if p.clusters().len() <= 12 or measure(p).width <= w { p } else { partir(p, w) }).join(" ")
#let cabe(s) = if type(s) == str { layout(t => palavras(s, t.width)) } else { s }
#let cabe-linha(s) = context palavras(s, 400pt)
// F4: referência com o endereço clicável ("… Disponível em <url>. Acesso em …"); o texto é o mesmo de `cabe`.
#let com-link(r) = {
  let partes = r.split(" Disponível em ")
  if partes.len() != 2 { return cabe(r) }
  let url = partes.at(1).split(" ").at(0).trim(".", at: end, repeat: false)
  let depois = partes.at(1).slice(url.len())
  // endereço mais largo que a linha: começa numa linha própria (sem pedaço solto entre o texto e o resto)
  layout(t => [#palavras(partes.at(0) + " Disponível em", t.width)#if measure(url).width > t.width { linebreak() } else [ ]#link(url, palavras(url, t.width))#palavras(depois, t.width)])
}
// Cabeçalho e rodapé: uma linha só (texto do perito longo ou com quebras ficaria fora da página).
#let uma-linha(s, n) = {
  let t = s.replace(regex("\s+"), " ").trim()
  if t.clusters().len() > n { t.clusters().slice(0, n - 1).join() + "…" } else { t }
}
#let juntar(partes) = { let p = partes.filter(x => x != none and x != ""); if p.len() == 0 { "" } else { p.join(" · ") } }

// Símbolo e fórmula do modelo: matemática Typst escrita pelo Rust, com o texto alternativo.
#let simb(s, alt) = math.equation(block: false, alt: alt, eval(s, mode: "math"))
#let formula(e) = math.equation(block: true, alt: e.alt, eval(e.typst, mode: "math"))
// F5: passo da memória mais largo que a linha (os números do perfil, entre aspas, numa equação só) sai reduzido até caber,
// em vez de passar da margem (nos outros modelos nada muda: os mesmos bytes). Revisão R6: no máximo a 70 % (corpo de
// 7,35 pt, o menor legível impresso); mais largo que isso passa da margem e o teste de transbordo acusa: o passo tem de
// quebrar em linhas
#let formula-que-cabe(e) = layout(t => {
  let f = formula(e)
  let w = measure(f).width
  let k = calc.max(t.width / w, 0.7)
  if w > t.width { scale(x: k * 100%, y: k * 100%, reflow: true, f) } else { f }
})

#let caso = if completo { juntar((d.caso.numero, d.caso.referencia)) } else { "" }
#set document(
  title: if completo { "Relatório de cálculo — " + d.titulo } else { "Relatório de cálculo" },
  author: if completo and d.perito.nome != "" { d.perito.nome } else { () },
  keywords: ("SICRO", "reconstrução", "relatório de cálculo"),
)
// sem hifenização: o número e a frase do laudo saem inteiros
#set text(lang: "pt", region: "BR", font: "Libertinus Serif", size: 10.5pt, hyphenate: false)
#show math.equation: set text(font: "New Computer Modern Math")
#set par(justify: true, leading: 0.62em, spacing: 0.9em)
#set page(
  paper: "a4",
  margin: (top: 2.8cm, bottom: 2.4cm, x: 2.2cm),
  header: if completo { context if here().page() > 1 {
    set text(font: sans, size: 7.5pt, fill: cinza)
    set par(justify: false)
    grid(
      columns: (auto, auto, 1fr),
      column-gutter: 6pt,
      align: (left + horizon, left + horizon, right + horizon),
      marca(8pt),
      [#text(weight: "bold", fill: marinho, tracking: 0.08em)[SICRO] #h(4pt) Relatório de cálculo],
      cabe(uma-linha(caso, 60)),
    )
    v(-3pt)
    line(length: 100%, stroke: 0.6pt + ouro)
  } },
  footer: if completo { context {
    set text(font: sans, size: 7.5pt, fill: cinza)
    set par(justify: false)
    line(length: 100%, stroke: 0.4pt + linha)
    v(-3pt)
    grid(
      columns: (1fr, auto),
      column-gutter: 10pt,
      cabe("Cálculo " + uma-linha(d.titulo, 60) + " · revisão " + str(d.calculo.revisao)),
      [Gerado pelo SICRO #d.sicro.versao #h(6pt) Página #counter(page).display() de #counter(page).final().first()],
    )
  } },
)
#set heading(numbering: "1.1")
#show heading.where(level: 1): it => block(above: 1.7em, below: 0.8em, sticky: true, {
  block(below: 0.55em, width: 1.9em, height: 1.6pt, fill: ouro)
  set text(font: sans, size: 11.5pt, weight: "bold", fill: marinho)
  if it.numbering != none { counter(heading).display(it.numbering); h(0.55em) }
  it.body
})
#show heading.where(level: 2): it => block(above: 1.3em, below: 0.6em, sticky: true, {
  set text(font: sans, size: 9.5pt, weight: "bold", fill: marinho)
  if it.numbering != none { counter(heading).display(it.numbering); h(0.5em) }
  it.body
})
#set table(stroke: none, inset: (x: 6pt, y: 5pt))
#show table.cell: set par(justify: false)
// Linha de tabela não se parte entre páginas, salvo a que leva texto do perito longo (não caberia numa).
#set table.cell(breakable: false)
#let inteira(celulas, tamanho) = celulas.map(c => table.cell(breakable: tamanho > 600, cabe(c)))

#let rotulo(c) = text(font: sans, weight: "bold", size: 0.8em, fill: marinho, c)
#let tabela(colunas, cabecalho, ..celulas) = table(
  columns: colunas,
  align: left + top,
  stroke: (_, y) => if y > 1 { (top: 0.3pt + fina) },
  table.hline(stroke: 0.8pt + marinho),
  table.header(..cabecalho.map(rotulo)),
  table.hline(stroke: 0.4pt + marinho),
  ..celulas.pos().map(cabe),
  table.hline(stroke: 0.8pt + marinho),
)
#let tabela-ou(vazio, linhas, colunas, cabecalho) = if linhas.len() == 0 { par(vazio) } else { tabela(colunas, cabecalho, ..linhas.flatten()) }
// Chave e valor; o que não existe (nada, texto vazio) não vira linha.
#let ficha(pares, coluna: auto) = {
  let p = pares.filter(((k, v)) => v != none and v != "")
  if p.len() > 0 {
    table(
      columns: (coluna, 1fr),
      align: left + top,
      inset: (x: 6pt, y: 3.5pt),
      ..p.map(((k, v)) => (text(fill: cinza, k), cabe(v)).map(c => table.cell(breakable: true, c))).flatten(),
    )
  }
}
// Partes de uma célula, uma embaixo da outra; a vazia não ocupa lugar.
#let pilha(..partes) = stack(spacing: 0.5em, ..partes.pos().filter(p => p != none and p != "").map(cabe))
#let caixa(corpo) = block(width: 100%, fill: fundo, inset: (left: 12pt, rest: 10pt), radius: 2pt, stroke: (left: 2.5pt + ouro), corpo)

// Uma entrada: os campos do contrato e, quando há, o estado da origem e as ressalvas da medida.
// Inteira numa página; maior que meia página (texto do perito longo), parte-se em vez de sair da folha.
#let entrada(l) = context {
  let corpo = ficha(coluna: 4.2cm, (
    ("Entrada", [#l.rotulo (#simb(l.simbolo, l.simbolo_texto))]),
    ("Valor central (esperança)", l.valor),
    ("Incerteza-padrão", l.incerteza_padrao),
    ("Faixa", l.faixa),
    ("Distribuição", l.distribuicao),
    ("Procedência", l.procedencia),
    ("Fonte", l.fonte),
    ("Condição", l.condicao),
    ("Observação", l.observacao),
    ("Estado da origem", l.estado),
    ("Ressalvas da medida", if l.ressalvas.len() > 0 { list(..l.ressalvas.map(cabe)) }),
  ))
  let alto = measure(corpo, width: page.width - 4.4cm).height
  block(breakable: alto > 12cm, width: 100%, above: 0.9em, below: 0.9em, corpo)
}

// Histograma: barras de 2,6 mm a cada 3 mm, altura proporcional à contagem; marcas na fração `pos` da largura.
#let histograma(h) = {
  let n = h.contagens.len()
  let maior = calc.max(1, ..h.contagens)
  let passo = 3mm
  let alto = 3.2cm
  let topo = 1.2em
  let largura = passo * n
  block(breakable: false, above: 1em, below: 1em, {
    box(width: largura, height: topo + alto, {
      for (i, c) in h.contagens.enumerate() {
        let a = alto * c / maior
        place(top + left, dx: i * passo, dy: topo + alto - a, rect(width: 2.6mm, height: a, fill: luma(72%), stroke: none))
      }
      for m in h.marcas {
        let x = largura * m.pos
        place(top + left, dx: x, dy: topo, line(start: (0pt, 0pt), end: (0pt, alto), stroke: (paint: if m.limite { ouro } else { marinho }, thickness: 0.8pt, dash: if m.limite { "dashed" } else { none })))
        if not m.limite {
          place(top + left, dx: x - 1cm, dy: 0pt, box(width: 2cm, align(center, text(font: sans, size: 6.5pt, fill: marinho, m.rotulo))))
        }
      }
    })
    v(-0.2em)
    line(length: largura, stroke: 0.5pt + marinho)
    v(-0.5em)
    box(width: largura, grid(columns: (1fr, 1fr), align(left, text(size: 8.5pt, h.minimo)), align(right, text(size: 8.5pt, h.maximo))))
    if h.marcas.len() > 0 {
      par(text(size: 9pt, fill: cinza, h.marcas.map(m => m.rotulo + ": " + m.texto).join(" · ")))
    }
  })
}

#let tabela-mc(s) = {
  // evitabilidade: "Margem (DR − DNE), em m", não "Margem (DR − DNE) (m)"; F5: "Velocidade equivalente de barreira (EBS), em km/h"
  let rotulo-u = if s.unidade == "" { "" } else if (resposta != none or f5) and s.rotulo.ends-with(")") { ", em " + s.unidade } else { " (" + s.unidade + ")" }
  block(breakable: false, width: 100%, {
    heading(level: 2, "Monte Carlo · " + s.rotulo + rotulo-u)
    par[Caso central: #s.central]
    table(
      columns: (auto, 1fr, auto, 1fr),
      align: left + top,
      inset: (x: 6pt, y: 3.5pt),
      stroke: (_, y) => if y > 0 { (top: 0.3pt + fina) },
      table.hline(stroke: 0.8pt + marinho),
      text(fill: cinza)[Média], s.media, text(fill: cinza)[P2,5], s.p2_5,
      text(fill: cinza)[Incerteza-padrão], s.desvio, text(fill: cinza)[P5], s.p5,
      text(fill: cinza)[Mediana], s.mediana, text(fill: cinza)[P25], s.p25,
      text(fill: cinza)[Mínimo], s.minimo, text(fill: cinza)[P75], s.p75,
      text(fill: cinza)[Máximo], s.maximo, text(fill: cinza)[P95], s.p95,
      [], [], text(fill: cinza)[P97,5], s.p97_5,
      table.hline(stroke: 0.8pt + marinho),
    )
  })
}

// Saída de grupo (velocidade no início de cada trecho): uma linha por item, em duas tabelas inteiras numa página.
// `folga`: 4pt nas distâncias da evitabilidade, para "Distância de não escapada (D_NE)" caber numa linha, e na guinada,
// para "Velocidade na estação · Estação 1" (com 6pt, o "Estação 1" ia para a linha de baixo).
#let tabela-grupo(g, folga: 6pt) = {
  let rotulo-u = if g.unidade != "" { " (" + g.unidade + ")" } else { "" }
  let parte(cabecalho, campos) = table(
    columns: (1fr,) + (auto,) * campos.len(),
    align: (x, _) => if x == 0 { left + top } else { right + top },
    inset: (x: folga, y: 3.5pt),
    stroke: (_, y) => if y > 1 { (top: 0.3pt + fina) },
    table.hline(stroke: 0.8pt + marinho),
    table.header([], ..cabecalho.map(rotulo)),
    table.hline(stroke: 0.4pt + marinho),
    ..g.linhas.map(s => (
      if s.at("simbolo", default: none) != none [#s.rotulo (#simb(s.simbolo, s.simbolo_texto))] else { cabe(s.rotulo) },
      ..campos.map(c => s.at(c)),
    )).flatten(),
    table.hline(stroke: 0.8pt + marinho),
  )
  block(breakable: false, width: 100%, {
    heading(level: 2, "Monte Carlo · " + g.rotulo + rotulo-u)
    parte(([Caso central], [Média], [Incerteza-padrão], [Mediana], [Mínimo], [Máximo]), ("central", "media", "desvio", "mediana", "minimo", "maximo"))
    v(0.6em)
    parte(([P2,5], [P5], [P25], [P75], [P95], [P97,5]), ("p2_5", "p5", "p25", "p75", "p95", "p97_5"))
  })
}

// F3: figura de direções (contrato-f3 (j), (k)): as quatro direções informadas, setas do mesmo comprimento, sem
// número nem escala. Anti-horário positivo no desenho: com o y da página para baixo, y = cy − r·sen a.
#let cor-1 = marinho
#let cor-2 = rgb("#c36a3f")
#let figura-direcoes(dir) = {
  let lado = 5cm
  let c = lado / 2
  let r = 0.8 * c
  let ponto(a, raio) = (c + raio * calc.cos(a * 1deg), c - raio * calc.sin(a * 1deg))
  // seta de `de` até `ate`, no sentido `a` (graus): haste e ponta triangular
  let seta(de, ate, a, cor, tracejada) = {
    let (ux, uy) = (calc.cos(a * 1deg), -calc.sin(a * 1deg))
    let (cx, cy) = (ate.at(0) - 5pt * ux, ate.at(1) - 5pt * uy)
    place(top + left, line(start: de, end: (cx, cy), stroke: (paint: cor, thickness: 1.1pt, dash: if tracejada { "dashed" } else { none })))
    place(top + left, polygon(fill: cor, stroke: none, ate, (cx - 2.6pt * uy, cy + 2.6pt * ux), (cx + 2.6pt * uy, cy - 2.6pt * ux)))
  }
  let numero(p, n, cor) = place(top + left, dx: p.at(0) - 5pt, dy: p.at(1) - 5pt, box(width: 10pt, height: 10pt, align(center + horizon, text(font: sans, size: 8pt, weight: "bold", fill: cor, n))))
  let folga = 4pt
  let fora = r + 8pt
  block(breakable: false, above: 1em, below: 1em, {
    align(center, box(width: lado, height: lado, {
      seta(ponto(180, r), ponto(180, folga), 0, cor-1, true)
      seta(ponto(dir.theta_2 + 180, r), ponto(dir.theta_2 + 180, folga), dir.theta_2, cor-2, true)
      seta(ponto(dir.phi_1, folga), ponto(dir.phi_1, r), dir.phi_1, cor-1, false)
      seta(ponto(dir.phi_2, folga), ponto(dir.phi_2, r), dir.phi_2, cor-2, false)
      // os ângulos dos números vêm do Rust (afastados sem trocar a ordem em volta do centro)
      for (a, n, cor) in dir.rotulos.zip(("1", "2", "1", "2"), (cor-1, cor-2, cor-1, cor-2)) { numero(ponto(a, fora), n, cor) }
    }))
    par(text(size: 9pt, fill: cinza)[Direções informadas, vista de cima, a partir da aproximação do veículo 1 (setas sem escala; tracejado: aproximação; cheio: saída)])
  })
}
#let tabela-balanco-de(bs) = tabela((1fr, auto, auto, auto, auto), ([Entrada], [Incerteza-padrão], [Coeficiente de sensibilidade], [Contribuição], [Fração]),
  ..bs.map(b => ([#b.rotulo (#simb(b.simbolo, b.simbolo_texto))], b.incerteza, b.sensibilidade, b.contribuicao, b.fracao)).flatten(),
)

#if not completo {
  // a prova do gerador: equações com o texto alternativo e as barras
  for e in d.at("equacoes", default: ()) { formula(e) }
  let barras = d.at("barras", default: ())
  if barras.len() > 0 {
    let maior = calc.max(..barras)
    box(height: 3cm, width: 100%, {
      for (i, n) in barras.enumerate() {
        place(bottom + left, dx: i * 3mm, rect(width: 2.6mm, height: 3cm * n / maior, fill: luma(60%), stroke: none))
      }
    })
  }
} else [
  // evitabilidade: palavra com hífen não se parte no hífen (o pt-BR do Typst repete o hífen na linha de baixo,
  // "percepção-" / "-reação", e num laudo isso parece erro); nos outros modelos nada muda (os mesmos bytes)
  // F4: também na guinada e na curva (o endereço da Royal Society saía "science-" / "-and-law")
  #show: c => if resposta != none or principais != none or f4 or f5 { show regex("\\p{L}{1,40}(?:-\\p{L}{1,40}){1,4}"): box; c } else { c }
  // F5: o número e a unidade não se separam ("28,43 km/" e "h" na linha de baixo), com o sinal, o parêntese e a pontuação
  // colados (no texto copiado do PDF não entra espaço); nos outros modelos nada muda
  #show: c => if f5 { show regex("[−(]?[0-9](?:[0-9.,]*[0-9])? (?:kN/m²|lb/in²|N/m²|(?:km/h|m/s|kJ|kN/m|lb/in|N/m|cm|kg|J)\\b)[),.;:]?"): box; c } else { c }
  #let quem =(d.perito.nome, d.perito.cargo, if d.perito.matricula != "" { "matrícula " + d.perito.matricula } else { "" }).filter(x => x != "")

  // ---------- Abertura ----------
  #grid(
    columns: (auto, 1fr),
    column-gutter: 9pt,
    align: horizon,
    logo(1.15cm),
    {
      set text(font: sans)
      set par(justify: false, leading: 0.4em)
      text(size: 13pt, weight: "bold", fill: marinho, tracking: 0.12em)[SICRO]
      linebreak()
      text(size: 7.5pt, fill: cinza, tracking: 0.04em)[Suíte Pericial · gerado pelo SICRO #d.sicro.versao]
    },
  )
  #v(1.1em)
  #block(below: 0.7em, width: 2.2cm, height: 2pt, fill: ouro)
  #block(below: 0.75em, text(font: sans, size: 17pt, weight: "bold", fill: marinho)[Relatório de cálculo])
  #block(below: 0.6em, text(size: 12pt, cabe(d.titulo)))
  #if caso != "" { block(below: 0.6em, text(size: 11pt, cabe(caso))) }
  #ficha((
    ("Órgão", d.caso.orgao),
    ("Requisitante", d.caso.requisitante),
    ("Perito", quem.join(", ")),
    ("Emitido em", d.gerado_em),
  ))

  = Pergunta e conclusão
  #block(below: 0.8em, text(font: sans, size: 11pt, weight: "bold", fill: marinho, d.pergunta))
  #if resposta != none {
    block(below: 0.5em, text(size: 15pt, weight: "bold", resposta.lado))
    block(below: 0.8em, stack(spacing: 0.5em, ..resposta.linhas.map(cabe)))
  } else if principais != none {
    // momentum: as duas velocidades, nenhuma como "o" resultado
    block(below: 0.8em, stack(spacing: 0.55em, ..principais.map(b => cabe(b.linha)).map(x => text(size: 11pt, weight: "bold", x))))
  } else if f4 {
    // guinada e curva: o nome da saída e o intervalo por extenso (no tamanho das linhas do momentum)
    // o último número e "km/h" quebram juntos (sem "km/h" sozinho na linha; só no fim, para o texto extraído não mudar)
    block(below: 0.8em, text(size: 11pt, weight: "bold", { show regex("[^ ]+ km/h$"): box; cabe(d.destaque) }))
  } else if f5 {
    // energia (F5): o nome da saída e o intervalo por extenso; número e unidade já presos pela regra da F5
    block(below: 0.8em, text(size: 11pt, weight: "bold", cabe(d.destaque)))
  } else if d.destaque != "" { block(below: 0.8em, text(size: 15pt, weight: "bold", d.destaque)) }
  #caixa(cabe(d.conclusao))

  = Entradas
  #for l in d.entradas {
    // "Trecho k · <tipo>": título sem número, preso à primeira entrada do item
    if l.cabecalho != none { heading(level: 2, numbering: none, l.cabecalho) }
    entrada(l)
  }
  #if principais != none and d.at("direcoes", default: none) != none { figura-direcoes(d.direcoes) }
  #for o in d.origens {
    block(width: 100%, above: 1.2em, inset: (left: 8pt), stroke: (left: 1.2pt + ouro), {
      par(justify: false)[#rotulo[Cálculo de origem · nível #o.nivel] \ #cabe-linha(o.titulo) (revisão #o.revisao), saída #o.saida]
      // F5: coluna do valor mais larga ("66,3 lb/in² (457,1 kN/m²)" não cabia em 13 % e partia "kN/" / "m²)")
      tabela(if f5 { (22%, 17%, 11%, 1fr) } else { (24%, 13%, 13%, 1fr) }, ([Entrada], [Valor central (esperança)], [Incerteza-padrão], [Faixa · distribuição · procedência · fonte]),
        ..o.entradas.map(l => {
          // origem de trechos: a linha "Trecho k · <tipo>" antes das entradas do item
          // F5: o "Estação k" dentro da primeira linha da estação (numa linha própria ficava sozinho no pé da página)
          let junto = f5 and l.cabecalho != none
          let titulo = if l.cabecalho != none and not junto { (table.cell(colspan: 4, breakable: false, rotulo(l.cabecalho)),) } else { () }
          titulo + inteira((
            if junto { stack(spacing: 0.5em, rotulo(l.cabecalho), [#l.rotulo (#simb(l.simbolo, l.simbolo_texto))]) } else [#l.rotulo (#simb(l.simbolo, l.simbolo_texto))],
            l.valor,
            l.incerteza_padrao,
            pilha(l.faixa, l.distribuicao, l.procedencia, l.fonte, l.condicao, l.observacao, if l.ressalvas.len() > 0 { list(..l.ressalvas.map(cabe)) }),
          ), (l.procedencia, l.fonte, l.condicao, l.observacao, ..l.ressalvas).map(x => x.len()).sum())
        }).flatten(),
      )
    })
  }

  = Método
  #if d.modelo.grupos.len() > 0 or resposta != none {
    // com trechos (e na evitabilidade) a fórmula tem três linhas: o modelo e a fórmula na mesma página
    block(breakable: false, width: 100%, { ficha((("Modelo", d.metodo.modelo),)); formula(d.metodo.formula) })
  } else [
    #ficha((("Modelo", d.metodo.modelo),))
    #formula(d.metodo.formula)
  ]
  // a convenção das direções só no momentum (o ΔV também tem `principais`, sem direções)
  #if principais != none and "direcoes" in d {
    par[Direções medidas a partir da direção de aproximação do veículo 1, positivas no sentido anti-horário (vista de cima). PDOF: direção de onde vem a força sobre o veículo, a partir da direção de aproximação dele, positiva para a direita, como no relógio (0° de frente, 90° pela direita, −90° pela esquerda; 30° por hora).]
  }
  #par[Propagação de distribuições pelo método de Monte Carlo (JCGM 101:2008); conferência pela lei de propagação de incertezas (JCGM 100:2008).]
  #if d.metodo.referencias.len() > 0 [
    // F5: o título preso à primeira referência (sozinho no pé da página na energia com 6 estações)
    #if f5 { block(sticky: true, par(rotulo[Referências do modelo])) } else { par(rotulo[Referências do modelo]) }
    #for r in d.metodo.referencias [- #if f4 or f5 { com-link(r) } else { cabe(r) }]
  ]

  = Memória de cálculo
  #for p in d.memoria {
    block(breakable: false, width: 100%, above: 0.9em, {
      // fecho F4 (leve 10): na F4 o "v_c" da curva sai com o índice composto, como os símbolos com item ("v₁")
      par(justify: false)[*#p.descricao* #h(0.4em) #if f4 { show "v_c": [v#sub[c]]; text(fill: cinza, p.expressao) } else if f5 { show "v_EBS": [v#sub[EBS]]; text(fill: cinza, p.expressao) } else { text(fill: cinza, p.expressao) }]
      if f5 { formula-que-cabe(p) } else { formula(p) }
    })
  }
  #par(text(fill: cinza)[Os valores aparecem com seis algarismos significativos; a conta foi feita com a precisão inteira.])

  = Incerteza
  #let inc = d.incerteza
  #ficha((
    ("Iterações", inc.iteracoes),
    ("Válidas", inc.validas),
    ("Semente", inc.semente),
    ("Gerador", "ChaCha20 (RFC 8439), um subfluxo por entrada"),
    ("Motor de incerteza", "versão " + inc.motor),
  ), coluna: 4.2cm)
  // fecho F5 (pendência 7e): logo depois do intervalo, a oração do que ele não inclui (a mesma da seção 1)
  #let nao-inclui = inc.at("nao_inclui", default: none)
  #for s in inc.saidas.filter(s => s.principal) {
    tabela-mc(s)
    par[Intervalo de abrangência de 95 %, probabilisticamente simétrico (JCGM 101:2008, 7.7.2): #inc.intervalo]
    if nao-inclui != none { par(nao-inclui) }
    if inc.histograma != none { histograma(inc.histograma) }
  }
  #if principais != none {
    // momentum: os blocos da F0 por principal (Veículo 1, depois Veículo 2), com o título da saída
    for b in principais {
      tabela-mc(b.saida)
      par[Intervalo de abrangência de 95 %, probabilisticamente simétrico (JCGM 101:2008, 7.7.2): #b.intervalo]
      if nao-inclui != none { par(nao-inclui) }
      if b.histograma != none { histograma(b.histograma) }
      if b.balanco.len() > 0 {
        block(breakable: false, width: 100%, {
          heading(level: 2, "Balanço de incerteza · " + b.saida.rotulo)
          tabela-balanco-de(b.balanco)
        })
      }
      if b.gum != none {
        block(breakable: false, width: 100%, {
          heading(level: 2, "Propagação analítica (GUM) · " + b.saida.rotulo)
          par[Incerteza-padrão combinada u#sub[c] = #(b.gum.incerteza + ";") incerteza expandida U = k·u#sub[c] com fator de abrangência k = 1,96 (distribuição normal admitida): de #b.gum.minimo a #b.gum.maximo.]
        })
      }
    }
    let pv = inc.at("por_veiculo", default: none)
    if pv != none {
      block(breakable: false, width: 100%, {
        heading(level: 2, "Por veículo")
        tabela((auto, 1fr, 1fr), ([Veículo], [ΔV], [PDOF]), ..pv.linhas.map(l => (l.veiculo, l.dv, l.pdof)).flatten())
        if pv.energia != none { block(above: 0.9em, cabe(pv.energia)) }
      })
    }
  }
  #if inc.at("distancias", default: none) != none { tabela-grupo(inc.distancias, folga: 4pt) }
  #let tabela-balanco() = tabela((1fr, auto, auto, auto, auto), ([Entrada], [Incerteza-padrão], [Coeficiente de sensibilidade], [Contribuição], [Fração]),
    ..inc.balanco.map(b => ([#b.rotulo (#simb(b.simbolo, b.simbolo_texto))], b.incerteza, b.sensibilidade, b.contribuicao, b.fracao)).flatten(),
  )
  // evitabilidade: as sete linhas numa página (sem isso, uma linha ficava sozinha no pé da página)
  #if inc.balanco.len() > 0 and resposta != none {
    block(breakable: false, width: 100%)[
      == Balanço de incerteza
      #tabela-balanco()
    ]
  } else if inc.balanco.len() > 0 [
    == Balanço de incerteza
    #tabela-balanco()
  ]
  #if inc.gum != none [
    == Propagação analítica (GUM)
    #par[Incerteza-padrão combinada u#sub[c] = #(inc.gum.incerteza + ";") incerteza expandida U = k·u#sub[c] com fator de abrangência k = 1,96 (distribuição normal admitida): de #inc.gum.minimo a #inc.gum.maximo.]
  ]
  #if inc.probabilidades.len() > 0 [
    == Probabilidade
    #for p in inc.probabilidades { block(cabe(p)) }
  ]
  #let tabelas-virada() = for v in inc.viradas {
    par(justify: false, text(fill: cinza, v.condicao))
    tabela((1fr, auto, auto), ([Entrada], [Faixa], if v.at("coluna", default: none) == none [Vira em] else { v.coluna }),
      ..v.linhas.map(l => ([#l.rotulo (#simb(l.simbolo, l.simbolo_texto))], l.faixa, l.vira)).flatten(),
    )
  }
  // evitabilidade: uma condição só (o critério), sete linhas: inteira numa página
  #if inc.viradas.len() > 0 and resposta != none {
    block(breakable: false, width: 100%)[
      == Ponto de virada
      #tabelas-virada()
    ]
  } else if inc.viradas.len() > 0 and inc.histograma == none and principais == none [
    // P-1: sem o histograma a página quebra noutro ponto; cada condição sai inteira, presa ao título (com
    // histograma, o caminho de antes: os mesmos bytes)
    == Ponto de virada
    #for v in inc.viradas {
      block(breakable: false, width: 100%, {
        par(justify: false, text(fill: cinza, v.condicao))
        tabela((1fr, auto, auto), ([Entrada], [Faixa], [Vira em]),
          ..v.linhas.map(l => ([#l.rotulo (#simb(l.simbolo, l.simbolo_texto))], l.faixa, l.vira)).flatten(),
        )
      })
    }
  ] else if inc.viradas.len() > 0 [
    == Ponto de virada
    #tabelas-virada()
  ]
  #if inc.falhas.len() > 0 [
    == Iterações fora do domínio
    #tabela((1fr, auto), ([Motivo], [Iterações]), ..inc.falhas.map(f => (f.texto, f.n)).flatten())
  ]
  #for s in inc.saidas.filter(s => not s.principal) { tabela-mc(s) }
  #for g in inc.grupos_de_saidas { if f4 { tabela-grupo(g, folga: 4pt) } else { tabela-grupo(g) } }

  = Avisos e ressalvas
  #tabela-ou([Nenhum aviso.], d.avisos.map(a => inteira((
    a.nivel,
    pilha(
      a.texto,
      if a.entrada != none [#text(fill: cinza)[Entrada:] #a.entrada],
      if a.origem != none [#text(fill: cinza)[Cálculo de origem:] #cabe-linha(a.origem)],
      if a.ciente_em != none { text(fill: cinza)[ciente em #a.ciente_em] },
    ),
  ), if a.origem != none { a.origem.len() } else { 0 })), (auto, 1fr), ([Nível], [Aviso]))

  = Identificação
  #ficha(d.identificacao.map(p => (p.at(0), p.at(1))), coluna: 4.2cm)

  #if quem.len() > 0 {
    v(1.6cm)
    align(center, block(width: 8cm, breakable: false, {
      line(length: 100%, stroke: 0.5pt)
      v(-0.4em)
      quem.join(linebreak())
    }))
  }
]
