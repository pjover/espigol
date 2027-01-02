//! El registre de canvis: qui ha canviat què, i què hi havia abans.

use jiff::Timestamp;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::acces::{COMPROVA_WHATSAPP, FES_ENLLAC};
use crate::cataleg::Operacio;
use crate::soci::{BAIXA, CAMPS_DE_LA_FITXA, ELS_QUE_MIREN, ROLS, WHATSAPP, carrega};
use crate::{
    Cataleg, Context, Error, Informe, Linia, Permis, Porta, Seccio, Transaccio, any, copies,
};

/// Quantes línies surten de cop.
const DE_COP: usize = 50;

/// 365 dies: quant de temps es poden veure els valors de les dades personals.
pub const DUREN_ELS_PERSONALS: i64 = 365 * 24 * 60 * 60;

/// L'hora que s'ensenya. La de les Illes és la mateixa.
const ZONA: &str = "Europe/Madrid";

const COLUMNES: &[&str] = &["Dada", "Abans", "Ara"];

#[derive(Deserialize, JsonSchema)]
pub(crate) struct EntradaMostra {
    /// Només els canvis fets a la fitxa d'aquest soci
    #[schemars(title = "Soci", extend("format" = "soci"))]
    soci: Option<u32>,
    /// Només les línies anteriors a la que té aquest número
    #[schemars(title = "Abans de")]
    abans_de: Option<i64>,
}

#[derive(Serialize)]
struct Canvi {
    dada: String,
    abans: String,
    ara: String,
}

#[derive(Serialize)]
struct LiniaVista {
    id: i64,
    /// El dia i l'hora de les Illes.
    quan: String,
    qui: String,
    porta: String,
    que: String,
    soci: Option<u32>,
    alies: Option<String>,
    canvis: Vec<Canvi>,
    /// Què s'ha de dir quan no hi ha cap canvi per ensenyar.
    text: Option<&'static str>,
}

#[derive(Serialize)]
pub(crate) struct Vist {
    linies: Vec<LiniaVista>,
    /// Si n'hi ha de més antigues, el que s'ha de demanar per veure-les.
    abans_de: Option<i64>,
}

pub(crate) struct Mostra;

impl Operacio for Mostra {
    type Entrada = EntradaMostra;
    type Sortida = Vist;

    const NOM: &'static str = "registre.mostra";
    const TITOL: &'static str = "Registre de canvis";
    const DESCRIPCIO: &'static str = "Diu qui ha canviat què, i què hi havia abans.";
    const PERMIS: Permis = ELS_QUE_MIREN;
    const ESCRIU: bool = false;
    const PER_A_AGENTS: bool = false;

    fn executa(c: &Context, t: &mut dyn Transaccio, e: EntradaMostra) -> Result<Vist, Error> {
        if let Some(soci) = e.soci {
            carrega(t, soci)?;
        }
        // Una de més, per saber si n'hi ha de més antigues.
        let mut linies = t.linies(e.soci, e.abans_de, DE_COP + 1)?;
        let n_hi_ha_mes = linies.len() > DE_COP;
        linies.truncate(DE_COP);
        let titols = titols_d_operacions();
        Ok(Vist {
            abans_de: linies.last().filter(|_| n_hi_ha_mes).map(|l| l.id),
            linies: linies
                .into_iter()
                .map(|l| vista(l, c.ara, &titols))
                .collect::<Result<_, _>>()?,
        })
    }

    fn informe(vist: &Vist) -> Informe {
        let mut informe = Informe::nou(Self::TITOL);
        informe.seccions = vist.linies.iter().map(seccio).collect();
        informe.nota = match vist.abans_de {
            _ if vist.linies.is_empty() => Some("No hi ha cap canvi.".to_owned()),
            Some(id) => Some(format!(
                "N'hi ha de més antics: demana els d'abans del número {id}."
            )),
            None => None,
        };
        informe
    }
}

fn seccio(l: &LiniaVista) -> Seccio {
    // La primera fitxa la fa la terminal, sense dir qui és: amb un cop basta.
    let qui = if l.qui == l.porta {
        l.qui.clone()
    } else {
        format!("{} · {}", l.qui, l.porta)
    };
    let mut titol = format!("{} · {qui} · {}", l.quan, l.que);
    if let (Some(soci), Some(alies)) = (l.soci, &l.alies) {
        titol += &format!(" · soci #{soci} {alies}");
    }
    let files = l.canvis.iter();
    Seccio {
        titol,
        text: l.text,
        columnes: COLUMNES,
        files: files
            .map(|c| vec![c.dada.clone(), c.abans.clone(), c.ara.clone()])
            .collect(),
    }
}

fn vista(l: Linia, ara: i64, titols: &[(&str, &str)]) -> Result<LiniaVista, Error> {
    let caducada = l.quan < ara - DUREN_ELS_PERSONALS;
    // Aquestes no diuen mai res més que el que s'ha fet.
    let nomes_titol = [
        FES_ENLLAC.0,
        COMPROVA_WHATSAPP.0,
        copies::REPASSA.0,
        copies::Provada::NOM,
    ]
    .contains(&l.operacio.as_str());
    let text = if nomes_titol || !l.valors.is_empty() {
        None
    } else if l.amb_valors {
        Some("No ha canviat cap dada.")
    } else {
        Some("Llavors no es desava què hi havia abans.")
    };
    let canvis = l.valors.into_iter().map(|v| {
        let mostra = |valor: Option<String>| {
            if v.personal && caducada {
                "esborrat: fa més de 12 mesos".to_owned()
            } else {
                valor.unwrap_or_else(|| "buit".to_owned())
            }
        };
        Canvi {
            dada: titol_de(&v.camp).to_owned(),
            abans: mostra(v.abans),
            ara: mostra(v.ara),
        }
    });
    let (soci, alies) = l.soci.unzip();
    Ok(LiniaVista {
        id: l.id,
        quan: hora_de_les_illes(l.quan)?,
        qui: l.qui,
        porta: nom_de_la_porta(l.porta),
        que: titols
            .iter()
            .find(|(nom, _)| *nom == l.operacio)
            .map_or(l.operacio.clone(), |(_, titol)| (*titol).to_owned()),
        soci,
        alies,
        canvis: canvis.collect(),
        text,
    })
}

/// El nom i el títol de tot el que pot sortir al registre.
fn titols_d_operacions() -> Vec<(&'static str, &'static str)> {
    let mut titols: Vec<_> = Cataleg::totes().iter().map(|d| (d.nom, d.titol)).collect();
    titols.extend([FES_ENLLAC, COMPROVA_WHATSAPP, copies::REPASSA]);
    titols
}

fn titol_de(camp: &str) -> &str {
    CAMPS_DE_LA_FITXA
        .into_iter()
        .chain([ROLS, BAIXA, WHATSAPP])
        .chain([any::ANY, any::CORRENT, any::INVERSIO])
        .find(|(nom, _)| *nom == camp)
        .map_or(camp, |(_, titol)| titol)
}

fn nom_de_la_porta(porta: String) -> String {
    if porta == Porta::Cli.nom() {
        "terminal".to_owned()
    } else if porta == Porta::WhatsApp.nom() {
        "WhatsApp".to_owned()
    } else {
        porta
    }
}

/// El dia i l'hora de les Illes d'un moment comptat en segons.
pub fn hora_de_les_illes(segons: i64) -> Result<String, Error> {
    let hora = Timestamp::from_second(segons).and_then(|t| t.in_tz(ZONA));
    hora.map(|h| h.strftime("%d/%m/%Y %H:%M").to_string())
        .map_err(|e| Error::Intern(format!("no puc saber l'hora: {e}")))
}

#[cfg(test)]
mod proves {
    use super::*;

    #[test]
    fn l_hora_es_la_de_les_illes_a_l_hivern_i_a_l_estiu() {
        assert_eq!(hora_de_les_illes(0).unwrap(), "01/01/1970 01:00");
        // El 15 de juliol de 2027, a les 22.30 en hora universal.
        assert_eq!(
            hora_de_les_illes(1_815_690_600).unwrap(),
            "16/07/2027 00:30"
        );
    }
}
