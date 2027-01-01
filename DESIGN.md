# Aparência do TraduTool: "Vitrine"

Escuro, sempre. Inspirada nos temas do Playnite (Harmony e Stardust): lista de jogos à esquerda, arte grande no topo, capa por cima dela.

## Estrutura
- Trilho de 60 px: Biblioteca, Grade de capas, Dicionário e, embaixo, Opções. O nome aparece ao passar o mouse ou com o teclado.
- Lista (252 px): busca, jogos com a capa pequena (30x40), estado só quando não está "Traduzido", estrela nos favoritos. Ordem: favoritos, depois os jogados por último. No fim, "Adicionar jogo" e o botão da pasta inteira.
- Página do jogo: a arte ocupa 56% da altura (330 a 640 px). Por cima, capa 3:4, nome, uma linha de resumo separada por "·", botão principal, Falas e os três pontinhos.
- Abaixo da arte, dois quadros: Falas (maior) e Ajustes, só com os que servem para o jogo.
- Ações raras ficam nos três pontinhos. "Tirar da lista" é sempre a última, em rosa.
- Com uma tradução em andamento, o botão principal dos outros jogos vira "Pôr na fila".
- Editar jogo (RPG Maker): página própria como a de Falas. "Abrir o jogo" é o único botão cheio. O valor mudado brilha na cor do jogo por 0,9 s.
- Editar jogo (Unity, Godot e RPG Maker antigo): um passo por vez. "Mudar no jogo" só aparece com 20 lugares ou menos.
- Jogo que só traduz pela tela: "Pela tela" na lista e "Jogar e traduzir" no botão, que vira "Parar de traduzir" enquanto lê.
- Janela 1200x720, mínima 960x600. Acima de 1500 px de largura, capa e nome crescem.

## Logo
- "Balão": o T é um balão de fala. Amarelo `#ffc83d`, símbolo `#14110a`. Símbolo em `web/logo.svg`, com o nome em `web/marca.svg`, ícone do Windows em `src-tauri/icons/icon.ico`.
- No ícone de 24 px ou menos o símbolo é maior dentro do quadrado, para não sumir.
- Aparece só na tela vazia e em "Sobre". O amarelo é da logo e do anúncio (`fotos/anuncio.jpg`), não dos botões.

## Arte do topo
- É a imagem de título do jogo, a foto da janela ou a imagem escolhida, se for larga (600 px ou mais). Ícone e capa em pé viram um fundo desfocado, já pronto na imagem.
- Arte clara é escurecida (`brilho` em `web/capa.js`). Com a arte toda branca, medido: nome 3,8, resumo 5,5, botões da janela 3,2.
- O escurecimento fica só onde há texto: embaixo, à esquerda e atrás dos botões da janela.

## Cor
- Base `#0e0f14`, lista `#12141b`, trilho `#0a0b0f`, quadros `#171a22`, texto `#f3f4f8`, apoio `#b6bac7`.
- Destaque = cor da capa do jogo escolhido (`destaque` em `web/capa.js`): botão principal, linha escolhida, chave ligada, foco, andamento. Texto do botão com contraste mínimo de 4,5, coberto por teste.
- Erro `#a5283a`. Fechar a janela fica vermelho ao passar o mouse.

## Letra, forma e movimento
- Segoe UI Variable, a do Windows. Nome do jogo 50 px (34 se for longo), títulos 26 e 16, corpo 14, apoio 12,5.
- Cantos: 9 px em botões, 12 px em capas e quadros. Sombra só no que flutua ou é capa.
- A arte troca em 0,55 s; o resto entre 0,15 e 0,3 s. Durante a tradução a capa ganha cor de baixo para cima. Tudo parado com "reduzir movimento".

## Português por cima do jogo (`camada.rs`)
- O português fica no lugar do texto original, numa caixa `#141216` com letra `#f4f1f3`, Segoe UI e canto redondo.
- Letra do tamanho da original. Não coube: primeiro usa o espaço livre ao lado, depois quebra a linha, só então diminui. Nunca tapa a linha de baixo.
- Não pisca: a caixa fica enquanto o texto original estiver na imagem. F8 esconde e mostra.

## Não fazer
Fundo claro, cor fixa de marca no botão, texto direto sobre a arte sem a camada escura, ajuste que não serve para o jogo, mais de um botão cheio por tela.

## Ver sem compilar
`node testes/demo.mjs` e abrir http://127.0.0.1:9555: jogos e artes inventados. `python -I testes/demo.py` confere a tela sozinho.
