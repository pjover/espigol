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

Cal tenir [Rust](https://rustup.rs). N'hi ha prou amb dues ordres:

```bash
make prova     # ho compila i ho comprova tot
make instala   # posa el programa a ~/.cargo/bin/espigol
```

Fer la primera fitxa, obrir un any inventat i veure-ho a la web:

```bash
export ESPIGOL_DADES=prova.db ESPIGOL_PERSONA=1
espigol soci crea --nom Aina --llinatges Inventada --alies aina --tipus productor --alta 2020-01-31 --confirma
espigol any obre --any 2027 --corrent 1000 --inversio 2000 --confirma
espigol web
```

El primer soci que s'apunta surt d'administrador, i és l'únic que es pot fer sense dir qui ets. Després, `ESPIGOL_PERSONA` (o `--persona`) diu quin soci ets, amb el número o amb l'àlies.

Sense `--confirma`, l'ordre només diu com quedaria. La web encara no demana qui ets, i per això només s'obre des del mateix ordinador.

`espigol --version` diu de quin commit surt el programa instal·lat.

## Llicència

GPL-3.0. Vegeu [LICENSE](LICENSE).
