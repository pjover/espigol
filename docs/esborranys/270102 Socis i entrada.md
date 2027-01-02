# Socis i entrada

Com sap Espígol qui és cadascú, com s'hi entra pel WhatsApp i com es guarden les dades personals. És el disseny del tiquet [#25](https://github.com/pjover/espigol/issues/25).

**Estat:** esborrany. En Pere n'ha decidit les regles; el que ha afegit qui l'ha escrit és a «Afegit en escriure-ho», i encara ho ha d'aprovar.

## El problema

Espígol porta els doblers dels ajuts d'una cooperativa de poques desenes de socis. Ara la web només s'obre en el mateix ordinador, i qui l'engega hi fa d'administrador. Abans d'obrir-la als socis, el programa ha de saber qui és cadascú i ensenyar-li només el que li toca.

## En poques paraules

1. El soci escriu «entrar» al WhatsApp d'Espígol i rep un enllaç que el deixa entrar a la web.
2. El primer cop, abans de l'enllaç, ha d'escriure al xat un codi que li arriba per correu.
3. L'administrador fa les fitxes i diu quins rols té cadascú. El soci pot corregir les seves dades.
4. Les dades personals surten tapades sempre, si el programa no demana expressament el contrari.
5. Tot es pot construir i provar sense esperar Meta, amb missatges de mentida.

**No hi entra:** les seccions i el seu rol, les finques i els contractes de lloguer, els avisos que surten de nosaltres (com una reclamació), portar les dades de l'Espígol antic (#9), el desplegament (#27) i la connexió amb Meta (#28).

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
| Porta d'emergència | Un enllaç que fa l'administrador des de la terminal quan el WhatsApp no va |

## Qui hi pot entrar

Algú pot entrar si no és de baixa **i** és soci productor o té algun rol. Es calcula cada vegada a partir de la fitxa. Per això, una baixa o un rol que es lleva valen a la pàgina següent, encara que la sessió sigui oberta.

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
  S->>P: obre l'enllaç i pitja «Entra»
  P->>S: sessió de 7 dies
```

### El primer cop

Es fa quan el soci encara no ha comprovat el seu WhatsApp, i es repeteix si l'administrador li canvia el mòbil o si arriba un identificador nou. Comprova que qui té el WhatsApp també té el correu de la fitxa.

1. L'administrador fa la fitxa, amb el mòbil i el correu, i diu al soci que escrigui «entrar».
2. El programa cerca la fitxa pel telèfon del missatge. Si el missatge no duu telèfon, demana al soci que escrigui el seu correu i la cerca per allà.
3. Envia un codi de sis xifres al correu de la fitxa.
4. El soci escriu el codi al mateix xat. El programa desa el seu identificador de WhatsApp a la fitxa i li envia l'enllaç.
5. El soci entra, mira les seves dades, les corregeix i les confirma. Fins que no ho fa, la web no li ensenya cap altra pàgina, també si ha entrat per la porta d'emergència. Només ho ha de fer una vegada.

**Per què el telèfon pot faltar:** si algú es posa un nom d'usuari al WhatsApp, el seu número queda amagat i [Meta només ens envia l'identificador](https://developers.facebook.com/documentation/business-messaging/whatsapp/business-scoped-user-ids/).

**Exemple:** en apuntar dos socis, es canvien els mòbils. El primer escriu «entrar», però el codi arriba al correu del segon. No hi entra ningú.

### Com es reconeix qui escriu

| Què arriba | Què fa el programa |
|---|---|
| Un identificador que ja és a una fitxa | És aquell soci |
| Un identificador nou, amb el telèfon d'una fitxa | Fa el primer cop, també si la fitxa ja tenia un altre identificador |
| Un identificador nou, sense telèfon | Demana el correu |
| Un telèfon que no és a cap fitxa | Diu que no pot entrar |

La segona fila protegeix d'un cas concret: un soci deixa el seu número i l'operadora el dona a una altra persona. El telèfon és el mateix, però l'identificador no.

Meta [envia l'identificador a tots els missatges i el canvia quan algú canvia de número](https://developers.facebook.com/documentation/business-messaging/whatsapp/business-scoped-user-ids/). Per això, quan un soci canvia de número, l'administrador li ha de canviar el mòbil a la fitxa, i després el soci repeteix el primer cop. Si té el número amagat, també hi pot entrar amb el correu, i el mòbil de la fitxa queda vell fins que algú el canvia.

### Què contesta el xat

El programa mira el text per aquest ordre:

1. Si diu «entrar», comença. Les majúscules, els espais i el punt final no compten.
2. Si són sis xifres, és un codi.
3. Si és un correu i el missatge no duu telèfon, cerca la fitxa.
4. Si no és res d'això, no l'entén.

| Moment | Text |
|---|---|
| No l'entén | «Soc el programa de la cooperativa. Pots escriure: entrar» |
| No pot entrar, sigui soci o no | «Amb aquest telèfon no es pot entrar. Si creus que és un error, parla amb la cooperativa.» |
| El missatge no duu telèfon | «Escriu el correu que vas donar a la cooperativa.» |
| Ha escrit un correu, el tenguem o no | «Si el tenim apuntat, hi rebràs un codi. Escriu-lo aquí.» |
| Primer cop | «T'hem enviat un codi al correu. Escriu-lo aquí. Si no t'arriba, mira el correu brossa.» |
| La fitxa no té correu | «Ens falta el teu correu. Parla amb la cooperativa.» |
| El correu no s'ha pogut enviar | «Ara no podem enviar el correu. Torna-ho a provar d'aquí a una estona.» |
| Codi equivocat, i queden intents | «Aquest codi no és correcte. Torna'l a escriure.» |
| Codi caducat o sense intents | «Aquest codi ja no val. Escriu "entrar" per tenir-ne un de nou.» |
| Massa codis | «Has demanat massa codis. Torna-ho a provar d'aquí a una hora.» |
| Enllaç | «Pitja aquí per entrar. Val una sola vegada, durant 15 minuts. No l'enviïs a ningú.» |

El correu del codi diu: «No el donis a ningú, ni a la cooperativa».

### Límits

| Cosa | Límit |
|---|---|
| Codi | 10 minuts i cinc intents. Un de nou anul·la l'anterior del mateix WhatsApp |
| Codis que pot demanar un mateix WhatsApp | Tres cada hora, tant si el correu hi és com si no |
| Enllaç | 15 minuts i un sol ús. Un de nou anul·la l'anterior |
| Sessió | 7 dies des que s'hi entra |

Quan es passa un límit, s'ha d'esperar. Els límits són de qui escriu, i no de la fitxa. Així, un desconegut que escrigui el correu d'un soci només es gasta els seus intents, i no el deixa fora.

### L'enllaç

Obrir-lo només mostra un botó, «Entra com a» i l'àlies del soci. El botó és el que el gasta. Si l'àlies no és el seu, qui l'ha obert sap que la fitxa està malament abans de veure cap dada. Alguns programes de correu i de xat obren els enllaços tots sols per mirar-los, i sense el botó el gastarien ells.

### La porta d'emergència

`espigol acces enllac --soci 7 --persona pere` escriu un enllaç per a aquell soci. Serveix si Meta falla, si algú perd el mòbil, per entrar el primer dia i per provar la web.

- Només és a la terminal. Qui hi té accés ja pot tocar totes les dades, i no hi guanya cap poder.
- Al registre hi queda qui l'ha fet, per a qui i quan.
- El soci ha de poder entrar: no serveix per a algú que és de baixa.
- No comprova el WhatsApp: el soci haurà de fer el primer cop igualment.

### On es tanca la sessió

- Amb el botó «Surt».
- Totes les d'un soci, quan se'l dona de baixa.
- Totes les d'un soci, quan l'administrador li canvia el mòbil. També s'esborren l'identificador, els codis i els enllaços pendents.

## L'entrada va abans del catàleg

Hi ha una norma: per la web, la terminal, els agents o el WhatsApp, tot el que es demana passa pel catàleg. Comprovar qui és algú n'és una **excepció**, aprovada per en Pere:

> Comprovar qui és algú es fa abans del catàleg, en una peça a part. Aquesta peça només pot donar o tancar una sessió.

Per fer-ho, toca això i res més:

- **Llegeix** de la fitxa el que fa falta per reconèixer algú i saber si pot entrar: número, àlies, mòbil, correu, identificador, tipus, rols i baixa.
- **Escriu** codis, enllaços, sessions i l'identificador del soci.
- **Apunta** al registre els enllaços d'emergència i els identificadors nous.

El que hi ha al catàleg també ho poden demanar els agents. Si fer un enllaç hi fos, un agent podria entrar com si fos un soci. Un cop a dins, tot passa pel catàleg, també canviar fitxes, rols i mòbils.

## La fitxa

| Dada | Obligatòria | Qui la pot canviar |
|---|---|---|
| Número de soci | Sí | Ningú: el posa el programa |
| Nom i llinatges | Sí | El soci i l'administrador |
| Àlies | Sí, i no es repeteix | El soci i l'administrador |
| NIF | No. Si hi és, no es repeteix i la lletra ha de ser bona | El soci i l'administrador |
| Correu | No, però sense correu no es pot fer el primer cop | El soci i l'administrador |
| Mòbil | No. Si hi és, no es repeteix | L'administrador |
| Tipus i rols | El tipus, sí | L'administrador |
| Data d'alta, aportació i baixa | La data d'alta, sí | L'administrador |

- **Un soci no s'esborra:** es dona de baixa, i es pot tornar a donar d'alta.
- **Sempre hi ha d'haver un administrador que pugui entrar.** No es pot donar de baixa el darrer ni llevar-li el rol.
- **Si un soci es canvia el NIF,** val de seguida i l'administrador en veu l'avís a la seva pàgina d'inici durant 30 dies. Surt del registre de canvis; la fitxa no queda marcada.
- **Si un soci es canvia el correu,** val de seguida. Si s'equivoca, el torna a canviar ell o l'administrador.
- **Per canviar dos mòbils entre ells,** se'n buida un primer.
- **Mòbils i correus es comparen nets:** sense espais, amb el prefix del país i sense distingir majúscules. Un mòbil sense prefix és espanyol.
- **Dos socis poden tenir el mateix correu.** La llista de socis ho marca. Només és un problema si un dels dos amaga el telèfon: no sabem quin és, i no s'envia cap codi. Aquell soci ha de donar un altre correu.

La fitxa creixerà amb taules noves per a les finques i els contractes. No s'hi prepara res ara.

## Les dades personals

El NIF, el telèfon, el correu i l'identificador de WhatsApp són les més delicades. Surten tapades, llevat de per a qui les pot veure:

| Qui | Què veu dels altres |
|---|---|
| Soci, comú i secció | L'àlies |
| Tresorer | L'àlies i el telèfon |
| Administrador | Tota la fitxa, menys l'identificador |
| Agents | L'àlies |

Un soci no pot demanar la llista de socis. L'àlies dels altres li surt allà on fa falta, com a l'autor d'una previsió comuna.

De si mateix, cada soci ho veu tot menys l'identificador, que no surt enlloc.

- **Tapades si no es diu res.** Si qui fa el programa se n'oblida, surt `•••`.
- **El registre de canvis** diu qui ha fet què, a quin soci (número i àlies) i quines dades han canviat. Mai el valor d'abans ni el nou. Els rols no són dades personals, i sí que s'hi apunten.
- **No surten mai** als missatges d'error, a les adreces web ni al xat.
- **Els agents** no poden canviar cap fitxa ni cap rol, ni simular-ho.

**El que hi perdem:** el registre no serveix per recuperar un telèfon canviat per error. S'ha de cercar a la còpia de seguretat.

**El que no protegeix:** el fitxer de dades no va xifrat per dins. Qui el pugui copiar ho veu tot.

## Decisions i alternatives

| Decisió | Alternativa descartada | Per què |
|---|---|---|
| S'hi entra pel WhatsApp | Per correu | Els socis l'usen cada dia. Com que escriuen ells primer, no fa falta cap text aprovat per Meta |
| El WhatsApp és obligatori | Poder fer-ho tot per la web sense WhatsApp | Una sola manera d'entrar és més fàcil d'explicar i de mantenir. A canvi, sense Meta no hi entra cap soci, llevat de la porta d'emergència |
| Codi per correu, escrit al xat | Un enllaç al correu que demana el mòbil | Té menys passes i serveix si el telèfon és amagat |
| Codi per correu | Tres xifres del NIF | El NIF el coneix massa gent, i el codi també comprova que el correu funciona |
| Codi per correu | Un codi donat en mà per l'administrador | Hauria de veure els socis un per un |
| Desar l'identificador | Demanar el codi cada vegada a qui amaga el telèfon | Hauria d'obrir el correu cada setmana |

## Riscs

| Risc | Què en feim |
|---|---|
| Meta bloca el número o tarda a donar permisos | La porta d'emergència |
| Algú enganya un soci perquè li digui el codi | El correu l'avisa. El risc hi és, i l'acceptam |
| Algú roba el WhatsApp de l'administrador i veu totes les fitxes | L'acceptam per ara. Queda escrit per tornar-ho a mirar abans de portar-hi doblers |
| Una fitxa té el mòbil i el correu d'una altra persona | El botó d'entrar diu l'àlies del soci |
| Només en Pere pot fer enllaços d'emergència | L'acceptam: els socis esperaran |

---

# Detall per programar-ho

## On va cada peça

| Peça | Crate | Canvi |
|---|---|---|
| `Soci`, `Rol`, `TipusSoci`, `Nif`, `Telefon`, `Correu` | `espigol-domini` | Nous, amb les seves regles. No s'escriuen ni es converteixen en JSON |
| `Context { qui, porta, ara }` | `espigol-operacions` | El rep cada operació |
| `Qui::Persona { soci, alies, productor, rols }` | `espigol-operacions` | Substitueix el nom i els rols d'ara. `Rol::SociProductor` desapareix |
| `Qui::Agent` i `Qui::Terminal` | `espigol-operacions` | L'agent no actua en nom de cap soci. `Terminal` només crea la primera fitxa |
| `Acces` | `espigol-operacions`, mòdul `acces` | Nou. Codis, enllaços i sessions |
| Ports `Missatger` (enviar xat i correu) i `Atzar` | `espigol-operacions` | Nous. L'atzar és un port perquè les proves siguin sempre iguals |
| Taules noves i pas de versió | `espigol-adaptadors` | `sqlite.rs` |
| Entrada, sessió i pàgina de les fitxes | `espigol-portes` | La web rep el catàleg i `Acces`. El MCP només rep el catàleg |

## Qui pot fer una operació

Cada operació ha de dir, a més del permís, si **la poden fer servir els agents**: sí o no. No hi ha valor per defecte, i qui escriu una operació ho ha de triar.

- Si és que no, no surt a la llista d'eines i el catàleg la rebutja.
- Si és que sí, un agent pot consultar o simular, però no desa mai. Si l'operació escriu o no ja ho diu `ESCRIU`.
- Avui el catàleg deixa passar els agents a totes les operacions. Això desapareix.

## Operacions noves

| Operació | Qui | Agents |
|---|---|---|
| `soci.crea`, `soci.canvia`, `soci.baixa`, `soci.reactiva`, `soci.rols` | Administrador | No |
| `soci.llista`, `soci.mostra` | Administrador i Tresorer | Sí: només l'àlies |
| `soci.avisos` | Administrador | No |
| `dades.mostra`, `dades.canvia`, `dades.confirma` | Cadascú, només les seves | No |

- Les operacions que mostren socis tornen una vista segons qui ho demana: només l'àlies, l'àlies i el telèfon, o tota la fitxa. Les dades tapades són la segona barrera, per si una vista s'equivoca.
- Cada dada personal és un tipus propi, que no es pot convertir en text ni en JSON. Per treure'n el valor s'ha de cridar una funció expressament.
- A `soci.canvia` i `dades.canvia`, una dada que no hi és no es toca, i una de buida s'esborra. Si és obligatòria, és un error.
- `soci.canvia`, si canvia el mòbil, i `soci.baixa` tanquen les sessions i esborren codis i enllaços dins la mateixa transacció. Si canvia el mòbil, també s'esborra l'identificador.
- `soci.avisos` llegeix del registre els canvis de NIF que ha fet un soci els darrers 30 dies.
- L'àlies no pot ser només xifres, perquè no es confongui amb el número.
- Les operacions de `dades` no demanen de quin soci es tracta: surt del `Context`. Així ningú no pot demanar les d'un altre.
- A la web, les fitxes tenen pàgina feta a mà. Les altres surten amb el formulari automàtic.

## Les taules

La versió de les taules passa d'1 a 2. En obrir un fitxer de la versió 1, el programa l'actualitza dins una sola transacció: si falla, queda com estava. Un fitxer més nou que el programa no s'obre.

| Taula | Què desa |
|---|---|
| `socis` | La fitxa, l'identificador de WhatsApp i quan el soci va confirmar les dades |
| `rols` | Quins rols té cada soci |
| `codis` | L'empremta de cada codi, de quin WhatsApp és, de quin soci (buit si el correu no el tenim), quan caduca i els errors. També els que s'han demanat amb un correu que no tenim, per poder comptar el límit |
| `enllacos` | L'empremta, el soci, quan caduca i si s'ha gastat |
| `sessions` | L'empremta, el soci i quan caduca |
| `registre` | Hi guanya el número de qui ho fa i el soci afectat. Per a les operacions de soci i de dades, `entrada` només desa **els noms** dels camps que canvien. Les altres, com `any.obre`, continuen desant els valors |

Els registres de la versió 1 es queden com estan. El que fa més d'una hora que ha caducat s'esborra quan algú entra.

## La peça `Acces`

```
rep_missatge(identificador, telefon?, text) -> respostes
obre_enllac(secret) -> Valid | NoVal        (no gasta res)
entra(secret) -> sessio | NoVal             (gasta l'enllaç)
qui_es(sessio) -> Qui | Ningu               (mira la fitxa cada vegada)
surt(sessio)
enllac_emergencia(qui, soci) -> enllac
```

- Un codi equivocat és un **resultat**, no un error. El magatzem desfà els canvis quan una operació acaba en error, i el comptador d'intents no pujaria mai.
- Els enllaços i les sessions són 32 bytes a l'atzar. Només se'n desa l'empremta (SHA-256).
- Del codi de sis xifres també se'n desa l'empremta, però és fàcil de desfer. El que el protegeix són els 10 minuts i els cinc intents.
- Els missatges s'envien després de desar. Si el correu falla i el soci s'ha reconegut pel telèfon, el xat ho diu, i aquell codi no compta. Si ha escrit el correu, rep el text de sempre, per no dir si el tenim.
- Meta pot enviar el mateix missatge dues vegades. El #28 ha de descartar els repetits abans de cridar `rep_missatge`.
- El port del magatzem per a `Acces` només deixa fer el que diu «L'entrada va abans del catàleg».

## La web

- **Galeta de sessió:** `HttpOnly`, `SameSite=Lax` i `Secure`. En aquest ordinador, sense HTTPS, va sense `Secure`.
- **Totes les pàgines** demanen sessió, menys `/entra/…` i els fitxers d'estil. Sense sessió, la web diu: «Escriu *entrar* al WhatsApp d'Espígol».
- **`/entra/…`** envia `Referrer-Policy: no-referrer` i `Cache-Control: no-store`, i el programa no n'escriu mai l'adreça enlloc.
- **Les dades personals** només viatgen dins formularis enviats amb POST.
- `espigol web` ja no demana `--persona`. Continua escoltant només en aquest ordinador fins al #27.

## La terminal

- `--persona` passa a ser l'àlies o el número d'un soci que existeixi. Hi continua fent d'administrador.
- **El primer administrador:** si no hi ha cap soci, `espigol soci crea` no demana `--persona`, i la primera fitxa surt amb el rol d'administrador. Al registre hi surt «terminal».
- **`espigol xat`** és el WhatsApp de mentida: escrius com si fossis un telèfon i veus què contesta, amb els correus inclosos. Només funciona des de la terminal; no hi ha cap adreça web que faci el mateix.

## Proves

| Prova | Falla si… |
|---|---|
| Dades tapades | Les dades d'un soci inventat surten a cap resposta als agents, al registre, a un error o a una adreça |
| Cada rol | Algú veu o canvia el que la taula d'aquest document no li permet |
| Primer cop | Amb els mòbils canviats, entra algú |
| Número reaprofitat | Un identificador nou amb un telèfon conegut entra sense codi |
| Desconegut | Algú demana codis amb el correu d'un soci, i el soci ja no hi pot entrar |
| Límits | El sisè intent o un codi caducat valen |
| Enllaç | Serveix dos cops, o obrir-lo el gasta |
| A l'instant | Un soci de baixa veu cap pàgina més |
| Mateixa resposta | El xat contesta diferent a un desconegut i a un soci que no pot entrar |
| Darrer administrador | Se'n pot quedar sense |
| Versió 1 | Un fitxer de la versió 1 perd cap any o cap línia del registre |
| Regla del NIF | L'ordinador inventa milers de NIF i n'accepta cap amb la lletra dolenta |

En Pere ha donat el vistiplau per canviar les proves que donen per fet que a la web no s'hi ha d'entrar, i la que compta les eines dels agents. Aquesta passarà a comprovar la llista de noms.

## Documents que canvien

| Document | Què |
|---|---|
| `docs/producte.md` | Es lleva «Qui no vulgui WhatsApp ho ha de poder fer tot per la web». La fitxa, qui veu què, el tipus de soci separat dels rols |
| `docs/arquitectura.md` | «Qui és cadascú», l'excepció del catàleg, les dades tapades i la porta d'emergència. Es corregeixen l'enllaç «per correu o WhatsApp» i la frase que diu que sense el permís de Meta la web pot sortir igualment |
| `README.md` | Com s'entra a la web per provar-la |
| `CLAUDE.md` | L'excepció a la regla del catàleg |

## Els tiquets

| Ordre | Tiquet | Què hi entra |
|---|---|---|
| 1 | Nou: fonaments | `Context`, permisos dels agents, dades tapades, registre sense valors i pas de versió de les taules |
| 2 | Nou: fitxes i rols | Operacions de soci, la pàgina de la fitxa i la llista |
| 3 | #25: entrar | `Acces`, sessions, porta d'emergència i `espigol xat` |
| 4 | #27: desplegar | Abans, les còpies de seguretat (#26) |
| 5 | #28: WhatsApp i correu de veres | El servidor SMTP, que ja tenim. L'adreça i la contrasenya es llegeixen de fora del repositori |

Els tres primers no depenen de Meta. Amb el tercer acabat, es pot provar tot el camí en aquest ordinador.

## Afegit en escriure-ho

En Pere encara no ho ha vist:

1. Els temps i els límits de la taula «Límits».
2. Repetir el primer cop si un telèfon conegut arriba amb un identificador nou.
3. Una sola resposta per a un desconegut i per a un soci que no pot entrar.
4. Sempre hi ha d'haver un administrador.
5. El botó d'entrar diu l'àlies.
6. Les seccions i el seu rol es deixen per a les previsions.
7. `espigol xat`, el WhatsApp de mentida.
8. Els agents no poden ni simular canvis a les fitxes.
