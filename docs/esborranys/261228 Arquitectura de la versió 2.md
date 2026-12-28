# Arquitectura de la versió 2

Espígol porta els doblers dels ajuts anuals de la Cooperativa d'Estellencs: què vol comprar cada soci, què avança, quina part paga l'ajut i què se li torna. Aquest document explica **com està fet per dins**: quines peces té, qui parla amb qui i què no pot fer cadascuna. Què ha de fer i en quin ordre és al [pla (#8)](https://github.com/pjover/espigol/issues/8), i les regles, a la [comparació amb la v1](../dissenys/261227%20Comparació%20de%20l'esquema%20amb%20la%20v1.md).

Es farà en **Rust**. Abans volíem fer-lo en Rattle, un llenguatge experimental que permet *demostrar* que un càlcul compleix les seves regles. Queda per a una altra ocasió.

**Estat:** decidit per en Pere el 28 de desembre de 2026 i revisat per lectors que no coneixien el projecte. El que falta és a «Què queda per confirmar».

## En poques paraules

1. **Al centre hi ha un catàleg d'operacions.** La CLI, el MCP, la web i el WhatsApp són portes iguals cap al mateix lloc.
2. **La web va dins el mateix programa** i fa servir el catàleg directament. Cada operació surt ja amb la seva pàgina.
3. **Els càlculs són funcions pures:** reben les dades i tornen un resultat, sense tocar mai on es desen.

## Paraules

| Paraula | Què vol dir |
|---|---|
| Operació | Una cosa que es pot demanar al programa: «crea una previsió», «fes l'informe» |
| Catàleg | La llista de totes les operacions, amb les dades que demanen i les que tornen |
| Arquitectura hexagonal | Els càlculs van al centre i no saben res de fora. El que és extern s'hi endolla |
| Domini | La part amb les regles i els càlculs de la cooperativa |
| Porta | Per on s'entra al programa: CLI, MCP, web o WhatsApp. No és el mateix que un port |
| Port | La forma de l'endoll: «necessit algú que desi un any». En Rust, un *trait* |
| Adaptador | El que s'hi endolla: el magatzem de dades, el generador de PDF, el correu, el WhatsApp |
| Injecció de dependències | Donar a cada peça els endolls que necessita quan s'engega el programa, en lloc que se'ls cerqui ella |
| CLI | Les ordres que s'escriuen a la terminal |
| MCP | La manera com un agent (Claude, per exemple) fa servir el programa |
| Crate | Una peça de codi Rust que es compila a part |
| API | La manera com un altre programa pot demanar coses al nostre per la xarxa |
| JSON | Una manera d'escriure dades en un fitxer de text, que es pot llegir i editar |
| SQLite | Una base de dades que és un sol fitxer, sense cap programa a part |
| Transacció | Un grup de canvis que es desen tots o no se'n desa cap |
| Previsió i CP | Una despesa que es vol fer durant l'any, i el seu codi (`CP27001`) |
| Interruptor de l'any | El que l'any permet fer en cada moment, com crear previsions o afegir factures |
| Rol | Què pot fer cadascú: soci productor, comú, secció, Tresorer o administrador |

## D'on partim

### La primera idea d'en Pere

Tot havia de passar per una API HTTP. Les decisions 1, 2 i 3 ho van canviar.

```mermaid
flowchart TD
  W[Web] --> H[Endpoints HTTP/REST]
  H --> L[Capa lògica amb ordres CLI]
  M[MCP] --> L
  L --> P[Ports] --> A[Base de dades, PDF, correu]
```

### EspiRust

Va ser un primer intent de fer la versió nova en Rust. Només en van quedar els documents: de codi hi ha tres línies. Plantejava un programa central amb API JSON, una web amb Leptos i una pantalla de terminal, i sis crates més dues aplicacions.

| Idea | Què en feim |
|---|---|
| Regles de negoci en un sol lloc, separades de qualsevol pantalla | **La mantenim** |
| Tot canvi és una ordre amb dades definides | **La mantenim**, en forma de catàleg |
| El compilador vigila que cap peça en cridi una que no toca | **La mantenim**, amb menys crates |
| El MCP, potser més endavant | **Al revés:** des del primer dia |
| Web amb Leptos, que s'executa també dins el navegador | **No la feim** (decisió 2) |
| Pantalla de terminal connectada per l'API | **No la feim** (decisió 6) |

Un detall important: **a EspiRust la web no passava per l'API**. Cridava el motor directament, i només la pantalla de terminal feia servir l'API.

### La v1

La v1 ja té un catàleg de 78 operacions, i d'aquí surten soles la CLI, el MCP i la documentació. És la part que convé copiar. També ensenya què passa quan una porta se'l salta:

- **La web no fa servir el catàleg.** Té el seu camí propi cap a la lògica, i per tant no passa per les regles del catàleg, com la simulació o la confirmació. El catàleg preveu el rol de soci, però cap operació no l'usa.
- **La pantalla de terminal se'l salta sovint.** És la peça més grossa del programa: unes 8.200 línies de 32.800, una quarta part.
- **La simulació copia tota la base de dades** en un fitxer a part cada vegada.

La lliçó: el catàleg només serveix si **no hi ha cap altra porta**.

## Com queda

```mermaid
flowchart TD
  subgraph Portes
    C[CLI]
    M[MCP]
    W[Web]
    X[WhatsApp]
  end
  Portes --> K
  K["Catàleg d'operacions<br/>permisos, interruptors, simulació, registre"] --> D["Domini<br/>càlculs purs"]
  K --> P["Ports"]
  S[Magatzem de dades] -.implementa.-> P
  F[PDF] -.implementa.-> P
  E[Correu] -.implementa.-> P
  T[Enviar WhatsApp] -.implementa.-> P
  J[Adjunts i rellotge] -.implementa.-> P
```

**Cinc crates, un sol programa:**

| Crate | Què hi ha | De qui pot dependre |
|---|---|---|
| `espigol-domini` | Socis, previsions, doblers i tots els càlculs | De ningú, només de llibreries petites com la dels decimals |
| `espigol-operacions` | El catàleg i els ports | Del domini |
| `espigol-portes` | CLI, MCP, web i entrada de WhatsApp | De les operacions i el domini. **No veu els adaptadors** |
| `espigol-adaptadors` | Magatzem de dades, PDF, correu, WhatsApp, fitxers | De les operacions i el domini |
| `espigol` | L'executable. Només ajunta les peces | De tots |

Si el domini intenta fer servir la base de dades, o una pàgina web intenta botar-se el catàleg, **no compila**.

**On s'executa cada cosa.** La web i el WhatsApp necessiten que el programa sigui a Internet, i les dades són un fitxer d'aquella màquina. Per tant, **la CLI i el MCP s'executen sempre allà on hi ha les dades**. El fitxer no es posa mai en una carpeta compartida o sincronitzada: hi hauria dues versions dels doblers.

**Qui és cadascú:**

| Porta | Com s'identifica | Què pot fer |
|---|---|---|
| Web | Un enllaç d'un sol ús, per correu o WhatsApp | El que digui el seu rol |
| WhatsApp | El telèfon de la fitxa. Cada telèfon és d'un sol soci | El que digui el seu rol |
| CLI | Qui té accés a la màquina | Administrador |
| MCP | Un usuari propi, que al registre surt com a «agent» | Consultar i preparar canvis. **El que toca doblers només ho simula:** ho executa una persona |

**El camí d'una operació**, per exemple crear una previsió, sigui des d'on sigui:

1. La porta identifica qui ho demana i prepara les dades.
2. El catàleg mira si el seu rol ho permet.
3. Carrega el que l'operació necessita: un any, dos (per obrir l'any nou cal l'anterior), els socis o les finques.
4. Mira si els interruptors de l'any ho deixen fer, i si la cosa és seva.
5. El domini comprova les regles i calcula el resultat.
6. Es desa tot, amb la nota de qui ho ha fet: o es desa tot o no es desa res.

Els passos 3 a 6 van dins **una sola transacció**.

**Simular** és fer els passos 1 a 5 i no desar. Com que el càlcul torna un any nou sense tocar el vell, no cal copiar ni desfer res. **Confirmar** són dues crides: la primera simula i ensenya què canviarà; la segona ho torna a comprovar tot i ho desa. El programa no espera mai una persona a mig desar.

**Fitxers i missatges.** Un PDF o una foto es desa **abans** del pas 6: si després alguna cosa falla, només sobra un fitxer, i mai hi ha una factura sense PDF. El correu i el WhatsApp surten **després**.

## Decisions

### 1. Què hi ha al centre?

| Opció | A favor | En contra |
|---|---|---|
| A. Les ordres CLI, i els altres les criden | Es comença de pressa | L'HTTP i el MCP haurien d'escriure i llegir text de terminal. Es perden els tipus i els errors clars |
| **B. Un catàleg d'operacions amb tipus** | Cada operació s'escriu un cop. La v1 demostra que funciona | S'ha de construir abans de la primera ordre |
| C. Una sola llista tancada d'ordres (un `enum`), com EspiRust | El compilador avisa si en falta cap | Amb 78 operacions, el fitxer central creix amb cada canvi |

**Decidit: B.** La CLI és una porta més, no el centre.

### 2. Per on entra la web?

| Opció | A favor | En contra |
|---|---|---|
| A. Web al navegador que ataca l'API HTTP (camí d'en Pere) | Separació total. L'API es prova cada dia. Hi podria haver una app de mòbil | Dues aplicacions per fer, compilar i mantenir al mateix temps. Entrada, errors i formularis es fan dues vegades |
| **B. Pàgines HTML fetes dins el mateix programa, damunt el catàleg** | Una sola peça. Molt poc JavaScript. Va bé per a formularis i taules | Menys vistosa. Si algun dia hi ha una app, caldrà obrir l'API |
| C. Leptos, com a EspiRust | Tot en Rust i molt interactiva | Es compila dues vegades. Encara no ha arribat a la versió 1.0 |
| D. Pàgines HTML en un programa a part que crida l'API | Separació total sense JavaScript | Un salt de xarxa més i dos programes, sense guanyar-hi res |

**Decidit: B.** La web no té drets especials ni lògica pròpia: només pot cridar el catàleg. Ho garanteix el crate `espigol-portes`, que no veu els adaptadors.

**Quan ho tornaríem a mirar:** si es vol una app de mòbil, si altres programes s'hi han de connectar, o si la web l'ha de fer una altra persona.

### 3. Si hi ha API HTTP, REST o operacions?

| Opció | Exemple | Pega |
|---|---|---|
| REST clàssic | `PATCH /previsions/CP27001` | S'ha de dissenyar i escriure cada adreça a mà. «Tancar l'any» o «simular» no hi encaixen bé |
| Una adreça per operació | `POST /api/previsio.modifica` | És menys habitual, però surt sola del catàleg, amb la documentació inclosa |
| **Cap API, per ara** | | Si algun dia fa falta, s'haurà de fer |

**Decidit: per ara no hi ha API.** Ningú més no l'ha de fer servir. Si algun dia fa falta, seria una adreça per operació, perquè surt del catàleg amb poca feina.

### 4. Com parla el càlcul amb la base de dades?

| Opció | A favor | En contra |
|---|---|---|
| A. Un port per a cada cosa (socis, previsions, factures…), com la v1 | És el més conegut | Una vintena de ports. Per provar un càlcul, se n'han de simular uns quants |
| **B. Un port que carrega i desa anys sencers** | Els càlculs reben l'any i prou. Es proven sense base de dades. Encaixa amb els fitxers d'any del pla | Es carrega més del que cal. Els socis i les finques, que no són de cap any, van a part |

**Decidit: B.** Un any són desenes de previsions i factures, no milions. Esperam que carregar-lo sencer no es noti; ho mesurarem amb la primera operació. El mateix port desa també els socis i el registre, tot en una transacció.

**Si dues persones fan canvis alhora:**

- SQLite els posa en cua uns mil·lisegons, i cap no trepitja l'altre.
- Cada formulari duu la versió de la previsió que ensenyava. Si mentrestant algú l'ha canviada, s'avisa i no s'esborra res.

### 5. Injecció de dependències: quanta?

**Decidit: a mà i poca.** A l'arrencada, `main` crea els adaptadors i els passa a qui els necessita. No cal cap llibreria.

Només es fa un port per al que surt del programa o canvia tot sol: el disc, l'hora, els missatges i els PDF.

| Port | De veres | Per a proves |
|---|---|---|
| Magatzem | SQLite (decisió 8) | En memòria |
| Rellotge | L'hora del sistema | Una hora fixa |
| Missatger | Correu i WhatsApp | Apuntar què s'hauria enviat |
| Generador de PDF | La llibreria triada | Només el text |
| Adjunts | Carpeta | En memòria |

Un port de més afegeix un pas per seguir el codi, i no ens dona res a canvi.

### 6. Pantalla de terminal?

**Decidit: no n'hi ha.** A la v1 és la peça més cara i se salta el catàleg. Fer-ne una que hi passàs voldria mantenir una altra porta per a una sola persona, que ja té la CLI i la web.

En lloc seu, **la web no es pot quedar enrere**, com va passar a la v1:

- **Tota operació té interfície web.** Una prova automàtica compara el catàleg amb la web, i falla si en falta cap.
- **Les pàgines dels socis, i les que es fan servir sovint, es dissenyen a mà.** Les d'administrador que es fan servir poc surten amb un **formulari automàtic**, fet a partir del catàleg.
- **Tota operació de soci té WhatsApp.** Pot ser sencera al xat, o contestar amb l'enllaç a la seva pàgina ja emplenada. Si encara falta el permís de Meta, consta com a «pendent de Meta» i no atura la sortida per la web.
- **Una operació no està acabada fins que els socis la poden fer servir:** càlcul, informe, ordre, pàgina, WhatsApp si és de soci, desplegada i provada. Primer es fa el càlcul i després les portes.

### 7. Llibreries

**Decidit, menys el PDF.** Versions mirades el 28 de desembre de 2026.

| Per a | Triada | Alternativa, i per què no |
|---|---|---|
| Magatzem | **SQLite** amb `rusqlite` 0.44 (decisió 8) | |
| CLI | `clap` 4.6 | No n'hem mirat cap altra |
| MCP | `rmcp` 3.17 | No n'hem mirat cap altra |
| Web | `axum` 0.8 i plantilles `askama` 0.16 | `leptos` 0.8 (decisió 2) |
| Doblers | `rust_decimal` 1.43 | Cèntims en enters: més simple, però els tants per cent i l'IVA necessiten decimals |
| Descriure les dades del catàleg | `schemars` 1.2 | No n'hem mirat cap altra |
| PDF | Per decidir amb una prova petita: `typst` 0.15 o `krilla` 0.8 | |

El domini i el catàleg fan una cosa darrere l'altra. La web i el MCP poden atendre unes peticions mentre n'esperen d'altres, i per això criden el catàleg en un fil a part: fer un PDF no ha d'aturar els altres.

### 8. On es desen les dades?

En Pere es demana si cal una base de dades SQL, ja que els càlculs reben l'any sencer. **Té raó pel que fa als anys: no els hem de repartir en taules.** Un any és un document petit: a la v1, les previsions i les factures de tots els anys junts ocupen unes desenes de KB.

El que sí que necessitam és **desar bé**:

- **Tot o res.** Si s'atura el programa a mig desar, no pot quedar un any a mitges.
- **Diversos programes alhora.** La web, la CLI i el MCP poden escriure al mateix temps, i cap no pot trepitjar l'altre.
- **Diverses coses de cop.** Un canvi toca l'any i el registre de qui l'ha fet. De vegades també els socis, que no són de cap any.

| Opció | A favor | En contra |
|---|---|---|
| A. SQLite amb moltes taules, com la v1 | Es pot consultar tot amb SQL | Unes quaranta taules, i codi per passar de taules a càlculs i a l'inrevés. No ho aprofitaríem |
| B. Un fitxer JSON per any | El més simple. S'obre amb qualsevol editor i es compara fàcilment | Els torns, el «tot o res» entre fitxers i el registre els hauríem de programar nosaltres. És fàcil equivocar-s'hi, i són doblers |
| C. SQLite com a calaix de documents JSON | Una sola taula: nom del document, versió i JSON. El «tot o res» i els torns ja venen fets. Un sol fitxer | No s'obre amb un editor: cal una ordre per treure'n el JSON |
| D. Base de dades documental (MongoDB o semblant) | Pensada per a documents | Un altre programa per instal·lar, vigilar i copiar. Massa per a aquesta mida |
| E. S3 | Còpies fora de casa sense feina | Necessita Internet i un compte. No desa diversos documents de cop |
| **F. C per als anys, i taules normals per a la resta** | El bo de C. Els socis i el registre es cerquen i es llisten fàcilment | Dues maneres de desar. SQLite no mira si un soci anomenat dins un any existeix |

**Decidit: F.**

| Què | Com es desa |
|---|---|
| Cada any: previsions, factures, pagaments, ajut, configuració | Un document JSON, amb un número de versió |
| Socis, finques i altres entitats que no són de cap any | Taules normals |
| Registre de canvis i informes desats | Taules normals |
| Factures en PDF i fotos | Una carpeta, no dins la base de dades |

- **Un soci no s'esborra mai,** es dona de baixa.
- **L'any anomena els socis pel seu codi** i guarda qui era productor a principis d'any. Així, si després un soci es dona de baixa, els números d'aquell any no canvien.
- **Cada document duu la versió del seu format**, per poder llegir els anys vells quan el programa canviï.
- **Còpies de seguretat, abans d'obrir als socis:** una cada dia de les dades i dels adjunts, amb l'eina de SQLite, xifrada i fora de la màquina. I haver provat que es pot recuperar.

**Editar un any amb un editor de text.** `espigol any exporta` treu l'any sencer en JSON, i `espigol any importa` el torna a posar. Només ho pot fer l'administrador. En importar:

1. Es comprova que l'any sigui coherent: que les sumes quadrin, que els socis existeixin, etc. Si no ho és, no es desa res i es diu què falla.
2. Les regles que depenen del moment, com un interruptor apagat, no el blocan, però s'avisa del que ha canviat.
3. Si algú ha canviat l'any després d'exportar-lo, s'atura, per no esborrar-li la feina.
4. Primer ensenya què canviarà. Només es desa si es confirma, i queda al registre.

També serveix per a les proves i per portar-hi les dades de la v1. El màxim per soci només es comprova a partir del 2027.

### 9. WhatsApp

**Decidit:** és un canal de comunicació amb els socis, alternatiu a la web i més pràctic que el correu. Fa dues feines:

| Feina | Exemples | Quina peça és |
|---|---|---|
| **Enviar** | L'enllaç per entrar a la web, un document | Un adaptador, com el correu |
| **Rebre** | Una factura en PDF amb el CP al text; demanar quant li queda del màxim | **Una porta més**, com la web: crida el catàleg i no té regles pròpies |

Exemple. Un soci envia un PDF amb el text `CP27001`. El programa reconeix el soci pel telèfon, mira que la previsió sigui seva, desa el fitxer i contesta amb un enllaç per emplenar els imports. La factura queda **pendent de verificar**, com les de la web.

**Això demana l'API oficial.** Un enllaç que obre el WhatsApp amb un text ja escrit no pot rebre res, i les llibreries no oficials poden fer que bloquegin el número. Què en sabem, mirat el 28 de desembre de 2026:

- Quan el soci escriu, durant 24 hores se li pot contestar amb text lliure. Fora d'aquestes hores, només amb plantilles aprovades.
- Es paga per missatge, i les tarifes canvien sovint.
- El programa ha de poder rebre avisos des d'Internet. Per tant, ha de ser desplegat, igual que la web per als socis.
- El mateix número no pot ser alhora a l'aplicació WhatsApp Business i al programa si no hi ha pel mig una empresa sòcia de Meta.

**Decidit: un número nou, només per al programa.** Així parlam directament amb Meta, i el número que ja es fa servir no es toca.

**Es fa en paral·lel a la web, operació per operació.** L'ordre és al [pla](https://github.com/pjover/espigol/issues/8).

**Regles:**

- **El que compromet doblers no es confirma al xat.** El programa contesta amb un enllaç a la pàgina, ja emplenada. Un «sí» podria respondre a la pregunta que no toca.
- **L'enllaç per entrar** caduca de pressa i només serveix un cop. El soci escriu «entrar» i el programa li contesta. Per si Meta tarda, també es pot rebre per correu.
- **Cada avís es comprova:** que vengui de Meta de veres i que no sigui repetit. Si és repetit, no es desa res i es torna a contestar.
- **Un telèfon que no és de cap soci productor** no rep cap dada.
- **Els missatges passen per Meta.** Cada soci ha de dir que sí abans, i qui no vulgui ho ha de poder fer tot per la web.

## El que perdem en deixar Rattle, i com ho suplim

Rattle demostrava que una regla es compleix **sempre**. Rust no ho fa. El que més s'hi acosta:

- **Proves de propietats** (`proptest`): per a cada regla del pla, com «les parts sumen exactament el total», l'ordinador inventa milers de casos i cerca el que falla. No és una demostració.
- **Comparació amb la v1:** els números del 2025 i del 2026.
- **Exemples fets a mà i aprovats per en Pere,** per a tot el que la v1 no fa: màxim per soci, fons de maniobra, segona volta i saldos inicials. El primer pot ser el de la comparació.
- **La porta queda oberta.** Com que el domini queda encapsulat, en el futur es podria fer amb Rattle sense tocar la resta. Per això no ha de dependre mai de cap adaptador.

## Punts febles

- **Un error al catàleg afecta totes les operacions.** Per això la primera ha de travessar totes les capes, de les portes a la base de dades, abans de fer-ne més.
- **Un sol programa vol dir que si cau, cau tot.** Per a una cooperativa petita és acceptable.
- **HTML senzill pot quedar curt** en alguna pantalla. S'hi pot afegir JavaScript només allà.
- **Fer la web i el WhatsApp des del principi alenteix les primeres operacions.** A canvi, els socis les proven de seguida.
- **El WhatsApp depèn dels permisos de Meta.** S'han de demanar aviat, perquè no controlam quant tarden.
- **Qui tengui el mòbil d'un soci es pot fer passar per ell,** també per entrar a la web. Els enllaços eviten errors, no això. Ho limitam verificant ingressos i factures, i l'administrador pot llevar el telèfon de la fitxa de seguida.
- **Entrar a la web s'ha de resoldre abans.** L'alta de previsions és la primera operació que faran els socis, i per tant l'entrada, les còpies de seguretat i el desplegament van davant de tot.

## Què canviarà a la resta del projecte

| On | Canvi |
|---|---|
| README i `CLAUDE.md` | Rust en lloc de Rattle, i on trobar producte i arquitectura ([#18](https://github.com/pjover/espigol/issues/18)) |
| «Primer la lògica, sense pantalles» (`CLAUDE.md` i README) | Passa a ser: dins cada operació, primer el càlcul i després les portes |
| [#4](https://github.com/pjover/espigol/issues/4), compilador de Rattle | Es tanca: ja no fa falta |
| [#6](https://github.com/pjover/espigol/issues/6), com es parlen Rattle i Rust | Es tanca: ja no fa falta |
| [#5](https://github.com/pjover/espigol/issues/5), compilar i instal·lar | Es manté, en Rust, i ja no depèn del compilador de Rattle |

## Què queda per confirmar

| Què | Abans de |
|---|---|
| On es desplega i qui se'n cuida. El detall no va en aquest repositori | Obrir als socis |
| Quant dura la sessió a la web. *Proposta:* trenta dies al mateix aparell | Obrir als socis |
| Quines dades personals pot veure un agent pel MCP. *Proposta:* cap NIF, telèfon ni adreça | Fer servir el MCP amb dades reals |
| El generador de PDF, amb una prova petita | El primer document en PDF |
| Una llista de missatges pendents, per tornar a enviar els que fallin | Enviar reclamacions |
