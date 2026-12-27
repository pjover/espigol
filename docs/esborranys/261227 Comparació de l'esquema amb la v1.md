# Comparació de l'esquema amb la v1

Compara l'esquema fet a mà de la versió 2 amb el que ja fa la versió 1, per saber què coincideix, què falta i què hi ha de nou. És la base per escriure el pla (#8).

**En tres frases:**
- L'esquema cobreix bé els socis, les previsions i els documents per al Consorci, i hi afegeix coses que la v1 no té: finques, pressupostos, fotos, deute per soci i reclamació de pagaments.
- Hi falten sobretot **regles de càlcul**: com es reparteix el pressupost, com baixa l'ajut concedit fins a cada previsió i com es calcula el que es torna a cada soci.
- En quatre punts l'esquema i la v1 **no diuen el mateix**: els estats de l'any, l'IVA, l'ajut per grups i el màxim per soci. S'han de decidir abans de programar (preguntes 1 a 4).

## Paraules

| Paraula | Què vol dir |
|---|---|
| Previsió | Una despesa que es vol fer durant l'any. El codi és `CP`, l'any i un número: `CP26042` |
| Àmbit | De qui és la despesa: de tota la cooperativa (comuna), d'una secció o d'un soci |
| Taxonomia | La classificació de les despeses: tipus i subtipus, diferents cada any |
| Taula de repartiment | Quin tant per cent paga cada soci d'una despesa compartida. Sempre suma 100 |
| Consorci | Qui dona l'ajut |

## L'esquema, passat a text

### Mòduls independents
Usuaris i login · Préstecs · Ajuts · Control agronòmic

### Socis
- Tipus: productor, patrocinador, col·laborador
- Dades personals
- Dades d'associació: alta, aportació
- Rols: admin, comú, secció (oliva, ramaderia, vinya)

**Socis productors**, a més:
- Dades de login
- Finques:
  - nom
  - ubicació (polígon, parcel·la, municipi…)
  - superfície total i de cada cultiu
  - registres (RIA, CBPAE, REA…)
  - contracte de lloguer amb la cooperativa: data inicial, data final i PDF

### Previsions
- Codi (CP), nom, descripció, any
- Àmbit: comuna, de secció, personal
- Taula de repartiment *(configurable per anys)*
- Imports totals: base, IVA
- Taxonomia *(configurable per anys)*: ajuts del Consorci, o interna de la cooperativa (sense ajuts)
- Data prevista, pressuposts, fotos
- Dades addicionals: declaració responsable d'aplicació, dades del marge, dades del tancament
- Deute per soci, a partir dels imports i del repartiment
- Import recuperable per soci: l'IVA no es recupera *(configurable per anys)*; relacionat amb la taxonomia
- **Informes:** resum de previsions, amb totals fins a una data, per secció i per soci

### Ajuts
- Codi de la previsió (CP)
- Imports, cadascun amb la seva data: sol·licitat, preconcedit, justificat, concedit, tornat
- **Informes:** projecte d'actuació (E), pressupost (F), sol·licitud (A), relació certificada de socis (A4), declaració responsable (B)

### Finançament
- Ingrés: import, data i tipus (saldo inicial, o previsió amb el seu CP)
- **Informes:** resum de l'estat, general i per soci; reclamació de pagament, conjunta o per soci, fins a una data

### Interruptors de l'any

| Interruptor | Què permet |
|---|---|
| `PREVISIONS_CR` | **Alta de l'any** (admin): copiar la taxonomia de l'any anterior, posar els saldos inicials dels deutes i les dades dels socis. **Alta de previsions**: les comunes (rol comú), les de secció (rol secció) i un marge de maniobra per a imprevists (admin). **Factures**: tothom pot introduir les de previsions que ja existeixen |
| `ALTA_PREVISIONS_SOCIS` | Els socis poden crear previsions, amb control de l'import màxim. Cal un pressupost, i tres si l'import supera un límit *(configurable per anys)*. Segons la taxonomia, s'han d'omplir dades obligatòries (contracte de lloguer, marges…). Igual per a les comunes i de secció |
| `EDICIO_PREVISIO_SOCIS` | Els socis poden afegir factures i fotos, confirmar o cancel·lar la previsió, modificar les dades addicionals i canviar l'import si no supera el màxim per soci o «aquest import ja s'ha destinat a una altra previsió» |
| `AJUT_PRESENTAT` | Les previsions ja no es poden modificar |

## Llista 1. Què coincideix

| Tema | Què tenen en comú | Què canvia a l'esquema |
|---|---|---|
| Socis | Els tres tipus, dades personals i data d'alta | Hi afegeix l'aportació. El RIA passa del soci a la finca |
| Seccions | Oliva, ramaderia… | A la v1 són dades: se'n pot afegir una sense tocar el programa |
| Rols | Qui pot fer previsions comunes i de secció | A la v1 cal ser del Consell Rector i tenir-ne una autorització. A l'esquema són rols |
| Login | Cada soci entra amb el seu usuari | A la v1 hi poden entrar tots els socis; a l'esquema, els productors |
| Any nou | Copia la taxonomia de l'any anterior | Hi afegeix els saldos inicials dels deutes |
| Taxonomia | Tipus i subtipus per any, i despesa interna sense ajut | Cap diferència important |
| Previsions | Codi, nom, descripció, àmbit, data prevista, subtipus | Hi afegeix l'IVA: la v1 només en guarda la base |
| Confirmar o cancel·lar | La v1 activa o desactiva una previsió sense esborrar-la | A la v1 ho fa l'administrador; a l'esquema, el soci |
| Taules de repartiment | Per any, amb un tant per cent per soci | Cap diferència important |
| Factures | S'introdueixen contra previsions que ja existeixen | L'esquema no diu quines dades tenen (vegeu la llista 2) |
| Imports de l'ajut | Sol·licitat, preconcedit («autoritzat» a la v1), justificat («executat») i concedit | La v1 els té per grup de previsions; l'esquema, per previsió i amb data |
| Doblers dels socis | El que cada soci avança, lligat a previsions | «Préstec» a la v1, «ingrés» a l'esquema |
| Documents del Consorci | Projecte d'actuació (E) i pressupost (F) | Hi afegeix A, A4 i B |
| Informe de previsions | Totals, per secció i per soci | Hi afegeix «fins a una data» |
| Estat dels socis | Balanç de préstecs | «Resum de l'estat», general i per soci |

## Llista 2. Què falta a l'esquema

### Regles de càlcul

Són el cor de la v1, i el que hem de poder demostrar amb Rattle.

1. **Dos pressuposts separats.** Cada any té un màxim per a despesa corrent i un altre per a inversió. Cada tipus de despesa va a un dels dos, o queda fora d'ajuts.
2. **Ordre de repartiment.** Dins cada pressupost, primer es paguen senceres les despeses comunes, després les de secció, i el que queda és per als socis.
3. **Repartiment just entre socis.** Si no n'hi ha prou per a tots, qui demana menys de la mitjana ho rep tot, i la resta es reparteix a parts iguals entre els altres. Exemple: queden 900 € i tres socis demanen 100, 500 i 800. El primer rep 100, i els altres dos, 400 cadascun.
4. **Prorrata dins cada soci.** Si un soci rep menys del que demanava, la retallada es reparteix entre les seves previsions en proporció.
5. **Avís si les seccions es passen.** La v1 proposa quant hauria de tocar a cada secció segons quants productors té.
6. **Import aprovat.** El resultat d'aquest càlcul queda desat a cada previsió. Si després se'n canvia una, s'ha de tornar a calcular abans de demanar l'ajut.
7. **Grups d'ajut (concessions).** L'ajut no es demana previsió per previsió: s'ajunten les que tenen el mateix subtipus i el mateix nom.
8. **De l'ajut del grup a cada previsió.** Compta el més petit entre el concedit i l'executat del grup, i es reparteix segons el que ha gastat cada previsió. Només compten les factures pagades del tot.
9. **Quant es torna a cada soci.** La seva part de l'ajut segons la taula de repartiment, sense passar mai del que va avançar i es va gastar.
10. **Doblers no gastats.** Si un soci va avançar més del que han costat les factures, la diferència se li torna sencera. No és ajut ni pèrdua.
11. **Pèrdua assumida.** El que es va gastar i l'ajut no cobreix se'l queda el soci. La despesa fora d'ajuts s'assumeix sencera.
12. **Cèntims exactes.** En repartir l'ajut i les devolucions, els cèntims que sobren es donen un a un, i la suma quadra. En canvi, el repartiment just i la prorrata (regles 3 i 4) arrodoneixen cada import per separat, i hi pot ballar algun cèntim. És un bon lloc per aprofitar Rattle.

### Dades

- **Factura:** emissor, NIF, número, data, base, IVA, total, fitxer i notes. El total es guarda a part perquè, amb retenció d'IRPF, no és base més IVA.
- **Una factura per a moltes previsions**, i una previsió amb moltes factures. Cada enllaç té la seva part de base, IVA i total.
- **Pagaments:** una factura es pot pagar en diverses vegades.
- **Devolucions als socis:** cada una amb data, import i previsions. L'esquema té els ingressos, però no les sortides, si no és que «import tornat» vol dir això.
- **Data límit** per presentar previsions i **imports màxims** de l'any.
- **Data d'alta i import aprovat** de cada previsió.

### Vida de l'any

La v1 té sis estats en ordre: previsions obertes, previsions tancades, ajut presentat, ajut autoritzat, ajut concedit i tancat. L'esquema no té res equivalent als tres darrers. Tampoc no diu fins quan es poden canviar les factures, les taules de repartiment o la taxonomia, ni com es torna enrere si ens equivocam.

### Informes

- **Conciliació:** demanat, autoritzat i concedit davant l'executat, amb un avís a cada previsió (sense factura, pagament pendent, gastat de més…).
- **Repartiment d'ajuts:** l'ajut final entre comú, seccions i socis, amb base i IVA separats, i una comprovació de sumes.
- **Informes desats:** la v1 guarda cada informe tal com era el dia que es va fer. El PDF, el Markdown i el web surten sempre de la mateixa còpia.

### Eines

- Exportar i importar un any sencer. Ens fa falta per a #9 i #10.
- Importar de cop previsions, factures i concessions.
- Còpies de seguretat i restauració.
- Registre de qui ha canviat què i quan.
- Simular un canvi abans de fer-lo.
- Línia d'ordres, pantalla de terminal i eines per a models de llenguatge.
- Enviar correus amb l'enllaç per entrar.

## Llista 3. Què hi ha de nou

| Novetat | Detall |
|---|---|
| Finques | Ubicació, superfície per cultiu, registres i contracte de lloguer amb PDF |
| Aportació del soci | Dins les dades d'associació |
| Pressuposts | Un d'obligatori, i tres a partir d'un import |
| Fitxers i fotos | A les previsions i als contractes. La v1 només apunta on és el PDF de la factura |
| Dades addicionals | Marges, tancaments i declaració responsable, obligatòries segons la taxonomia |
| IVA a la previsió | Per saber el cost real abans de tenir la factura |
| Deute per soci | Quant ha de posar cada soci. La v1 només sap el que ha posat |
| Saldo inicial | El deute passa d'un any a l'altre. A la v1 cada any va a part |
| Reclamació de pagament | Conjunta o per soci, fins a una data |
| Màxim per soci | Es controla quan es crea la previsió, i no al final |
| Marge de maniobra | Una reserva per a imprevists |
| Factures des del web | Les introdueixen els socis; a la v1, només l'administrador |
| Data de cada import | Quan s'ha sol·licitat, preconcedit, justificat, concedit i tornat |
| Documents A, A4 i B | Sol·licitud, relació certificada de socis i declaració responsable |
| Control agronòmic | Un mòdul nou. L'esquema només en diu el nom |

## Preguntes per a en Pere

### Primer, les que canvien el disseny

1. **Estats de l'any.** Vols els interruptors de l'esquema, que es poden combinar, o els sis estats en ordre de la v1? *Proposta:* mantenir els estats en ordre, i que cada estat digui què pot fer cada rol. Així no hi ha combinacions impossibles, com «ajut presentat» i «alta oberta» alhora.
2. **IVA.** L'esquema diu que l'IVA no es recupera, configurable per anys. La v1 el torna en la mateixa proporció que l'ajut: si l'ajut cobreix la meitat, torna la meitat de l'IVA. Quina regla val per al 2025 i el 2026, i quina a partir del 2027?
3. **Ajut per previsió o per grup.** El Consorci continua concedint per grups? Si és així, *proposta:* guardar els imports per grup i calcular els de cada previsió.
4. **Màxim per soci.** Com es calcula? És igual per a tothom i es fixa a principi d'any, o depèn del que queda després de les despeses comunes i de secció? Si hi ha màxim, encara fa falta el repartiment just?

### Després, les que aclareixen l'esquema

5. **«Import tornat».** És el que la cooperativa torna al soci, o el que s'ha de tornar al Consorci?
6. **«Aquest import ja s'ha destinat a una altra previsió».** Vol dir que un soci pot pujar una previsió si n'ha baixat una altra?
7. **Marge de maniobra.** És una previsió comuna més, o una reserva que redueix el que queda per repartir? Què passa si no es gasta?
8. **Saldo inicial.** Pot ser a favor del soci i en contra? S'escriu a mà o surt de tancar l'any anterior?
9. **Factures amb l'ajut presentat.** `AJUT_PRESENTAT` bloqueja les previsions. Les factures es poden continuar afegint? A la v1, sí, fins que l'ajut és autoritzat.
10. **Qui revisa les factures dels socis?** Compten de seguida, o les ha de validar algú?
11. **Login.** Només els productors, o tots els socis com ara?
12. **Dades obligatòries.** Quins subtipus demanen marge, tancament o contracte de lloguer, i quins camps té cada formulari?
13. **Control agronòmic.** Què hi vols, i entra en aquesta primera versió? *Proposta:* deixar-lo per a més endavant.

### Idees de la v1 que tampoc no surten a l'esquema

14. El registre d'hores, els albarans d'oli i la ponderació de les despeses de secció segons el nombre de socis estaven apuntats com a pendents. Els volem a la v2?

## Annex. On és cada operació de la v1

Serveix per comprovar que no se n'ha oblidat cap.

| Operacions de la v1 | On surt |
|---|---|
| `partner create`, `partner list`, `partner show`, `partner update` | Llista 1, socis |
| `partner set-sections`, `section create`, `section list`, `section update` | Llista 1, seccions |
| `partner set-board`, `board-auth grant`, `board-auth list`, `board-auth revoke` | Llista 1, rols |
| `partner missing`, `partner complete` | Llista 1, login |
| `year create` | Llista 1, any nou |
| `expense-type create`, `expense-type delete`, `expense-type list`, `expense-type update` | Llista 1, taxonomia |
| `expense-subtype create`, `expense-subtype delete`, `expense-subtype list`, `expense-subtype update` | Llista 1, taxonomia |
| `forecast create`, `forecast delete`, `forecast list`, `forecast show`, `forecast update` | Llista 1, previsions |
| `forecast set-enabled` | Llista 1, confirmar o cancel·lar |
| `repartition table create`, `repartition table delete`, `repartition table list`, `repartition shares list`, `repartition shares set` | Llista 1, taules de repartiment |
| `loan deposit create`, `loan deposit delete`, `loan deposit list`, `loan deposit update` | Llista 1, doblers dels socis |
| `report projecte compute`, `report projecte generate` | Llista 1, documents del Consorci |
| `report forecast generate`, `report forecast latest`, `report forecast preview` | Llista 1, informe de previsions; el càlcul, a la llista 2, regles 1 a 6 |
| `report loan-balance compute`, `report loan-balance generate`, `report loan-balance latest` | Llista 1, estat dels socis; el càlcul, a la llista 2, regles 8 a 12 |
| `invoice create`, `invoice delete`, `invoice list`, `invoice update`, `invoice totals` | Llista 1, factures; les dades, a la llista 2 |
| `concession create`, `concession delete`, `concession list`, `concession update` | Llista 1, imports de l'ajut; els grups, a la llista 2, regla 7 |
| `loan refund create`, `loan refund delete`, `loan refund list`, `loan refund update` | Llista 2, dades |
| `year edit`, `year list`, `year show` | Llista 2, dades |
| `year advance`, `year retreat` | Llista 2, vida de l'any |
| `report reconciliation compute`, `report reconciliation generate`, `report reconciliation latest` | Llista 2, informes |
| `report aid-distribution compute`, `report aid-distribution generate`, `report aid-distribution latest` | Llista 2, informes |
| `year export`, `year import`, `forecast import`, `reconciliation import` | Llista 2, eines |
| `backup create`, `backup list`, `backup restore`, `mail test` | Llista 2, eines |
