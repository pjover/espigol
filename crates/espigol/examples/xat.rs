//! El WhatsApp de mentida: escrius com si fossis un telèfon, i veus què
//! contesta el programa i quins correus envia. S'obre amb `make xat`.
//!
//! No és dins el programa instal·lat: serviria per entrar com qualsevol soci
//! sense que quedàs apuntat.

use std::error::Error as ErrorDeRust;
use std::io::{BufRead, Write, stdin, stdout};
use std::path::Path;
use std::sync::Arc;

use espigol_adaptadors::{AtzarDelSistema, MagatzemSqlite, RellotgeDelSistema};
use espigol_domini::Correu;
use espigol_operacions::{Acces, Cataleg, Error, Missatger, Mode, Porta, Qui};
use serde_json::json;

const DADES: &str = "target/xat.db";
const ADRECA: &str = "http://127.0.0.1:8127";

const AJUDA: &str = "
Escriu com si fossis al WhatsApp. Per començar: entrar
  /soc NÚMERO   canvia de telèfon (i d'identificador)
  /amaga        amaga el número, o el torna a mostrar
  /nou          el mateix telèfon, però d'una altra persona
  /ajuda        torna a dir això
  /surt         tanca el xat
";

/// Escriu els correus aquí mateix, en lloc d'enviar-los.
struct CorreuDeMentida;

impl Missatger for CorreuDeMentida {
    fn envia_correu(&self, a: &Correu, assumpte: &str, text: &str) -> Result<(), Error> {
        println!("\n  ┌ Correu per a {}", a.revela());
        println!("  │ {assumpte}");
        for linia in text.lines() {
            println!("  │ {linia}");
        }
        println!("  └");
        Ok(())
    }
}

fn main() -> Result<(), Box<dyn ErrorDeRust>> {
    let magatzem = Arc::new(MagatzemSqlite::obre(Path::new(DADES))?);
    let rellotge = Arc::new(RellotgeDelSistema);
    let acces = Acces::nou(
        magatzem.clone(),
        rellotge.clone(),
        Arc::new(AtzarDelSistema),
        ADRECA,
    );
    posa_socis(&acces, &Cataleg::nou(magatzem, rellotge))?;

    println!("Un WhatsApp de mentida, amb dos socis inventats:");
    println!("  600111222  Aina, administradora");
    println!("  600333444  Biel, productor");
    println!("\nPer obrir els enllaços, engega la web en una altra finestra:");
    println!("  cargo run -- --dades {DADES} web");
    println!("{AJUDA}");

    let mut telefon = "600111222".to_owned();
    let mut amagat = false;
    let mut persona = 1;
    loop {
        let nota = if amagat { " (amagat)" } else { "" };
        print!("{telefon}{nota}> ");
        stdout().flush()?;
        let mut linia = String::new();
        if stdin().lock().read_line(&mut linia)? == 0 {
            return Ok(());
        }
        match linia.trim() {
            "" => {}
            "/surt" => return Ok(()),
            "/ajuda" => println!("{AJUDA}"),
            "/amaga" => amagat = !amagat,
            "/nou" => persona += 1,
            ordre if ordre.starts_with("/soc ") => {
                telefon = ordre[5..].split_whitespace().collect();
                persona = 1;
            }
            ordre if ordre.starts_with('/') => println!("No conec aquesta ordre.{AJUDA}"),
            text => {
                let de = format!("mentida-{telefon}-{persona}").parse()?;
                let numero = telefon.parse();
                let numero = match &numero {
                    _ if amagat => None,
                    Ok(numero) => Some(numero),
                    Err(e) => {
                        println!("Aquest telèfon no és bo: {e}");
                        continue;
                    }
                };
                for resposta in acces.rep_missatge(&CorreuDeMentida, &de, numero, text)? {
                    println!("\nEspígol: {resposta}\n");
                }
            }
        }
    }
}

/// El primer cop, fa dues fitxes inventades.
fn posa_socis(acces: &Acces, cataleg: &Cataleg) -> Result<(), Error> {
    if acces.persona_de_terminal(Some("1"))? != Qui::Terminal {
        return Ok(());
    }
    for (nom, alies, tipus, mobil) in [
        ("Aina", "Aina", "patrocinador", "600111222"),
        ("Biel", "Biel", "productor", "600333444"),
    ] {
        let fitxa = json!({
            "nom": nom,
            "llinatges": "De Mentida",
            "alies": alies,
            "tipus": tipus,
            "alta": "2020-01-31",
            "mobil": mobil,
            "correu": format!("{}{}prova.example", alies.to_lowercase(), '@'),
        });
        let qui = acces.persona_de_terminal(Some("1"))?;
        cataleg.executa(&qui, Porta::Cli, "soci.crea", fitxa, Mode::Desa)?;
    }
    Ok(())
}
