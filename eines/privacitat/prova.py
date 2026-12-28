"""Proves del control de privacitat, amb una llista i dades inventades.

Els exemples es munten a trossos perquè el control no s'aturi amb aquest fitxer.
"""

import json
import os
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

CONTROL = Path(__file__).with_name("control.py")
RUTA = "/Us" + "ers/ningu/coses"
XARXA = "10.1" + ".2.3"
CORREU = "ningu" + "@" + "inventat.cat"
CLAU = "gh" + "p_" + "a" * 36


class Prova(unittest.TestCase):
    def setUp(self):
        t = tempfile.TemporaryDirectory()
        self.addCleanup(t.cleanup)
        self.arrel = Path(t.name).resolve()
        self.llista = self.arrel / "infra" / "paraules-prohibides.txt"
        self.llista.parent.mkdir()
        self.llista.write_text("# inventades\nmarieta\ngegant\n")
        self.repo = self.arrel / "repo"
        self.env = {k: v for k, v in os.environ.items()
                    if not k.startswith("GIT_") and k != "ESPIGOL_PARAULES_PROHIBIDES"}
        self.env |= {"GIT_CONFIG_GLOBAL": os.devnull, "GIT_CONFIG_SYSTEM": os.devnull}
        self.git("init", "-q", "--bare", str(self.arrel / "remot.git"), cwd=self.arrel)
        self.git("init", "-q", "-b", "main", str(self.repo), cwd=self.arrel)
        self.git("config", "user.name", "Ningú")
        self.git("config", "user.email", "ningu@example.com")
        self.git("remote", "add", "origin", str(self.arrel / "remot.git"))
        self.assertEqual(self.control("instala").returncode, 0)

    def executa(self, *args, cwd=None, entrada=None):
        return subprocess.run(args, cwd=cwd or self.repo, env=self.env, input=entrada, capture_output=True, text=True)

    def git(self, *args, cwd=None):
        r = self.executa("git", *args, cwd=cwd)
        self.assertEqual(r.returncode, 0, r.stderr)
        return r

    def control(self, *args, entrada=None):
        return self.executa(sys.executable, str(CONTROL), *args, entrada=entrada)

    def desa(self, text="net", nom="a.txt", missatge="Un canvi"):
        (self.repo / nom).write_text(text)
        self.git("add", "-A")
        self.git("commit", "-q", "-m", missatge)

    def puja(self, ref="main"):
        return self.executa("git", "push", "origin", ref)

    def aturada(self, r, tros):
        self.assertNotEqual(r.returncode, 0, "havia d'aturar-se")
        self.assertIn("ATURAT", r.stderr)
        self.assertIn(tros, r.stderr)

    def agent(self, ordre):
        return self.control("agent", entrada=json.dumps(
            {"tool_name": "Bash", "tool_input": {"command": ordre}, "cwd": str(self.repo)}))

    # Pujades

    def test_neta_passa(self):
        self.desa("Una agegantada i en Marietes no són a la llista. 127.0.0.1")
        r = self.puja()
        self.assertEqual(r.returncode, 0, r.stderr)

    def test_paraula_en_un_fitxer(self):
        self.desa("primera\nel GEGANT_2 dorm")
        r = self.puja()
        self.aturada(r, "a.txt, línia 2")
        self.assertNotIn("gegant", r.stderr.lower())

    def test_esborrada_despres_tambe_s_atura(self):
        self.desa("marieta")
        self.desa("net")
        self.aturada(self.puja(), "a.txt")

    def test_missatge(self):
        self.desa(missatge="Saluda na marieta")
        self.aturada(self.puja(), "missatge")

    def test_nom_del_fitxer(self):
        self.desa(nom="gegant.txt")
        self.aturada(self.puja(), "nom del fitxer")

    def test_nom_de_la_branca(self):
        self.desa()
        self.git("switch", "-q", "-c", "prova/gegant")
        self.aturada(self.puja("prova/gegant"), "nom de la branca")

    def test_autor(self):
        self.git("config", "user.email", CORREU)
        self.desa()
        self.aturada(self.puja(), "autor")

    def test_regles_generals(self):
        for text, motiu in [(RUTA, "ruta"), (XARXA, "xarxa"), (CORREU, "correu"), (CLAU, "clau")]:
            with self.subTest(motiu):
                self.desa(text)
                self.aturada(self.puja(), motiu)

    def test_nomes_mira_el_que_es_nou(self):
        self.desa("marieta")
        self.git("push", "-q", "--no-verify", "origin", "main")
        self.desa("net", nom="b.txt")
        self.assertEqual(self.puja().returncode, 0)

    def test_sense_llista_s_atura(self):
        self.desa()
        self.llista.unlink()
        self.aturada(self.puja(), "no trob la llista")

    def test_llista_buida_s_atura(self):
        self.desa()
        self.llista.write_text("# res\n")
        self.aturada(self.puja(), "buida")

    def test_esborrar_una_branca_passa(self):
        self.desa()
        self.assertEqual(self.puja().returncode, 0)
        self.git("push", "-q", "origin", "main:altra")
        self.git("push", "-q", "origin", "--delete", "altra")

    def test_no_trepitja_un_altre_ganxo(self):
        (self.repo / ".git/hooks/pre-push").write_text("#!/bin/sh\n")
        self.aturada(self.control("instala"), "un altre ganxo")

    # Tiquets i pull requests

    def test_agent_deixa_fer_la_resta(self):
        for ordre in ["ls " + RUTA, "gh issue list --search marieta", "echo marieta", "git push origin main",
                      f"cd {RUTA} && gh issue create --title 'Net' --body 'Tot bé'"]:
            with self.subTest(ordre):
                r = self.agent(ordre)
                self.assertEqual(r.returncode, 0, r.stderr)

    def test_agent_text_del_tiquet(self):
        for ordre in ["gh issue create --title 'La marieta' --body x", "gh pr comment 3 --body 'un gegant'",
                      "gh -R a/b issue edit 3 --title gegant", "gh api repos/a/b/issues -f title=gegant",
                      f"gh pr edit 3 --body '{RUTA}'", f"gh issue create --body-file - <<'E'\n{RUTA}\nE"]:
            with self.subTest(ordre):
                self.aturada(self.agent(ordre), "línia")

    def test_agent_fitxer_del_text(self):
        (self.repo / "t.md").write_text("bé\nmarieta")
        self.aturada(self.agent("gh issue create --title a --body-file t.md"), "línia 2")
        self.aturada(self.agent(f"S={self.repo}\ngh issue create --title a -F $S/t.md"), "línia 2")
        (self.repo / "t.md").write_text("bé")
        self.assertEqual(self.agent("gh issue create --title a --body-file t.md").returncode, 0)

    def test_agent_fitxer_escrit_a_la_mateixa_ordre(self):
        ordre = "S=x\ncat > $S/t.md <<'E'\n{}\nE\ngh issue create --title a --body-file $S/t.md"
        self.assertEqual(self.agent(ordre.format("net")).returncode, 0)
        self.aturada(self.agent(ordre.format("marieta")), "línia")

    def test_agent_fitxer_que_no_hi_es(self):
        self.aturada(self.agent("gh issue create --title a --body-file enlloc.md"), "no puc llegir")

    def test_agent_no_es_pot_saltar(self):
        self.aturada(self.agent("git push --no-verify origin main"), "saltant-se")
        (self.repo / ".git/hooks/control-privacitat.py").unlink()
        self.aturada(self.agent("git push origin main"), "no està instal·lat")

    def test_agent_sense_llista_s_atura(self):
        self.llista.unlink()
        self.aturada(self.agent("gh issue create --title a --body b"), "no trob la llista")

    def test_agent_peticio_rompuda_s_atura(self):
        self.aturada(self.control("agent", entrada="{"), "JSON")


if __name__ == "__main__":
    unittest.main()
