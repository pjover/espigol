# Socis i entrada

Com sap Espígol qui és cadascú, com s'hi entra pel WhatsApp i com es guarden les dades personals. És el disseny del tiquet [#25](https://github.com/pjover/espigol/issues/25).

**Estat:** esborrany, revisat per lectors nous. En Pere n'ha decidit les regles. En escriure'l s'hi han afegit coses que encara ha d'aprovar: són a [«Afegit en escriure-ho»](#afegit-en-escriure-ho).

## El problema

Espígol porta els doblers dels ajuts d'una cooperativa de poques desenes de socis. Ara la web només s'obre en el mateix ordinador, i qui l'engega hi fa d'administrador. Abans d'obrir-la als socis, el programa ha de saber qui és cadascú i ensenyar-li només el que li toca.

## En poques paraules

1. El soci escriu «entrar» al WhatsApp d'Espígol i rep un enllaç que el deixa entrar a la web.
2. El primer cop, abans de l'enllaç, ha d'escriure al xat un codi que li arriba per correu.
3. L'administrador fa les fitxes i diu quins rols té cadascú. El soci pot corregir les seves dades.
4. Les dades personals surten tapades sempre, si el programa no demana expressament el contrari.
5. Tot es pot construir i provar sense esperar Meta, amb missatges de mentida.

**No hi entra:** les seccions i el seu rol, les finques i els contractes de lloguer, els avisos que surten de nosaltres (com una reclamació), portar les dades de l'Espígol antic (#9), el desplegament (#27) i la connexió amb Meta i el correu de veres (#28).

## Paraules

| Paraula | Què vol dir |
|---|---|
| Fitxa | Les dades d'un soci |
| Àlies | El nom curt amb què es coneix un soci. No es repeteix |
| Rol | Què pot fer algú. Comú: les previsions de tota la cooperativa. Secció: les d'una secció. Tresorer: els doblers. Administrador: obrir anys i dur les fitxes |
| Meta | L'empresa de WhatsApp |
| Registre de canvis | La llista de qui ha canviat què, i quan |
| Catàleg | La llista de tot el que es pot demanar al programa. Mira els permisos i apunta els canvis |
| Agent | Un programa d'intel·ligència artificial que fa servir Espígol |
| Identificador de WhatsApp | Un codi que Meta posa a cada persona i que ens envia amb cada missatge. Només canvia si la persona canvia de número |
| Sessió | El temps que la web recorda qui ets |
| Empremta | Un resum d'un text que permet comprovar-lo sense guardar-lo |
| Terminal | La finestra de l'ordinador on s'escriuen ordres al programa |
| Porta d'emergència | Un enllaç que fa l'administrador des de la terminal quan el WhatsApp no va |

## Qui hi pot entrar

Per entrar fan falta dues coses: no estar de baixa, **i** ser soci productor o tenir algun rol. Es calcula cada vegada a partir de la fitxa. Per això, una baixa o un rol que es lleva valen a la pàgina següent, encara que la sessió sigui oberta.

«Productor» és un **tipus** de soci (productor, patrocinador o col·laborador), i no un rol. El rol de secció va lligat a una o més seccions, i es farà amb les previsions: fins llavors no serveix de res.

## Entrar

### Cada dia

```mermaid
sequenceDiagram
  participant S as Soci
  participant W as WhatsApp d'Espígol
  participant P as Pàgina web
  S->>W: entrar
  W->>S: enllaç d'un sol ús
  S->>P: obre l'enllaç i pitja «Entra com a» i el seu àlies
  P->>S: sessió de 7 dies
```

### El primer cop

Es fa quan el soci encara no ha comprovat el seu WhatsApp, i es repeteix si l'administrador li canvia el mòbil si arriba un identificador nou o si torna després d'una baixa. Comprova que qui té el WhatsApp també té el correu de la fitxa.

1. L'administrador fa la fitxa, amb el mòbil i el correu, i diu al soci que escrigui «entrar».
2. El programa cerca la fitxa pel telèfon del missatge. Si el missatge no duu telèfon, demana al soci que mostri el seu número i torni a escriure «entrar». Després el pot tornar a amagar.
3. Envia un codi de sis xifres al correu de la fitxa.
4. El soci escriu el codi al mateix xat. El programa desa el seu identificador de WhatsApp a la fitxa i li envia l'enllaç.
5. El soci entra, mira les seves dades, les corregeix i les confirma. Fins que no ho fa, la web no li ensenya cap altra pàgina, també si ha entrat per la porta d'emergència. Ho fa cada vegada que repeteix el primer cop.

**Per què el telèfon pot faltar:** si algú es posa un nom d'usuari al WhatsApp, el seu número queda amagat i [Meta només ens envia l'identificador](https://developers.facebook.com/documentation/business-messaging/whatsapp/business-scoped-user-ids/).

**Exemple:** l'administrador apunta dos socis i, per error, posa a cada un el mòbil de l'altre. El primer escriu «entrar», però el codi arriba al correu del segon. No hi entra ningú. Si tots dos tenen el mateix correu, això no ho atura, i només els avisa l'àlies del botó.

### Com es reconeix qui escriu

Quan algú escriu «entrar»:

| Què arriba | Què fa el programa |
|---|---|
| Un identificador que ja és a una fitxa | És aquell soci |
| Un identificador nou, amb el telèfon d'una fitxa | Fa el primer cop, també si la fitxa ja tenia un altre identificador |
| Un identificador nou, sense telèfon | Demana que mostri el número |
| Un identificador nou, amb un telèfon que no és a cap fitxa | Diu que no pot entrar |

La segona fila protegeix d'un cas concret: un soci deixa el seu número i l'operadora el dona a una altra persona. El telèfon és el mateix, però l'identificador no.

Meta [envia l'identificador a tots els missatges i el canvia quan algú canvia de número](https://developers.facebook.com/documentation/business-messaging/whatsapp/business-scoped-user-ids/). Per això, quan un soci canvia de número, l'administrador li ha de canviar el mòbil a la fitxa, i després el soci repeteix el primer cop.

### Què contesta el xat

El programa mira el text per aquest ordre:

1. Si diu «entrar», comença. Les majúscules, els espais, les cometes i el punt final no compten.
2. Si són sis xifres, és un codi.
3. Si no és res d'això, no l'entén.

| Moment | Text |
|---|---|
| No l'entén | «Soc el programa de la cooperativa i no t'he entès. Per entrar a la web, escriu: entrar» |
| No pot entrar, sigui soci o no | «Amb aquest telèfon no es pot entrar. Si creus que és un error, parla amb la cooperativa.» |
| El missatge no duu telèfon | «El teu número està amagat. Per al primer cop, mostra'l al WhatsApp i torna a escriure: entrar» |
| Primer cop | «T'hem enviat un codi al correu. Escriu-lo aquí. Si no t'arriba, mira el correu brossa.» |
| La fitxa no té correu | «Ens falta el teu correu. Parla amb la cooperativa.» |
| El correu no s'ha pogut enviar | «Ara no podem enviar el correu. D'aquí a una estona, torna a escriure: entrar» |
| Codi equivocat, i queden intents | «Aquest codi no és correcte. Torna'l a escriure.» |
| Codi caducat o sense intents | «Aquest codi ja no val. Per tenir-ne un de nou, escriu: entrar» |
| Massa codis | «Has demanat massa codis. D'aquí a una hora, torna a escriure: entrar» |
| Enllaç | «Pitja aquí per entrar. Només serveix una vegada, i has d'entrar abans de 15 minuts. No l'enviïs a ningú.» |

El correu del codi diu: «Escriu-lo només al WhatsApp d'Espígol. No el diguis a cap persona, ni que sigui de la cooperativa».

### Límits

| Cosa | Límit |
|---|---|
| Codi | 10 minuts i cinc intents. Un de nou anul·la l'anterior del mateix WhatsApp |
| Codis que pot demanar un mateix WhatsApp | Tres cada hora |
| Enllaç | 15 minuts i un sol ús. Un de nou anul·la l'anterior |
| Sessió | 7 dies des que s'hi entra |

Si un codi o un enllaç ja no val, se'n demana un altre. Només s'ha d'esperar quan s'han demanat massa codis. Els límits són de qui escriu, i no de la fitxa: un desconegut només es gasta els seus.

### L'enllaç

Obrir-lo només mostra un botó, «Entra com a» i l'àlies del soci. L'enllaç no es gasta quan s'obre, sinó quan es pitja el botó. Si l'àlies no és el seu, qui l'ha obert sap que la fitxa està malament abans de veure cap dada. Alguns programes de correu i de xat obren els enllaços tots sols per mirar-los, i sense el botó el gastarien ells.

Si ja no val, perquè ha caducat, s'ha gastat o n'hi ha un de més nou, la pàgina diu: «Aquest enllaç ja no val. Per tenir-ne un de nou, escriu *entrar* al WhatsApp d'Espígol».

### La porta d'emergència

`espigol acces enllac --soci 7 --persona 1` escriu un enllaç per a aquell soci, amb el seu àlies al costat per veure que no t'has equivocat de número. Serveix si Meta falla, si algú perd el mòbil, per entrar el primer dia i per provar la web.

- Només és a la terminal. Qui hi té accés ja pot tocar totes les dades, i no hi guanya cap poder.
- Al registre hi queda qui l'ha fet, per a qui i quan.
- El soci ha de poder entrar: no serveix per a qui està de baixa, ni per a qui no és productor ni té cap rol.
- No comprova el WhatsApp: el soci haurà de fer el primer cop igualment.

### Quan es tanca la sessió

- Amb el botó «Surt», que és a la pàgina d'inici i a la de les seves dades. Per tant, també hi és mentre no s'han confirmat les dades.
- Quan es desfà l'enllaç entre el soci i el seu WhatsApp. Passa en tres casos: l'administrador li canvia el mòbil, el dona de baixa, o arriba un identificador nou i se'n comprova el codi. En tots tres s'esborren l'identificador vell, els codis, els enllaços i la confirmació de les dades, i es tanquen totes les sessions.

L'administrador veu a la fitxa «WhatsApp comprovat: sí» o «no», però no l'identificador. Per desfer un enllaç equivocat, buida el mòbil, repassa també el correu i torna a escriure el mòbil bo.

**Si algú perd el mòbil o l'hi roben,** s'ha de fer per aquest ordre:

1. L'administrador buida el mòbil de la fitxa. Això treu de la web qui el tengui.
2. Si el soci ha d'entrar de pressa, li fa un enllaç d'emergència.
3. Torna a escriure el mòbil quan el soci ja ha recuperat el número i ha canviat la contrasenya del correu. Si ho fes abans, qui té el telèfon podria llegir el codi i tornar a entrar.

## L'entrada va abans del catàleg

Hi ha una norma: per la web, la terminal, els agents o el WhatsApp, tot el que es demana passa pel catàleg. Comprovar qui és algú n'és una **excepció**, aprovada per en Pere:

> Comprovar qui és algú es fa abans del catàleg, en una peça a part. Aquesta peça només pot dir qui és algú, i donar o tancar una sessió.

Per fer-ho, toca això i res més:

- **Llegeix** de la fitxa el que fa falta per reconèixer algú i saber si pot entrar: número, àlies, mòbil, correu, identificador, tipus, rols, baixa i si ha confirmat les dades. També serveix per saber qui és el soci que s'ha escrit a la terminal.
- **Escriu** codis, enllaços, sessions i l'identificador del soci.
- **Apunta** al registre els enllaços d'emergència i els identificadors nous.

El que hi ha al catàleg també ho poden demanar els agents. Si fer un enllaç hi fos, un agent podria entrar com si fos un soci. Un cop a dins, tot passa pel catàleg, també canviar fitxes, rols i mòbils.

## La fitxa

| Dada | Obligatòria | Qui la pot canviar |
|---|---|---|
| Número de soci | Sí | Ningú: el posa el programa |
| Nom i llinatges | Sí | El soci i l'administrador |
| Àlies | Sí. No es repeteix ni pot ser només xifres | El soci i l'administrador |
| NIF | No. Si hi és, no es repeteix i la lletra ha de ser bona | El soci i l'administrador |
| Correu | No, però sense correu no es pot fer el primer cop | El soci i l'administrador |
| Mòbil | No. Si hi és, no es repeteix | L'administrador |
| Tipus i rols | El tipus, sí | L'administrador |
| Data d'alta, aportació i baixa | La data d'alta, sí | L'administrador |

- **Un soci no s'esborra:** es dona de baixa, i es pot tornar a donar d'alta. La baixa val de seguida, encara que la data sigui futura: la data només informa.
- **La primera fitxa** es fa des de la terminal, i surt amb el rol d'administrador.
- **Si dues persones canvien la mateixa fitxa a la vegada,** la segona rep un avís i no trepitja el que ha fet la primera.
- **Si un soci es canvia el NIF,** val de seguida i l'administrador en veu l'avís a la seva pàgina d'inici durant 30 dies. Per fer l'avís, el programa mira el registre de canvis; a la fitxa no s'hi apunta res.
- **Si un soci es canvia el correu,** val de seguida. Si s'equivoca, el torna a canviar ell o l'administrador.
- **Per canviar dos mòbils entre ells,** se'n buida un primer.
- **Mòbils i correus es comparen nets:** sense espais, amb el prefix del país i sense distingir majúscules. Un mòbil sense prefix és espanyol.
- **Dos socis poden tenir el mateix correu, però no el mateix mòbil.** Cada un necessita el seu WhatsApp. Qui no en tengui dependrà dels enllaços d'emergència.

## Les dades personals

El NIF, el mòbil, el correu i l'identificador de WhatsApp són les més delicades. Surten tapades, llevat de per a qui les pot veure:

| Qui | Què veu dels altres |
|---|---|
| Soci, comú i secció | L'àlies |
| Tresorer | L'àlies i el mòbil |
| Administrador | Tota la fitxa, menys l'identificador |
| Agents | L'àlies |

De moment només hi ha la vista de l'administrador. Les altres es faran amb les previsions i les reclamacions, que és quan algú les farà servir.

De si mateix, cada soci ho veu tot menys l'identificador, que no surt enlloc.

- **Tapades si no es diu res.** Si qui fa el programa se n'oblida, el programa no es pot construir, o surt `•••`. Mai la dada.
- **El registre de canvis** diu qui ha fet què, a quin soci (número i àlies) i quines dades han canviat. Mai el valor d'abans ni el nou. Els rols no són dades personals, i sí que s'hi apunten.
- **No surten mai** als missatges d'error, a les adreces web ni al xat.
- **Els agents** no desen mai res. Amb les fitxes i els rols no poden ni fer una prova sense desar.

**El que hi perdem:** el registre no serveix per recuperar un mòbil canviat per error. S'ha de cercar a la còpia de seguretat.

**El que no protegeix:** el fitxer de dades no va xifrat per dins. Qui el pugui copiar ho veu tot.

## Decisions i alternatives

| Decisió | Alternativa descartada | Per què |
|---|---|---|
| S'hi entra pel WhatsApp | Per correu | Els socis l'usen cada dia. Com que escriuen ells primer, no fa falta cap text aprovat per Meta |
| El WhatsApp és obligatori | Poder fer-ho tot per la web sense WhatsApp | Una sola manera d'entrar és més fàcil d'explicar i de mantenir. A canvi, sense Meta no hi entra cap soci, llevat de la porta d'emergència |
| Codi per correu, escrit al xat | Un enllaç al correu que demana el mòbil | Té menys passes |
| Codi per correu | Tres xifres del NIF | El NIF el coneix massa gent, i el codi també comprova que el correu funciona |
| Codi per correu | Un codi donat en mà per l'administrador | Hauria de veure els socis un per un |
| Desar l'identificador | Demanar el codi cada vegada a qui amaga el telèfon | Hauria d'obrir el correu cada setmana |

## Riscs

| Risc | Què en feim |
|---|---|
| Meta bloca el número o tarda a donar permisos | La porta d'emergència |
| Algú enganya un soci perquè li digui el codi | El correu l'avisa. El risc hi és, i l'acceptam |
| Un soci amaga el número i no el sap mostrar | La cooperativa l'ajuda. Abans del #28 s'ha de comprovar com es fa |
| Algú roba el WhatsApp de l'administrador | Veuria i canviaria totes les fitxes, i podria entrar com qualsevol. L'acceptam per ara. S'ha de tornar a mirar abans de portar-hi doblers |
| Dos socis comparteixen un sol mòbil | El segon no hi pot entrar tot sol. Abans de sortir s'ha de comptar quants n'hi ha |
| Una fitxa té el mòbil i el correu d'una altra persona | El botó d'entrar diu l'àlies del soci |
| Només en Pere pot fer enllaços d'emergència | L'acceptam: els socis esperaran |

## Afegit en escriure-ho

En Pere encara ho ha d'aprovar:

1. Els temps i els límits de la taula «Límits».
2. Repetir el primer cop si un telèfon conegut arriba amb un identificador nou.
3. Una sola resposta per a un desconegut i per a un soci que no pot entrar.
4. El botó d'entrar diu l'àlies.
5. Les seccions i el seu rol es deixen per a les previsions.
6. Un WhatsApp de mentida per fer proves, que no és dins el programa instal·lat.
7. Els agents no desen mai res, no només els doblers. Amb les fitxes no poden ni fer proves.
8. El NIF pot ser d'una persona, d'un estranger (NIE) o d'una empresa.
9. Cada soci necessita el seu propi número de WhatsApp.
10. Canviar com es preparen unes quantes proves i el que compta una: són a «Proves que s'han de canviar».

---

# Detall per programar-ho

## On va cada peça

| Peça | On | Canvi |
|---|---|---|
| `Soci`, `TipusSoci`, `Nif`, `Telefon`, `Correu`, `IdentificadorWhatsApp` | `crates/domini/src/` | Nous, amb les seves regles |
| `Rol` | `crates/domini/src/` | Es mou des de `operacions`, que el torna a exportar. Hi entren comú i Tresorer. `SociProductor` desapareix |
| `Context { qui, porta, ara }` | `crates/operacions/src/` | Nou. El fa `Cataleg::executa`, que no canvia per a qui el crida, i el rep cada operació |
| `Qui` | `crates/operacions/src/qui.rs` | `Persona { soci, alies, productor, rols }`, `Agent` i `Terminal`. L'agent no actua en nom de cap soci |
| `Porta` | `crates/operacions/src/qui.rs` | Hi entra `WhatsApp` |
| `Acces` | `crates/operacions/src/acces.rs` | Nou |
| Ports `Missatger` i `Atzar` | `crates/operacions/src/ports.rs` | Nous. `Missatger` només envia correus |
| Taules noves i pas de versió | `crates/adaptadors/src/sqlite.rs` | |
| Entrada, sessió i pàgines fetes a mà | `crates/portes/src/web.rs` i `templates/` | La web i la terminal reben el catàleg i `Acces`. El MCP només rep el catàleg |
| `acces enllac` | `crates/portes/src/cli.rs` | Ordre feta a mà, com `web` i `mcp`. No demana `--confirma` |

**Llibreries noves:** `sha2` per a les empremtes, a `operacions`; `getrandom` per a l'atzar, només a `adaptadors`; `time` per a les dates, a `domini`. S'afegeixen a `docs/arquitectura.md`.

## Qui pot fer una operació

Cada operació ha de dir, a més del permís, si **la poden fer servir els agents**: sí o no. No hi ha valor per defecte.

- Si és que no, no surt a la llista d'eines i el catàleg la rebutja.
- Si és que sí, un agent pot consultar o fer una prova, però no desa mai. Les tres operacions d'anys diuen que sí.
- Substitueix `CANVI_DE_DOBLERS`, que s'esborra: només servia per aturar els agents.
- Avui els agents poden demanar totes les operacions, i només se'ls atura quan volen desar un canvi de doblers. Això desapareix.

## Operacions noves

Cap no la poden fer servir els agents.

| Operació | Qui | Què demana | Què fa |
|---|---|---|---|
| `soci.crea` | Administrador | Tota la fitxa, menys rols i baixa | L'aportació és un import opcional, mai negatiu |
| `soci.canvia` | Administrador | Número i les dades que canvien, menys rols i baixa | |
| `soci.rols` | Administrador | Número i rols, separats per comes | La llista nova substitueix la vella. Buida vol dir cap, i el formulari ho ha de permetre. La simulació diu els que es donen i els que es lleven |
| `soci.baixa` | Administrador | Número i data | Val de seguida; la data només informa |
| `soci.reactiva` | Administrador | Número | Conserva els rols i l'alta, i ensenya els rols perquè es repassin. El WhatsApp s'ha de tornar a comprovar |
| `soci.llista`, `soci.mostra` | Administrador | Res; número | La llista diu qui s'ha canviat el NIF els darrers 30 dies. La pàgina d'inici ho ensenya |
| `dades.mostra`, `dades.canvia` | Cadascú | Res; les dades que canvien | De quin soci són surt del `Context` |

- **Dada que no hi és:** no es toca. **Dada buida:** s'esborra, i si és obligatòria és un error. Avui `Camp::entrada` lleva els textos buits; a les operacions que canvien una fitxa els ha de conservar tots.
- **Tipus de camp nous** a `Camp`: tria d'una llista (per al tipus de soci), data (`AAAA-MM-DD`) i les marques «es pot esborrar» i «dada personal». `Camp::de_l_esquema` ha d'acceptar camps opcionals, que avui aturen el programa.
- **Dos canvis a la vegada.** La fitxa té un número de versió, que puja cada vegada que es desa. Les pàgines el tornen, i si no és el mateix, l'operació falla i demana que es torni a mirar. Des de la terminal és opcional.
- **El WhatsApp de `dades`** és l'enllaç que dona «entrar»: les dades personals no surten mai al xat.
- **Donar de baixa qui ja hi està,** o reactivar qui no, és un error.

### Com es comparen les dades

| Dada | Com es desa i es compara |
|---|---|
| Mòbil | `+` i xifres. `+` o `00` és un prefix. Sense prefix s'hi posa `+34`, i han de quedar nou xifres |
| Correu | Sense espais i en minúscules |
| NIF | DNI, NIE o NIF d'empresa, perquè un patrocinador pot ser una empresa. En majúscules, sense espais ni guions |
| Àlies | Es desa com s'escriu. Es compara sense distingir majúscules; els accents compten. Per això se'n desa també una còpia en minúscules |

## Per on passen les dades personals

1. Una operació rep text i el converteix en `Nif`, `Telefon` o `Correu`. Aquests tipus i `IdentificadorWhatsApp` no es poden convertir en JSON ni tenen cap manera de sortir escrits. En un missatge de depuració surten `•••`.
2. Només `soci.mostra` i `dades.mostra` en tornen el valor, amb una funció que s'ha de cridar expressament. Totes les altres, també `soci.crea` i `soci.canvia`, tornen `•••`. L'identificador no el torna cap operació.
3. En un missatge de depuració, `Resposta` i `Anotacio` amaguen el que duen.

**Els errors** no repeteixen els valors que s'han escrit.

- Diuen «"camp" no està ben escrit». Per saber quin és, cada camp es mira tot sol abans de llegir l'entrada sencera. Avui els repeteixen `cataleg.rs` (copia el text de serde), `Error::NoEsEnter` i `ImportDolent`.
- Els noms dels camps i les regles dels anys, com «no pot ser negatiu», es continuen dient. Un error en llegir la taula `socis` no copia mai la causa.
- Si una dada ja és d'un altre soci, `soci.crea` i `soci.canvia` diuen de quin (número i àlies), perquè només les fa servir l'administrador. `dades.canvia` no ho diu.

**El registre.** Cada operació, en acabar, diu a quin soci afecta i què s'hi ha d'apuntar. El catàleg ja no hi copia l'entrada.

| Operació | Què s'apunta |
|---|---|
| `any.obre` | Els valors, com ara |
| `soci.crea`, `soci.canvia`, `dades.canvia` | Només els noms dels camps que, un cop nets, són diferents dels desats |
| `soci.rols` | Els rols donats i els llevats |
| `soci.baixa`, `soci.reactiva` | El soci |
| `acces.enllac` | El soci, i qui l'ha fet |
| `acces.whatsapp` | Que un soci s'ha enllaçat, sense l'identificador |

L'avís del NIF mira només `dades.canvia`. Confirmar les dades sense canviar res hi deixa una línia sense cap camp, i no avisa ningú.

## Les taules

Cada tiquet que hi afegeix taules puja la versió. En obrir un fitxer d'una versió anterior, el programa l'actualitza dins una sola transacció: si falla, queda com estava. Un fitxer més nou que el programa no s'obre.

| Taula | Versió | Què desa | No es pot repetir |
|---|---|---|---|
| `socis` | 2 | La fitxa, l'identificador de WhatsApp i quan el soci va confirmar les dades, i el número de versió. L'identificador i la confirmació, buits fins al tercer tiquet | NIF, mòbil, àlies en minúscules, identificador |
| `rols` | 2 | Soci i rol | La parella |
| `registre` | 2 | Hi guanya, tots opcionals, el número de qui ho fa, i el número i l'àlies del soci afectat | |
| `codis` | 3 | Empremta, identificador de WhatsApp, soci, quan es va fer, quan caduca, errors i si està anul·lat | |
| `enllacos` | 3 | Empremta, soci, quan caduca i si està gastat | L'empremta |
| `sessions` | 3 | Empremta, soci i quan caduca | L'empremta |

Les taules que parlen d'un soci hi van lligades amb una clau forana. Els registres de la versió 1 es queden com estan. El que fa més d'una hora que ha caducat s'esborra quan algú entra.

## La peça `Acces`

```
persona_de_terminal(text?) -> Qui | error
rep_missatge(identificador, telefon?, text) -> respostes
obre_enllac(secret) -> Valid(àlies) | NoVal                 (no gasta res)
entra(secret) -> sessio | NoVal                             (gasta l'enllaç)
qui_es(sessio) -> Ningu | FaltaConfirmar(Qui) | Dins(Qui)   (mira la fitxa cada vegada)
surt(sessio)
enllac_emergencia(qui, soci) -> enllac | error
```

- **Qui contesta el xat.** `rep_missatge` torna les respostes, i les envia qui l'ha cridat. Fins al #28, només la crida `make xat`: el programa instal·lat no rep cap missatge ni envia cap correu.
- **El telèfon** només fa falta al missatge «entrar». El codi queda lligat a l'identificador i al soci, i val encara que el missatge de les sis xifres no dugui telèfon. Arriba sempre amb `+`: l'hi posa qui crida la funció, perquè Meta no l'envia.
- **Sis xifres sense cap codi viu** reben sempre «Aquest codi ja no val», sigui qui sigui.
- **Un enllaç nou,** també el d'emergència, marca com a gastats els altres del mateix soci.
- **Cada pas torna a mirar si el soci pot entrar.** Si ha deixat de poder, l'enllaç no val, el xat diu que no pot entrar i l'enllaç d'emergència és un error.
- **Un codi equivocat és un resultat,** no un error. El magatzem desfà els canvis quan una operació acaba en error, i el comptador d'intents no pujaria mai.
- **Els correus s'envien després de desar.** Si l'enviament falla, una segona transacció esborra el codi, i així no compta per al límit.
- **Els secrets** dels enllaços i les sessions són 32 bytes a l'atzar. Només se'n desa l'empremta (SHA-256). L'empremta d'un codi de sis xifres és fàcil de desfer: el protegeixen els 10 minuts i els cinc intents.
- **L'adreça de la web** la rep quan es construeix, perquè ha d'escriure enllaços sencers. Per defecte és la d'aquest ordinador; es canvia amb `--adreca` o `ESPIGOL_ADRECA`.
- **El magatzem.** `Acces` té el seu propi *trait* de transacció, que només deixa fer el que diu «L'entrada va abans del catàleg». L'implementen els mateixos magatzems que el del catàleg.
- **Desfer l'enllaç amb el WhatsApp** és una funció que hi ha a tots dos *traits*. La criden `soci.canvia` (si el mòbil, un cop net, és diferent), `soci.baixa` i `Acces`, dins la mateixa transacció que la resta del canvi.
- Meta pot enviar el mateix missatge dues vegades. El #28 ha de descartar els repetits abans de cridar `rep_missatge`.

## La web

- **Pàgines fetes a mà:** la fitxa (`soci.mostra` i `soci.canvia`), les meves dades (`dades.mostra` i `dades.canvia`) i la llista. Les altres surten amb el formulari automàtic.
- **Les adreces continuen essent `/operacio/<nom>`,** amb el número de soci si fa falta: `/operacio/soci.canvia?soci=7`. Sense número, la pàgina només deixa triar el soci: els camps hi surten desactivats, i no desa res fins que ha carregat la fitxa. Si no, un camp buit esborraria la dada. Així la prova que comprova que tota operació té pàgina no canvia.
- **El formulari automàtic** no omple mai una dada personal amb el que du l'adreça. Les dades personals només viatgen amb POST.
- **«Les meves dades»** desa amb un sol botó, sense el pas de simular. També confirma les dades. Des de la terminal, `dades.canvia` no les confirma (ho sap per la porta del `Context`), perquè el soci les ha de veure.
- **Galeta de sessió:** `HttpOnly`, `SameSite=Lax` i `Secure`. En aquest ordinador, sense HTTPS, va sense `Secure`.
- **Totes les pàgines** demanen sessió, menys `/entra/…` i els fitxers d'estil. Sense sessió, la web diu: «Escriu *entrar* al WhatsApp d'Espígol». Cada petició treu el `Qui` de la sessió, i no d'un valor fix com ara.
- **Si falta confirmar les dades,** qualsevol adreça porta a «Les meves dades». Només hi ha, a més, «Surt».
- **`/entra/…`** envia `Referrer-Policy: same-origin`, i el programa no n'escriu mai l'adreça enlloc.
- **Tots els POST,** també el de `/entra`, han de dur el nostre `Origin`, i `null` es rebutja. Ja ho fa `ve_d_aqui`. Si no, una altra web podria fer entrar un soci amb la fitxa d'un altre perquè hi escrigués les seves dades. Per això la política no pot ser `no-referrer`: el navegador enviaria `null` i el botó no aniria.
- **Totes les pàgines,** menys els fitxers d'estil, envien `Cache-Control: no-store`, perquè «Enrere» no ensenyi dades després de sortir.
- Continua escoltant només en aquest ordinador fins al #27, que haurà d'adaptar `ve_d_aqui` a l'adreça pública i a HTTPS.

## La terminal

- **`--persona`** passa a ser l'àlies o el número d'un soci. Hi fa d'administrador encara que no en tengui el rol, o que estigui de baixa: qui té la terminal ja ho pot tocar tot.
- **Com es resol.** La terminal llegeix el text, el programa obre les dades i `persona_de_terminal` cerca el soci. Només xifres és un número; la resta, un àlies. Si no troba ningú, és un error. Per a `ESPIGOL_PERSONA` val més el número, perquè no canvia mai i l'àlies sí.
- **El primer administrador.** Sense `--persona` surt `Qui::Terminal`, que només pot fer `soci crea`, i només si no hi ha cap soci; ho mira dins la mateixa transacció. Tota la resta li diu, com ara, que falta `--persona`. Si hi ha `--persona` o `ESPIGOL_PERSONA` però cap soci, fa el mateix. La primera fitxa surt amb el rol d'administrador.
- **`espigol web`** demana `--persona` fins al tercer tiquet.
- **`make xat`** és el WhatsApp de mentida: escrius com si fossis un telèfon i veus què contesta, amb els correus inclosos. És a `crates/espigol/examples/xat.rs`, que no s'instal·la, perquè serviria per entrar com qualsevol soci sense que quedàs apuntat. Fa servir un fitxer de prova a `target/` i escriu l'ordre per obrir-hi la web. Comença amb dues fitxes inventades. Es pot amagar el número i canviar d'identificador.

## Proves noves

| Prova | Falla si… |
|---|---|
| Dades tapades | Les dades d'un soci inventat surten a cap resposta als agents, al registre, a una adreça o a un error, també quan estan mal escrites |
| No es poden convertir | Cap dels quatre tipus de dada personal es pot convertir en JSON |
| Cada rol | Algú veu o canvia el que les taules de «La fitxa» i «Les dades personals» no li permeten |
| Primer cop | Amb els mòbils canviats i correus diferents, entra algú |
| Dos canvis a la vegada | El segon trepitja el primer sense avisar |
| Fitxa sense triar | Obrir `soci.canvia` sense número i enviar-la esborra cap dada |
| Número reaprofitat | Un identificador nou amb un telèfon conegut entra sense codi |
| Número amagat | Un WhatsApp nou rep un codi sense haver duit mai el telèfon |
| Límits | Valen el sisè intent, el quart codi d'una hora, un codi vell o caducat, un enllaç de fa 16 minuts o una sessió de 8 dies |
| Correu que falla | El codi que no s'ha enviat compta per al límit |
| Enllaç | Serveix dos cops, o obrir-lo el gasta |
| Una altra web | Pot fer entrar algú amb un enllaç que no és seu. El botó també s'ha de provar en un navegador de veres |
| Desfer l'enllaç | En algun dels tres casos queda una sessió, un codi, un enllaç viu o les dades confirmades |
| Desar el mateix mòbil | Escriure'l amb uns altres espais tanca la sessió |
| Confirmar | Es veu cap altra pàgina abans de confirmar les dades, o confirmar sense canvis avisa d'un NIF nou |
| A l'instant | Un soci de baixa veu cap pàgina més |
| Mateixa resposta | El xat contesta diferent a un desconegut i a un soci que no pot entrar |
| Primer administrador | Es pot crear un soci sense `--persona` quan ja n'hi ha |
| Versió 1 | Un fitxer de la versió 1 perd cap any o cap línia del registre |
| Regla del NIF | L'ordinador inventa milers de NIF i n'accepta cap amb la lletra dolenta |

Fa falta un rellotge de prova que es pugui avançar, i un `Missatger` i un `Atzar` de mentida.

## Proves que s'han de canviar

En Pere ha aprovat canviar les tres primeres. **Les altres encara les ha d'aprovar.**

| Prova | Què canvia |
|---|---|
| Les de la web, que no demanen entrar | El soci, ja confirmat, i la seva sessió es posen directament al magatzem de prova. Així el registre comença buit, i comproven el mateix |
| La que mira la web des del programa sencer | Hi entra amb un enllaç d'emergència i confirma les dades |
| La que compta les eines dels agents | En mira els noms, i no només quantes són |
| Les que fan servir «Aina» des de la terminal | Primer es crea una sòcia inventada. Comproven el mateix |
| Les dues que fan servir el rol de soci productor | Fan servir un soci productor sense cap rol. Comproven el mateix |
| La que compta una línia al registre | Mira només les línies d'`any.obre`, perquè crear la sòcia n'hi afegeix una |

## Documents que canvien

| Document | Què | Tiquet |
|---|---|---|
| `docs/producte.md` | La fitxa, qui veu què, el tipus de soci separat dels rols. Es corregeix «Els altres tipus de soci no hi entren»: hi entren si tenen algun rol. Es lleva «Qui no vulgui WhatsApp ho ha de poder fer tot per la web» | El disseny |
| `docs/arquitectura.md` | «Qui és cadascú», l'excepció del catàleg, les dades tapades, la porta d'emergència i les llibreries. Es corregeixen l'enllaç «per correu o WhatsApp» i la frase que diu que sense el permís de Meta la web pot sortir igualment. I es diu que els agents no desen mai res, no només els doblers | El disseny |
| `CLAUDE.md` | L'excepció a la regla del catàleg | El disseny |
| `README.md` | Com es crea el primer soci i com s'entra a la web | 2 i 3 |

## Els tiquets

| Ordre | Tiquet | Què hi entra |
|---|---|---|
| 1 | Nou: qui demana cada cosa | `Context` i permisos dels agents. `Qui::Persona` encara no canvia |
| 2 | Nou: fitxes i rols | `Qui` nou, dades tapades, registre sense valors, versió 2 de les taules, operacions de soci i les seves pàgines, `persona_de_terminal` i el primer administrador |
| 3 | #25: entrar | La resta d'`Acces`, versió 3 de les taules, sessions, desfer l'enllaç, l'avís del NIF, operacions i pàgina de `dades`, porta d'emergència i `make xat` |
| 4 | #27: desplegar | Abans, les còpies de seguretat (#26). S'ha de comptar quants socis no tenen un WhatsApp propi |
| 5 | #28: WhatsApp i correu de veres | El servidor SMTP, que ja tenim. L'adreça i la contrasenya es llegeixen de fora del repositori. Abans, comprovar com es torna a mostrar un número amagat |

Els tres primers no depenen de Meta. Amb el tercer acabat, es pot provar tot el camí en aquest ordinador.
