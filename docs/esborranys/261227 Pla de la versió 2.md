# Pla de la versió 2

Què farem a la versió 2 d'Espígol i en quin ordre. El detall de cada decisió és a la [comparació amb la v1](../dissenys/261227%20Comparació%20de%20l'esquema%20amb%20la%20v1.md).

**Marques:** ➕ ho hem afegit nosaltres, no era a l'esquema inicial. ✏️ ho ha de completar en Pere.

## La idea

Espígol segueix els doblers d'un ajut de punta a punta:

> **previsió** (què es vol comprar) → **sol·licitud** al Consorci, que dona l'ajut → **factura** pagada → **ajut** concedit → **devolució** al soci que havia avançat els doblers

**L'exercici del 2027 es fa amb la v2 des del començament.** Avançam al ritme de l'any: cada operació ha d'estar a punt quan els socis la necessitin. Al final de l'exercici, tot està fet, desplegat i provat.

## Com ho farem

- **Operació per operació, senceres.** Una operació està acabada quan té càlcul, informe en Markdown, ordre i pàgina web, i els socis ja la poden fer servir. Les que fan els socis tenen també WhatsApp.
- **Primer el que més aprofita als socis.** Si una part pot esperar sense aturar-los, espera.
- ➕ **Cada càlcul té una regla que s'ha de complir sempre.** L'ordinador inventa milers de casos i cerca el que la romp.
- ➕ **Cada càlcul que també fa la v1 es compara amb el 2025 i el 2026 abans de fer-lo servir de veres** (#9 i #10).
- ➕ **Cada lliurament el proven primer dos o tres socis**, i després s'obre a tots.
- **Tot el que canvia d'un any a l'altre és configurable:** límits, tipus de despesa, taules de repartiment, dades obligatòries i si l'IVA es torna.

## Lliuraments

### 0. Els fonaments

El mínim perquè un soci pugui entrar amb seguretat. Els socis encara no hi veuen res.

- ➕ **Demanar els permisos de WhatsApp** i comprovar si serveix el número actual. És el primer que s'ha de fer, perquè depèn de Meta i no controlam quant tarda.
- ➕ **Compilar, provar i desplegar** amb poques ordres (#5).
- ➕ **Una operació petita que travessi totes les capes:** del càlcul a la base de dades, la web i el WhatsApp.
- **Socis i entrada:** cada soci productor hi entra amb un enllaç d'un sol ús.
- ➕ **Còpies de seguretat i registre** de qui ha canviat què. Hi han de ser abans que hi hagi dades de veres.
- ✅ **Control de privacitat** (#20). ➕ **Treure les skills de Rattle** (#21).

### 1. Alta de previsions

| Qui | Què pot fer |
|---|---|
| Administrador | Obrir el 2027: límits, tipus de despesa, taules de repartiment i fons de maniobra |
| Rols comú i secció | Fer les previsions comunes i de secció |
| **Soci** (web i WhatsApp) | Crear una previsió, veure les seves i saber quant li queda del màxim |

**Regles:** cada taula suma 100 %. Les parts sumen exactament el total. Cap soci no passa del seu màxim. Comunes + seccions + socis + fons = límit de l'any.

### 2. Completar i canviar previsions

| Qui | Què pot fer |
|---|---|
| **Soci** (web i WhatsApp) | Enviar pressuposts, fotos i dades obligatòries. Confirmar, canviar o cancel·lar una previsió |
| Administrador | Veure què falta a cada previsió. Portar la segona volta, amb el que autoritza el Consell Rector |

**Regla:** cap combinació absurda d'interruptors.

### 3. Factures

| Qui | Què pot fer |
|---|---|
| **Soci** (web i WhatsApp) | Enviar la factura en PDF amb el CP. Veure si ja està revisada |
| Administrador | Revisar-la, apuntar-ne els pagaments i repartir-la entre diverses previsions |

**Regla:** les parts d'una factura no passen del seu total.

### 4. Finançament

| Qui | Què pot fer |
|---|---|
| **Soci** (web i WhatsApp) | Veure què ha de posar, què ha posat i què li falta. Rebre la reclamació de pagament |
| Administrador | Posar els saldos inicials, apuntar ingressos i enviar reclamacions |

**Regla:** deute = el que li toca − el que ha pagat.

### 5. Sol·licitud de l'ajut

Depèn de quan surti la convocatòria al BOIB. El 2026 va ser el 6 d'octubre, i hi havia quinze dies hàbils per presentar-la. **Ha d'estar a punt abans.**

| Qui | Què pot fer |
|---|---|
| Administrador | Agrupar les previsions, comprovar que no hi falta res, fer els documents A, A4, B, E i F, i tancar les previsions |
| **Soci** (web i WhatsApp) | Rebre l'avís que s'ha sol·licitat i què hi té |

**Regles:** no se sol·licita l'ajut si falta res obligatori. Els totals dels documents coincideixen amb els de les previsions.

### 6. Justificació

| Qui | Què pot fer |
|---|---|
| **Soci** (web i WhatsApp) | Enviar les darreres factures i fotos. Rebre l'avís del que li falta |
| Administrador | Comparar demanat, concedit i gastat, i preparar la justificació |

### 7. Ajut concedit, devolucions i tancament

| Qui | Què pot fer |
|---|---|
| Administrador | Escriure l'import de cada grup, apuntar les devolucions, tancar el 2027 i obrir el 2028 |
| **Soci** (web i WhatsApp) | Veure quant li toca i quan se li ha tornat |

**Regles:** cap previsió no rep més del que ha gastat. Cada euro avançat acaba tornat o assumit pel soci. El saldo inicial d'un any és el saldo final de l'anterior, més els ajustos apuntats.

## Què pot sortir malament

- **Si una operació no arriba a temps,** l'administrador la fa per al soci, o edita l'any en JSON. L'exercici no s'atura.
- **Si Meta tarda,** *propòs* obrir la web i afegir-hi el WhatsApp quan arribi, en lloc de fer esperar els socis.
- **La v1 es queda per al 2025 i el 2026,** fins que aquests anys estiguin tancats. El 2027 només viu a la v2: mai el mateix any a dos llocs.

## Fora d'aquesta versió

Control agronòmic, crèdit extraordinari, registre d'hores, albarans d'oli i ponderació de les despeses de secció.

## ✏️ Per completar

1. **Quan obrim les previsions del 2027 als socis?** És la data que marca tot el lliurament 1.
2. **L'ordre dels lliuraments 3 i 4,** factures i finançament, és el que segueix l'any de veres?
3. **Si el WhatsApp encara no està autoritzat,** obrim només amb la web? *Proposta:* sí.
4. **Quins dos o tres socis** ho provarien primer? *No n'escriguem els noms aquí: el repositori és públic.*
5. **Fons de maniobra.** El feim com un compte? Hi entra la reserva, el que els socis no demanen i el que es cancel·la; en surt el que autoritza el Consell Rector. *Proposta:* sí.
6. **Taules de repartiment i tipus de despesa.** Fins quan es poden canviar? *Proposta:* fins que se sol·licita l'ajut.
7. **Què hi falta?** Escriu aquí el que hi trobis a faltar: …
