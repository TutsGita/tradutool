"""Falha se alguma coisa do PC de quem montou foi parar na pasta.

Uso: python -I ferramentas/confere.py <pasta> [palavra proibida ...]
Procura o nome do usuario do Windows, o nome do computador e "C:\\Users", em texto comum e no do Windows (UTF-16).
"""
import os
import pathlib
import re
import sys

# os modelos sao arquivos da Mozilla, conferidos por recursos/SOMAS.txt, e tem nomes proprios no vocabulario
IGNORA = {"target", "gen", "montado", "node_modules", "dados", "modelos", ".git"}


def conta(dados, palavra):
    """Conta a palavra inteira: "ana" nao aparece em "banana"."""
    palavra = palavra.lower()
    comum = rb"(?<![a-z])" + re.escape(palavra.encode("utf8")) + (rb"(?![a-z])" if palavra[-1].isalpha() else b"")
    larga = re.escape(palavra.encode("utf-16-le")) + (rb"(?![a-z]\0)" if palavra[-1].isalpha() else b"")
    return len(re.findall(comum, dados)) + len(re.findall(larga, dados))


def main():
    pasta = pathlib.Path(sys.argv[1])
    palavras = [os.environ.get("USERNAME", ""), os.environ.get("COMPUTERNAME", ""), "C:\\Users\\", "C:/Users/", *sys.argv[2:]]
    palavras = [p for p in palavras if len(p) > 2]
    achados, lidos = [], 0
    for arquivo in pasta.rglob("*"):
        partes = arquivo.relative_to(pasta).parts
        if not arquivo.is_file() or IGNORA & set(partes[:-1]):
            continue
        lidos += 1
        dados = arquivo.read_bytes().lower()
        for p in palavras:
            vezes = conta(dados, p)
            if vezes:
                achados.append(f"{arquivo.relative_to(pasta)}: {p!r} {vezes} vez(es)")
    print("\n".join(achados) or f"LIMPO: {lidos} arquivos, nada do PC de quem montou")
    sys.exit(bool(achados))


main()
