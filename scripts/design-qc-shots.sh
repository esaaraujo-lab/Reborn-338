#!/usr/bin/env sh
# Captura os screenshots do gate de design QC (docs/design-qc.md) nos três
# tamanhos — menor (janela mínima), médio (nativo) e maior (2x) — com o
# binário já compilado, sob Xvfb quando não há display.
# Contrato de saída: 2 SÓ quando a captura é impossível por ambiente (sem
# binário ou sem DISPLAY/xvfb-run) — é o único caso em que o CI cai p/ o
# gate sem screenshots. Falha de captura de verdade (binário crashou, não
# escreveu o PNG) sai 1 e reprova, mesmo se o binário sair 2 por conta dele.
# Uso: scripts/design-qc-shots.sh [BINARIO] [DIR_SAIDA]
set -eu
cd "$(dirname "$0")/.."
BIN="${1:-target/debug/OpenRB-338}"
OUT="${2:-/tmp/design-qc-shots}"
if [ ! -x "$BIN" ]; then
    echo "design-qc-shots: binário não achado: $BIN (compile: cargo build -p orb-host)" >&2
    exit 2
fi
if [ -z "${DISPLAY:-}" ] && ! command -v xvfb-run >/dev/null 2>&1; then
    echo "design-qc-shots: sem DISPLAY e sem xvfb-run" >&2
    exit 2
fi
mkdir -p "$OUT"
run() {
    name=$1; size=$2
    if [ -n "${DISPLAY:-}" ]; then
        capture() { "$BIN" --demo --size "$size" --screenshot "$OUT/$name.png"; }
    else
        capture() {
            xvfb-run -a -s "-screen 0 1400x1700x24" \
                "$BIN" --demo --size "$size" --screenshot "$OUT/$name.png"
        }
    fi
    if ! capture; then
        echo "design-qc-shots: captura de $name ($size) falhou" >&2
        exit 1
    fi
    echo "design-qc-shots: $OUT/$name.png ($size)"
}
# --size é o tamanho do painel em pontos; a janela soma a barra de menu (22).
run menor 536x558
run medio 624x776
run maior 1248x1552
