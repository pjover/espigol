use std::fmt;

use serde::{Deserialize, Serialize};

use crate::Import;

/// Un exercici, amb tot el que li pertany.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Any {
    numero: u16,
    limits: Limits,
}

/// El màxim que es pot demanar d'ajut en un any, per classe de despesa.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Limits {
    pub corrent: Import,
    pub inversio: Import,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AnyDolent {
    ForaDeRang(u16),
    LimitNegatiu(&'static str),
}

impl fmt::Display for AnyDolent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ForaDeRang(n) => write!(
                f,
                "l'any {n} no val: ha de ser entre {} i {}",
                Any::PRIMER,
                Any::DARRER
            ),
            Self::LimitNegatiu(quin) => write!(f, "el límit de {quin} no pot ser negatiu"),
        }
    }
}

impl std::error::Error for AnyDolent {}

impl Any {
    /// El primer any que es portarà de la v1.
    pub const PRIMER: u16 = 2025;
    /// Els codis de previsió només duen dues xifres de l'any.
    pub const DARRER: u16 = 2099;

    pub fn obre(numero: u16, limits: Limits) -> Result<Self, AnyDolent> {
        let any = Self { numero, limits };
        any.comprova()?;
        Ok(any)
    }

    /// Les regles que ha de complir sempre, també quan es llegeix d'un fitxer.
    pub fn comprova(&self) -> Result<(), AnyDolent> {
        if !(Self::PRIMER..=Self::DARRER).contains(&self.numero) {
            return Err(AnyDolent::ForaDeRang(self.numero));
        }
        if self.limits.corrent.es_negatiu() {
            return Err(AnyDolent::LimitNegatiu("despesa corrent"));
        }
        if self.limits.inversio.es_negatiu() {
            return Err(AnyDolent::LimitNegatiu("inversió"));
        }
        Ok(())
    }

    pub fn numero(&self) -> u16 {
        self.numero
    }

    pub fn limits(&self) -> &Limits {
        &self.limits
    }
}

#[cfg(test)]
mod proves {
    use super::*;
    use proptest::prelude::*;

    proptest! {
        #[test]
        fn nomes_s_obre_un_any_coherent(
            numero in 1900u16..2200,
            corrent in -100_000i64..100_000,
            inversio in -100_000i64..100_000,
        ) {
            let limits = Limits {
                corrent: Import::de_centims(corrent),
                inversio: Import::de_centims(inversio),
            };
            let coherent = (2025..=2099).contains(&numero) && corrent >= 0 && inversio >= 0;
            prop_assert_eq!(Any::obre(numero, limits).is_ok(), coherent);
        }
    }
}
