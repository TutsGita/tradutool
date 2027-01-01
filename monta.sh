#!/bin/sh
# Compila e monta em montado/TraduTool a pasta que vai para quem usa.
# Precisa de: Rust, Node, Python e os modelos em recursos/modelos (veja o README).
set -e
RAIZ=$(cd "$(dirname "$0")" && pwd)
PATH="$HOME/.cargo/bin:$PATH"
SAIDA="$RAIZ/montado/TraduTool"
REGISTRO="$RAIZ/src-tauri/target/saida.txt"
export PATH
cd "$RAIZ"

for par in enpt esen jaen; do
  [ -n "$(ls "recursos/modelos/$par" 2>/dev/null)" ] || { echo "FALTA recursos/modelos/$par (veja o README)"; exit 1; }
done
for pacote in xunity bepinex-x64 bepinex-x86; do
  [ -f "recursos/$pacote.zip" ] || { echo "FALTA recursos/$pacote.zip (veja o README)"; exit 1; }
done

python -I gera-tela.py
npm test --silent > /dev/null || { echo "TESTES FALHARAM"; exit 1; }

# o caminho da pasta do usuario nao pode ir parar dentro do programa
CASA=$(cygpath -w "$HOME")
CARGO_ENCODED_RUSTFLAGS="--remap-path-prefix=$CASA=."
export CARGO_ENCODED_RUSTFLAGS
mkdir -p src-tauri/target
touch src-tauri/src/main.rs
cargo build --release --features custom-protocol --manifest-path src-tauri/Cargo.toml > "$REGISTRO" 2>&1 \
  || { cat "$REGISTRO"; echo "NAO COMPILOU"; exit 1; }

(cd recursos && sha256sum --quiet -c SOMAS.txt) || { echo "MODELO OU PACOTE DIFERENTE DO ESPERADO"; exit 1; }
# quem testou ali dentro deixou a lista de jogos dele: nao pode ir no pacote
[ ! -e "$SAIDA/dados" ] || { echo "TEM $SAIDA/dados: tire essa pasta dali antes de montar"; exit 1; }
mkdir -p "$SAIDA"
cp src-tauri/target/release/tradutool.exe "$SAIDA/TraduTool.exe"
cp -r recursos licencas LICENSE "$SAIDA/"
mv "$SAIDA/recursos/LEIA-ME.txt" "$SAIDA/LEIA-ME.txt"
python -I ferramentas/confere.py "$SAIDA"
VERSAO=$(sed -n 's/^version = "\(.*\)"/\1/p' src-tauri/Cargo.toml | head -1)
python -I ferramentas/fecha.py "$SAIDA" "$RAIZ/montado/TraduTool-$VERSAO.zip"
echo "MONTADO em $SAIDA"
