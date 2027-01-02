use std::borrow::Cow;

use espigol_domini::{Any, Import, Limits, Rol};
use schemars::{JsonSchema, Schema, SchemaGenerator, json_schema};
use serde::{Deserialize, Serialize};

use crate::cataleg::{Apunt, Apunta, Operacio};
use crate::soci::NomCamp;
use crate::{Context, Error, Informe, Permis, Transaccio, Valor};

/// Com es descriu un import a l'esquema. El domini no sap res d'esquemes.
struct EsquemaImport;

impl JsonSchema for EsquemaImport {
    fn schema_name() -> Cow<'static, str> {
        "Import".into()
    }

    fn inline_schema() -> bool {
        true
    }

    fn json_schema(_: &mut SchemaGenerator) -> Schema {
        json_schema!({
            "type": "string",
            "format": "import",
            "pattern": r"^-?\d{1,12}([.,]\d{1,2})?$",
        })
    }
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(crate) struct EntradaObre {
    /// L'any de l'exercici, amb quatre xifres
    #[schemars(title = "Any")]
    any: u16,
    /// Límit de l'ajut per a despesa corrent, en euros
    #[schemars(with = "EsquemaImport", title = "Despesa corrent")]
    corrent: Import,
    /// Límit de l'ajut per a inversió, en euros
    #[schemars(with = "EsquemaImport", title = "Inversió")]
    inversio: Import,
}

pub(crate) const ANY: NomCamp = ("any", "Any");
pub(crate) const CORRENT: NomCamp = ("corrent", "Despesa corrent");
pub(crate) const INVERSIO: NomCamp = ("inversio", "Inversió");

pub(crate) struct Obre;

impl Operacio for Obre {
    type Entrada = EntradaObre;
    type Sortida = Any;

    const NOM: &'static str = "any.obre";
    const TITOL: &'static str = "Obrir un any";
    const DESCRIPCIO: &'static str = "Obre un exercici nou amb els seus límits.";
    const PERMIS: Permis = Permis::Nomes(&[Rol::Administrador]);
    const ESCRIU: bool = true;
    const PER_A_AGENTS: bool = true;
    const APUNTA: Option<Apunta<Any>> = Some(|entrada, any| Apunt {
        soci: None,
        entrada: entrada.clone(),
        valors: [
            (ANY, any.numero().to_string()),
            (CORRENT, any.limits().corrent.to_string()),
            (INVERSIO, any.limits().inversio.to_string()),
        ]
        .map(|((camp, _), ara)| Valor {
            camp: camp.to_owned(),
            abans: None,
            ara: Some(ara),
            personal: false,
        })
        .into(),
    });

    fn executa(_: &Context, t: &mut dyn Transaccio, e: EntradaObre) -> Result<Any, Error> {
        let limits = Limits {
            corrent: e.corrent,
            inversio: e.inversio,
        };
        let any = Any::obre(e.any, limits).map_err(|e| Error::Regla(e.to_string()))?;
        if t.carrega_any(any.numero())?.is_some() {
            return Err(Error::Regla(format!(
                "l'any {} ja està obert",
                any.numero()
            )));
        }
        t.crea_any(&any)?;
        Ok(any)
    }

    fn informe(any: &Any) -> Informe {
        informe(any)
    }
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(crate) struct EntradaMostra {
    /// L'any de l'exercici, amb quatre xifres
    #[schemars(title = "Any", extend("format" = "any-obert"))]
    any: u16,
}

pub(crate) struct Mostra;

impl Operacio for Mostra {
    type Entrada = EntradaMostra;
    type Sortida = Any;

    const NOM: &'static str = "any.mostra";
    const TITOL: &'static str = "Mostrar un any";
    const DESCRIPCIO: &'static str = "Mostra un exercici i els seus límits.";
    const PERMIS: Permis = Permis::Tothom;
    const ESCRIU: bool = false;
    const PER_A_AGENTS: bool = true;

    fn executa(_: &Context, t: &mut dyn Transaccio, e: EntradaMostra) -> Result<Any, Error> {
        t.carrega_any(e.any)?
            .ok_or_else(|| Error::NoTrobat(format!("l'any {} no està obert", e.any)))
    }

    fn informe(any: &Any) -> Informe {
        informe(any)
    }
}

fn informe(any: &Any) -> Informe {
    Informe::nou(format!("Any {}", any.numero()))
        .fila("Límit de despesa corrent", any.limits().corrent)
        .fila("Límit d'inversió", any.limits().inversio)
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(crate) struct EntradaLlista {}

#[derive(Serialize)]
pub(crate) struct AnysOberts {
    anys: Vec<u16>,
}

pub(crate) struct Llista;

impl Operacio for Llista {
    type Entrada = EntradaLlista;
    type Sortida = AnysOberts;

    const NOM: &'static str = "any.llista";
    const TITOL: &'static str = "Llistar els anys";
    const DESCRIPCIO: &'static str = "Diu quins exercicis hi ha oberts, del més nou al més vell.";
    const PERMIS: Permis = Permis::Tothom;
    const ESCRIU: bool = false;
    const PER_A_AGENTS: bool = true;

    fn executa(_: &Context, t: &mut dyn Transaccio, _: EntradaLlista) -> Result<AnysOberts, Error> {
        Ok(AnysOberts { anys: t.anys()? })
    }

    fn informe(oberts: &AnysOberts) -> Informe {
        oberts
            .anys
            .iter()
            .fold(Informe::nou("Anys oberts"), |informe, any| {
                informe
                    .fila("Any", any)
                    .amb_detall(Mostra::NOM, vec![("any", any.to_string())])
            })
    }
}
