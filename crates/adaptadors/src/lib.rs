//! El que s'endolla als ports del catàleg.

mod atzar;
pub mod copia;
mod rellotge;
mod sqlite;

pub use atzar::AtzarDelSistema;
pub use rellotge::RellotgeDelSistema;
pub use sqlite::MagatzemSqlite;
