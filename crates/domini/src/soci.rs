use std::collections::BTreeSet;
use std::str::FromStr;

use crate::{Correu, Data, IdentificadorWhatsApp, Import, MalEscrita, Nif, Telefon};

/// Què pot fer algú. Una persona en pot tenir més d'un, o cap.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Rol {
    Comu,
    Tresorer,
    Administrador,
}

impl Rol {
    pub const TOTS: [Self; 3] = [Self::Comu, Self::Tresorer, Self::Administrador];

    /// Com es desa i com s'escriu a la terminal.
    pub fn codi(self) -> &'static str {
        match self {
            Self::Comu => "comu",
            Self::Tresorer => "tresorer",
            Self::Administrador => "administrador",
        }
    }

    pub fn titol(self) -> &'static str {
        match self {
            Self::Comu => "Comú",
            Self::Tresorer => "Tresorer",
            Self::Administrador => "Administrador",
        }
    }

    /// Una llista separada per comes. Buida vol dir cap.
    pub fn llista(text: &str) -> Result<BTreeSet<Self>, MalEscrita> {
        text.split(',')
            .map(str::trim)
            .filter(|tros| !tros.is_empty())
            .map(str::parse)
            .collect()
    }
}

impl FromStr for Rol {
    type Err = MalEscrita;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        let net = text.trim().to_lowercase();
        Self::TOTS
            .into_iter()
            .find(|r| r.codi() == net || r.titol().to_lowercase() == net)
            .ok_or(MalEscrita(
                "els rols són comu, tresorer i administrador, separats per comes",
            ))
    }
}

/// Quina mena de soci és. No és cap rol.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TipusSoci {
    Productor,
    Patrocinador,
    Collaborador,
}

impl TipusSoci {
    pub const TOTS: [Self; 3] = [Self::Productor, Self::Patrocinador, Self::Collaborador];

    pub fn codi(self) -> &'static str {
        match self {
            Self::Productor => "productor",
            Self::Patrocinador => "patrocinador",
            Self::Collaborador => "collaborador",
        }
    }

    pub fn titol(self) -> &'static str {
        match self {
            Self::Productor => "Productor",
            Self::Patrocinador => "Patrocinador",
            Self::Collaborador => "Col·laborador",
        }
    }
}

impl FromStr for TipusSoci {
    type Err = MalEscrita;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        let net = text.trim().to_lowercase();
        Self::TOTS
            .into_iter()
            .find(|t| t.codi() == net || t.titol().to_lowercase() == net)
            .ok_or(MalEscrita(
                "ha de ser productor, patrocinador o collaborador",
            ))
    }
}

/// El nom curt amb què es coneix un soci.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Alies(String);

impl Alies {
    pub fn text(&self) -> &str {
        &self.0
    }

    /// Dos àlies amb la mateixa clau són el mateix: no compten les majúscules.
    pub fn clau(&self) -> String {
        self.0.to_lowercase()
    }
}

impl FromStr for Alies {
    type Err = MalEscrita;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        let net = text.trim();
        if net.is_empty() || net.chars().any(char::is_control) {
            Err(MalEscrita("no pot quedar en blanc"))
        } else if net.bytes().all(|b| b.is_ascii_digit()) {
            Err(MalEscrita(
                "no pot ser només xifres, perquè es confondria amb el número de soci",
            ))
        } else {
            Ok(Self(net.to_owned()))
        }
    }
}

/// La fitxa d'un soci.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Soci {
    /// El posa el programa, i no canvia mai.
    pub numero: u32,
    /// Puja cada vegada que es desa.
    pub versio: u32,
    pub nom: String,
    pub llinatges: String,
    pub alies: Alies,
    pub nif: Option<Nif>,
    pub mobil: Option<Telefon>,
    pub correu: Option<Correu>,
    pub tipus: TipusSoci,
    pub alta: Data,
    pub aportacio: Option<Import>,
    /// Si hi és, el soci està de baixa, encara que la data sigui futura.
    pub baixa: Option<Data>,
    pub rols: BTreeSet<Rol>,
    /// El WhatsApp que s'ha comprovat que és seu.
    pub whatsapp: Option<IdentificadorWhatsApp>,
    /// Quan va confirmar les seves dades, en segons des de l'1 de gener de
    /// 1970.
    pub confirmat: Option<i64>,
}

impl Soci {
    /// Si pot entrar al programa.
    pub fn pot_entrar(&self) -> bool {
        self.baixa.is_none() && (self.tipus == TipusSoci::Productor || !self.rols.is_empty())
    }
}

#[cfg(test)]
mod proves {
    use super::*;

    #[test]
    fn els_rols_s_escriuen_separats_per_comes() {
        let rols = Rol::llista(" Comú, administrador,").unwrap();
        assert_eq!(rols, BTreeSet::from([Rol::Comu, Rol::Administrador]));
        assert!(Rol::llista("").unwrap().is_empty());
        assert!(Rol::llista("comu, rei").is_err());
    }

    #[test]
    fn un_alies_no_es_pot_confondre_amb_un_numero() {
        assert!("7".parse::<Alies>().is_err() && "  ".parse::<Alies>().is_err());
        let (a, b): (Alies, Alies) = ("Àngela".parse().unwrap(), "àngela".parse().unwrap());
        assert_eq!(a.clau(), b.clau());
        assert_ne!(a.clau(), "Angela".parse::<Alies>().unwrap().clau());
    }
}
