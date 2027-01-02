# El full del sobre

És el que s'imprimeix i es posa dins el sobre tancat de la cooperativa, amb la clau que obre les còpies de seguretat.

**Com es fa servir:** copia aquest text **fora d'aquest repositori**, emplena-hi els espais `[…]` i imprimeix-lo. El full ple no ha de ser mai aquí: aquest repositori és públic.

**Les claus** les fa `espigol copia claus`. Desa la que tanca al fitxer `clau-que-tanca.txt`, i ensenya la que obre per pantalla, sense desar-la enlloc. S'ha d'executar a l'ordinador de qui tendrà la clau, en una finestra de terminal normal. **Mai a la màquina, ni dins el xat amb un agent:** el que surt allà queda desat. La que obre va al gestor de contrasenyes i al full. El fitxer de la que tanca va a la màquina.

**Abans de tancar el sobre, prova'l:** segueix la pàgina 2 sencera, amb una còpia de dades inventades, i **escriu la clau a mà des del paper**. Així se sap que està ben impresa.

---

## Pàgina 1. Per a qualsevol

**Què és això.** La clau per llegir les còpies de seguretat d'Espígol, el programa dels ajuts de la cooperativa.

**Quan s'ha d'obrir.** Només si s'han perdut les dades del programa i no es pot trobar en Pere.

**Què has de fer:**

1. Telefona a `[nom i telèfon]`. Si no contesta, a `[nom i telèfon]`.
2. Dona-li aquest sobre **en mà**.
3. Apunta aquí el dia i qui l'ha obert: `________________________`

**No enviïs mai la clau** per WhatsApp, per correu ni en una foto. Qui la té pot llegir les dades de tots els socis.

**On són les còpies:** `[on són, i com s'hi entra]`

**La clau:**

```
[AGE-SECRET-KEY-PQ-1…]
```

Feta el dia `[data]`. Si n'hi ha una altra de més vella a sota, serveix per a les còpies fetes abans d'aquest dia.

---

## Pàgina 2. Per a una persona que hi entengui

El que va entre `[…]` ja hauria d'estar ple. Necessites un ordinador amb macOS o Linux.

### 1. Agafa una còpia

Són a `[on són]`. Es diuen `espigol-ANY-MES-DIA-HORA.age`, amb l'hora universal. Normalment vols la més nova. Posa-la en una carpeta **que no es copiï tota sola** a Dropbox, iCloud ni cap altre lloc semblant.

### 2. Obre-la

**Amb Espígol.** El codi és a `https://github.com/pjover/espigol`. Amb Rust instal·lat, `make instala` posa el programa a `~/.cargo/bin/espigol`. Llavors:

```
espigol copia recupera FITXER.age --a ~/recuperada
```

Et demanarà la clau. Mentre l'escrius no es veu. Tant és si poses majúscules o minúscules. En acabar diu de quin dia és la còpia i quants socis hi ha.

**Sense Espígol.** Fa falta `age`, versió 1.3 o més nova, de `https://github.com/FiloSottile/age`:

```
mkdir -m 700 ~/recuperada && cd ~/recuperada
age -d -o copia.tar RUTA/FITXER.age
tar -xf copia.tar && rm copia.tar
```

`age` no demana la clau: l'ha de llegir d'un fitxer. Escriu-la en majúscules dins `clau.txt`, afegeix `-i clau.txt` a l'ordre `age -d`, i **esborra `clau.txt` en acabar**.

A la carpeta hi trobaràs `dades.db`, que és una base de dades SQLite normal, i `adjunts`, amb els documents.

### 3. Torna a posar el programa en marxa

1. Entra a la màquina: `[com s'hi entra]`.
2. Atura la web i la còpia de cada dia: `[ordres]`.
3. Si encara hi ha el fitxer de dades vell, mou-lo a una altra carpeta **amb els dos que l'acompanyen**, acabats en `-wal` i `-shm`.
4. Posa `dades.db` al mateix lloc i amb el mateix nom que el vell: `[ruta del fitxer de dades]`. Els adjunts, a `[ruta]`. Duu-los-hi per una connexió segura.
5. Engega la web: `[ordre]`. A tothom li sortirà que Espígol està tancat. Està bé.
6. Repassa les dades. `1` és el número de soci d'un administrador:

   ```
   espigol --dades FITXER --persona 1 copia repassa
   ```

7. Corregeix el que hagi canviat després de la còpia. Per exemple, per llevar un mòbil robat:

   ```
   espigol --dades FITXER --persona 1 soci canvia --soci 2 --mobil "" --confirma
   ```

8. Quan tot estigui bé, repeteix l'ordre del pas 6 amb `--confirma`. Això obre la web.
9. Fes una còpia nova, i torna a engegar la de cada dia: `[ordres]`.
10. Avisa els socis de quin dia són les dades. Per entrar, han d'escriure «entrar» al WhatsApp, com sempre.

### 4. Esborra el que ja no serveix

- La carpeta `recuperada`, **a tots els ordinadors** on l'hagis posada. Té dades sense tancar.
- El fitxer `clau.txt`, si l'has fet.
- El fitxer de dades vell, quan tot funcioni.

Si algú més ha pogut veure la clau, s'ha de canviar, i s'han d'esborrar totes les còpies fetes amb ella.

### Què no hi ha dins la còpia

- L'accés a la màquina: `[on és]`
- La clau que tanca, que és la que fa les còpies. Es pot tornar a treure de la que obre: `age-keygen -y clau.txt`
- La configuració del programa: `[on és]`
- Les contrasenyes d'altres serveis: `[on són]`
