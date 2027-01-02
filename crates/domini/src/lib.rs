//! Regles i càlculs d'Espígol. Funcions pures: reben dades i tornen un resultat.

mod any;
mod data;
mod import;
mod personals;
mod soci;

pub use any::{Any, AnyDolent, Limits};
pub use data::Data;
pub use import::Import;
pub use personals::{Correu, IdentificadorWhatsApp, MalEscrita, Nif, TAPAT, Telefon};
pub use soci::{Alies, Rol, Soci, TipusSoci};
