use std::collections::BTreeMap;
use std::fmt;

use espigol_domini::{Any, Correu, IdentificadorWhatsApp, Soci};
use serde_json::Value;

use crate::Error;

/// On es desen les dades.
pub trait Magatzem: Send + Sync {
    /// Executa `feina` dins una sola transacció. Es desa tot només si `feina`
    /// acaba bé i `desa` és cert; si no, no en queda res.
    fn transaccio(
        &self,
        desa: bool,
        feina: &mut dyn FnMut(&mut dyn Transaccio) -> Result<(), Error>,
    ) -> Result<(), Error>;
}

/// El que poden fer tant el catàleg com `Acces`.
pub trait Registre {
    /// Tots els socis, per número. També els que estan de baixa.
    fn socis(&mut self) -> Result<Vec<Soci>, Error>;
    /// Oblida de quin WhatsApp és el soci i la confirmació de les dades, i
    /// n'esborra els codis, els enllaços i les sessions.
    fn desfes_whatsapp(&mut self, soci: u32) -> Result<(), Error>;
    /// Apunta al registre qui ha fet un canvi.
    fn anota(&mut self, anotacio: &Anotacio) -> Result<(), Error>;
    /// Si les dades surten d'una còpia recuperada i encara s'han de repassar, de
    /// quan és la còpia.
    fn recuperada(&mut self) -> Result<Option<i64>, Error>;
}

pub trait Transaccio: Registre {
    /// Els anys oberts, del més nou al més vell.
    fn anys(&mut self) -> Result<Vec<u16>, Error>;
    fn carrega_any(&mut self, numero: u16) -> Result<Option<Any>, Error>;
    /// Desa un any nou. Falla si ja hi és.
    fn crea_any(&mut self, any: &Any) -> Result<(), Error>;
    /// Desa una fitxa nova. Falla si el número ja hi és.
    fn crea_soci(&mut self, soci: &Soci) -> Result<(), Error>;
    /// Desa els canvis d'una fitxa que ja hi és. No toca ni el WhatsApp ni la
    /// confirmació: tenen les seves pròpies funcions.
    fn desa_soci(&mut self, soci: &Soci) -> Result<(), Error>;
    /// Apunta que el soci ha repassat les seves dades.
    fn confirma_dades(&mut self, soci: u32, quan: i64) -> Result<(), Error>;
    /// Quins socis han canviat un camp amb una operació des d'un moment, i
    /// quan va ser el darrer cop.
    fn darrers_canvis(
        &mut self,
        operacio: &str,
        camp: &str,
        des_de: i64,
    ) -> Result<BTreeMap<u32, i64>, Error>;
    /// Les línies del registre, de la més nova a la més vella. Si es diu un
    /// soci, només els canvis fets a la seva fitxa. Si es diu un número de
    /// línia, només les d'abans.
    fn linies(
        &mut self,
        soci: Option<u32>,
        abans_de: Option<i64>,
        quantes: usize,
    ) -> Result<Vec<Linia>, Error>;
    /// Totes les còpies de seguretat que s'han fet.
    fn copies(&mut self) -> Result<Vec<Copia>, Error>;
    /// Apunta una còpia nova, o canvia la que es va fer al mateix moment.
    fn desa_copia(&mut self, copia: &Copia) -> Result<(), Error>;
    /// Apunta que les dades recuperades ja s'han repassat.
    fn treu_recuperada(&mut self) -> Result<(), Error>;
}

/// On `Acces` desa les seves coses. És el mateix lloc que el del catàleg, però
/// per una altra porta, més estreta.
pub trait MagatzemAcces: Send + Sync {
    /// Igual que `Magatzem::transaccio`.
    fn transaccio_acces(
        &self,
        desa: bool,
        feina: &mut dyn FnMut(&mut dyn TransaccioAcces) -> Result<(), Error>,
    ) -> Result<(), Error>;
}

/// L'únic que `Acces` pot fer amb les dades.
pub trait TransaccioAcces: Registre {
    fn enllaca_whatsapp(&mut self, soci: u32, de: &IdentificadorWhatsApp) -> Result<(), Error>;
    /// Els codis que ha demanat un WhatsApp, del més vell al més nou.
    fn codis(&mut self, de: &IdentificadorWhatsApp) -> Result<Vec<Codi>, Error>;
    /// Desa un codi nou i en torna el número. El que duu `codi` no compta.
    fn crea_codi(&mut self, codi: &Codi) -> Result<i64, Error>;
    /// Desa els errors d'un codi, i si està anul·lat.
    fn desa_codi(&mut self, codi: &Codi) -> Result<(), Error>;
    fn esborra_codi(&mut self, id: i64) -> Result<(), Error>;
    fn crea_enllac(&mut self, enllac: &Passi) -> Result<(), Error>;
    /// Un enllaç que encara no s'hagi gastat.
    fn enllac(&mut self, empremta: &str) -> Result<Option<Passi>, Error>;
    /// Marca com a gastats tots els enllaços d'un soci.
    fn gasta_enllacos(&mut self, soci: u32) -> Result<(), Error>;
    fn crea_sessio(&mut self, sessio: &Passi) -> Result<(), Error>;
    fn sessio(&mut self, empremta: &str) -> Result<Option<Passi>, Error>;
    fn esborra_sessio(&mut self, empremta: &str) -> Result<(), Error>;
    /// Esborra els codis, els enllaços i les sessions que van caducar abans.
    fn neteja(&mut self, caducats_abans_de: i64) -> Result<(), Error>;
}

/// Un codi de sis xifres que s'ha enviat per correu.
#[derive(Clone)]
pub struct Codi {
    pub id: i64,
    pub empremta: String,
    /// Qui l'ha demanat. Només val si el torna a escriure ell.
    pub de: IdentificadorWhatsApp,
    pub soci: u32,
    pub fet: i64,
    pub caduca: i64,
    pub errors: u32,
    pub anullat: bool,
}

/// Un enllaç o una sessió. El secret no es desa, només la seva empremta.
#[derive(Clone)]
pub struct Passi {
    pub empremta: String,
    pub soci: u32,
    pub caduca: i64,
}

/// Una còpia de seguretat que s'ha fet.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Copia {
    /// Segons des de l'1 de gener de 1970, en hora universal.
    pub quan: i64,
    pub socis: usize,
    pub anys: usize,
    /// L'empremta de la clau que la tanca.
    pub clau: String,
    pub codi_empremta: String,
    /// Quan s'ha obert de veres amb la clau, si s'ha fet.
    pub assajada: Option<i64>,
    /// Quan algú va dir que se l'havia enduta fora de la màquina.
    pub sortida: Option<i64>,
}

/// Una línia del registre de canvis.
#[derive(Clone, PartialEq)]
pub struct Anotacio {
    /// Segons des de l'1 de gener de 1970, en hora universal.
    pub quan: i64,
    pub qui: String,
    /// El número de soci de qui ho ha fet, si en té.
    pub qui_soci: Option<u32>,
    pub porta: &'static str,
    pub operacio: &'static str,
    /// El número i l'àlies del soci afectat.
    pub soci: Option<(u32, String)>,
    /// El que l'operació diu que s'ha d'apuntar. Mai cap dada personal: van a
    /// `valors`, que és d'on es poden esborrar.
    pub entrada: Value,
    pub valors: Vec<Valor>,
}

/// Una dada que ha canviat: què hi havia abans i què hi ha ara, tal com
/// s'ensenya. `None` vol dir que no hi havia res.
#[derive(Clone, PartialEq, Eq)]
pub struct Valor {
    /// El nom de la dada al codi.
    pub camp: String,
    pub abans: Option<String>,
    pub ara: Option<String>,
    /// Si és una dada personal, que al cap d'un temps s'ha d'esborrar.
    pub personal: bool,
}

/// Mai no ensenya els valors: podrien acabar en un missatge d'error.
impl fmt::Debug for Valor {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Valor")
            .field("camp", &self.camp)
            .finish_non_exhaustive()
    }
}

/// Una línia del registre, tal com es llegeix.
pub struct Linia {
    pub id: i64,
    pub quan: i64,
    pub qui: String,
    pub porta: String,
    pub operacio: String,
    pub soci: Option<(u32, String)>,
    /// Les línies velles no desaven cap valor.
    pub amb_valors: bool,
    pub valors: Vec<Valor>,
}

impl fmt::Debug for Anotacio {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Anotacio")
            .field("operacio", &self.operacio)
            .finish_non_exhaustive()
    }
}

pub trait Rellotge: Send + Sync {
    /// Segons des de l'1 de gener de 1970, en hora universal.
    fn ara(&self) -> i64;
}

/// D'on surten els codis i els secrets. Ningú no els ha de poder endevinar.
pub trait Atzar: Send + Sync {
    fn omple(&self, bytes: &mut [u8]) -> Result<(), Error>;
}

/// Envia correus.
pub trait Missatger: Send + Sync {
    fn envia_correu(&self, a: &Correu, assumpte: &str, text: &str) -> Result<(), Error>;
}
