#!/usr/bin/env python3
"""Llegeix els tiquets de GitHub i escriu tickets.json, que és el que dibuixa el tauler.

Ús: python3 eines/tauler/genera.py
Necessita l'ordre `gh` amb la sessió iniciada.
"""
import json
import re
import subprocess
from datetime import datetime
from pathlib import Path

REPO = "pjover/espigol"
FASES = ["preparació", "pla", "lògica", "dades"]


def gh(*arguments):
    resposta = subprocess.run(["gh", *arguments], check=True, capture_output=True, text=True)
    return json.loads(resposta.stdout)


def numeros(patro, text):
    return sorted({int(n) for linia in re.findall(patro, text or "", re.I) for n in re.findall(r"#(\d+)", linia)})


tiquets = gh("issue", "list", "-R", REPO, "--state", "all", "--limit", "500",
             "--json", "number,title,state,labels,url,body")
peticions = gh("pr", "list", "-R", REPO, "--state", "open", "--limit", "100", "--json", "number,url,body")

tots = {t["number"] for t in tiquets}
oberts = {t["number"] for t in tiquets if t["state"] == "OPEN"}
revisio = {n: p for p in peticions for n in numeros(r"closes #\d+", p["body"])}

sortida = []
for t in sorted(tiquets, key=lambda t: t["number"]):
    etiquetes = [e["name"] for e in t["labels"]]
    depen = [n for n in numeros(r"depèn de .*", t["body"]) if n in tots and n != t["number"]]
    espera = [n for n in depen if n in oberts]
    if t["state"] == "CLOSED":
        estat = "fet"
    elif t["number"] in revisio:
        estat = "revisio"
    elif espera or (not depen and "esperant" in etiquetes):
        # Si el tiquet diu de quins depèn, manen aquests; l'etiqueta només compta quan no en diu cap.
        estat = "espera"
    else:
        estat = "apunt"
    peticio = revisio.get(t["number"])
    sortida.append({
        "numero": t["number"],
        "titol": t["title"],
        "url": t["url"],
        "fase": next((f for f in FASES if f in etiquetes), "pla"),
        "estat": estat,
        "depen": depen,
        "espera": espera,
        "peticio": {"numero": peticio["number"], "url": peticio["url"]} if peticio else None,
    })

desti = Path(__file__).with_name("tickets.json")
dades = {"actualitzat": datetime.now().astimezone().isoformat(timespec="minutes"), "tiquets": sortida}
desti.write_text(json.dumps(dades, ensure_ascii=False, indent=1) + "\n")
print(f"{len(sortida)} tiquets a {desti}")
