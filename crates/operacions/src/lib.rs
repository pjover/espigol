//! El catàleg: totes les operacions que es poden demanar al programa. Cada
//! porta (CLI, web, MCP) només pot fer coses a través d'aquí.

mod any;
mod camps;
mod cataleg;
mod error;
mod informe;
mod ports;
#[cfg(feature = "proves")]
pub mod proves;
mod qui;

pub use camps::{Camp, TipusCamp};
pub use cataleg::{Cataleg, Definicio, Mode, Resposta};
pub use error::Error;
pub use informe::{Detall, Fila, Informe};
pub use ports::{Anotacio, Magatzem, Rellotge, Transaccio};
pub use qui::{Context, Permis, Porta, Qui, Rol};
