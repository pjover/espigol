# Publicar versions i tenir el programa sempre en marxa

Com es fa una versió nova, com arriba a funcionar i com se sap si alguna cosa va malament. És el disseny del tiquet [#27](https://github.com/pjover/espigol/issues/27).

**Estat:** aprovat per en Pere el 2 de gener de 2027 i revisat per onze lectors que no coneixien el projecte.

## El problema

Espígol només funciona a l'ordinador de qui el programa. Els socis hi han d'arribar des de ca seva, i si la màquina es romp no s'ha de perdre tot.

## En poques paraules

1. Quan es fusiona una *pull request*, GitHub passa les proves, fa el programa i el publica tot sol.
2. La màquina la troba i se la posa tota sola. La prova a part, amb una còpia de les dades, i només l'hi deixa si respon.
3. La web accepta la seva adreça pública, sempre amb HTTPS.
4. Cada dia es fa una còpia de seguretat, i surt de la màquina. Si la màquina es romp, es pot perdre el que s'ha escrit des de la darrera còpia que ha sortit: normalment, un dia com a molt.
5. Si falla la web, la còpia o l'actualització, en Pere rep un correu. L'envia un altre ordinador: si aquest s'atura, no n'arriba cap, i al cap de tres dies ho avisa la pàgina d'inici.

**No hi entra:** el WhatsApp de veres (#28), desfer canvis amb una còpia (#47) ni passar-hi les dades de la versió 1. Fins que els comptes de la versió 2 no donin igual que els de la versió 1, el programa publicat només té dades inventades.

**On funciona, com s'hi arriba i amb quins scripts no s'escriu aquí,** perquè aquest repositori és públic.

## Paraules

| Paraula | Què vol dir |
|---|---|
| La màquina | L'ordinador on Espígol funciona cada dia |
| *Pull request* | Una proposta de canvi. Fusionar-la és acceptar-la |
| `main` | La branca de git on hi ha el codi acceptat |
| El flux | El fitxer que diu a GitHub quines passes ha de fer |
| `make prova` | L'ordre que passa totes les proves |
| Una versió | El programa tal com era en un moment, amb un nom com `v2.0.1` |
| L'empremta | Un número que surt del contingut d'un fitxer. Si en canvia una lletra, canvia l'empremta |
| Enllaç d'emergència | El que fa l'administrador des de la terminal perquè algú pugui entrar sense WhatsApp |
| Assajar una còpia | Obrir-ne una amb la clau, per saber que serveix |

## Publicar una versió

**Fusionar una *pull request* publica una versió, si canvia res més que documents.** Ningú no ha de fer res més: fusionar-la ja és dir que sí.

El número el posa GitHub: el més alt dels publicats, més u. El primer és `v2.0.1`. Si se'n fusionen unes quantes seguides, poden sortir juntes en una sola versió.

Ho fa `.github/workflows/publica.yml`, amb tres feines:

| Feina | Què fa | Permisos |
|---|---|---|
| `prova` | Mira si s'ha de publicar, tria el número i passa `make prova` | Només llegir |
| `compila` | Fa el programa, amb el número de la versió a dins | Només llegir |
| `publica` | Publica el fitxer fet. No executa res del projecte | Publicar |

**Què es compara.** Sempre amb el codi de la darrera versió publicada, no amb la fusió anterior. Així, si una publicació falla o se'n salta una, la següent ja duu aquells canvis. Si el codi que es vol publicar no inclou tot el de la darrera versió, s'atura: seria publicar codi vell. Compten com a documents `docs/`, `eines/`, `.claude/`, `LICENSE` i els `.md` de l'arrel. `recursos/` no, perquè el logo i la lletra van dins el programa.

**En quin ordre es publica.** Una versió publicada ja no es pot canviar, i per això el fitxer hi ha de ser abans:

1. Esborra l'esborrany del mateix número, si en va quedar cap d'un intent fallit.
2. En crea un, que apunta al codi exacte que s'ha provat.
3. Hi puja el fitxer, i mira que l'empremta que diu GitHub és la que toca.
4. El publica. El nom a git es crea en aquest moment.

Si falla, es torna a executar el flux sencer, perquè torni a triar el número.

**Detalls:**

- El fitxer es diu `espigol-linux-x86_64` i no va comprimit. Es compila per a `x86_64-unknown-linux-musl`, que no depèn del sistema on funcioni.
- `ESPIGOL_VERSIO` només es posa a `compila`.
- `rust-toolchain.toml` fixa la versió de Rust, amb `rustfmt` i `clippy`. Així un canvi de fora no atura una publicació.
- El flux sencer va d'un en un (`concurrency`), sense aturar el que ja està en marxa.
- Les accions de fora, que són passes fetes per altra gent, es criden pel seu codi exacte i no pel nom, que es pot canviar.
- No hi ha cap clau ni contrasenya desada a GitHub.

Les *pull requests* també passen `make prova` a GitHub, amb `.github/workflows/prova.yml`.

## Actualitzar-se

La màquina mira sovint quina és la darrera versió publicada. Només fa res si és **més alta** que la que té i no és a la llista de les que han fallat.

La idea és com fer obres en una casa nova en lloc de fer-les a la que vius: **la instal·lació que funciona no es toca mai.** Se'n fa una de nova al costat, amb el programa nou i una còpia de les dades. Si va bé, hi feim la mudança. Si no, ens quedam on érem.

1. Baixa el programa i comprova que l'empremta és la que diu GitHub.
2. Tanca la web i fa la instal·lació nova.
3. L'engega de prova, sense ningú de fora, i espera que `/salut` contesti bé, un minut com a molt. És una adreça de la web que diu si el programa va bé i quina versió és.
4. Si va bé, la posa com a bona. És un sol canvi: o s'ha fet o no s'ha fet.
5. Si no, apunta la versió a la llista.
6. Obre la web.

Els socis es troben la web tancada uns segons, o un parell de minuts si falla. **Com que ningú no hi pot entrar mentrestant, no es perd res.** Qui ja havia entrat continua dins, i no ha de demanar cap enllaç nou.

**Si se'n va la llum enmig, no s'ha de reparar res.** Abans del pas 4, la bona encara és la vella. Després, ja és la nova.

**Qui entrés al compte de GitHub d'en Pere podria publicar un programa dolent,** i la màquina se'l posaria. És un perill acceptat a canvi que s'actualitzi sol. El compte ha de tenir la verificació en dos passos.

### Tornar enrere a mà

Serveix per quan la versió nova respon, però fa una cosa malament. En Pere tria a quina vol tornar. Va igual: es fa una instal·lació nova, es prova i s'hi muda. N'hi ha de dues formes:

| Forma | Programa | Dades | Què es perd |
|---|---|---|---|
| Normal | El que es triï | Les d'ara | Res |
| Amb dades | El que es triï | Les d'abans d'actualitzar | El que s'ha escrit des de llavors. Demana confirmació |

La normal no serveix si la versió nova havia canviat la forma de les dades, perquè l'anterior no les sap llegir. Llavors ho diu, no toca res i queda la que hi havia.

La versió que es lleva s'apunta a la llista, perquè no s'hi torni a posar tota sola. Les instal·lacions velles es conserven amb les seves dades set dies més, des que deixen de ser la bona, i després s'esborren. Passats aquests dies, només es pot tornar enrere de la forma normal.

## Canvis al programa

Aquest apartat és per a qui programa.

### `/salut`

Una adreça nova que diu si el programa va bé. No demana sessió.

| Com està | Contesta |
|---|---|
| Pot llegir les dades | `200` i la versió: `v2.0.1` |
| Tancat mentre es repassa una còpia | `200` i `v2.0.1 tancat` |
| No pot llegir les dades | `503`, sense dir per què. El motiu surt al terminal |

- «Llegir les dades» és llegir de veres, en una sola transacció, totes les fitxes, tots els anys i si és tancat. Mirar només si és tancat donaria per bona una versió que no entén les fitxes.
- És una funció pròpia del catàleg, `Cataleg::salut()`, com la de repassar una còpia. No demana qui ets, i només torna bé, tancat o error. S'afegeix a les excepcions d'`arquitectura.md` i de `CLAUDE.md`.
- Guarda la resposta cinc segons, perquè ningú no pugui fer-li llegir tot sense parar.
- Va fora de `si_no_es_tancat`, perquè ha de contestar també quan és tancat.
- Ensenya la versió a qualsevol: el codi i les versions ja són públics.

### L'adreça pública

Ara la web només accepta peticions per a `127.0.0.1` i `localhost`. Acceptarà també la de `--adreca`, que ja hi és i serveix per fer els enllaços.

| `Host` de la petició | `Origin` que s'accepta |
|---|---|
| El de `--adreca` | Només el de `--adreca`, amb `https://` |
| `127.0.0.1` o `localhost` | Només `http://` i el mateix `Host`, com ara |
| Qualsevol altre | Cap: es rebutja |

- Sense `Origin`, només `GET` i `HEAD`, com ara.
- `--adreca` és esquema, nom i port, sense cap camí. La barra final es lleva.
- Si no és local i no comença per `https://`, l'ordre `web` no s'engega i diu per què. Les altres ordres no ho miren.
- El programa no posa l'HTTPS, que és la connexió xifrada: ho fa un altre programa que va al davant.

### Les còpies que surten

La màquina no sap si les seves còpies són en un altre lloc si ningú no l'hi diu. Ordre nova:

```
espigol copia surt espigol-2027-01-02-180430.age
```

L'executa qui se'n duu la còpia, després de comprovar que li ha arribat sencera. Apunta el moment a la taula `copies`, en una columna nova, `sortida`, que pot ser buida (versió 6 de les taules).

- Si no hi ha cap còpia d'aquell dia i hora, falla.
- Si ja estava apuntada, no canvia res.
- No demana quina persona és ni surt al registre de canvis, com `copia fes`: és una feina de la màquina, i no toca cap dada de la cooperativa. S'afegeix a les excepcions d'`arquitectura.md`, amb aquest motiu.
- El codi va a `adaptadors`, al costat de `fes`, i obre les dades amb `obre_existent`. `desa_copia` reescriu la fila sencera: no ha de perdre la sortida quan s'apunta un assaig.

La pàgina «Còpies de seguretat» diu quina és la darrera que ha sortit. I hi ha un avís nou, que també surt a l'inici:

> Fa 3 dies que cap còpia surt de la màquina.

Surt quan fa més de 72 hores que es va fer la darrera còpia que ha sortit. Si no n'ha sortit mai cap, es compten des de la primera.

## Com se sabrà que està bé

Proves automàtiques:

- `/salut` en els tres casos, i amb una fitxa que no es pot llegir.
- Apuntar un assaig no esborra la sortida.
- L'adreça pública s'accepta. Una altra no, i un origen amb `http://` tampoc.
- Amb una adreça pública sense HTTPS, la web no s'engega.
- `copia surt` apunta, falla si no hi és i es pot repetir.
- L'avís surt a les 72 hores i un segon, i no abans. La prova dels avisos que ja hi ha comprova el mateix que ara: a les seves còpies inventades s'hi posa que han sortit.
- Les dades de la versió 5 passen a la 6.

Amb dades inventades, en aquest ordre:

1. Es publica una versió i la màquina se la posa tota sola.
2. S'hi entra amb un enllaç d'emergència, des d'un mòbil amb la xarxa del telèfon.
3. Es publica una versió que canvia les dades i després no respon. La màquina es queda amb la que tenia, i les dades no han canviat.
4. S'apaga la màquina enmig d'una actualització, una vegada abans de la mudança i una després. En tornar, la web s'obre i no falta cap dada.
5. Es dona a la comprovació un fitxer canviat. El rebutja, i la web no s'atura.
6. Es torna enrere a mà de les dues formes, i al cap de vint minuts encara hi ha la versió vella.
7. S'atura la web, i també l'actualització, que la tornaria a engegar. Arriba un correu, i un altre quan torna.
8. Surt una còpia, es recupera en un altre ordinador i s'apunta l'assaig.

Per a la 3, el codi dolent es fusiona i es desfà després, perquè només es publica el que és a `main`. Falla només si el número comença per `v2.`. Així passa les proves, on no hi ha número, sense canviar-ne cap.

## Què s'ha descartat

| Què | Per què no |
|---|---|
| Que GitHub entri a la màquina i hi posi el programa | Hauria de tenir-ne una clau, i les instruccions serien públiques |
| Fer el programa a l'ordinador d'en Pere | En Pere prefereix que es faci sempre al mateix lloc |
| Guardar les dades i restaurar-les si falla | Un tall a mitges les podia mesclar o perdre, i cada cas demanava una reparació |
| Un fitxer signat que digui de quin codi surt el programa | Demana una eina més, i no atura qui entri al compte d'en Pere, que és el perill de veres. Només ell pot publicar |
| Un servei de fora que avisi si deixa d'arribar un senyal | En Pere no vol complicar-ho per ara |
| Una ordre per publicar | És una passa més que s'ha de recordar. Qui fusiona ja ha decidit |

## On s'escriu

- `docs/producte.md`: l'avís nou i la pàgina de les còpies.
- `docs/arquitectura.md`: com es publica, `/salut`, l'adreça pública i l'excepció de `copia surt`. «On es desplega» surt de la llista de coses per decidir.
- `README.md`: com es publica una versió.
- `docs/full-del-sobre.md`: una sola ordre posa les dades recuperades al seu lloc. Ara els passos xocarien amb l'actualització, que tornaria a engegar la web.
