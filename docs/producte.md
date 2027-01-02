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
| Soci productor | Les seves previsions, ingressos, factures i fotos |
| Comú i secció | Les previsions comunes i les de la seva secció |
| Tresorer | La part dels doblers: verificar ingressos i factures, pagaments, reclamacions i devolucions |
| Administrador | Obrir i tancar l'any, els interruptors, la configuració i les fitxes dels socis. També pot fer de Tresorer |

- **Hi entren els socis productors i els altres socis que tenguin algun rol.** Un Tresorer o un administrador no ha de ser productor per força. La resta de socis no hi entra.
- Un rol el pot tenir més d'una persona, i una persona pot tenir més d'un rol.
- **Per fer servir Espígol cal tenir WhatsApp,** amb un mòbil que no comparteixi cap altre soci. És per on s'hi entra, i sense no s'hi pot entrar. Un cop a dins, els socis ho poden fer tot per la **web** o pel **WhatsApp**.
- **És el soci qui escriu primer.** Si el programa no entén el que li diu, li contesta amb la llista del que pot demanar. Al principi, només «entrar».

### Entrar

1. El soci escriu «entrar» al WhatsApp d'Espígol i rep un enllaç d'un sol ús. La sessió dura 7 dies.
2. **El primer cop,** abans de l'enllaç ha d'escriure al xat un codi que li arriba per correu. Després repassa les seves dades, les corregeix i les confirma. Es repeteix si canvia de mòbil o torna després d'una baixa.
3. Qui amaga el número al WhatsApp l'ha de mostrar el primer cop.
4. **Porta d'emergència:** si el WhatsApp falla, l'administrador fa un enllaç des de la terminal.

### La fitxa del soci

- **El tipus no és un rol.** Un soci és productor, patrocinador o col·laborador, i a més pot tenir rols.
- **El soci** pot canviar el seu nom, llinatges, àlies, NIF i correu. Si es canvia el NIF, l'administrador en rep un avís.
- **Només l'administrador** pot canviar el mòbil, el tipus, els rols, l'alta, l'aportació i la baixa.
- El mòbil, el NIF i l'àlies no es poden repetir.
- Un soci no s'esborra: es dona de baixa, i val a l'instant.

### Qui veu les dades personals

| Qui | Què veu dels altres |
|---|---|
| Soci, comú i secció | L'àlies |
| Tresorer | Tota la fitxa, però no la pot canviar |
| Administrador | Tota la fitxa |
| Agents | L'àlies |

### El registre de canvis

- Diu qui ha canviat què, quan i per on, amb **el que hi havia abans i el que hi ha ara**.
- El veuen l'administrador i el Tresorer, sencer. Els agents, no.
- Al cap de 12 mesos s'hi esborren els valors del NIF, del mòbil i del correu. La línia hi queda. Dins les còpies de seguretat, normalment poden durar fins a uns 24 mesos.

### Les còpies de seguretat

- Se'n fa una cada dia, tancada amb una clau. **La màquina la pot tancar, però no la pot obrir.** La clau que obre la té en Pere, i n'hi ha una d'impresa dins un sobre tancat a la cooperativa, amb instruccions.
- Es conserven les 7 darreres diàries, 4 setmanals i 12 mensuals.
- **Recuperar no ha de molestar els socis.** Si només s'ha espanyat una part, es tria què es desfà. Si s'ha perdut tot, es tanquen les sessions i es conserven els WhatsApp comprovats.
- **Cada dia en surt una de la màquina.** Qui se l'enduu li ho diu, i així se sap quina és la darrera que és fora.
- L'administrador veu un avís si fa més de 36 hores que no se'n fa cap, si fa més de 72 hores que no en surt cap, si hi falten dades, o si toca assajar-ne una.
- **Cada 6 mesos s'assaja** que una còpia de fora de la màquina s'obre. No hi poden entrar dades de veres fins que s'hagi fet el primer assaig.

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
4. `AJUT_JUSTIFICAT` no es pot encendre si queden factures per verificar, o pagades sense el justificant de la transferència.

### Repartiment
- Totes les previsions tenen taula de repartiment, també les d'un sol soci (ell hi té el 100 %).
- Cada soci té dos màxims, un per a despesa corrent i un per a inversió. Val a partir del 2027:

  > màxim per soci = (límit de l'any − previsions comunes i de secció − reserva inicial del fons) ÷ socis productors a principis d'any

  Es calcula dues vegades, una per a cada classe de despesa.

- Per al màxim només compten les previsions de soci que van a l'ajut, per la **base, sense IVA**. D'una despesa compartida, a cada soci li compta només la seva part.
- **El màxim queda fix quan s'encén `ALTA_PREVISIONS_SOCIS`.** Les despeses comunes que surten després es paguen del fons de maniobra, i no baixen el màxim de ningú.
- Abans de sol·licitar l'ajut hi pot haver una **segona volta**: els socis proposen despeses a compte del fons, i el CR n'autoritza l'import sencer, una part o res. Fins que no ho autoritza, la proposta no compta per a res. El que autoritza se suma al màxim d'aquell soci.
- **Hi ha dos fons de maniobra,** un per a corrent i un per a inversió. Cada un és un compte que no pot quedar en negatiu:
  - Mentre dura la primera volta, el que un soci cancel·la torna al seu marge.
  - Quan es tanca, el que els socis no han demanat passa al fons. Des de llavors, tot el que es cancel·la també hi va.
  - En surten les despeses comunes noves i el que el CR autoritza a la segona volta.
- Les taules de repartiment es poden canviar fins que es justifica l'ajut, i es recalcula el deute de cada soci. Els tipus de despesa, només fins que se sol·licita.
- Els imports aprovats del 2025 i del 2026 es porten de la v1 com a dada; no es tornen a calcular.

### Ingressos i factures
- El soci hi puja el justificant de l'ingrés, amb els CP i l'import de cada un.
- **Deute d'un soci** = la seva part de cada previsió confirmada, amb IVA − els seus ingressos verificats ± el saldo inicial.
  - Quan la factura està verificada, compta **la factura** en lloc de la previsió. Si els preus han pujat i és més cara, el soci paga la diferència.
  - Si es paga una factura i el soci no ha fet l'ingrés, l'ajut descompta primer el que deu. Se li torna el que sobri.
- De cada factura hi puja el PDF, els CP i, per a cada un, la base, l'IVA i el total. El total pot ser més baix que la suma si hi ha retenció d'IRPF. El que es considera **gastat és la base més l'IVA**, com a la v1; el total només diu què s'ha de pagar al proveïdor.
- Cada ingrés i cada factura està **pendent**, **verificat** o **rebutjat**, amb el motiu. El Tresorer rep un avís quan n'arriba un, i el soci, quan es resol.
- **Ningú no verifica el que ha pujat ell mateix.** El que hi puja el Tresorer ho mira l'administrador, i a l'inrevés. Per això, entre els dos rols hi ha d'haver almenys dues persones.
- Cada factura es paga per **transferència bancària**, i se'n desa el justificant. El Consorci només paga el que es justifica amb la factura i la transferència.
- Si falta l'ingrés previ, la factura hi entra amb un avís, i el Tresorer decideix si la paga.
- Les reclamacions d'ingressos, factures i fotos surten d'una sola llista de «què et falta» per a cada soci.

### Ajut i devolucions
- El Consorci concedeix per grups de previsions. S'escriu l'import del grup i el programa calcula el de cada previsió: compta el més petit entre el concedit i el gastat del grup, i es reparteix segons el que ha gastat cada una.
- El saldo inicial de cada soci, a favor o en contra, el calcula el programa a partir de l'any anterior. L'administrador o el Tresorer el confirma o el corregeix. Si l'ajut de l'any anterior encara no se sap, el saldo és provisional, i després la diferència s'apunta com un ajust amb data.
- Cap previsió no rep més del que ha gastat. Si s'escriu un import concedit més alt que el gastat, el programa avisa: ha de ser un error. Cada euro avançat acaba tornat al soci o assumit per ell.

## Fora d'aquesta versió

Control agronòmic, crèdit extraordinari, registre d'hores, albarans d'oli i ponderació de les despeses de secció.

## D'on surt

- [Socis i entrada](dissenys/270102%20Socis%20i%20entrada.md): el perquè de cada regla per entrar i de les dades personals.
- El [pla](dissenys/261227%20Pla%20de%20la%20versió%202.md): en quin ordre es farà.
- [Comparació de l'esquema amb la v1](dissenys/261227%20Comparació%20de%20l'esquema%20amb%20la%20v1.md): el perquè de cada decisió, les regles de càlcul de la v1 i què demana el BOIB.
