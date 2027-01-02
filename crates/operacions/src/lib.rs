//! El catàleg: totes les operacions que es poden demanar al programa. Cada
//! porta (CLI, web, MCP) només pot fer coses a través d'aquí.

mod acces;
mod any;
mod camps;
mod cataleg;
mod dades;
mod error;
mod informe;
mod ports;
#[cfg(feature = "proves")]
pub mod proves;
mod qui;
mod registre;
mod soci;

pub use acces::{Acces, Enllac, Identitat};
pub use camps::{Camp, TipusCamp};
pub use cataleg::{Cataleg, Definicio, Mode, Resposta};
pub use error::Error;
pub use espigol_domini::{Rol, TipusSoci};
pub use informe::{Detall, Fila, Informe, Seccio};
pub use ports::{
    Anotacio, Atzar, Codi, Linia, Magatzem, MagatzemAcces, Missatger, Passi, Registre, Rellotge,
    Transaccio, TransaccioAcces, Valor,
};
pub use qui::{Context, Permis, Porta, Qui};
