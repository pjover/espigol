use std::fmt::Display;
use std::str::FromStr;

use espigol_domini::{Data, Import, MalEscrita, TipusSoci};
use serde_json::{Map, Value};

use crate::Error;

/// Una dada que demana una operació. Surt de l'esquema de la seva entrada, i
/// d'aquí la CLI en fa opcions i la web, formularis.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Camp {
    /// El nom al codi, a la terminal i a les adreces: sense accents.
    pub nom: String,
    /// El nom que es llegeix a la web, ben escrit.
    pub titol: String,
    pub descripcio: String,
    pub obligatori: bool,
    /// Si deixar-lo en blanc vol dir esborrar-lo. Als altres, és com no
    /// haver-hi posat res.
    pub es_pot_buidar: bool,
    /// Si és una dada personal. No s'ha de llegir mai d'una adreça web.
    pub personal: bool,
    pub tipus: TipusCamp,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TipusCamp {
    Enter,
    /// Un dels anys que ja són oberts.
    AnyObert,
    /// El número d'un soci que ja hi és.
    Soci,
    /// Un dels tipus de soci.
    TipusSoci,
    Import,
    Data,
    Text,
}

impl Camp {
    /// Llegeix els camps d'un esquema. Torna un error si n'hi ha cap que les
    /// portes encara no saben demanar: així no queda amagat.
    pub(crate) fn de_l_esquema(esquema: &Value) -> Result<Vec<Self>, String> {
        let obligatoris: Vec<&str> = esquema["required"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(Value::as_str)
            .collect();
        esquema["properties"]
            .as_object()
            .into_iter()
            .flatten()
            .map(|(nom, e)| {
                // El tipus d'una dada opcional és una llista: el seu i «null».
                let tipus = match &e["type"] {
                    Value::Array(tipus) => tipus
                        .iter()
                        .filter_map(Value::as_str)
                        .find(|t| *t != "null"),
                    tipus => tipus.as_str(),
                };
                let tipus = match (tipus, e["format"].as_str()) {
                    (Some("integer"), Some("any-obert")) => TipusCamp::AnyObert,
                    (Some("integer"), Some("soci")) => TipusCamp::Soci,
                    (Some("integer"), _) => TipusCamp::Enter,
                    (Some("string"), Some("import")) => TipusCamp::Import,
                    (Some("string"), Some("date")) => TipusCamp::Data,
                    (Some("string"), Some("tipus-soci")) => TipusCamp::TipusSoci,
                    (Some("string"), None) => TipusCamp::Text,
                    _ => {
                        return Err(format!(
                            "el camp «{nom}» és d'un tipus que no se sap demanar"
                        ));
                    }
                };
                let titol = e["title"]
                    .as_str()
                    .ok_or_else(|| format!("el camp «{nom}» no té títol"))?;
                Ok(Self {
                    nom: nom.clone(),
                    titol: titol.to_owned(),
                    descripcio: e["description"].as_str().unwrap_or_default().to_owned(),
                    obligatori: obligatoris.contains(&nom.as_str()),
                    es_pot_buidar: e["x-es-pot-buidar"] == true,
                    personal: e["x-personal"] == true,
                    tipus,
                })
            })
            .collect()
    }

    /// Converteix el que s'ha escrit a la CLI o a un formulari en l'entrada
    /// d'una operació.
    pub fn entrada<'a>(
        camps: &[Self],
        mut text_de: impl FnMut(&str) -> Option<&'a str>,
    ) -> Result<Value, Error> {
        let mut entrada = Map::new();
        for camp in camps {
            let Some(text) = text_de(&camp.nom)
                .map(str::trim)
                .filter(|t| camp.es_pot_buidar || !t.is_empty())
            else {
                continue;
            };
            let valor = match camp.tipus {
                TipusCamp::Enter | TipusCamp::AnyObert | TipusCamp::Soci => {
                    let n: i64 = text
                        .parse()
                        .map_err(|_| camp.mal_escrit("ha de ser un nombre enter"))?;
                    Value::from(n)
                }
                _ => Value::from(text),
            };
            entrada.insert(camp.nom.clone(), valor);
        }
        Ok(Value::Object(entrada))
    }

    /// Mira si un valor està ben escrit, i si no, diu quin camp és.
    pub(crate) fn comprova(&self, valor: &Value) -> Result<(), Error> {
        let Some(text) = valor.as_str() else {
            return Ok(());
        };
        if text.is_empty() && self.es_pot_buidar {
            return Ok(());
        }
        let resultat = match self.tipus {
            TipusCamp::Import => text.parse::<Import>().map(drop),
            TipusCamp::Data => text.parse::<Data>().map(drop),
            TipusCamp::TipusSoci => text.parse::<TipusSoci>().map(drop),
            _ => Ok(()),
        };
        resultat.map_err(|e| self.mal_escrit(e))
    }

    fn mal_escrit(&self, com: impl Display) -> Error {
        Error::MalEscrit {
            nom: self.nom.clone(),
            titol: self.titol.clone(),
            com: com.to_string(),
        }
    }
}

/// Converteix el text d'un camp, i si no pot, diu quin camp és.
pub(crate) fn llegeix<T: FromStr<Err = MalEscrita>>(
    (nom, titol): (&str, &str),
    text: &str,
) -> Result<T, Error> {
    text.parse().map_err(|e: MalEscrita| Error::MalEscrit {
        nom: nom.to_owned(),
        titol: titol.to_owned(),
        com: e.to_string(),
    })
}
