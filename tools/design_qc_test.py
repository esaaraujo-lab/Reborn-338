"""Testes de tools/design_qc.py: /usr/bin/python3 -m unittest tools/design_qc_test.py

O gate tem que ficar verde no repo real e VERMELHO em fixture ruim: contraste
de texto baixo, alvo encolhido abaixo do piso, alvo fora do painel e
screenshot em branco ou de tamanho errado.
"""
import json
import os
import re
import shutil
import struct
import subprocess
import sys
import tempfile
import unittest
import zlib

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import design_qc  # noqa: E402

FILES = ["crates/orb-ui/src/palette.rs", "crates/orb-ui/src/layout.rs",
         "crates/orb-ui/src/menu.rs", "crates/orb-ui/src/app.rs",
         "crates/orb-ui/src/skin/table.rs", "assets/ui/layout.tsv"]


def write_png(path, w, h, rgb):
    def chunk(kind, data):
        c = kind + data
        return struct.pack(">I", len(data)) + c + struct.pack(">I", zlib.crc32(c))
    raw = b"".join(b"\x00" + bytes(rgb) * w for _ in range(h))
    with open(path, "wb") as f:
        f.write(b"\x89PNG\r\n\x1a\n")
        f.write(chunk(b"IHDR", struct.pack(">IIBBBBB", w, h, 8, 2, 0, 0, 0)))
        f.write(chunk(b"IDAT", zlib.compress(raw)))
        f.write(chunk(b"IEND", b""))


class DesignQc(unittest.TestCase):
    def fixture(self):
        root = tempfile.mkdtemp(prefix="design-qc-fixture-")
        self.addCleanup(shutil.rmtree, root, True)
        for rel in FILES:
            dst = os.path.join(root, rel)
            os.makedirs(os.path.dirname(dst), exist_ok=True)
            shutil.copy(os.path.join(design_qc.ROOT, rel), dst)
        return root

    def edit(self, root, rel, old, new):
        path = os.path.join(root, rel)
        with open(path, encoding="utf-8") as f:
            src = f.read()
        self.assertIn(old, src)
        with open(path, "w", encoding="utf-8") as f:
            f.write(src.replace(old, new, 1))

    def test_repo_real_verde(self):
        _, failures = design_qc.check(design_qc.ROOT)
        self.assertEqual(failures, [])

    def test_contraste_baixo_reprova(self):
        root = self.fixture()
        # INK_DIM quase igual ao BG: razão perto de 1:1
        self.edit(root, "crates/orb-ui/src/palette.rs",
                  "INK_DIM: Color32 = Color32::from_rgb(0x9a, 0xa7, 0xb8)",
                  "INK_DIM: Color32 = Color32::from_rgb(0x22, 0x26, 0x2e)")
        _, failures = design_qc.check(root)
        self.assertTrue(any("INK_DIM" in f for f in failures), failures)

    def test_alvo_encolhido_reprova(self):
        root = self.fixture()
        with open(os.path.join(root, "assets/ui/layout.tsv"),
                  encoding="utf-8") as f:
            lines = f.readlines()
        for i, line in enumerate(lines):
            parts = line.rstrip("\n").split("\t")
            if len(parts) >= 8 and parts[2] == "toggle" and parts[7] == "7":
                parts[7] = "3"  # abaixo do piso de 7 unidades
                lines[i] = "\t".join(parts) + "\n"
                break
        else:
            self.fail("nenhum toggle de altura 7 no layout")
        with open(os.path.join(root, "assets/ui/layout.tsv"), "w",
                  encoding="utf-8") as f:
            f.writelines(lines)
        _, failures = design_qc.check(root)
        self.assertTrue(any("piso" in f for f in failures), failures)

    def test_alvo_fora_do_painel_reprova(self):
        root = self.fixture()
        path = os.path.join(root, "assets/ui/layout.tsv")
        with open(path, encoding="utf-8") as f:
            lines = f.readlines()
        for i, line in enumerate(lines):
            parts = line.rstrip("\n").split("\t")
            if len(parts) >= 8 and parts[2] == "toggle":
                parts[4] = "9999"  # x muito além da largura do painel (624)
                lines[i] = "\t".join(parts) + "\n"
                break
        else:
            self.fail("nenhum toggle no layout")
        with open(path, "w", encoding="utf-8") as f:
            f.writelines(lines)
        _, failures = design_qc.check(root)
        self.assertTrue(any("fora do painel" in f for f in failures), failures)

    def test_contagem_kinds_display_only_select_e_clicaveis(self):
        # Auditoria kind a kind contra o input real: INDICATOR_KINDS é
        # exatamente o braço display-only de `control` em controller.rs
        # (area/steps/display/led/meter/modview/label/kit/lcd devolvem
        # false sem hit) — `steps` (48) é só a figura do passo e não conta.
        # Se um kind display-only novo entrar no layout ou sair do braço,
        # este teste reprova em vez de o gate contar alvo fantasma.
        with open(os.path.join(design_qc.ROOT,
                               "crates/orb-ui/src/controller.rs"),
                  encoding="utf-8") as f:
            src = f.read()
        m = re.search(r'((?:"\w+"\s*\|\s*)+"\w+")\s*=> false,', src)
        self.assertIsNotNone(m, "braço display-only não achado em controller.rs")
        display_only = set(re.findall(r'"(\w+)"', m.group(1)))
        # kitstrip está no braço display-only só como fallback: a faixa
        # kit_strip é clicável (braço anterior, abre a lista de kits) e
        # conta como geometria no design_qc, não como indicador.
        self.assertEqual(design_qc.INDICATOR_KINDS,
                         display_only - {"kitstrip"})
        # select é hit area e conta por célula: 808 legend 12 + upper 5
        # (slots 3..7) + 909 legend 12 + names 12 (open=1) = 41.
        # wind/chanled/sololed/stepled são clicáveis apesar da cara de
        # indicador: 4 + 5 + 44 + 32 = 85. A contagem por kind inteira fica
        # travada (668): todo kind contado tem braço de input em
        # controller.rs (knob/lfoknob/slider/fader/repeat/wind/chanled/
        # ccompkey/sololed/lfomode/stepled/switch/toggle/radio/trigger/
        # grid/hswitch/vswitch) mais as células de select.
        esperado = {"ccompkey": 4, "chanled": 5, "fader": 14, "grid": 60,
                    "hswitch": 2, "knob": 189, "lfoknob": 20, "lfomode": 10,
                    "radio": 9, "repeat": 20, "select": 41, "slider": 12,
                    "sololed": 44, "stepled": 32, "switch": 1, "toggle": 136,
                    "trigger": 58, "vswitch": 7, "wind": 4}
        self.assertTrue(esperado.keys().isdisjoint(design_qc.INDICATOR_KINDS))
        report, failures = design_qc.check(design_qc.ROOT)
        self.assertEqual(failures, [])
        por_kind = report["alvos"]["por_kind"]
        self.assertEqual(por_kind, esperado)
        self.assertNotIn("steps", por_kind)
        self.assertEqual(report["alvos"]["interativos"], 668)
        self.assertEqual(sum(por_kind.values()),
                         report["alvos"]["interativos"])
        self.assertEqual([t["abaixo_de_24pt"] for t in report["tamanhos"]],
                         [668, 651, 368])
        self.assertEqual([t["total"] for t in report["tamanhos"]],
                         [668, 668, 668])

    def run_gate(self, *args):
        script = os.path.join(design_qc.ROOT, "tools", "design_qc.py")
        return subprocess.run([sys.executable, script, *args],
                              capture_output=True, text=True)

    def test_json_stdout_valido(self):
        # --json: stdout é só JSON (pipe p/ json.tool), veredito no stderr.
        proc = self.run_gate("--json")
        self.assertEqual(proc.returncode, 0, proc.stderr)
        self.assertNotIn("design-qc:", proc.stdout)
        self.assertIn("design-qc: verde", proc.stderr)
        tool = subprocess.run([sys.executable, "-m", "json.tool"],
                              input=proc.stdout, capture_output=True,
                              text=True)
        self.assertEqual(tool.returncode, 0, tool.stderr)
        self.assertEqual(json.loads(proc.stdout)["falhas"], [])

    def test_json_com_falha_stdout_valido(self):
        root = self.fixture()
        self.edit(root, "crates/orb-ui/src/palette.rs",
                  "INK_DIM: Color32 = Color32::from_rgb(0x9a, 0xa7, 0xb8)",
                  "INK_DIM: Color32 = Color32::from_rgb(0x22, 0x26, 0x2e)")
        proc = self.run_gate("--root", root, "--json")
        self.assertEqual(proc.returncode, 1)
        self.assertNotIn("design-qc:", proc.stdout)
        self.assertIn("FALHOU", proc.stderr)
        self.assertTrue(json.loads(proc.stdout)["falhas"])

    def test_screenshot_branco_e_tamanho_errado_reprovam(self):
        shots = tempfile.mkdtemp(prefix="design-qc-shots-")
        self.addCleanup(shutil.rmtree, shots, True)
        write_png(os.path.join(shots, "menor.png"), 536, 485, (255, 255, 255))
        write_png(os.path.join(shots, "medio.png"), 100, 100, (255, 255, 255))
        # maior.png ausente de propósito
        _, failures = design_qc.check(design_qc.ROOT, shots)
        text = " | ".join(failures)
        self.assertIn("branco", text)
        self.assertIn("esperado 624x798", text)
        self.assertIn("ausente", text)


if __name__ == "__main__":
    unittest.main()
