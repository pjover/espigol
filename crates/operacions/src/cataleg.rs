use std::sync::Arc;

use schemars::JsonSchema;
use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::Value;

use crate::{
    Anotacio, Camp, Error, Informe, Magatzem, Permis, Porta, Qui, Rellotge, Transaccio, any,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    /// Ho fa tot menys desar.
    Simula,
    Desa,
}

/// Una operació, amb els tipus del que demana i del que torna.
pub(crate) trait Operacio {
    type Entrada: DeserializeOwned + JsonSchema;
    type Sortida: Serialize;

    /// Grup i acció, separats per un punt: `any.obre`.
    const NOM: &'static str;
    const TITOL: &'static str;
    const DESCRIPCIO: &'static str;
    const PERMIS: Permis;
    /// Si canvia dades. Les que només consulten no s'apunten al registre.
    const ESCRIU: bool;
    /// Si crea o canvia imports. Un agent només les pot simular.
    const CANVI_DE_DOBLERS: bool;

    fn executa(t: &mut dyn Transaccio, entrada: Self::Entrada) -> Result<Self::Sortida, Error>;
    fn informe(sortida: &Self::Sortida) -> Informe;
}

#[derive(Clone, Debug, PartialEq)]
pub struct Resposta {
    /// El resultat per a programes.
    pub dades: Value,
    /// El mateix resultat, per a persones.
    pub informe: Informe,
    /// Si s'ha desat cap canvi.
    pub desat: bool,
}

type Executa = fn(&mut dyn Transaccio, Value) -> Result<(Value, Informe), Error>;

/// El que les portes saben d'una operació.
#[derive(Clone, Debug)]
pub struct Definicio {
    pub nom: &'static str,
    pub titol: &'static str,
    pub descripcio: &'static str,
    pub permis: Permis,
    pub escriu: bool,
    pub canvi_de_doblers: bool,
    /// Esquema JSON del que demana.
    pub esquema: Value,
    pub camps: Vec<Camp>,
    executa: Executa,
}

impl Definicio {
    fn de<O: Operacio>() -> Self {
        let esquema = schemars::schema_for!(O::Entrada).to_value();
        let camps = Camp::de_l_esquema(&esquema)
            .unwrap_or_else(|e| panic!("l'operació {} està mal definida: {e}", O::NOM));
        Self {
            nom: O::NOM,
            titol: O::TITOL,
            descripcio: O::DESCRIPCIO,
            permis: O::PERMIS,
            escriu: O::ESCRIU,
            canvi_de_doblers: O::CANVI_DE_DOBLERS,
            esquema,
            camps,
            executa: |t, entrada| {
                let entrada = serde_json::from_value(entrada)
                    .map_err(|e| Error::DadesIncorrectes(format!("dades incorrectes: {e}")))?;
                let sortida = O::executa(t, entrada)?;
                let dades =
                    serde_json::to_value(&sortida).map_err(|e| Error::Intern(e.to_string()))?;
                Ok((dades, O::informe(&sortida)))
            },
        }
    }

    /// Diu en català què hi falta o què hi sobra, abans de llegir-ho.
    fn comprova_camps(&self, entrada: &Value) -> Result<(), Error> {
        let Some(valors) = entrada.as_object() else {
            return Err(Error::DadesIncorrectes(
                "l'entrada ha de ser un objecte".into(),
            ));
        };
        if let Some(camp) = self
            .camps
            .iter()
            .find(|c| c.obligatori && !valors.contains_key(&c.nom))
        {
            return Err(Error::FaltaCamp {
                nom: camp.nom.clone(),
                titol: camp.titol.clone(),
            });
        }
        if let Some(nom) = valors
            .keys()
            .find(|n| !self.camps.iter().any(|c| c.nom == **n))
        {
            return Err(Error::DadesIncorrectes(format!(
                "no hi ha cap dada que es digui «{nom}»"
            )));
        }
        Ok(())
    }
}

/// La llista de totes les operacions, i l'única manera d'executar-les.
pub struct Cataleg {
    definicions: Vec<Definicio>,
    magatzem: Arc<dyn Magatzem>,
    rellotge: Arc<dyn Rellotge>,
}

impl Cataleg {
    pub fn nou(magatzem: Arc<dyn Magatzem>, rellotge: Arc<dyn Rellotge>) -> Self {
        Self {
            definicions: Self::totes(),
            magatzem,
            rellotge,
        }
    }

    /// Cada operació nova s'ha d'afegir aquí.
    pub fn totes() -> Vec<Definicio> {
        vec![
            Definicio::de::<any::Obre>(),
            Definicio::de::<any::Mostra>(),
            Definicio::de::<any::Llista>(),
        ]
    }

    pub fn definicions(&self) -> &[Definicio] {
        &self.definicions
    }

    pub fn definicio(&self, nom: &str) -> Result<&Definicio, Error> {
        self.definicions
            .iter()
            .find(|d| d.nom == nom)
            .ok_or_else(|| Error::OperacioDesconeguda(nom.to_owned()))
    }

    pub fn executa(
        &self,
        qui: &Qui,
        porta: Porta,
        nom: &str,
        entrada: Value,
        mode: Mode,
    ) -> Result<Resposta, Error> {
        let definicio = self.definicio(nom)?;
        if !definicio.permis.deixa(qui) {
            return Err(Error::SensePermis(format!(
                "{} no té permís per fer «{}»",
                qui.nom(),
                definicio.titol
            )));
        }
        let desa = definicio.escriu && mode == Mode::Desa;
        if desa && definicio.canvi_de_doblers && *qui == Qui::Agent {
            return Err(Error::SensePermis(
                "un agent no pot desar canvis de doblers: només els pot simular".into(),
            ));
        }
        definicio.comprova_camps(&entrada)?;

        let mut resultat = None;
        self.magatzem.transaccio(desa, &mut |t| {
            resultat = Some((definicio.executa)(t, entrada.clone())?);
            if desa {
                t.anota(&Anotacio {
                    quan: self.rellotge.ara(),
                    qui: qui.nom().to_owned(),
                    porta: porta.nom(),
                    operacio: definicio.nom,
                    entrada: entrada.clone(),
                })?;
            }
            Ok(())
        })?;
        let (dades, informe) = resultat
            .ok_or_else(|| Error::Intern("el magatzem no ha executat l'operació".into()))?;
        Ok(Resposta {
            dades,
            informe,
            desat: desa,
        })
    }
}
