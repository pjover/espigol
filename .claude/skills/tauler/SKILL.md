---
name: tauler
description: Actualitza el tauler del projecte amb els tiquets de GitHub i el torna a publicar. Fes-la servir quan en Pere digui «actualitza el tauler», i després d'obrir, tancar o canviar un tiquet o una pull request.
---

# Actualitzar el tauler

El tauler és una pàgina publicada (un *artifact*) que dibuixa els tiquets. No pot parlar amb GitHub: llegeix `tickets.json`, i aquest fitxer s'ha de refer i tornar a publicar.

1. Des de l'arrel del repositori, executa `python3 eines/tauler/genera.py`. Si falla, atura't i ensenya l'error: no publiquis dades velles.
2. Cerca l'identificador (*slug*) de l'artifact a l'apartat «Tauler» del `CLAUDE.md` de la carpeta que conté aquest repositori. No l'escriguis aquí: el repositori és públic. Si no el trobes, demana'l; no creïs un tauler nou.
3. Demana la versió actual amb `get_artifact` i els fitxers amb `list_files`.
4. Publica amb `publish_files`: el `slug`, la versió com a `base_version` i el fitxer `eines/tauler/tickets.json` (ruta absoluta) com a `tickets.json`. Si `get_artifact` diu que `read` no és `owner`, passa aquest valor a `shared_live`.
   - Publica també `index.html` només si el `sha256` de `list_files` no és el de `eines/tauler/index.html`. Abans, llegeix la pàgina publicada: si té canvis que no són al repositori, avisa en Pere en lloc de trepitjar-los.
5. Digues en una o dues frases quins tiquets han canviat d'estat i dona l'enllaç.

`tickets.json` no es desa a git: es pot refer sempre que calgui.
