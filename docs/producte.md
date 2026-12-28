# Producte: què fa Espígol

Què ha de fer la versió 2 i amb quines regles, tal com està decidit avui. Com està fet per dins és a [arquitectura.md](arquitectura.md).

## La idea

Espígol segueix els doblers dels ajuts anuals de la Cooperativa d'Estellencs, de punta a punta:

> **previsió** (què es vol comprar) → **ingrés** del soci, que avança els doblers → **factura** pagada → **ajut** concedit pel Consorci → **devolució** al soci

La **sol·licitud** de l'ajut es fa quan surt la convocatòria, encara que ja hi hagi ingressos i factures.

L'exercici del 2027 es fa amb la v2 des del començament. La v1 es queda per al 2025 i el 2026.

La v2 és bona quan, amb les dades del 2025 i del 2026, dona els mateixos números que la v1. Per comparar-les, les opcions de l'any es posen iguals que a la v1.

## Qui fa què

| Rol | De què s'encarrega |
|---|---|
| Soci productor | Les seves previsions, ingressos, factures i fotos. Els altres tipus de soci no hi entren |
| Comú i secció | Les previsions comunes i les de la seva secció |
| Tresorer | La part dels doblers: verificar ingressos i factures, pagaments, reclamacions i devolucions |
| Administrador | Obrir i tancar l'any, els interruptors i la configuració. També pot fer de Tresorer |

- Un rol el pot tenir més d'una persona, i una persona pot tenir més d'un rol.
- Els socis ho poden fer tot per la **web** o per **WhatsApp**. Qui no vulgui WhatsApp ho ha de poder fer tot per la web.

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
| Ingrés | Els doblers que un soci avança a la cooperativa per a les seves previsions |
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
- El fons és un compte: hi entra la reserva, el que els socis no demanen i el que es cancel·la; en surt el que autoritza el CR.
- Les taules de repartiment es poden canviar fins que es justifica l'ajut, i es recalcula el deute de cada soci. Els tipus de despesa, només fins que se sol·licita.
- Els imports aprovats del 2025 i del 2026 es porten de la v1 com a dada; no es tornen a calcular.

### Ingressos i factures
- El soci hi puja el justificant de l'ingrés, amb els CP i l'import de cada un. El deute d'un soci és el que li toca menys els seus ingressos verificats.
- De cada factura hi puja el PDF, els CP i, per a cada un, la base, l'IVA i el total. El total pot ser més baix que la suma si hi ha retenció d'IRPF.
- Cada ingrés i cada factura està **pendent**, **verificat** o **rebutjat**, amb el motiu. El Tresorer rep un avís quan n'arriba un, i el soci, quan es resol.
- **Ningú no verifica el que ha pujat ell mateix.** El que hi puja el Tresorer ho mira l'administrador, i a l'inrevés.
- Si falta l'ingrés previ, la factura hi entra amb un avís, i el Tresorer decideix si la paga.
- Les reclamacions d'ingressos, factures i fotos surten d'una sola llista de «què et falta» per a cada soci.

### Ajut i devolucions
- El Consorci concedeix per grups de previsions. S'escriu l'import del grup i el programa calcula el de cada previsió.
- El saldo inicial de cada soci, a favor o en contra, el calcula el programa a partir de l'any anterior. L'administrador el confirma o el corregeix.
- Cap previsió no rep més del que ha gastat. Cada euro avançat acaba tornat al soci o assumit per ell.

## Fora d'aquesta versió

Control agronòmic, crèdit extraordinari, registre d'hores, albarans d'oli i ponderació de les despeses de secció.

## D'on surt

- El [pla (#8)](https://github.com/pjover/espigol/issues/8): en quin ordre es farà.
- [Comparació de l'esquema amb la v1](dissenys/261227%20Comparació%20de%20l'esquema%20amb%20la%20v1.md): el perquè de cada decisió, les regles de càlcul de la v1 i què demana el BOIB.
