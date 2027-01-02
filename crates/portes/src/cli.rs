//! Les ordres de terminal. Surten del catàleg: una operació nova ja hi és.

use std::ffi::OsString;
use std::path::PathBuf;

use clap::{Arg, ArgAction, Command, value_parser};
use espigol_operacions::{
    Acces, Camp, Cataleg, Definicio, Enllac, Error, Mode, Porta, Qui, Resposta,
};
use serde_json::Value;

/// El commit d'on surt el programa. El posa `make instala`; si es compila a mà,
/// no se sap.
const VERSIO: &str = match option_env!("ESPIGOL_VERSIO") {
    Some(versio) => versio,
    None => "sense instal·lar",
};

/// El que s'ha demanat a la terminal.
pub struct Ordre {
    pub dades: PathBuf,
    /// El que s'ha escrit per dir qui és. Per saber de qui es tracta s'han de
    /// mirar les dades.
    pub persona: Option<String>,
    /// On és la web, per escriure enllaços sencers.
    pub adreca: String,
    pub accio: Accio,
}

pub enum Accio {
    Operacio {
        nom: &'static str,
        entrada: Value,
        mode: Mode,
    },
    Web {
        port: u16,
    },
    /// La porta d'emergència. No és al catàleg perquè cap agent no la pugui
    /// demanar.
    Enllac {
        soci: u32,
    },
    Mcp,
}

/// Llegeix els arguments. Si no són bons, o si es demana ajuda, escriu el que
/// toca i surt.
pub fn llegeix(arguments: impl IntoIterator<Item = OsString>) -> Result<Ordre, Error> {
    let definicions = Cataleg::totes();
    let m = ordre(&definicions).get_matches_from(arguments);
    let dades = m.get_one::<PathBuf>("dades").cloned().ok_or_else(|| {
        Error::DadesIncorrectes(
            "falta dir on són les dades: posa --dades FITXER o la variable ESPIGOL_DADES".into(),
        )
    })?;
    let accio = match m.subcommand() {
        Some(("mcp", _)) => Accio::Mcp,
        Some(("web", sub)) => Accio::Web {
            port: *sub.get_one("port").expect("té valor per defecte"),
        },
        Some(("acces", sub)) => {
            let (_, valors) = sub.subcommand().expect("clap obliga a posar-la");
            Accio::Enllac {
                soci: *valors.get_one("soci").expect("és obligatori"),
            }
        }
        Some((grup, sub)) => {
            let (accio, valors) = sub.subcommand().expect("clap obliga a posar-la");
            let definicio = definicions
                .iter()
                .find(|d| d.nom.split_once('.') == Some((grup, accio)))
                .expect("les ordres surten del catàleg");
            Accio::Operacio {
                nom: definicio.nom,
                entrada: Camp::entrada(&definicio.camps, |nom| {
                    valors.get_one::<String>(nom).map(String::as_str)
                })?,
                mode: if definicio.escriu && !valors.get_flag("confirma") {
                    Mode::Simula
                } else {
                    Mode::Desa
                },
            }
        }
        None => unreachable!("clap obliga a posar una ordre"),
    };
    Ok(Ordre {
        dades,
        persona: m.get_one::<String>("persona").cloned(),
        adreca: m
            .get_one::<String>("adreca")
            .expect("té valor per defecte")
            .clone(),
        accio,
    })
}

/// Executa una operació i torna el text que s'ha d'escriure a la terminal.
pub fn executa(
    cataleg: &Cataleg,
    qui: &Qui,
    nom: &str,
    entrada: Value,
    mode: Mode,
) -> Result<String, Error> {
    let Resposta { informe, desat, .. } = cataleg.executa(qui, Porta::Cli, nom, entrada, mode)?;
    let mut text = informe.markdown();
    if desat {
        text += "\nDesat.\n";
    } else if cataleg.definicio(nom)?.escriu {
        text += "\nSimulació: no s'ha desat res. Per desar-ho, repeteix l'ordre amb --confirma.\n";
    }
    Ok(text)
}

/// Fa un enllaç d'emergència i torna el text que s'ha d'escriure.
pub fn enllac(acces: &Acces, qui: &Qui, soci: u32) -> Result<String, Error> {
    let Enllac { adreca, alies } = acces.enllac_emergencia(qui, soci)?;
    Ok(format!(
        "Enllaç per a {alies} (soci {soci}). Serveix una sola vegada, i ha d'entrar abans de 15 minuts:\n{adreca}\n"
    ))
}

fn ordre(definicions: &[Definicio]) -> Command {
    let mut arrel = Command::new("espigol")
        .about("Gestió dels ajuts anuals de la Cooperativa d'Estellencs")
        .version(VERSIO)
        .subcommand_required(true)
        .arg_required_else_help(true)
        .arg(
            Arg::new("dades")
                .long("dades")
                .global(true)
                .env("ESPIGOL_DADES")
                .value_name("FITXER")
                .value_parser(value_parser!(PathBuf))
                .help("El fitxer de dades. Es crea si no hi és"),
        )
        .arg(
            Arg::new("persona")
                .long("persona")
                .global(true)
                .env("ESPIGOL_PERSONA")
                .value_name("SOCI")
                .help("Qui ets: el teu número de soci o el teu àlies. Queda apuntat al registre"),
        )
        .arg(
            Arg::new("adreca")
                .long("adreca")
                .global(true)
                .env("ESPIGOL_ADRECA")
                .value_name("ADREÇA")
                .default_value("http://127.0.0.1:8127")
                .help("On és la web. Serveix per escriure els enllaços per entrar"),
        )
        .subcommand(
            Command::new("acces")
                .about("Deixar entrar algú quan el WhatsApp no va")
                .subcommand_required(true)
                .arg_required_else_help(true)
                .subcommand(
                    Command::new("enllac")
                        .about(
                            "Fa un enllaç perquè un soci entri a la web. Queda apuntat al registre",
                        )
                        .arg(
                            Arg::new("soci")
                                .long("soci")
                                .value_name("NÚMERO")
                                .value_parser(value_parser!(u32))
                                .required(true)
                                .help("Per a quin soci és"),
                        ),
                ),
        )
        .subcommand(
            Command::new("web")
                .about("Obre la web, només en aquest ordinador")
                .arg(
                    Arg::new("port")
                        .long("port")
                        .value_name("NÚMERO")
                        .value_parser(value_parser!(u16))
                        .default_value("8127")
                        .help("El port on escolta"),
                ),
        )
        .subcommand(Command::new("mcp").about("Obre la porta per als agents d'IA"));

    let mut grups: Vec<(&str, Command)> = Vec::new();
    for d in definicions {
        let (grup, accio) = d.nom.split_once('.').expect("el nom és grup.acció");
        let mut sub = Command::new(accio).about(d.descripcio);
        for camp in &d.camps {
            sub = sub.arg(
                Arg::new(camp.nom.clone())
                    .long(camp.nom.clone())
                    .required(camp.obligatori)
                    .allow_negative_numbers(true)
                    .value_name("VALOR")
                    .help(camp.descripcio.clone()),
            );
        }
        if d.escriu {
            sub = sub.arg(
                Arg::new("confirma")
                    .long("confirma")
                    .action(ArgAction::SetTrue)
                    .help("Desa els canvis. Sense això, només els simula"),
            );
        }
        match grups.iter_mut().find(|(nom, _)| *nom == grup) {
            Some((_, ordre)) => *ordre = ordre.clone().subcommand(sub),
            None => grups.push((
                grup,
                Command::new(grup)
                    .about(format!("Operacions de «{grup}»"))
                    .subcommand_required(true)
                    .arg_required_else_help(true)
                    .subcommand(sub),
            )),
        }
    }
    for (_, grup) in grups {
        arrel = arrel.subcommand(grup);
    }
    arrel
}

#[cfg(test)]
mod proves {
    use super::*;

    #[test]
    fn les_ordres_estan_ben_definides() {
        ordre(&Cataleg::totes()).debug_assert();
    }

    fn mode(extra: &[&str]) -> Mode {
        let base = [
            "espigol",
            "--dades",
            "x",
            "--persona",
            "Aina",
            "any",
            "obre",
            "--any",
            "2027",
            "--corrent",
            "1",
            "--inversio",
            "2",
        ];
        let arguments = base.iter().chain(extra).map(OsString::from);
        match llegeix(arguments).unwrap().accio {
            Accio::Operacio { mode, .. } => mode,
            _ => panic!("havia de ser una operació"),
        }
    }

    #[test]
    fn sense_confirmar_nomes_simula() {
        assert_eq!(mode(&[]), Mode::Simula);
        assert_eq!(mode(&["--confirma"]), Mode::Desa);
    }
}
