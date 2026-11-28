# Manual do SICRO 5.0 — Suíte Pericial

> **Para quem é este manual:** peritos criminais e equipe técnica que usam o
> SICRO no dia a dia. Ele ensina, módulo por módulo, **o que cada parte faz
> e como usar** — com passos, dicas e os limites honestos de cada ferramenta.
>
> **O que é o SICRO 5.0:** uma suíte pericial **desktop, 100% offline**, para
> Windows e Linux, enxuta e objetiva: **Croquis**, **Vídeo e Áudio** e
> **Imagens**, com a **integridade** de todas as evidências do caso. O laudo
> continua no Word ou no LibreOffice; o SICRO entrega as figuras e as medições.
>
> **Princípio que rege tudo (§13):** o SICRO é uma **ferramenta de apoio**. Ele
> organiza, mede, calcula e documenta — mas **nunca conclui no seu lugar e nunca
> inventa prova**. O original nunca é alterado, tudo é reproduzível, e a palavra
> final é sempre do perito.
>
> **Vindo do 3.x?** Dossiê, Laudos, Documentoscopia e Estatísticas saíram. Os
> casos antigos abrem normalmente; o que esses módulos guardaram continua no
> disco e aparece na Integridade.

---

## Sumário

1. [Conceitos fundamentais](#1-conceitos-fundamentais)
2. [A janela e a navegação](#2-a-janela-e-a-navegação)
3. [Início (Home)](#3-início-home)
4. [Integridade](#4-integridade)
5. [Croquis](#5-croquis)
6. [Imagens](#6-imagens)
7. [Vídeo e Áudio](#7-vídeo-e-áudio)
8. [Edição](#8-edição)
9. [Reconstrução](#9-reconstrução)
10. [Configurações](#10-configurações)
11. [Fluxo ponta a ponta](#11-fluxo-ponta-a-ponta)
12. [Limites honestos (§13)](#12-limites-honestos-13)
13. [Glossário e extensões de arquivo](#13-glossário-e-extensões-de-arquivo)

---

## 1. Conceitos fundamentais

Antes de entrar nos módulos, três ideias explicam **como o SICRO pensa**.

### 1.1 Ocorrência = workspace `.sicro`

Cada caso é uma **pasta `.sicro`** autocontida no seu computador. O nome da
pasta é o nome do caso (`Acidente BR-156.sicro`; sem nome,
`Caso de 13-11-2026.sicro`; repetido ganha `.2`, `.3`…). Renomear o caso depois
não renomeia a pasta. Dentro dela há só três pastas:

- **`Exportações/`**: o que o SICRO produziu (PNG dos croquis, vídeos de
  edições e trechos, imagens tratadas, laudos, relatórios e backups).
- **`Mídias/`**: o que você trouxe (vídeos, imagens, áudios e anexos originais).
- **`Sistema/`**: o resto (banco SQLite, manifesto, croquis, dossiê, cache e logs).
  Não mexa aqui.

Casos criados em versões antigas (com `cache`, `croquis`, `videos`… soltos na
raiz) são reorganizados sozinhos na primeira vez que são abertos; nada é apagado.
Backups antigos também são reorganizados ao restaurar.

- **Autocontido:** mover a pasta `.sicro` move o caso inteiro.
- **A verdade está no disco:** o app é só a janela que lê e edita esses arquivos.
- **Um caso por máquina:** evite abrir o mesmo `.sicro` em dois PCs ao mesmo
  tempo. Para transportar um caso, use o **backup** (item 3.5), não a cópia da
  pasta viva.

### 1.2 Offline por design

O SICRO funciona **sem internet**. Não há servidor central, login na nuvem nem
sincronização automática. As únicas coisas que tocam a rede são opcionais e
explícitas: importar vias do OpenStreetMap (Croqui), baixar o motor de IA da
degravação (Configurações) e a verificação de versão nova, descrita abaixo.
Nenhum dado do caso sai do computador.

**Atualização.** Alguns segundos depois de abrir, o SICRO pergunta ao GitHub se
há versão nova. Se houver, aparece um aviso com as novidades e o botão
**Atualizar agora**: no Windows ele baixa o instalador, confere a assinatura,
instala e reabre sozinho. No Linux (.deb) o aviso abre a página de download e
você instala por cima. **Depois** adia até a próxima abertura. Para conferir na
hora: Ajuda → **Verificar atualizações**, no rodapé do índice.

> 💡 **Por que isso importa:** dado pericial fica sob seu controle, no seu disco.
> A redundância em nuvem é feita por **backup** (um arquivo único), nunca
> sincronizando o banco vivo — sync pode corromper o SQLite.

### 1.3 Integridade e original intacto

- Cada arquivo de evidência tem **hash SHA-256** registrado. Se alguém alterar
  o arquivo por fora, o SICRO detecta (a integridade "não bate").
- **O original nunca é alterado.** Tratar uma foto, aplicar filtro, recortar um
  áudio ou exportar um trecho de vídeo — tudo isso gera **derivados**; o
  original permanece com seu hash, na custódia.
- **Reprodutível:** as operações ficam registradas (pilha de filtros, histórico)
  e podem ser refeitas igual.

---

## 2. A janela e a navegação

### 2.1 Barra de título

No topo, uma **barra escura** com a marca SICRO à esquerda e os botões de
**minimizar / maximizar / fechar** à direita. Você arrasta a janela por ela e
redimensiona pelas bordas, como qualquer janela.

### 2.2 Trilho lateral (esquerda)

A coluna à esquerda é a navegação principal. Ela fica visível no Início e nas
listas; com um croqui, vídeo, áudio ou imagem aberto ela se recolhe para sobrar
tela, e volta quando o mouse encosta na borda esquerda (dá para trocar de módulo
dali, sem voltar). Em **Módulos**:

- **Início** — nome do caso e os três módulos; abre ou cria um caso e já entra
  (e, pelo menu ⋯ do caso, a **Integridade**).
- **Croquis** — viário, corporal e planta baixa.
- **Vídeo e Áudio** — análise de vídeo e de áudio, em duas abas.
- **Imagens** — editor de imagem pericial.
- **Reconstrução** — cálculo de velocidade (frenagem, guinada e momentum), da
  velocidade crítica de uma curva, de evitabilidade e da severidade do impacto
  (energia de deformação e ΔV), com incerteza, a partir das medidas do caso.

Abaixo, separados: **Configurações** e **Ajuda** (este manual).

No rodapé do trilho: o **card do perito** (puxado de Configurações → Perfil), o
indicador **Local · Offline** e a **versão** do app.

### 2.3 Barra de status (rodapé)

Mostra o contexto atual (workspace ativo, modo de trabalho, contadores). Em
módulos com tela (imagem, croqui) ela também traz controles de **zoom**.

### 2.4 Barra do topo

Mostra onde você está (módulo e ocorrência ativa). No módulo **Vídeo e Áudio**
ela traz as abas **Vídeos | Áudios** — o módulo lembra a última aba usada.

> ⚠️ **Quase tudo exige uma ocorrência ativa.** Sem um caso aberto, os módulos
> ficam em modo "vazio" pedindo que você crie ou abra uma ocorrência.

---

## 3. Início (Home)

**Para que serve:** responder uma pergunta só — *o que você vai fazer agora?*
Um nome para o caso, os três módulos e os casos recentes. O SICRO não é um
cadastro: é a bancada.

### 3.1 O que tem na tela

- **Sem caso aberto:** o campo **Nome do caso** e, abaixo, os três módulos
  (**Croqui**, **Vídeo e Áudio**, **Imagem**). Clicar num módulo **cria o caso e
  já entra nele**. **Enter** no nome abre no Croqui.
- **Com caso aberto:** o **nome do caso** no topo (clique nele para editar os
  dados), a data de criação e a pasta; os três módulos mostram quantos croquis,
  vídeos, áudios e imagens o caso tem — clicar entra direto.
- **Menu ⋯** ao lado do nome: *Dados do caso*, *Abrir pasta*, *Integridade*,
  *Gerar backup*, *Concluir* (ou *Reabrir*) *caso*, *Fechar caso* e *Excluir do
  disco*.
- **Casos recentes** (ou **Outros casos**, com um aberto): uma linha por caso,
  com a última abertura. Clicar **abre o caso e volta ao módulo em que ele foi
  trabalhado por último** (se nunca foi, fica no Início com os módulos). A busca
  só aparece quando a lista passa de 8 casos. O **⋯** da linha traz *Abrir
  pasta*, *Tirar da lista* e *Excluir do disco*.
- **Rodapé:** *Abrir pasta .sicro…* e *Importar .sicroapp…*.

### 3.2 Criar um caso

1. Digite um nome (ex.: *Laudo 63404/26, Km 09 Duca Serra*). É opcional — sem
   nome, o caso se chama *Caso de dd/mm/aaaa* até você dar um.
2. Clique no módulo por onde quer começar (ou **Enter** para o Croqui).

O caso é criado na pasta local padrão (`SICRO/Casos`) e o nome vira o nome da
pasta `.sicro`. Protocolo, ofício, BO, tipo de perícia, município e peritos são
**opcionais**: entram depois, em **⋯ → Dados do caso** (ou clicando no nome).

### 3.3 Abrir um caso

- **Pela lista:** clique no nome do caso.
- **Por pasta:** *Abrir pasta .sicro…* no rodapé e navegue até a pasta `.sicro`
  (serve para casos em outra pasta ou vindos de outro computador).

### 3.4 Importar de outro computador (`.sicroapp`)

Casos coletados no **SICRO Operacional** (campo/mobile) chegam como um pacote
`.sicroapp`. As fotos do pacote viram as **Fotos do caso**, usadas pelas Imagens
e como fundo do croqui.

1. *Importar .sicroapp…* no rodapé do Início.
2. Selecione o arquivo (`.sicroapp` ou `.sicrocampo` legado).
3. O SICRO valida o ZIP, confere os hashes das fotos, cria um novo workspace e
   copia tudo. Ao final, mostra um **relatório de importação** (fotos
   importadas, hashes OK/divergentes, avisos).
4. Clique **Abrir ocorrência importada**.

### 3.5 Backup

1. Com um caso aberto, **⋯ → Gerar backup**.
2. O SICRO compacta todo o workspace num arquivo único **`.sicrobackup`** (ZIP
   com hash), salvo dentro do próprio caso.
3. Esse arquivo é o que você leva para a nuvem ou HD externo — seguro contra
   corrupção por sync.

Para copiar **todos** os casos de uma vez (incremental) e para **restaurar** um
backup, use **Configurações → Backup geral** (item 9).

### 3.6 Integridade

**⋯ → Integridade** abre a tela de **Integridade** do caso (item 4).

> ⚠️ **§13:** *Excluir do disco* apaga **permanentemente** a pasta `.sicro`
> (croquis, vídeos, áudios, fotos, tudo). É irreversível — só confirme com
> certeza. *Tirar da lista* só esconde o caso da lista; a pasta continua no
> disco e volta ao ser aberta de novo.

---

## 4. Integridade

**Para que serve:** é a camada de **confiança** do caso — a Central de Provas.
Abre pelo menu **⋯ → Integridade** do Início. Agrega tudo o que o caso guarda
(fotos, croquis, vídeos, quadros, áudios, imagens tratadas) e confere no disco.

- **Resumo:** contadores por tipo + status geral (íntegro / atenção / crítico).
- **Abas por tipo** (Fotos, Croquis, Vídeos, Frames, Áudios, Imagens; troque com
  Ctrl + PgUp / PgDn): inspeciona
  cada evidência, abre o arquivo, revela na pasta, copia referência.
- **Integridade:** roda a verificação **leve** (existência + caminho) ou
  **profunda** (recalcula SHA-256). Mostra item a item: OK, arquivo ausente,
  sidecar ausente, hash divergente, link quebrado ou caminho inseguro.
- **Gerar relatório de integridade:** salva um HTML auditável na pasta do caso.

> ⚠️ **§13:** a Integridade é **somente leitura** — ela enxerga e verifica,
> nunca altera. É a ferramenta para conferir as provas **antes** de usá-las no
> laudo.
>
> Casos do 3.x que tinham laudos ou documentos continuam com esses arquivos no
> disco: eles aparecem em **Todas** e entram na verificação normalmente.

---

## 5. Croquis

Sob a umbrella **Croquis** há **três tipos**, cada um com seu editor:

| Tipo | Para quê |
|---|---|
| **Viário** | Cena de trânsito: vias, rotatórias, veículos, vestígios, medidas. |
| **Corporal** | Lesões no corpo (entrada/saída de PAF, arma branca, etc.) com legenda. |
| **Planta** | Planta baixa de imóvel/cena: paredes, portas, mobília, vestígios. |

Em todos: você cria pela lista de croquis (cada tipo tem seu botão e um selo de
cor), desenha/anota, e exporta um **PNG técnico** (com o tipo do croqui, escala, dados da
ocorrência e data; o título do croqui não sai no PNG) ou um **PNG limpo** (para colar no corpo do laudo, no Word).

### 5.1 Croqui viário

- **Trilho e prateleira:** à esquerda, um trilho com ícone e nome. Em cima, as
  ferramentas diretas: Selecionar, Pan, **Cota**, **Escala**, **R1** (vermelho)
  e **R2** (azul). Abaixo, os grupos: **Via** (urbana, avenida, rodovia, terra,
  estacionamento, rotatória), **Veículos**, **Viaturas**, **Vestígios**,
  **Mobiliário**, **Pessoas** e **Anotação**. Clicar num grupo abre a
  **prateleira** com miniaturas reais; **arraste** uma para a cena e solte onde
  quiser, ou **clique** nela e depois na cena. A prateleira fecha ao inserir
  (o alfinete a mantém aberta; Esc fecha). **Imagem** e **Editar** reúnem fundo,
  importações, desfazer/refazer, duplicar e excluir.
- **Linhas, cota e vias** desenham-se **arrastando** na cena (aperte onde começa,
  solte onde termina) ou com dois cliques; soltas da prateleira, nascem com
  10 m e as pontas prontas para ajuste.
- **Exportar:** um botão, duas opções. **PNG técnico** (com carimbo, para
  anexar) ou **PNG limpo** (só o desenho, para o corpo do laudo). Ao terminar,
  a pasta abre com o arquivo exportado.
- **Fundo da cena:** importe uma foto, use uma das **Fotos do caso**, ou **importe de drone**
  (com correção de lente e recorte). Dá para bloquear, ajustar opacidade e
  centralizar o fundo.
- **Importar OSM:** trechos da mesma rua que seguem em linha viram uma via só.
  Traz o traçado real das vias do OpenStreetMap por
  coordenada + raio.
- **Inspector:** uma coisa por vez. Com um objeto selecionado, só as
  propriedades dele; sem seleção, a **folha e grade**, o **estilo das vias**,
  a escala e as camadas.
- **Rótulos soltos:** o nome do veículo (V1), do referencial (R1), do vestígio
  e o valor da cota são arrastáveis para onde ficar legível, com tamanho, cor e
  rotação próprios no Inspector (**Reto** deixa na horizontal, **Na linha** faz o
  valor da cota acompanhar a inclinação, **Voltar ao lugar** desfaz o arrasto).
- **Folha e grade:** a folha (retângulo com a grade) é exatamente o que vai
  para o PNG, independente do zoom. Com a escala definida, tamanho em metros
  (presets de 25 × 18 a 200 × 141 m), grade em metros, **Folha aqui** (centraliza
  a folha no que está na tela) e **Ajustar à cena**. A resolução do PNG (A4 a 200/300 dpi, A3, A2) fica no mesmo lugar.
- **Estilo das vias** (Inspector): o croqui nasce em **planta técnica** —
  asfalto claro, meio-fio preto, calçada hachurada, sinalização conforme o
  CONTRAN (amarela separa sentidos, branca separa faixas do mesmo sentido),
  tracejado em metros. Dá para trocar para **P&B** (impressão) ou **Escuro**
  (o visual antigo) e ajustar cores, espessuras, calçada e cadência do traço.
  Vale para o croqui inteiro e para o PNG exportado.
- **Cada via** tem: largura da pista, **eixo** (amarela dupla, tracejada,
  contínua + tracejada, branca ou sem), **faixas por sentido** (automático ≈
  3,5 m ou fixo), **acostamento** (com linha de bordo branca) e **calçada**
  (padrão do croqui ou própria). A rotatória ganha ilha, faixas do anel e a
  linha de **dê a preferência** nas entradas, sozinha.

> 💡 No editor o OSM aparece como **mapa de referência**; o render final do croqui
> é a geometria técnica (vias, eixos, marcações) — o preview do mapa ≠ o desenho
> final.

#### Passo a passo (viário)
1. Croquis → **Croqui viário**, dê um título.
2. (Opcional) Importe o fundo (foto/drone) ou as vias do OSM.
3. **Definir escala** com uma distância conhecida.
4. Desenhe vias, posicione veículos e marque vestígios.
5. Meça o que precisar.
6. **Exportar PNG técnico** (ou **PNG limpo**) e insira a figura no laudo.

### 5.2 Croqui corporal

- Escolha a prancha (corpo completo, anterior, posterior, cabeça).
- Selecione o **tipo de lesão** e clique no corpo — o marcador é numerado
  automaticamente.
- No inspector, preencha região anatômica, lateralidade, instrumento/meio,
  dimensões e observação.
- A **legenda** é gerada sozinha (numerada).
- **Exportar** oferece dois PNGs, e a pasta abre com o arquivo marcado:
  **técnico**, com cabeçalho, numeração do POP, listas de regiões e legenda; ou
  **limpo**, só a imagem com as lesões marcadas, para o corpo do laudo.

### 5.3 Croqui de planta

O editor foi refeito na 5.0, no mesmo jeito do croqui viário: paleta à
esquerda, inspetor à direita (uma coisa por vez), a roda move a vista e
Ctrl com a roda dá zoom no ponteiro. Tudo é medido em metros.

- **Cômodo:** arraste um retângulo e nascem as quatro paredes, com nome e
  área. A medida que aparece enquanto você arrasta já é a interna. Cômodos
  vizinhos dividem a mesma parede. Duplo clique num espaço fechado por paredes
  cria o cômodo; duplo clique num cômodo renomeia.
- **Parede:** clique ponto a ponto, em cadeia. Digite a medida interna e Enter
  para a parede sair no tamanho certo. Shift trava em 0, 45 e 90 graus; Alt
  desliga o ímã. Duplo clique ou Esc termina. Paredes se juntam nos cantos e
  em T sozinhas. A parede selecionada mostra a medida interna: clique nela
  para digitar outra, e a parede vizinha anda junto.
- **Aberturas:** porta, porta dupla, de correr, janela, basculante e vão.
  Leve até a parede: ela encaixa, recorta a parede e mostra as distâncias até
  os cantos. Abre para o lado em que está o ponteiro; Espaço inverte.
- **Mobília, estrutura e externo:** símbolos de arquitetura. Perto de uma
  parede a peça encosta e gira junto (Alt solta). R gira 90 graus.
- **Vestígio:** marcadores A, B, C (ou 1, 2, 3) em sequência. Cada um é medido
  até as duas paredes mais próximas, ou até dois cantos, e a medida entra na
  legenda com o nome da parede pela rosa dos ventos (norte, sul, leste,
  oeste).
- **Pessoa** (em pé ou caída), **Trajetória**, **Cota** e **Texto**.
- **Fundo:** foto do croqui feito no local ou planta do imóvel para decalcar,
  com escala por dois pontos. Não sai no PNG.
- **Folha:** A4 ou A3, deitada ou em pé, na escala escolhida (1:50 a 1:200),
  ou de tamanho livre. "Folha em volta da planta" escolhe a menor escala que
  cabe e centraliza.
- **Exportar:** **PNG técnico** com cabeçalho (sem título), cotas externas,
  legenda dos vestígios, tabela de áreas e escala gráfica; ou **PNG limpo**,
  só o desenho. A pasta abre com o arquivo marcado.
- Paredes, portas e janelas guardam altura e peitoril, para um 3D no futuro.
- Plantas feitas antes da 5.0 não abrem no editor novo; o arquivo continua no
  caso.

> ⚠️ **§13 (todos os croquis):** o croqui é o **esquema técnico do perito**. O
> SICRO desenha o que você marca — não infere posições, medidas, ângulos nem
> trajetórias. As medidas/escala valem conforme o seu levantamento.

---

## 6. Imagens

**Para que serve:** editor de imagem **pericial e não-destrutivo** — realça,
mede, anota e analisa, **sem nunca alterar o original**.

### 6.1 Criar uma análise

No módulo **Imagens**, clique **Nova análise** e escolha a origem: uma das
**Fotos do caso**, um **quadro coletado de vídeo**, ou um **arquivo do disco**. O
original é copiado e "hasheado"; todo o trabalho fica numa pilha por cima.

### 6.2 O editor

- **Canvas** com zoom até nível de pixel e réguas ao vivo (em px ou em unidade
  real, se você calibrar a escala).
- **Ferramentas** (trilha da esquerda, com nome embaixo do ícone): navegar,
  seleção (retângulo, elipse, laço, poligonal, magnética), anotar, medir,
  proteger (tarja) e recortar.
- **Painel direito** de altura inteira, com um trilho de ícones na borda:
  **Filtros** (padrão), **Camadas** (camadas e objetos), **Análise** e
  **Histórico**. Um painel por vez.
- No topo: **Comparar** (original × filtrado, com divisória arrastável; segurar
  a tecla **\\** mostra o original inteiro) e **Metadados**.

### 6.3 Bancada de filtros

- **Pilha de filtros:** o painel direito é a pilha, aplicada de cima para baixo.
  O primeiro cartão é **Ajustes** (brilho, contraste, gama, saturação, matiz,
  canais R/G/B, tons de cinza, inverter); cada filtro é um cartão com os
  controles ali mesmo, para ligar/desligar, mudar de ordem, remover e aplicar
  **na imagem inteira ou só na seleção**. O original nunca muda.
- **+ Filtro** abre a galeria por cima da imagem, com **miniaturas da sua
  imagem já filtrada** (miniaturas grandes, com a descrição inteira) por cada um dos filtros (bordas, suavização, realce,
  morfologia, geometria, tonal, canais e **forenses**: ELA, decorrelation
  stretch, gradiente de luminância), com busca e uma nota de para que serve.
- **Receitas:** "Placa no escuro", "Bordas e marcas" e "Adulteração (ELA)"
  montam pilhas prontas; **Salvar como receita** guarda a pilha atual com um
  nome, disponível em qualquer caso.
- **Super-resolução** (no fim do painel): amplia 2x ou 4x a imagem inteira ou só a
  seleção com a rede Real-ESRGAN, baixada em **Configurações → IA (local)**. Gera um
  arquivo novo em `imagens/realce` (SHA-256 e parâmetros num `.json`) que pode virar uma
  imagem do caso. **A rede pode inventar detalhe**: não use para identificação sem o
  original ao lado. Ver 7.4.2.

### 6.4 Análise e metadados

- **Histograma** + estatísticas por canal, resumo dos metadados e custódia.
- **Metadados** (botão no topo): todos os campos que o **exiftool** lê (numa
  foto de drone, mais de 150), em português, por grupo, com filtro e cópia em
  texto; cartões de resumo de captura, câmera, local, voo (DJI) e integridade
  (MD5, SHA-1, SHA-256, SHA3-256). O exiftool vem com o SICRO no Windows e no
  AppImage; no .deb e no .rpm é dependência do pacote.

### 6.5 Anotar e medir

- Anotações: seta, linha, retângulo, elipse, texto, marcador numerado, polígono,
  ângulo, mão livre.
- **Proteger (tarja):** desfoque, pixelização ou tarja preta, em elipse,
  retângulo ou **forma livre** (arraste para desenhar o contorno). Com a tarja
  selecionada, **Tornar moldável** transforma elipse/retângulo em dezenas de
  pontos, e cada ponto branco pode ser puxado para ajustar o contorno. A tarja
  moldável não tem alças de canto: arraste pelo meio para mudar de lugar e pelos
  pontos para mudar a forma. A prévia na tela é aproximada; o arquivo exportado
  aplica o efeito em resolução cheia.
- **Definir escala** (2 pontos + distância real) habilita medições em unidade
  real: distância, **área e perímetro** (polígono), **ângulo**.

### 6.6 Relatório e exportação

- **Relatório** gera um HTML/PDF com origem, hash, metadados, anotações e a
  pilha de filtros.
- **Exportar** gera a imagem tratada (com proveniência e hash) para inserir no
  laudo.

> ⚠️ **§13:** o original **nunca** é alterado — tudo é pilha reversível. Mapas e
> realces (ELA, etc.) são **indícios** que exigem exame humano; nada conclui
> sozinho.

---

## 7. Vídeo e Áudio

**Para que serve:** tudo o que é mídia do caso num módulo só. Na aba **Vídeos**:
registrar vídeos com integridade, analisar quadro a quadro, marcar eventos,
coletar quadros, comparar câmeras, exportar trechos e **medir velocidade e
distância**. Na aba **Áudios**: importar ou extrair dos vídeos, **realçar para
escuta**, analisar e **degravar**.

### 7.1 As duas abas

No trilho lateral há uma entrada só, **Vídeo e Áudio**. As abas **Vídeos |
Áudios** ficam na barra do topo, e o módulo volta sempre para a última aba
usada. As duas abas são **irmãs** — o mesmo material visto por dois lados:

- **Vídeo aberto → aba Áudios:** abre o áudio **desse vídeo**, no mesmo instante
  em que o vídeo estava. Se o áudio ainda não foi extraído, o SICRO extrai na
  hora (WAV com hash, ligado ao vídeo de origem). Se o vídeo não tem trilha de
  áudio, a aba avisa.
- **Áudio de um vídeo → aba Vídeos** (ou o botão **"do vídeo …"** no cabeçalho do
  áudio): reabre o vídeo de origem no instante em que o áudio estava.
- O vídeo aberto **continua aberto** ao ir e voltar entre as abas.

O instante leva em conta onde a trilha de áudio começa dentro do arquivo de
vídeo, então vídeo e áudio apontam para o mesmo momento.


### 7.2 Importar e player

- **Adicionar vídeo** importa o arquivo (mp4, mov, mkv, avi, webm, m4v), extrai
  metadados técnicos (codec, resolução, fps, duração) e calcula o **SHA-256**.
  Arquivo de gravador (DVR) entra por uma cópia de trabalho (8.1).
  Na lista, clique no cartão (ou em **Abrir**) para analisar.
- **Vídeos do caso em abas:** no topo da análise fica uma aba por vídeo (miniatura,
  nome e duração; a do vídeo na tela fica destacada). Um clique troca de vídeo e
  cada um volta ao instante em que estava; **Ctrl + PgUp / PgDn** alternam pelo
  teclado. **+ Adicionar** (ou **Ctrl + Shift + O**) registra um ou vários vídeos sem
  sair da análise e já abre o novo. Botão direito numa aba → **Comparar lado a
  lado com o atual**. A aba **Áudios** sempre leva ao áudio do vídeo que está na
  tela (7.1).
- O player tem timeline, controle de velocidade e atalhos de navegação por frame:
  - **J / K / L** como nos editores: L toca à frente, J em ré, K pausa;
    repetir J ou L acelera **1× → 2× → 4× → 8×**. **↑ / ↓** escolhem de
    **0,1× a 8×**.
  - **Arraste** na linha do tempo (a imagem acompanha). **Ctrl + roda do mouse**
    ou **= / − / 0** aproximam/afastam a linha do tempo — no máximo, um risco
    por quadro; aproximada, aparece uma faixa de visão geral para mover a janela.
  - **Altura da linha do tempo:** arraste o **puxador na borda de cima** dela
    (para cima = mais alta, até ~4× a padrão); duplo clique volta ao padrão. Também
    no botão direito da linha do tempo. A altura fica lembrada e vale também na
    comparação de câmeras.
  - A **legenda de atalhos** sobre o vídeo começa escondida: o botão de teclado
    na barra de controles mostra/esconde.
  - **I / O** marcam entrada e saída de um trecho, que passa a **repetir**
    (Ctrl+L liga/desliga, Alt+X limpa, Shift+I / Shift+O vão às pontas).
  - **Shift + ↑ / ↓** pulam para o evento anterior / seguinte.
  - **Ctrl + G** (ou clique em "tempo atual") abre o **ir para**: digite um tempo
    (`12.48`, `00:12.480`, `1:02:03`) ou um quadro (`#312`), pelo número real
    do quadro (7.2.1).
  - O SICRO **lembra onde você parou** em cada vídeo. Vídeo recortado cujo 1º
    quadro vem depois do 0:00 abre direto nele (**Home** volta ao 1º quadro).
  - **F**, duplo clique no vídeo ou o botão ⛶ entram em **tela cheia** com os
    controles e atalhos funcionando (Esc sai).
  - **Lupa:** a roda do mouse sobre o vídeo aproxima no ponto do cursor (até 8×);
    aproximado, arraste para mover. **Ctrl + = / − / 0** também. Só de tela.
  - **Ajustes de tela** (botão de controles deslizantes): brilho, contraste e
    gama para imagem escura. **A** liga/desliga para comparar com o original.
    Não alteram o vídeo, os quadros coletados nem as medições.
  - **Som:** botão de volume e **Ctrl+M** (mudo), **Ctrl + ↑ / ↓** (volume). O
    SICRO lembra o volume. Vídeo sem trilha de áudio deixa o controle apagado.
  - **M** marca um evento no tempo atual (categoria "outro" — renomeie depois).
  - **Ctrl + Shift + C** (ou "copiar") copia o tempo no formato de laudo:
    `00:00:12,480 (quadro 313) — relógio da câmera: 03:36:08 de 02/08/2026`.
  - **Relógio da câmera:** pare num quadro, clique em "relógio da câmera" e
    digite o horário que a câmera imprime (e a data, se houver). A partir daí o
    SICRO mostra o horário da câmera em qualquer instante, põe esse horário no
    nome dos quadros coletados e dos marcadores. O vínculo fica gravado no caso,
    com registro na trilha de operações.
  - **Sequência de quadros** (**Ctrl+2** ou "Sequência…"): coleta N quadros
    seguidos (ou de k em k) a partir do atual — útil para a aba Velocidade.
  - **Comparar câmeras** (botão no topo): dois vídeos da ocorrência lado a lado,
    cada um com a sua linha do tempo, controles, lupa, ajustes de tela, "Coletar
    frame" e a faixa do seu storyboard. O lado **ativo** (contorno dourado; clique
    nele ou **Tab**) recebe o teclado. Ache o mesmo acontecimento nas duas e
    clique em **Vincular**: o SICRO guarda a diferença e passa a mover as duas
    juntas (ajuste fino ±1 quadro / ±1 s). Vinculadas, **Ctrl+1** coleta o **par**
    (um quadro no storyboard de cada vídeo). **pelo relógio** vincula pelo relógio
    da câmera quando os dois têm.
  - **Exportar trecho** (tesoura na barra, com o trecho I/O marcado): grava uma
    CÓPIA do trecho como vídeo novo do caso, com hash próprio, JSON ao lado e
    registro na trilha — o original não muda. **Sem recompressão** (padrão):
    quadros idênticos ao original, começando no quadro-chave anterior à entrada
    e podendo levar alguns quadros depois da saída (o SICRO informa quanto).
    **Recomprimir**: exatamente os quadros marcados, mas a imagem é recodificada.
    O trecho aparece na lista como "trecho de …" e abre com o link para a origem.
  - **Botão direito:** menus do SICRO no vídeo (tocar, tela cheia, coletar,
    sequência, evento, copiar tempo, trecho, lupa, ajustes, relógio), na linha do
    tempo (ir para / marcar entrada ou saída aqui, zoom) e nos quadros do
    storyboard (ver grande, ir para, copiar tempo, remover). O menu de navegador
    não aparece mais (só nos campos de texto, para copiar e colar).
  - **Storyboard:** miniaturas P / M / G, divisória arrastável para alargar o
    painel da direita (duplo clique volta ao padrão) e **tela grande** (botão ⤢ ou
    duplo clique num quadro): ← / → navegam, Enter leva o player ao quadro, Esc
    fecha.
- A **lista de vídeos** mostra uma miniatura de cada câmera (gerada uma vez e
  guardada no cache do SICRO — o caso não muda).
- **Coletar frame** salva um PNG do quadro que está na tela naquele instante —
  exatamente o mesmo que o player mostra — com o tempo real desse quadro (vira
  "storyboard" e pode ilustrar o laudo). A imagem também vai para a área de
  transferência (7.2.2).

### 7.2.1 Número do quadro

- Ao lado do **tempo atual** fica o **quadro**: a posição do quadro na tela
  dentro do arquivo, contando o primeiro como 1. Vale também para vídeo com
  ritmo irregular de quadros.
- Ao abrir um vídeo, o SICRO lê a lista de quadros em segundo plano. Até
  terminar, o número aparece com **≈** (estimado pela taxa de quadros); depois o
  **≈** some. O **≈** também aparece quando o instante cai bem na troca de um
  quadro para o seguinte.
- O passo de quadro anda um quadro de verdade por vez, para a frente e para
  trás.
- **Ir para** (**Ctrl + G**): `#N` leva ao quadro N.
- No storyboard e na tela grande, cada quadro coletado mostra o número dele
  (**quadro 313**). **≈** no cartão quer dizer que, no instante pedido, a tela
  mostrava outro quadro. O **copiar tempo** usa o mesmo número do cartão.
- **Vídeo em MPEG-TS ou MPEG-PS** (comum em gravadores): o número do quadro não
  aparece e `#N` não funciona. Nesses formatos o tempo do player não é o tempo
  do arquivo. Use o tempo.

### 7.2.2 Copiar o quadro coletado

1. Colete **um** quadro: **Coletar frame atual**, **Marcar este instante** (abas
   Velocidade e Distância) ou **Coletar frame** de um lado só no **Comparar
   câmeras**.
2. O SICRO grava o quadro no storyboard e copia a imagem para a área de
   transferência.
3. Cole no laudo (**Ctrl + V**).

Ícone ao lado do botão: prancheta verde = copiado; prancheta vermelha = não
copiado. Se não copiou, o quadro continua coletado.

Coleta em lote **não** copia: **Sequência…**, **Marcar 5 seguidos** e o par
(**Coletar par**, com os vídeos vinculados).

Para copiar de novo um quadro já coletado: botão **Copiar** (prancheta) no cartão
do storyboard, ou **copiar** na tela grande.

### 7.3 Eventos

Marque acontecimentos no tempo (colisão, frenagem, impacto, reação, semáforo,
mudança de faixa…), com título e — se quiser — um frame vinculado.

### 7.4 Velocidade e distância (fotogrametria)

1. **Calibre a cena** uma vez: escolha um método (plano de 4 cantos, linha de 2
   pontos, ou razão cruzada), marque os pontos num frame e informe a medida real.
2. **Velocidade:** marque a posição do veículo em vários frames → o SICRO calcula
   km/h. Se você informar as incertezas (σ), ele dá um **intervalo de confiança
   de 95%**.
3. **Distância:** marque 2 pontos num frame calibrado → distância em metros (com
   IC se informar σ).

> ⚠️ **§13:** velocidade e distância são **medições com incerteza**, exibidas de
> forma descritiva — **não são conclusão pericial**. Você marca cada ponto; o
> perito interpreta. (O acompanhamento automático da aba **Rastreio** não entra
> nestas contas.)

### 7.4.1 Rastreio (pessoas, veículos e manchas)

Numera o que aparece na cena e desenha um **número**, uma **seta** e uma **caixa fina**
acompanhando cada coisa, quadro a quadro. Duas fontes entram na mesma lista: o
**detector** (pessoas, veículos e mais 70 tipos de objeto que a rede conhece) e a
**mancha marcada à mão** (o que a rede não conhece: saco, reflexo, arma pequena). É apoio
para o laudo: o perito confere e corrige. O vídeo original nunca é alterado; o que sai é
cópia, com SHA-256.

**Preparar (uma vez).** Em **Configurações → IA (local) → Rastreio no vídeo**, baixe o
pacote (≈ 47 MB: modelo YOLOX-S, Apache-2.0, e onnxruntime, MIT). Depois roda
offline. Sem o pacote, o botão do detector leva ao Gerenciador de IA; a marcação à mão
funciona sem ele.

**O que detectar.** O botão **Detectar** abre o seletor das 80 classes em português, em
grupos (Pessoas; Veículos; Trânsito e rua; Animais; Objetos de mão; Esporte e lazer;
Comida; Casa e mobiliário). Há busca por nome, caixa para marcar o grupo inteiro e três
atalhos: **Só pessoas** (padrão), **Pessoas e veículos** e **Tudo**. A escolha fica
gravada junto com a análise (parâmetros do relatório) e vira o padrão da próxima. Marcar
mais classes aumenta os falsos positivos e a lista: comece pelo que importa.

**Rastrear.** Abra o vídeo, entre no modo **Rastreio** (trilho da esquerda ou **Alt+4**) e
clique em **Rastrear**. Escolha antes se analisa todos os quadros (padrão) ou um a cada 2
ou 4 (mais rápido, com a caixa interpolada entre os analisados), e a **confiança** mínima
(0,50 padrão; mais baixa acha mais e erra mais). Há barra de progresso e **Cancelar**. A
análise fica salva no caso; rastrear de novo substitui as trilhas detectadas (com
confirmação) e **mantém** as manchas marcadas à mão. O número é único na cena inteira
(não reinicia por classe) e segue a ordem de entrada. Objetos cortados pela borda do
quadro têm a caixa recortada à imagem e são descartados quando mais da metade fica fora.

**Marcar à mão.** Pause no quadro em que a mancha está bem visível, dê um nome (opcional) e
escolha o sentido (para a frente, para trás ou os dois). Clique em **Marcar à mão** e
desenhe a caixa sobre a imagem. O SICRO segue aquele pedaço de pixels (correlação
cruzada normalizada, com o modelo atualizado devagar) e **para sozinho** quando a
confiança cai, quando a mancha fica ambígua (algo parecido cruza na frente) ou quando
sai do quadro, avisando em que instante parou. A trilha entra na lista com número, cor e
seta, marcada como **manual**. Para continuar depois de uma parada, vá ao quadro onde a
mancha reaparece, selecione a trilha e use **Recolocar e continuar**: desenhe a caixa de
novo e o trecho seguinte substitui o que havia nele. O acompanhamento não depende da rede
neural, então vale para qualquer coisa com textura própria; é conservador de propósito
(prefere parar a seguir a coisa errada). Caixa lisa demais, ou menor que 8 px, é recusada.

**Na imagem.** Cada trilha leva a cor do seu número. Em **+ caixa**, desenha número, seta
e caixa; **+ seta** tira a caixa; **Número** deixa só o número. A marca **classe**
escreve o nome da classe ao lado do número (na mancha, o nome que você deu); no vídeo
gravado o texto sai em maiúsculas sem acento. O cursor **Tamanho** muda número, seta e
texto. **P** (ou "na imagem") mostra/oculta. A sobreposição acompanha o quadro exibido,
também pausado e no passo por quadro (**,** e **.**), e segue a lupa.

**Lista (painel da direita).** Uma linha por trilha, com o primeiro e o último instante,
o número de quadros, a **classe** e, nas manchas, a marca **manual**. Quando há mais de
uma classe, um filtro por classe aparece no topo da lista. Clique seleciona (a caixa
ganha alças); duplo clique leva ao instante em que entra.

- **Nome:** campo da linha (opcional).
- **Número:** clique no quadradinho colorido, digite e Enter (quem já tinha esse número
  fica com o seu antigo). **↑ / ↓** sobem e descem um número. **numerar por entrada**
  renumera pela ordem em que entram em cena.
- **Juntar** (ícone de fusão): "este é o mesmo que outro". Clique no outro, na lista ou
  na imagem; fica o número do primeiro.
- **Separar aqui** (ícone de divisão): do instante atual em diante vira outro, com número
  novo. Serve para quando o acompanhamento trocou dois num cruzamento.
- **Apagar:** falso positivo (poste, sombra). Os outros números não mudam.
- **Corrigir a caixa:** com a trilha selecionada, arraste a caixa ou as alças no quadro
  desejado. A correção vale dali até a próxima correção, interpolando entre elas (e
  fica constante depois da última). Vale também para as manchas.

**Linha do tempo.** Abaixo da régua, uma faixa por trilha mostra onde ela aparece;
clique numa faixa para ir até o instante e selecionar.

**Saídas** (todas registradas na trilha de operações, com SHA-256, na pasta
`videos/pessoas` do caso, sem tempo nem número de quadro queimado na imagem):

- **Vídeo MP4:** o vídeo inteiro com a sobreposição gravada, no mesmo tamanho e com os
  mesmos quadros (com o som, se marcar). Demora mais que assistir.
- **Este quadro** (**Ctrl+Shift+P**) e **Eventos:** quadros com a sobreposição que
  entram no storyboard (legenda "Numerados: 1, 3, 4").
- **Tabela:** CSV (separador `;`, abre no Excel/LibreOffice) e relatório HTML com
  número, **classe**, nome, entra em, sai de, quadros, situação e **origem**
  (automática ou manual) de cada trilha, os parâmetros da análise (inclusive as classes
  escolhidas) e o hash do vídeo.

**Atalhos.** **Alt+4** modo Rastreio · **P** mostrar/ocultar · **]** e **[** próxima e
anterior · **Ctrl+Shift+P** quadro com a sobreposição no storyboard · **Esc** desiste da
marcação à mão. Todos (menos o Esc) mudam em Configurações → Atalhos.

> ⚠️ Detecção, numeração e rastreio de mancha são **automáticos**: cruzamentos trocam
> números, o que fica escondido por mais de ~1 s volta com outro número, imagem escura ou
> de baixa resolução perde coisas, e a mancha seguida por pixels para (ou, raramente,
> escorrega) quando o objeto gira, muda de tamanho, é coberto ou o vídeo está muito
> comprimido. Confira o vídeo todo antes de usar. Ver Limitações.

---

### 7.4.2 Realce (leitura e melhora da imagem)

Ferramentas para **enxergar melhor** uma placa, um rosto ou um objeto. São apoio de
leitura: o vídeo original nunca é alterado e **realce não é prova por si só**. Cada saída
é um arquivo novo na pasta `videos/realce` do caso, com SHA-256, parâmetros e aviso
gravados ao lado (arquivo `.json`), e aparece na lista **Resultados** do modo.

**Como começar.** Entre no modo **Realce** (trilho da esquerda ou **Alt+5**), pause no
instante e clique em **Usar o quadro atual**. O quadro exato (PNG do ffmpeg) aparece no
lugar do player; **Vídeo** volta ao player para escolher outro. As abas são **Média**,
**Super-res.**, **Estabilizar**, **Lente** e **Perspectiva**.

**Média de quadros alinhados.** Marque a região (dois cliques, cantos opostos), escolha
quantos quadros em volta (5 a 60) e **Calcular**. O SICRO alinha a região de cada quadro ao
quadro de referência (correlação de fase e refinamento de subpixel; marcando *Alinhar também
giro e mudança de escala*, por homografia) e tira a **média** (ou a **mediana**, que ignora o que
aparece só em alguns quadros). Quadros que não casam com os outros ficam de fora, e a tela
diz **quantos entraram** ("27 de 30"). O resultado aparece **lado a lado**, quadro cru ×
realce, com zoom (roda) e arraste nos dois ao mesmo tempo. Saem a região (PNG) e o quadro
inteiro com a região trocada. Serve quando a câmera ou o objeto ficam quase parados e o que
atrapalha é o ruído; o que muda de fato entre os quadros (reflexo, movimento) não melhora.
**Guardar no storyboard** leva a região ao storyboard com a legenda "Realce".

**Super-resolução.** Amplia 2x ou 4x o quadro, a região marcada ou a média, com a rede
Real-ESRGAN (general-x4v3, BSD-3), baixada uma vez em **Configurações → IA (local) →
Super-resolução** (≈ 5 MB, mais o onnxruntime se ainda não estiver instalado; roda na CPU,
offline). A imagem é processada em ladrilhos; marque uma região para ser rápido. A
tela mostra o aviso fixo: **a rede pode inventar detalhe; não use para identificação sem o
original ao lado**. Na **Imagem**, a mesma ferramenta está no fim da bancada de filtros
(imagem inteira ou só a seleção).

**Estabilizar.** Gera uma **cópia** estabilizada do vídeo (ffmpeg, duas passadas:
`vidstabdetect` e `vidstabtransform`), com barra de progresso e **Cancelar**.
**Suavizar** define quantos quadros de cada lado entram no suavizado. **Cortar a borda**
amplia a imagem até a borda preta sumir; **Preencher** mantém o enquadramento. A cópia é
recomprimida (H.264), entra no caso ligada ao original e abre numa aba nova, com a barra
"cópia estabilizada de…". Se o ffmpeg do computador não tiver o vidstab, o SICRO usa o
`deshake`, mais simples (a tela avisa).

**Lente.** Corrige a distorção de barril ou almofada (k1, k2) e o centro óptico, com
**prévia ao vivo** sobre o quadro e uma **grade de referência**: ajuste até as linhas que
deviam ser retas (poste, calçada, parede) casarem com a grade. **Salvar perfil** guarda a
correção para o vídeo (e dá para reaproveitar o perfil de outro vídeo do caso, da mesma
câmera). Com perfil salvo, a caixa **lente corrigida** aplica a correção ao quadro de
trabalho e ao realce; **Quadro corrigido** grava o quadro e **Cópia do vídeo** grava uma
cópia com a lente corrigida (recomprimida).

**Perspectiva.** Marque 4 pontos de um retângulo de um plano (chão, parede, placa) na ordem
*perto-esquerda → perto-direita → longe-direita → longe-esquerda*, informe as medidas reais
dos lados 1→2 e 2→3 e **Gerar a vista de cima**: a imagem é retificada por homografia (a
mesma da Velocidade/Distância) e a tela informa a escala (1 m = N px). Se o vídeo já tem
uma calibração de plano da Velocidade, ela pode ser reaproveitada em vez de marcar de novo.
Só vale para o que está **no plano marcado**: pessoas e veículos (que têm altura) saem
deformados.

> ⚠️ Realce ajuda a ler, não a concluir. A média só tira ruído; a super-resolução e a
> correção de lente refazem a imagem; a estabilização recorta ou preenche a borda. Mostre sempre
> o original ao lado e diga no laudo o que foi aplicado (os parâmetros ficam no `.json`).

---

### 7.5 Áudios

A aba **Áudios** cuida dos áudios do caso — os importados (WhatsApp, gravador…)
e os extraídos dos vídeos.


### 7.6 Áudios: importar

- **Importar áudio** (WhatsApp, gravador…) ou **Extrair de vídeo**. O original é
  preservado e gera-se um WAV de análise (PCM 16-bit), ambos com hash.
- **Do vídeo do caso:** escolha um vídeo já registrado no caso e clique
  **Extrair** (na tela inicial, logo abaixo dos botões; com áudios na lista, no
  topo à direita). Vídeos **só com imagem** (sem trilha de áudio — comum em
  câmera de segurança) aparecem como "(sem áudio)" e não podem ser escolhidos;
  se um arquivo assim vier pelo "Extrair de vídeo…", o SICRO avisa em vez de
  dar erro do ffmpeg.

### 7.7 Player e abas

- Player com **forma de onda**, marcadores e **loop A–B**.
- **Espectrograma interativo** logo abaixo do player (o botão "Mostrar/Esconder
  espectrograma" fica lembrado): tempo × frequência, intensidade em cor.
  - A linha branca acompanha o player; um **clique** leva o player ao ponto.
  - **Ctrl + roda** dá zoom no tempo (no ponto do cursor); com zoom, **arrastar**
    ou a roda andam; **duplo clique** volta ao áudio inteiro.
  - **Shift + arrastar** marca o trecho **A–B** no player — para ouvir em loop,
    recortar ou usar como perfil de ruído no realce.
  - Passando o mouse, a barra mostra **tempo · frequência · nível (dB)** do ponto.
  - Ajustes: escala **logarítmica** (boa para voz) ou **linear**; **resolução** da
    FFT (1024 separa melhor os instantes, 8192 as frequências); frequência
    máxima (4 kHz para voz, 8 kHz ou tudo); **contraste** (o nível abaixo do qual
    fica preto).
  - Afastado, cada coluna guarda o pico do seu trecho: um clique curto não some.
- **Realçar** gera um novo derivado (o original não muda), com a receita exata
  gravada no caso. Os filtros vêm agrupados e são aplicados sempre na mesma
  ordem, não na ordem em que você marca:
  - **Limpeza:** recuperar saturação (picos estourados), tirar cliques e
    **zumbido da rede** (60 Hz no Brasil, ou 50 Hz, com os harmônicos).
  - **Ruído:** reduzir ruído (FFT, para chiado constante); **redutor de ruído de
    fala (IA local)** — rede neural RNNoise embutida no SICRO, roda offline, boa
    para ruído que varia (trânsito, vento); **ruído por amostra** — marque **A** e
    **B** no player num trecho **só de ruído** (sem fala, ≥ 0,5 s) e o SICRO mede
    esse ruído e o tira do áudio inteiro.
  - **Faixa:** cortar graves (< 80 Hz), cortar agudos (> 8 kHz) ou **banda de voz**
    (300–3400 Hz).
  - **Volume:** normalizar.
- **Analisar:** espectrograma + medições e **ENF** (frequência da rede elétrica
  — indício de continuidade). As **medições** trazem pico, RMS, fator de crista,
  offset DC, clipping e, pelo FFmpeg, o **piso de ruído**, os **bits efetivos**
  (quantos bits o sinal usa de fato — 13 de 16 indica áudio que passou por
  menos resolução), o **loudness integrado EBU R128** (LUFS), a faixa de loudness,
  o **true peak** e o **mapa de silêncios** (< −50 dB por ≥ 0,5 s).
- **ENF** (em Analisar): a frequência da rede elétrica que fica gravada como
  zumbido. **Rede automático** escolhe 50 ou 60 Hz pelo zumbido; o SICRO usa os
  harmônicos (1º ao 4º) pesados pela força de cada um, em janelas de 8 s a cada
  1 s, e mostra a **curva** no tempo, a **confiança** (em quanto do áudio há
  ENF utilizável), **variações bruscas** e **trechos sem ENF** (clique leva o
  player).
  - **Comparar com a referência da rede:** importe no caso uma gravação da rede
    elétrica do período (mais longa que o áudio) e escolha-a na lista. O SICRO
    acha onde o áudio se encaixa nela pela diferença de frequência (mHz) e
    mostra a correlação, o segundo melhor lugar (se for quase tão bom, o
    encaixe é pouco único) e o **encaixe por partes de ~30 s**: num áudio
    montado, partes caem em pontos **diferentes** da referência.
  - **Copiar como texto** gera o resumo para o laudo.
  - Pouco zumbido (aparelho a bateria, filtro) = ENF pouco confiável; o SICRO
    avisa.
- **Autenticidade** (em Analisar): examina o arquivo **original** (o importado,
  ou o vídeo de onde o áudio foi extraído) e o sinal, e lista **indícios** com o
  instante de cada um (clique leva o player):
  - **Arquivo:** contêiner, codec (com/sem perdas), taxa, metadados (p. ex.
    `encoder=Lavf…` indica conversão por programa), pacotes com **buracos na
    linha de tempo** e **erros de decodificação**.
  - **Banda:** corte **em degrau** (marca de codec com perdas); se o arquivo é
    sem perdas mas tem esse corte, o conteúdo já foi comprimido antes; se a banda
    **muda no meio**, há trechos de origens diferentes.
  - **Silêncio digital** (amostras exatamente zero) no meio de som, **saltos ≥ 10
    dB no ruído de fundo** (por faixa: grave, médio, agudo, muito agudo) e
    **cliques** isolados.
  - **Copiar como texto** gera o resumo para o laudo (vírgula decimal).
  - Nenhum teste conclui que houve ou não edição: são pontos para ouvir e
    conferir (com o ENF).
- **Trechos:** recortar um trecho (A–B) e montar uma **compilação rotulada** de
  vários trechos.
- **Ficha:** metadados técnicos e hashes.

### 7.8 Degravação assistida

Abra **Degravar**: toque o áudio, **capture trechos** e digite a transcrição
(com locutor e tempo). Há salvamento automático. Existe um **Rascunho por IA**
(transcrição offline, com o motor baixado em Configurações → IA) que sugere o
texto; **cada linha
precisa ser revisada** antes de ir ao laudo.

- Cada trecho da IA leva a etiqueta **IA** e a **confiança média** (%). Editar o
  trecho marca-o como revisado. Isso fica gravado no caso: ao reabrir, o que
  ainda é rascunho continua marcado.
- **Ouvir de novo:** embaixo do trecho aparecem as **palavras em que a IA teve
  menos de 50% de confiança** (amarelo; vermelho abaixo de 30%). Um clique toca
  o áudio a partir de 0,7 s antes da palavra (o tempo por palavra do whisper é
  aproximado, ±0,3 s). **Conferido** tira a marcação daquele trecho.
- Re-rodar o rascunho substitui só o que ainda não foi revisado.

**Locutores (quem fala quando).** Com o separador instalado (Configurações →
IA), clique **Locutores**. Em **pessoas**, informe quantas falam se souber — é
bem mais confiável que o **automático**, que é uma estimativa e pode juntar ou
separar vozes.

- Aparece uma **faixa colorida** sob o player com os turnos de fala de cada
  voz; um clique num turno leva o player até ele.
- Na **legenda**, dê nome a cada voz ("Entrevistador", "Vítima"…): o nome vale
  para todos os trechos que a separação preencheu.
- O campo **Locutor** dos trechos é preenchido pela voz que mais fala neles, só
  onde estava vazio ou foi a própria separação que preencheu — o que você
  escreveu fica. **2+ vozes** avisa que o trecho tem fala de mais de uma
  pessoa (talvez seja o caso de dividi-lo).
- Separa vozes **diferentes**; **não identifica** quem é a pessoa.

> ⚠️ **§13:** realce e análises são determinísticos e offline. O rascunho de IA
> pode errar ou "inventar" texto em ruído/silêncio — é sugestão, não verdade.

---

## 8. Edição

Monta um vídeo novo com trechos dos vídeos do caso, quadros congelados, títulos e
imagens, com marcações, narração e legendas. Os vídeos do caso não mudam: a
Edição guarda o projeto e, ao exportar, grava um vídeo novo com o relatório
técnico ao lado.

### 8.1 Abrir e coletar trechos

- **Central de Vídeo e Áudio:** a lâmina **Edição** cria uma edição (**Nova
  edição**). Na lista, cada edição mostra o título, os clipes e a duração
  (`5 clipes · 0:47`); clique para abrir. **Duplicar** faz uma cópia; **Excluir
  edição** apaga o projeto (as exportações já feitas ficam na pasta do caso).
- **Trilho de modos:** **Edição** (**Alt+6**) abre a edição corrente do caso (a
  última aberta; se não houver, uma nova). **Alt+1** a **Alt+5** voltam à
  análise, no ponto em que ela estava.
- **Ctrl+3 na análise:** com entrada e saída marcadas (**I** / **O**), acrescenta
  o trecho à edição corrente sem sair do vídeo; o aviso mostra o número do
  clipe (`Trecho 7`).
- **Gravadores (DVR):** arquivos Dahua (`.dav`), Hikvision, `.ifv`, `.lvf`, H.264
  ou HEVC sem contêiner (`.264`, `.h264`, `.265`, `.h265`, `.hevc`) e AVI sem
  índice entram pela Central ou por **+ Adicionar**:
  1. o SICRO grava uma **cópia de trabalho** (MKV) e a confere imagem a imagem
     com o arquivo escolhido, com o andamento na tela e **Cancelar** (cancelado,
     nada entra no caso);
  2. conferida, o original e a cópia entram no caso e a cópia abre;
  3. a faixa no alto da análise diz **Cópia de trabalho ·** o nome do original,
     o relógio do gravador e **abrir original**.

  A Edição usa a cópia. O relatório diz o nome do original, o relógio do gravador
  e, quando o arquivo não informa o ritmo das imagens, o que a perícia supôs
  (aviso pericial, com **Ciente** ao exportar).
- **Proveniência do vídeo** (propriedades do vídeo, na análise): **Formato do
  gravador** (Sim, Não), **Observação**, **Desvio do relógio (s)** e
  **Gravador**. Vão para o relatório da exportação. Uma edição que já usa o vídeo
  recebe o valor novo na próxima coleta dele (Ctrl+3 ou **Trecho…**).
- **Gravação:** automática, 3 s depois da última mudança (no máximo 15 s);
  **Ctrl+S** grava na hora. O ícone ao lado do título mostra **Salvo**,
  **Alterado**, **Salvando…** ou **Não salvou**. **Desfazer** e **Refazer** guardam
  até 200 passos; um arrasto conta como um passo.

### 8.2 A tela

Barra de cima: título da edição (editável), estado da gravação, **Desfazer**,
**Refazer**, **Fila** e **Exportar…**. Abaixo, três colunas: **Sequência** à
esquerda, **Palco** no meio e **Inspetor** à direita; embaixo delas, a **linha do
tempo** (8.4.1). As laterais se recolhem
pelos botões nas pontas da barra e se alargam arrastando a divisa (a largura
fica guardada). Rodapé: duração do vídeo, número de clipes e a contagem de
problemas (`2 avisos`, `1 erro`); clicar na contagem leva ao primeiro erro (sem
erro, ao primeiro aviso). Com uma marcação em andamento, o rodapé mostra a mira; clicar nela para
a marcação.

### 8.3 Sequência

A lista dos clipes, na ordem do vídeo.

- **Trecho…**: campos **Vídeo**, **Início**, **Fim** e **Evento** (escolher um
  evento da análise preenche o início). **Início** e **Fim** aceitam `12,5`,
  `1:02,5` ou o número do quadro (`#312`).
- **Dos eventos…**: escolha o vídeo e marque eventos; em ordem de tempo, o 1º
  com o 2º, o 3º com o 4º e assim por diante viram trechos.
- **Título…**: **Modelo** (Cartela, Abertura, Evento, Terço inferior,
  Encerramento), **Título** e **Subtítulo**.
- **Congelar aqui** (**Ctrl+Shift+B**): divide o trecho no cursor e insere o
  quadro mostrado como quadro congelado.
- **Imagem…**: uma foto ou figura do disco como clipe.
- **Texto livre**: um texto de 5 s no cursor, preso ao clipe que está ali, no
  meio do que se vê no palco. Digite em **Texto** no Inspetor (8.4.2).

Cada cartão mostra o tipo (**Trecho**, **Título**, **Quadro congelado**,
**Imagem**), o nome, a duração no vídeo final e os selos **Taxa variável**,
**Vídeo ausente**, **Danificado** e a velocidade (`0,5×`). Problema de validação
aparece numa linha vermelha no cartão. Ações: **Ver**, **Duplicar**, **Remover**;
arraste pela alça para mudar a ordem. Abaixo do cartão ficam os itens **presos ao
clipe**, que acompanham o clipe quando ele muda de lugar ou é aparado:
**Adicionar** → **Título** (3 s), **Terço inferior** (até o fim do clipe),
**Imagem**, **Narração**.

### 8.4 Palco

Na barra de cima do palco, **Programa** ou **Clipe**:

- **Programa** toca a montagem inteira, com transições, textos, zoom, marcações,
  legendas na imagem e selos. O transporte é o vídeo final, com dois tempos: o do
  vídeo final e o do original sob o cursor (com o número do quadro).
- **Clipe** mostra só o clipe selecionado. Clicar num clipe ou numa faixa da
  linha do tempo passa a **Clipe**; clicar na régua da linha passa a
  **Programa**.

A roda do mouse aproxima no ponto do cursor; arrastar o fundo move a vista;
**Ajustar à tela** volta à imagem inteira; **Expandir** (**F**) esconde as
colunas.

- **Transporte:** no **Clipe**, a barra é o vídeo inteiro; a parte destacada é o
  clipe, com as bordas arrastáveis para aparar ou alargar. Ao fundo, a forma de
  onda do som. Botões **Início**, **Quadro anterior**, **Reproduzir**, **Próximo
  quadro**, **Fim**; o tempo em `HH:MM:SS,mmm` e o número do quadro (`#312` com o
  palco estreito). **I** e **O** gravam o início e o fim do clipe no quadro
  mostrado (o **O** inclui esse quadro) e podem alargar o clipe.
- **Prévia viva** (o palco parado ou tocando): aproximada. A verdade é o
  **Quadro final** e a **Prévia do render**; os ajustes de som do vídeo final
  (abaixar, normalizar, limitador) só aparecem nelas.
- **Quadro final** (**Q**): o motor de exportação faz o quadro mostrado, como ele
  sai no arquivo.
- **Prévia do render**: o clipe inteiro feito pelo motor, em até 480 linhas, com
  som, transições, itens presos e selos. Clicar de novo volta à prévia viva.

No **Quadro final** e na **Prévia do render** as legendas aparecem quando a última
escolha de **Legendas** na exportação as põe na imagem (**Na imagem** ou **As
duas**).

Ícones no palco indicam a cópia reduzida da mídia em uso e o vídeo intermediário
do realce em preparo. Enquanto o intermediário é feito, o **Marcar** das
marcações e do enquadramento fica desligado (o da ocultação não).

### 8.4.1 Linha do tempo

As trilhas, de cima para baixo: **T1**, **T2**… **Textos** (textos, títulos e
imagens por cima do vídeo), **V1 Vídeo** (os clipes, com miniaturas), uma faixa
por efeito (`PP1 · seta`, `PP1 · ocultar`, **Lupa**, **Zoom**…), **A1 Som** (o som
dos trechos), **A2 Narração**, **Música**, **Efeitos** e **Legendas**. Na cabeça
de cada trilha, **Ver** (olho) e **Travar** (cadeado). A lista da Sequência e a
linha mostram sempre a mesma montagem.

1. **Selecionar** (**V**): clique num item para abri-lo no Inspetor; **Shift**
   acrescenta à seleção. Arraste um clipe da V1 para mudar a ordem; arraste as
   bordas para aparar.
2. Arraste um texto, imagem ou áudio para outro instante ou outra trilha; ele
   passa a ficar preso ao clipe que está ali (com **Alt**, segue preso ao mesmo
   clipe). Acima da trilha de cima, nasce uma trilha nova.
3. Arraste uma faixa de efeito, ou as pontas dela, para mudar quando o efeito
   aparece. Os losangos são as chaves (8.4.2).
4. **Lâmina** (**B**): clique no quadro onde cortar. **Ctrl+B** corta no cursor.
5. **Ímã** (**S**): as bordas grudam nas bordas dos outros itens, na cabeça de
   leitura, nos marcadores e nas chaves.
6. Clique ou arraste na régua para levar a cabeça; **M** põe um marcador.
   **J**, **K** e **L** tocam para trás, param e tocam para a frente (repetir
   acelera até 8×).
7. Zoom da linha no **−** ▬ **+** ou **=**, **-** e **0** (linha inteira).

Cada arrasto é um passo do **Desfazer**; **Esc** desiste do arrasto.

### 8.4.2 Texto livre e quadros-chave

- **Texto livre** (botão na Sequência; fica na trilha de textos): no palco, arraste para mover;
  os cantos mudam o tamanho, os lados a largura e a alça de cima o giro. No
  Inspetor: **Texto**, **Fonte**, **Tamanho**, **Cor**, **Fundo** (**Nenhum**,
  **Faixa** ou **Caixa**), **Contorno**, **Sombra**, **Entrada** e **Saída**
  (**Corte**, **Aparecer** ou **Deslizar**, com **Duração (s)** e **Lado**) e
  **De** / **Até** com **Começar no cursor** e **Terminar no cursor**.
- **Quadros-chave:** leve o cursor ao instante e clique **Chave no cursor** em
  **Posição**, **Giro**, **Escala**, **Opacidade** (texto) ou **Volume** (som).
  Mude o valor; vá a outro instante e repita. Entre duas chaves o valor anda
  sozinho. O botão direito numa chave escolhe **Linear**, **Suave** ou **Degrau**;
  arraste a chave na raia ou na linha do tempo para mudar o instante. **Tirar
  chave** apaga a do cursor; sem nenhuma, o valor volta a fixo.

### 8.5 Inspetor: aba Clipe

As seções do clipe selecionado, de cima para baixo.

- **Trecho:** **Nome**, **Vídeo**, **Início**, **Fim**, **Velocidade** (0,05× a
  16×; o ícone **Rampa** faz a velocidade mudar aos poucos dentro do trecho, por
  pontos de **Tempo** e **Velocidade**), **Manter o tom**, **Som** (mudo e volume, 0 a 200 %) e **Cor** (BT.601
  ou BT.709, faixa Limitada ou Cheia; o ícone **Automática** volta à que o arquivo
  declara). **Quadro congelado**: **Nome**, **Vídeo**, **Posição** (o quadro),
  **Cor** e **Duração (s)**. **Imagem**: **Nome**, **Imagem** e **Duração (s)**.
- **Som** (trecho): volume ao longo do clipe (**Som** no instante **Posição**) e
  **Silenciar trecho** (**Tom** ou **Mudo**) com **De**, **Até** e **Motivo**;
  **Da degravação…** cria os silêncios a partir das falas da degravação do vídeo.
- **Entrada:** **Transição** (**Corte**, **Escurecer** e mais seis com ícone:
  fundir, cortina para a esquerda ou para a direita, deslizar para a esquerda ou
  para a direita, círculo), **Duração (s)** e **Som** (**Acompanhar** ou
  **Cortar**). As transições com ícone sobrepõem o fim do clipe anterior ao
  começo deste.
- **Enquadramento:** **Girar**, **Espelhar**, região fixa ou animada, **Ajuste**
  (**Inteiro** com barras ou **Preencher** cortando) e **Interpolação** (Vizinho,
  Bilinear, Bicúbica).
  - **Zoom com chaves:** leve o cursor ao instante, ajuste a região no palco e
    clique **Chave no cursor**; repita em outros instantes. A lista diz cada
    chave (**Cena inteira**, **Aproximar**, **Segurar**, **Afastar**, com o
    fator e o tempo). Aproxima, segura e afasta no mesmo trecho, sem dividir.
  - **Acompanhar rastreio:** o centro do zoom segue a pessoa de um rastreio do
    clipe, sem sair da imagem; **Suavizar** (s) tira os trancos. O relatório diz
    qual rastreio o zoom acompanha.
- **Realce:** **Estabilizar** (**Suavizar**, **Borda** Preta ou Ampliar,
  **Refazer estabilização**), **Lente**, **Desentrelaçar** (**Quadro** ou
  **Campo**), **Brilho**, **Contraste**, **Gama**, **Saturação**, **Nitidez** e
  **Média de quadros**. Ligar ou mudar estabilizar ou lente com marcações feitas
  pede confirmação e diz quantas ficam inválidas.
- **Marcações:** **Adicionar** → **Destaque**, **Ocultar**, **Lupa**, **Régua**,
  **Velocidade**, **Texto**, **Tempo**, **Imagem**. Cada linha liga, desliga e
  remove; aberta, traz **De** e **Até** (quando ela aparece, com **Começar no
  cursor** e **Terminar no cursor**) e, nas que seguem um objeto, **Marcar**: com ele ligado, desenhe a caixa no palco; ande pelos
  quadros e desenhe de novo, ou arraste a caixa, onde o objeto mudou de lugar.
  **Enter** grava, no quadro mostrado, a posição que está na tela. Entre duas
  marcas a posição é interpolada; depois da última, fica parada. **Esc**
  desliga. A marcação nova nasce no meio do que se vê no palco.
  - **Seguir com o programa:** **Motor** (**Automático**, **EdgeTAM**,
    **VitTrack**, **Mancha**) e **Seguir** (**Ctrl+→**); o ícone de mão conta as
    marcações feitas à mão (vai ao relatório).
  - **Pessoas:** **Rastrear pessoas** roda o rastreio de pessoas do vídeo sem sair
    da Edição (com **Cancelar**); **Da análise** lista as pessoas com o intervalo
    em que aparecem (`#3 0:12–0:41`) e traz a escolhida para a marcação.
  - **Destaque:** **Forma** (retângulo, elipse, círculo, seta, colchetes), **Cor**,
    **Espessura**, **Contorno**, **Rótulo**, **Tamanho**, **Direção**, **Margem**.
  - **Ocultar:** **Conteúdo** (Rosto, Placa, Corpo, Tela, Documento, Outro),
    **Forma** (retângulo, elipse), **Modo** (**Sólido**, **Mosaico**,
    **Desfoque**), **Cor** ou **Intensidade**, **Borda suave**, **Margem**,
    **Inverter**, **Motivo**. A ocultação vale no vídeo inteiro (em todo clipe que
    usa aquele vídeo, também no quadro congelado); **Só neste clipe** a limita ao
    clipe. Exportação com ocultação para em **A conferir** (8.8).
  - **Sugestões** (ocultação assistida, no trecho): escolha **Rosto**, **Placa**
    ou **Corpo**; o SICRO propõe uma ocultação para cada alvo achado no trecho.
    Abra cada linha, confira a folha de contato (os recortes ao longo do
    tempo; clicar num leva ao quadro), use **Trechos fracos** para ver onde a
    trilha é incerta e clique **Confirmar**, ou **Descartar**. Proposta não
    confirmada não vai para o vídeo. Precisa do modelo **Ocultação**, baixado
    em Configurações.
  - **Lupa:** **Forma** (círculo, retângulo), **Ampliação**, **Janela**,
    **Posição** (**Fixa** ou **Acompanha**), **Ligação**, **Interpolação**, **Cor**,
    **Espessura**, **Contorno**.
  - **Régua:** **Calibração** (as do modo **Velocidade** da análise, no mesmo vídeo),
    **Comprimento (m)**, **Divisões**, **Direção**, **Cor**, **Espessura**,
    **Contorno**, **Rótulo**. Régua fora da região calibrada é erro.
  - **Velocidade:** **Cálculo** (os do modo **Velocidade**, no mesmo vídeo),
    **Posição** (**Fixa** ou **Acompanha**), **Fonte**, **Tamanho**, **Cor**.
    Mostra a faixa calculada, ou "≈"; fora do intervalo medido é erro.
  - **Texto:** **Texto**, **Fonte**, **Tamanho**, **Cor**, **Posição**.
  - **Tempo:** **Mostrar** (Tempo do original, Quadro, Tempo do vídeo),
    **Fonte**, **Tamanho**, **Cor**, **Posição**.
  - **Imagem:** **Imagem**, **Tamanho**, **Posição**.
- **Título** (clipe de título ou item preso): **Nome**, **Modelo**, os campos do
  modelo (**Título**, **Subtítulo**, **Texto**, **Rodapé**), **Fundo**, **Fonte**,
  **Tamanho**, **Cor**, **Duração (s)** e, no item preso, **Até o fim do clipe**.
  Imagem presa: **Nome**, **Imagem**, **Até o fim do clipe**, **Duração (s)** e
  **Tamanho**.

### 8.6 Abas Áudio, Legendas e Saída

- **Áudio:** **Volume do original**, **Abaixar sob a narração** (o som do vídeo
  baixa enquanto a narração fala), **Normalizar** (−16 LUFS, pico −1,5 dBTP) e
  **Limitador**. Trilhas **Narração**, **Música** e **Efeitos**: **Importar…** um
  arquivo ou **Gravar** / **Parar** pelo microfone. Cada clipe de áudio: **Preso a**
  (um clipe da sequência; em branco, fica no tempo do vídeo final), **Posição**,
  **De** e **Até** (o pedaço do arquivo), **Entrada (s)** e **Saída (s)** (subida
  e descida do volume). O ícone de ouvido cortado marca o que só vale no arquivo
  exportado (abaixar, normalizar, limitador).
- **Legendas:** **Da degravação…** (as falas da degravação de um vídeo viram
  legendas presas a ele), **Nova legenda**, **Posição** e **Linhas**. Cada legenda:
  **Texto**, **De**, **Até** e **Conferida**. Legenda feita por IA e não conferida
  barra a exportação com legendas.
- **Saída:** **Automática** (proporção do vídeo mais usado, maior altura até
  1080 e maior taxa até 60 quadros/s) ou **Largura**, **Altura** e **Quadros/s**;
  **Fundo** (cor das barras e das transições pelo fundo) e **Áudio**. **Selo de
  velocidade**, **Selo de ampliação** e **Selo de realce** escrevem um aviso no
  canto da imagem nos trechos em que o vídeo aparece mudado (ligados por padrão).
  **Fecho**: **Transição**, **Duração (s)** e **Som** do fim do vídeo para o
  fundo.

### 8.7 Exportar

**Exportar…** (**Ctrl+E**) abre:

- **Predefinição:**
  - **Júri** — MP4, H.264 e AAC, no tamanho da saída. **Arquivo reprodutível**
    ligado: codifica no processador, e o arquivo refeito no mesmo computador, com
    as mesmas versões, sai idêntico. Desligado: usa a placa de vídeo, se ela
    passou no teste. O codificador em uso aparece ao lado, com **Testar de novo**.
  - **WhatsApp** — MP4, H.264 sem quadros B, AAC; reduz para caber em 1280×720
    (deitado ou em pé) e 64 MB, e para 854×480 quando o vídeo é longo.
  - **Preservação** — MKV, FFV1 e FLAC, sem perda.

  WhatsApp e Preservação codificam sempre no processador.
- **Legendas:** **Não**, **Na imagem**, **Arquivo** (`.srt` e `.vtt` ao lado do
  vídeo) ou **As duas**.
- **Revisado por**.
- **Pacote do júri**, com **Incluir originais** e **PDF sem anexos** (PDF/A-2b
  sem arquivos embutidos, para protocolo que recusa anexo). Ver 8.9.

Abaixo, os problemas da análise: **erro** (vermelho) impede exportar; **aviso
pericial** pede **Ciente** marcado; aviso comum só informa. Clicar num problema
leva ao item. O botão diz **Exportar** ou **Exportar com N avisos**.

### 8.8 Fila e saídas

**Fila** mostra as exportações na ordem pedida, cada uma com a predefinição, a fase (**Na fila**, **Preparando**,
**Camadas**, **Vídeo 3/7**, **Áudio**, **Juntando**, **Conferindo**,
**Relatório**, **Pacote do júri**, **Pronto**, **Falhou**, **Cancelado**), a
barra de progresso e o tempo restante. Ao terminar, um aviso diz **Pronto** ou
**A conferir**, com **Abrir pasta**. **Cancelar** para a exportação sem deixar
arquivo pela metade; **Ver registro** abre o registro de uma que falhou. A
exportação **confere** o arquivo final: decodifica e compara a contagem de quadros
com a prevista.

Embaixo, as saídas já feitas da edição:

- **Abrir pasta** e **Excluir** (com confirmação).
- **A conferir** (exportação com ocultação ou silêncio): assista ao arquivo
  exportado e clique **Conferido** (registra quem conferiu e quando) ou
  **Concluir sem conferir**. O relatório diz qual foi.
- **Refazer e comparar**: refaz a exportação a partir do retrato guardado e
  compara: **Igual**, **Conteúdo igual, arquivo diferente**, **Diferente a partir
  de 00:01:12,400** ou **Não comparável**. A refeita entra como saída nova.

### 8.9 O que cada exportação grava

Uma pasta nova por exportação, nunca reaproveitada:
`Exportações/Vídeos/Edições/<Título> <AAAA-MM-DD HHhMMmSS>/`.

| Arquivo | Conteúdo |
|---|---|
| `<Título>.mp4` ou `.mkv` | O vídeo (`.mkv` na Preservação). Com ocultação ou silêncio, o nome leva ` (ocultado)`. |
| `<Título>.tecnico.json` | Relatório técnico: o que foi feito em cada clipe, mídias com SHA-256, programas e versões, avisos com ciência, conferência. |
| `<Título>.srt`, `<Título>.vtt` | Legendas em arquivo. |
| `Relatório.pdf` | Pacote do júri: relatório para leitura, com o SHA-256 de todos os outros arquivos. |
| `SHA256SUMS.txt` | Pacote: SHA-256 de tudo, menos o PDF. |
| `mapa.csv` | Pacote: de qual quadro do original sai cada quadro do vídeo. |
| `quadros.compostos.sha256`, `quadros.decodificados.sha256` | Pacote: SHA-256 de cada quadro antes da compressão e do arquivo entregue decodificado. |
| `audio.flac` | Pacote: o som sem perda. |
| `projeto/` | Pacote: o projeto e os comandos usados, para refazer. |
| `originais/` | Pacote, com **Incluir originais**: os vídeos usados. |

O vídeo e os arquivos ficam somente leitura depois do SHA-256. A saída entra na
**Integridade**. Cada exportação guarda também um retrato do projeto na pasta do
caso; é dele que sai o **Refazer e comparar**, mesmo depois de mudanças na
edição.

### 8.10 Atalhos

| Tecla | Ação |
|---|---|
| **Espaço** / **K** | Reproduzir / pausar |
| **←** / **→** | Um quadro; segurar toca para a frente ou dá ré |
| **Shift + ←** / **→** | 1 s para trás / para a frente |
| **,** / **.** | Quadro anterior / próximo quadro |
| **Home** / **End** | Início / fim do clipe |
| **I** / **O** | Início / fim do clipe no quadro mostrado |
| **PgUp** / **PgDn** | Clipe anterior / próximo clipe |
| **Alt + PgUp** / **Alt + PgDn** | Mover o clipe para antes / para depois |
| **Ctrl + B** | Dividir no cursor |
| **V** / **B** / **S** | Linha do tempo: Selecionar / Lâmina / Ímã |
| **J** / **L** | Tocar para trás / para a frente (repetir acelera) |
| **=** / **-** / **0** | Aproximar / afastar / linha do tempo inteira |
| **M** | Marcador |
| **Ctrl + Shift + B** | Congelar aqui |
| **Ctrl + D** | Duplicar |
| **Del** | Remover |
| **Ctrl + Z** / **Ctrl + Shift + Z** ou **Ctrl + Y** | Desfazer / refazer |
| **Ctrl + S** | Salvar |
| **Ctrl + E** | Exportar |
| **Enter** | Marcar neste quadro (com **Marcar** ligado) |
| **Esc** | Fecha a prévia do render; para a marcação; sai do palco expandido |
| **Q** | Quadro final |
| **Ctrl + =** / **Ctrl + -** / **Ctrl + 0** | Aproximar / afastar / imagem inteira no palco |
| **F** | Expandir o palco |
| **Ctrl + M** | Mudo |
| **Alt + 1** a **Alt + 6** | Modos (Alt + 6 = Edição) |
| **Ctrl + 3** (na análise) | Coletar trecho para a edição |

Os atalhos ficam desligados com um diálogo ou menu aberto e mudam em
**Configurações → Atalhos de teclado** (grupo Edição; os de reprodução são os do
Vídeo).

---

## 9. Reconstrução

Calcula a velocidade de um veículo pelas marcas de frenagem e pelo deslizamento
(veículo tombado, moto deitada), pela marca de guinada (9.12), a velocidade de
dois veículos no impacto pela quantidade de movimento (9.11), a velocidade
crítica de uma curva (9.13), se, na velocidade regulamentar, um veículo
pararia antes do ponto de impacto (9.10), e a severidade do impacto pelo dano:
a energia de deformação e a velocidade equivalente de barreira de cada veículo
(9.14) e a variação de velocidade dos dois na colisão (9.15), com a incerteza
de cada medida levada até o resultado. As medidas vêm do próprio caso (croqui, vídeo) ou são informadas por
você, com a fonte. O resultado sai como valor, intervalo de 95 % e relatório de
cálculo em PDF para anexar ao laudo.

O cálculo vale o que valem as entradas: a escolha de cada uma e a leitura do
resultado são do perito.

### 9.1 A tela

- **À esquerda**, a lista de cálculos do caso, agrupada pela pergunta (**Qual era
  a velocidade?**, **Seria evitável no limite da via?**, **Qual foi a
  severidade do impacto?**), com o valor e o intervalo de cada um. No momentum
  em ângulo e no ΔV, uma linha por veículo: **Veículo 1 108,7 km/h ·** /
  **Veículo 2 65,6 km/h** e **ΔV Veículo 1 31,77 km/h ·** / **Veículo 2
  28,37 km/h**. Com prefixo: **crítica 42,17 km/h** na curva, **EBS 25,97
  km/h · 25,09–26,89** na energia de deformação. O ícone mostra o
  estado: ✓ calculado, círculo tracejado = incompleto, ✕ = inválido, triângulo =
  aviso pericial sem ciência, cadeado = gravado por versão mais nova do SICRO.
- **No meio**, **O que entra**: uma linha por entrada, com o valor, a origem e a
  incerteza.
- **À direita**, **O que sai**: o resultado, os avisos e as ações.
- No alto do cálculo: **Renomear** (lápis), **Duplicar**, **Excluir** (pede
  confirmação) e **Fechar**.

**Duplicar** cria "(cópia)" com as mesmas entradas: bom para comparar uma
variante (outro atrito, outra leitura da marca) sem perder a primeira.

### 9.2 Criar um cálculo de velocidade por frenagem

1. Abra o caso e entre em **Reconstrução**.
2. **Novo cálculo** → **Frenagem · trecho único**.
3. Em **O que entra**, as entradas que faltam mostram **Escolher**:
   **Distância de frenagem** e **Atrito pneu–pavimento**.
4. Clique na linha. O editor abre logo abaixo, com uma aba para cada origem que
   o caso tem (9.4).
5. Escolha a medida, a incerteza e clique **Aplicar** (Esc cancela).
6. Com as duas entradas aplicadas, o resultado aparece em **O que sai**.

As outras entradas já vêm no padrão, sem incerteza: **Eficiência de frenagem**
100 %, **Inclinação da via** 0 %, **Velocidade no fim da marca** 0 km/h e
**Gravidade** 9,81 m/s². Para mudar, clique na linha. **Voltar ao padrão**
desfaz.

### 9.3 Frenagem e arrasto em trechos

Para quando o veículo passa por mais de um pavimento ou desliza de mais de um
jeito até parar: asfalto e depois acostamento; frenagem e depois a moto
deitada.

1. **Novo cálculo** → **Frenagem e arrasto · trechos**. Vem o **Trecho 1**, de
   frenagem.
2. Preencha as entradas do trecho, como em 9.2.
3. **Acrescentar trecho** → **Frenagem** ou **Arrasto**. O trecho novo entra no
   fim.
4. Repita até o último trecho. O máximo é 6; no sexto, **Acrescentar trecho** se
   desliga.
5. **Velocidade no fim do último trecho** e **Gravidade** valem para o cálculo
   inteiro.

**Ordem.** O **Trecho 1** é o primeiro no caminho do veículo; o último é onde
ele parou (ou chegou à velocidade final).

**Os dois tipos.**

| Tipo | Entradas | Quando |
|---|---|---|
| **Frenagem** | **Distância**, **Atrito pneu–pavimento**, **Eficiência de frenagem**, **Inclinação da via** | Marca de pneu freando. |
| **Arrasto** | **Distância**, **Fator de arrasto**, **Inclinação da via** | O veículo desliza sem ser pelos pneus: veículo tombado, moto deitada. O fator de arrasto entra direto, da **Biblioteca** ou por **Informar**. |

Trecho de arrasto com menos de 5 m dá o aviso **Trecho de arrasto curto**.

**Mudar os trechos.** No cabeçalho de cada trecho:

- **Frenagem** / **Arrasto** troca o tipo. Se o trecho perde valores na troca,
  pergunta **Trocar o tipo do trecho?** (**Cancelar** · **Trocar**).
- **Subir** e **Descer** (setas) mudam o trecho de lugar. O **Ciente** dado a
  um aviso do trecho vai junto com ele.
- **Tirar trecho** (lixeira). Se o trecho tem algum valor fora do padrão,
  pergunta **Tirar trecho?** (**Cancelar** · **Tirar**).

Em **Avisos**, **O que mais pesa** e **Ponto de virada**, o nome da entrada
leva o trecho: **Distância · Trecho 2**.

**Moto deitada na biblioteca.** Fator de arrasto de Peck, Focha e Gloekler
(2014):

| Entrada | Valor | Condição da fonte |
|---|---|---|
| **Motocicleta deitada · asfalto de pista · esportiva com protetor** | 0,45 · u = 0,09 | motocicleta esportiva com protetor de quadro de plástico; asfalto de pista de corrida; de 36 a 148 km/h no início do deslizamento |
| **Motocicleta deitada · asfalto · ensaio de queda** | 0,48 · u = 0,08 | 14 motocicletas de tipos variados sem protetor de quadro (uma é ciclomotor; duas, esportivas carenadas); asfalto; de 34 a 81 km/h na queda |

Na conta, as duas entram em distribuição normal cortada em média ± 4 desvios:
de 0,09 a 0,81 (pista) e de 0,16 a 0,80 (ensaio). Ao escolher uma, a
observação da fonte aparece embaixo da lista.

**O resultado.**

- **Velocidade no início do primeiro trecho**: o valor central, em destaque. O
  resto se lê como em 9.6.
- **Velocidade no início do trecho** (com 2 trechos ou mais): o valor e o
  intervalo de 95 % no início de cada trecho. Mudar a ordem dos trechos muda
  esses valores, não a velocidade no início do primeiro.
- Com um trecho só, de frenagem, o resultado é o mesmo de **Frenagem · trecho
  único** com as mesmas entradas e a mesma semente.
- **Velocidade no fim do último trecho** no padrão (0 km/h) dá a ressalva
  **Velocidade nula admitida no fim do último trecho**.
- Com 6 trechos, **Iterações** vai até cerca de 570 000. Acima disso, o cálculo
  responde **Simulação acima do teto de memória**.

**Mesmo coeficiente em dois trechos.** A mesma entrada da biblioteca, ou o mesmo
valor com a mesma fonte e a mesma incerteza (mesma forma, mesmos números), em
mais de um trecho conta como uma grandeza só: o mesmo sorteio vale para todos
esses trechos. Vem a ressalva **Mesmo coeficiente em mais de um trecho**. Em
**O que mais pesa** e **Ponto de virada**, o efeito do coeficiente aparece no
primeiro desses trechos.

**No relatório (PDF):** as entradas de cada trecho sob **Trecho 1 · Frenagem**,
**Trecho 2 · Arrasto**…; na memória de cálculo, uma linha por trecho; e as
tabelas **Monte Carlo · Velocidade no início do trecho (km/h)**.

### 9.4 De onde vem cada entrada

As abas do editor mostram só as origens que a entrada aceita e que o caso tem.

| Aba | Para | O que acontece |
|---|---|---|
| **Croqui** | Distância, corda e flecha da guinada | Lista as cotas, vestígios e linhas dos croquis viários **com escala**. Clique numa medida: o valor fica travado e vem do croqui. Na corda e na flecha, só o vestígio **Derrapagem em curva** (9.12). |
| **Vídeo** | Distância, velocidade no fim da marca, velocidade de saída | Lista as medidas de distância ou velocidade feitas no vídeo (7.4). |
| **Biblioteca** | Atrito, fator de arrasto, tempo de percepção-reação, gravidade | Lista os coeficientes com a faixa e a referência; embaixo de cada um, a condição da fonte. Clique num: a observação da fonte aparece embaixo da lista. **Aplicar**: o valor e a faixa vêm da fonte citada. No relatório, a entrada leva **Condição** e **Observação**. |
| **Outro cálculo** | Velocidade no fim da marca (ou do último trecho), velocidade de saída | Lista as velocidades no início da marca, as velocidades na estação da guinada e as velocidades no impacto (com o veículo) de outros cálculos do caso. O raio da guinada e a velocidade crítica da curva não aparecem. |
| **Informar** | Todas | Você digita o valor e a **Fonte**. |
| **Padrão** | Eficiência, inclinação, velocidade final, gravidade, velocidade do veículo 2 no impacto | O valor de fábrica. |

Lista e observação longas rolam dentro do editor: **Cancelar** e **Aplicar**
ficam sempre à vista, no pé. Uma linha no pé da coluna, ao abrir, rola o editor
para dentro da vista.

**Incerteza.** Onde o editor pede, escolha a forma:

- **Fixo** — o valor entra como exato.
- **Faixa** — **Mínimo** e **Máximo**; qualquer valor entre eles é igualmente
  provável.
- **±** — **Valor** e **Incerteza-padrão**.
- **Mais provável** — **Mínimo**, **Mais provável** e **Máximo**.

**Sem incerteza.** Distância e atrito em **Fixo** (e eficiência, inclinação e
velocidade final fora do padrão) geram o aviso pericial **Entrada sem
incerteza**: a medida entra na conta como exata e o intervalo fica mais estreito
que o real. Para seguir assim, dê **Ciente** (9.7). Gravidade e valores no
padrão não pedem.

**Vídeo.** Medida com intervalo de 95 % entra com esse intervalo (ressalva
**Medida do vídeo aproximada por distribuição normal**). Se o intervalo não é
simétrico em torno do valor, vem o aviso pericial **Intervalo do vídeo
assimétrico em torno do valor**. Medida sem intervalo: o valor fica travado e
você escolhe a incerteza, como no croqui. As ressalvas que a medida tem no
vídeo vêm junto.

**Outro cálculo.** Use quando a frenagem passa por dois pavimentos: calcule
primeiro o trecho final; no trecho inicial, a **Velocidade no fim da marca** vem
de **Outro cálculo**. Entra o resultado inteiro do outro cálculo, com a
incerteza dele. Os dois pavimentos também cabem num cálculo só, em trechos
(9.3).

**Informar.** Sem **Fonte**, vem o aviso pericial **Entrada informada sem
fonte**.

### 9.5 Marca de 4 rodas

Ao clicar num vestígio de frenagem de 4 rodas, no croqui, aparecem duas opções:

- **Traçado** — o comprimento inteiro desenhado.
- **Descontado o entre-eixos** — o traçado menos o **Entre-eixos** (vem 2,6 m;
  troque pelo do veículo).

Exemplo: traçado 29,59 m, entre-eixos 2,6 m → 26,99 m.

Pelo **Traçado** vem o aviso pericial **Marca de 4 rodas sem desconto do
entre-eixos**: se as marcas das rodas traseiras cobrem as das dianteiras, a
distância real em frenagem é menor e a velocidade sai maior. Com o entre-eixos
de 2,6 m sem trocar, vem a ressalva **Entre-eixos no valor padrão**.

O editor reaberto mostra a escolha gravada (objeto, **Traçado** ou
**Descontado**, entre-eixos).

### 9.6 Ler o resultado

- **Velocidade no início da marca** — o valor central, em destaque.
- **Intervalo de abrangência de 95 %** — a faixa em que caem 95 % das
  simulações. É o número para o laudo.
- **Incerteza-padrão** — o desvio do resultado.
- **Histograma** — as simulações, com as marcas 2,5 %, 50 % e 97,5 %.
- **Limite** — digite um valor (a velocidade máxima da via, por exemplo) e
  tecle Enter. Aparece **Acima do limite**: a parte das simulações acima dele
  (**> 99 %**, **< 1 %** nas pontas). O limite também aparece no histograma.
  Um limite gravado com outro sentido aparece com o rótulo dele: **No limite ou
  acima**, **Abaixo do limite** ou **No limite ou abaixo**.
- **O que mais pesa** — quanto cada entrada responde pela incerteza do
  resultado. Entrada fixa não aparece. Para estreitar o intervalo, melhore a
  entrada do topo.
- **Ponto de virada** (com o limite preenchido) — para cada entrada, o valor em
  que o resultado central passa para o outro lado do limite, com as outras
  entradas paradas:
  - triângulo = vira **dentro** da faixa que você deu para a entrada;
  - setas = vira fora da faixa;
  - círculo cortado = não vira.
- **Iterações** e **Semente** — o número de simulações (vem 200 000; de 1 000 a
  1 000 000) e o ponto de partida do sorteio. A mesma semente dá o mesmo
  resultado; a do relatório refaz o cálculo. Enquanto o cálculo roda, os dois
  ficam travados.

Exemplo: marca de 63 m, atrito 0,8, o resto no padrão →
√(2 × 9,81 × 63 × 0,8) × 3,6 = **113,2 km/h**.

### 9.7 Avisos e Ciente

Os avisos ficam em **O que sai**, cada um com o ícone do nível:

- **Erro** — o cálculo não roda (falta entrada, valor fora do domínio).
- **Aviso pericial** (escudo) — tem botão **Ciente**. Enquanto houver um sem
  ciência, **Relatório (PDF)** e **Copiar conclusão** ficam desligados.
- **Aviso** (balão) e **Ressalva** (i) — não pedem nada; acompanham o resultado e vão
  para o PDF.

**Ciente** é um clique por aviso. Fica gravado com data e hora, e o relatório
imprime "ciente em …". Se você muda uma entrada e nasce um aviso pericial novo,
ele pede **Ciente** de novo.

### 9.8 Relatório, conclusão, memória e Refazer

- **Relatório (PDF)** — grava o relatório de cálculo em
  `Exportações/Reconstrução/` do caso. Aparece **Relatório gerado** com **Abrir
  pasta**. Seções: Pergunta e conclusão, Entradas, Método, Memória de cálculo,
  Incerteza, Avisos e ressalvas, Identificação. Sem nome do perito no caso nem
  no **Perfil do perito** (10), responde **Caso sem perito**.
- **Copiar conclusão** — copia a frase da conclusão, a mesma do PDF, para colar
  no laudo. Aparece **Conclusão copiada**. Se não copiou: **Conclusão não
  copiada**, com o ícone no botão.
- **Memória de cálculo** — a fórmula e cada passo com os números do cálculo.
  **Fechar** ou Esc.
- **Refazer** — recalcula com as entradas e a semente gravadas e compara os
  números com os gravados:
  - **Igual** — os números batem;
  - **Diferente** — lista cada número que mudou (gravado e refeito);
  - **Não comparável** — o cálculo foi gravado por outra versão do motor de
    cálculo.

Cálculos e relatórios feitos nas versões anteriores do módulo abrem iguais, e o
**Refazer** responde **Igual**. O relatório de um cálculo sem incerteza não traz
mais o histograma vazio na seção 5.

### 9.9 Quando a origem muda

O cálculo guarda o valor lido. Se depois você muda o croqui, a medida do vídeo
ou o outro cálculo de onde a entrada veio:

1. A linha da entrada troca o ✓ verde (**Origem conferida**) por um triângulo
   amarelo (**Origem alterada**). Se a origem foi apagada: **Origem não
   encontrada**.
2. Em **Avisos** aparece o aviso pericial **Origem alterada depois da leitura**.
   Na lista de cálculos, o cálculo passa ao triângulo (aviso pericial sem
   ciência).
3. Escolha um caminho:
   - **Ler de novo** (setas em círculo, na linha) — lê o valor de agora e
     recalcula. O ✓ volta.
   - **Ciente** — mantém o valor lido antes. O relatório registra que a origem
     mudou depois da leitura.

Se a origem volta a ser o que era, o ✓ volta quando você abre outro cálculo e
retorna a este, sem sair do módulo.

Se a origem é outro cálculo que também está com a origem alterada, resolva
primeiro nele (**Ler de novo** ou **Ciente**). Antes disso, **Ler de novo** aqui
responde **Há aviso pericial sem ciência · <título do cálculo de origem>**.

### 9.10 Seria evitável no limite da via?

Responde se o veículo, na velocidade regulamentar, pararia antes do ponto de
impacto, percebendo o perigo no mesmo ponto, com o mesmo tempo de
percepção-reação e no mesmo pavimento.

**A conta.** Compara duas distâncias:

- **Distância retroagida** (DR): da posição do veículo no instante em que o
  perigo se tornou perceptível até o ponto de impacto. É uma medida do caso:
  croqui, vídeo ou informada.
- **Distância de não escapada** (DNE): o que o veículo percorre na velocidade
  regulamentar até parar, reação mais frenagem:
  DNE = v_reg·t_PR + v_reg²/(2·a), com a = g·(μ·η·cos θ + sen θ).

**Margem (DR − DNE)** positiva: pararia antes do ponto de impacto, com essa
folga. Negativa: chegaria ao ponto de impacto ainda em movimento.

**Criar.**

1. **Novo cálculo** → **Evitabilidade · DR × DNE**, sob **Seria evitável no
   limite da via?**.
2. **Distância retroagida**: **Croqui** (a medida que vai da posição na
   percepção ao ponto de impacto), **Vídeo** (com medida de vídeo no caso) ou
   **Informar**.
3. **Velocidade regulamentar**: só **Informar**, com a **Fonte** (placa,
   regulamentação da via).
4. **Tempo de percepção-reação**: **Biblioteca** ou **Informar**.
5. **Atrito pneu–pavimento**: **Biblioteca** ou **Informar**, como na frenagem.
6. **Eficiência de frenagem**, **Inclinação da via** e **Gravidade** vêm no
   padrão (100 %, 0 %, 9,81 m/s²).

Distância retroagida, tempo e atrito em **Fixo** pedem **Ciente** (**Entrada
sem incerteza**, 9.4). Se a DR veio do croqui e o croqui muda, vale 9.9.

**Tempo de percepção-reação na biblioteca.** Uma entrada, de Lerner et al.
(1995):

| Entrada | Valor | Condição da fonte |
|---|---|---|
| **Surpresa · objeto na via · dia** | 1,51 s · u = 0,39 s | barril amarelo que surge de trás da vegetação rolando em direção à pista, cerca de 61 m à frente; surpresa; dia, pista seca; cerca de 64 km/h; medido do surgimento do objeto até o pé no freio; 56 condutores que frearam: 14 de 20 a 40 anos, 18 de 65 a 69, 24 de 70 ou mais |

Na conta, entra em distribuição normal cortada em média ± 3,5 desvios (0,145 s a
2,875 s). Um tempo informado entre 0,75 s e 2,27 s não dá aviso; fora disso
(2,5 s, por exemplo), a linha mostra **Valor fora das faixas da biblioteca**
(só na tela).

O tempo pesa muito. No caso da fonte do método (DR 38 m, 60 km/h), com 1,0 s a
probabilidade passa de 99 %; com o tempo de Lerner cai para 28 %
(**Inconclusivo**), e o **Ponto de virada** mostra a partir de quanto o tempo
muda o lado (1,28 s).

**Ler o resultado.**

- **Parada antes do impacto**: a probabilidade de, na velocidade regulamentar,
  parar antes do ponto de impacto (a parte das simulações com margem igual ou
  maior que zero). O ícone dá o lado:
  - ✓ **Pararia antes do impacto**: 97,5 % ou mais;
  - ✕ **Não pararia antes do impacto**: 2,5 % ou menos;
  - ? **Inconclusivo**: entre os dois, quando o intervalo de 95 % da margem
    contém o zero.

  Sem incerteza nas entradas, o cartão não mostra probabilidade e o lado é o
  sinal da margem; margem exatamente zero é **Inconclusivo**.
- **Margem (DR − DNE)**: o valor central, o **Intervalo de abrangência de 95 %**
  e a **Incerteza-padrão**, com o histograma das simulações.
- **DR × DNE**: as duas distâncias numa régua que começa em 0 m, cada uma com o
  intervalo de 95 % e o valor central. A DNE leva a cor do lado.
- **O que mais pesa**: como em 9.6, para a margem.
- **Ponto de virada**: para cada entrada, com as outras paradas, o valor em que
  a margem central muda de sinal: **vira acima de**, **vira abaixo de** ou
  **não vira**. Triângulo = vira dentro da faixa que você deu: o lado depende
  dessa entrada.
- Este cálculo não tem **Limite**.

Em **Avisos** vêm sempre as ressalvas **Percepção no mesmo ponto na velocidade
regulamentar** e **Só a parada antes do ponto de impacto**. Na lista, a linha
mostra a probabilidade e a margem (**> 99 % · 4,7 m**); sem incerteza, só a
margem.

**A conclusão.** A frase diz as premissas (percepção no mesmo ponto, mesmo
tempo, mesmo pavimento), a margem com o intervalo de abrangência de 95 % e a
probabilidade de parar antes de alcançar o ponto de impacto (k de M
iterações). Quando o lado é **Inconclusivo**, acrescenta que o resultado não
permite afirmar que pararia nem que não pararia. Quando é **Inconclusivo** ou
**Não pararia antes do impacto**, acrescenta que a conta não examina o desvio
da trajetória nem se, chegando mais tarde ao ponto de impacto, o veículo
deixaria de encontrar a outra parte.

**O que a conta não afirma.** Examina só a parada antes do ponto de impacto.
Não examina desvio nem a chegada mais tarde; não diz que o condutor de fato
percebeu o perigo naquele ponto (a DR é a adotada); não diz nada da conduta da
outra parte. A frase nunca diz "inevitável".

**No relatório (PDF).** Na seção 1, depois da pergunta: o lado (**Pararia antes
do impacto**, **Não pararia antes do impacto** ou **Inconclusivo**);
**Probabilidade de parar antes do impacto, na velocidade regulamentar: P (k de
M iterações)**, só com incerteza; e **Margem (DR − DNE): c, intervalo de
abrangência de 95 % de lo a hi**. A memória de cálculo traz cada passo:
desaceleração, distância percorrida no tempo de percepção-reação, distância de
frenagem até parar, DNE e margem.

**Fonte do método.** Silva e Fernandes (2026), equação (2): preprint (SciELO
Preprints), sem revisão por pares. A mesma estrutura está no NCHRP 400 (Fambro
et al., 1997). O SICRO reproduz o caso do artigo: a 60 km/h, DNE 33,3 m [31,3;
35,4] e margem 4,7 m [2,3; 7,0], probabilidade superior a 99 %; a 70 km/h,
margem −4,1 m, probabilidade inferior a 1 %. A DNE a 70 km/h publicada (45 ±
3 m) não sai da equação do próprio artigo (dá 42,1 m); o sinal da margem é o
mesmo. Reproduz também a Tabela 57 do NCHRP 400 (82,5 m, 182,9 m e 31,0 m).

### 9.11 Velocidades no impacto (momentum)

Dá a velocidade dos veículos no instante do impacto pela conservação da
quantidade de movimento, a partir das massas, das direções e das velocidades
de saída. Dois modelos, sob **Qual era a velocidade?**:

| Modelo | Quando | O que dá |
|---|---|---|
| **Momentum · colisão em ângulo** | As trajetórias se cruzam. | A velocidade dos dois veículos no impacto. |
| **Momentum · colisão alinhada** | Os dois na mesma reta: o veículo 1 alcança o 2 (traseira, veículo parado atingido). | A velocidade do veículo 1 no impacto, com a do veículo 2 conhecida. |

**Os ângulos.** Todo ângulo é a direção para onde o veículo vai, medida a
partir da direção de aproximação do veículo 1 (0°), positiva no sentido
anti-horário, vista de cima. O ícone **Anti-horário** no campo lembra o sentido.
Unidade **°** ou **rad**; o campo aceita até ±360°.

- **Aproximação do veículo 2**: para onde o veículo 2 ia antes do impacto.
  Vindo da direita do veículo 1 e seguindo para a esquerda dele: +90°. Vindo da
  esquerda: −90°.
- **Direção de saída**: para onde cada veículo foi logo depois do impacto (do
  ponto de impacto para a posição de repouso, ou pela marca pós-impacto).

Para medir: trace no croqui a reta da aproximação do veículo 1 passando pelo
ponto de impacto e meça com o transferidor cada outra direção a partir dela.
Anti-horário no desenho é positivo; horário, negativo.

Exemplo (Gloekler, 2022): veículo 1 indo para leste (0°); veículo 2 indo para o
norte, **Aproximação do veículo 2** +90°; os dois saem para nordeste,
**Direção de saída** +31,9° (veículo 1) e +27,3° (veículo 2).

**O sinal.** Trocar o sinal de todos os ângulos (a cena espelhada) dá as mesmas
velocidades. Trocar o sinal de um só, não. No exemplo, com a direção de saída
do veículo 2 em −27,3°, a conta dá 6,1 km/h no lugar de 65,6 km/h, sem aviso;
com a do veículo 1 trocada, o cálculo é recusado (**Valor fora do domínio do
modelo**). A figura **Direções** mostra a seta do lado errado: confira-a sempre
contra o croqui.

**Criar (colisão em ângulo).**

1. **Novo cálculo** → **Momentum · colisão em ângulo**.
2. **Aproximação do veículo 2**: **Informar**, com a incerteza e a **Fonte**.
3. Nos blocos **Veículo 1** (com **→ 0°**, a referência) e **Veículo 2**:
   - **Massa**: com ocupantes e carga, por **Informar** (documento do veículo,
     pesagem);
   - **Direção de saída**: **Informar**;
   - **Velocidade de saída**: **Outro cálculo**, **Vídeo** ou **Informar**.
4. Os dois blocos são fixos: não se acrescenta nem se tira veículo.

Entrada em **Fixo** pede **Ciente** (**Entrada sem incerteza**, 9.4).

**De onde vêm as velocidades de saída.** Em geral, de um cálculo de frenagem
ou de trechos de cada veículo depois do impacto, até o repouso: faça esses
cálculos primeiro e escolha-os em **Outro cálculo**. A velocidade no impacto
de outro momentum também serve (colisões em sequência); na lista ela vem com o
veículo: **… · Velocidade no impacto · Veículo 2**. O ΔV não aparece. O mesmo
cálculo nas duas velocidades de saída é recusado: **Cálculo de origem com a
mesma semente**.

Com as velocidades de saída vindas de cálculos de trechos, o cálculo demora
mais: cerca de 9 s com dois cálculos de 6 trechos (200 000 iterações).

**Ler o resultado.**

- **Velocidade no impacto · Veículo 1** e **Velocidade no impacto · Veículo
  2**: cada uma com o valor central, o **Intervalo de abrangência de 95 %**, a
  **Incerteza-padrão** e o histograma.
- **Por veículo**:
  - **ΔV**: a variação de velocidade do veículo no impacto (a diferença, como
    vetor, entre a velocidade de saída e a de impacto);
  - **PDOF**: a direção principal da força, de onde vem a força sobre o
    veículo, a partir da frente dele, positiva para a direita, como no relógio
    (0° de frente, 90° pela direita, −90° pela esquerda; 30° por hora). Perto de
    ±180° o intervalo continua sem saltar (**170,4° a 201,7°**, por exemplo).
- **Energia cinética depois / antes**: a energia dos dois logo depois do
  impacto, em % da de antes.
- **Direções**: as quatro direções informadas, vista de cima, a partir da
  aproximação do veículo 1. Tracejado: aproximação; cheio: saída; "1" e "2" em
  cada seta. As setas têm o mesmo tamanho: não representam velocidade.
- **O que mais pesa**: um para cada velocidade, como em 9.6.
- Este cálculo não tem **Limite** nem **Ponto de virada**.

**Avisos.**

- **Direções de aproximação quase alinhadas** (aviso pericial): as direções de
  aproximação dos dois ficam a menos de 20° do alinhamento. Aí 1° de erro na
  direção de saída muda as velocidades em 10 % ou mais. Com 15° e 2° de
  incerteza nos ângulos, o intervalo de 95 % fica quase da largura da própria
  velocidade (24 a 70 km/h para 50 km/h). A menos de 10°, as iterações são
  descartadas e, no caso central, o cálculo é recusado: use a colisão alinhada.
- **Energia cinética maior depois do impacto** (aviso pericial): com os valores
  centrais, a energia depois passa da de antes. Massas, direções ou velocidades
  de saída estão incoerentes entre si.
- **Mesma grandeza com incerteza em duas origens** (aviso pericial, um por
  veículo): as duas velocidades de saída vêm de cálculos que usam, com
  incerteza, a mesma entrada da biblioteca (o atrito do mesmo pavimento, por
  exemplo), sorteada em separado em cada um. Se for a mesma grandeza física, o
  intervalo sai mais estreito ou mais largo que o correto, conforme a
  geometria; a conclusão diz o sentido de cada veículo. Medido: dois arrastos
  para o mesmo lado, os dois mais estreitos; saídas para lados opostos, o do
  veículo 2 mais largo.
- Ressalvas, sempre: **Forças externas desprezadas no impacto**, **Velocidades
  no instante do impacto**, **PDOF medida pela direção de aproximação** e
  **Intervalos dependentes entre si**.
- **Valor fora do domínio do modelo** (erro): ângulo fora de ±360°, ou o caso
  central a menos de 10° do alinhamento ou com velocidade de impacto negativa
  (em geral, um ângulo com o sinal trocado).

**Colisão alinhada.**

1. **Novo cálculo** → **Momentum · colisão alinhada**. O veículo 1 é o que
   alcança o outro.
2. **Velocidade do veículo 2 no impacto**: vem no **Padrão**, parado
   (0 km/h). Se ele andava, troque.
3. **Veículo 1** e **Veículo 2**: **Massa** e **Velocidade de saída**, como na
   colisão em ângulo.

O resultado é **Velocidade do veículo 1 no impacto**, lido como em 9.6 (com
**Limite**), e **Por veículo** com o **ΔV** e a **Energia cinética depois /
antes**. As velocidades contam no sentido de marcha do veículo 1 (ressalva
**Saídas no sentido de marcha do veículo 1**). Com os valores centrais, se o
veículo 1 sai mais rápido que o 2, vem o aviso pericial **Veículo 1 sai mais
rápido que o veículo 2**: o que alcança não ultrapassa o outro, e as
velocidades de saída podem estar trocadas entre os veículos. **Energia cinética
maior depois do impacto** vale aqui também.

**A conclusão.** Na colisão em ângulo, a frase dá as duas velocidades, cada uma
com o intervalo de abrangência de 95 %, e diz as premissas: as entradas
tratadas como independentes e a conservação da quantidade de movimento no
impacto. Com a mesma grandeza nas origens, acrescenta o sentido de cada
intervalo. Com as duas velocidades incertas, termina dizendo que os dois
intervalos decorrem das mesmas medidas e não são independentes entre si: não
os combine (na velocidade relativa, por exemplo). Sem incerteza: "calcula-se a
velocidade do veículo 1 no impacto em 108,7 km/h e a do veículo 2 em
65,64 km/h". Na colisão alinhada, a frase é a da frenagem, com "admitido o
veículo 2 parado no impacto" (quando no padrão) e a conservação da quantidade
de movimento.

**O que a conta não afirma.** Dá a velocidade no instante do impacto, não a de
antes de uma frenagem anterior a ele (essa se calcula à parte, com a velocidade
no impacto como velocidade no fim da marca). ΔV e PDOF não entram na frase:
servem para conferir (a PDOF contra o lado do dano). Não diz quem causou nem
quem tinha preferência.

**No relatório (PDF).** Na seção 1, **Velocidade no impacto · Veículo 1: c,
intervalo de abrangência de 95 % de lo a hi** e a do veículo 2. Depois da
tabela de entradas, a figura de direções, com a legenda **Direções informadas,
vista de cima, a partir da aproximação do veículo 1 (setas sem escala;
tracejado: aproximação; cheio: saída)**; em tons de cinza, "1"/"2" e
tracejado/cheio identificam as setas. O método traz a convenção dos ângulos e
da PDOF; a seção 5, o Monte Carlo, o histograma e o balanço de cada velocidade,
ΔV e PDOF por veículo e a energia. Quando uma velocidade de saída vem de outro
momentum, a procedência diz o veículo (**saída Velocidade no impacto · Veículo
2**).

**Premissa do método.** Durante o contato, as forças externas (pneu–pavimento)
são desprezíveis frente às do impacto, e a quantidade de movimento dos dois
se conserva; cada veículo é tratado como um ponto, sem rotação. Com rotação
relevante depois do impacto, a direção e a velocidade de saída medidas podem
não ser as da separação.

**Fonte do método.** Krzemień et al. (2026), eqs. (1) e (2), revisado por
pares; Gloekler (2022), dissertação de mestrado; McNally e Bartlett (2002);
OpenStax, University Physics v. 1, seções 9.4 e 9.5; a PDOF por Johnson
(2011). O SICRO reproduz Gloekler (2022), Fig. 13: 108,7 km/h (99,1 ft/s;
67,5 mph) e 65,64 km/h (59,82 ft/s; 40,8 mph); McNally e Bartlett (2002),
Exemplo I: 10,9 e 92,4 mph; e, na colisão alinhada, OpenStax, exemplo 9.13:
99,26 km/h (27,5 m/s na fonte, que arredonda 11,0 m/s antes) e energia depois /
antes de 40 %.

### 9.12 Velocidade pela marca de guinada

Dá a velocidade do veículo no início de uma marca de guinada (a marca curva que
o pneu deixa quando o veículo esterçado escorrega de lado) pelo raio da marca:
corda e flecha, raio, velocidade no limite de aderência lateral.

**A conta.** Em cada estação:

- raio: R = C²/(8·M) + M/2 (C = corda, M = flecha);
- velocidade: v = √(g·R·(μ + e)/(1 − μ·e)) (μ = atrito pneu–pavimento,
  e = superelevação).

Exemplo: corda 20 m, flecha 50 cm, atrito 0,7, o resto no padrão → R = 20² /
(8 × 0,5) + 0,25 = 100,25 m; √(9,81 × 100,25 × 0,7) × 3,6 = **94,46 km/h**.

**Criar.**

1. **Novo cálculo** → **Guinada · marca de pneu**, sob **Qual era a
   velocidade?**.
2. Vem a **Estação 1 · início da marca**, com **Corda** e **Flecha**: **Croqui**
   ou **Informar**.
3. **Acrescentar estação** para cada corda a mais ao longo da marca, no sentido
   do movimento. O máximo é 6. A **Estação 2** nova aparece vazia; passa a ser
   gravada quando recebe a primeira entrada (até ter as duas, o cálculo fica
   incompleto). **Subir**, **Descer** e **Tirar estação** como nos trechos
   (9.3).
4. **Atrito pneu–pavimento**: **Biblioteca** ou **Informar**.
5. **Superelevação** vem no padrão, 0 % (a conclusão diz "admitida a pista sem
   superelevação"), e **Gravidade**, 9,81 m/s².

**As estações.** Em cada uma, a corda é a reta entre dois pontos da marca; a
flecha, a distância do meio da corda até a marca, na perpendicular. Meça a
marca do pneu dianteiro externo. A **Estação 1** é a mais perto do início da
marca: a velocidade principal é a dela. Use corda de 15 m ou mais: nos ensaios
publicados, a de cerca de 10 m não deu resultado confiável.

**Corda e flecha do croqui.** No croqui viário com escala, desenhe a marca com
o vestígio **Derrapagem em curva** e ajuste a curvatura pela alça. Na
**Corda**, aba **Croqui**, só os vestígios **Derrapagem em curva** aparecem,
como **D1 · Corda**; na **Flecha**, como **D1 · Flecha**. O número é o mesmo da
**Corda (C)** e da **Flecha (M)** do inspetor do croqui. Um vestígio dá uma
estação: para mais estações, um vestígio para cada uma, ou **Informar**.

Se o croqui muda depois, vale 9.9: a linha acusa **Origem alterada** (qualquer
mudança no arquivo do croqui acusa, mesmo em outro objeto) e o relatório pede
**Ciente**; **Ler de novo** traz o número novo. Vestígio que virou reta: **Ler
de novo** responde **Medida de origem inválida** e a linha fica com o valor de
antes. Vestígio apagado: **Origem não encontrada**.

**Flecha em cm ou m.** A flecha informada abre em **cm**; para metros, troque
em **Unidade**. 60 cm e 0,60 m dão o mesmo resultado. A flecha lida do croqui
aparece em metros (**1,16 m**), como no inspetor. Um valor em metros digitado
no campo de cm (0,35 no lugar de 35) dá raio enorme (1128 km/h no caso
conferido) e o aviso **Flecha pequena para a medida**.

**O coeficiente.** O usual é o de deslizamento, medido em frenagem com as
rodas travadas (Royal Society, 2022). A **Biblioteca** é a mesma da frenagem:
vem de tabelas de frenagem, que não dizem se o ensaio foi com as rodas
travadas ou com ABS, e não medem a aderência lateral. Nos ensaios do TRL
(Lambourn et al., 2007), com o coeficiente de deslizamento a velocidade
calculada ficou abaixo da medida, muitas vezes em mais de 10 %; com o de pico,
acima, por menos. Coeficiente medido no local entra por **Informar**, com a
**Fonte**. A ressalva **Atrito na direção transversal** vem sempre.

**A superelevação.** A inclinação transversal da pista, em **%** ou **°** (até
±15°, que é ±26,8 %).

- Positiva: pista caída para dentro da curva (a borda de dentro mais baixa,
  como na superelevação de projeto). A velocidade sobe.
- Negativa: pista caída para fora da curva. A velocidade desce.

Ao lado do valor, o ícone (**Caída para dentro da curva** / **Caída para fora
da curva**) e o texto **para dentro** ou **para fora** dão o lado; com 0, nada.
Exemplo, raio 100,25 m e atrito 0,7: pista plana 94,46 km/h; +5 % (caída para
dentro) 99,53 km/h; −5 % (caída para fora) 89,47 km/h. Com o sinal trocado a
conta não avisa: confira o lado no local.

**Ler o resultado.**

- **Velocidade no início da marca**: a velocidade na Estação 1, com o
  intervalo de 95 % e a incerteza-padrão, lida como em 9.6 (com **Limite**).
- **Raio da trajetória**: o raio de cada estação.
- **Velocidade na estação**: a velocidade de cada estação. As estações partem
  do mesmo atrito, da mesma superelevação e da mesma gravidade: as velocidades
  delas não são estimativas independentes e não se combinam como se fossem.
- **O que mais pesa**: em geral, a flecha.

Com 6 estações e 200 000 iterações, o cálculo leva cerca de 3,4 s.

**Avisos.**

- **Flecha pequena para a medida** (aviso pericial): numa estação, 1 cm de
  erro na flecha mudaria o raio em 10 % ou mais (a velocidade, em cerca de
  5 %). Acontece abaixo de cerca de 10 cm de flecha: com corda de 20 m, 6 cm
  avisa e 12 cm não. O erro de 1 cm é fixo e não olha a incerteza que você
  deu: 10 ± 3 cm não avisa (o intervalo já leva os 3 cm). Corda mais longa dá
  flecha maior.
- **Raios não decrescem ao longo da marca** (aviso pericial, na estação
  seguinte): o raio de uma estação passa o da anterior além da incerteza das
  duas (1,96 vez a incerteza-padrão combinada). No limite de aderência o raio
  diminui ao longo da marca; raio que cresce indica marca que pode não ser de
  guinada, estações fora de ordem ou erro de medida. Estações invertidas
  sempre acusam.
- **Corda curta** (aviso): corda abaixo de 15 m.
- Ressalvas, sempre: **Premissas do método da guinada**, **Raio da marca
  tomado como o do centro de massa** e **Atrito na direção transversal**. Com
  uma estação, **Uma estação só**: a conta não confere se os raios diminuem.

**Flecha pequena para a incerteza.** O método não se aplica a flecha muito
pequena em relação à incerteza da medida. Com 5 ± 2 cm, parte dos sorteios dá
flecha zero ou negativa e é descartada; o intervalo perde a ponta de cima, e a
tabela **Monte Carlo · Raio da trajetória** do relatório pode imprimir "0 m". O
programa avisa: **Flecha pequena para a medida** e **Iterações fora do domínio
do modelo**, com a contagem em **Fora do domínio**.

**Sem desconto da bitola.** O raio é o da marca do pneu dianteiro externo,
tomado como o da trajetória do veículo, sem descontar meia bitola (Royal
Society, 2022, citando Lambourn, 1989). Descontar meia bitola de 1,5 m
baixaria a velocidade em 1,26 % com raio de 30 m e em 0,31 % com 120 m.

**Usar a velocidade em outro cálculo.** Em **Outro cálculo** aparecem
**Velocidade no início da marca** e **Velocidade na estação · Estação k** da
guinada:

- como **Velocidade no fim da marca** de uma frenagem anterior à guinada;
- como **Velocidade de saída** de um momentum.

O **Raio da trajetória** não aparece. Com o mesmo atrito da biblioteca nos dois
cálculos, vem **Mesma grandeza com incerteza no cálculo de origem**. Se a
guinada muda depois, quem a usa acusa **Origem alterada** (9.9).

**A conclusão.** "Admitidas as entradas e as distribuições do relatório de
cálculo anexo, tratadas como independentes, e admitidos a marca como de
guinada por esterçamento e o veículo no limite de aderência lateral ao longo
dela, sem frenagem nem aceleração relevantes, estima-se a velocidade do veículo
no início da marca em 98,8 km/h, com intervalo de abrangência de 95 % de
95,3 km/h a 102,4 km/h (simulação de Monte Carlo, 200.000 iterações)." Com a
superelevação no padrão, entra "e admitida a pista sem superelevação". O raio
e o coeficiente ficam no relatório.

**O que a conta não afirma.** Dá a velocidade no início da marca, não a do
impacto nem a de antes da marca. Não afirma que a marca é de guinada: é
premissa. Não diz quem causou nem quem tinha preferência.

**Premissas do método.** O veículo no limite de aderência lateral ao longo da
marca medida, sem frenagem nem aceleração relevantes; guinada provocada pelo
esterçamento (não por colisão anterior, buraco ou mudança de pavimento); marca
de guinada verdadeira (estrias diagonais); atrito constante no trecho; marcas
dianteira e traseira sem se afastar mais que cerca de meia bitola no trecho
medido. Fora dessas condições o método erra num sentido que a conta não diz.
Sem considerar a forma de condução, a velocidade pelo método pode ficar até
13,5 % abaixo ou até 10 % acima da real (norma SAE J2969, citada pela Royal
Society, 2022).

**No relatório (PDF).** Na seção 1, **Velocidade no início da marca: c,
intervalo de abrangência de 95 % de lo a hi**. Nas entradas, as de cada
estação sob **Estação 1 · início da marca**, **Estação 2**…; a flecha na
unidade em que entrou; a superelevação com o lado ("4,00 % (caída para dentro
da curva)"); a corda e a flecha do croqui com o vestígio ("corda 30,00 m (reta
entre as pontas do traçado)", "flecha 1,23 m (ordenada média da corda…)"). Na
memória de cálculo, "e = 4 ÷ 100 = 0,04" (em grau, "e = tan(10°) =
0,176327"), "M₁ [m] = M₁ [cm] ÷ 100" para a flecha em cm, o raio e a
velocidade de cada estação e a conversão para km/h. Na seção 5, **Monte Carlo
· Raio da trajetória (m)** e **Monte Carlo · Velocidade na estação (km/h)**.

Um cálculo com a flecha em cm ou lida do croqui não abre na versão anterior do
SICRO (cadeado na lista); nada é regravado.

**Fonte do método.** McNally e Bartlett (2002) e Zębala et al. (2018), o
raio; NCHRP 774 (Torbic et al., 2014), eq. 6, a velocidade com superelevação;
Royal Society (2022) e TRL PPR223 (Lambourn et al., 2007), o coeficiente, a
marca e a corda. O SICRO reproduz: McNally e Bartlett, corda de 50 ft e flecha
de 20 in, raio de 188,3 ft; Zębala et al., Tab. 3 e 4, os raios e as
velocidades inteiros da fonte; TRL, Tab. 1, 44 e 51 mph com atrito 0,77 e
1,02. Isso reproduz a conta das fontes; não valida o método.

### 9.13 Velocidade crítica da curva

Dá a velocidade crítica de uma curva: a maior com que ela pode ser percorrida
sem derrapagem, com o atrito adotado. É da curva, não de um veículo.

1. **Novo cálculo** → **Velocidade crítica da curva**, sob **Qual era a
   velocidade?**.
2. **Raio da curva**: **Informar**, em m, com a incerteza e a **Fonte**.
3. **Atrito pneu–pavimento**, **Superelevação** e **Gravidade**: como na
   guinada (9.12), com o mesmo sinal da superelevação.

A conta é a da guinada com o raio dado: v_c = √(g·R·(μ + e)/(1 − μ·e)).
Exemplo: raio 20 m, atrito 0,7, g 9,8: pista plana **42,17 km/h**
(11,7 m/s); 10° caída para dentro, **50,39 km/h** (14,0 m/s).

O resultado é **Velocidade crítica da curva**, lido como em 9.6. Na lista vem
com o prefixo: **crítica 42,17 km/h**.

**Não é velocidade de veículo.** Não aparece em **Outro cálculo** e não pode
ser usada como velocidade de outro cálculo (frenagem, evitabilidade,
momentum). Não diz que um veículo passou dela nem que chegou a ela.

**Diferença para o Croqui.** O inspetor do vestígio **Derrapagem em curva**
mostra a **Velocidade crítica de referência**: √(μ·g·R) com o raio da marca e o
μ do vestígio, sem superelevação, sem incerteza, em km/h inteiros. É uma
referência do desenho, não o número da Reconstrução.

**Ressalvas, sempre.**

- **Curva pelo atrito, sem tombamento**: a conta trata um veículo qualquer
  como ponto no limite de aderência lateral, com o atrito disponível adotado
  (não o de projeto da via, que é de conforto), e não examina o tombamento,
  que em veículo alto pode vir antes da derrapagem.
- **Atrito na direção transversal**: o coeficiente da biblioteca vem de
  tabelas de frenagem. Nos ensaios do TRL o sentido do erro foi medido em
  marcas de guinada; na velocidade crítica de uma curva, não.

**A conclusão.** "… e admitido o atrito pneu–pavimento adotado como o
disponível na curva, calcula-se a velocidade crítica da curva, a maior com que
ela pode ser percorrida sem derrapagem com esse atrito, em 42,17 km/h." Não
fala de veículo. No relatório, a seção 1 traz **Velocidade crítica da curva:
c**, com o intervalo quando há incerteza.

**Fonte do método.** NCHRP 774 (Torbic et al., 2014), eq. 6; LibreTexts 2.7.1
(Duston, 2025), Example 1, que o SICRO reproduz (11,7 m/s e 14 m/s); TRL
PPR223 (Lambourn et al., 2007) para a ressalva do coeficiente.

### 9.14 Energia de deformação e velocidade equivalente de barreira

Dá a energia que a deformação do veículo absorveu, pelo perfil de esmagamento
medido nele e pelos coeficientes de rigidez A e B, e a velocidade equivalente
de barreira (EBS). Dois cálculos, sob **Qual foi a severidade do impacto?**:

| Cálculo | A e B vêm de |
|---|---|
| **Energia de deformação · perfil de esmagamento** | A **Biblioteca** (tabelas por classe de veículo) ou **Informar**. |
| **Energia de deformação · rigidez pelo ensaio de barreira** | Um ensaio de barreira do mesmo modelo de veículo, na face danificada. |

**A conta.** Em cada trecho entre duas estações, com Δw = L/(n − 1) (L =
largura do dano, n = número de estações):

- energia: E = (1 + tan²α)·Σ Δw·[A·(Cₖ + Cₖ₊₁)/2 + B·(Cₖ² + Cₖ·Cₖ₊₁ +
  Cₖ₊₁²)/6 + A²/(2B)] (C = esmagamento, α = ângulo da força com a normal);
- EBS: v = √(2E/m) (m = massa do veículo).

Exemplo: Tab. 1 · lateral · classe 3 (A 173,3 lb/in, B 57,1 lb/in²), largura
1,10 m, estações 5, 12, 18 e 9 cm, massa 1200 kg, ângulo 0° → energia
8964,9 J, **EBS 13,92 km/h**.

**Criar.**

1. **Novo cálculo** → **Energia de deformação · perfil de esmagamento**, sob
   **Qual foi a severidade do impacto?**.
2. **Renomear** (lápis) com o nome do veículo: **Energia do veículo 1**. Dois
   cálculos de energia nascem com o mesmo título, e é o título que o ΔV mostra
   (9.15).
3. **Largura do dano**, **Massa do veículo** e o **Esmagamento** de cada
   estação: **Informar**, com a incerteza e a **Fonte**. A largura abre em m
   (aceita cm); o esmagamento, em cm (aceita m).
4. **Rigidez A** e **Rigidez B**: **Biblioteca** ou **Informar**.
5. **Ângulo da força com a normal** vem no padrão, **0°**.

**O perfil de esmagamento.** O cálculo abre com **Estação 1** e **Estação 2**
vazias. Meça o esmagamento na perpendicular à superfície original do veículo,
em estações igualmente espaçadas ao longo da largura do dano, a **Estação 1**
numa ponta. **Acrescentar estação** até 6; **Subir**, **Descer** e **Tirar
estação** como nos trechos (9.3). **Tirar estação** pede confirmação (**Tirar
estação?**, **Cancelar**, **Tirar**) e renumera as que ficam. O protocolo do
CRASH3 mede 2, 4 ou 6 estações; com 3 ou 5 vem o aviso **Perfil fora de 2, 4
ou 6 estações** (a conta vale para qualquer número de estações igualmente
espaçadas). A ordem das estações não muda a energia.

**Os coeficientes da biblioteca.** Na **Rigidez A** (ou **B**), aba
**Biblioteca**: 34 pares de Hicks (1993), da Tabela 1 (padrões de classe do
CRASH3: frente, lateral e traseira) e da Tabela 3 (médias de ensaios de carros
de 1970 a 1984; sem a lateral da classe 2, que tem só 2 ensaios). Cada item
mostra a tabela, o setor, a classe com o entre-eixos em polegadas e em
milímetros, e **A … lb/in · B … lb/in²**. Escolha o item da classe do veículo
pelo entre-eixos e clique **Aplicar**: A e B entram juntos, com o ícone **Par
A/B da biblioteca** nas duas linhas. Trocar uma das duas à mão mostra **Par A/B
desfeito** nas duas.

Esses coeficientes vêm de ensaios de veículos americanos das décadas de 1970 e
1980: não representam a frota atual nem a brasileira, e a média da classe
esconde a diferença entre modelos (ressalva **Coeficientes de veículos
americanos antigos**). Com o ensaio de barreira do mesmo modelo, prefira o
cálculo pelo ensaio.

**A e B entram como valor exato.** O editor só mostra **Valor**, com o cadeado
**Rigidez sem incerteza**; o intervalo não inclui a incerteza deles, e vem o
aviso pericial **Rigidez sem incerteza**, com **Ciente**. Em **O que mais
pesa** e no balanço do relatório, A e B aparecem com "—" (não avaliado), não
com 0 %.

**Confira a unidade de A e B.** A aceita kN/m, lb/in e N/m; B, kN/m², lb/in²
e N/m². A em lb/in ou em kN/m dá a mesma energia quando o número é o da
unidade escolhida. Um número em lb/in digitado no campo de kN/m dá **Valor fora
das faixas da biblioteca** na A e na B, mas em 2 das 34 classes um B em lb/in²
digitado em kN/m² não é acusado: confira sempre a unidade contra a da fonte.

**Pelo ensaio de barreira.** **Novo cálculo** → **Energia de deformação ·
rigidez pelo ensaio de barreira**. No lugar de A e B:

- **Velocidade do ensaio**, **Massa do veículo do ensaio**, **Esmagamento médio
  do ensaio** e **Largura do dano no ensaio**: os dados do ensaio entram como
  valor exato (o editor só mostra **Valor**, com o cadeado **Entrada sem
  incerteza**);
- **Velocidade sem deformação permanente** (b₀): a maior velocidade de choque
  que não deixa deformação; entra com incerteza (**Faixa** ou **±**), e é ela
  que leva a incerteza da rigidez.

A conta tira A e B do ensaio (b₁ = (v_t − b₀)/C_t; A = m_t·b₀·b₁/L_t; B =
m_t·b₁²/L_t) e segue como no perfil. **Rigidez A** e **Rigidez B** saem como
resultados intermediários, em kN/m e kN/m². Vem a ressalva **Rigidez de um
ensaio de barreira**: com o esmagamento do caso perto do do ensaio, b₀ pesa
pouco; muito diferente, o resultado pode depender muito dele. O ensaio vale
para a face ensaiada do mesmo modelo.

**O ângulo da força.** Com a força principal oblíqua à superfície danificada,
informe o ângulo entre ela e a normal (até ±45°). A energia é multiplicada por
1 + tan²α, que chega a 2 em 45°, e vem a ressalva **Energia corrigida pela
força oblíqua**. Ângulo mal estimado erra a energia no mesmo sentido do fator.

**Ler o resultado.**

- **Velocidade equivalente de barreira (EBS)**: com o intervalo de 95 % e a
  incerteza-padrão, lida como em 9.6. Não há **Limite** nestes cálculos.
- **Energia de deformação**, em kJ (e **Rigidez A** e **Rigidez B**, no
  ensaio): resultados intermediários.
- **O que mais pesa**: em geral, o esmagamento.

**O que é a EBS e o que não é.** A EBS é a velocidade com que o veículo,
contra uma barreira rígida e fixa, na face danificada, absorveria a mesma
energia de deformação. Não é a velocidade do veículo no tráfego nem a de
impacto, e não é a variação de velocidade na colisão (ressalva **EBS não é
velocidade de tráfego nem de impacto**).

**Avisos.**

- **Rigidez sem incerteza** (aviso pericial): A e B da biblioteca ou
  informados.
- **Perfil fora de 2, 4 ou 6 estações** (aviso).
- **Valor fora das faixas da biblioteca** (aviso).
- Ressalvas, sempre: **Premissas do método da energia de deformação**, **EBS
  não é velocidade de tráfego nem de impacto**, **Restituição não modelada** e
  **Exatidão do método em colisões encenadas**. Conforme a entrada:
  **Coeficientes de veículos americanos antigos**, **Rigidez de um ensaio de
  barreira** e **Energia corrigida pela força oblíqua**.

**A conclusão.** "Admitidos os valores do relatório de cálculo anexo, sem
incerteza informada, e admitida a força principal perpendicular à superfície
danificada, e admitidas a força de deformação linear no esmagamento e a rigidez
uniforme na largura do dano, calcula-se a velocidade equivalente de barreira do
veículo (a de um choque contra barreira rígida e fixa, na face danificada, com
a mesma energia de deformação, que não é a velocidade de tráfego nem a de
impacto) em 13,92 km/h. O resultado não inclui a incerteza dos coeficientes de
rigidez A e B, tomados como exatos, nem o erro do próprio método." Pelo ensaio,
a última oração fala dos dados do ensaio de barreira. No relatório, essa oração
vem de novo depois de cada intervalo da seção 5.

**O que a conta não afirma.** Não dá a velocidade de nenhum veículo antes nem
no impacto. Não diz quem causou nem quem tinha preferência.

**Premissas do método.** Força de deformação linear no esmagamento residual (F
= A + B·C) por unidade de largura; rigidez uniforme ao longo da largura do
dano e na altura; esmagamento medido na perpendicular, em estações igualmente
espaçadas unidas por retas. Estruturas reais não são lineares nem uniformes:
rodas, longarinas e colunas são mais rígidas que a lataria, e o dano por cima
ou por baixo da estrutura foge do modelo.

**Fonte do método.** CRASH3 Technical Manual (NHTSA, 1986), seção 2.2; Hicks
(1993), a biblioteca, o ensaio de barreira e b₀; Johnson (2011) e Scurlock
(2014), a energia por estações. O SICRO reproduz as duas energias da amostra 1
do manual do CRASH3 (perfil não uniforme, força oblíqua) e o exemplo de Hicks.
Isso reproduz a conta das fontes; não valida o método.

### 9.15 Variação de velocidade (ΔV)

Dá a variação de velocidade de cada veículo na colisão pela energia de
deformação dos dois.

**A conta.** Com E = E₁ + E₂:

- ΔV₁ = √(2·E·m₂/(m₁·(m₁ + m₂)));
- ΔV₂ = √(2·E·m₁/(m₂·(m₁ + m₂))).

Exemplo: energias de 52 000 J e 18,5 kJ, massas 950 e 15 000 kg → **ΔV
Veículo 1 42,53 km/h** e **Veículo 2 2,69 km/h**. Confira: m₁·ΔV₁ = m₂·ΔV₂.

**Criar.**

1. Faça antes o cálculo de energia de cada veículo (9.14), cada um com o nome
   do veículo.
2. **Novo cálculo** → **Variação de velocidade · energia de deformação**, sob
   **Qual foi a severidade do impacto?**.
3. Em **Veículo 1** e **Veículo 2**:
   - **Energia de deformação**: **Outro cálculo** (só aparece a energia de
     deformação dos cálculos de energia: **Energia do veículo 1 · Energia de
     deformação**) ou **Informar**, em kJ ou J;
   - **Massa**: **Informar**, de novo.

**A massa.** Se a massa de um veículo difere em mais de 0,1 % da do cálculo de
energia lido naquela linha, vem o aviso pericial **Massa diferente da do
cálculo de energia**, só nesse veículo, com **Ciente**. Com as energias
trocadas entre as linhas, os dois avisam. O ΔV de cada veículo depende da
massa atribuída a ele.

**Quando a energia muda.** Se o cálculo de energia muda depois, a linha
daquele veículo acusa **Origem alterada** e a do outro segue com **Origem
conferida**; **Ler de novo** traz a energia nova (9.9).

**Ler o resultado.** **Variação de velocidade (ΔV) · Veículo 1** e **·
Veículo 2**, cada uma com o intervalo de 95 % e a incerteza-padrão, lidas
como em 9.6, sem **Limite**. As duas saem da mesma energia total: não se
combinam como se fossem independentes.

**O que o ΔV é e o que não é.** É a mudança de velocidade de cada veículo
durante a colisão. Não é a velocidade do veículo no tráfego nem a de impacto:
chegar a elas exige outra informação, como a velocidade de um dos veículos
depois da colisão.

**Avisos.**

- **Massa diferente da do cálculo de energia** (aviso pericial).
- Ressalvas, sempre: **Restituição não modelada**, **Colisão central, sem
  massa efetiva**, **ΔV não é velocidade de tráfego nem de impacto** e
  **Exatidão do método em colisões encenadas**.

**A conclusão.** Dá as duas variações, cada uma com o intervalo, admitida a
colisão central, e termina com "Nenhuma das duas é a velocidade de um veículo
no tráfego ou no impacto." e o que os resultados não incluem, pela origem das
energias:

- de cálculos com A e B da biblioteca ou informados: a incerteza dos
  coeficientes de rigidez A e B, tomados como exatos, nem o erro do próprio
  método;
- com pelo menos um cálculo pelo ensaio: a incerteza do que os cálculos de
  energia tomaram como exato (os coeficientes de rigidez A e B ou os dados do
  ensaio de barreira), nem o erro do próprio método;
- com as duas energias informadas: o erro do próprio método.

**Premissas do método.** A força da colisão passa pelos centros de massa dos
dois veículos, e os dois chegam a uma velocidade comum no fim da aproximação
(colisão central). Numa colisão excêntrica, parte da energia vai para a
rotação e o ΔV do centro de massa é menor que o calculado. A restituição não
entra como grandeza própria; o manual do CRASH3 registra que o procedimento
tende a subestimar o ΔV nas colisões de baixa velocidade.

**Fonte do método.** CRASH3 Technical Manual (NHTSA, 1986), eqs. 2.18, 2.19 e
2.30; Hicks (1993).

### 9.16 Energia e ΔV no laudo

- **Exatidão do método.** Em 27 colisões encenadas, com 53 veículos, o ΔV
  estimado pelo dano diferiu do medido em cerca de 10 % na média e em até
  40 % a 45 % caso a caso (Smith e Noga, apud NHTSA, 1986). O intervalo do
  relatório não inclui esse erro. Cite a EBS e o ΔV no laudo em km/h inteiros
  (26 km/h, não 25,97 km/h), com essa ressalva.
- **Nomes.** Dê a cada cálculo de energia o nome do veículo antes de fazer o
  ΔV.
- **Unidades.** Confira a unidade de A e B contra a da fonte (9.14).
- **Dados do ensaio.** Velocidade, massa, esmagamento médio e largura do
  ensaio entram como valor exato; a incerteza vai em b₀.
- **Conferência.** **Refazer** responde **Igual** nos três cálculos; no ΔV,
  m₁·ΔV₁ = m₂·ΔV₂.
- **Tempo.** Num PC de 2 núcleos e 4 GB, a energia pelo ensaio com 6 estações
  e 200 000 iterações leva cerca de 2 s; o relatório, cerca de 2 s.

---

## 10. Configurações

**Para que serve:** preferências do app e do perito que valem em **todas** as
ocorrências. Em geral as mudanças acumulam e você clica **Salvar** (a Aparência
salva na hora).

Abas:

- **Perfil do perito:** nome, matrícula, cargo, formação, **Município de
  atuação** (pré-preenche novas ocorrências) e foto.
- **Aparência:** tema (escuro / claro / automático), cor de destaque e
  **tamanho da interface** (90% a 175%). Em qualquer tela, **Ctrl + Shift + =**
  aumenta, **Ctrl + Shift + −** diminui e **Ctrl + Shift + 0** volta a 100% —
  sem mexer no zoom do croqui ou da imagem (Ctrl + = / − / 0).
- **Backup geral:** copia **todos** os casos para um destino (HD externo,
  pendrive, rede), um `.sicrobackup` por caso, só recopiando o que mudou
  (*Escolher destino e fazer backup*, *Repetir neste destino*). **Restaurar
  backup…** recria os casos na pasta local padrão — sem sobrescrever os que já
  existem — e traz de volta o perfil.
- **IA (local):** baixa o motor de transcrição local (whisper.cpp) e os
  modelos, só quando você clica. Usado pelo Rascunho por IA da degravação. Ali
  também fica o **Separador de locutores** (sherpa-onnx, ≈ 58 MB, um clique):
  programa e modelos oficiais com hash conferido — se o arquivo não conferir,
  nada é instalado. Depois de baixado, roda offline.
- **Atalhos de teclado:** customizáveis por ação, organizados por módulo (os
  do grupo **Geral** valem em todas as telas).
- **Diagnóstico:** mostra onde o arquivo de configurações fica no disco.

> 💡 **Primeiro uso:** preencha o **Perfil** (o município já vem nas ocorrências
> novas).

---

## 11. Fluxo ponta a ponta

Um caso típico, do campo à figura no laudo:

1. **Campo (SICRO Operacional):** a coleta gera um `.sicroapp` (opcional).
2. **Início:** dê um nome ao caso e clique no módulo (ou *Importar
   .sicroapp…*).
3. **Vídeo e Áudio / Imagens:** trate, meça e analise as evidências (sempre de
   forma não-destrutiva); colete quadros, exporte trechos e monte na **Edição** o
   vídeo para o júri.
4. **Croquis:** desenhe a cena (viário/corporal/planta) e exporte o PNG.
5. **Reconstrução:** com as marcas do croqui e as medidas do vídeo, calcule a
   velocidade e gere o relatório de cálculo.
6. **Integridade:** confira as provas e gere o relatório.
7. **Laudo:** escrito no Word ou LibreOffice, com as figuras exportadas pelo
   SICRO (PNG do croqui, quadros coletados, imagens tratadas), os tempos
   copiados no formato de laudo e o relatório de cálculo anexo.
8. **Backup:** gere o `.sicrobackup` para guardar/transportar.

---

## 12. Limites honestos (§13)

O que o SICRO **faz** e o que **não faz** — para você confiar na ferramenta sem
ilusões:

- **Apoio, não substituição.** Mede, organiza, documenta. **Não conclui** e
  **não interpreta** no seu lugar.
- **Nunca inventa.** Se um arquivo sumiu, ele diz "ausente" — não simula.
- **Original intacto.** Toda edição é derivada/reversível; o original e seu hash
  permanecem.
- **Indícios são indícios.** ELA, ENF, mapas de realce **exigem exame humano**
  e podem dar falso-positivo.
- **Medições têm incerteza.** Velocidade/distância são medição com IC, não
  veredito.
- **Offline.** Sem nuvem nem servidor. A rede só é usada quando você pede: mapa
  e vias do OSM (Croqui) e o download da IA de degravação (Configurações).
- **Reprodutível e auditável.** Pilhas, históricos e hashes permitem refazer e
  verificar.
- **A palavra final é do perito.** Sempre.

---

## 13. Glossário e extensões de arquivo

| Termo / extensão | O que é |
|---|---|
| **Ocorrência / workspace** | O caso, guardado numa pasta `.sicro` autocontida. |
| **`.sicro`** | A pasta do caso (`Exportações`, `Mídias` e `Sistema`). |
| **`.sicroapp`** | Pacote do SICRO Operacional (campo) para importar no Desktop. |
| **`.sicrobackup`** | Backup compactado (ZIP) de um caso inteiro, com hash. |
| **`.sicrocroqui`** | Croqui viário. |
| **`.sicrocorpo`** | Croqui corporal. |
| **`.sicroplanta`** | Croqui de planta baixa. |
| **`.sicroimage`** | Análise de imagem (pilha não-destrutiva). |
| **`.tecnico.json`** | Relatório técnico de uma exportação da Edição (ao lado do vídeo). |
| **Pacote do júri** | Pasta da exportação com `Relatório.pdf`, `SHA256SUMS.txt` e os arquivos para conferir e refazer o vídeo. |
| **SHA-256** | Impressão digital do arquivo, usada para garantir integridade. |
| **Pilha de processamento** | Sequência de filtros aplicada por cima do original (reversível). |
| **Cadeia de custódia** | Registro de origem, hash e operações de cada evidência. |
| **§13** | O princípio que rege o SICRO: apoio, honestidade, original intacto, perito decide. |

---

*Manual do SICRO 5.0 (outubro de 2026), conferido com o código-fonte desta
versão. Algumas telas e rótulos evoluem entre versões; se algo divergir do que
você vê no app, vale o app — e avise (botão **Feedback**, no rodapé do índice
desta Ajuda) para atualizar este manual.*
