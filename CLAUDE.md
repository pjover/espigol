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

Aquest repositori és **públic**. No hi posis mai noms de socis, factures, imports reals, adreces ni contrasenyes, tampoc als tiquets ni a les proves. Les dades reals viuen fora del repositori; per als exemples, inventa-les.
