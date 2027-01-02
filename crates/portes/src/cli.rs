//! Les ordres de terminal. Surten del catàleg: una operació nova ja hi és.

use std::ffi::OsString;
use std::path::PathBuf;

use clap::{Arg, ArgAction, ArgMatches, Command, value_parser};
use espigol_operacions::{
    Acces, Camp, Cataleg, Definicio, Enllac, Error, Mode, Porta, Qui, Resposta,
};
use serde_json::Value;

/// El commit d'on surt el programa. El posa `make instala`; si es compila a mà,
/// no se sap.
pub const VERSIO: &str = match option_env!("ESPIGOL_VERSIO") {
    Some(versio) => versio,
    None => "sense instal·lar",
};

/// El que s'ha demanat a la terminal.
pub struct Ordre {
    /// On són les dades. Només hi falten si l'ordre no les necessita.
    pub dades: Option<PathBuf>,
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
    /// Les còpies de seguretat tampoc no són al catàleg: no es poden fer dins
    /// una transacció, les que surten les apunta una màquina, i obrir-ne una ha d'anar sense dades.
    FesCopia {
        carpeta: PathBuf,
        clau: PathBuf,
    },
    SurtCopia {
        nom: String,
    },
    /// Tampoc no necessita dades: es fa a l'ordinador de qui tendrà la clau.
    FesClaus {
        fitxer: PathBuf,
    },
    RecuperaCopia {
        fitxer: PathBuf,
        carpeta: PathBuf,
    },
    RepassaCopia {
        mode: Mode,
    },
}

/// Llegeix els arguments. Si no són bons, o si es demana ajuda, escriu el que
/// toca i surt.
pub fn llegeix(arguments: impl IntoIterator<Item = OsString>) -> Result<Ordre, Error> {
    let definicions = Cataleg::totes();
    let m = ordre(&definicions).get_matches_from(arguments);
    let ruta = |valors: &ArgMatches, nom| {
        let ruta: &PathBuf = valors.get_one(nom).expect("és obligatori");
        ruta.clone()
    };
    let mode = |valors: &ArgMatches| {
        if valors.get_flag("confirma") {
            Mode::Desa
        } else {
            Mode::Simula
        }
    };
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
            let de_copies = match (grup, accio) {
                ("copia", "claus") => Some(Accio::FesClaus {
                    fitxer: ruta(valors, "a"),
                }),
                ("copia", "fes") => Some(Accio::FesCopia {
                    carpeta: ruta(valors, "a"),
                    clau: ruta(valors, "clau"),
                }),
                ("copia", "surt") => Some(Accio::SurtCopia {
                    nom: valors
                        .get_one::<String>("nom")
                        .expect("és obligatori")
                        .clone(),
                }),
                ("copia", "recupera") => Some(Accio::RecuperaCopia {
                    fitxer: ruta(valors, "fitxer"),
                    carpeta: ruta(valors, "a"),
                }),
                ("copia", "repassa") => Some(Accio::RepassaCopia { mode: mode(valors) }),
                _ => None,
            };
            if let Some(accio) = de_copies {
                return acaba(&m, accio);
            }
            let definicio = definicions
                .iter()
                .find(|d| d.nom.split_once('.') == Some((grup, accio)))
                .expect("les ordres surten del catàleg");
            Accio::Operacio {
                nom: definicio.nom,
                entrada: Camp::entrada(&definicio.camps, |nom| {
                    valors.get_one::<String>(nom).map(String::as_str)
                })?,
                mode: if definicio.escriu {
                    mode(valors)
                } else {
                    Mode::Desa
                },
            }
        }
        None => unreachable!("clap obliga a posar una ordre"),
    };
    acaba(&m, accio)
}

/// Hi afegeix el que es pot dir a totes les ordres.
fn acaba(m: &ArgMatches, accio: Accio) -> Result<Ordre, Error> {
    let dades = m.get_one::<PathBuf>("dades").cloned();
    if dades.is_none() && !matches!(accio, Accio::RecuperaCopia { .. } | Accio::FesClaus { .. }) {
        return Err(Error::DadesIncorrectes(
            "falta dir on són les dades: posa --dades FITXER o la variable ESPIGOL_DADES".into(),
        ));
    }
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
    let resposta = cataleg.executa(qui, Porta::Cli, nom, entrada, mode)?;
    let mut text = resposta.informe.markdown();
    if cataleg.definicio(nom)?.escriu {
        text += si_s_ha_desat(&resposta);
    }
    Ok(text)
}

/// Repassa una còpia recuperada i torna el text que s'ha d'escriure.
pub fn repassa(cataleg: &Cataleg, qui: &Qui, mode: Mode) -> Result<String, Error> {
    let resposta = cataleg.repassa_copia(qui, mode)?;
    let mut text = resposta.informe.markdown();
    text += si_s_ha_desat(&resposta);
    if resposta.desat {
        text += "La web ja és oberta.\n";
    }
    Ok(text)
}

fn si_s_ha_desat(resposta: &Resposta) -> &'static str {
    if resposta.desat {
        "\nDesat.\n"
    } else {
        "\nSimulació: no s'ha desat res. Per desar-ho, repeteix l'ordre amb --confirma.\n"
    }
}

/// Les ordres de les còpies que no surten del catàleg.
fn ordres_de_copies() -> Command {
    let ruta = |nom: &'static str, valor: &'static str, ajuda: &'static str| {
        Arg::new(nom)
            .long(nom)
            .value_name(valor)
            .value_parser(value_parser!(PathBuf))
            .required(true)
            .help(ajuda)
    };
    grup("copia")
        .subcommand(
            Command::new("claus")
                .about("Fa les dues claus de les còpies. Desa la que tanca, i ensenya la que obre")
                .arg(
                    ruta(
                        "a",
                        "FITXER",
                        "On es desa la clau que tanca. No hi ha de ser",
                    )
                    .required(false)
                    .default_value("clau-que-tanca.txt"),
                ),
        )
        .subcommand(
            Command::new("fes")
                .about("Fa una còpia de seguretat tancada amb una clau, i esborra les que sobren")
                .arg(ruta(
                    "a",
                    "CARPETA",
                    "La carpeta on es desa. Ja hi ha de ser",
                ))
                .arg(ruta("clau", "FITXER", "El fitxer amb la clau que tanca")),
        )
        .subcommand(
            Command::new("surt")
                .about("Apunta que una còpia ja és fora de la màquina. Ho diu qui se l'enduu")
                .arg(
                    Arg::new("nom")
                        .value_name("NOM")
                        .required(true)
                        .help("El nom del fitxer, que acaba en .age"),
                ),
        )
        .subcommand(
            Command::new("recupera")
                .about("Obre una còpia dins una carpeta nova. Demana la clau per pantalla")
                .arg(
                    Arg::new("fitxer")
                        .value_name("FITXER")
                        .value_parser(value_parser!(PathBuf))
                        .required(true)
                        .help("La còpia, que acaba en .age"),
                )
                .arg(ruta(
                    "a",
                    "CARPETA",
                    "La carpeta on es desa. No hi ha de ser",
                )),
        )
        .subcommand(
            Command::new("repassa")
                .about("Ensenya el que s'ha de repassar d'una còpia recuperada, i obre la web")
                .arg(confirma("Ja s'ha repassat. Sense això, només ho ensenya")),
        )
}

fn grup(nom: &'static str) -> Command {
    Command::new(nom)
        .subcommand_required(true)
        .arg_required_else_help(true)
}

fn confirma(ajuda: &'static str) -> Arg {
    Arg::new("confirma")
        .long("confirma")
        .action(ArgAction::SetTrue)
        .help(ajuda)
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
                .help("El fitxer de dades. Es crea si no hi és, menys per fer una còpia"),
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
                .help("On és la web. Surt als enllaços per entrar, i la web només contesta aquí"),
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

    let copies = ordres_de_copies().about("Les còpies de seguretat");
    let mut grups: Vec<(&str, Command)> = vec![("copia", copies)];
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
            sub = sub.arg(confirma("Desa els canvis. Sense això, només els simula"));
        }
        match grups.iter_mut().find(|(nom, _)| *nom == grup) {
            Some((_, ordre)) => *ordre = ordre.clone().subcommand(sub),
            None => grups.push((
                grup,
                self::grup(grup)
                    .about(format!("Operacions de «{grup}»"))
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
    use std::iter;

    use super::*;

    #[test]
    fn les_ordres_estan_ben_definides() {
        ordre(&Cataleg::totes()).debug_assert();
    }

    #[test]
    fn nomes_fer_claus_i_recuperar_una_copia_van_sense_dades() {
        let demana = |ordre: &[&str]| {
            let arguments = iter::once("espigol").chain(ordre.iter().copied());
            llegeix(arguments.map(OsString::from))
        };
        // Si qui fa la prova té la variable posada, no es pot comprovar.
        if std::env::var_os("ESPIGOL_DADES").is_none() {
            assert!(demana(&["copia", "claus"]).is_ok());
            assert!(demana(&["copia", "recupera", "x.age", "--a", "y"]).is_ok());
            assert!(demana(&["copia", "fes", "--a", "x", "--clau", "y"]).is_err());
            assert!(demana(&["copia", "mostra"]).is_err());
        }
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
