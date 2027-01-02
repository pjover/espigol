# Socis i entrada

Notes de la conversa sobre el tiquet #25. **Encara no és cap disseny:** falten respostes i la crítica dels peixos.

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
- El correu serveix per comprovar qui és el soci el primer cop. També pot ser una còpia de la informació important.

## Riscs

- Tot depèn de Meta: si tarda a donar permisos o bloca el número, no entra ningú.
- Si el telèfon s'apunta malament, les dades d'un soci podrien arribar a un desconegut.
- El WhatsApp (#28) esperava el desplegament (#27), i aquest esperava el #25. Ara l'entrada necessita el WhatsApp, i s'ha de canviar l'ordre.

## El primer cop

Aprovat per en Pere. Es fa el primer cop que un soci hi entra, i cada vegada que l'administrador li canvia el mòbil. Comprova que el mòbil i el correu de la fitxa són de la mateixa persona.

1. L'administrador crea la fitxa, amb el mòbil i el correu. Les dades que ja són a la v1 s'hi porten.
2. L'administrador diu al soci que escrigui «entrar» al número d'Espígol.
3. El programa reconeix el telèfon i li demana pel WhatsApp que escrigui el seu correu. Li'n mostra un tros: la primera i la darrera lletra del nom, i el que va darrere l'arrova.
4. Si el que escriu és igual que el de la fitxa, hi envia un enllaç per correu. Si no, no envia res.
5. L'enllaç demana el mòbil, sense proposar-ne cap i sense dir de qui és la fitxa. Si no coincideix, surt un error i s'ha de tornar a començar.
6. Si coincideix, el soci veu les seves dades, les corregeix i les confirma.
7. El programa li diu que ja hi pot entrar escrivint «entrar» al WhatsApp.

Les altres vegades, «entrar» li envia directament l'enllaç d'un sol ús.

**Proposta:** els enllaços caduquen, i després de cinc errors la fitxa es tanca fins que l'administrador la torna a obrir.

**Exemple:** els mòbils de dos socis estan canviats. El primer escriu «entrar», però el correu que escriu no és el de la fitxa. No s'envia res, i l'administrador rep l'avís.

**Proposta:** si el soci canvia el seu correu, el nou també s'ha de comprovar amb un enllaç abans de donar-lo per bo.

## La fitxa

El soci pot corregir les seves dades. El repartiment de qui canvia què és una **proposta**:

| Dada | Qui la pot canviar |
|---|---|
| Nom, llinatges, NIF i correu | El soci i l'administrador |
| Mòbil | Només l'administrador: és la clau per entrar |
| Tipus de soci, rols i seccions | Només l'administrador: diuen què pot fer |
| Data d'alta, aportació i baixa | Només l'administrador |

L'adreça no fa falta. La fitxa ha de poder créixer: més endavant s'hi afegiran les finques, els contractes de lloguer amb la cooperativa i altres dades que es necessitin, sense refer el que ja hi hagi.

## Ordre de la feina

**Proposta:**

1. Socis i rols: la fitxa, a la terminal i a la web. No depèn de Meta.
2. Entrar amb l'enllaç, amb un WhatsApp i un correu de mentida que escriuen els missatges a la terminal. Tampoc no en depèn.
3. Desplegar: perquè Meta pugui avisar el programa, ha de ser a internet.
4. Connectar-hi el WhatsApp de veres, amb el número de prova.

## Encara per aclarir

- Si tots els que hi han d'entrar tenen un correu que miren. Fa falta el primer cop.
- Amb quin servei s'envien els correus.
- Què pensen els peixos de tot això.
