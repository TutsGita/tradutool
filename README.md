![TraduTool: seus jogos em português do Brasil](fotos/anuncio.jpg)

# TraduTool

Traduz jogos de PC para o **português do Brasil**, sem internet e sem mandar nada para fora do computador.
Você solta a pasta do jogo na janela, clica em "Traduzir e jogar" e pronto.

> **Versão 0.9.0, em teste aberto.** Funciona, mas ainda passou por poucos computadores. Achou um erro? [Conte aqui](../../issues/new/choose).

**[Baixar para Windows](../../releases)** · [Novidades](NOVIDADES.md) · [Como usar](#como-usar)

![Página de um jogo no TraduTool](fotos/jogo.jpg)

*As fotos mostram jogos e artes inventados, feitos só para a demonstração.*

## O que ele traduz

Textos em **inglês, espanhol e japonês**.

| Motor do jogo | Como traduz |
| --- | --- |
| Ren'Py | Tudo antes de abrir |
| RPG Maker XP, VX, VX Ace, MV e MZ | Tudo antes de abrir |
| Unity | Parte antes, o resto enquanto você joga |
| Godot 3 e 4 | Enquanto você joga |
| Unity compilada (IL2CPP), Unreal, GameMaker e outros | Lê a janela do jogo e põe o português por cima do texto |

## O que mais ele faz

- **Voltar ao original** devolve os arquivos do jogo como estavam.
- **Falas**: veja e corrija qualquer tradução. Nomes de personagens ficam como você escolher.
- **Editar jogo**: muda dinheiro, vida, itens e outros valores com o jogo aberto.
- **Fila**: deixe vários jogos traduzindo, um depois do outro.
- **F8** esconde e mostra o português nos jogos traduzidos pela tela.

![Falas de um jogo, com a tradução ao lado](fotos/falas.jpg)

## Como usar

1. Baixe o arquivo `.zip` na página de versões e extraia em qualquer pasta. Não precisa instalar.
2. Abra `TraduTool.exe`.
3. Solte a pasta do jogo na janela.

Precisa de Windows 10 ou 11 de 64 bits e de uns 2 GB de memória livre enquanto traduz (japonês usa mais).
O Windows pode avisar que o programa é desconhecido, porque ele não tem assinatura paga.
O resto está no `LEIA-ME.txt` que vem junto.

Para ler as falas de um jogo em Ren'Py, o TraduTool abre o próprio jogo por alguns segundos, sem mostrar a janela.
Por isso, só adicione jogos de onde você confia.

## Limites

- A tradução é automática: erra gírias, piadas e frases cortadas ao meio. Use "Falas" para corrigir.
- Pela tela, letra muito enfeitada ou muito fina sai com erro, e tela cheia exclusiva não funciona.
- Ainda não foi testado em Godot 4 nem em Ren'Py 6 e 7 com jogos de verdade.
- Use com jogos seus e sem anti-trapaça. Em jogo online, programas que leem ou mudam o jogo podem dar banimento.

## Privacidade

O programa não usa internet. Traduções e capas ficam na pasta `dados`, ao lado dele.
Em Opções, "Copiar relatório de erro" gera um texto sem o seu nome, as suas pastas e o nome dos jogos.

## Achou um erro?

[Preencha este formulário](../../issues/new/choose) com o motor do jogo, o que aconteceu e o relatório de erro.

---

## Para quem programa

Rust com Tauri 2 em `src-tauri/`, JavaScript puro em `web/`. A aparência está descrita em `DESIGN.md`.

```sh
node testes/demo.mjs          # a tela com jogos inventados, sem compilar: http://127.0.0.1:9555
npm test                      # testes de JavaScript
cd src-tauri && cargo test --features custom-protocol
sh monta.sh                   # compila e monta montado/TraduTool (no Git Bash)
```

Precisa de Rust, Node 22 ou mais novo e Python 3.12. `testes/demo.py` usa também o Playwright para Python.
`web/index.html` é gerado: mude `gera-tela.py`.

### Arquivos grandes, que não estão aqui

O mais simples é copiar a pasta `recursos` do pacote da página de versões. Para pegar na origem:

- **Modelos** (cerca de 145 MB), de [mozilla/firefox-translations-models](https://github.com/mozilla/firefox-translations-models):
  `models/base-memory/enpt`, `models/base-memory/esen` e `models/base/jaen`.
  Descompacte os três `.gz` de cada um em `recursos/modelos/enpt`, `esen` e `jaen`.
- **Pacotes da Unity**: baixe
  [BepInEx 5.4.23.6](https://github.com/BepInEx/BepInEx/releases/tag/v5.4.23.6) (win x64 e win x86) e
  [XUnity.AutoTranslator 5.6.4](https://github.com/bbepis/XUnity.AutoTranslator/releases/tag/v5.6.4) (BepInEx)
  numa pasta e rode `python -I ferramentas/pacotes.py <pasta>`.

`monta.sh` confere todos eles com `recursos/SOMAS.txt`.

## Licença

[GPL-3.0](LICENSE), por TutsGita. As peças de outras pessoas e as licenças delas estão em [licencas](licencas/LEIA-ME.md).
O mod URM, de 0x52, não faz parte do programa nem vem com ele.
