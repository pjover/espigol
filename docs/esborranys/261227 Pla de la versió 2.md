# Pla de la versió 2

Què farem a la versió 2 d'Espígol i en quin ordre. El detall de cada decisió és a la [comparació amb la v1](../dissenys/261227%20Comparació%20de%20l'esquema%20amb%20la%20v1.md).

**Marques:** ➕ ho hem afegit nosaltres, no era a l'esquema inicial. ✏️ ho ha de completar en Pere.

## La idea

Espígol segueix els doblers d'un ajut de punta a punta:

> **previsió** (què es vol comprar) → **sol·licitud** al Consorci, que dona l'ajut → **factura** pagada → **ajut** concedit → **devolució** al soci que havia avançat els doblers

La v2 és bona quan, amb les dades del 2025 i del 2026, dona els mateixos números que la v1.

## Com ho farem

- **Primer els càlculs, sense pantalles.** Cada funció llegeix les dades d'un any i escriu un informe en Markdown.
- ➕ **Les dades d'un any van en un fitxer** mentre no hi hagi base de dades. Així podem provar cada funció tota sola.
- ➕ **Cada funció té una regla que s'ha de complir sempre.** Amb Rattle no només la provam: la demostram.
- **Tot el que canvia d'un any a l'altre és configurable:** límits, tipus de despesa, taules de repartiment, dades obligatòries i si l'IVA es torna.

## Abans de començar

Dues feines petites de taller, que no canvien què fa el programa:

- ➕ **Control de privacitat** ([#20](https://github.com/pjover/espigol/issues/20)). Atura una pujada si conté res privat. Convé fer-lo abans d'escriure codi.
- ➕ **Treure les skills de Rattle** ([#21](https://github.com/pjover/espigol/issues/21)). La versió 2 es fa en Rust i ja no fan falta.

## Funcions, per ordre

### Etapa 1. Els números de la v1

Quan acabi, podrem comparar el 2025 i el 2026 amb la v1 (#9 i #10).

| | Funció | Informe | Regla que es compleix sempre |
|---|---|---|---|
| 1 | ➕ **Repartir doblers al cèntim** segons uns tants per cent | Repartiment d'un import | Les parts sumen exactament el total |
| 2 | **Dades de base:** socis, seccions, tipus de despesa i taules de repartiment | Fitxa de l'any | Cada taula suma 100 % |
| 3 | **Previsions:** comunes, de secció i de soci | Resum de previsions | El total és la suma del que toca a cada soci |
| 4 | **Factures.** ➕ Amb pagaments en diverses vegades, i una factura per a diverses previsions | ➕ Factures i pagaments | Les parts d'una factura no passen del seu total |
| 5 | **Ajut.** ➕ Es demana i es concedeix per grups de previsions | ➕ Conciliació: demanat, concedit i gastat | Cap previsió no rep més del que ha gastat |
| 6 | **Finançament:** què ha avançat cada soci i què se li torna. ➕ També el que no s'ha gastat | Resum de l'estat, general i per soci | Cada euro avançat acaba tornat o assumit pel soci |

### Etapa 2. L'any 2027

| | Funció | Informe | Regla que es compleix sempre |
|---|---|---|---|
| 7 | **Any nou:** copiar els tipus de despesa i calcular els saldos inicials | Obertura de l'any | El saldo inicial és el saldo final de l'any anterior, més els ajustos apuntats |
| 8 | **Interruptors i rols:** qui pot fer què, i quan | Què es pot fer ara | Cap combinació absurda d'interruptors |
| 9 | **Màxim per soci i fons de maniobra,** amb una segona volta abans de sol·licitar l'ajut | Repartiment del pressupost | Comunes + seccions + socis + fons = límit de l'any |
| 10 | **Finques i dades obligatòries:** contracte de lloguer, mesures dels marges, pressuposts | Què falta a cada previsió | No se sol·licita l'ajut si falta res obligatori |
| 11 | **Deute de cada soci** i reclamació de pagament, fins a una data | Reclamació, conjunta i per soci | Deute = el que li toca − el que ha pagat |
| 12 | **Documents del Consorci:** A, A4, B, E i F | Els mateixos documents | Els totals coincideixen amb els de les previsions |

### Etapa 3. Fer-la servir de veres

- **Base de dades i PDF.** Els adaptadors es faran com digui la prova de Rattle i Rust (#6).
- **Web per als socis productors:** entrar, fer previsions, pujar factures i fotos.
- **Revisió de les factures** que introdueixen els socis.
- ➕ **Seguretat de les dades:** còpies, i registre de qui ha canviat què.
- ➕ **Informes desats** tal com eren el dia que es van fer.

## Fora d'aquesta versió

Control agronòmic, crèdit extraordinari, registre d'hores, albarans d'oli i ponderació de les despeses de secció.

## ✏️ Per completar

1. **Ordre.** Primer l'etapa 1 i després la 2? *Proposta:* sí. Mentrestant, el 2027 s'hauria de començar amb la v1.
2. **Fons de maniobra.** El feim com un compte? Hi entra la reserva, el que els socis no demanen i el que es cancel·la; en surt el que autoritza el Consell Rector. *Proposta:* sí.
3. **Taules de repartiment i tipus de despesa.** Fins quan es poden canviar? *Proposta:* fins que se sol·licita l'ajut.
4. **Què hi falta?** Escriu aquí el que hi trobis a faltar: …
