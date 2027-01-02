# Registre de canvis i còpies de seguretat

Com es veu qui ha canviat què, com es fan les còpies de seguretat i com es recuperen. És el disseny del tiquet [#26](https://github.com/pjover/espigol/issues/26).

**Estat:** aprovat per en Pere el 2 de gener de 2027 i revisat per cinc lectors que no coneixien el projecte.

## El problema

Espígol apunta qui fa cada canvi, però ningú no ho pot veure, i no diu què hi havia abans. Tampoc no es fa cap còpia de les dades: si l'ordinador es romp, es perd tot. Les dues coses han d'estar resoltes abans que hi entrin dades de veres.

## En poques paraules

1. El registre diu què hi havia abans i què hi ha ara. El veuen l'administrador i el Tresorer.
2. Una ordre fa una còpia tancada amb una clau. S'ha d'executar cada dia. La màquina la pot tancar, però no la pot obrir.
3. La clau que obre la té en Pere, i n'hi ha una d'impresa dins un sobre tancat a la cooperativa.
4. Si s'ha espanyat una part, es compara la còpia amb les dades d'ara i es tria què es desfà.
5. Si s'ha perdut tot, es recupera la còpia sencera. Cap soci no ha de repetir el primer cop.
6. Cada 6 mesos en Pere assaja que una còpia s'obre de veres.

**No hi entra:** programar la còpia de cada dia i dur-la fora de la màquina, que és el #27. **Fins llavors, si es romp la màquina es perden també les còpies.** Tampoc no hi entren els avisos per correu (#28), i comparar les dades dels anys, que encara no en tenen cap que es pugui canviar.

## Paraules

| Paraula | Què vol dir |
|---|---|
| Registre de canvis | La llista de qui ha canviat què, i quan |
| Agent | Un programa d'intel·ligència artificial que fa servir Espígol |
| El primer cop | El que fa un soci quan entra per primera vegada: escriure un codi que li arriba per correu i repassar les seves dades |
| Avís del NIF | El que veu l'administrador quan un soci s'ha canviat el NIF |
| La màquina | L'ordinador on Espígol funciona cada dia |
| Clau que tanca | Serveix per fer còpies. Si algú la veu, no passa res |
| Clau que obre | Serveix per llegir les còpies. És secreta |
| Postquàntic | Que resisteix també els ordinadors quàntics |
| Comprovada | La màquina ha vist que les dades són bones i que el fitxer tancat és sencer |
| Assajada | En Pere l'ha oberta amb la seva clau |
| Empremta | Un resum d'un text o d'un fitxer. Si canvia una sola lletra, canvia |
| Catàleg | La llista de tot el que es pot demanar al programa. Mira els permisos i apunta els canvis |
| Adjunts | Els PDF i les fotos. Encara no n'hi ha |

## El registre

### Què s'hi veu

> **02/01/2027 17:40** · Biel · web · Les meves dades · soci #2 Biel
>
> | Dada | Abans | Ara |
> |---|---|---|
> | Nom | Biel | Gabriel |
> | NIF | 00000000T | 12345678Z |

- Primer hi surten els canvis més nous, de 50 en 50, amb un enllaç als més antics.
- Es pot triar un soci. Llavors hi surten els canvis **fets a la seva fitxa**, els faci qui els faci.
- L'hora és la de les Illes Balears.
- El veuen l'administrador i el Tresorer, sencer. Els agents, no.

El valor de cada dada hi surt amb paraules clares:

| Cas | Què diu |
|---|---|
| No hi havia res | «buit» |
| El valor ha caducat | «esborrat: fa més de 12 mesos» |
| El canvi és d'abans d'aquesta feina | «llavors no es desava» |
| S'ha desat sense canviar res | «no ha canviat cap dada» |

### Què no s'hi desa mai

L'identificador de WhatsApp, els codis i els enllaços. Quan un WhatsApp es comprova o es desfà, el registre només diu «WhatsApp comprovat: no → sí», o a l'inrevés.

### Els 12 mesos

Els valors del NIF, del mòbil i del correu duren 365 dies. Després:

- La pàgina ja no els ensenya, encara que no s'hagin esborrat.
- La còpia de cada dia els esborra de veres, abans de copiar. La línia hi queda.

**Dins les còpies, un valor normalment pot durar fins a uns 24 mesos:** una còpia mensual feta just abans d'esborrar-lo viu 12 mesos més. Dura més si les còpies velles no s'esborren, pels motius que es diuen més avall. Només el pot llegir qui té la clau.

Els altres valors no s'esborren mai. Això inclou el nom, els llinatges i l'àlies.

### El Tresorer

Podrà obrir la llista de socis, les fitxes senceres i el registre. Continua sense poder canviar cap fitxa. Els avisos del NIF i de les còpies els veu només l'administrador.

## Les claus

Totes dues són postquàntiques, com mana la norma del programa. Es fan un sol cop, a l'ordinador d'en Pere, amb l'eina oficial d'`age`, versió 1.3 o més nova. S'ha de fer **fora de qualsevol carpeta sincronitzada**, com Dropbox, perquè allà un fitxer esborrat encara es pot recuperar:

```
mkdir -m 700 ~/claus-espigol && cd ~/claus-espigol
age-keygen -pq -o clau-que-obre.txt
age-keygen -y clau-que-obre.txt > clau-que-tanca.txt
```

| Clau | On va |
|---|---|
| La que tanca | A la màquina |
| La que obre | Al gestor de contrasenyes d'en Pere, i impresa dins el sobre. Després se n'esborra la carpeta |

- **La que obre no va mai** a la màquina, a una carpeta sincronitzada, al xat amb un agent ni a aquest repositori.
- És una línia de 77 lletres i números: es pot tornar a escriure a mà des del paper.

**Canviar la clau:**

- **Per rutina:** es conserva també la vella, al sobre i al gestor, mentre quedi cap còpia tancada amb ella.
- **Perquè algú l'ha vista:** la vella encara obre les còpies velles. Es fa una còpia amb la clau nova, s'assaja, i llavors s'esborren les velles a tots els llocs on n'hi hagi.

### El sobre

Hi va la clau impresa i dues pàgines:

| Pàgina | Per a qui | Què diu |
|---|---|---|
| 1 | Qualsevol | Quan s'ha d'obrir el sobre, a qui s'ha de telefonar, on són les còpies, i que la clau no s'ha d'enviar mai per xat ni per correu |
| 2 | Una persona que hi entengui | Les ordres, una per una, per obrir una còpia **amb Espígol o sense**. Quina versió d'`age` fa falta. D'on es treu el programa. Com es torna a posar en marxa. Què s'ha d'esborrar en acabar |

La pàgina 2 també diu **què no és dins la còpia**: l'accés a la màquina, la clau que tanca, la configuració i les contrasenyes d'altres serveis.

En aquest repositori hi haurà el text amb els espais en blanc. El full complet, amb els llocs i les adreces, no hi va: és públic.

**La prova del sobre:** en Pere segueix el full sencer, amb dades inventades, i **escriu la clau a mà des del paper**. Així se sap que està ben impresa. Llavors es tanca.

## Fer una còpia

```
espigol --dades FITXER copia fes --a CARPETA --clau clau-que-tanca.txt
```

1. Obre el fitxer de dades. Si no hi és, si no té cap soci, si és d'una altra versió o si no existeix la carpeta de destí, s'atura. **No crea res.**
2. Esborra del registre els valors caducats. Si això falla, avisa i continua: val més tenir còpia.
3. Demana a SQLite una còpia neta. Els socis poden continuar fent feina mentrestant.
4. De la còpia, en treu les sessions, els enllaços i els codis, i hi deixa escrit que **falta repassar-la**.
5. Mira que la còpia sigui bona: que no estigui rompuda i que quadri amb ella mateixa.
6. La posa amb els adjunts dins un sol paquet, i el tanca.
7. Obre el paquet i mira que sigui idèntic al que hi ha posat. Com ho fa sense la clau, és aquí davall.
8. Li posa el nom definitiu, i apunta a les dades que s'ha fet.
9. Esborra les còpies que sobren. Si això falla, avisa, però la còpia nova val.

Si falla qualsevol altre pas, l'ordre acaba amb error, no s'apunta cap còpia i no se n'esborra cap de vella. No té simulació: si en tengués, la feina de cada nit podria semblar bona sense copiar res.

**Com la torna a obrir, si no té la clau.** Cada còpia es tanca amb dues claus: la d'en Pere i una de provisional, que només existeix dins la memòria mentre dura l'ordre. Serveix per veure cada nit que el paquet s'obre de veres, i s'oblida. Això **no** demostra que la clau d'en Pere sigui la bona: per a això hi ha l'assaig.

### Quines còpies es conserven

- La darrera de cada un dels 7 darrers **dies que tenen còpia**.
- La darrera de cada una de les 4 darreres **setmanes que en tenen**.
- La darrera de cada un dels 12 darrers **mesos que en tenen**.

Una mateixa còpia pot comptar per a més d'un grup. Els dies, les setmanes (de dilluns a diumenge) i els mesos són en hora universal, com el nom del fitxer. Com que només compten els dies amb còpia, si se'n deixen de fer no se n'esborra cap.

**No se n'esborra cap en dos casos:**

- **Encara no s'ha assajat cap còpia amb la clau d'ara.** Fins llavors no se sap si serveixen.
- **Hi ha menys socis, o menys anys, que en qualsevol còpia apuntada.** No s'esborren mai, i per tant alguna cosa ha anat malament. La còpia nova es desa, però es continua sense esborrar-ne cap, i l'administrador ho veu a la web.

## Recuperar

### El que es fa sempre

1. Es du la còpia a l'ordinador d'en Pere. Normalment, la més nova.
2. S'executa aquesta ordre, amb una carpeta nova fora de qualsevol lloc sincronitzat:

   ```
   espigol copia recupera FITXER.age --a ~/recuperada
   ```

3. L'ordre demana la clau. S'hi enganxa des del gestor, o s'escriu des del paper. No surt a la pantalla ni queda en cap fitxer.
4. En acabar diu de quin dia és la còpia, quants socis, anys i adjunts hi ha, i un **codi de sis lletres** per a l'assaig.
5. Es fa la feina: una part, tot o l'assaig.
6. S'esborra la carpeta, **als dos ordinadors** si s'ha duit a la màquina. Té dades sense tancar.

L'ordre no necessita cap fitxer de dades ni dir qui ets. Posa la còpia al dia si és d'una versió més vella. Si la carpeta ja existeix, s'atura. Si sap que una còpia anterior tenia més socis, avisa que se'n provi una de més vella.

### Una part

Serveix quan les dades d'ara hi són, però n'hi ha de malament. La carpeta es du a la màquina per una connexió segura, i allà:

```
espigol --dades FITXER --persona 1 copia compara ~/recuperada --soci 2
```

`--persona` és qui fa l'ordre, i `--soci`, la fitxa que es mira.

> **Soci #2 · Biel.** Còpia del 28/12/2026
>
> | Canvi | Dada | A la còpia | Ara |
> |---|---|---|---|
> | `llinatges` | Llinatges | Inventat | Inventta |
> | `mobil` | Mòbil | +34600333444 | +34600999888 |
> | `rols` | Rols | comú | comú, Tresorer |
>
> Si desfàs `mobil`, en Biel haurà de tornar a fer el primer cop.
>
> Per desfer, repeteix l'ordre amb els canvis que vulguis: `--versio 7 --desfes llinatges,mobil,rols`

- Sense `--confirma` només ho simula.
- Sense `--soci`, diu quins socis són diferents. Es desfà un soci cada vegada.
- **Desfer és un canvi normal.** Fa servir «Canviar una fitxa» i «Donar o llevar rols». Passa les mateixes comprovacions i surt al registre.
- **O es desfà tot el que s'ha triat, o res.**
- El número de versió fa que, si algú ha canviat la fitxa després que la miràs, l'ordre s'aturi.
- Si un mòbil, un NIF o un àlies ara és d'un altre soci, l'ordre diu de qui. S'ha d'arreglar primer aquell.
- **La baixa no es desfà aquí.** Si és diferent, l'ordre ho ensenya i diu quina operació s'ha de fer servir. Si només canvia la data, primer «Tornar a donar d'alta» i després «Donar de baixa».
- El WhatsApp comprovat no es compara ni es recupera mai.
- Si falta un soci o un any que era a la còpia, l'ordre avisa que fa falta recuperar-ho tot.

**Per a un error petit sovint no farà falta:** el registre ja diu què hi havia abans.

### Tot

Serveix quan s'han perdut les dades, o quan hi falten socis o anys. **Es perd tot el que s'ha fet després de la còpia.**

1. S'aturen la web i la còpia de cada dia.
2. Si encara hi ha el fitxer vell, es mou a una altra carpeta amb els dos que l'acompanyen, acabats en `-wal` i `-shm`. Si quedassin allà, espanyarien el nou.
3. Es posa `dades.db` **al mateix lloc i amb el mateix nom** que el vell. Així la còpia de cada dia continua copiant el que toca. Els adjunts, igual.
4. S'engega la web. A tothom li surt «Espígol està tancat mentre es repassen les dades».
5. L'administrador ho repassa: `espigol --dades FITXER --persona 1 copia repassa`. Ensenya el dia de la còpia, i el mòbil, els rols i la baixa de cada soci.
6. Corregeix el que calgui amb les ordres de sempre. Per exemple: `espigol --dades FITXER --persona 1 soci canvia --soci 2 --mobil "" --confirma`.
7. Repeteix l'ordre del pas 5 amb `--confirma`. Queda al registre, i la web s'obre.
8. Fa una còpia nova a mà, **torna a engegar la còpia de cada dia**, i avisa els socis de quin dia són les dades.
9. Quan tot funciona, esborra el fitxer vell que s'havia mogut al pas 2.

Els WhatsApp comprovats es conserven. Les sessions no hi són: cada soci ha d'escriure «entrar», com fa cada 7 dies.

**El risc que hi queda:** si es va treure un mòbil robat després de fer la còpia, torna a ser bo. Ho ha de recordar l'administrador en el pas 6.

## L'assaig

Cada 6 mesos, i sempre que es canviï la clau:

1. En Pere agafa una còpia **de fora de la màquina**, i la recupera al seu ordinador. Així es prova tot el camí.
2. Mira que els números siguin els que toquen, i esborra la carpeta.
3. Escriu el codi de sis lletres a la pàgina «Còpies de seguretat».

El codi només és dins la còpia tancada. Si és bo, és que la clau d'en Pere l'ha oberta de veres. Serveix el de qualsevol còpia apuntada amb la clau d'ara. Si no el reconeix, es fa una còpia nova i es torna a provar.

**No hi poden entrar dades de veres fins que s'hagi fet un assaig així.** Per tant, abans ha d'estar fet el #27.

## Els avisos

Surten a la pàgina d'inici de l'administrador:

| Quan | Què diu |
|---|---|
| No s'ha fet mai cap còpia | «Encara no s'ha fet cap còpia de seguretat» |
| La darrera té més de 36 hores | «Fa 3 dies que no es fa cap còpia de seguretat» |
| Hi ha menys socis o anys que en una còpia anterior | «Falten dades. No s'esborra cap còpia vella» |
| No s'ha assajat mai amb la clau d'ara, o fa més de 6 mesos | «Toca assajar una còpia» |

La pàgina «Còpies de seguretat» ensenya la darrera còpia, quants socis i anys té, el darrer assaig i aquests avisos. Diu «feta **en aquesta màquina**». Saber si ha arribat a fora és feina del #27.

## Decisions i alternatives

| Decisió | Què s'ha descartat, i per què |
|---|---|
| Recuperar per parts | Recuperar-ho sempre tot, i que tothom repeteixi el primer cop: molesta els socis per un error que potser és d'un de sol |
| Desfer amb les operacions que ja hi ha | Escriure directament a la base de dades: es botaria les comprovacions i el registre |
| Comparar a la terminal | Una pàgina web: s'hi hauria de pujar una còpia sense tancar. És per a pocs dies, i per a una sola persona |
| Desfer un soci cada vegada | Tots de cop: amb mòbils o NIF canviats entre dos socis, l'ordre importaria |
| Demanar la clau per pantalla | Llegir-la d'un fitxer: és fàcil oblidar-se d'esborrar-lo |
| La clau amb l'eina oficial | Una ordre nostra: l'eina ja ho fa, i el sobre la necessita igualment |
| Un paquet `tar` dins `age` | Un format nostre: sense Espígol no es podria obrir |
| Els valors en una taula a part | Posar-los a la llista de camps: rompria l'avís del NIF, que la llegeix |
| Apuntar les còpies a les dades | Mirar la carpeta: la web no l'ha de veure |
| Còpies senceres | Només el que ha canviat: més difícil de recuperar. Si els adjunts arriben a ocupar molt, es tornarà a mirar |

**La segona excepció al catàleg.** La primera és entrar al programa. Ara, tampoc no hi passen fer una còpia, obrir-la ni repassar-la: només es poden demanar a la terminal. Els canvis que es desfan sí que hi passen. El motiu tècnic és al detall.

## Riscs

| Risc | Què hi feim |
|---|---|
| Es perd la clau que obre | N'hi ha dues còpies en dos llocs |
| Algú obre el sobre | Pot llegir totes les còpies. El sobre tancat permet veure si s'ha obert. Si passa, es canvia la clau i s'esborren les còpies velles |
| Desfer rols deixa el programa sense administrador | La simulació ho avisa. La terminal sempre ho pot arreglar |
| Un fitxer sense tancar queda oblidat | El provisional de la còpia s'esborra sempre, també si falla, i en començar es lleven els que hagin quedat d'un tall de llum. El de recuperar l'ha d'esborrar una persona |
| La llibreria `age` amb claus postquàntiques té un mes | S'ha provat amb l'eina oficial en els dos sentits. Una prova automàtica ho repeteix, i l'assaig també |
| Algú posa una còpia falsa | La clau que tanca no diu qui l'ha feta. Repassar els rols en recuperar-ho tot ajuda a veure-ho |
| Qui té la terminal diu que és un altre | El registre serveix per trobar errors, no contra qui porta la màquina |

---

# Detall per programar-ho

## El que ja s'ha provat

El 2 de gener de 2027, amb dades inventades:

| Prova | Resultat |
|---|---|
| `age` 0.13.0 sense `default-features` té `age::pq` i no té les claus antigues | Sí. Una clau antiga dona error |
| Un fitxer tancat amb dues claus postquàntiques s'obre amb cada una | Sí |
| Amb una altra clau, amb el fitxer tallat o amb un bit canviat | Error en tots tres casos |
| L'eina oficial (`age` 1.4.0) obre el que fa la llibreria, i a l'inrevés | Sí, en els dos sentits |
| 200 MB | 0,4 segons |
| `VACUUM INTO` mentre un altre escriu | Funciona, i copia només el que ja s'havia desat |
| `VACUUM INTO` dins una transacció | Error de SQLite |

## On va cada peça

| Peça | On |
|---|---|
| Quines còpies es conserven | `domini/src/copies.rs`. Funció pura: rep dates i diu quines sobren |
| Valors del registre, `registre.mostra`, `copia.mostra`, `copia.provada` | `operacions/src/registre.rs` i `operacions/src/copies.rs` |
| Comparar dues fitxes i dir quines operacions ho desfan | `operacions/src/copies.rs`. Rep dos catàlegs: el de la còpia i el d'ara |
| Executar unes quantes operacions dins una sola transacció | `Cataleg::executa_totes`, a `cataleg.rs`. Una línia al registre per a cada una |
| Repassar una còpia recuperada | `operacions/src/copies.rs`, fora del catàleg. S'apunta com a `copia.repassa` |
| Tancar la web mentre falta repassar | `Acces`, a cada petició i a cada missatge. No basta mirar-ho en engegar |
| `VACUUM INTO`, `tar` i `age` | `adaptadors/src/copia.rs` |
| Les ordres `copia fes`, `recupera`, `compara` i `repassa` | `portes/src/cli.rs`, i es criden des de `espigol/src/main.rs` |

**Per què no van pel catàleg:** el catàleg ho fa tot dins una transacció, i SQLite no deixa fer `VACUUM INTO` des de dins. A més, `recupera` ha de funcionar sense dades.

`cli::llegeix` ha de demanar `--dades` a totes les ordres menys a `recupera`. `main.rs` ha de mirar quina ordre és **abans** d'obrir les dades. `recupera` no n'obre cap. `fes` les obre amb `MagatzemSqlite::obre_existent`, que no crea el fitxer ni en canvia les taules. El magatzem ho ha de recordar, perquè obre una connexió nova per a cada transacció. Les altres, com ara.

`copia.mostra` i `copia.provada` són del catàleg i les altres no, però a la terminal totes són dins el grup `copia`. El generador d'ordres ha de posar les quatre fixes dins el mateix grup, i mirar-les abans que les del catàleg.

Llibreries noves: `age` (`=0.13.0`, `default-features = false`), `tar`, `rpassword` per demanar la clau sense ensenyar-la, i `jiff` per ensenyar l'hora de les Illes. `jiff` ja hi és, perquè el fa servir `rmcp`.

### Què canvia del que ja hi ha

| Fitxer | Tiquet | Canvi |
|---|---|---|
| `ports.rs`, `sqlite.rs` i el magatzem en memòria de `proves.rs` | 1 i 2 | Llegir el registre, esborrar valors caducats, llegir i apuntar còpies, marcar-ne una com a assajada, i mirar o llevar `recuperada` |
| `cataleg.rs` | 1 i 3 | `valors` a `Apunt`. L'operació que escriu ha de dir expressament què apunta, encara que sigui «cap». `executa_totes` |
| `informe.rs` i les plantilles | 1 | Un informe pot dur seccions, cada una amb títol, columnes i files. Ara només té dues columnes |
| `soci.rs`, `dades.rs`, `any.rs`, `acces.rs` | 1 | Els valors de cada operació |
| `web.rs` | 1 i 2 | Les pàgines noves, amb «Tots» per no triar cap soci. El camp `versio` només s'exigeix a les pàgines que en tenen |
| `acces.rs` i `web.rs` | 2 | `Acces::tancat`, que es mira abans que res: a cada petició, també sense sessió, a les pàgines de l'enllaç i a cada missatge |
| `cli.rs`, `main.rs` | 2 i 3 | Les ordres noves |

Mentre la web és tancada, `acces enllac` funciona, però l'enllaç no deixa entrar fins que s'obre. El MCP continua igual: només consulta, i dels socis no en veu res més que l'àlies.

## Les taules

Versió 4, amb el registre:

```sql
ALTER TABLE registre ADD COLUMN amb_valors INTEGER NOT NULL DEFAULT 0;
CREATE TABLE registre_valors (
    apunt    INTEGER NOT NULL REFERENCES registre (id),
    camp     TEXT NOT NULL,
    abans    TEXT,
    ara      TEXT,
    personal INTEGER NOT NULL,
    PRIMARY KEY (apunt, camp)
) STRICT;
```

Versió 5, amb les còpies. Va a part perquè surt en una *pull request* diferent:

```sql
CREATE TABLE copies (
    quan          INTEGER PRIMARY KEY,
    socis         INTEGER NOT NULL,
    anys          INTEGER NOT NULL,
    clau          TEXT NOT NULL,
    codi_empremta TEXT NOT NULL,
    assajada      INTEGER
) STRICT;
CREATE TABLE recuperada (
    unica    INTEGER PRIMARY KEY CHECK (unica = 1),
    copia_de INTEGER NOT NULL
) STRICT;
```

- `registre.entrada` no canvia: `darrers_canvis` hi llegeix `camps`.
- `amb_valors` és 1 a les línies noves. Una línia sense valors que el té a 0 diu «llavors no es desava». Si el té a 1 i és d'una operació que apunta dades, «no ha canviat cap dada». Si és de les que no n'apunten cap, només surt el títol.
- `abans` i `ara` són el text que s'ensenya. `NULL` vol dir «buit».
- `personal` és 1 per al NIF, el mòbil i el correu. Caducar és posar `abans` i `ara` a `NULL`. Si una línia personal té més de 365 dies, es diu «esborrat» encara que hi quedi el valor.
- `secure_delete` s'engega a totes les connexions, també a la que treu les sessions i els codis de la còpia. Després de caducar valors es buida el fitxer WAL. Si està ocupat, es torna a provar, i si no es pot, s'avisa.
- `copies.clau` és l'empremta SHA-256 de la clau que tanca. Per a la web, «la clau d'ara» és la de la darrera còpia apuntada. Per a `copia fes`, la que se li dona.
- `recuperada` té una fila mentre falta repassar. L'escriu `copia fes` **dins la còpia**, amb `INSERT OR REPLACE`. Per això, una còpia oberta sense Espígol també arriba tancada.

## Què apunta cada operació

`Anotacio` i `Apunt` tenen un camp nou, `valors`: una llista de camp, abans, ara i si és personal. El seu `Debug` no els ensenya mai.

| Operació | Valors |
|---|---|
| `soci.crea` | Cada dada emplenada, amb «abans» buit |
| `soci.canvia`, `dades.canvia` | Les dades que canvien. Si canvia el mòbil, també «WhatsApp comprovat», si ho estava |
| `soci.rols` | «Rols», amb la llista sencera d'abans i la d'ara |
| `soci.baixa`, `soci.reactiva` | «De baixa», amb la data. La baixa, també «WhatsApp comprovat», si ho estava |
| `acces.whatsapp` | «WhatsApp comprovat: no → sí». Si ja ho estava amb un altre, cap |
| `any.obre` | Cada dada de l'any nou, amb «abans» buit |
| `acces.enllac`, `copia.provada`, `copia.repassa` | Cap. Surten amb el títol: «Fer un enllaç d'emergència», «Assajar una còpia» i «Repassar una còpia recuperada» |

`acces.whatsapp` surt com a «Comprovar el WhatsApp». Una operació nova que escrigui i no digui què apunta no compila.

## Operacions noves i permisos

| Operació | Qui | Escriu | Agents | Pàgina |
|---|---|---|---|---|
| `registre.mostra` (soci i «abans de», opcionals; «abans de» és el número d'una línia) | Administrador i Tresorer | No | No | Pròpia: s'obre ja plena |
| `copia.mostra` | Administrador | No | No | Pròpia, amb el camp per al codi |
| `copia.provada` (codi) | Administrador | Sí | No | La mateixa. Es desa d'un sol cop, sense confirmar |
| `soci.llista`, `soci.mostra` | S'hi afegeix el Tresorer | No | No | Les que ja hi ha |

- `soci.llista` només diu qui s'ha canviat el NIF si ho demana un administrador.
- `copia.provada` compara el codi amb totes les còpies apuntades amb la clau d'ara. La clau escrita a mà es passa a majúscules i sense espais abans de llegir-la. El codi té sis lletres sense les que es confonen, i es fa amb `Atzar`.

## El paquet

`espigol-AAAA-MM-DD-HHMMSS.age`, amb l'hora universal. Dins hi ha un `tar`:

| Fitxer | Què és |
|---|---|
| `copia.json` | Format (1), quan s'ha fet, versió del programa i de les taules, quants socis i anys, codi de l'assaig, i l'empremta de cada fitxer |
| `dades.db` | La base de dades |
| `adjunts/` | Els adjunts. De moment sempre és buida: on es desen es decidirà amb el primer tiquet que en tengui |

- Primer es copien les dades i després els adjunts. Un adjunt desat no es canvia ni s'esborra mai. Així no en pot faltar cap que les dades anomenin.
- Mentre es fa, es diu `.provisional`. Es força que quedi escrit al disc abans de tornar-lo a obrir, i la carpeta, després de canviar-li el nom.
- Un fitxer de bloqueig evita dues còpies alhora.
- El fitxer de dades provisional es desa a la carpeta de les dades, només llegible per a qui executa el programa.
- En esborrar còpies velles, només es miren els fitxers que tenen exactament aquest nom.
- `recupera` també fa feina dins una carpeta `.provisional`, només llegible per a qui l'executa, i li canvia el nom al final. Avisa si la ruta sembla sincronitzada.
- En recuperar es llegeix el paquet fins al final, perquè és allà on `age` diu si està tallat.
- En recuperar, només s'accepten aquests tres noms, i es rebutja qualsevol enllaç o ruta que surti de la carpeta.

## Comparar i desfer

`compara` obre la còpia amb un segon `Catàleg` i demana `soci.mostra` als dos. Cada camp diferent és un canvi.

| Canvi | Operació que el desfà |
|---|---|
| Nom, llinatges, àlies, NIF, mòbil, correu, tipus, alta, aportació | Un sol `soci.canvia` |
| Rols | `soci.rols` |
| De baixa | Cap. Es diu si toca `soci.baixa` o `soci.reactiva` |

- Van totes dues dins `executa_totes`: la simulació és fidel, i no es pot quedar a mitges.
- La primera duu la versió que s'ha escrit amb `--versio`. La segona no en duu, perquè és dins la mateixa transacció.
- `executa_totes` fa per a cada operació les mateixes comprovacions que `executa`.
- Es comparen els nou camps de `soci.canvia`, els rols i la baixa. Mai `versio` ni `whatsapp_comprovat`.
- Un camp buit a la còpia s'ha de passar com a `""`. Per a `soci.canvia`, `null` vol dir «no ho toquis».
- Els rols es passen com a text separat per comes.

Quan hi hagi dades noves, com les previsions, cada tipus haurà de dir com es compara i quines operacions el desfan.

## Proves

**La que diu que està bé:**

> Feim una còpia amb dades inventades, l'obrim en una carpeta nova, i els socis, els rols, els anys, el registre i els adjunts són iguals. Hi falten, expressament, les sessions, els enllaços i els codis.

| Grup | Què es comprova |
|---|---|
| Registre | Cada cas de la taula de paraules clares. Als 364 dies el valor hi és, i als 366 no, ni a la pàgina ni, després de copiar, dins el fitxer |
| Permisos | El Tresorer veu la llista, les fitxes i el registre, i no pot canviar res. Un agent no en veu res |
| Avís del NIF | Continua sortint, i només a l'administrador |
| Fer còpies | Fitxer que no existeix, sense socis o d'una altra versió: error, i no es crea res. Una sessió oberta no surt a la còpia |
| Quines es conserven | Amb `proptest`: mai no s'esborra la més nova, mai no en queden més de 23, i sense còpies noves no se n'esborra cap |
| No esborrar | Sense assaig no se n'esborra cap. Amb menys socis, tampoc, ni el primer dia ni el segon |
| Obrir | Clau equivocada, fitxer tallat, carpeta que ja existeix, paquet amb una ruta que surt de la carpeta |
| Eina oficial | Un fitxer petit fet amb `age` 1.4.0 i una clau de mentida, desat amb les proves, s'obre amb el programa |
| Comparar | Cada fila de la taula de desfer. Si falla la segona operació, la primera no queda. Una fitxa canviada entre mirar i desfer l'atura. Un mòbil que ara és d'un altre diu de qui és. Un camp buit a la còpia torna a quedar buit |
| Recuperar-ho tot | La web és tancada fins que s'ha repassat, també si la còpia s'ha obert sense `recupera` i si la web ja estava engegada. El WhatsApp comprovat hi continua. Una còpia feta mentre falta repassar també es pot recuperar |

**Dues proves que ja hi ha s'han de canviar,** i en Pere hi està d'acord: `el_registre_diu_que_ha_canviat_i_mai_quin_valor` i `nomes_l_administrador_toca_les_fitxes`. Comproven les regles velles. La segona fallarà tota sola. La primera potser no, perquè només mira els camps: se li ha de canviar el nom i fer-li mirar els valors.

## Ordre de la feina

| Tiquet | Què | Com sabrem que està bé |
|---|---|---|
| **#26** | El registre: valors, pàgina i permisos del Tresorer | Es canvia una fitxa a la web i es veu l'abans i l'ara |
| **Nou: Còpies de seguretat** | Fer còpies, recuperar-ho tot, repassar, assajar, els avisos, esborrar les que sobren i el full del sobre | La prova de més amunt, i en Pere segueix el full sencer |
| **Nou: Desfer canvis amb una còpia** | Comparar i desfer | Es desfà un canvi triat, i els altres hi queden |

Cada tiquet és una *pull request*. El #27 depèn del segon. El tercer no atura res: es pot fer després.

## Què canvia als documents

- `producte.md`: un apartat curt sobre les còpies, els 24 mesos, i que els agents no veuen el registre.
- `arquitectura.md`: la segona excepció al catàleg, les llibreries noves, i que «sempre postquàntic» val per al que Espígol xifra. A les connexions amb altres, es fa servir sempre que l'altra banda ho permeti.
