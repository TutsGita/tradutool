"""Monta web/index.html. Os icones sao desenhados uma vez so e usados pelo nome."""
import pathlib
import re

ICONES = {
    "fila": "M4 6h16M4 12h10M4 18h7M17 13v7M13.500 16.500h7",
    "estrela": "m12 4 2.500 5.100 5.600.800-4 4 .900 5.600-5-2.700-5 2.700.900-5.600-4-4 5.600-.800z",
    "pasta": "M3 7a2 2 0 0 1 2-2h4l2 2h8a2 2 0 0 1 2 2v8a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2z",
    "play": "M8 5.500v13l10.500-6.500z",
    "volta": "M4 9h10a5 5 0 0 1 0 10H9M4 9l4-4M4 9l4 4",
    "lapis": "M4 20h4L19 9l-4-4L4 16zM13 7l4 4",
    "nome": "M5 19c1.200-3.500 3.800-5 7-5s5.800 1.500 7 5M12 11a3.500 3.500 0 1 0 0-7 3.500 3.500 0 0 0 0 7",
    "livro": "M5 4h11a3 3 0 0 1 3 3v13H8a3 3 0 0 1-3-3zM5 17a3 3 0 0 1 3-3h11",
    "letra": "M4 19 10 5l6 14M6.200 14h7.600M17 12h4M19 10v4",
    "mais": "M12 5v14M5 12h14",
    "peca": "M4 8h4a2 2 0 1 1 4 0h4v4a2 2 0 1 1 0 4v4H4z",
    "ajuste": (
        "M4 7h10M18 7h2M4 17h2M10 17h10M16 9.500a2.500 2.500 0 1 0 0-5 2.500 2.500 0 0 0 0 5M8 19.500a2.500 2"
        ".500 0 1 0 0-5 2.500 2.500 0 0 0 0 5"
    ),
    "min": "M6 12h12",
    "x": "m6 6 12 12M18 6 6 18",
    "lixo": "M5 7h14M10 7V4h4v3M7 7l1 13h8l1-13",
    "lupa": "M11 18a7 7 0 1 0 0-14 7 7 0 0 0 0 14M20 20l-4-4",
    "grade": "M4 4h7v7H4zM13 4h7v7h-7zM4 13h7v7H4zM13 13h7v7h-7z",
    "lista": "M4 6h.01M4 12h.01M4 18h.01M9 6h11M9 12h11M9 18h11",
    "max": "M6 6h12v12H6z",
    "pontos": "M6 12h.01M12 12h.01M18 12h.01",
    "fala": "M4 5h16v11H11l-4 4v-4H4z",
    "globo": "M12 21a9 9 0 1 0 0-18 9 9 0 0 0 0 18M3 12h18M12 3c5 5 5 13 0 18M12 3c-5 5-5 13 0 18",
    "esq": "m14.500 6-6 6 6 6",
    "foto": "M4 6h16v12H4zM4 16l5-5 4 4 2.500-2.500L20 17M15.500 10h.01",
}


def ic(nome):
    return f'<svg class="ic" aria-hidden="true"><use href="#i-{nome}"/></svg>'


def aba(ident, texto, icone, aberta=False):
    atual = " aria-current=page" if aberta else ""
    return (
        f'<button class="aba" type="button" data-aba="{ident}" aria-label="{texto}"{atual}>'
        f'{ic(icone)}<span aria-hidden="true">{texto}</span></button>'
    )


def liga(icone, texto, dica, chave):
    return (
        f'<button class="op" type="button" role="switch" aria-checked="false" data-chave="{chave}">'
        f'{ic(icone)}<span>{texto}<small>{dica}</small></span><i class="sw" aria-hidden="true"></i></button>'
    )


def faz(icone, texto, acao):
    return f'<button class="op" type="button" role="menuitem" data-acao="{acao}">{ic(icone)}<span>{texto}</span></button>'


SIMBOLOS = "".join(f'<symbol id="i-{n}" viewBox="0 0 24 24"><path d="{d}"/></symbol>' for n, d in ICONES.items())

TELA = f'''
<!DOCTYPE html>
<html lang="pt-BR">
  <head><meta charset="utf-8"><title>TraduTool</title><link rel="stylesheet" href="estilo.css"></head>
  <body data-v="jogos">
    <svg hidden>{SIMBOLOS}</svg>
    <h1 class="so-leitor">TraduTool</h1>
    <nav class="trilho" data-tauri-drag-region aria-label="Seções">
      {aba("jogos","Biblioteca","lista",True)}
      {aba("grade","Grade de capas","grade")}
      {aba("dic","Dicionário","livro")}
      {aba("opcoes","Opções","ajuste")}
    </nav>
    <aside id="lado" data-tauri-drag-region aria-label="Seus jogos">
      <label class="lupa">
        {ic("lupa")}
        <input class="filtro" type="search" autocomplete="off" placeholder="Procurar" aria-label="Procurar um jogo">
      </label>
      <div id="lista"></div>
      <div class="juntos">
        <button class="soma" type="button">{ic("mais")}Adicionar jogo</button>
        <button class="varios" type="button" aria-label="Adicionar a pasta com todos os jogos" title="Adicionar a pasta com todos os jogos">
          {ic("pasta")}
        </button>
      </div>
    </aside>
    <main>
      <div class="puxa" data-tauri-drag-region></div>
      <section id="p-jogos">
        <div id="arte" aria-hidden="true"><i></i><i></i></div>
        <div id="ficha" hidden>
          <div class="cab">
            <div class="capa"><img id="capa" alt=""><i id="sombra"></i></div>
            <div class="tit">
              <h2 id="nome"></h2>
              <p id="sobre"></p>
              <div id="anda" hidden>
                <div>
                  <b id="pct" class="n"></b>
                  <span><span id="fase"></span><span class="n" id="conta"></span></span>
                  <button class="q" id="para" type="button">Parar</button>
                </div>
                <progress id="barra" max="100" value="0" aria-label="Andamento"></progress>
              </div>
              <div class="acts" id="acts">
                <button class="p" id="vai" type="button" data-acao="vai">
                  {ic("play")}
                  <span>Traduzir e jogar</span>
                </button>
                <button class="q" type="button" data-acao="falas">{ic("fala")}Falas</button>
                <button class="q" type="button" data-acao="editar" hidden>{ic("lapis")}Editar jogo</button>
                <button class="q" id="mais" type="button" popovertarget="menu" aria-haspopup="menu" aria-label="Mais ações" title="Mais ações">
                  {ic("pontos")}
                </button>
              </div>
            </div>
          </div>
          <div class="quadros">
            <div class="quadro"><h3 id="vivo-t">Falas</h3><ul id="vivo" aria-live="off"></ul></div>
            <div class="quadro">
              <h3>Ajustes</h3>
              <label class="op" for="de">
                {ic("globo")}
                <span>Idioma do jogo</span>
                <select id="de">
                  <option value="auto">Detectar sozinho</option>
                  <option value="en">Inglês</option>
                  <option value="es">Espanhol</option>
                  <option value="ja">Japonês</option>
                </select>
              </label>
              {liga("livro","Mostrar o original junto","Para aprender enquanto joga","original")}
              {liga("letra","Corrigir acentos que faltam","Se a letra do jogo não tiver","fonte")}
              {liga("ajuste","Encolher texto","Se passar da caixa","encolher")}
              {liga("foto","Ler também a tela","Para texto que é desenho","tela")}
              {liga("peca","Mod do Ren'Py (URM)","Escolhas, variáveis e saves","urm")}
            </div>
          </div>
        </div>
        <div id="vazio" hidden>
          <img class="marca" src="marca.svg" alt="TraduTool">
          <button type="button" class="soma">
            {ic("mais")}
            <b>Solte aqui a pasta de um jogo</b>
            <span>ou clique para escolher</span>
          </button>
          <button class="q varios" type="button">{ic("pasta")}Adicionar a pasta com todos os jogos</button>
          <p>
            Ren'Py, RPG Maker, Unity e Godot por dentro; os outros, lendo a tela. Tudo acontece neste PC, sem internet.
          </p>
        </div>
      </section>
      <section id="p-grade" hidden>
        <header class="topo">
          <h2>Todos os jogos</h2>
          <label class="lupa">
            {ic("lupa")}
            <input class="filtro" type="search" autocomplete="off" placeholder="Procurar" aria-label="Procurar um jogo">
          </label>
        </header>
        <div id="grade"></div>
      </section>
      <section id="p-falas" hidden>
        <header class="topo">
          <button class="q so" id="sai" type="button" aria-label="Voltar para o jogo">{ic("esq")}</button>
          <h2 id="falas-de"></h2>
          <div class="seg" role="group" aria-label="O que mostrar">
            <button data-ver="falas" aria-pressed="true">Falas</button>
            <button data-ver="nomes" aria-pressed="false">Nomes que não mudam</button>
          </div>
        </header>
        <div class="busca">
          <label class="lupa">
            {ic("lupa")}
            <input id="busca" type="search" autocomplete="off" placeholder="Procurar no original ou na tradução"
            aria-label="Procurar fala">
          </label>
          <button class="q" id="novo" type="button" hidden>{ic("mais")}Novo nome</button>
        </div>
        <small id="dica"></small>
        <div id="achados"></div>
      </section>
      <section id="p-editor" hidden>
        <header class="topo">
          <button class="q so" id="ed-sai" type="button" aria-label="Voltar para o jogo">{ic("esq")}</button>
          <h2 id="ed-nome"></h2>
          <div class="seg" role="group" aria-label="O que editar">
            <button data-ed="grupo" aria-pressed="true">Grupo</button>
            <button data-ed="itens" aria-pressed="false">Itens</button>
            <button data-ed="valores" aria-pressed="false">Variáveis e chaves</button>
          </div>
        </header>
        <div class="estado">
          <i id="ed-ponto"></i>
          <span id="ed-estado" role="status"></span>
          <button class="p" id="ed-abre" type="button" hidden>{ic("play")}Abrir o jogo</button>
        </div>
        <div id="ed-cx" hidden>
          <label class="lupa" id="ed-procura">
            {ic("lupa")}
            <input id="ed-busca" type="search" autocomplete="off" placeholder="Procurar pelo nome"
            aria-label="Procurar pelo nome">
          </label>
          <small id="ed-dica" aria-live="polite"></small>
          <div id="ed-lista"></div>
        </div>
        <footer class="pe">
          <small id="ed-copia"></small>
          <button class="q" id="ed-volta" type="button" hidden>Voltar a esses saves</button>
        </footer>
      </section>
      <section id="p-busca" hidden>
        <header class="topo">
          <button class="q so" id="bu-sai" type="button" aria-label="Voltar para o jogo">{ic("esq")}</button>
          <h2 id="bu-nome"></h2>
        </header>
        <div class="estado">
          <i id="bu-ponto"></i>
          <span id="bu-estado" role="status"></span>
          <button class="p" id="bu-abre" type="button" hidden>{ic("play")}Abrir o jogo</button>
        </div>
        <div class="quadro" id="bu-cx" hidden>
          <p id="bu-recado" role="status"></p>
          <form id="bu-form">
            <label class="dado">
              <span>Valor que aparece no jogo</span>
              <input id="bu-valor" inputmode="decimal" autocomplete="off">
            </label>
            <button class="q" id="bu-vai">Procurar</button>
            <button class="q" id="bu-zera" type="button" hidden>Começar de novo</button>
          </form>
          <form id="bu-novo" hidden>
            <label class="dado">
              <span>Valor novo</span>
              <input id="bu-quero" inputmode="decimal" autocomplete="off">
            </label>
            <button class="p" id="bu-muda">Mudar no jogo</button>
          </form>
        </div>
      </section>
      <section id="p-dic" hidden>
        <h2>Dicionário</h2>
        <label for="frase">Escreva em inglês, espanhol ou japonês</label>
        <textarea id="frase" rows="3" spellcheck="false" placeholder="You hear footsteps coming closer."></textarea>
        <p id="trad" aria-live="polite"></p>
        <dl id="palavras"></dl>
      </section>
      <section id="p-opcoes" hidden>
        <h2>Opções</h2>
        <label for="proc"><b>Quanto do PC usar ao traduzir</b></label>
        <select id="proc"></select>
        <small id="proc-dica"></small>
        <h3>Privacidade</h3>
        <p>
          O TraduTool não usa internet e não envia nada. As traduções e as capas ficam na pasta "dados", ao lado do
          programa. Quando você tira um jogo da lista, tudo o que era dele é apagado.
        </p>
        <h3>Se algo der errado</h3>
        <p>O relatório leva a versão do programa, o motor do jogo e os últimos erros. Não leva seu nome, suas pastas nem o nome dos jogos.</p>
        <button class="q" id="relato" type="button">Copiar relatório de erro</button>
        <h3>Sobre</h3>
        <img class="marca" src="marca.svg" alt="">
        <p>
          TraduTool <span id="versao"></span>, programa livre (GPL 3.0) feito por TutsGita. Usa o tradutor Bergamot e os
          modelos da Mozilla (MPL 2.0), XUnity.AutoTranslator e BepInEx (MIT), UnityDoorstop (LGPL 2.1) e Tauri (MIT).
        </p>
        <button class="q" id="licencas" type="button">Ver as licenças</button>
      </section>
    </main>
    <div id="menu" popover role="menu" aria-label="Mais ações">
      {faz("estrela","Pôr nos favoritos","favorito")}
      {faz("nome","Nomes que não mudam","nomes")}
      {faz("foto","Trocar a capa","capa")}
      {faz("pasta","Abrir a pasta do jogo","pasta")}
      {faz("fila","Traduzir sem abrir","fila")}
      {faz("play","Abrir sem traduzir","jogar")}
      {faz("volta","Voltar ao original","restaurar")}
      {faz("lixo","Tirar da lista","tirar")}
    </div>
    <div class="jan">
      <button id="min" aria-label="Minimizar">{ic("min")}</button>
      <button id="max" aria-label="Maximizar">{ic("max")}</button>
      <button id="fecha" aria-label="Fechar o programa">{ic("x")}</button>
    </div>
    <div id="aviso" role="alert" hidden>
      <span></span>
      <button type="button" aria-label="Fechar aviso">{ic("x")}</button>
    </div>
    <div id="solta" aria-hidden="true"><b>Solte para adicionar</b></div>
    <script type="module" src="tela.js"></script>
  </body>
</html>
'''


def junta(tela):
    """Tira a quebra de linha e o recuo, que na tela virariam espaco entre os botoes."""
    return re.sub(r"\s*\n\s*", " ", re.sub(r"(?<=[>])\s*\n\s*|\s*\n\s*(?=<)", "", tela.strip()))


if __name__ == "__main__":
    pathlib.Path(__file__).with_name("web").joinpath("index.html").write_text(junta(TELA), "utf8", newline="\n")
