//! L'executable. Només ajunta les peces.

use std::error::Error;
use std::process::ExitCode;
use std::sync::Arc;

use espigol_adaptadors::{MagatzemSqlite, RellotgeDelSistema};
use espigol_operacions::Cataleg;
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
    let magatzem = MagatzemSqlite::obre(&ordre.dades)?;
    let cataleg = Arc::new(Cataleg::nou(
        Arc::new(magatzem),
        Arc::new(RellotgeDelSistema),
    ));
    match ordre.accio {
        Accio::Operacio {
            qui,
            nom,
            entrada,
            mode,
        } => print!("{}", cli::executa(&cataleg, &qui, nom, entrada, mode)?),
        Accio::Web { qui, port } => motor()?.block_on(web::serveix(cataleg, qui, port))?,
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
