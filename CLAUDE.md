# Espígol 2

Gestió dels ajuts anuals de la Cooperativa d'Estellencs. Llegeix el `README.md` per a la visió general.

## Llengua

- Tot en català: converses amb en Pere, documents, tiquets, missatges de git, noms del codi i comentaris.
- Paraules planeres. Explica les coses com un mestre a un alumne: primer la idea, després el detall, i un exemple si ajuda. Si cal una paraula tècnica, explica-la el primer cop.
- Els documents que generi EGM també van en català, encara que les plantilles siguin en anglès.
- Excepció: el que imposen les eines (paraules clau del llenguatge, `src/`, `specs/`, `proofs/`, `CLAUDE.md`).

## Decisions preses

- Llenguatge: Rattle, tant com es pugui. Rust només per als adaptadors que Rattle encara no pot fer (base de dades, PDF).
- Arquitectura hexagonal: el domini no sap res de bases de dades, fitxers ni pantalles.
- Primer la lògica, sense interfície. Cada funció treu un informe en Markdown.
- Mai nombres amb coma flotant per als doblers (regla heretada de la v1).
- El projecte és bo quan els números del 2025 i del 2026 surten iguals que a la v1.

## Rattle

- No és Rust. Abans d'escriure'n, llegeix les skills `rattle` i `antt`.
- Només es compila en Linux x86-64, no en macOS.
- Mai facis passar una prova afluixant un contracte, enfortint un `requires` o posant `proved = False`, `unproved` o `axioms`, si en Pere no ho ha demanat. Si una cosa no es pot demostrar, digues quina i per què.

## Manera de fer feina

- Cada feina té un tiquet a GitHub. Una branca per tiquet i una *pull request* que el tanca (`Closes #N`).
- No donis res per acabat sense ensenyar l'ordre que ho comprova i el seu resultat.
- Els dissenys segueixen EGM. Els fitxers es diuen `AAMMDD Tema.md`.
- EGM artifact directory: docs/esborranys
- Un disseny aprovat es mou a `docs/dissenys/`.

## Privacitat

**Aquest repositori és públic.** Qualsevol pot llegir el codi, l'historial, els tiquets, els comentaris i les *pull requests*, també les versions antigues.

**Cap tiquet, cap fitxer de codi i cap document Markdown pot fer menció a servidors ni a infraestructura privada:** ni noms de màquines, ni adreces, usuaris o ports, ni com s'hi connecta, ni scripts per fer-ho. Tot això va a la carpeta `infra/`, que és fora del repositori.

Tampoc no hi posis mai:
- dades reals: noms de socis, factures, imports ni adreces. Per als exemples i les proves, inventa-les
- contrasenyes, claus ni *tokens*, ni on es guarden

La norma val també per als noms de branca, els missatges de commit i els comentaris. Si un script necessita una dada d'aquestes, que la llegeixi d'un fitxer de fora o d'una variable d'entorn.

**Abans de pujar res o d'escriure un tiquet**, repassa'l amb aquesta llista. Si dubtes, no ho posis i demana-ho a en Pere.

Un control automàtic (`eines/privacitat/`) atura les pujades i els tiquets que continguin res d'això, però no ho veu tot. Si s'atura, canvia el text: no te'l saltis mai. Si diu que no està instal·lat, executa `python3 eines/privacitat/control.py instala`.

**Si s'hi escapa alguna cosa**, editar no basta: git i GitHub guarden les versions antigues. Avisa en Pere de seguida, canvia la clau si n'era una, i proposa-li refer l'historial o esborrar el tiquet. No ho facis sense el seu sí.
