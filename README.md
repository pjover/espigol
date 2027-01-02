<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="recursos/logo/logo-blanc.svg">
    <img src="recursos/logo/logo.svg" alt="Logo d'Espígol" width="140">
  </picture>
</p>

# Espígol

Espígol porta els comptes dels ajuts anuals d'una petita cooperativa agrícola de Mallorca, la Cooperativa d'Estellencs: què vol comprar cada soci, quina part paga l'ajut, i quants doblers torna a cadascú.

Aquesta és la versió 2. Es fa de nou, en Rust. Mentre no doni els mateixos números que la versió 1, la que compta és la versió 1.

## Com treballam

1. Cada feina és un [tiquet](https://github.com/pjover/espigol/issues), escrit amb paraules planeres.
2. Les idees grosses es pensen i es revisen abans de programar, amb el [mètode de l'elefant i el peix](https://github.com/google/elephant-goldfish-model): l'elefant ho recorda tot i escriu el disseny; el peix no recorda res i el llegeix amb ulls nous.
3. Feim una operació cada vegada, sencera: primer el càlcul, després l'informe, l'ordre, la web i el WhatsApp. Quan està provada, els socis ja la poden fer servir.

## On és cada cosa

| On | Què hi ha |
|---|---|
| [`docs/producte.md`](docs/producte.md) | Què fa el programa i amb quines regles |
| [`docs/arquitectura.md`](docs/arquitectura.md) | Com està fet per dins |
| `docs/esborranys/` | Dissenys que encara es discuteixen |
| `docs/dissenys/` | Dissenys aprovats, amb la data i el perquè |

## Provar-ho

Cal tenir [Rust](https://rustup.rs). Les ordres de cada dia:

```bash
make prova     # ho compila i ho comprova tot
make instala   # posa el programa a ~/.cargo/bin/espigol
make xat       # obre un WhatsApp de mentida, per provar com s'hi entra
```

Fer la primera fitxa, obrir un any inventat i veure-ho a la web:

```bash
export ESPIGOL_DADES=prova.db ESPIGOL_PERSONA=1
espigol soci crea --nom Aina --llinatges Inventada --alies Aina --tipus productor --alta 2020-01-31 --confirma
espigol any obre --any 2027 --corrent 1000 --inversio 2000 --confirma
espigol acces enllac --soci 1
espigol web
```

El primer soci que s'apunta surt d'administrador, i és l'únic que es pot fer sense dir qui ets. Després, `ESPIGOL_PERSONA` (o `--persona`) diu quin soci ets, amb el número o amb l'àlies.

Sense `--confirma`, l'ordre només diu com quedaria.

### Entrar a la web

A la web s'hi entra amb un enllaç que només serveix una vegada i val 15 minuts. Els socis el demanaran pel WhatsApp, escrivint «entrar». El programa encara no hi està connectat, i mentrestant hi ha dues maneres de tenir-ne un:

- `espigol acces enllac --soci 1` en fa un per al soci 1. És la porta d'emergència, i queda apuntada al registre.
- `make xat` obre un WhatsApp de mentida amb dos socis inventats: contesta com el de veres i ensenya els correus en lloc d'enviar-los.

El primer cop, la web demana que es repassin les dades. La web només escolta al mateix ordinador. Si no és a `http://127.0.0.1:8127`, s'ha de dir on és amb `--adreca`. Una adreça pública ha de ser `https://`, i l'HTTPS l'ha de posar un altre programa, al davant.

`espigol --version` diu de quin commit surt el programa instal·lat.

### Publicar una versió

No s'ha de fer res: fusionar una *pull request* en [publica una](https://github.com/pjover/espigol/releases), amb el número següent. Si només canvien documents, no. Si la publicació falla, s'ha de tornar a executar el flux sencer, no només la part que ha fallat.

### Fer les claus de les còpies de seguretat

Les còpies de seguretat van amb dues claus: una les tanca i l'altra les obre. Es fan un sol cop, **a l'ordinador de qui tendrà la clau que obre**:

```bash
espigol copia claus --a ~/clau-que-tanca.txt
```

| Clau | On surt | On ha d'anar |
|---|---|---|
| La que tanca | Al fitxer `clau-que-tanca.txt` | A la màquina on funciona el programa. No és secreta |
| La que obre | Només a la pantalla | Al gestor de contrasenyes, i impresa dins un sobre tancat. **És secreta:** qui la té pot llegir totes les còpies |

- Executa-ho en una finestra de terminal normal, **mai dins el xat amb un agent**: el que surt allà queda desat.
- La que obre no es desa enlloc. Si tanques la finestra sense guardar-la, esborra el fitxer i torna a començar.
- Si el fitxer ja existeix, l'ordre s'atura i no el toca.

Amb les claus fetes, aquestes ordres fan una còpia i la tornen a obrir:

```bash
mkdir -p ~/copies
espigol copia fes --a ~/copies --clau ~/clau-que-tanca.txt
espigol copia recupera ~/copies/FITXER.age --a ~/recuperada
```

`recupera` demana la clau que obre i deixa les dades sense tancar a `~/recuperada`: quan acabis, esborra aquesta carpeta. El que s'ha de fer si es perden les dades és a [`docs/full-del-sobre.md`](docs/full-del-sobre.md).

## Llicència

GPL-3.0. Vegeu [LICENSE](LICENSE).
