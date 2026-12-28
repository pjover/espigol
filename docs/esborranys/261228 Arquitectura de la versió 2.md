# Arquitectura de la versió 2

Com s'organitza el programa: quines peces té, qui parla amb qui i què no pot fer cadascuna. Es farà en Rust; Rattle queda per a una altra ocasió.

**Estat:** en Pere ha decidit gairebé tot el 28 de desembre de 2026. Només queda obert **on es desen les dades** (decisió 8) i un detall del WhatsApp (decisió 9).

## En poques paraules

1. **Al centre hi ha un catàleg d'operacions.** La CLI, el MCP i la web són tres portes iguals cap al mateix lloc.
2. **La web va dins el mateix programa**, fa servir el catàleg directament i és completa des del primer dia.
3. **Els càlculs són funcions pures:** reben les dades d'un any i tornen un resultat, sense tocar mai on es desen.

## Paraules

| Paraula | Què vol dir |
|---|---|
| Operació | Una cosa que es pot demanar al programa: «crea una previsió», «fes l'informe» |
| Catàleg | La llista de totes les operacions, amb les dades que demanen i les que tornen |
| Arquitectura hexagonal | Els càlculs van al centre i no saben res de fora. El que és extern s'hi endolla |
| Port | La forma de l'endoll: «necessit algú que desi un any». En Rust, un *trait* |
| Adaptador | El que s'hi endolla: el magatzem de dades, el generador de PDF, el correu, el WhatsApp |
| Injecció de dependències | Donar a cada peça els endolls que necessita quan s'engega el programa, en lloc que se'ls cerqui ella |
| CLI | Les ordres que s'escriuen a la terminal |
| MCP | La manera com un agent (Claude, per exemple) fa servir el programa |
| Crate | Una peça de codi Rust que es compila a part |

## D'on partim

### El camí d'en Pere

```mermaid
flowchart TD
  W[Web] --> H[Endpoints HTTP/REST]
  H --> L[Capa lògica amb ordres CLI]
  M[MCP] --> L
  L --> P[Ports] --> A[Base de dades, PDF, correu]
```

### EspiRust

Només en van quedar els documents: de codi hi ha tres línies. Plantejava un programa central amb API JSON, una web amb Leptos i una pantalla de terminal, i sis crates més dues aplicacions.

| Idea | Què en feim |
|---|---|
| Regles de negoci en un sol lloc, separades de qualsevol pantalla | **La mantenim** |
| Tot canvi és una ordre amb dades definides | **La mantenim**, en forma de catàleg |
| El compilador vigila que cap peça en cridi una que no toca | **La mantenim**, amb menys crates |
| El MCP, potser més endavant | **Al revés:** des del primer dia |
| Web amb Leptos, que s'executa també dins el navegador | **No la feim** (decisió 2) |
| Pantalla de terminal connectada per l'API | **No la feim** (decisió 6) |

Un detall important: **a EspiRust la web no passava per l'API**. Cridava el motor directament, i només la pantalla de terminal feia servir l'API. No és el mateix que proposa ara en Pere.

### La v1

La v1 ja té un catàleg de 78 operacions, i d'aquí surten soles la CLI, el MCP i la documentació. És la part que convé copiar. També ensenya què passa quan una porta se'l salta:

- **La web no fa servir el catàleg.** Té el seu camí propi cap a la lògica, i per tant no passa per les regles del catàleg, com la simulació o la confirmació. El catàleg preveu el rol de soci, però cap operació no l'usa.
- **La pantalla de terminal se'l salta sovint.** És la peça més grossa del programa: unes 8.200 línies de 32.800, una quarta part.
- **La simulació copia tota la base de dades** en un fitxer a part cada vegada.

La lliçó: el catàleg només serveix si **no hi ha cap altra porta**.

## Com queda

```mermaid
flowchart TD
  C[CLI] --> K
  M[MCP] --> K
  W[Web] --> K
  K["Catàleg d'operacions<br/>permisos, interruptors, simulació, registre"] --> D["Domini<br/>càlculs purs"]
  K --> P["Ports"]
  S[Magatzem de dades] -.implementa.-> P
  F[PDF] -.implementa.-> P
  E[Correu] -.implementa.-> P
  T[WhatsApp] -.implementa.-> P
```

**Quatre crates, un sol programa:**

| Crate | Què hi ha | De qui pot dependre |
|---|---|---|
| `espigol-domini` | Socis, previsions, doblers i tots els càlculs | De ningú, només de llibreries petites com la dels decimals |
| `espigol-operacions` | El catàleg i els ports | Del domini |
| `espigol-adaptadors` | Magatzem de dades, PDF, correu, WhatsApp, fitxers | De les operacions i el domini |
| `espigol` | L'executable: CLI, MCP i web. Aquí s'ajunten les peces | De tots |

Si algú intenta fer servir la base de dades des del domini, **no compila**. No cal vigilar-ho.

**El camí d'una operació**, per exemple crear una previsió, sigui des d'on sigui:

1. La porta (CLI, MCP o web) identifica qui ho demana i prepara les dades.
2. El catàleg mira si el seu rol ho permet i si els interruptors de l'any ho deixen fer.
3. Carrega les dades de l'any pel port.
4. El domini comprova les regles i calcula el resultat.
5. Es desa tot, amb la nota de qui ho ha fet, en **una sola transacció**: o es desa tot o no es desa res.

Per **simular**, es fan els passos 1 a 4 i no es desa. Com que el càlcul torna un any nou sense tocar el vell, no cal copiar ni desfer res. El correu, el WhatsApp i els fitxers només surten quan el pas 5 ha anat bé.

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

**Decidit: B.** La web no té drets especials ni lògica pròpia: només pot cridar el catàleg. Per garantir-ho, pot ser un cinquè crate que no depengui dels adaptadors.

**Quan ho tornaríem a mirar:** si es vol una app de mòbil, si altres programes s'hi han de connectar, o si la web l'ha de fer una altra persona.

### 3. Si hi ha API HTTP, REST o operacions?

| Opció | Exemple | Pega |
|---|---|---|
| REST clàssic | `PATCH /previsions/CP27001` | S'ha de dissenyar i escriure cada adreça a mà. «Tancar l'any» o «simular» no hi encaixen bé |
| **Una adreça per operació** | `POST /api/previsio.modifica` | És menys habitual, però surt sola del catàleg, amb la documentació inclosa |

**Decidit: per ara no hi ha API.** Ningú més no l'ha de fer servir. Si algun dia fa falta, seria una adreça per operació, perquè surt del catàleg amb poca feina.

### 4. Com parla el càlcul amb la base de dades?

| Opció | A favor | En contra |
|---|---|---|
| A. Un port per a cada cosa (socis, previsions, factures…), com la v1 | És el més conegut | Una vintena de ports. Per provar un càlcul, se n'han de simular uns quants |
| **B. Un port que carrega i desa l'any sencer** | Els càlculs reben un any i prou. Es proven sense base de dades. Encaixa amb els fitxers d'any del pla | Es carrega més del que cal. Els socis i les finques, que no són de cap any, van a part |

**Decidit: B.** Un any són desenes de previsions i factures, no milions: carregar-lo tot és instantani. Si dues persones desen alhora, un número de versió de l'any ho detecta i la segona ha de tornar a provar.

### 5. Injecció de dependències: quanta?

**Decidit: a mà i poca.** A l'arrencada, `main` crea els adaptadors i els passa a qui els necessita. No cal cap llibreria.

Només faria un port quan hi hagi **dues implementacions de veres**, encara que una sigui per a proves:

| Port | De veres | Per a proves |
|---|---|---|
| Magatzem | El que surti de la decisió 8 | En memòria |
| Rellotge | L'hora del sistema | Una hora fixa |
| Missatger | Correu i WhatsApp | Apuntar què s'hauria enviat |
| Generador de PDF | La llibreria triada | Només el text |
| Adjunts | Carpeta | En memòria |

Posar ports per tot «per si de cas» fa el codi més mal de seguir i no protegeix de res.

### 6. Pantalla de terminal?

**Decidit: no n'hi ha.** En lloc seu, **la web és completa des del primer moment**, perquè no quedi enrere com a la v1.

Perquè no depengui de la memòria de ningú, *propòs* dues regles:

- **Una funció no està acabada fins que té càlcul, informe, ordre i pàgina web.** Dins cada funció, primer es fa el càlcul i al final la pàgina.
- **Una prova automàtica compara el catàleg amb la web.** Si una operació no té pàgina, la prova falla. Si no n'ha de tenir, s'ha d'escriure el motiu en una llista.

### 7. Llibreries

**Decidit,** tret de la base de dades (decisió 8). Versions mirades el 28 de desembre de 2026.

| Per a | Proposta | Alternativa, i per què no |
|---|---|---|
| Magatzem | Per decidir. Si és SQLite, `rusqlite` 0.44 | |
| CLI | `clap` 4.6 | |
| MCP | `rmcp` 3.17 | |
| Web | `axum` 0.8 i plantilles `askama` 0.16 | `leptos` 0.8 (decisió 2) |
| Doblers | `rust_decimal` 1.43 | Cèntims en enters: més simple, però els tants per cent i l'IVA necessiten decimals |
| Descriure les dades del catàleg | `schemars` 1.2 | |
| PDF | Per decidir amb una prova petita: `typst` 0.15 o `krilla` 0.8 | |

El domini i el catàleg serien **síncrons** (fan una cosa darrere l'altra). Només la web i el MCP són asíncrons, a la vora.

### 8. On es desen les dades? (oberta)

En Pere es demana si cal una base de dades SQL, ja que els càlculs reben l'any sencer. **Té raó: no necessitam taules ni consultes SQL.** Un any és un document petit: a la v1, les previsions i les factures de tots els anys junts ocupen unes desenes de KB.

El que sí que necessitam és **desar bé**:

- **Tot o res.** Si s'atura el programa a mig desar, no pot quedar un any a mitges.
- **Diversos programes alhora.** La web, la CLI i el MCP poden escriure al mateix temps, i cap no pot trepitjar l'altre.
- **Diverses coses de cop.** Un canvi toca l'any i el registre de qui l'ha fet. De vegades també els socis, que no són de cap any.

| Opció | A favor | En contra |
|---|---|---|
| A. SQLite amb moltes taules, com la v1 | Es pot consultar tot amb SQL | Unes quaranta taules, i codi per passar de taules a càlculs i a l'inrevés. No ho aprofitaríem |
| B. Un fitxer JSON per any | El més simple. S'obre amb qualsevol editor i es compara fàcilment | Els torns, el «tot o res» entre fitxers i el registre els hauríem de programar nosaltres. És fàcil equivocar-s'hi, i són doblers |
| **C. SQLite com a calaix de documents JSON** | Una sola taula: nom del document, versió i JSON. El «tot o res» i els torns ja venen fets. Un sol fitxer | No s'obre amb un editor: cal una ordre per treure'n el JSON |
| D. Base de dades documental (MongoDB o semblant) | Pensada per a documents | Un altre programa per instal·lar, vigilar i copiar. Massa per a aquesta mida |
| E. S3 | Còpies fora de casa sense feina | Necessita Internet i un compte. No desa diversos documents de cop |

**Proposta: C.** És la idea d'en Pere, documents en lloc de taules, damunt una peça que ja sap desar bé. Aniria així:

- Documents: un per any i un per als socis i les finques. A part, el registre de canvis i els informes desats.
- Cada document duu la **versió del seu format**, per poder llegir els anys vells quan el programa canviï.
- `espigol any exporta` i `espigol any importa` treuen i posen un any en **JSON**. Serveix per mirar-lo, per a les proves i per portar-hi les dades de la v1.
- Factures i fotos van a una carpeta, no dins el JSON. **S3 pot ser un bon lloc per a les còpies de seguretat**, més endavant.

**Quan triaria la B:** si poder obrir i tocar les dades a mà amb un editor és més important que la feina de programar els torns. Com que tot passa pel port, canviar de B a C, o a l'inrevés, no toca cap càlcul.

### 9. WhatsApp

**Decidit:** hi haurà un adaptador de WhatsApp, a més del correu. El programa demana «avisa aquest soci», i l'adaptador ho envia per on toqui.

| Manera | Com va | Pega |
|---|---|---|
| **Enllaç preparat** | El programa escriu el missatge i dona un enllaç. L'administrador hi pitja, s'obre el seu WhatsApp i l'envia | S'han d'enviar un a un |
| API oficial de WhatsApp | El programa els envia tot sol | Cal un compte d'empresa i plantilles de missatge aprovades per Meta. Es paga per missatge |
| Llibreries no oficials | Automàtic i sense pagar | Poden fer que WhatsApp bloquegi el número. **Descartades** |

*Proposta:* començar amb l'enllaç, que no costa res i no dona les dades a cap servei nou, i passar a l'API si enviar-los a mà es fa pesat.

## El que perdem en deixar Rattle, i com ho suplim

Rattle demostrava que una regla es compleix **sempre**. Rust no ho fa. El que més s'hi acosta:

- **Proves de propietats** (`proptest`): per a cada regla del pla, com «les parts sumen exactament el total», l'ordinador inventa milers de casos i cerca el que falla. No és una demostració.
- **Comparació amb la v1:** els números del 2025 i del 2026.
- **La porta queda oberta.** Com que el domini queda encapsulat, en el futur es podria fer amb Rattle sense tocar la resta. Per això no ha de dependre mai de cap adaptador.

## Punts febles

- **El catàleg s'ha de fer bé a la primera.** Tot hi passa. Per això la primera operació hauria de travessar totes les capes, de la CLI a la base de dades, abans de fer-ne més.
- **Un sol programa vol dir que si cau, cau tot.** Per a una cooperativa petita és acceptable.
- **HTML senzill pot quedar curt** en alguna pantalla. S'hi pot afegir JavaScript només allà.
- **Fer la web des del principi alenteix les primeres funcions.** A canvi, es descobreix aviat si al catàleg li falta alguna cosa.
- **Entrar a la web s'ha de resoldre abans.** Mentre només la faci servir l'administrador des del seu ordinador no fa falta; abans d'obrir-la als socis, sí.

## Què canviarà a la resta del projecte

| On | Canvi |
|---|---|
| README i `CLAUDE.md` | Rust en lloc de Rattle |
| Pla de la versió 2 (#8) | «La demostram» passa a ser «la provam amb milers de casos» |
| Pla de la versió 2 (#8) | La web deixa de ser a l'etapa 3 i es fa amb cada funció. El magatzem també va al principi |
| «Primer la lògica, sense pantalles» (`CLAUDE.md` i README) | Passa a ser: dins cada funció, primer el càlcul i després la pàgina |
| #4, compilador de Rattle | Es tanca: ja no fa falta |
| #6, com es parlen Rattle i Rust | Es tanca: ja no fa falta |
| #5, compilar i instal·lar | Es manté, en Rust, i ja no depèn del #4 |

## Preguntes que queden

1. **On es desen les dades:** calaix de documents (C) o fitxers JSON (B)? *Proposta:* C.
2. **Vols poder obrir i tocar les dades a mà**, o basta poder-les treure en JSON? És el que més decideix la pregunta 1.
3. **WhatsApp:** per a quins avisos? Començam amb l'enllaç preparat? *Proposta:* sí.
4. **Les dues regles perquè la web no quedi enrere** (decisió 6): hi estàs d'acord? *Proposta:* sí.

Ja contestades: web dins el programa, sense API, sense pantalla de terminal, càlculs amb l'any sencer, i ordres en català sense accents.
