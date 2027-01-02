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

**No hi entra:** les finques i els contractes de lloguer, els avisos que surten de nosaltres (com una reclamació), portar les dades de la v1 (#9), el desplegament (#27) i la connexió amb Meta (#28).

## Paraules

| Paraula | Què vol dir |
|---|---|
| Fitxa | Les dades d'un soci |
| Àlies | El nom curt amb què es coneix un soci. No es repeteix |
| Rol | Què pot fer algú: comú, secció, Tresorer o administrador |
| Catàleg | La llista de tot el que es pot demanar al programa. Mira els permisos i apunta els canvis |
| Agent | Un programa d'intel·ligència artificial que fa servir Espígol |
| Identificador de WhatsApp | Un codi que Meta posa a cada persona i que ens envia amb cada missatge. Sempre és el mateix |
| Sessió | El temps que la web recorda qui ets |
| Empremta | Un resum d'un text que permet comprovar-lo sense guardar-lo |
| Porta d'emergència | Un enllaç que fa l'administrador des de la terminal quan el WhatsApp no va |

## Qui hi pot entrar

Algú pot entrar si no és de baixa **i** és soci productor o té algun rol. Es calcula cada vegada a partir de la fitxa. Per això, una baixa o un rol que es lleva valen a la pàgina següent, encara que la sessió sigui oberta.

«Productor» és un **tipus** de soci (productor, patrocinador o col·laborador), i no un rol. El rol de secció va lligat a una o més seccions.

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

Es fa quan el soci encara no ha comprovat el seu WhatsApp, i es repeteix si l'administrador li canvia el mòbil. Comprova que qui té el WhatsApp també té el correu de la fitxa.

1. L'administrador fa la fitxa, amb el mòbil i el correu, i diu al soci que escrigui «entrar».
2. El programa cerca la fitxa pel telèfon del missatge. Si el missatge no duu telèfon, demana al soci que escrigui el seu correu i la cerca per allà.
3. Envia un codi de sis xifres al correu de la fitxa.
4. El soci escriu el codi al mateix xat. El programa desa el seu identificador de WhatsApp a la fitxa i li envia l'enllaç.
5. El soci entra, mira les seves dades, les corregeix i les confirma. Fins que no ho fa, la web no li ensenya cap altra pàgina.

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

### Què contesta el xat

| Moment | Text |
|---|---|
| No l'entén | «Soc el programa de la cooperativa. Pots escriure: entrar» |
| No pot entrar, sigui soci o no | «Amb aquest telèfon no es pot entrar. Si creus que és un error, parla amb la cooperativa.» |
| Li falta el correu | «Escriu el correu que vas donar a la cooperativa.» |
| Ha escrit un correu, el tenguem o no | «Si el tenim apuntat, hi rebràs un codi. Escriu-lo aquí.» |
| Primer cop | «T'hem enviat un codi al correu. Escriu-lo aquí. Si no t'arriba, mira el correu brossa.» |
| Codi equivocat o caducat | «Aquest codi no val. Escriu "entrar" per tenir-ne un de nou.» |
| Enllaç | «Pitja aquí per entrar. Val una sola vegada, durant 15 minuts. No l'enviïs a ningú.» |

Les majúscules, els espais i els punts no compten: «Entrar.» també val. El correu del codi diu: «No el donis a ningú, ni a la cooperativa».

### Límits

| Cosa | Límit |
|---|---|
| Codi | 10 minuts i cinc intents. Un de nou anul·la l'anterior |
| Codis per fitxa | Tres cada hora |
| Correus que pot escriure un mateix WhatsApp | Cinc cada hora |
| Enllaç | 15 minuts i un sol ús. Un de nou anul·la l'anterior |
| Sessió | 7 dies des que s'hi entra |

Quan es passa un límit, s'ha d'esperar. La fitxa no es bloca mai, perquè un desconegut no pugui deixar fora un soci.

### L'enllaç

Obrir-lo només mostra un botó, «Entra a Espígol». El botó és el que el gasta. Alguns programes de correu i de xat obren els enllaços tots sols per mirar-los, i sense el botó el gastarien ells.

### La porta d'emergència

`espigol acces enllac --soci 7` escriu un enllaç per a aquell soci. Serveix si Meta falla, si algú perd el mòbil, per entrar el primer dia i per provar la web.

- Només és a la terminal. Qui hi té accés ja pot tocar totes les dades, i no hi guanya cap poder.
- Al registre hi queda qui l'ha fet, per a qui i quan.
- El soci ha de poder entrar: no serveix per a algú que és de baixa.
- No comprova el WhatsApp: el soci haurà de fer el primer cop igualment.

### On es tanca la sessió

- Amb el botó «Surt».
- Totes les d'un soci, quan l'administrador li canvia el mòbil. També s'esborren l'identificador, els codis i els enllaços pendents.

## L'entrada va abans del catàleg

La norma diu que cap porta no es bota el catàleg. Comprovar qui és algú n'és una **excepció**, aprovada per en Pere:

> Comprovar qui és algú es fa abans del catàleg, en una peça a part. Aquesta peça només pot donar o tancar una sessió i apuntar l'identificador de WhatsApp del soci: no pot llegir ni canviar res més.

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
| Tipus, rols i seccions | El tipus, sí | L'administrador |
| Data d'alta, aportació i baixa | La data d'alta, sí | L'administrador |

- **Un soci no s'esborra:** es dona de baixa, i es pot tornar a donar d'alta.
- **Sempre hi ha d'haver un administrador que pugui entrar.** No es pot donar de baixa el darrer ni llevar-li el rol.
- **Si un soci es canvia el NIF,** val de seguida i l'administrador en veu l'avís a la seva pàgina d'inici durant 30 dies. La fitxa no queda marcada.
- **Si un soci es canvia el correu,** l'antic val fins que obre un enllaç que arriba al nou. Un correu mal escrit no el deixaria tornar a fer el primer cop.
- **Per canviar dos mòbils entre ells,** se'n buida un primer.
- **Mòbils i correus es comparen nets:** sense espais, amb el prefix del país i sense distingir majúscules. Un mòbil sense prefix és espanyol.
- **Dos socis poden tenir el mateix correu,** i l'administrador en rep un avís en desar-lo. Si cap dels dos missatges no duu telèfon, no se sap de qui és: s'ha de fer servir la porta d'emergència.

La fitxa creixerà amb taules noves per a les finques i els contractes. No s'hi prepara res ara.

## Les dades personals

Són quatre: NIF, telèfon, correu i identificador de WhatsApp.

| Qui | Què veu dels altres |
|---|---|
| Soci, comú i secció | L'àlies |
| Tresorer | L'àlies i el telèfon |
| Administrador | Tot, menys l'identificador |
| Agents | L'àlies |

De si mateix, cada soci ho veu tot menys l'identificador, que no surt enlloc.

- **Tapades sempre.** Al codi, cada una és un tipus propi que no es pot escriure ni convertir en text. Per treure'n el valor s'ha de demanar expressament, i el catàleg només ho fa si qui ho demana ho pot veure. Si algú se n'oblida, el programa no compila o surt `•••`.
- **El registre de canvis** diu qui ha fet què, a quin soci (número i àlies) i quines dades han canviat. Mai el valor d'abans ni el nou.
- **No surten mai** als missatges d'error, a les adreces web ni al xat.
- **Els agents** no poden canviar cap fitxa ni cap rol, ni simular-ho.

**El que hi perdem:** el registre no serveix per recuperar un telèfon canviat per error. S'ha de cercar a la còpia de seguretat.

**El que no protegeix:** el fitxer de dades no va xifrat per dins. Qui el pugui copiar ho veu tot.

## Decisions i alternatives

| Decisió | Alternativa descartada | Per què |
|---|---|---|
| S'hi entra pel WhatsApp | Per correu | Els socis l'usen cada dia. Com que escriuen ells primer, no fa falta cap text aprovat per Meta |
| El WhatsApp és obligatori | Poder fer-ho tot per la web sense WhatsApp | Una sola manera d'entrar és més fàcil d'explicar i de mantenir |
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
| Una fitxa té el mòbil i el correu d'una altra persona | La primera pàgina diu «Ets tu?» amb l'àlies, i res més, abans d'ensenyar les dades |
| Només en Pere pot fer enllaços d'emergència | L'acceptam: els socis esperaran |

---

# Detall per programar-ho

## On va cada peça

| Peça | Crate | Canvi |
|---|---|---|
| `Soci`, `Rol`, `TipusSoci`, `Nif`, `Telefon`, `Correu` | `espigol-domini` | Nous, amb les seves regles. No s'escriuen ni es converteixen en JSON |
| `Context { qui, porta, ara }` | `espigol-operacions` | El rep cada operació |
| `Qui::Persona { soci, alies, productor, rols, seccions }` | `espigol-operacions` | Substitueix el nom i els rols d'ara. `Rol::SociProductor` desapareix |
| `Acces` | `espigol-operacions`, mòdul `acces` | Nou. Codis, enllaços i sessions |
| Ports `Missatger` (enviar xat i correu) i `Atzar` | `espigol-operacions` | Nous. L'atzar és un port perquè les proves siguin sempre iguals |
| Taules noves i pas de versió | `espigol-adaptadors` | `sqlite.rs` |
| Entrada, sessió i pàgina de les fitxes | `espigol-portes` | La web rep el catàleg i `Acces`. El MCP només rep el catàleg |

## Qui pot fer una operació

`Permis` passa a dir, per a cada operació, qui la pot fer i què hi pot fer un agent:

| Agents | Vol dir | Exemple |
|---|---|---|
| `Consulta` | La pot fer, perquè no desa res | `any.mostra` |
| `NomesSimula` | La pot simular | `any.obre` |
| `Res` | No surt a la llista d'eines i el catàleg la rebutja | `soci.canvia` |

No hi ha cap valor per defecte: qui escriu una operació l'ha de triar.

## Operacions noves

| Operació | Qui | Agents |
|---|---|---|
| `soci.crea`, `soci.canvia`, `soci.baixa`, `soci.reactiva`, `soci.rols` | Administrador | `Res` |
| `soci.llista`, `soci.mostra` | Administrador i Tresorer | `Consulta`, amb les dades tapades |
| `dades.mostra`, `dades.canvia`, `dades.confirma` | Cadascú, només les seves | `Res` |
| `seccio.crea`, `seccio.llista` | Administrador; la llista, tothom | `Res`; la llista, `Consulta` |

- A `soci.canvia` i `dades.canvia`, una dada que no hi és no es toca, i una de buida s'esborra.
- Les operacions de `dades` no demanen de quin soci es tracta: surt del `Context`. Així ningú no pot demanar les d'un altre.
- A la web, les fitxes tenen pàgina feta a mà. Les altres surten amb el formulari automàtic.

## Les taules

La versió de les taules passa d'1 a 2. En obrir un fitxer de la versió 1, el programa en fa una còpia al costat i l'actualitza dins una sola transacció. Un fitxer més nou que el programa no s'obre.

| Taula | Columnes |
|---|---|
| `socis` | número, nom, llinatges, àlies, NIF, mòbil, correu, correu pendent, tipus, alta, aportació, baixa, identificador de WhatsApp, data de confirmació |
| `rols` | soci, rol, secció (només per al rol de secció) |
| `seccions` | codi, nom |
| `codis` | identificador de WhatsApp, soci, empremta, caduca, errors |
| `enllacos` | empremta, soci, per a què serveix (entrar o confirmar un correu), caduca, gastat |
| `sessions` | empremta, soci, caduca |
| `intents` | qui (identificador o soci), què, quan. Per comptar els límits |
| `registre` | S'hi afegeixen el número de qui ho fa, el soci afectat i les dades que han canviat |

Els registres de la versió 1 es queden com estan. Les files caducades de `codis`, `enllacos`, `sessions` i `intents` s'esborren quan algú entra.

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
- Els missatges s'envien després de desar. Si l'enviament falla, el soci torna a escriure «entrar».
- El port del magatzem per a `Acces` només té les taules de l'entrada, i de la fitxa, el que fa falta per reconèixer algú. Així no pot canviar res més.

## La web

- **Galeta de sessió:** `HttpOnly`, `SameSite=Lax` i `Secure`. En aquest ordinador, sense HTTPS, va sense `Secure`.
- **Totes les pàgines** demanen sessió, menys `/entra/…` i els fitxers d'estil. Sense sessió, la web diu: «Escriu *entrar* al WhatsApp d'Espígol».
- **`/entra/…`** envia `Referrer-Policy: no-referrer` i `Cache-Control: no-store`, i el programa no n'escriu mai l'adreça enlloc.
- **Les dades personals** només viatgen dins formularis enviats amb POST.
- `espigol web` ja no demana `--persona`. Continua escoltant només en aquest ordinador fins al #27.

## La terminal

- `--persona` passa a ser l'àlies o el número d'un soci que existeixi. Hi continua fent d'administrador.
- **El primer administrador:** si no hi ha cap soci, `espigol soci crea … --rol administrador` no demana `--persona`. Al registre hi surt «terminal».
- **`espigol xat`** és el WhatsApp de mentida: escrius com si fossis un telèfon i veus què contesta, amb els correus inclosos. Només funciona des de la terminal; no hi ha cap adreça web que faci el mateix.

## Proves

| Prova | Falla si… |
|---|---|
| Dades tapades | Les dades d'un soci inventat surten a cap resposta als agents, al registre, a un error o a una adreça |
| Cada rol | Algú veu o canvia el que la taula d'aquest document no li permet |
| Primer cop | Amb els mòbils canviats, entra algú |
| Número reaprofitat | Un identificador nou amb un telèfon conegut entra sense codi |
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
| `docs/producte.md` | La fitxa, qui veu què, el tipus de soci separat dels rols |
| `docs/arquitectura.md` | «Qui és cadascú», l'excepció del catàleg, les dades tapades i la porta d'emergència |
| `README.md` | Com s'entra a la web per provar-la |
| `CLAUDE.md` | L'excepció a la regla del catàleg |

## Els tiquets

| Ordre | Tiquet | Què hi entra |
|---|---|---|
| 1 | Nou: fonaments | `Context`, permisos dels agents, dades tapades, registre sense valors i pas de versió de les taules |
| 2 | Nou: fitxes i rols | Operacions de soci i secció, la pàgina de la fitxa i la llista |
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
5. Un correu nou no val fins que es comprova.
6. La pàgina «Ets tu?».
7. `espigol xat`, el WhatsApp de mentida.
8. Els agents no poden ni simular canvis a les fitxes.

## Per comprovar abans del #28

- Que Meta envia l'identificador a tots els missatges, també quan hi ha telèfon.
- Si l'identificador canvia quan algú canvia de número.
