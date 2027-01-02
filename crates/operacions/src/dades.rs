//! Les dades de cadascú, vistes i canviades per ell mateix. De quin soci són
//! surt de qui ho demana, i mai del que ha escrit.

use schemars::JsonSchema;
use serde::Deserialize;
use serde_json::Value;

use crate::camps::llegeix;
use crate::cataleg::{Apunt, Operacio};
use crate::soci::{
    ALIES, CORREU, Canviada, Fitxa, LLINATGES, NIF, NOM, Vista, carrega, comprova_versio, desa,
    opcional, repetida, text,
};
use crate::{Context, Error, Informe, Permis, Porta, Transaccio};

fn jo(c: &Context) -> Result<u32, Error> {
    c.qui
        .soci()
        .ok_or_else(|| Error::SensePermis("només un soci té dades seves".into()))
}

#[derive(Deserialize, JsonSchema)]
pub(crate) struct EntradaMostra {}

pub(crate) struct Mostra;

impl Operacio for Mostra {
    type Entrada = EntradaMostra;
    type Sortida = Fitxa;

    const NOM: &'static str = "dades.mostra";
    const TITOL: &'static str = "La meva fitxa";
    const DESCRIPCIO: &'static str = "Ensenya tot el que la cooperativa té apuntat de tu.";
    const PERMIS: Permis = Permis::Tothom;
    const ESCRIU: bool = false;
    const PER_A_AGENTS: bool = false;

    fn executa(c: &Context, t: &mut dyn Transaccio, _: EntradaMostra) -> Result<Fitxa, Error> {
        Ok(Fitxa::nova(&carrega(t, jo(c)?)?, Vista::Sencera))
    }

    fn informe(fitxa: &Fitxa) -> Informe {
        fitxa.informe.clone()
    }
}

#[derive(Deserialize, JsonSchema)]
pub(crate) struct EntradaCanvia {
    /// La versió de la fitxa que tens davant. Serveix per no trepitjar el que hagi canviat un altre
    #[schemars(title = "Versió")]
    versio: Option<u32>,
    /// El teu nom, tal com surt al DNI
    #[schemars(title = "Nom", extend("x-es-pot-buidar" = true))]
    nom: Option<String>,
    /// Els teus dos llinatges, tal com surten al DNI
    #[schemars(title = "Llinatges", extend("x-es-pot-buidar" = true))]
    llinatges: Option<String>,
    /// El nom curt amb què Espígol es dirigirà a tu
    #[schemars(title = "Àlies", extend("x-es-pot-buidar" = true))]
    alies: Option<String>,
    /// Amb la lletra
    #[schemars(title = "NIF", extend("x-es-pot-buidar" = true, "x-personal" = true))]
    nif: Option<String>,
    /// El teu correu electrònic per rebre comunicacions d'Espígol
    #[schemars(title = "Correu", extend("x-es-pot-buidar" = true, "x-personal" = true))]
    correu: Option<String>,
}

pub(crate) struct Canvia;

impl Operacio for Canvia {
    type Entrada = EntradaCanvia;
    type Sortida = Canviada;

    const NOM: &'static str = "dades.canvia";
    const TITOL: &'static str = "Les meves dades";
    const DESCRIPCIO: &'static str =
        "Repassa les teves dades, i corregeix el que no sigui correcte.";
    const PERMIS: Permis = Permis::Tothom;
    const ESCRIU: bool = true;
    const PER_A_AGENTS: bool = false;

    fn executa(c: &Context, t: &mut dyn Transaccio, e: EntradaCanvia) -> Result<Canviada, Error> {
        let vell = carrega(t, jo(c)?)?;
        comprova_versio(&vell, e.versio)?;
        let mut nou = vell.clone();
        if let Some(t) = &e.nom {
            nou.nom = text(NOM, t)?;
        }
        if let Some(t) = &e.llinatges {
            nou.llinatges = text(LLINATGES, t)?;
        }
        if let Some(t) = &e.alies {
            nou.alies = llegeix(ALIES, t)?;
        }
        if let Some(t) = &e.nif {
            nou.nif = opcional(NIF, t)?;
        }
        if let Some(t) = &e.correu {
            nou.correu = opcional(CORREU, t)?;
        }
        // No diu de qui és: a un soci no li toca saber-ho.
        if let Some((quina, _)) = repetida(&t.socis()?, &nou) {
            return Err(Error::Regla(format!(
                "{quina} ja és d'un altre soci. Si creus que és un error, parla amb la cooperativa"
            )));
        }
        desa(t, &mut nou)?;
        // A la terminal el soci no les ha vistes, i no es poden donar per bones.
        if c.porta == Porta::Web {
            t.confirma_dades(nou.numero, c.ara)?;
        }
        Ok(Canviada::entre(&vell, &nou))
    }

    fn informe(sortida: &Canviada) -> Informe {
        sortida.informe()
    }

    fn apunt(_: &Value, sortida: &Canviada) -> Apunt {
        sortida.apunt()
    }
}
