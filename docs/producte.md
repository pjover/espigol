# Producte: què fa Espígol

Què ha de fer la versió 2 i amb quines regles, tal com està decidit avui. Com està fet per dins és a [arquitectura.md](arquitectura.md).

## La idea

Espígol segueix els doblers dels ajuts anuals de la Cooperativa d'Estellencs, de punta a punta:

> **previsió** (què es vol comprar) → **ingrés** del soci, que avança els doblers → **factura** pagada → **ajut** concedit pel Consorci → **devolució** al soci

La **sol·licitud** de l'ajut es fa quan surt la convocatòria, encara que ja hi hagi ingressos i factures.

L'exercici del 2027 es fa amb la v2 des del començament. La v1 es queda per al 2025 i el 2026.

La v2 és bona quan, amb les dades del 2025 i del 2026, dona els mateixos números que la v1. Els imports aprovats hi entren com a dada; el que es compara és tot el que se'n calcula: l'ajut de cada previsió, les devolucions i els saldos. Per comparar-ho, les opcions de l'any es posen iguals que a la v1.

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
| Finca | Un terreny d'un soci. Les seves dades fan falta per als documents del Consorci |
| Taxonomia | La classificació de les despeses: tipus i subtipus, diferents cada any |
| Taula de repartiment | Quin tant per cent paga cada soci d'una despesa. Sempre suma 100 |
| Consorci | Qui dona l'ajut |
| CR | El Consell Rector de la cooperativa. El que decideix, ho apunta l'administrador |
| Fons de maniobra | Reserva per a imprevists. Redueix el que queda per als socis |
| Ingrés | Els doblers que un soci avança a la cooperativa per a les seves previsions |
| Canvi de doblers | Crear, canviar, verificar o anul·lar qualsevol import: previsions, ingressos, factures, pagaments o ajut |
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
| `AJUT_SOLICITAT` | S'ha presentat la sol·licitud al Consorci |
| `AJUT_PRE_CONCEDIT` | El Consorci ha dit quins imports autoritza |
| `AJUT_JUSTIFICAT` | S'han presentat les factures i les fotos al Consorci |
| `AJUT_CONCEDIT` | El Consorci ha concedit i pagat l'ajut |
| `AJUT_TORNAT` | La cooperativa ha tornat els doblers als socis |

1. Els cinc `AJUT_…` s'encenen en ordre i es queden encesos. Només l'administrador els pot apagar, a mà i començant pel darrer.
2. Amb `AJUT_SOLICITAT` encès, `PREVISIONS_CR`, `ALTA_PREVISIONS_SOCIS` i `EDICIO_PREVISIO_SOCIS` han d'estar apagats.
3. Es poden afegir factures i fotos fins que s'encén `AJUT_JUSTIFICAT`.

### Repartiment
- Totes les previsions tenen taula de repartiment, també les d'un sol soci (ell hi té el 100 %).
- Cada soci té dos màxims, un per a despesa corrent i un per a inversió. Val a partir del 2027:

  > màxim per soci = (límit de l'any − previsions comunes i de secció − reserva inicial del fons) ÷ socis productors a principis d'any

  Es calcula dues vegades, una per a cada classe de despesa.

- D'una despesa compartida, a cada soci li compta només la seva part.
- El que un soci no demana va al fons de maniobra.
- Abans de sol·licitar l'ajut hi pot haver una **segona volta**: els socis proposen despeses a compte del fons, i el CR n'autoritza l'import sencer, una part o res. Fins que no ho autoritza, la proposta no compta per a res. El que autoritza se suma al màxim d'aquell soci.
- El fons és un compte: hi entra la reserva, el que els socis no demanen i el que es cancel·la; en surt el que autoritza el CR.
- Les taules de repartiment es poden canviar fins que es justifica l'ajut, i es recalcula el deute de cada soci. Els tipus de despesa, només fins que se sol·licita.
- Els imports aprovats del 2025 i del 2026 es porten de la v1 com a dada; no es tornen a calcular.

### Ingressos i factures
- El soci hi puja el justificant de l'ingrés, amb els CP i l'import de cada un. El deute d'un soci és el que li toca menys els seus ingressos verificats.
- De cada factura hi puja el PDF, els CP i, per a cada un, la base, l'IVA i el total. El total pot ser més baix que la suma si hi ha retenció d'IRPF. El que es considera **gastat és la base més l'IVA**, com a la v1; el total només diu què s'ha de pagar al proveïdor.
- Cada ingrés i cada factura està **pendent**, **verificat** o **rebutjat**, amb el motiu. El Tresorer rep un avís quan n'arriba un, i el soci, quan es resol.
- **Ningú no verifica el que ha pujat ell mateix.** El que hi puja el Tresorer ho mira l'administrador, i a l'inrevés.
- Si falta l'ingrés previ, la factura hi entra amb un avís, i el Tresorer decideix si la paga.
- Les reclamacions d'ingressos, factures i fotos surten d'una sola llista de «què et falta» per a cada soci.

### Ajut i devolucions
- El Consorci concedeix per grups de previsions. S'escriu l'import del grup i el programa calcula el de cada previsió: compta el més petit entre el concedit i el gastat del grup, i es reparteix segons el que ha gastat cada una.
- El saldo inicial de cada soci, a favor o en contra, el calcula el programa a partir de l'any anterior. L'administrador o el Tresorer el confirma o el corregeix.
- Cap previsió no rep més del que ha gastat. Cada euro avançat acaba tornat al soci o assumit per ell.

## Encara per decidir

Casos de doblers que les regles d'ara no resolen. Tots duen una proposta.

| | Cas | Proposta |
|---|---|---|
| 1 | Un soci cancel·la una previsió. Aquells doblers tornen al seu marge o van al fons? Ara, a tots dos llocs: es podrien gastar dues vegades | Mentre dura la primera volta, tornen al seu marge. Quan es tanca, el que no s'ha demanat passa al fons. Després, tot el que es cancel·la va al fons |
| 2 | Hi ha un fons o dos? | Dos, un per a corrent i un per a inversió. Si no, un sobrant d'inversió faria passar el límit de corrent |
| 3 | S'afegeix una despesa comuna quan els socis ja han demanat, i el màxim baixa | El màxim queda fix quan s'encén `ALTA_PREVISIONS_SOCIS`. Les despeses comunes noves surten del fons |
| 4 | Què compta per al màxim? | Només les previsions de soci que van a l'ajut, per la base sense IVA |
| 5 | Quant «li toca» pagar a un soci? | La seva part de cada previsió confirmada, amb IVA. Quan arriba la factura verificada, la seva part de la factura. S'hi suma o s'hi resta el saldo inicial |
| 6 | Es paga una factura i el soci no ha fet l'ingrés. Quan arriba l'ajut, se li torna o es descompta del que deu? | Primer es descompta del que deu, i se li torna el que sobri |
| 7 | El 2027 comença quan l'ajut del 2026 encara no se sap | El saldo inicial es posa provisional. Quan se sap l'ajut, la diferència s'apunta com un ajust amb data |
| 8 | Una sola persona és administrador i Tresorer, i puja una factura seva | Hi ha d'haver almenys dues persones entre els dos rols |
| 9 | El Consorci paga més que el que s'ha gastat | Surt en una línia a part, «ajut sense destinar», i no es reparteix |
| 10 | Es pot justificar amb factures pendents de verificar? | No |

## Fora d'aquesta versió

Control agronòmic, crèdit extraordinari, registre d'hores, albarans d'oli i ponderació de les despeses de secció.

## D'on surt

- El [pla (#8)](https://github.com/pjover/espigol/issues/8): en quin ordre es farà.
- [Comparació de l'esquema amb la v1](dissenys/261227%20Comparació%20de%20l'esquema%20amb%20la%20v1.md): el perquè de cada decisió, les regles de càlcul de la v1 i què demana el BOIB.
