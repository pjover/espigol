use std::fmt;

use espigol_domini::{Any, Soci};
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

pub trait Transaccio {
    /// Els anys oberts, del més nou al més vell.
    fn anys(&mut self) -> Result<Vec<u16>, Error>;
    fn carrega_any(&mut self, numero: u16) -> Result<Option<Any>, Error>;
    /// Desa un any nou. Falla si ja hi és.
    fn crea_any(&mut self, any: &Any) -> Result<(), Error>;
    /// Tots els socis, per número. També els que estan de baixa.
    fn socis(&mut self) -> Result<Vec<Soci>, Error>;
    /// Desa una fitxa nova. Falla si el número ja hi és.
    fn crea_soci(&mut self, soci: &Soci) -> Result<(), Error>;
    /// Desa els canvis d'una fitxa que ja hi és.
    fn desa_soci(&mut self, soci: &Soci) -> Result<(), Error>;
    /// Apunta al registre qui ha fet un canvi.
    fn anota(&mut self, anotacio: &Anotacio) -> Result<(), Error>;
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
    /// El que l'operació diu que s'ha d'apuntar. Mai cap dada personal.
    pub entrada: Value,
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
