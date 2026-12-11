#!/usr/bin/env python3
"""Sonda a Behringer BCD3000 ligada por USB MIDI e mostra o que ela manda.

Uso (no Mac, no Terminal):
    pip3 install mido python-rtmidi
    python3 bcd3000_probe.py            # escuta 30 s e mostra o estado
    python3 bcd3000_probe.py --led-test # acende os 25 LEDs um por um
    python3 bcd3000_probe.py --seconds 60 --log bcd3000.log

O que ele faz:
  - lista as portas MIDI e abre a da BCD3000;
  - envia CC 99 = 127 (aceleracao do jog ligada) e CC 100 = 127
    (Data Request: o aparelho responde com a posicao atual de todos
    os knobs e faders);
  - mostra cada mensagem que chega, com o tempo, e no fim imprime a
    tabela com o ultimo valor de cada CC (0-19) e cada nota (0-36);
  - com --led-test, acende cada LED (CC 1-25) por vez para conferir
    se o LED certo acende no aparelho.

O que ele NAO faz: backup de firmware. Nao existe firmware atualizavel
para a BCD3000, nem ferramenta de flash, nem versao documentada; o mapa
MIDI e fixo no hardware e o aparelho nao expoe nenhuma interface de
leitura de firmware por USB. O "backup" possivel e este: o estado ao vivo
(CC 100), o .tsi e o mapa documentado na skill. Rode com --log e guarde
a saida junto com o .tsi.
"""
import argparse
import sys
import time

CC_NAMES = {
    0: "Volume A", 1: "Crossfader", 2: "Volume B",
    3: "EQ Low A", 4: "EQ Mid A", 5: "EQ High A", 6: "Gain A",
    7: "EQ Low B", 8: "EQ Mid B", 9: "EQ High B", 10: "Gain B",
    11: "Pitch A", 12: "Pitch B",
    13: "FX Data 1", 14: "FX Data 2", 15: "FX Data 3", 16: "FX Data 4",
    17: "Phones Mix", 18: "Jog B", 19: "Jog A",
}
NOTE_NAMES = {
    0: "Search << A", 1: "Search >> A", 2: "Bend - A", 3: "Bend + A",
    4: "Set Cue A", 5: "Reloop A", 6: "Search << B", 7: "Search >> B",
    8: "Bend - B", 9: "Bend + B", 10: "Set Cue B", 11: "Reloop B",
    12: "Low Kill A", 13: "Mid Kill A", 14: "High Kill A",
    15: "Set Loop A", 16: "Sync A", 17: "Scratch A",
    18: "Play A", 19: "Cue A",
    20: "Low Kill B", 21: "Mid Kill B", 22: "High Kill B",
    23: "Set Loop B", 24: "Sync B", 25: "Scratch B",
    26: "Play B", 27: "Cue B",
    28: "Key", 29: "Ext In A", 30: "Ext In B", 31: "FX On",
    32: "FX down", 33: "FX up", 34: "Action/Tap",
    35: "Cue Select A", 36: "Cue Select B",
}


def find_port(mido, want):
    names = mido.get_input_names()
    print("Portas MIDI de entrada:")
    for n in names:
        print(f"  - {n}")
    if want:
        for n in names:
            if want.lower() in n.lower():
                return n
        print(f"Nenhuma porta com '{want}'.")
        return None
    for n in names:
        if "bcd3000" in n.lower().replace(" ", "") or "bcd 3000" in n.lower():
            return n
    print("BCD3000 nao encontrada nas portas. Ligue-a e rode de novo.")
    return None


def main():
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("--port", help="trecho do nome da porta MIDI")
    ap.add_argument("--seconds", type=int, default=30,
                    help="quanto tempo escutar (0 = ate Ctrl+C)")
    ap.add_argument("--log", help="arquivo para salvar a saida")
    ap.add_argument("--led-test", action="store_true",
                    help="acende os LEDs CC 1-25 um por um e sai")
    args = ap.parse_args()

    try:
        import mido
    except ImportError:
        print("Falta o mido: pip3 install mido python-rtmidi")
        return 1

    log = open(args.log, "w") if args.log else None

    def out(line):
        print(line)
        if log:
            log.write(line + "\n")

    name = find_port(mido, args.port)
    if not name:
        return 2
    out(f"Abrindo: {name}")
    try:
        inport = mido.open_input(name)
        outport = mido.open_output(name)
    except Exception as e:  # noqa: BLE001 - mostra o erro do CoreMIDI/ALSA
        print(f"Nao consegui abrir a porta: {e}")
        return 2

    if args.led_test:
        out("Teste de LEDs: CC 1 a 25, um por vez.")
        for cc in range(1, 26):
            outport.send(mido.Message("control_change", channel=0,
                                      control=cc, value=127))
            print(f"  LED CC {cc:2d} aceso (deveria ser o LED {cc})")
            time.sleep(0.25)
            outport.send(mido.Message("control_change", channel=0,
                                      control=cc, value=0))
        out("Fim do teste de LEDs.")
        return 0

    out("Enviando CC 99 = 127 (jog accel on) e CC 100 = 127 (data request)...")
    outport.send(mido.Message("control_change", channel=0,
                              control=99, value=127))
    outport.send(mido.Message("control_change", channel=0,
                              control=100, value=127))
    out("Mexa nos knobs, faders, jogs e botoes. Ctrl+C para parar.")
    state_cc = {}
    state_note = {}
    t0 = time.time()
    try:
        while True:
            if args.seconds and time.time() - t0 > args.seconds:
                break
            for msg in inport.iter_pending():
                t = time.time() - t0
                if msg.type == "control_change":
                    state_cc[msg.control] = msg.value
                    label = CC_NAMES.get(msg.control, f"CC {msg.control}")
                    out(f"[{t:6.2f}s] CC {msg.control:2d} = {msg.value:3d}  {label}")
                elif msg.type in ("note_on", "note_off"):
                    if msg.type == "note_on" and msg.velocity:
                        state_note[msg.note] = "pressionado"
                    elif msg.type == "note_off" or msg.velocity == 0:
                        state_note[msg.note] = "solto"
                    label = NOTE_NAMES.get(msg.note, f"nota {msg.note}")
                    out(f"[{t:6.2f}s] {msg.type} {msg.note:2d} "
                        f"vel {msg.velocity:3d}  {label}")
                elif msg.type == "program_change":
                    out(f"[{t:6.2f}s] Program Change {msg.program} "
                        "(selecao de entrada analogica)")
                else:
                    out(f"[{t:6.2f}s] {msg}")
            time.sleep(0.005)
    except KeyboardInterrupt:
        out("Interrompido.")

    out("\nUltimo estado conhecido:")
    for cc in sorted(state_cc):
        out(f"  CC {cc:2d} = {state_cc[cc]:3d}  {CC_NAMES.get(cc, '')}")
    for note in sorted(state_note):
        out(f"  nota {note:2d} {state_note[note]:11s} {NOTE_NAMES.get(note, '')}")
    if not state_cc and not state_note:
        out("  (nada recebido: confira se a BCD esta ligada e se nenhum "
            "outro app esta com a porta aberta)")
    if log:
        log.close()
    return 0


if __name__ == "__main__":
    sys.exit(main())
