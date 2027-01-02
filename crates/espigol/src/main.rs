//! L'executable. Només ajunta les peces.

use std::error::Error;
use std::process::ExitCode;
use std::sync::Arc;

use espigol_adaptadors::{AtzarDelSistema, MagatzemSqlite, RellotgeDelSistema};
use espigol_operacions::{Acces, Cataleg};
use espigol_portes::cli::{self, Accio};
use espigol_portes::{mcp, web};

fn main() -> ExitCode {
    match executa() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("No pot ser: {e}");
            ExitCode::FAILURE
        }
    }
}

fn executa() -> Result<(), Box<dyn Error>> {
    let ordre = cli::llegeix(std::env::args_os())?;
    let magatzem = Arc::new(MagatzemSqlite::obre(&ordre.dades)?);
    let acces = Arc::new(Acces::nou(
        magatzem.clone(),
        Arc::new(RellotgeDelSistema),
        Arc::new(AtzarDelSistema),
        &ordre.adreca,
    ));
    let cataleg = Arc::new(Cataleg::nou(magatzem, Arc::new(RellotgeDelSistema)));
    let qui = || acces.persona_de_terminal(ordre.persona.as_deref());
    match ordre.accio {
        Accio::Operacio { nom, entrada, mode } => {
            print!("{}", cli::executa(&cataleg, &qui()?, nom, entrada, mode)?)
        }
        Accio::Enllac { soci } => print!("{}", cli::enllac(&acces, &qui()?, soci)?),
        Accio::Web { port } => motor()?.block_on(web::serveix(cataleg, acces, port))?,
        Accio::Mcp => motor()?.block_on(mcp::serveix(cataleg))?,
    }
    Ok(())
}

/// El que permet atendre més d'una petició alhora.
fn motor() -> std::io::Result<tokio::runtime::Runtime> {
    tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
}
