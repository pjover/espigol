# Socis i entrada

Notes de la conversa sobre el tiquet #25. **Encara no és cap disseny:** falten respostes.

## El problema

Ara no hi ha manera de saber qui fa servir la web. Abans d'obrir-la als socis, el programa ha de saber qui és cadascú i ensenyar-li només el que és seu.

## Decidit per en Pere

- Hi entren els socis productors i els altres socis que tenguin algun rol.
- Per fer servir Espígol cal tenir WhatsApp. S'hi entra per allà.
- És el soci qui escriu primer. Si el programa no l'entén, li contesta amb la llista del que pot demanar. Al principi, només «entrar».
- A un telèfon que no és a cap fitxa se li contesta que no el tenim apuntat i que parli amb la cooperativa. No se li diu si algú és soci o no.
- Només l'administrador pot canviar el telèfon d'una fitxa. Quan ho fa, es tanquen totes les sessions d'aquell soci.
- Els avisos que surten de nosaltres, com una reclamació, necessiten textos aprovats per Meta i costen uns cèntims. No són feina del #25.
- El primer administrador es crea des de la terminal.
- En donar-se d'alta, el soci corregeix les seves dades i les confirma.
- **Porta d'emergència.** Si el WhatsApp falla, una ordre de terminal fa un enllaç d'un sol ús per a una persona, i queda apuntat al registre. Només la fa servir l'administrador, i mai des de la web.
- La baixa i la pèrdua d'un rol valen a l'instant, encara que la sessió sigui oberta.
- Es poden canviar les proves que donen per fet que a la web no s'hi ha d'entrar, i la que compta les operacions dels agents. Les noves han de comprovar més, no menys.
- El correu s'envia amb un servidor SMTP que ja tenim. Com s'hi connecta no va en aquest repositori.
- El correu serveix per comprovar qui és el soci el primer cop. També pot ser una còpia de la informació important.

## Riscs

- Tot depèn de Meta: si tarda a donar permisos o bloca el número, no entra ningú.
- Si el telèfon s'apunta malament, les dades d'un soci podrien arribar a un desconegut.
- El WhatsApp (#28) esperava el desplegament (#27), i aquest esperava el #25. Ara l'entrada necessita el WhatsApp, i s'ha de canviar l'ordre.

## El primer cop

Aprovat per en Pere, després de la crítica dels peixos. Es fa el primer cop que un soci hi entra, i cada vegada que l'administrador li canvia el mòbil. Comprova que qui té el WhatsApp també té el correu de la fitxa.

1. L'administrador crea la fitxa, amb el mòbil i el correu. Les dades que ja són a la v1 s'hi porten.
2. L'administrador diu al soci que escrigui «entrar» al número d'Espígol.
3. Si el missatge duu el telèfon, el programa cerca la fitxa. Si no el duu, demana al soci que escrigui el seu correu i la cerca per allà.
4. El programa envia un codi al correu de la fitxa.
5. El soci escriu el codi al mateix xat, i hi rep un enllaç.
6. L'enllaç li mostra les seves dades. Les corregeix i les confirma, i ja és a dins.

Les altres vegades, «entrar» li envia directament l'enllaç d'un sol ús.

**Per què un codi i no un enllaç al correu:** té menys passes, no ensenya cap tros del correu i serveix encara que el telèfon no arribi. Un soci pot amagar el número si es posa un nom d'usuari al WhatsApp, i llavors [Meta només envia un identificador](https://developers.facebook.com/documentation/business-messaging/whatsapp/business-scoped-user-ids/), que sempre és el mateix per a aquella persona. Es desa a la fitxa, perquè no hagi de repetir la comprovació del correu cada vegada.

**El codi que va al correu** es genera cada vegada i no es guarda: només se'n desa una empremta fins que caduca.

**Exemple:** els mòbils de dos socis estan canviats. El primer escriu «entrar», però el codi arriba al correu de l'altre. No hi entra ningú.

**Punt feble:** algú podria enganar el soci perquè li digui el codi. El correu li diu que no el doni a ningú.

**Propostes:**

- El codi i els enllaços caduquen, i un de nou anul·la l'anterior.
- Obrir l'enllaç només mostra un botó, i el botó és el que el gasta. Alguns programes obren els enllaços tots sols per mirar-los.
- Després de cinc codis equivocats s'anul·la aquell intent, i no la fitxa.
- Quan algú escriu un correu, la resposta és la mateixa tant si el tenim com si no.

**Proposta:** si el soci canvia el seu correu, el nou també s'ha de comprovar amb un enllaç abans de donar-lo per bo.

## Les dades personals

Aprovat per en Pere. S'ha de fer abans de la primera fitxa.

- **Surten tapades sempre,** si no es demana expressament el contrari. Són tipus propis del codi: NIF, telèfon, correu i identificador de WhatsApp.
- **El catàleg decideix qui les veu,** en un sol lloc:

  | Qui | Què veu dels altres |
  |---|---|
  | Soci | Res. De si mateix, tot |
  | Administrador | Tot |
  | Tresorer | L'àlies i el telèfon. Els avisos els envia el programa |
  | Altres rols i agents | L'àlies |

- **El registre de canvis** diu de quin soci es tracta, amb el número i l'àlies, i quina dada ha canviat. No diu el valor d'abans ni el nou.
- **No surten mai** als missatges d'error, a les adreces web ni al xat.
- **Una prova** crea un soci inventat i cerca les seves dades a tot el que reben els agents i al registre. Si en troba cap, falla.

Per recuperar un valor canviat per error s'ha d'anar a la còpia de seguretat.

## La fitxa

El soci pot corregir les seves dades. El repartiment de qui canvia què és una **proposta**:

| Dada | Qui la pot canviar |
|---|---|
| Número de soci | Ningú: el posa el programa i no canvia mai |
| Nom, llinatges, àlies, NIF i correu | El soci i l'administrador |
| Mòbil | Només l'administrador: és la clau per entrar |
| Tipus de soci, rols i seccions | Només l'administrador: diuen què pot fer |
| Data d'alta, aportació i baixa | Només l'administrador |

**Si un soci es canvia el NIF,** el canvi val de seguida i l'administrador en rep un avís, perquè el pugui comprovar. No queda cap marca a la fitxa. De moment, l'avís surt a la seva pàgina d'inici; quan hi hagi textos aprovats per Meta, també per WhatsApp.

L'adreça no fa falta. La fitxa ha de poder créixer: més endavant s'hi afegiran les finques, els contractes de lloguer amb la cooperativa i altres dades que es necessitin, sense refer el que ja hi hagi.

## El que han trobat els peixos

Propostes, encara per aprovar:

- **Qui demana cada cosa.** La web i les operacions han de saber quina persona les fa servir. Ara la web sempre fa d'administrador.
- **L'entrada va devora el catàleg,** i no a dins: un agent no ha de poder demanar cap enllaç.

## Ordre de la feina

Aprovat per en Pere. Seran uns quants tiquets:

1. Socis i rols: la fitxa, a la terminal i a la web. No depèn de Meta.
2. Entrar amb l'enllaç, amb un WhatsApp i un correu de mentida que escriuen els missatges a la terminal. Tampoc no en depèn.
3. Desplegar: perquè Meta pugui avisar el programa, ha de ser a internet.
4. Connectar-hi el WhatsApp i el correu de veres, amb el número de prova.

## Encara per aclarir

- Si tots els que hi han d'entrar tenen un correu que miren. Fa falta el primer cop.
- Les propostes de més amunt.
