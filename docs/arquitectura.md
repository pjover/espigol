# Arquitectura: com està fet Espígol

Com s'organitza la versió 2 per dins, tal com està decidit avui. Què ha de fer el programa és a [producte.md](producte.md).

Encara no hi ha codi. La forma final es discuteix a la [PR #17](https://github.com/pjover/espigol/pull/17).

## Decidit

- **Llenguatge: Rust.** Rattle queda per a una altra ocasió.
- **Arquitectura hexagonal.** Els càlculs (el domini) van al centre i no saben res de bases de dades, fitxers ni pantalles. El que és extern s'hi endolla.
- **Injecció de dependències.** Cada peça rep els endolls que necessita quan s'engega el programa; no se'ls cerca ella.
- **La lògica es fa servir des de fora de tres maneres:** ordres de terminal (CLI), MCP per als agents, i web. Cap no té regles de negoci pròpies.
- **Primer la lògica, sense pantalles.** Cada funció treu un informe en Markdown.
- **Mai coma flotant per als doblers.** Un ordinador no pot desar 0,10 exacte en coma flotant, i els cèntims acabarien ballant.

## Encara per decidir

| Pregunta | Proposta de l'esborrany |
|---|---|
| Què hi ha al centre? | Un catàleg d'operacions, i la CLI com una porta més |
| La web passa per l'API HTTP? | No: va dins el mateix programa, damunt el catàleg |
| Quan es fa l'API HTTP? | Quan algú la necessiti |
| Hi ha pantalla de terminal? | No |
| Com reben les dades els càlculs? | L'any sencer, carregat d'un cop |
| En quina llengua van les ordres? | En català, sense accents |
| Quines peces i llibreries? | Quatre crates i SQLite; el detall és a l'esborrany |

Quan una pregunta es decideixi, passa a «Decidit» i surt d'aquesta taula.
