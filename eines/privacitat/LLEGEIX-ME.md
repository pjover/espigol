# Control de privacitat

Aquest repositori és públic. Aquest control atura el que s'ha de publicar si hi troba res privat, i diu on és.

## Quan actua

| Quan | Què mira |
|---|---|
| Abans de cada `git push` | Els commits nous: fitxers, noms, missatges, autor i branca. També el que un commit afegeix i un altre esborra |
| Quan l'agent escriu un tiquet, un comentari o una *pull request* | El títol i el text |

## Què cerca

- Les paraules d'una llista que és **fora del repositori**.
- Rutes d'ordinadors personals, adreces de xarxa, adreces de correu, i claus o *tokens* de les formes més conegudes.

Si no troba la llista, també s'atura: sense llista no pot comprovar res.

## Com es posa en marxa

Un cop a cada còpia del repositori, i cada vegada que canviï `control.py`:

```sh
python3 eines/privacitat/control.py instala
```

La llista és un fitxer de text amb una paraula per línia. El control la cerca a `../infra/paraules-prohibides.txt`. Si és en un altre lloc, s'ha de dir amb la variable `ESPIGOL_PARAULES_PROHIBIDES`.

## Altres ordres

```sh
python3 eines/privacitat/control.py tot   # repassa tots els fitxers
python3 eines/privacitat/prova.py         # executa les proves
```

## Què no veu

- El que hi ha dins imatges, PDF i altres fitxers que no són text. Només avisa que no els pot llegir.
- Noms de socis, factures o imports, si no són a la llista.
- El que s'escriu directament al web de GitHub.

Per això, abans de pujar res s'ha de continuar repassant.
