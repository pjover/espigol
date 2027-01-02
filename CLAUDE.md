# Espígol 2

Gestió dels ajuts anuals de la Cooperativa d'Estellencs. Es fa en Rust.

## On és cada cosa

Llegeix només el que necessitis per a la feina:

| Document | Quan |
|---|---|
| `docs/producte.md` | Abans de tocar **què fa** el programa: regles, paraules, qui pot fer què |
| `docs/arquitectura.md` | Abans de tocar **com està fet**: capes, llibreries, codi nou |
| `docs/full-del-sobre.md` | Si canvien les ordres de les còpies de seguretat. El full ple, mai aquí |
| `docs/dissenys/` | Per saber **per què** es va decidir una cosa. Tenen data i no es posen al dia |
| `docs/esborranys/` | El que encara es discuteix. No és cap decisió |

- Si un disseny vell i `producte.md` o `arquitectura.md` no diuen el mateix, valen aquests dos.
- Una decisió nova s'escriu a `producte.md` o a `arquitectura.md`, en un sol lloc, dins la mateixa *pull request* que l'aprova.
- Una regla de negoci no va mai a `arquitectura.md`, ni una llibreria a `producte.md`.

## Llengua

- Tot en català: converses amb en Pere, documents, tiquets, missatges de git, noms del codi i comentaris.
- Paraules planeres. Explica les coses com un mestre a un alumne: primer la idea, després el detall, i un exemple si ajuda. Si cal una paraula tècnica, explica-la el primer cop.
- Els documents que generi EGM també van en català, encara que les plantilles siguin en anglès.
- Excepció: el que imposen les eines (paraules clau del llenguatge, `src/`, `Cargo.toml`, `CLAUDE.md`).

## Regles que no es poden rompre

- Mai nombres amb coma flotant per als doblers.
- El domini no depèn de bases de dades, fitxers ni pantalles.
- Cap porta (CLI, MCP, web o WhatsApp) no es bota el catàleg d'operacions. Les úniques excepcions són comprovar qui és algú, les còpies de seguretat i `/salut` (`docs/arquitectura.md`).
- Una operació no està acabada sense la seva pàgina web, i sense WhatsApp si la fan els socis.
- Mai facis passar una prova canviant el que comprova, si en Pere no ho ha demanat. Si una regla no es compleix, digues quina i per què.

## Manera de fer feina

- Cada feina té un tiquet a GitHub. Una branca per tiquet i una *pull request* que el tanca (`Closes #N`).
- No donis res per acabat sense ensenyar l'ordre que ho comprova i el seu resultat.
- **Fusionar publica una versió,** si canvia res més que documents. Abans de demanar el sí, ha d'estar provat.
- `make prova` ho comprova tot, i ha de passar abans de pujar res. `make instala` posa el programa en aquest ordinador.
- Per provar la web es fa servir Brave, amb l'extensió de Claude.
- **L'elefant i el peix (EGM), sempre que convengui.** Val per a tot el que s'hagi de pensar: una operació nova, una regla de negoci, un canvi d'arquitectura o qualsevol feina amb més d'un camí bo.
  1. L'elefant (l'agent de la conversa) pregunta a en Pere, d'una en una, fins que el problema és clar.
  2. Quan en Pere diu que està a punt, el critiquen uns peixos: agents nous que no saben res de la conversa.
  3. L'elefant escriu el disseny, i el tornen a llegir uns altres peixos.
  4. En Pere l'aprova, i llavors es programa.

  No cal per a feines petites i clares: un text, un error amb una sola solució o una fusió.
- Els dissenys segueixen EGM. Els fitxers es diuen `AAMMDD Tema.md`.
- EGM artifact directory: docs/esborranys
- Un disseny aprovat es mou a `docs/dissenys/`.

## Privacitat

**Aquest repositori és públic.** Qualsevol pot llegir el codi, l'historial, els tiquets, els comentaris i les *pull requests*, també les versions antigues.

**Cap tiquet, cap fitxer de codi i cap document Markdown pot fer menció a servidors ni a infraestructura privada:** ni noms de màquines, ni adreces, usuaris o ports, ni com s'hi connecta, ni scripts per fer-ho. Tot això va a la carpeta `infra/`, que és fora del repositori.

Tampoc no hi posis mai:
- dades reals: noms de socis, factures, imports ni adreces. Per als exemples i les proves, inventa-les
- contrasenyes, claus ni *tokens*, ni on es guarden

La norma val també per als noms de branca, els missatges de commit i els comentaris. Si un script necessita una dada d'aquestes, que la llegeixi d'un fitxer de fora o d'una variable d'entorn.

**Abans de pujar res o d'escriure un tiquet**, repassa'l amb aquesta llista. Si dubtes, no ho posis i demana-ho a en Pere.

Un control automàtic (`eines/privacitat/`) atura les pujades i els tiquets que continguin res d'això, però no ho veu tot. Si s'atura, canvia el text: no te'l saltis mai. Si diu que no està instal·lat, executa `python3 eines/privacitat/control.py instala`.

**Si s'hi escapa alguna cosa**, editar no basta: git i GitHub guarden les versions antigues. Avisa en Pere de seguida, canvia la clau si n'era una, i proposa-li refer l'historial o esborrar el tiquet. No ho facis sense el seu sí.
