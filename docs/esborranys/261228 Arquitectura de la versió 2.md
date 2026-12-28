# Arquitectura de la versió 2

Com s'organitza el programa: quines peces té, qui parla amb qui i què no pot fer cadascuna. És un esborrany per decidir. Es farà en Rust; Rattle queda per a una altra ocasió.

## En poques paraules

El camí que proposa en Pere és bo, i la v1 ja en va provar una part amb èxit. Hi propòs **tres canvis**:

1. **El centre no és la CLI, és un catàleg d'operacions.** La CLI, el MCP i l'HTTP són tres portes iguals cap al mateix lloc.
2. **La web pot anar dins el mateix programa** i fer servir el catàleg directament, sense passar per HTTP. Dona les mateixes garanties amb menys peces.
3. **Els càlculs són funcions pures:** reben les dades d'un any i tornen un resultat, sense tocar mai la base de dades.

## Paraules

| Paraula | Què vol dir |
|---|---|
| Operació | Una cosa que es pot demanar al programa: «crea una previsió», «fes l'informe» |
| Catàleg | La llista de totes les operacions, amb les dades que demanen i les que tornen |
| Arquitectura hexagonal | Els càlculs van al centre i no saben res de fora. El que és extern s'hi endolla |
| Port | La forma de l'endoll: «necessit algú que desi un any». En Rust, un *trait* |
| Adaptador | El que s'hi endolla: SQLite, el generador de PDF, el correu |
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
| Web amb Leptos, que s'executa també dins el navegador | **La discutim** (decisió 2) |
| Pantalla de terminal connectada per l'API | **La discutim** (decisió 6) |

Un detall important: **a EspiRust la web no passava per l'API**. Cridava el motor directament, i només la pantalla de terminal feia servir l'API. No és el mateix que proposa ara en Pere.

### La v1

La v1 ja té un catàleg de 78 operacions, i d'aquí surten soles la CLI, el MCP i la documentació. És la part que convé copiar. També ensenya què passa quan una porta se'l salta:

- **La web no fa servir el catàleg.** Té el seu camí propi cap a la lògica, i per tant no passa per les regles del catàleg, com la simulació o la confirmació. El catàleg preveu el rol de soci, però cap operació no l'usa.
- **La pantalla de terminal se'l salta sovint.** És la peça més grossa del programa: unes 8.200 línies de 32.800, una quarta part.
- **La simulació copia tota la base de dades** en un fitxer a part cada vegada.

La lliçó: el catàleg només serveix si **no hi ha cap altra porta**.

## Proposta

```mermaid
flowchart TD
  C[CLI] --> K
  M[MCP] --> K
  W[Web] --> K
  H[API HTTP, quan faci falta] -.-> K
  K["Catàleg d'operacions<br/>permisos, interruptors, simulació, registre"] --> D["Domini<br/>càlculs purs"]
  K --> P["Ports"]
  S[SQLite] -.implementa.-> P
  F[PDF] -.implementa.-> P
  E[Correu] -.implementa.-> P
```

**Quatre crates, un sol programa:**

| Crate | Què hi ha | De qui pot dependre |
|---|---|---|
| `espigol-domini` | Socis, previsions, doblers i tots els càlculs | De ningú, només de llibreries petites com la dels decimals |
| `espigol-operacions` | El catàleg i els ports | Del domini |
| `espigol-adaptadors` | SQLite, PDF, correu, fitxers | De les operacions i el domini |
| `espigol` | L'executable: CLI, MCP i web. Aquí s'ajunten les peces | De tots |

Si algú intenta fer servir la base de dades des del domini, **no compila**. No cal vigilar-ho.

**El camí d'una operació**, per exemple crear una previsió, sigui des d'on sigui:

1. La porta (CLI, MCP o web) identifica qui ho demana i prepara les dades.
2. El catàleg mira si el seu rol ho permet i si els interruptors de l'any ho deixen fer.
3. Carrega les dades de l'any pel port.
4. El domini comprova les regles i calcula el resultat.
5. Es desa tot, amb la nota de qui ho ha fet, en **una sola transacció**: o es desa tot o no es desa res.

Per **simular**, es fan els mateixos passos i al final es desfà la transacció. Ja no cal copiar la base de dades. El correu i els fitxers només surten quan el pas 5 ha anat bé.

## Decisions

### 1. Què hi ha al centre?

| Opció | A favor | En contra |
|---|---|---|
| A. Les ordres CLI, i els altres les criden | Es comença de pressa | L'HTTP i el MCP haurien d'escriure i llegir text de terminal. Es perden els tipus i els errors clars |
| **B. Un catàleg d'operacions amb tipus** | Cada operació s'escriu un cop. La v1 demostra que funciona | S'ha de construir abans de la primera ordre |
| C. Una sola llista tancada d'ordres (un `enum`), com EspiRust | El compilador avisa si en falta cap | Amb 78 operacions, el fitxer central creix amb cada canvi |

**Proposta: B.** Crec que és el que en Pere té al cap; el matís és que la CLI és una porta més i no el centre.

### 2. Per on entra la web?

És on m'aparto més del camí d'en Pere.

| Opció | A favor | En contra |
|---|---|---|
| A. Web al navegador que ataca l'API HTTP (camí d'en Pere) | Separació total. L'API es prova cada dia. Hi podria haver una app de mòbil | Dues aplicacions per fer, compilar i mantenir al mateix temps. Entrada, errors i formularis es fan dues vegades |
| **B. Pàgines HTML fetes dins el mateix programa, damunt el catàleg** | Una sola peça. Molt poc JavaScript. Va bé per a formularis i taules | Menys vistosa. Si algun dia hi ha una app, caldrà obrir l'API |
| C. Leptos, com a EspiRust | Tot en Rust i molt interactiva | Es compila dues vegades. Encara no ha arribat a la versió 1.0 |
| D. Pàgines HTML en un programa a part que crida l'API | Separació total sense JavaScript | Un salt de xarxa més i dos programes, sense guanyar-hi res |

**Proposta: B.** El que en Pere vol de l'API, que la web no tengui drets especials ni lògica pròpia, també s'aconsegueix aquí: la web només pot cridar el catàleg. Per garantir-ho, pot ser un cinquè crate que no depengui dels adaptadors.

**Quan triaria la A:** si vol una app de mòbil, si altres programes s'hi han de connectar, o si la web l'ha de fer una altra persona.

### 3. Si hi ha API HTTP, REST o operacions?

| Opció | Exemple | Pega |
|---|---|---|
| REST clàssic | `PATCH /previsions/CP27001` | S'ha de dissenyar i escriure cada adreça a mà. «Tancar l'any» o «simular» no hi encaixen bé |
| **Una adreça per operació** | `POST /api/previsio.modifica` | És menys habitual, però surt sola del catàleg, amb la documentació inclosa |

**Proposta:** una adreça per operació, **i no fer-la fins que algú la necessiti**. Com que surt del catàleg, afegir-la després és poca feina. Si a la decisió 2 surt la A, s'ha de fer des del principi.

### 4. Com parla el càlcul amb la base de dades?

| Opció | A favor | En contra |
|---|---|---|
| A. Un port per a cada cosa (socis, previsions, factures…), com la v1 | És el més conegut | Una vintena de ports. Per provar un càlcul, se n'han de simular uns quants |
| **B. Un port que carrega i desa l'any sencer** | Els càlculs reben un any i prou. Es proven sense base de dades. Encaixa amb els fitxers d'any del pla | Es carrega més del que cal. Els socis i les finques, que no són de cap any, van a part |

**Proposta: B.** Un any són desenes de previsions i factures, no milions: carregar-lo tot és instantani. Si dues persones desen alhora, un número de versió de l'any ho detecta i la segona ha de tornar a provar.

### 5. Injecció de dependències: quanta?

**Proposta: a mà i poca.** A l'arrencada, `main` crea els adaptadors i els passa a qui els necessita. No cal cap llibreria.

Només faria un port quan hi hagi **dues implementacions de veres**, encara que una sigui per a proves:

| Port | De veres | Per a proves |
|---|---|---|
| Magatzem | SQLite | En memòria |
| Rellotge | L'hora del sistema | Una hora fixa |
| Correu | Enviar | Apuntar què s'hauria enviat |
| Generador de PDF | La llibreria triada | Només el text |
| Adjunts | Carpeta | En memòria |

Posar ports per tot «per si de cas» fa el codi més mal de seguir i no protegeix de res.

### 6. Pantalla de terminal?

El camí d'en Pere no l'esmenta. **Proposta: no fer-la.** A la v1 és la peça més cara. L'administrador tendria la CLI, el MCP amb un agent, i pàgines d'administració a la web.

### 7. Llibreries

Versions mirades el 28 de desembre de 2026.

| Per a | Proposta | Alternativa, i per què no |
|---|---|---|
| Base de dades | **SQLite** amb `rusqlite` 0.44 | `sqlx` 0.9 comprova les consultes en compilar, però obliga a fer-ho tot asíncron. PostgreSQL és un altre programa per mantenir |
| CLI | `clap` 4.6 | |
| MCP | `rmcp` 3.17 | |
| Web | `axum` 0.8 i plantilles `askama` 0.16 | `leptos` 0.8 (decisió 2) |
| Doblers | `rust_decimal` 1.43 | Cèntims en enters: més simple, però els tants per cent i l'IVA necessiten decimals |
| Descriure les dades del catàleg | `schemars` 1.2 | |
| PDF | Per decidir amb una prova petita: `typst` 0.15 o `krilla` 0.8 | |

El domini i el catàleg serien **síncrons** (fan una cosa darrere l'altra). Només la web i el MCP són asíncrons, a la vora.

## El que perdem en deixar Rattle, i com ho suplim

Rattle demostrava que una regla es compleix **sempre**. Rust no ho fa. El que més s'hi acosta:

- **Proves de propietats** (`proptest`): per a cada regla del pla, com «les parts sumen exactament el total», l'ordinador inventa milers de casos i cerca el que falla. No és una demostració.
- **Comparació amb la v1:** els números del 2025 i del 2026.
- **La porta queda oberta:** si el domini és pur i no depèn de ningú, més endavant se'n podria tornar a escriure un tros en Rattle sense tocar la resta.

## Punts febles d'aquesta proposta

- **El catàleg s'ha de fer bé a la primera.** Tot hi passa. Per això la primera operació hauria de travessar totes les capes, de la CLI a la base de dades, abans de fer-ne més.
- **Un sol programa vol dir que si cau, cau tot.** Per a una cooperativa petita és acceptable.
- **HTML senzill pot quedar curt** en alguna pantalla. S'hi pot afegir JavaScript només allà.
- **La web es fa al final**, i podríem descobrir tard que al catàleg li falta alguna cosa. Una pantalla de prova primerenca ho evitaria.

## Què canviarà a la resta del projecte

| On | Canvi |
|---|---|
| README i `CLAUDE.md` | Rust en lloc de Rattle |
| Pla de la versió 2 (#8) | «La demostram» passa a ser «la provam amb milers de casos» |
| #4, compilador de Rattle | Es tanca: ja no fa falta |
| #6, com es parlen Rattle i Rust | Es tanca: ja no fa falta |
| #5, compilar i instal·lar | Es manté, en Rust, i ja no depèn del #4 |

## Preguntes per a en Pere

1. **Web:** dins el programa damunt el catàleg (B), o al navegador contra l'API (A)? *Proposta:* B.
2. **Qui més farà servir l'API?** Si no hi ha ningú, l'ajornam.
3. **Pantalla de terminal:** la deixam córrer? *Proposta:* sí.
4. **Càlculs que reben l'any sencer:** hi estàs d'acord?
5. **Noms de les ordres en català,** com `espigol previsio llista`? A la v1 són en anglès. *Proposta:* en català, com diu la norma del projecte, i sense accents perquè siguin fàcils d'escriure.
