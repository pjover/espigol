//! Les fitxes dels socis. L'administrador les pot canviar, i el Tresorer només
//! les pot mirar.

use std::collections::{BTreeMap, BTreeSet};

use espigol_domini::{Data, Import, MalEscrita, Rol, Soci, TAPAT};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::camps::llegeix;
use crate::cataleg::{Apunt, Apunta, Operacio};
use crate::{Context, Error, Informe, Permis, Qui, Transaccio, Valor, dades};

/// 30 dies: quant de temps s'avisa que un soci s'ha canviat el NIF.
const DURA_AVIS_NIF: i64 = 30 * 24 * 60 * 60;

pub(crate) const ADMINISTRADOR: Permis = Permis::Nomes(&[Rol::Administrador]);
/// Qui pot veure les fitxes senceres i el registre.
pub(crate) const ELS_QUE_MIREN: Permis = Permis::Nomes(&[Rol::Administrador, Rol::Tresorer]);

/// El nom al codi i el títol de cada camp de la fitxa.
pub(crate) type NomCamp = (&'static str, &'static str);
pub(crate) const NOM: NomCamp = ("nom", "Nom");
pub(crate) const LLINATGES: NomCamp = ("llinatges", "Llinatges");
pub(crate) const ALIES: NomCamp = ("alies", "Àlies");
pub(crate) const NIF: NomCamp = ("nif", "NIF");
pub(crate) const MOBIL: NomCamp = ("mobil", "Mòbil");
pub(crate) const CORREU: NomCamp = ("correu", "Correu");
const TIPUS: NomCamp = ("tipus", "Tipus de soci");
const ALTA: NomCamp = ("alta", "Data d'alta");
const APORTACIO: NomCamp = ("aportacio", "Aportació");
pub(crate) const ROLS: NomCamp = ("rols", "Rols");
pub(crate) const BAIXA: NomCamp = ("baixa", "De baixa");
pub(crate) const WHATSAPP: NomCamp = ("whatsapp_comprovat", "WhatsApp comprovat");

/// El que es pot canviar amb «Canviar una fitxa».
pub(crate) const CAMPS_DE_LA_FITXA: [NomCamp; 9] = [
    NOM, LLINATGES, ALIES, NIF, MOBIL, CORREU, TIPUS, ALTA, APORTACIO,
];

/// Què canvia entre dues versions d'una fitxa, per apuntar-ho al registre. Si
/// és nova, són totes les dades que té.
fn valors(vell: Option<&Soci>, nou: &Soci) -> Vec<Valor> {
    let dades = |s: &Soci| {
        [
            (NOM, Some(s.nom.clone())),
            (LLINATGES, Some(s.llinatges.clone())),
            (ALIES, Some(s.alies.text().to_owned())),
            (NIF, s.nif.as_ref().map(|d| d.revela().to_owned())),
            (MOBIL, s.mobil.as_ref().map(|d| d.revela().to_owned())),
            (CORREU, s.correu.as_ref().map(|d| d.revela().to_owned())),
            (TIPUS, Some(s.tipus.titol().to_owned())),
            (ALTA, Some(s.alta.to_string())),
            (APORTACIO, s.aportacio.map(|import| import.to_string())),
            (ROLS, (!s.rols.is_empty()).then(|| titols_de_rols(&s.rols))),
            (BAIXA, s.baixa.map(|d| d.to_string())),
            // De l'identificador només es diu si hi és.
            (WHATSAPP, Some(si_o_no(s.whatsapp.is_some()).to_owned())),
        ]
    };
    let vells = vell.map(dades);
    dades(nou)
        .into_iter()
        .enumerate()
        .map(|(i, (camp, ara))| Valor {
            camp: camp.0.to_owned(),
            abans: vells.as_ref().and_then(|v| v[i].1.clone()),
            ara,
            personal: [NIF, MOBIL, CORREU].contains(&camp),
        })
        .filter(|v| v.abans != v.ara && (vell.is_some() || v.camp != WHATSAPP.0))
        .collect()
}

pub(crate) fn si_o_no(si: bool) -> &'static str {
    if si { "sí" } else { "no" }
}

pub(crate) fn text(camp: NomCamp, text: &str) -> Result<String, Error> {
    let net = text.split_whitespace().collect::<Vec<_>>().join(" ");
    if net.is_empty() {
        return Err(mal_escrit(camp, MalEscrita("no pot quedar en blanc")));
    }
    Ok(net)
}

fn mal_escrit((nom, titol): NomCamp, e: MalEscrita) -> Error {
    Error::MalEscrit {
        nom: nom.to_owned(),
        titol: titol.to_owned(),
        com: e.to_string(),
    }
}

/// Un camp que pot no ser-hi: en blanc vol dir que no hi és.
pub(crate) fn opcional<T: std::str::FromStr<Err = MalEscrita>>(
    camp: NomCamp,
    text: &str,
) -> Result<Option<T>, Error> {
    if text.trim().is_empty() {
        Ok(None)
    } else {
        llegeix(camp, text).map(Some)
    }
}

fn aportacio(text: &str) -> Result<Option<Import>, Error> {
    let import: Option<Import> = opcional(APORTACIO, text)?;
    if import.is_some_and(Import::es_negatiu) {
        return Err(mal_escrit(APORTACIO, MalEscrita("no pot ser negativa")));
    }
    Ok(import)
}

/// La dada que no es pot repetir i ja té un altre soci, i quin soci és.
pub(crate) fn repetida<'a>(socis: &'a [Soci], soci: &Soci) -> Option<(&'static str, &'a Soci)> {
    socis
        .iter()
        .filter(|s| s.numero != soci.numero)
        .find_map(|altre| {
            let quina = if altre.alies.clau() == soci.alies.clau() {
                "aquest àlies"
            } else if soci.nif.is_some() && altre.nif == soci.nif {
                "aquest NIF"
            } else if soci.mobil.is_some() && altre.mobil == soci.mobil {
                "aquest mòbil"
            } else {
                return None;
            };
            Some((quina, altre))
        })
}

/// Diu de qui és la dada repetida, perquè qui ho llegeix és l'administrador.
fn comprova_unics(socis: &[Soci], soci: &Soci) -> Result<(), Error> {
    match repetida(socis, soci) {
        None => Ok(()),
        Some((quina, altre)) => Err(Error::Regla(format!(
            "{quina} ja és del soci {} ({})",
            altre.numero,
            altre.alies.text()
        ))),
    }
}

/// Desfà l'enllaç entre el soci i el seu WhatsApp, i el treu de la web.
fn desfes_whatsapp(t: &mut dyn Transaccio, soci: &mut Soci) -> Result<(), Error> {
    soci.whatsapp = None;
    soci.confirmat = None;
    t.desfes_whatsapp(soci.numero)
}

pub(crate) fn carrega(t: &mut dyn Transaccio, numero: u32) -> Result<Soci, Error> {
    t.socis()?
        .into_iter()
        .find(|s| s.numero == numero)
        .ok_or_else(|| Error::NoTrobat(format!("no hi ha cap soci amb el número {numero}")))
}

/// Mira que la fitxa que es tenia davant sigui la que hi ha ara.
pub(crate) fn comprova_versio(soci: &Soci, vista: Option<u32>) -> Result<(), Error> {
    if vista.is_some_and(|v| v != soci.versio) {
        return Err(Error::Regla(
            "algú ha canviat aquesta fitxa mentre la miraves. Torna enrere, obre-la un altre cop i repassa-la".into(),
        ));
    }
    Ok(())
}

pub(crate) fn titols_de_rols(rols: &BTreeSet<Rol>) -> String {
    if rols.is_empty() {
        return "cap".to_owned();
    }
    let titols: Vec<_> = rols.iter().map(|r| r.titol()).collect();
    titols.join(", ")
}

/// Si les dades personals hi surten o no.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Vista {
    Tapada,
    Sencera,
}

/// Una fitxa, a punt per ensenyar. Les claus són els noms dels camps, i per
/// això un formulari es pot emplenar tot sol.
#[derive(Serialize)]
pub(crate) struct Fitxa {
    soci: u32,
    versio: u32,
    nom: String,
    llinatges: String,
    alies: String,
    nif: Option<String>,
    mobil: Option<String>,
    correu: Option<String>,
    tipus: &'static str,
    alta: String,
    aportacio: Option<Import>,
    baixa: Option<String>,
    rols: Vec<&'static str>,
    /// Si se sap quin és el seu WhatsApp. Quin és, no surt enlloc.
    whatsapp_comprovat: bool,
    #[serde(skip)]
    pub(crate) informe: Informe,
}

impl Fitxa {
    pub(crate) fn nova(s: &Soci, vista: Vista) -> Self {
        // L'únic lloc d'on surten les dades personals.
        let personal = |valor: Option<&str>| {
            valor.map(|v| match vista {
                Vista::Sencera => v.to_owned(),
                Vista::Tapada => TAPAT.to_owned(),
            })
        };
        let nif = personal(s.nif.as_ref().map(|d| d.revela()));
        let mobil = personal(s.mobil.as_ref().map(|d| d.revela()));
        let correu = personal(s.correu.as_ref().map(|d| d.revela()));
        let o_res = |valor: &Option<String>| valor.clone().unwrap_or_else(|| "—".to_owned());
        let mut informe = Informe::nou(format!("Soci #{} · {}", s.numero, s.alies.text()))
            .fila(NOM.1, &s.nom)
            .fila(LLINATGES.1, &s.llinatges)
            .fila(NIF.1, o_res(&nif))
            .fila(MOBIL.1, o_res(&mobil))
            .fila(CORREU.1, o_res(&correu))
            .fila(WHATSAPP.1, si_o_no(s.whatsapp.is_some()))
            .fila(TIPUS.1, s.tipus.titol())
            .fila(ROLS.1, titols_de_rols(&s.rols))
            .fila(ALTA.1, s.alta)
            .fila(
                APORTACIO.1,
                o_res(&s.aportacio.map(|import| import.to_string())),
            );
        if let Some(baixa) = s.baixa {
            informe = informe.fila(BAIXA.1, baixa);
        }
        Self {
            soci: s.numero,
            versio: s.versio,
            nom: s.nom.clone(),
            llinatges: s.llinatges.clone(),
            alies: s.alies.text().to_owned(),
            nif,
            mobil,
            correu,
            tipus: s.tipus.codi(),
            alta: s.alta.iso(),
            aportacio: s.aportacio,
            baixa: s.baixa.map(|d| d.iso()),
            rols: s.rols.iter().map(|r| r.codi()).collect(),
            whatsapp_comprovat: s.whatsapp.is_some(),
            informe,
        }
    }
}

/// El resultat de canviar una fitxa, amb el que se n'ha d'apuntar.
#[derive(Serialize)]
pub(crate) struct Canviada {
    fitxa: Fitxa,
    #[serde(skip)]
    apunt: Value,
    #[serde(skip)]
    valors: Vec<Valor>,
    #[serde(skip)]
    informe: Informe,
}

impl Canviada {
    /// Diu què canvia entre dues versions d'una fitxa.
    pub(crate) fn entre(vell: &Soci, nou: &Soci) -> Self {
        let valors = valors(Some(vell), nou);
        let canvis: Vec<NomCamp> = CAMPS_DE_LA_FITXA
            .into_iter()
            .filter(|(nom, _)| valors.iter().any(|v| v.camp == *nom))
            .collect();

        let titols: Vec<_> = canvis.iter().map(|(_, titol)| *titol).collect();
        let quins = if titols.is_empty() {
            "res".to_owned()
        } else {
            titols.join(", ")
        };
        let fitxa = Fitxa::nova(nou, Vista::Tapada);
        let mut informe = Informe::nou(fitxa.informe.titol.clone()).fila("Canvia", quins);
        informe.files.extend(fitxa.informe.files.iter().cloned());
        let camps: Vec<_> = canvis.iter().map(|(nom, _)| *nom).collect();
        Self {
            fitxa,
            apunt: json!({ "camps": camps }),
            valors,
            informe,
        }
    }

    pub(crate) fn informe(&self) -> Informe {
        self.informe.clone()
    }

    pub(crate) fn apunt(&self) -> Apunt {
        Apunt {
            soci: Some((self.fitxa.soci, self.fitxa.alies.clone())),
            entrada: self.apunt.clone(),
            valors: self.valors.clone(),
        }
    }
}

#[derive(Deserialize, JsonSchema)]
pub(crate) struct EntradaCrea {
    /// El nom de fonts
    #[schemars(title = "Nom")]
    nom: String,
    /// Els dos llinatges, o el que hi hagi
    #[schemars(title = "Llinatges")]
    llinatges: String,
    /// El nom curt amb què el coneixeu. No es pot repetir
    #[schemars(title = "Àlies")]
    alies: String,
    /// Amb la lletra. No es pot repetir
    #[schemars(title = "NIF", extend("x-personal" = true))]
    nif: Option<String>,
    /// El del WhatsApp. No es pot repetir
    #[schemars(title = "Mòbil", extend("x-personal" = true))]
    mobil: Option<String>,
    /// On rebrà el codi per entrar el primer cop
    #[schemars(title = "Correu", extend("x-personal" = true))]
    correu: Option<String>,
    /// Productor, patrocinador o col·laborador
    #[schemars(title = "Tipus de soci", extend("format" = "tipus-soci"))]
    tipus: String,
    /// El dia que va entrar a la cooperativa (any-mes-dia)
    #[schemars(title = "Data d'alta", extend("format" = "date"))]
    alta: String,
    /// El que va aportar en fer-se soci, en euros
    #[schemars(title = "Aportació", extend("format" = "import"))]
    aportacio: Option<String>,
}

pub(crate) struct Crea;

impl Operacio for Crea {
    type Entrada = EntradaCrea;
    type Sortida = Canviada;

    const NOM: &'static str = "soci.crea";
    const TITOL: &'static str = "Apuntar un soci";
    const DESCRIPCIO: &'static str = "Fa la fitxa d'un soci nou.";
    const PERMIS: Permis = ADMINISTRADOR;
    const ESCRIU: bool = true;
    const PER_A_AGENTS: bool = false;
    const APUNTA: Option<Apunta<Canviada>> = Some(|_, canviada| canviada.apunt());

    fn executa(c: &Context, t: &mut dyn Transaccio, e: EntradaCrea) -> Result<Canviada, Error> {
        let socis = t.socis()?;
        if *c.qui == Qui::Terminal && !socis.is_empty() {
            return Err(Error::falta_persona());
        }
        let de = |text: &Option<String>| text.clone().unwrap_or_default();
        let soci = Soci {
            // Un soci no s'esborra mai: un número no es torna a fer servir.
            numero: socis.iter().map(|s| s.numero).max().unwrap_or(0) + 1,
            versio: 1,
            nom: text(NOM, &e.nom)?,
            llinatges: text(LLINATGES, &e.llinatges)?,
            alies: llegeix(ALIES, &e.alies)?,
            nif: opcional(NIF, &de(&e.nif))?,
            mobil: opcional(MOBIL, &de(&e.mobil))?,
            correu: opcional(CORREU, &de(&e.correu))?,
            tipus: llegeix(TIPUS, &e.tipus)?,
            alta: llegeix(ALTA, &e.alta)?,
            aportacio: aportacio(&de(&e.aportacio))?,
            baixa: None,
            // Algú ha de poder fer les altres fitxes.
            rols: if socis.is_empty() {
                BTreeSet::from([Rol::Administrador])
            } else {
                BTreeSet::new()
            },
            whatsapp: None,
            confirmat: None,
        };
        comprova_unics(&socis, &soci)?;
        t.crea_soci(&soci)?;
        let mut camps = vec![NOM.0, LLINATGES.0, ALIES.0, TIPUS.0, ALTA.0];
        for (hi_es, camp) in [
            (soci.nif.is_some(), NIF),
            (soci.mobil.is_some(), MOBIL),
            (soci.correu.is_some(), CORREU),
            (soci.aportacio.is_some(), APORTACIO),
        ] {
            if hi_es {
                camps.push(camp.0);
            }
        }
        let fitxa = Fitxa::nova(&soci, Vista::Tapada);
        Ok(Canviada {
            apunt: json!({ "camps": camps }),
            valors: valors(None, &soci),
            informe: fitxa.informe.clone(),
            fitxa,
        })
    }

    fn informe(sortida: &Canviada) -> Informe {
        sortida.informe.clone()
    }
}

#[derive(Deserialize, JsonSchema)]
pub(crate) struct EntradaCanvia {
    /// De qui és la fitxa
    #[schemars(title = "Soci", extend("format" = "soci"))]
    soci: u32,
    /// La versió de la fitxa que tens davant. Serveix per no trepitjar el que hagi canviat un altre
    #[schemars(title = "Versió")]
    versio: Option<u32>,
    /// El nom de fonts
    #[schemars(title = "Nom", extend("x-es-pot-buidar" = true))]
    nom: Option<String>,
    /// Els dos llinatges, o el que hi hagi
    #[schemars(title = "Llinatges", extend("x-es-pot-buidar" = true))]
    llinatges: Option<String>,
    /// El nom curt amb què el coneixeu. No es pot repetir
    #[schemars(title = "Àlies", extend("x-es-pot-buidar" = true))]
    alies: Option<String>,
    /// Amb la lletra. No es pot repetir
    #[schemars(title = "NIF", extend("x-es-pot-buidar" = true, "x-personal" = true))]
    nif: Option<String>,
    /// El del WhatsApp. No es pot repetir
    #[schemars(title = "Mòbil", extend("x-es-pot-buidar" = true, "x-personal" = true))]
    mobil: Option<String>,
    /// On rebrà el codi per entrar el primer cop
    #[schemars(title = "Correu", extend("x-es-pot-buidar" = true, "x-personal" = true))]
    correu: Option<String>,
    /// Productor, patrocinador o col·laborador
    #[schemars(title = "Tipus de soci", extend("format" = "tipus-soci", "x-es-pot-buidar" = true))]
    tipus: Option<String>,
    /// El dia que va entrar a la cooperativa (any-mes-dia)
    #[schemars(title = "Data d'alta", extend("format" = "date", "x-es-pot-buidar" = true))]
    alta: Option<String>,
    /// El que va aportar en fer-se soci, en euros
    #[schemars(title = "Aportació", extend("format" = "import", "x-es-pot-buidar" = true))]
    aportacio: Option<String>,
}

pub(crate) struct Canvia;

impl Operacio for Canvia {
    type Entrada = EntradaCanvia;
    type Sortida = Canviada;

    const NOM: &'static str = "soci.canvia";
    const TITOL: &'static str = "Canviar una fitxa";
    const DESCRIPCIO: &'static str = "Canvia les dades d'un soci. El que no s'hi posa, no es toca; el que es deixa en blanc, s'esborra.";
    const PERMIS: Permis = ADMINISTRADOR;
    const ESCRIU: bool = true;
    const PER_A_AGENTS: bool = false;
    const APUNTA: Option<Apunta<Canviada>> = Some(|_, canviada| canviada.apunt());

    fn executa(_: &Context, t: &mut dyn Transaccio, e: EntradaCanvia) -> Result<Canviada, Error> {
        let socis = t.socis()?;
        let vell = carrega(t, e.soci)?;
        comprova_versio(&vell, e.versio)?;
        let mut nou = vell.clone();
        if let Some(t) = &e.nom {
            nou.nom = text(NOM, t)?;
        }
        if let Some(t) = &e.llinatges {
            nou.llinatges = text(LLINATGES, t)?;
        }
        if let Some(t) = &e.alies {
            nou.alies = llegeix(ALIES, t)?;
        }
        if let Some(t) = &e.nif {
            nou.nif = opcional(NIF, t)?;
        }
        if let Some(t) = &e.mobil {
            nou.mobil = opcional(MOBIL, t)?;
        }
        if let Some(t) = &e.correu {
            nou.correu = opcional(CORREU, t)?;
        }
        if let Some(t) = &e.tipus {
            nou.tipus = llegeix(TIPUS, t)?;
        }
        if let Some(t) = &e.alta {
            nou.alta = llegeix(ALTA, t)?;
        }
        if let Some(t) = &e.aportacio {
            nou.aportacio = aportacio(t)?;
        }
        comprova_unics(&socis, &nou)?;
        if vell.mobil != nou.mobil {
            desfes_whatsapp(t, &mut nou)?;
        }
        desa(t, &mut nou)?;
        Ok(Canviada::entre(&vell, &nou))
    }

    fn informe(sortida: &Canviada) -> Informe {
        sortida.informe.clone()
    }
}

pub(crate) fn desa(t: &mut dyn Transaccio, soci: &mut Soci) -> Result<(), Error> {
    soci.versio += 1;
    t.desa_soci(soci)
}

#[derive(Deserialize, JsonSchema)]
pub(crate) struct EntradaRols {
    /// Qui ha de tenir els rols
    #[schemars(title = "Soci", extend("format" = "soci"))]
    soci: u32,
    /// La versió de la fitxa que tens davant. Serveix per no trepitjar el que hagi canviat un altre
    #[schemars(title = "Versió")]
    versio: Option<u32>,
    /// Tots els que ha de tenir, separats per comes: comu, tresorer, administrador. En blanc, cap
    #[schemars(title = "Rols", extend("x-es-pot-buidar" = true))]
    rols: String,
}

pub(crate) struct Rols;

impl Operacio for Rols {
    type Entrada = EntradaRols;
    type Sortida = Canviada;

    const NOM: &'static str = "soci.rols";
    const TITOL: &'static str = "Donar o llevar rols";
    const DESCRIPCIO: &'static str =
        "Diu quins rols té un soci. La llista nova substitueix la vella.";
    const PERMIS: Permis = ADMINISTRADOR;
    const ESCRIU: bool = true;
    const PER_A_AGENTS: bool = false;
    const APUNTA: Option<Apunta<Canviada>> = Some(|_, canviada| canviada.apunt());

    fn executa(_: &Context, t: &mut dyn Transaccio, e: EntradaRols) -> Result<Canviada, Error> {
        let mut soci = carrega(t, e.soci)?;
        let vell = soci.clone();
        comprova_versio(&soci, e.versio)?;
        let nous = Rol::llista(&e.rols).map_err(|e| mal_escrit(ROLS, e))?;
        let donats: BTreeSet<Rol> = nous.difference(&soci.rols).copied().collect();
        let llevats: BTreeSet<Rol> = soci.rols.difference(&nous).copied().collect();
        soci.rols = nous;
        desa(t, &mut soci)?;
        let codis = |rols: &BTreeSet<Rol>| rols.iter().map(|r| r.codi()).collect::<Vec<_>>();
        let fitxa = Fitxa::nova(&soci, Vista::Tapada);
        Ok(Canviada {
            apunt: json!({ "donats": codis(&donats), "llevats": codis(&llevats) }),
            valors: valors(Some(&vell), &soci),
            informe: Informe::nou(fitxa.informe.titol.clone())
                .fila("Es donen", titols_de_rols(&donats))
                .fila("Es lleven", titols_de_rols(&llevats))
                .fila("Li queden", titols_de_rols(&soci.rols)),
            fitxa,
        })
    }

    fn informe(sortida: &Canviada) -> Informe {
        sortida.informe.clone()
    }
}

#[derive(Deserialize, JsonSchema)]
pub(crate) struct EntradaBaixa {
    /// Qui es dona de baixa
    #[schemars(title = "Soci", extend("format" = "soci"))]
    soci: u32,
    /// Només informa: la baixa val de seguida, encara que la data sigui futura (any-mes-dia)
    #[schemars(title = "Data de la baixa", extend("format" = "date"))]
    data: String,
}

pub(crate) struct Baixa;

impl Operacio for Baixa {
    type Entrada = EntradaBaixa;
    type Sortida = Canviada;

    const NOM: &'static str = "soci.baixa";
    const TITOL: &'static str = "Donar de baixa un soci";
    const DESCRIPCIO: &'static str = "Des d'ara ja no pot entrar. La fitxa no s'esborra.";
    const PERMIS: Permis = ADMINISTRADOR;
    const ESCRIU: bool = true;
    const PER_A_AGENTS: bool = false;
    const APUNTA: Option<Apunta<Canviada>> = Some(|_, canviada| canviada.apunt());

    fn executa(_: &Context, t: &mut dyn Transaccio, e: EntradaBaixa) -> Result<Canviada, Error> {
        let mut soci = carrega(t, e.soci)?;
        let vell = soci.clone();
        if soci.baixa.is_some() {
            return Err(Error::Regla(format!(
                "el soci {} ja està de baixa",
                soci.numero
            )));
        }
        soci.baixa = Some(llegeix(("data", "Data de la baixa"), &e.data)?);
        desfes_whatsapp(t, &mut soci)?;
        desa(t, &mut soci)?;
        let fitxa = Fitxa::nova(&soci, Vista::Tapada);
        Ok(Canviada {
            apunt: json!({}),
            valors: valors(Some(&vell), &soci),
            informe: fitxa.informe.clone(),
            fitxa,
        })
    }

    fn informe(sortida: &Canviada) -> Informe {
        sortida.informe.clone()
    }
}

#[derive(Deserialize, JsonSchema)]
pub(crate) struct EntradaSoci {
    /// De qui és la fitxa
    #[schemars(title = "Soci", extend("format" = "soci"))]
    soci: u32,
}

pub(crate) struct Reactiva;

impl Operacio for Reactiva {
    type Entrada = EntradaSoci;
    type Sortida = Canviada;

    const NOM: &'static str = "soci.reactiva";
    const TITOL: &'static str = "Tornar a donar d'alta un soci";
    const DESCRIPCIO: &'static str = "Lleva la baixa. Conserva els rols que tenia: repassa'ls.";
    const PERMIS: Permis = ADMINISTRADOR;
    const ESCRIU: bool = true;
    const PER_A_AGENTS: bool = false;
    const APUNTA: Option<Apunta<Canviada>> = Some(|_, canviada| canviada.apunt());

    fn executa(_: &Context, t: &mut dyn Transaccio, e: EntradaSoci) -> Result<Canviada, Error> {
        let mut soci = carrega(t, e.soci)?;
        let vell = soci.clone();
        if soci.baixa.take().is_none() {
            return Err(Error::Regla(format!(
                "el soci {} no està de baixa",
                soci.numero
            )));
        }
        desa(t, &mut soci)?;
        let fitxa = Fitxa::nova(&soci, Vista::Tapada);
        Ok(Canviada {
            apunt: json!({}),
            valors: valors(Some(&vell), &soci),
            informe: fitxa.informe.clone(),
            fitxa,
        })
    }

    fn informe(sortida: &Canviada) -> Informe {
        sortida.informe.clone()
    }
}

pub(crate) struct Mostra;

impl Operacio for Mostra {
    type Entrada = EntradaSoci;
    type Sortida = Fitxa;

    const NOM: &'static str = "soci.mostra";
    const TITOL: &'static str = "Mostrar un soci";
    const DESCRIPCIO: &'static str = "Ensenya la fitxa sencera d'un soci.";
    const PERMIS: Permis = ELS_QUE_MIREN;
    const ESCRIU: bool = false;
    const PER_A_AGENTS: bool = false;

    fn executa(_: &Context, t: &mut dyn Transaccio, e: EntradaSoci) -> Result<Fitxa, Error> {
        Ok(Fitxa::nova(&carrega(t, e.soci)?, Vista::Sencera))
    }

    fn informe(fitxa: &Fitxa) -> Informe {
        fitxa.informe.clone()
    }
}

#[derive(Deserialize, JsonSchema)]
pub(crate) struct EntradaLlista {}

#[derive(Serialize)]
pub(crate) struct SociDeLaLlista {
    soci: u32,
    alies: String,
    nom: String,
    baixa: bool,
    correu_repetit: bool,
    /// Quan es va canviar ell mateix el NIF, si fa menys de 30 dies.
    nif_canviat: Option<String>,
}

#[derive(Serialize)]
pub(crate) struct Socis {
    socis: Vec<SociDeLaLlista>,
}

pub(crate) struct Llista;

impl Operacio for Llista {
    type Entrada = EntradaLlista;
    type Sortida = Socis;

    const NOM: &'static str = "soci.llista";
    const TITOL: &'static str = "Llistar els socis";
    const DESCRIPCIO: &'static str = "Diu quins socis hi ha, també els que estan de baixa.";
    const PERMIS: Permis = ELS_QUE_MIREN;
    const ESCRIU: bool = false;
    const PER_A_AGENTS: bool = false;

    fn executa(c: &Context, t: &mut dyn Transaccio, _: EntradaLlista) -> Result<Socis, Error> {
        let socis = t.socis()?;
        // L'avís és per a qui ho ha de comprovar.
        let nifs = if c.qui.es_administrador() {
            t.darrers_canvis(dades::Canvia::NOM, NIF.0, c.ara - DURA_AVIS_NIF)?
        } else {
            BTreeMap::new()
        };
        let repetit = |s: &Soci| {
            s.correu.is_some()
                && socis
                    .iter()
                    .any(|a| a.numero != s.numero && a.correu == s.correu)
        };
        Ok(Socis {
            socis: socis
                .iter()
                .map(|s| SociDeLaLlista {
                    soci: s.numero,
                    alies: s.alies.text().to_owned(),
                    nom: format!("{} {}", s.nom, s.llinatges),
                    baixa: s.baixa.is_some(),
                    correu_repetit: repetit(s),
                    nif_canviat: nifs
                        .get(&s.numero)
                        .map(|quan| Data::de_segons(*quan).to_string()),
                })
                .collect(),
        })
    }

    fn informe(llista: &Socis) -> Informe {
        llista
            .socis
            .iter()
            .fold(Informe::nou("Socis"), |informe, s| {
                let mut concepte = s.nom.clone();
                if s.baixa {
                    concepte += " · de baixa";
                }
                if s.correu_repetit {
                    concepte += " · té el mateix correu que un altre";
                }
                if let Some(quan) = &s.nif_canviat {
                    concepte += &format!(" · es va canviar el NIF el {quan}");
                }
                informe
                    .fila(concepte, format!("#{} · {}", s.soci, s.alies))
                    .amb_detall(Mostra::NOM, vec![("soci", s.soci.to_string())])
            })
    }
}
