# Comparació de l'esquema amb la v1

Compara l'esquema fet a mà de la versió 2 amb el que ja fa la versió 1, per saber què coincideix, què falta i què hi ha de nou. És la base per escriure el pla (#8).

**En tres frases:**
- L'esquema cobreix bé els socis, les previsions i els documents per al Consorci, i hi afegeix coses que la v1 no té: finques, pressupostos, fotos, deute per soci i reclamació de pagaments.
- Hi falten sobretot **regles de càlcul**: com es reparteix el pressupost, com baixa l'ajut concedit fins a cada previsió i com es calcula el que es torna a cada soci.
- En quatre punts l'esquema i la v1 **no deien el mateix**: els estats de l'any, l'IVA, l'ajut per grups i el màxim per soci. En Pere ja els ha decidit (vegeu «Decisions»).

## Paraules

| Paraula | Què vol dir |
|---|---|
| Previsió | Una despesa que es vol fer durant l'any |
| CP | Codi de Previsió. `CP`, l'any i un número: `CP27001` |
| Àmbit | De qui és la despesa: de tota la cooperativa (comuna), d'una secció o d'un soci |
| Taxonomia | La classificació de les despeses: tipus i subtipus, diferents cada any |
| Taula de repartiment | Quin tant per cent paga cada soci d'una despesa compartida. Sempre suma 100 |
| Consorci | Qui dona l'ajut |
| CR | El Consell Rector de la cooperativa |
| Fons de maniobra | Reserva per a imprevists. Redueix el que queda per als socis |
| BOIB | El butlletí on es publica cada any la convocatòria, amb les normes de l'ajut |

## L'esquema, passat a text

Tal com es va dibuixar. Els canvis posteriors són a «Decisions».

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

## Decisions

Preses per en Pere el 27 de desembre de 2026. Manen per damunt de l'esquema i de la v1.

### Mòduls
Usuaris · Previsions · Finançament (abans «Préstecs») · Ajuts · Control agronòmic. D'aquest darrer només en queda el nom: per ara no s'hi fa res.

### Interruptors, i no estats
L'any no té estats: tot es governa amb interruptors, i el programa ha de prohibir les combinacions absurdes. `AJUT_PRESENTAT` passa a dir-se `AJUT_SOLICITAT`, i n'hi ha quatre de nous: `AJUT_PRE_CONCEDIT`, `AJUT_JUSTIFICAT`, `AJUT_CONCEDIT` i `AJUT_TORNAT`.

Regles proposades, **encara per confirmar**:

1. Els cinc `AJUT_…` s'encenen en ordre. Per encendre'n un, l'anterior ha d'estar encès. Per apagar-ne un, els posteriors han d'estar apagats.
2. Amb `AJUT_SOLICITAT` encès, `PREVISIONS_CR`, `ALTA_PREVISIONS_SOCIS` i `EDICIO_PREVISIO_SOCIS` han d'estar apagats.
3. Factures i fotos es poden afegir fins que s'encén `AJUT_JUSTIFICAT`, sigui quin sigui el valor dels altres. Les fotos hi entren perquè el BOIB en demana de totes les despeses per justificar l'ajut.

### Repartiment
- **Totes les previsions tenen taula de repartiment.** Si és d'un sol soci, ell hi té el 100 % i els altres el 0 %. Si és de dos, pot ser el 50 % cada un.
- **Ja no hi ha repartiment just.** Cada soci té un import màxim conegut des del principi:

  > màxim per soci = (límit de l'any − previsions comunes i de secció − fons de maniobra) ÷ socis productors a principis d'any

- **El que un soci no demana va al fons de maniobra.** El CR decideix què se'n fa.
- **Segona volta.** Si el CR ho vol, torna a encendre `ALTA_PREVISIONS_SOCIS` i els socis proposen despeses noves a compte del fons. El CR les mira i n'autoritza l'import sencer, una part o res.

Exemple amb xifres inventades:

| Pas | Import |
|---|---|
| Límit de l'any per a inversions | 50.000 € |
| Previsions comunes i de secció | −20.000 € |
| Fons de maniobra inicial | −2.000 € |
| Queda per als socis | 28.000 € |
| Màxim per soci, si són 7 | 4.000 € |
| Els socis en proposen, en total | 19.000 € |
| El que sobra va al fons | 9.000 € |
| **Fons per a la segona volta** | **11.000 €** |

**Com ho podríem fer** (proposta, encara per parlar): el fons és un compte amb entrades i sortides. Hi entra la reserva inicial, el que sobra a la primera volta i el que s'allibera quan una previsió baixa o es cancel·la. En surt el que autoritza el CR. Un soci pot pujar una previsió lliurement fins al seu màxim durant la primera volta; després, qualsevol augment surt del fons i necessita el sí del CR. Això substitueix la frase de l'esquema «aquest import ja s'ha destinat a una altra previsió».

### Doblers i ajut
- **IVA:** a partir de les ajudes del 2026, l'IVA no es torna als socis. Per al 2025 val la regla de la v1.
- **Ajut per grups:** el Consorci concedeix per grups. S'escriu l'import del grup i el programa calcula el de cada previsió.
- **Import concedit:** el que el Consorci ha concedit i pagat a la cooperativa.
- **Import tornat:** el que la cooperativa torna al soci.
- **Saldo inicial:** pot ser a favor del soci o en contra.

### Persones
- **Login:** només els socis productors.
- **Factures dels socis:** algú ha de revisar que estiguin ben introduïdes. Al principi ho farà en Pere. Més endavant el podria ajudar un agent.

## Què demana el BOIB

Comprovat a la convocatòria del 2026 (BOIB núm. 126, de 6 d'octubre de 2026). Pot canviar cada any, i per això tot ha de ser configurable per anys.

### Dades obligatòries segons el subtipus

| Subtipus | Què s'hi ha d'adjuntar |
|---|---|
| **b.2**, elements etnològics o hidràulics (marges, fonts, aljubs, tancaments…) | Títol de propietat **o** contracte de lloguer, amb l'autorització expressa de la propietat per fer l'obra |
| **b.2**, només marges, paret seca i tancaments | A més, el pressupost de l'annex V |
| **a.4 i a.6**, plagues, adobs, aliments d'animals i llavors | Registre d'explotacions agràries i quadern de camp, si escau |
| **a.6**, si es reparteix material entre socis | En justificar, l'annex VIII, signat pels socis |

El contracte de lloguer només es demana per al b.2. El b.2 inclou més coses que els marges: una font o un aljub també en necessiten.

**Camps de l'annex V:** número i data del pressupost, lloc i tipus d'actuació, IVA i total. Per calcular-lo:

| Feina | Mesura | Preu de referència, sense IVA |
|---|---|---|
| Marge | m² | 109,02 € |
| Paret seca | m² | 96,90 € |
| Tancament de finques | metre lineal | 11,90 € (màxim) |
| Sense accés amb vehicle | | +20 %, amb declaració responsable de no tenir dret de pas |
| Alçada mitjana de més de 2,5 m | | +20 %, només a la part que els passa |

Per això, a la previsió hi hem de guardar les mesures, i no només l'import. Les obres del b.2 no poden començar abans de la visita dels tècnics del Consorci.

### Altres regles que afecten el disseny

- **Tres pressuposts.** La llei els exigeix a partir de 40.000 € en obres i de 15.000 € en subministraments o serveis. La cooperativa pot posar un límit més baix.
- **Canvis després de la sol·licitud.** Qualsevol modificació del projecte necessita l'autorització prèvia del Consorci. La sol·licitud es presenta en quinze dies hàbils des de la publicació.
- **El fons sense destinar no es pot demanar.** El pressupost ha de detallar totes les despeses. El que quedi al fons quan se sol·licita l'ajut és ajut que no es demana.
- **Crèdit extraordinari.** El 2026 hi ha una segona bossa: paga el 20,36 % de les despeses a.4, a.6 (sense ormejos) i a.7 que passen del límit corrent. S'ha de demanar en un pressupost a part, i una factura només pot anar a una de les dues bosses. Ni l'esquema ni la v1 ho preveuen.
- **Relació certificada de socis (A4).** Per cada soci: nom, llinatges, NIF, polígons i parcel·les, i quin tant per cent és dins la Serra de Tramuntana. Aquest percentatge no surt a l'esquema de les finques.
- **Dates del 2026.** Les despeses han de ser d'entre l'1 de gener i el 31 de desembre, i la justificació es pot presentar fins al 29 de gener de 2027.

## Llista 1. Què coincideix

| Tema | Què tenen en comú | Què canvia a l'esquema |
|---|---|---|
| Socis | Els tres tipus, dades personals i data d'alta | Hi afegeix l'aportació. El RIA passa del soci a la finca |
| Seccions | Oliva, ramaderia… | A la v1 són dades: se'n pot afegir una sense tocar el programa |
| Rols | Qui pot fer previsions comunes i de secció | A la v1 cal ser del Consell Rector i tenir-ne una autorització. A l'esquema són rols |
| Login | Cada soci entra amb el seu usuari | A la v1 hi poden entrar tots els socis; a la v2, només els productors |
| Any nou | Copia la taxonomia de l'any anterior | Hi afegeix els saldos inicials dels deutes |
| Taxonomia | Tipus i subtipus per any, i despesa interna sense ajut | Cap diferència important |
| Previsions | Codi, nom, descripció, àmbit, data prevista, subtipus | Hi afegeix l'IVA: la v1 només en guarda la base |
| Confirmar o cancel·lar | La v1 activa o desactiva una previsió sense esborrar-la | A la v1 ho fa l'administrador; a l'esquema, el soci |
| Taules de repartiment | Per any, amb un tant per cent per soci | A la v1 només en tenen les comunes i de secció; a la v2, totes |
| Factures | S'introdueixen contra previsions que ja existeixen | L'esquema no diu quines dades tenen (vegeu la llista 2) |
| Imports de l'ajut | Sol·licitat, preconcedit («autoritzat» a la v1), justificat («executat») i concedit | L'esquema hi afegeix la data. S'escriuen per grup, com a la v1 |
| Doblers dels socis | El que cada soci avança, lligat a previsions | «Préstec» a la v1, «finançament» a la v2 |
| Documents del Consorci | Projecte d'actuació (E) i pressupost (F) | Hi afegeix A, A4 i B |
| Informe de previsions | Totals, per secció i per soci | Hi afegeix «fins a una data» |
| Estat dels socis | Balanç de préstecs | «Resum de l'estat», general i per soci |

## Llista 2. Què falta a l'esquema

### Regles de càlcul

Són el cor de la v1, i el que hem de poder demostrar amb Rattle. Les regles 3, 4 i 5 ja no valen: les substitueix el màxim per soci (vegeu «Decisions»). Es queden aquí perquè la v1 les fa servir i les necessitam per entendre els números antics.

1. **Dos pressuposts separats.** Cada any té un màxim per a despesa corrent i un altre per a inversió. Cada tipus de despesa va a un dels dos, o queda fora d'ajuts.
2. **Ordre de repartiment.** Dins cada pressupost, primer es paguen senceres les despeses comunes, després les de secció, i el que queda és per als socis. A la v2, abans dels socis hi va el fons de maniobra.
3. **Repartiment just entre socis** *(substituïda)*. Si no n'hi ha prou per a tots, qui demana menys de la mitjana ho rep tot, i la resta es reparteix a parts iguals entre els altres. Exemple: queden 900 € i tres socis demanen 100, 500 i 800. El primer rep 100, i els altres dos, 400 cadascun.
4. **Prorrata dins cada soci** *(substituïda)*. Si un soci rep menys del que demanava, la retallada es reparteix entre les seves previsions en proporció.
5. **Avís si les seccions es passen** *(substituïda)*. La v1 proposa quant hauria de tocar a cada secció segons quants productors té.
6. **Import aprovat.** El resultat d'aquest càlcul queda desat a cada previsió. Si després se'n canvia una, s'ha de tornar a calcular abans de demanar l'ajut.
7. **Grups d'ajut (concessions).** L'ajut no es demana previsió per previsió: s'ajunten les que tenen el mateix subtipus i el mateix nom.
8. **De l'ajut del grup a cada previsió.** Compta el més petit entre el concedit i l'executat del grup, i es reparteix segons el que ha gastat cada previsió. Només compten les factures pagades del tot.
9. **Quant es torna a cada soci.** La seva part de l'ajut segons la taula de repartiment, sense passar mai del que va avançar i es va gastar. La v1 hi afegeix l'IVA en la mateixa proporció; a partir del 2026, no.
10. **Doblers no gastats.** Si un soci va avançar més del que han costat les factures, la diferència se li torna sencera. No és ajut ni pèrdua.
11. **Pèrdua assumida.** El que es va gastar i l'ajut no cobreix se'l queda el soci. La despesa fora d'ajuts s'assumeix sencera.
12. **Cèntims exactes.** En repartir l'ajut i les devolucions, els cèntims que sobren es donen un a un, i la suma quadra. En canvi, el repartiment just i la prorrata (regles 3 i 4) arrodoneixen cada import per separat, i hi pot ballar algun cèntim. És un bon lloc per aprofitar Rattle.

### Dades

- **Factura:** emissor, NIF, número, data, base, IVA, total, fitxer i notes. El total es guarda a part perquè, amb retenció d'IRPF, no és base més IVA.
- **Una factura per a moltes previsions**, i una previsió amb moltes factures. Cada enllaç té la seva part de base, IVA i total.
- **Pagaments:** una factura es pot pagar en diverses vegades.
- **Devolucions als socis:** cada una amb data, import i previsions. L'esquema en té l'import i la data («import tornat»), però no de quin soci és cada devolució.
- **Data límit** per presentar previsions i **imports màxims** de l'any.
- **Data d'alta i import aprovat** de cada previsió.

### Vida de l'any

La v1 té sis estats en ordre: previsions obertes, previsions tancades, ajut presentat, ajut autoritzat, ajut concedit i tancat. La v2 els canvia per interruptors. Encara falta dir fins quan es poden canviar les taules de repartiment i la taxonomia. *Proposta:* fins que s'encén `AJUT_SOLICITAT`.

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
| Fons de maniobra | Una reserva per a imprevists, i una segona volta de propostes |
| Factures des del web | Les introdueixen els socis; a la v1, només l'administrador |
| Data de cada import | Quan s'ha sol·licitat, preconcedit, justificat, concedit i tornat |
| Documents A, A4 i B | Sol·licitud, relació certificada de socis i declaració responsable |
| Control agronòmic | Un mòdul nou. L'esquema només en diu el nom |

## Preguntes que queden

1. **Quan és la segona volta?** Abans o després de sol·licitar l'ajut? *Proposta:* abans, entre la publicació de la convocatòria i la sol·licitud. Després, cada despesa nova necessita l'autorització del Consorci.
2. **Comprovar el 2026.** La v1 torna l'IVA el 2026 i la v2 no. Els números no poden sortir iguals. *Proposta:* acceptar-ho com a diferència explicada, i exigir que tota la resta quadri.
3. **Des de quin any val el màxim per soci?** *Proposta:* des del 2027. Els imports aprovats del 2025 i el 2026 es portarien de la v1 com a dada, sense tornar a programar el repartiment just.
4. **Un màxim o dos?** *Proposta:* un per a despesa corrent i un per a inversió, perquè el Consorci té un límit per a cada una.
5. **Despeses entre dos socis.** *Proposta:* a cada soci li compta només la seva part.
6. **Crèdit extraordinari.** La cooperativa el demana? Si és que sí, l'hem de preveure.
7. **Regles dels interruptors.** Són bones les tres de l'apartat «Decisions»?
8. **Saldo inicial.** *Proposta:* el programa el calcula a partir de l'any anterior i l'administrador el confirma o el corregeix.

Fora d'aquesta versió: registre d'hores, albarans d'oli i ponderació de les despeses de secció.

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
