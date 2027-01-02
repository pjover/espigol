//! L'executable. Només ajunta les peces.

use std::error::Error;
use std::path::Path;
use std::process::ExitCode;
use std::sync::Arc;

use espigol_adaptadors::{AtzarDelSistema, MagatzemSqlite, RellotgeDelSistema, copia};
use espigol_operacions::{Acces, Cataleg, Error as ErrorEspigol, hora_de_les_illes};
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
    let dades = ordre.dades.unwrap_or_default();
    // Aquestes quatre van primer: no poden obrir les dades com les altres.
    match &ordre.accio {
        Accio::FesCopia { carpeta, clau } => return fes_copia(&dades, carpeta, clau),
        Accio::SurtCopia { nom } => {
            copia::surt(&dades, nom, &RellotgeDelSistema)?;
            println!("Apuntat: {nom} ja és fora de la màquina.");
            return Ok(());
        }
        Accio::FesClaus { fitxer } => return fes_claus(fitxer),
        Accio::RecuperaCopia { fitxer, carpeta } => return recupera_copia(fitxer, carpeta),
        _ => {}
    }
    let magatzem = Arc::new(MagatzemSqlite::obre(&dades)?);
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
        Accio::RepassaCopia { mode } => print!("{}", cli::repassa(&cataleg, &qui()?, mode)?),
        Accio::FesCopia { .. }
        | Accio::SurtCopia { .. }
        | Accio::FesClaus { .. }
        | Accio::RecuperaCopia { .. } => {
            unreachable!("ja s'han fet")
        }
    }
    Ok(())
}

fn fes_copia(dades: &Path, carpeta: &Path, clau: &Path) -> Result<(), Box<dyn Error>> {
    let feta = copia::fes(
        dades,
        carpeta,
        clau,
        cli::VERSIO,
        &RellotgeDelSistema,
        &AtzarDelSistema,
    )?;
    println!("Còpia feta: {}", feta.fitxer.display());
    println!("Socis: {}. Anys: {}.", feta.socis, feta.anys);
    if feta.esborrades > 0 {
        println!("Còpies velles esborrades: {}.", feta.esborrades);
    }
    avisa(&feta.avisos);
    Ok(())
}

fn fes_claus(fitxer: &Path) -> Result<(), Box<dyn Error>> {
    let obre = copia::claus_noves(fitxer)?;
    println!("CLAU QUE OBRE. És secreta: qui la té pot llegir totes les còpies.");
    println!("Desa-la al gestor de contrasenyes, i imprimeix-la per al sobre.");
    println!("No la posis mai a la màquina ni l'enviïs a ningú.\n");
    println!("{obre}\n");
    println!("No s'ha desat enlloc. Quan la tenguis guardada, tanca aquesta finestra.\n");
    println!("CLAU QUE TANCA. No és secreta, i és la que ha d'anar a la màquina.");
    println!("L'he desada a {}", fitxer.display());
    Ok(())
}

fn recupera_copia(fitxer: &Path, carpeta: &Path) -> Result<(), Box<dyn Error>> {
    if copia::sembla_sincronitzada(carpeta) {
        avisa(&[
            "Sembla que aquesta carpeta es copia tota sola a un altre lloc. Allà, el que esborris encara es podrà recuperar. Val més triar-ne una altra: per aturar-ho, pitja Ctrl+C."
                .to_owned(),
        ]);
    }
    let r = copia::recupera(fitxer, carpeta, || {
        rpassword::prompt_password("Clau que obre (no es veurà): ")
            .map_err(|e| ErrorEspigol::Intern(format!("no puc demanar la clau: {e}")))
    })?;
    println!("Còpia del {}", hora_de_les_illes(r.quan)?);
    println!(
        "Socis: {}. Anys: {}. Adjunts: {}.",
        r.socis, r.anys, r.adjunts
    );
    println!("Codi per a l'assaig: {}", r.codi);
    println!("És a {}", carpeta.display());
    println!("Té dades sense tancar: quan acabis, esborra aquesta carpeta.");
    avisa(&r.avisos);
    Ok(())
}

fn avisa(avisos: &[String]) {
    for avis in avisos {
        eprintln!("Avís: {avis}");
    }
}

/// El que permet atendre més d'una petició alhora.
fn motor() -> std::io::Result<tokio::runtime::Runtime> {
    tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
}
