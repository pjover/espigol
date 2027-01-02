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
    pub tipus: TipusCamp,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TipusCamp {
    Enter,
    /// Un dels anys que ja són oberts.
    AnyObert,
    Import,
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
                let tipus = match (e["type"].as_str(), e["format"].as_str()) {
                    (Some("integer"), Some("any-obert")) => TipusCamp::AnyObert,
                    (Some("integer"), _) => TipusCamp::Enter,
                    (Some("string"), Some("import")) => TipusCamp::Import,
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
                    tipus,
                })
            })
            .collect()
    }

    /// Converteix el que s'ha escrit a la CLI o a un formulari en l'entrada
    /// d'una operació. Un text buit és com no haver-hi posat res.
    pub fn entrada<'a>(
        camps: &[Self],
        mut text_de: impl FnMut(&str) -> Option<&'a str>,
    ) -> Result<Value, Error> {
        let mut entrada = Map::new();
        for camp in camps {
            let Some(text) = text_de(&camp.nom).map(str::trim).filter(|t| !t.is_empty()) else {
                continue;
            };
            let valor = match camp.tipus {
                TipusCamp::Enter | TipusCamp::AnyObert => {
                    let n: i64 = text.parse().map_err(|_| Error::NoEsEnter {
                        nom: camp.nom.clone(),
                        titol: camp.titol.clone(),
                        text: text.to_owned(),
                    })?;
                    Value::from(n)
                }
                TipusCamp::Import | TipusCamp::Text => Value::from(text),
            };
            entrada.insert(camp.nom.clone(), valor);
        }
        Ok(Value::Object(entrada))
    }
}
