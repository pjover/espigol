# Arquitectura: com està fet Espígol

Com s'organitza la versió 2 per dins, tal com està decidit avui. Què ha de fer el programa és a [producte.md](producte.md). Per què es va triar cada cosa, i què es va descartar, és al [disseny del 28 de desembre](dissenys/261228%20Arquitectura%20de%20la%20versió%202.md) i al de [socis i entrada](dissenys/270102%20Socis%20i%20entrada.md).

Ja hi ha l'esquelet: els cinc crates, el catàleg amb les operacions dels anys i les de les fitxes dels socis, SQLite, la CLI, la web amb sessions i el MCP. El WhatsApp i el correu de veres encara no hi són: es proven amb `make xat`. La resta del document diu cap on anam.

## Paraules

| Paraula | Què vol dir |
|---|---|
| Operació | Una cosa que es pot demanar al programa: «crea una previsió» |
| Catàleg | La llista de totes les operacions, amb les dades que demanen i les que tornen |
| Domini | La part amb les regles i els càlculs |
| Porta | Per on s'entra al programa: ordres de terminal (CLI), agents (MCP), web o WhatsApp |
| Port i adaptador | Un endoll, i el que s'hi endolla: la base de dades, el correu, els PDF |
| Crate | Una peça de codi Rust que es compila a part |
| Transacció | Un grup de canvis que es desen tots o no se'n desa cap |

## Les peces

```mermaid
flowchart TD
  subgraph Portes
    C[CLI]
    M[MCP]
    W[Web]
    X[WhatsApp]
  end
  Portes --> K["Catàleg d'operacions<br/>permisos, interruptors, simulació, registre"]
  K --> D["Domini<br/>regles i càlculs"]
  K --> P[Ports]
  S[(SQLite)] -.implementa.-> P
  J[Adjunts] -.implementa.-> P
  F[PDF] -.implementa.-> P
  E[Correu i WhatsApp] -.implementa.-> P
```

Les fletxes seguides volen dir «crida». Les de punts, «s'endolla a».

És un sol programa en Rust, amb cinc crates:

| Crate | Què hi ha | De qui pot dependre |
|---|---|---|
| `espigol-domini` | Regles i càlculs. Funcions pures: reben dades i tornen un resultat | De ningú, només de llibreries petites com la dels decimals |
| `espigol-operacions` | El catàleg i els ports | Del domini |
| `espigol-portes` | CLI, MCP, web i entrada de WhatsApp | De les operacions i el domini. No veu els adaptadors |
| `espigol-adaptadors` | Base de dades, adjunts, PDF, correu i WhatsApp | De les operacions i el domini |
| `espigol` | L'executable. Només ajunta les peces | De tots |

- **Tot passa pel catàleg.** Cap porta no té regles pròpies ni drets especials. Hi ha tres excepcions: [saber qui és algú](#qui-és-cadascú), les còpies de seguretat i [`/salut`](#publicar-i-actualitzar-se). De les còpies, fer-ne una, obrir-la, repassar-la i apuntar que ha sortit són només a la terminal: no poden anar dins una transacció, han de funcionar sense dades, o les fa una màquina i no una persona.
- **No hi ha API HTTP ni pantalla de terminal.**
- **Els adaptadors es passen a mà** quan s'engega el programa, sense cap llibreria.
- **Un port només es fa** per al que surt del programa o canvia tot sol: disc, hora, atzar, missatges i PDF.

## Qui és cadascú

| Porta | Com s'identifica | Què pot fer |
|---|---|---|
| Web | Un enllaç d'un sol ús, que arriba pel WhatsApp. La sessió dura 7 dies | El que digui el seu rol |
| WhatsApp | El telèfon de la fitxa, que és d'un sol soci. Un cop comprovat amb un codi per correu, l'identificador que envia Meta | El que digui el seu rol |
| CLI | Qui té accés a la màquina. S'ha de dir quina persona és, i queda al registre | Administrador, però no pot verificar el que ha pujat la mateixa persona |
| MCP | Un usuari propi, que al registre surt com a «agent» | Consultar i simular canvis, només amb les operacions que ho diuen. No desa mai res, i dels socis només veu l'àlies |

**Comprovar qui és algú es fa abans del catàleg,** en una peça a part, `Acces`. Només pot dir qui és algú, i donar o tancar una sessió. Si fos al catàleg, un agent podria demanar un enllaç i entrar com si fos un soci. El MCP no la rep.

**Porta d'emergència:** `espigol acces enllac` fa un enllaç per a un soci quan el WhatsApp no va. Només és a la terminal, i queda al registre.

**La CLI i el MCP s'executen sempre allà on hi ha les dades.** El fitxer de dades no es posa mai en una carpeta compartida o sincronitzada.

## El camí d'una operació

1. La porta identifica qui ho demana.
2. El catàleg mira si el seu rol ho permet.
3. Carrega el que cal: un any, dos, els socis o les finques.
4. Mira si els interruptors de l'any ho deixen fer, i si la cosa és seva.
5. El domini comprova les regles i calcula.
6. Es desa tot, amb la nota de qui ho ha fet.

- Els passos 3 a 6 van dins **una sola transacció**.
- **Simular** és no fer el pas 6. **Confirmar** són dues crides: una simula, i l'altra ho torna a comprovar tot i desa.
- **Els PDF i les fotos es desen abans** del pas 6, i els missatges s'envien després.
- **Dos canvis alhora** fan cua. Si algú ha canviat la previsió mentre l'editaves, s'avisa i no s'esborra res. Amb la fitxa d'un soci, igual.

## Les dades

| Què | Com es desa |
|---|---|
| Cada any: previsions, ingressos, factures, ajut i configuració | Un document JSON dins SQLite, amb la versió del seu format |
| Socis, finques, registre de canvis i informes desats | Taules normals de SQLite |
| PDF i fotos | Una carpeta |

- **Un soci no s'esborra mai,** es dona de baixa. L'any guarda qui era productor al principi.
- **Les dades personals surten tapades** si no es demana expressament el contrari: NIF, mòbil, correu i identificador de WhatsApp. No van mai als errors, a les adreces web ni al xat. El registre desa els valors dels tres primers durant 12 mesos, i de l'identificador, mai.
- **Editar un any a mà:** `espigol any exporta` i `espigol any importa`, en JSON i només per a l'administrador. En importar, es comprova que l'any sigui coherent, s'atura si algú l'ha canviat mentrestant, i ensenya què canviarà abans de desar.
- **Còpia de seguretat cada dia,** de les dades i dels adjunts, xifrada i fora de la màquina. S'ha de provar que es pot recuperar.

## Web i WhatsApp

- **Tota operació té interfície web.** Una prova automàtica falla si en falta cap. Les pàgines d'administrador que es fan servir poc surten amb un formulari automàtic, fet a partir del catàleg.
- **Tota operació de soci té WhatsApp,** sencera al xat o amb un enllaç a la seva pàgina. Com que s'hi entra pel WhatsApp, sense el permís de Meta els socis no poden entrar a la web: només hi ha la porta d'emergència.
- **Un canvi de doblers no es confirma al xat,** sinó amb un enllaç a la pàgina ja emplenada. Què ho és, es diu a [producte.md](producte.md#paraules).
- **WhatsApp fa servir l'API oficial,** amb un número només per al programa. Es comprova que cada avís vengui de Meta i que no sigui repetit.

### Colors i estil

El morat és el del logo. L'acompanyen el blanc i un tercer color, el **marès**, que marca el que es pot fer.

| Color | Codi | On va |
|---|---|---|
| Morat | `#8a5fb0` | La franja de dalt, les barres i el logo |
| Teula | `#99391d` | Els enllaços, sempre subratllats: així no es confonen amb «rebutjat», que és d'un vermell semblant |
| Blanc | `#ffffff` | El fons, i les lletres damunt el morat |
| Marès | `#e5b53d` | El botó principal, sempre amb lletra fosca. Mai per a lletres sobre blanc: no es llegirien |
| Tinta | `#2c1d3b` | Les lletres |
| Verificat, pendent i rebutjat | `#2f6b34`, `#7a5600` i `#a8261f` | Només per als estats, i sempre amb la paraula escrita: el color tot sol no basta |

- **Estil «camp obert»:** a dalt, una franja morada amb el que més importa de la pàgina i el botó principal. La resta, sobre blanc i amb línies fines, sense requadres.
- **Lletra:** Alegreya Sans, amb tots els números de la mateixa altura. Els que duu de sèrie tenen uns zeros que pareixen la lletra «o».
- **Primer el telèfon.** Tot ha de cabre a la pantalla petita, i el que el soci ha de fer surt abans que les llistes.

## Informes

Cada informe es calcula un sol cop, com a **dades**: títols, files i totals. D'aquí en surten el Markdown, la web i el PDF, i per això els números sempre coincideixen.

- El **Markdown** es fa primer, amb cada càlcul. Serveix per comprovar-lo.
- El **PDF** es fa amb Typst i una plantilla. Els primers seran els documents del Consorci.

## Llibreries

| Per a | Triada |
|---|---|
| Base de dades | `rusqlite` |
| CLI | `clap` |
| MCP | `rmcp` |
| Web | `axum` i plantilles `askama` |
| Doblers | `rust_decimal`. Mai coma flotant: no pot desar 0,10 exacte, i els cèntims ballarien |
| PDF | `typst` |
| Descriure les dades del catàleg | `schemars` |
| Empremtes dels codis i dels enllaços | `sha2` |
| Atzar | `getrandom` |
| Xifrar les còpies | `age`, només amb claus postquàntiques |
| Empaquetar les còpies | `tar` |
| Demanar una clau a la terminal | `rpassword` |
| L'hora de les Illes | `jiff` |
| Dates | `time` |
| Proves de regles | `proptest` |

## Criptografia

**La de clau pública és sempre postquàntica,** en tot el que xifra Espígol: ha de resistir també els ordinadors quàntics. A les connexions amb altres, es fa servir sempre que l'altra banda ho permeti. Es fa servir una llibreria coneguda i mai un invent nostre, i les variants antigues es deixen fora en compilar.

## Publicar i actualitzar-se

**Fusionar una *pull request* publica una versió, si canvia res més que documents.** El perquè de tot és al [disseny](<dissenys/270102 Desplegar.md>).

- **Ho fa GitHub,** amb `publica.yml`: tria el número (`v2.0.1`, `v2.0.2`…), passa `make prova`, fa el programa i el publica. Només la darrera feina té permís per publicar, i no executa res del projecte.
- **Sempre es compara amb la darrera versió publicada,** no amb la fusió anterior. Així cap canvi no queda sense publicar. Ho decideix `eines/publica/tria.sh`.
- **El fitxer** és `espigol-linux-x86_64`, fet amb musl: no depèn del sistema on funcioni.
- **La versió de Rust és fixa,** a `rust-toolchain.toml`. Les accions de fora es criden pel seu codi exacte.
- **La instal·lació que funciona no es toca mai.** Se'n fa una al costat amb una còpia de les dades, es prova i s'hi muda. Els scripts no van en aquest repositori.
- **`/salut`** diu la versió i si el programa pot llegir totes les dades. No demana sessió. Si és tancat per repassar una còpia, també contesta bé.

**L'adreça pública** es diu amb `--adreca`, i ha de ser `https://` i el nom, sense res més. La web només contesta a aquest nom i als d'aquest ordinador, i cada un només accepta peticions que surtin d'ell mateix. L'HTTPS el posa un altre programa, al davant.

## Com es comprova

- **A cada *pull request*,** GitHub passa `make prova`.

- **Proves de regles:** l'ordinador inventa milers de casos i cerca el que romp una regla.
- **Comparació amb la v1** amb les dades del 2025 i del 2026, per als càlculs que també feia.
- **Exemples fets a mà i aprovats per en Pere** per als càlculs nous.

## Rattle

Rattle permet *demostrar* que un càlcul compleix les seves regles. El deixam fins que la v2 estigui completa del tot; mentrestant, el llenguatge i la manera de connectar-lo amb Rust maduraran. Com que el domini no depèn de ningú, llavors es podrà refer sense tocar la resta.

## Encara per decidir

| Què | Abans de |
|---|---|
| Una llista de missatges pendents, per tornar a enviar els que fallin | Enviar reclamacions |
