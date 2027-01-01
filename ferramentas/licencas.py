"""Junta em licencas/rust.txt o texto de licenca de cada biblioteca do Rust que entra no programa.

Uso: python -I ferramentas/licencas.py
"""
import json
import pathlib
import re
import shutil
import subprocess

RAIZ = pathlib.Path(__file__).resolve().parent.parent
PASTA = RAIZ / "licencas"
TEXTO = re.compile(r"(?i)^(licen[sc]e|copying|copyright|notice|unlicense)")
# estas vem sem o texto na pasta; ele foi tirado da pagina oficial
AVULSAS = {"alloc-stdlib": "rust-alloc-stdlib.txt", "selectors": "MPL-2.0.txt"}
ALVO = "x86_64-pc-windows-msvc"


def avulsa(nome):
    return "rust-webview2-com.txt" if nome.startswith("webview2-com") else AVULSAS.get(nome)


def entram(dados):
    """Pacotes de que o programa depende de verdade, sem os de teste e de compilacao."""
    nos = {n["id"]: n for n in dados["resolve"]["nodes"]}
    raiz = dados["resolve"]["root"]
    vistos, fila = set(), [raiz]
    while fila:
        atual = fila.pop()
        if atual in vistos:
            continue
        vistos.add(atual)
        fila += [d["pkg"] for d in nos[atual]["deps"] if any(k["kind"] is None for k in d["dep_kinds"])]
    return vistos - {raiz}


def main():
    cargo = shutil.which("cargo") or str(pathlib.Path.home() / ".cargo/bin/cargo")
    comando = [cargo, "metadata", "--offline", "--format-version", "1", "--filter-platform", ALVO]
    saida = subprocess.run(comando, cwd=RAIZ / "src-tauri", capture_output=True, check=True).stdout
    dados = json.loads(saida)
    usados = entram(dados)
    lista, textos, falta = [], {}, []
    for p in sorted((p for p in dados["packages"] if p["id"] in usados), key=lambda p: p["name"]):
        nome = f"{p['name']} {p['version']}"
        lista.append(f"{nome}: {p['license']}  {p['repository'] or ''}".rstrip())
        pasta = pathlib.Path(p["manifest_path"]).parent
        achados = [x for x in sorted(pasta.iterdir()) if x.is_file() and TEXTO.match(x.name)]
        reserva = avulsa(p["name"])
        if not achados and reserva:
            achados = [PASTA / reserva]
        if not achados:
            falta.append(nome)
        for x in achados:
            texto = x.read_text(encoding="utf8", errors="replace").replace("\r\n", "\n").strip()
            textos.setdefault(texto, []).append(nome)
    assert not falta, f"sem texto de licenca: {falta}"
    risco = "\n\n" + "=" * 78 + "\n"
    corpo = "".join(f"{risco}{', '.join(nomes)}\n\n{texto}" for texto, nomes in textos.items())
    inicio = f"Bibliotecas do Rust dentro do programa ({len(lista)}), com o texto da licenca de cada uma.\n\n"
    (PASTA / "rust.txt").write_text(inicio + "\n".join(lista) + corpo + "\n", encoding="utf8", newline="\n")
    print(len(lista), "bibliotecas,", len(textos), "textos diferentes")


main()
