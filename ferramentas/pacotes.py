"""Refaz os pacotes da Unity sem o que o programa nunca usa.

Uso: python -I ferramentas/pacotes.py <pasta com os tres zips baixados das paginas oficiais>
O que sai em recursos/ traz so os arquivos que entram no jogo, byte a byte iguais aos originais.
"""
import hashlib
import pathlib
import sys
import zipfile

DATA = (2026, 1, 1, 0, 0, 0)
RECURSOS = pathlib.Path(__file__).resolve().parent.parent / "recursos"


def bepinex(nome):
    return not nome.endswith(".xml") and nome != "changelog.txt"


def xunity(nome):
    return nome.endswith(".dll") and ("/Translators/" not in nome or nome.endswith("/CustomTranslate.dll"))


PACOTES = {
    "BepInEx_win_x64_5.4.23.6.zip": ("bepinex-x64.zip", bepinex),
    "BepInEx_win_x86_5.4.23.6.zip": ("bepinex-x86.zip", bepinex),
    "XUnity.AutoTranslator-BepInEx-5.6.4.zip": ("xunity.zip", xunity),
}


def le(caminho, serve):
    with zipfile.ZipFile(caminho) as z:
        return {i.filename: z.read(i) for i in z.infolist() if not i.is_dir() and serve(i.filename)}


def main():
    origem = pathlib.Path(sys.argv[1])
    for baixado, (saida, serve) in PACOTES.items():
        arquivos = le(origem / baixado, serve)
        with zipfile.ZipFile(RECURSOS / saida, "w", zipfile.ZIP_DEFLATED, compresslevel=9) as z:
            for nome, dados in sorted(arquivos.items()):
                item = zipfile.ZipInfo(nome, DATA)
                item.compress_type = zipfile.ZIP_DEFLATED
                z.writestr(item, dados)
        assert le(RECURSOS / saida, lambda _: True) == arquivos, saida
        soma = hashlib.sha256((RECURSOS / saida).read_bytes()).hexdigest()
        print(f"{saida}: {len(arquivos)} arquivos, sha256 {soma}")


main()
