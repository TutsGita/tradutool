"""Confere a tela na demonstracao, com jogos inventados e sem compilar. Precisa do Playwright.

Uso: node testes/demo.mjs (deixe aberto) e, em outra janela: python -I testes/demo.py [pasta das fotos]
"""
import pathlib
import sys

from playwright.sync_api import sync_playwright

FOTOS = pathlib.Path(sys.argv[1]) if len(sys.argv) > 1 else None
falhas = []


def ok(nome, certo, veio: object = ""):
    print("PASS" if certo else "FAIL", nome, "" if certo else repr(veio))
    if not certo:
        falhas.append(nome)


def main():
    with sync_playwright() as p:
        navegador = p.chromium.launch()
        g = navegador.new_page(viewport={"width": 1280, "height": 760}, bypass_csp=True)
        # a copia fica na pagina: nao mexe na area de transferencia de quem roda o teste
        g.add_init_script("navigator.clipboard.writeText = async t => { window.copiado = t }")
        erros = []
        g.on("pageerror", lambda e: erros.append(str(e)))
        g.on("console", lambda m: erros.append(m.text) if m.type == "error" else None)
        g.goto("http://127.0.0.1:9555/")
        g.wait_for_function("document.querySelectorAll('.mini[style]').length === 8", timeout=40000)

        def jogo(nome):
            g.click(f'.j:has-text("{nome}")')

        def botao():
            return g.inner_text("#vai span")

        def aviso():
            g.wait_for_selector("#aviso:not([hidden])", timeout=90000)
            return g.inner_text("#aviso span")

        def foto(nome):
            if FOTOS:
                g.wait_for_timeout(600)
                g.screenshot(path=str(FOTOS / f"{nome}.png"))

        def ordem():
            return g.eval_on_selector_all(".j span", "l => l.map(x => x.firstChild.textContent)")

        foto("biblioteca")
        ok("favoritos e recentes primeiro", ordem()[:3] == ["The Last Harbor", "Neon Tram", "Glass Woods"], ordem())
        sobre = g.inner_text("#sobre")
        ok("linha do jogo", sobre == "Ren'Py · 2.114 falas em português · jogado ontem", sobre)

        jogo("Orbit Nine")
        g.click("#mais")
        ok("jogo lido pela tela não entra na fila", not g.is_visible("[data-acao=fila]"))
        g.click("[data-acao=favorito]")
        g.wait_for_timeout(200)
        ok("favorito sobe na lista", ordem().index("Orbit Nine") < 3, ordem())

        jogo("Silent North")
        g.click("#mais")
        g.click("[data-acao=fila]")
        jogo("Salt & Sand")
        ok("outro jogo pode ir para a fila", botao() == "Pôr na fila", botao())
        g.click("#vai")
        ok("e sair dela", botao() == "Tirar da fila", botao())
        ok("a lista diz Na fila", "Na fila" in g.inner_text('.j:has-text("Salt & Sand")'))
        foto("fila")
        fim = aviso()
        ok("avisa quando a fila termina", fim == "Fila terminada: 2 jogos traduzidos.", fim)
        ok("não abriu os jogos", "jogado hoje" not in g.inner_text("#sobre") and botao() == "Jogar traduzido", botao())
        g.keyboard.press("Escape")

        jogo("Glass Woods")
        g.click("#mais")
        g.click("[data-acao=restaurar]")
        g.wait_for_timeout(200)
        g.click("#mais")
        g.click("[data-acao=fila]")
        ok("pulado pela fila diz o motivo", aviso() == "Glass Woods não foi traduzido: já traz português.", aviso())
        g.click("#aviso button.p")
        g.wait_for_function("document.querySelector('#aviso').innerText.includes('Fila terminada')", timeout=40000)
        ok("e traduz mesmo assim se a pessoa quiser", "1 jogo traduzido." in aviso() and botao() == "Jogar traduzido", aviso())
        g.keyboard.press("Escape")

        # um jogo que ja tem portugues, aberto pelo botao, nao pode travar quem esta na fila atras dele
        g.click("#mais")
        g.click("[data-acao=restaurar]")
        jogo("Silent North")
        g.click("#mais")
        g.click("[data-acao=restaurar]")
        g.wait_for_timeout(200)
        g.keyboard.press("Escape")
        g.evaluate("""() => {
          const abre = n => [...document.querySelectorAll('.j')].find(b => b.innerText.includes(n)).click();
          const vai = document.querySelector('#vai');
          abre('Glass Woods'); vai.click(); abre('Silent North'); window.dizia = vai.innerText.trim(); vai.click();
        }""")
        g.wait_for_function("document.querySelector('#aviso').innerText.includes('Fila terminada')", timeout=40000)
        fim = aviso()
        ok("a fila anda quando o primeiro é pulado", "1 jogo traduzido" in fim and "Glass Woods (já traz português)" in fim, fim)
        ok("e o segundo estava mesmo na fila", g.evaluate("window.dizia") == "Pôr na fila", g.evaluate("window.dizia"))
        g.keyboard.press("Escape")
        jogo("Glass Woods")
        g.click("[data-chave=urm]")
        ok("sem o arquivo do URM, explica", "URM" in aviso() and g.is_visible("#aviso button.p"))
        ok("e o ajuste continua desligado", g.get_attribute("[data-chave=urm]", "aria-checked") == "false")
        g.keyboard.press("Escape")
        g.click(".juntos .varios")
        ok("pasta com vários jogos", "2 pastas ficaram de fora" in aviso(), aviso())
        g.keyboard.press("Escape")

        g.set_viewport_size({"width": 1200, "height": 720})
        g.evaluate("document.querySelectorAll('#vivo span, #vivo small').forEach(x => x.textContent = 'Uma fala bem comprida, '.repeat(9))")
        altura = g.evaluate("[document.querySelector('#p-jogos').scrollHeight, document.querySelector('#p-jogos').clientHeight]")
        ok("com falas longas, cabe em 1200x720 sem rolar", altura[0] <= altura[1], altura)

        for largura, altura in [(960, 600), (1280, 760), (1920, 1080)]:
            g.set_viewport_size({"width": largura, "height": altura})
            for aba in ["grade", "dic", "opcoes", "jogos"]:
                g.click(f".aba[data-aba={aba}]")
                sobra = g.evaluate("document.querySelector('main').scrollWidth - document.querySelector('main').clientWidth")
                ok(f"{aba} cabe em {largura}", sobra <= 0 and g.evaluate("document.querySelector('main').clientWidth") > 500, sobra)
                if largura == 1280:
                    foto(aba)
        g.set_viewport_size({"width": 960, "height": 600})
        g.click(".aba[data-aba=opcoes]")
        baixos = g.evaluate("""() => [...document.querySelectorAll('#p-opcoes .q, #p-opcoes select')]
          .filter(x => x.offsetHeight < 34).map(x => x.id)""")
        ok("botões de Opções inteiros na janela mínima", not baixos, baixos)
        marca = "document.querySelector('#p-opcoes .marca')"
        ok("a logo carrega", g.evaluate(f"{marca}.naturalWidth > 0 && {marca}.offsetHeight === 30"))
        ok("mostra a versão", g.inner_text("#versao") == "0.9.0", g.inner_text("#versao"))
        g.click("#licencas")
        ok("botão das licenças responde", "demonstração" in aviso(), aviso())
        g.click("#relato")
        ok("avisa que copiou o relatório", "Relatório copiado" in aviso(), aviso())
        copia = g.evaluate("window.copiado")
        ok("o relatório tem versão, motor e erro", all(x in copia for x in ["TraduTool 0.9.0", "renpy 8", "Últimos erros"]), copia)
        ok("e não tem nome de jogo", "Glass" not in copia and "Silent" not in copia, copia)
        ok("nenhum erro na página", not erros, erros)
        navegador.close()
    print("TUDO CERTO" if not falhas else f"{len(falhas)} FALHA(S)")
    sys.exit(bool(falhas))


main()
