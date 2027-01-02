use espigol_domini::Any;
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
    /// Apunta al registre qui ha fet un canvi.
    fn anota(&mut self, anotacio: &Anotacio) -> Result<(), Error>;
}

/// Una línia del registre de canvis.
#[derive(Clone, Debug, PartialEq)]
pub struct Anotacio {
    /// Segons des de l'1 de gener de 1970, en hora universal.
    pub quan: i64,
    pub qui: String,
    pub porta: &'static str,
    pub operacio: &'static str,
    pub entrada: Value,
}

pub trait Rellotge: Send + Sync {
    /// Segons des de l'1 de gener de 1970, en hora universal.
    fn ara(&self) -> i64;
}
