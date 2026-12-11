#!/usr/bin/env python3
"""Gera os mapas da Behringer BCD3000 para VirtualDJ, Serato DJ Pro e
rekordbox a partir de uma unica tabela (manual oficial, cap. 6).

Fontes verificadas:
- VirtualDJ: VDJPedia ControllerMappingFile v8 + ControllerDefinitionMIDI
  (dois arquivos: <device> com os controles e <mapper> com <map value
  action> em VDJScript) e virtualdj-api-reference/docs/Mapper XML.md.
- Serato: DJ TechTools "Hacking Serato DJ's MIDI Mapping" (tags <play>,
  <reverse>, <cue_point>, <cue_point_delete>, <cue_point_set>,
  <modifier_1/2/3>, <platter_move>, <platter_touch>, <touch_seek>,
  <effect_1_enable>, <djfx_enable>, <auto_loop_enable>,
  <auto_loop_specific_length>) e forum Serato. Tags marcadas com
  (a confirmar) sao palavras simples no mesmo padrao, mas nao foram
  vistas numa fonte: validar no Serato antes de usar em show.
- rekordbox: guillain/DJ-MIDI-Studio software/rekordbox/README.md
  (CSV de 15 campos, primeira linha @file,1,<nome>; coluna 1 = comando,
  coluna 2 = controle fisico; input em hex status+data1) e
  alexrster/rekordbox-dj (colunas, tipos, opcoes) e
  Moonwolf711/rekordbox-control-cpp docs/research/02-midi-control-bunker.md
  (tabela Bunker, validada no rekordbox 7.2.8). Comandos marcados com
  (a confirmar) sao os nomes mais provaveis, nao verificados em arquivo
  oficial: o rekordbox ignora comandos desconhecidos, entao o arquivo
  carrega sem erro e o que nao pegar aparece vazio na janela MIDI.

Uso: python3 bcd3000-generate-maps.py <dir-de-saida>
"""
import csv
import sys
import xml.etree.ElementTree as ET
from pathlib import Path
from xml.dom import minidom

# ---------------------------------------------------------------- tabela
# notas: (nota, deck 1|2|0, rotulo, acao VDJ, tag Serato, slot Serato,
#         comando rekordbox, tipo rekordbox, led CC ou None)
NOTES = [
    (0, 1, "SEARCH_BACK_A", "seek -4", None, None, None, None, None),
    (1, 1, "SEARCH_FWD_A", "seek +4", None, None, None, None, None),
    (2, 1, "BEND_MINUS_A", "pitch_bend -5%", "pitch_bend", 0, None, None, None),
    (3, 1, "BEND_PLUS_A", "pitch_bend +5%", "pitch_bend", 0, None, None, None),
    (4, 1, "SET_CUE_A", "set_cue", "cue_point", 0, "HotCue1", "Button", None),
    (5, 1, "RELOOP_A", "reloop", None, None, "LoopHalf", "Button", None),
    (12, 1, "LOW_KILL_A", "eq_low_kill", None, None, "EQLow", "Button", 24),
    (13, 1, "MID_KILL_A", "eq_mid_kill", None, None, "EQMid", "Button", 23),
    (14, 1, "HIGH_KILL_A", "eq_high_kill", None, None, "EQHigh", "Button", 22),
    (15, 1, "SET_LOOP_A", "loop", "auto_loop_enable", 0, "LoopDouble", "Button", 21),
    (16, 1, "SYNC_A", "sync", "sync", 0, "Sync", "Button", 20),
    (17, 1, "SCRATCH_A", "scratch", "platter_touch", 0, "JogTouch", "JogTouch", 19),
    (18, 1, "PLAY_A", "play_pause", "play", 0, "Play", "Button", 18),
    (19, 1, "CUE_A", "cue_stop", "cue", 0, "Cue", "Button", 17),
    (6, 2, "SEARCH_BACK_B", "seek -4", None, None, None, None, None),
    (7, 2, "SEARCH_FWD_B", "seek +4", None, None, None, None, None),
    (8, 2, "BEND_MINUS_B", "pitch_bend -5%", "pitch_bend", 1, None, None, None),
    (9, 2, "BEND_PLUS_B", "pitch_bend +5%", "pitch_bend", 1, None, None, None),
    (10, 2, "SET_CUE_B", "set_cue", "cue_point", 1, "HotCue1", "Button", None),
    (11, 2, "RELOOP_B", "reloop", None, None, "LoopHalf", "Button", None),
    (20, 2, "LOW_KILL_B", "eq_low_kill", None, None, "EQLow", "Button", 16),
    (21, 2, "MID_KILL_B", "eq_mid_kill", None, None, "EQMid", "Button", 15),
    (22, 2, "HIGH_KILL_B", "eq_high_kill", None, None, "EQHigh", "Button", 14),
    (23, 2, "SET_LOOP_B", "loop", "auto_loop_enable", 1, "LoopDouble", "Button", 13),
    (24, 2, "SYNC_B", "sync", "sync", 1, "Sync", "Button", 12),
    (25, 2, "SCRATCH_B", "scratch", "platter_touch", 1, "JogTouch", "JogTouch", 11),
    (26, 2, "PLAY_B", "play_pause", "play", 1, "Play", "Button", 10),
    (27, 2, "CUE_B", "cue_stop", "cue", 1, "Cue", "Button", 9),
    (28, 0, "KEY", "key_lock", "key_lock", 0, "MasterTempo", "Button", 25),
    (29, 0, "EXT_IN_A", None, None, None, None, None, 8),
    (30, 0, "EXT_IN_B", None, None, None, None, None, 7),
    (31, 0, "FX_ON", "effect_active", "djfx_enable", 0, "FX1-1On", "Button", 6),
    (32, 0, "FX_DOWN", "effect_select -1", None, None, "FX1-1Select.Down", "Button", 5),
    (33, 0, "FX_UP", "effect_select +1", None, None, "FX1-1Select", "Button", 4),
    (34, 0, "ACTION_TAP", "tap", "tap", 0, "Tap", "Button", 3),
    (35, 0, "CUE_SELECT_A", "cue", "cue", 0, "HeadphoneCue", "Button", 2),
    (36, 0, "CUE_SELECT_B", "cue", "cue", 1, "HeadphoneCue", "Button", 1),
]

# CCs: (cc, deck, rotulo, acao VDJ, tag Serato, slot Serato,
#       comando rekordbox, tipo rekordbox)
CCS = [
    (0, 1, "VOLUME_A", "volume", "volume", 0, "ChannelFader", "KnobSlider"),
    (1, 0, "CROSSFADER", "crossfader", "crossfader", 0, "Crossfader", "KnobSlider"),
    (2, 2, "VOLUME_B", "volume", "volume", 1, "ChannelFader", "KnobSlider"),
    (3, 1, "EQ_LOW_A", "eq_low", "eq_low", 0, "EQLow", "KnobSlider"),
    (4, 1, "EQ_MID_A", "eq_mid", "eq_mid", 0, "EQMid", "KnobSlider"),
    (5, 1, "EQ_HIGH_A", "eq_high", "eq_high", 0, "EQHigh", "KnobSlider"),
    (6, 1, "GAIN_A", "gain", "gain", 0, "Trim", "KnobSlider"),
    (7, 2, "EQ_LOW_B", "eq_low", "eq_low", 1, "EQLow", "KnobSlider"),
    (8, 2, "EQ_MID_B", "eq_mid", "eq_mid", 1, "EQMid", "KnobSlider"),
    (9, 2, "EQ_HIGH_B", "eq_high", "eq_high", 1, "EQHigh", "KnobSlider"),
    (10, 2, "GAIN_B", "gain", "gain", 1, "Trim", "KnobSlider"),
    (11, 1, "PITCH_A", "pitch_slider", "pitch", 0, "TempoSlider", "KnobSlider"),
    (12, 2, "PITCH_B", "pitch_slider", "pitch", 1, "TempoSlider", "KnobSlider"),
    (13, 0, "FX_DATA_1", "effect_slider 1", None, None, "FX1Param1", "KnobSlider"),
    (14, 0, "FX_DATA_2", "effect_slider 2", None, None, "FX1Param2", "KnobSlider"),
    (15, 0, "FX_DATA_3", "effect_slider 3", None, None, "FX1Param3", "KnobSlider"),
    (16, 0, "FX_DATA_4", "effect_slider 4", None, None, "FX1Param4", "KnobSlider"),
    (17, 0, "PHONES_MIX", "phones_mix", "headphone_mix", 0, "HeadphoneMix", "KnobSlider"),
    (18, 2, "JOG_B", "jogwheel", "platter_move", 1, "JogRotate", "JogRotate"),
    (19, 1, "JOG_A", "jogwheel", "platter_move", 0, "JogRotate", "JogRotate"),
]

LED_CC = {18: "PLAY_A", 10: "PLAY_B", 17: "CUE_A", 9: "CUE_B",
          20: "SYNC_A", 12: "SYNC_B", 19: "SCRATCH_A", 11: "SCRATCH_B",
          21: "RELOOP_A", 13: "RELOOP_B", 22: "HIGH_KILL_A", 14: "HIGH_KILL_B",
          23: "MID_KILL_A", 15: "MID_KILL_B", 24: "LOW_KILL_A", 16: "LOW_KILL_B",
          25: "KEY", 8: "EXT_IN_A", 7: "EXT_IN_B", 6: "FX_ON", 5: "FX_DOWN",
          4: "FX_UP", 3: "ACTION_TAP", 2: "CUE_SELECT_A", 1: "CUE_SELECT_B"}


def pretty(elem):
    return minidom.parseString(
        ET.tostring(elem, encoding="unicode")).toprettyxml(indent="  ")


# ---------------------------------------------------------------- VirtualDJ
def virtualdj(outdir):
    dev = ET.Element("device", {
        "name": "BCD3000", "author": "Elton (Reborn-338)",
        "type": "MIDI", "decks": "2"})
    for note, deck, name, _v, _s, _sl, _r, _rt, _led in NOTES:
        attrs = {"note": str(note), "name": name}
        if deck:
            attrs["deck"] = str(deck)
        ET.SubElement(dev, "button", attrs)
    for cc, deck, name, _v, _s, _sl, _r, _rt in CCS:
        attrs = {"cc": str(cc), "name": name}
        if deck:
            attrs["deck"] = str(deck)
        if name.startswith("JOG"):
            ET.SubElement(dev, "encoder", {**attrs, "zero": "0x40"})
        else:
            ET.SubElement(dev, "slider", attrs)
    for cc, name in sorted(LED_CC.items()):
        ET.SubElement(dev, "led", {
            "cc": f"0x{cc:02X}", "name": f"LED_{name}"})
    (outdir / "BCD3000-Device.xml").write_text(
        pretty(dev),
        encoding="utf-8")

    mp = ET.Element("mapper", {
        "device": "BCD3000", "author": "Elton (Reborn-338)",
        "version": "800", "date": "10/12/2026"})
    info = ET.SubElement(mp, "info")
    info.text = ("Behringer BCD3000 - https://github.com/esaaraujo-lab/Reborn-338 "
                 "- skills/behringer-bcd3000-live-pa")
    for note, deck, name, vdj, _s, _sl, _r, _rt, _led in NOTES:
        if vdj:
            ET.SubElement(mp, "map", {"value": name, "action": vdj})
    for cc, deck, name, vdj, _s, _sl, _r, _rt in CCS:
        if vdj:
            ET.SubElement(mp, "map", {"value": name, "action": vdj})
    # LEDs: o valor do LED segue o estado da funcao com o mesmo nome
    led_action = {"PLAY_A": "play_pause", "PLAY_B": "play_pause",
                  "CUE_A": "cue", "CUE_B": "cue",
                  "SYNC_A": "sync", "SYNC_B": "sync",
                  "SCRATCH_A": "scratch", "SCRATCH_B": "scratch",
                  "RELOOP_A": "loop", "RELOOP_B": "loop"}
    for cc, name in sorted(LED_CC.items()):
        if name in led_action:
            ET.SubElement(mp, "map", {"value": f"LED_{name}",
                                      "action": led_action[name]})
    (outdir / "BCD3000-Mapper.xml").write_text(
        pretty(mp),
        encoding="utf-8")


# ---------------------------------------------------------------- Serato
def serato_control(channel, event_type, control, fn, deck_id, behaviour,
                   action_on="press", output=True, data_type=None,
                   extra_click=None):
    attrs = {"channel": str(channel), "event_type": event_type,
             "control": str(control)}
    if data_type:
        attrs["data_type"] = data_type
    el = ET.Element("control", attrs)
    click = ET.SubElement(el, "userio", {"event": "click"})
    tag = ET.SubElement(click, fn, {"deck_set": "Default",
                                    "deck_id": str(deck_id), "slot_id": "0"})
    tr = ET.SubElement(tag, "translation",
                       {"action_on": action_on, "behaviour": behaviour})
    if extra_click is not None:
        tr.append(extra_click)
    if output:
        out = ET.SubElement(el, "userio", {"event": "output"})
        tag2 = ET.SubElement(out, fn, {"deck_set": "Default",
                                       "deck_id": str(deck_id),
                                       "slot_id": "0"})
        tr2 = ET.SubElement(tag2, "translation", {"action_on": "any"})
        ET.SubElement(tr2, "alias", {"name": "on", "value": "127"})
        ET.SubElement(tr2, "alias", {"name": "off", "value": "0"})
    return el


def serato(outdir):
    root = ET.Element("midi", {"app": "Serato DJ Pro"})
    # botoes: deck 0 = A, 1 = B. Nos botoes compartilhados (deck 0 na
    # tabela) o campo slot diz o deck: Cue Select B tem slot 1 (deck B).
    for note, deck, _name, _v, fn, _sl, _r, _rt, _led in NOTES:
        if not fn:
            continue
        did = (deck - 1) if deck else _sl
        if fn == "platter_touch":
            root.append(serato_control(1, "Note On", note, fn, did,
                                       "explicit", action_on="any",
                                       output=False))
        elif fn == "cue_point":
            root.append(serato_control(1, "Note On", note, fn, did,
                                       "explicit", action_on="any",
                                       output=False))
            # LED do hotcue: cue_point_set
            out_el = ET.Element("control", {"channel": "1",
                                            "event_type": "Note On",
                                            "control": str(note)})
            out = ET.SubElement(out_el, "userio", {"event": "output"})
            tag = ET.SubElement(out, "cue_point_set",
                                {"deck_set": "Default", "deck_id": str(did),
                                 "slot_id": "0"})
            tr = ET.SubElement(tag, "translation", {"action_on": "any"})
            ET.SubElement(tr, "alias", {"name": "on", "value": "127"})
            ET.SubElement(tr, "alias", {"name": "off", "value": "0"})
            root.append(out_el)
        elif fn == "auto_loop_enable":
            root.append(serato_control(1, "Note On", note, fn, did, "toggle"))
        elif fn == "djfx_enable":
            root.append(serato_control(1, "Note On", note, fn, did, "toggle"))
        elif fn == "pitch_bend":
            # Bend e momentaneo (enquanto segura), nao toggle; sem LED
            root.append(serato_control(1, "Note On", note, fn, did,
                                       "explicit", action_on="any",
                                       output=False))
        else:
            root.append(serato_control(1, "Note On", note, fn, did, "toggle"))
    # CCs continuos (a confirmar: nomes de mixer do Serato)
    for cc, deck, _name, _v, fn, _sl, _r, _rt in CCS:
        if not fn:
            continue
        did = (deck - 1) if deck else 0
        if fn == "platter_move":
            el = ET.Element("control", {
                "channel": "1", "control_type": "CC",
                "event_type": "Control Change", "control": str(cc),
                "data_type": "Relative Binary Offset"})
            click = ET.SubElement(el, "userio", {"event": "click"})
            tag = ET.SubElement(click, fn, {"deck_id": str(did)})
            tr = ET.SubElement(tag, "translation")
            # O jog da BCD3000 manda CC 18/19 relativo 59-69, ou seja
            # offset -5..+5 em torno de 64 (verificado no hardware em
            # 10 dez 2026); o range do DJ TechTools (1536/1546) e para
            # jog de 14 bits e deixava o jog da BCD quase sem resposta.
            ET.SubElement(tr, "range", {"in_min": "-5", "in_max": "5",
                                        "out_min": "-1", "out_max": "1"})
            root.append(el)
        else:
            el = ET.Element("control", {"channel": "1",
                                        "event_type": "Control Change",
                                        "control": str(cc)})
            click = ET.SubElement(el, "userio", {"event": "click"})
            tag = ET.SubElement(click, fn, {"deck_set": "Default",
                                            "deck_id": str(did),
                                            "slot_id": "0"})
            ET.SubElement(tag, "translation",
                          {"action_on": "any", "behaviour": "explicit"})
            root.append(el)
    # LEDs de saida (CCs 1-25): um <control> de Control Change por LED,
    # com o mesmo tag da funcao do botao correspondente
    led_fn = {}
    for note, deck, _n, _v, fn, _sl, _r, _rt, led in NOTES:
        if led and fn in ("play", "cue", "sync", "platter_touch",
                          "auto_loop_enable", "djfx_enable", "key_lock",
                          "tap"):
            led_fn[led] = (fn, (deck - 1) if deck else _sl)
    # LEDs do FX ▲/▼ (CC 4/5) nao tem comando proprio: seguem o FX On,
    # igual a v3 do Traktor (o trio acende com a unidade ligada)
    led_fn[4] = ("djfx_enable", 0)
    led_fn[5] = ("djfx_enable", 0)
    for cc, (fn, did) in sorted(led_fn.items()):
        el = ET.Element("control", {"channel": "1",
                                    "event_type": "Control Change",
                                    "control": str(cc)})
        out = ET.SubElement(el, "userio", {"event": "output"})
        tag = ET.SubElement(out, fn, {"deck_set": "Default",
                                      "deck_id": str(did), "slot_id": "0"})
        tr = ET.SubElement(tag, "translation", {"action_on": "any"})
        ET.SubElement(tr, "alias", {"name": "on", "value": "127"})
        ET.SubElement(tr, "alias", {"name": "off", "value": "0"})
        root.append(el)
    (outdir / "BCD3000.xml").write_text(
        pretty(root),
        encoding="utf-8")


# ---------------------------------------------------------------- rekordbox
def rb_hex(status, number):
    return f"{status:02X}{number:02X}"


def rekordbox(outdir):
    rows = []
    rows.append("@file,1,BCD3000")
    rows.append("#name,function,type,input,deck1,deck2,deck3,deck4,"
                "output,deck1,deck2,deck3,deck4,option,comment")
    rows.append("# Behringer BCD3000 - gerado de skills/behringer-bcd3000-"
                "live-pa - ver README.md: comandos com (a confirmar) sao "
                "os nomes mais provaveis, nao verificados em arquivo oficial")
    rows.append("# Deck")
    for note, deck, name, _v, _s, _sl, cmd, rtype, led in NOTES:
        if not cmd:
            continue
        inp = rb_hex(0x90, note)
        out = rb_hex(0xB0, led) if led else ""
        opt = "Fast" if cmd in ("Play", "Cue", "Sync") else ""
        if cmd == "Sync":
            opt = "Blink=600"
        rows.append(",".join([cmd, name, rtype, inp, "", "", "", "",
                              out, "", "", "", "", opt, ""]))
    rows.append("# Mixer")
    for cc, deck, name, _v, _s, _sl, cmd, rtype in CCS:
        if cmd == "JogRotate":
            inp = rb_hex(0xB0, cc)
            rows.append(",".join([cmd, name, rtype, inp, "", "", "", "",
                                  "", "", "", "", "", "", ""]))
            continue
        inp = rb_hex(0xB0, cc)
        rows.append(",".join([cmd, name, rtype, inp, "", "", "", "",
                              "", "", "", "", "", "", ""]))
    rows.append("# Search (notas 0/1/6/7) e Bend (notas 2/3/8/9) nao mapeados:")
    rows.append("# o rekordbox espera um rotary para Browse e nao ha rotary")
    rows.append("# livre no BCD3000; usar o mouse/teclado para navegar")
    (outdir / "BCD3000.midi.csv").write_text("\n".join(rows) + "\n",
                                             encoding="utf-8")


def main():
    out = Path(sys.argv[1])
    (out / "virtualdj").mkdir(parents=True, exist_ok=True)
    (out / "serato").mkdir(parents=True, exist_ok=True)
    (out / "rekordbox").mkdir(parents=True, exist_ok=True)
    virtualdj(out / "virtualdj")
    serato(out / "serato")
    rekordbox(out / "rekordbox")
    # validacao
    for p in [out / "virtualdj" / "BCD3000-Device.xml",
              out / "virtualdj" / "BCD3000-Mapper.xml",
              out / "serato" / "BCD3000.xml"]:
        ET.parse(p)
        print("XML ok:", p)
    for row in (out / "rekordbox" / "BCD3000.midi.csv").read_text().splitlines():
        if row.startswith("#") or row.startswith("@"):
            continue
        assert row.count(",") == 14, f"linha rekordbox com {row.count(',')} virgulas: {row}"
    print("CSV rekordbox ok: 15 campos por linha")


if __name__ == "__main__":
    main()
