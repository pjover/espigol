# Producte: què fa Espígol

Què ha de fer la versió 2 i amb quines regles, tal com està decidit avui. Com està fet per dins és a [arquitectura.md](arquitectura.md).

## La idea

Espígol segueix els doblers dels ajuts anuals de la Cooperativa d'Estellencs, de punta a punta:

> **previsió** (què es vol comprar) → **sol·licitud** al Consorci, que dona l'ajut → **factura** pagada → **ajut** concedit → **devolució** al soci que havia avançat els doblers

La v2 és bona quan, amb les dades del 2025 i del 2026, dona els mateixos números que la v1. Per comparar-les, les opcions de l'any es posen iguals que a la v1.

## Qui el fa servir

| Qui | Què hi fa |
|---|---|
| Administrador | Obre l'any, mou els interruptors, corregeix i revisa les factures |
| Rol comú i rol de secció | Fan les previsions comunes i les de la seva secció |
| Socis productors | Entren amb el seu usuari, fan previsions i hi pugen factures i fotos. Els altres tipus de soci no hi entren |

## Paraules

| Paraula | Què vol dir |
|---|---|
| Previsió | Una despesa que es vol fer durant l'any |
| CP | Codi de Previsió. `CP`, l'any i un número: `CP27001` |
| Àmbit | De qui és la despesa: de tota la cooperativa (comuna), d'una secció o d'un soci |
| Taxonomia | La classificació de les despeses: tipus i subtipus, diferents cada any |
| Taula de repartiment | Quin tant per cent paga cada soci d'una despesa. Sempre suma 100 |
| Consorci | Qui dona l'ajut |
| CR | El Consell Rector de la cooperativa |
| Fons de maniobra | Reserva per a imprevists. Redueix el que queda per als socis |
| Import concedit | El que el Consorci ha concedit i pagat a la cooperativa |
| Import tornat | El que la cooperativa torna al soci |
| BOIB | El butlletí on es publica cada any la convocatòria, amb les normes de l'ajut |

## Mòduls

Usuaris · Previsions · Finançament · Ajuts · Control agronòmic. D'aquest darrer només en queda el nom: per ara no s'hi fa res.

## Regles

### Tot el que canvia cada any és configurable
Límits, taxonomia, taules de repartiment, dades obligatòries i si l'IVA es torna als socis o no.

### Interruptors de l'any
L'any no té estats: es governa amb interruptors, i el programa prohibeix les combinacions absurdes.

| Interruptor | Encès vol dir |
|---|---|
| `PREVISIONS_CR` | Es prepara l'any i es fan les previsions comunes i de secció |
| `ALTA_PREVISIONS_SOCIS` | Els socis poden crear previsions |
| `EDICIO_PREVISIO_SOCIS` | Els socis poden modificar, confirmar o cancel·lar les seves |
| `AJUT_SOLICITAT`, `AJUT_PRE_CONCEDIT`, `AJUT_JUSTIFICAT`, `AJUT_CONCEDIT`, `AJUT_TORNAT` | L'ajut ha arribat a aquest pas |

1. Els cinc `AJUT_…` s'encenen en ordre i es queden encesos. Només l'administrador els pot apagar, a mà i començant pel darrer.
2. Amb `AJUT_SOLICITAT` encès, els tres primers han d'estar apagats.
3. Es poden afegir factures i fotos fins que s'encén `AJUT_JUSTIFICAT`.

### Repartiment
- Totes les previsions tenen taula de repartiment, també les d'un sol soci (ell hi té el 100 %).
- Cada soci té dos màxims, un per a despesa corrent i un per a inversió. Val a partir del 2027:

  > màxim per soci = (límit de l'any − previsions comunes i de secció − fons de maniobra) ÷ socis productors a principis d'any

- D'una despesa compartida, a cada soci li compta només la seva part.
- El que un soci no demana va al fons de maniobra.
- Abans de sol·licitar l'ajut hi pot haver una **segona volta**: els socis proposen despeses a compte del fons, i el CR n'autoritza l'import sencer, una part o res.
- Els imports aprovats del 2025 i del 2026 es porten de la v1 com a dada; no es tornen a calcular.

### Ajut i devolucions
- El Consorci concedeix per grups de previsions. S'escriu l'import del grup i el programa calcula el de cada previsió.
- El saldo inicial de cada soci, a favor o en contra, el calcula el programa a partir de l'any anterior. L'administrador el confirma o el corregeix.
- Algú revisa les factures que introdueixen els socis.

## Fora d'aquesta versió

Control agronòmic, crèdit extraordinari, registre d'hores, albarans d'oli i ponderació de les despeses de secció.

## Encara per decidir

Es parla a la [PR #15](https://github.com/pjover/espigol/pull/15): l'ordre de les funcions, si el fons de maniobra funciona com un compte, i fins quan es poden canviar la taxonomia i les taules de repartiment.

## D'on surt

[Comparació de l'esquema amb la v1](dissenys/261227%20Comparació%20de%20l'esquema%20amb%20la%20v1.md): el perquè de cada decisió, les regles de càlcul de la v1 i què demana el BOIB.
