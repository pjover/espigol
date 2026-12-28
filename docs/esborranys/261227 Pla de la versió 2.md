# Pla de la versió 2

Què farem a la versió 2 d'Espígol i en quin ordre. El detall de cada decisió és a la [comparació amb la v1](../dissenys/261227%20Comparació%20de%20l'esquema%20amb%20la%20v1.md).

**Marques:** ➕ ho hem afegit nosaltres, no era a l'esquema inicial. ✏️ ho ha de completar en Pere.

## La idea

Espígol segueix els doblers d'un ajut de punta a punta:

> **previsió** (què es vol comprar) → **ingrés** del soci, que avança els doblers → **factura** pagada → **ajut** concedit pel Consorci → **devolució** al soci

La **sol·licitud** de l'ajut es fa quan surt la convocatòria, encara que ja hi hagi ingressos i factures.

**L'exercici del 2027 es fa amb la v2 des del començament.** Cada lliurament s'obre als socis quan està fet i provat, sense una data fixada. L'única que ve de fora és la de la sol·licitud (lliurament 5). Al final de l'exercici, tot està fet, desplegat i provat.

## Com ho farem

- **Operació per operació, senceres.** Una operació està acabada quan té càlcul, informe en Markdown, ordre i pàgina web, i els socis ja la poden fer servir. Les que fan els socis tenen també interfície per WhatsApp.
- **Primer el que més aprofita als socis.** Si una part pot esperar sense aturar-los, espera.
- ➕ **Cada càlcul té una regla que s'ha de complir sempre.** L'ordinador inventa milers de casos i cerca el que la romp.
- ➕ **Cada càlcul que també fa la v1 es compara amb el 2025 i el 2026 abans de fer-lo servir de veres** (#9 i #10).
- ➕ **Cada lliurament el proven primer dos o tres socis**, i després s'obre a tots.
- **Tot el que canvia d'un any a l'altre és configurable:** límits, tipus de despesa, taules de repartiment, dades obligatòries i si l'IVA es torna.

## Qui fa què

| Rol | De què s'encarrega |
|---|---|
| Soci productor | Les seves previsions, ingressos, factures i fotos |
| Comú i secció | Les previsions comunes i les de la seva secció |
| **Tresorer** | La part dels doblers: verificar ingressos i factures, pagaments, reclamacions i devolucions |
| Administrador | Obrir i tancar l'any, els interruptors i la configuració. També pot fer de Tresorer |

- Un rol el pot tenir més d'una persona, i una persona pot tenir més d'un rol.
- **Ningú no verifica el que ha pujat ell mateix.** Si el Tresorer hi puja una factura seva, la mira l'administrador, i a l'inrevés.
- Cada ingrés i cada factura està **pendent**, **verificat** o **rebutjat**, amb el motiu. Quan n'arriba un, el Tresorer rep un avís; quan el verifica o el rebutja, el rep el soci.

## Lliuraments

### 0. Els fonaments

El mínim perquè un soci pugui entrar amb seguretat. Els socis encara no hi veuen res.

- ➕ **Demanar els permisos de WhatsApp,** amb un número nou només per al programa. És el primer que s'ha de fer, perquè depèn de Meta i no controlam quant tarda.
- ➕ **Compilar, provar i desplegar** amb poques ordres (#5).
- ➕ **Una operació petita que travessi totes les capes:** del càlcul a la base de dades, la web i el WhatsApp.
- **Socis i entrada:** cada soci productor hi entra amb un enllaç d'un sol ús, que rep per correu o per WhatsApp.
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

### 3. Finançament

Va abans que les factures: els socis posen els doblers abans que n'arribi cap.

| Qui | Què pot fer |
|---|---|
| **Soci** (web i WhatsApp) | Veure què ha de posar, què ha posat i què li falta. Pujar el justificant d'un ingrés, amb els CP i l'import de cada un. Rebre la reclamació de pagament |
| Administrador o Tresorer | Posar els saldos inicials, verificar els ingressos i enviar reclamacions |

**Regles:** deute = el que li toca − els ingressos verificats. Els imports dels CP sumen el total de l'ingrés.

### 4. Factures

| Qui | Què pot fer |
|---|---|
| **Soci** (web i WhatsApp) | Pujar la factura en PDF, amb els CP i, per a cada un, la base, l'IVA i el total. Veure si ja està verificada |
| Tresorer | Verificar-la i apuntar-ne els pagaments |

En verificar una factura, el Tresorer comprova que correspongui als CP, que els imports quadrin i que els socis hagin fet l'ingrés abans.

- **Si falta l'ingrés, s'avisa però no es bloca.** La factura hi entra marcada amb «falta l'ingrés», i el Tresorer decideix si la paga.
- **El total pot ser més baix que la base més l'IVA** si hi ha retenció d'IRPF. S'ha de poder indicar.
- **Per WhatsApp,** el soci envia el PDF i rep un enllaç per emplenar els imports.

**Regla:** les parts d'una factura no passen del seu total.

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
| Tresorer | Reclamar el que falta: factures, ingressos i fotos |
| Administrador o Tresorer | Comparar demanat, concedit i gastat, i preparar la justificació |

Totes les reclamacions surten d'una sola llista de «què et falta» per a cada soci.

### 7. Ajut concedit, devolucions i tancament

| Qui | Què pot fer |
|---|---|
| Administrador o Tresorer | Escriure l'import de cada grup i apuntar les devolucions |
| Administrador | Tancar el 2027 i obrir el 2028 |
| **Soci** (web i WhatsApp) | Veure quant li toca i quan se li ha tornat |

**Regles:** cap previsió no rep més del que ha gastat. Cada euro avançat acaba tornat o assumit pel soci. El saldo inicial d'un any és el saldo final de l'anterior, més els ajustos apuntats.

## Decidit

- **El fons de maniobra és un compte.** Hi entra la reserva, el que els socis no demanen i el que es cancel·la; en surt el que autoritza el Consell Rector.
- **Les taules de repartiment es poden canviar fins que es justifica l'ajut.** Es recalcula el deute de cada soci, encara que ja hagi pagat.
- **Els tipus de despesa, fins que se sol·licita.** L'ajut es demana agrupat per tipus, i canviar-los després voldria permís del Consorci.

## Què pot sortir malament

- **Si una operació no arriba a temps,** l'administrador la fa per al soci, o edita l'any en JSON. L'exercici no s'atura.
- **Si Meta tarda,** podem obrir només amb la web i afegir-hi el WhatsApp quan arribi, o esperar-lo. Es decidirà arribat el moment.
- **La v1 es queda per al 2025 i el 2026,** fins que aquests anys estiguin tancats. El 2027 només viu a la v2: mai el mateix any a dos llocs.

## Fora d'aquesta versió

Control agronòmic, crèdit extraordinari, registre d'hores, albarans d'oli i ponderació de les despeses de secció.

## ✏️ Per completar

1. **Quins dos o tres socis** ho provarien primer? *No n'escriguem els noms aquí: el repositori és públic.*
2. **Què hi falta?** Escriu aquí el que hi trobis a faltar: …
