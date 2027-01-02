use espigol_operacions::{Atzar, Error};

/// L'atzar del sistema, el mateix que fan servir les contrasenyes.
pub struct AtzarDelSistema;

impl Atzar for AtzarDelSistema {
    fn omple(&self, bytes: &mut [u8]) -> Result<(), Error> {
        getrandom::fill(bytes).map_err(|e| Error::Intern(format!("no hi ha atzar: {e}")))
    }
}
