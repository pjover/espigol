"""Atura el que s'ha de publicar si conté res privat.

Ordres:
  instala   copia el control als ganxos de git d'aquesta carpeta
  tot       repassa tots els fitxers que git coneix
  pujada    el crida git abans de cada pujada (ganxo pre-push)
  agent     el crida Claude Code abans de cada ordre de terminal

La llista de paraules prohibides és fora del repositori. Vegeu LLEGEIX-ME.md.
Els avisos diuen on és el problema, però mai què hi posa: així es poden enganxar
a qualsevol lloc.
"""

import json
import os
import re
import shutil
import subprocess
import sys
from pathlib import Path

VARIABLE = "ESPIGOL_PARAULES_PROHIBIDES"
ZEROS = re.compile(r"^0+$")

RUTA = ("ruta d'un ordinador personal", re.compile(r"/(?:Users|home)/\w+"))
GENERALS = [
    ("clau o contrasenya", re.compile(
        r"-----BEGIN [A-Z ]*PRIVATE KEY|\bgh[pousr]_\w{20,}|\bgithub_pat_\w{20,}"
        r"|\bsk-ant-[\w-]{10,}|\bAKIA[0-9A-Z]{16}\b")),
    ("adreça de xarxa", re.compile(
        r"(?<![\w.])(?:(?:25[0-5]|2[0-4]\d|1?\d?\d)\.){3}(?:25[0-5]|2[0-4]\d|1?\d?\d)(?![\w.]*\d)"
        r"|(?<![\w:])(?:[0-9a-f]{2}:){5}[0-9a-f]{2}(?![\w:])", re.I)),
]
CORREU = re.compile(r"[\w.+-]+@[\w-]+(?:\.[\w-]+)+")
CORREU_PERMES = re.compile(
    r"@users\.noreply\.github\.com$|^noreply@|^git@github\.com$|@example\.(?:com|org)$", re.I)
# Adreces que no diuen res de ningú: l'ordinador mateix.
XARXA_PERMESA = {"127.0.0.1", "0.0.0.0"}


class Error(Exception):
    """El control no pot fer la seva feina. Sempre atura la publicació."""


def git(*args, entrada=None):
    r = subprocess.run(["git", *args], input=entrada, capture_output=True)
    if r.returncode:
        raise Error(f"git {args[0]} ha fallat: {r.stderr.decode(errors='replace').strip()}")
    return r.stdout


def carpeta_git():
    return Path(git("rev-parse", "--path-format=absolute", "--git-common-dir").decode().strip())


def fitxer_paraules():
    if os.environ.get(VARIABLE):
        return Path(os.environ[VARIABLE]).expanduser()
    return carpeta_git().parent.parent / "infra" / "paraules-prohibides.txt"


def llegeix_paraules():
    """Torna una expressió que troba qualsevol paraula de la llista."""
    try:
        linies = fitxer_paraules().read_text(encoding="utf-8").splitlines()
    except (OSError, UnicodeError):
        raise Error("no trob la llista de paraules prohibides, i sense llista no puc comprovar res. "
                    f"Crea-la, o digues on és amb la variable {VARIABLE}.")
    paraules = [p.strip() for p in linies if p.strip() and not p.lstrip().startswith("#")]
    if not paraules:
        raise Error("la llista de paraules prohibides és buida.")
    # Sense lletres enganxades davant ni darrere: «sol» no ha de saltar amb «consol».
    return re.compile(r"(?<![^\W\d_])(?:" + "|".join(map(re.escape, paraules)) + r")(?![^\W\d_])", re.I)


def problemes(text, lloc, paraules, amb_ruta=True):
    """Torna una llista d'avisos, cadascun amb el lloc i el número de línia."""
    trobats = []
    for n, linia in enumerate(text.splitlines(), 1):
        def avisa(motiu):
            trobats.append(f"{lloc}, línia {n}: {motiu}")
        if paraules.search(linia):
            avisa("paraula de la llista")
        for motiu, regla in GENERALS + ([RUTA] if amb_ruta else []):
            if any(m.group() not in XARXA_PERMESA for m in regla.finditer(linia)):
                avisa(motiu)
        if any(not CORREU_PERMES.search(m.group()) for m in CORREU.finditer(linia)):
            avisa("adreça de correu")
    return trobats


def problemes_fitxer(dades, ruta, lloc, paraules):
    trobats = problemes(ruta, f"{lloc}, nom del fitxer", paraules)
    if b"\0" in dades:
        print(f"Avís: {lloc} no és text i no el puc llegir. Mira'l tu.", file=sys.stderr)
        return trobats
    return trobats + problemes(dades.decode("utf-8", "replace"), lloc, paraules)


# --- git ---

def repassa_commit(commit, paraules, vists):
    curt = commit[:7]
    persones, _, missatge = git("show", "-s", "--format=%an <%ae>%n%cn <%ce>%x00%B", commit).decode(
        "utf-8", "replace").partition("\0")
    trobats = problemes(persones, f"commit {curt}, autor", paraules)
    trobats += problemes(missatge, f"commit {curt}, missatge", paraules)
    camps = git("diff-tree", "-r", "-m", "--root", "--no-renames", "--no-commit-id", "-z", commit).split(b"\0")
    for info, ruta in zip(camps[::2], camps[1::2]):
        _, mode, _, blob, estat = info.decode().split()
        ruta = ruta.decode("utf-8", "replace")
        if estat == "D" or mode == "160000" or (blob, ruta) in vists:
            continue
        vists.add((blob, ruta))
        trobats += problemes_fitxer(git("cat-file", "blob", blob), ruta, f"commit {curt}, {ruta}", paraules)
    return trobats


def pujada(remot, linies):
    paraules = llegeix_paraules()
    trobats, vists = [], set()
    for linia in linies:
        _, local, ref, _ = linia.split()
        if ZEROS.match(local):  # s'esborra una branca: no es publica res
            continue
        trobats += problemes(ref, "nom de la branca", paraules)
        if git("cat-file", "-t", local).strip() == b"tag":
            trobats += problemes(git("cat-file", "tag", local).decode("utf-8", "replace"), "etiqueta", paraules)
        nous = git("rev-list", local, "--not", f"--remotes={remot}").decode().split()
        for commit in nous:
            trobats += repassa_commit(commit, paraules, vists)
    return trobats


def tot():
    paraules = llegeix_paraules()
    arrel = Path(git("rev-parse", "--show-toplevel").decode().strip())
    trobats = []
    for ruta in git("-C", str(arrel), "ls-files", "-z").decode().split("\0"):
        if ruta and (arrel / ruta).is_file():
            trobats += problemes_fitxer((arrel / ruta).read_bytes(), ruta, ruta, paraules)
    return trobats


# --- agent ---

PUBLICA = re.compile(
    r"\bgh\b[^\n;|&]*?\s(?:(?:issue|pr|release|gist|label|repo|milestone)\s+"
    r"(?:create|edit|comment|close|reopen|review|merge|new|rename)|api)\b")
PUJA = re.compile(r"\bgit\b[^\n;|&]*?\spush\b[^\n;|&]*")
FITXER = re.compile(r"(?:--body-file|--notes-file|--input|(?<=\s)-F)[=\s]+(\"[^\"]*\"|'[^']*'|[^\s;|&)]+)")
DOCUMENT = re.compile(r"<<-?\s*(['\"]?)(\w+)\1[^\n]*\n(.*?)\n\s*\2(?=\s|\)|$)", re.S)
TEXT = re.compile(r"(?:--(?:body|title|notes|description|subject)|(?<=\s)-[btndf])[=\s]+(\"(?:\\.|[^\"])*\"|'[^']*')", re.S)


def agent(peticio):
    if peticio.get("tool_name") != "Bash":
        return []
    ordre = peticio.get("tool_input", {}).get("command", "")
    # El que va dins un document (<<EOF) és text, no una ordre que s'executi.
    nua = DOCUMENT.sub("<<DOC\n", ordre)
    trobats = []
    for puja in PUJA.findall(nua):
        if "--no-verify" in puja:
            trobats.append("git push: no es pot pujar saltant-se el control")
    if PUJA.search(nua) and not (carpeta_git() / "hooks" / "control-privacitat.py").is_file():
        trobats.append("git push: el control no està instal·lat. Executa: python3 eines/privacitat/control.py instala")
    if not PUBLICA.search(nua):
        return trobats

    paraules = llegeix_paraules()
    # A l'ordre hi pot haver rutes d'aquest ordinador, que no es publiquen. Al text, no.
    trobats += problemes(ordre, "ordre", paraules, amb_ruta=False)
    for m in [*DOCUMENT.finditer(ordre)]:
        trobats += problemes(m.group(3), "text de l'ordre", paraules)
    for m in TEXT.finditer(nua):
        trobats += problemes(m.group(1), "text de l'ordre", paraules)

    variables = {n: v.strip("\"'") for n, v in re.findall(r"(?:^|[\s;&])([A-Za-z_]\w*)=(\S+?)(?=[\s;&]|$)", nua)}
    for valor in FITXER.findall(nua):
        nom = valor.strip("\"'")
        if nom == "-" or ("=" in nom and "=@" not in nom):  # entrada estàndard, o un camp de «gh api»
            continue
        nom = nom.split("=@", 1)[-1]
        for _ in range(3):
            nom = re.sub(r"\$\{?(\w+)\}?", lambda v: variables.get(v[1], os.environ.get(v[1], v[0])), nom)
        ruta = Path(peticio.get("cwd") or ".", nom).expanduser()
        escrit_ara = re.search(r">\s*[\"']?" + re.escape(valor.strip("\"'")) + r"[\"']?\s*<<|<<[^\n]*>\s*[\"']?"
                               + re.escape(valor.strip("\"'")), ordre)
        if escrit_ara:  # el text ja s'ha repassat, és dins l'ordre
            continue
        try:
            trobats += problemes(ruta.read_text(encoding="utf-8"), "fitxer amb el text", paraules)
        except (OSError, UnicodeError):
            trobats.append("no puc llegir el fitxer amb el text. Escriu-lo abans, en una altra ordre, "
                           "i posa'n la ruta completa")
    return trobats


# --- entrada ---

def instala():
    ganxos = carpeta_git() / "hooks"
    if subprocess.run(["git", "config", "--get", "core.hooksPath"], capture_output=True).stdout.strip():
        raise Error("aquest git té els ganxos en un altre lloc (core.hooksPath). No hi toc res.")
    ganxo = ganxos / "pre-push"
    cos = ('#!/bin/sh\n# Posat per eines/privacitat/control.py\n'
           'exec python3 "$(git rev-parse --path-format=absolute --git-common-dir)/hooks/control-privacitat.py" pujada "$1"\n')
    if ganxo.exists() and "eines/privacitat" not in ganxo.read_text(errors="replace"):
        raise Error("ja hi ha un altre ganxo pre-push. No el trepig.")
    llegeix_paraules()
    ganxos.mkdir(exist_ok=True)
    shutil.copyfile(__file__, ganxos / "control-privacitat.py")
    ganxo.write_text(cos)
    ganxo.chmod(0o755)
    print("Control instal·lat: es farà abans de cada pujada.")


def main():
    mode = sys.argv[1] if len(sys.argv) > 1 else ""
    try:
        if mode == "instala":
            instala()
            return 0
        if mode == "tot":
            trobats = tot()
        elif mode == "pujada":
            trobats = pujada(sys.argv[2], sys.stdin.read().splitlines())
        elif mode == "agent":
            trobats = agent(json.load(sys.stdin))
        else:
            print(__doc__, file=sys.stderr)
            return 2
    except Exception as e:  # davant qualsevol dubte, no es publica
        print(f"Control de privacitat: ATURAT. {e if isinstance(e, Error) else type(e).__name__}", file=sys.stderr)
        return 2
    if trobats:
        print("Control de privacitat: ATURAT. Hi ha coses que no es poden publicar:", file=sys.stderr)
        for t in dict.fromkeys(trobats):
            print(f"  - {t}", file=sys.stderr)
        return 2
    if mode != "agent":
        print("Control de privacitat: net.", file=sys.stderr)
    return 0


if __name__ == "__main__":
    sys.exit(main())
