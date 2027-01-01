"""Fecha a pasta montada num .zip. Uso: python -I ferramentas/fecha.py <pasta> <saida.zip>"""
import hashlib
import pathlib
import sys
import zipfile


def main():
    pasta, saida = pathlib.Path(sys.argv[1]), pathlib.Path(sys.argv[2])
    with zipfile.ZipFile(saida, "w", zipfile.ZIP_DEFLATED, compresslevel=9) as z:
        for arquivo in sorted(p for p in pasta.rglob("*") if p.is_file()):
            z.write(arquivo, pathlib.Path(pasta.name) / arquivo.relative_to(pasta))
    with zipfile.ZipFile(saida) as z:
        assert z.testzip() is None, "zip com defeito"
        print(f"{saida.name}: {len(z.namelist())} arquivos, {saida.stat().st_size / 1e6:.0f} MB")
    print("sha256", hashlib.sha256(saida.read_bytes()).hexdigest())


main()
