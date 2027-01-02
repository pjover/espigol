use std::fmt;
use std::str::FromStr;

use rust_decimal::Decimal;
use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// Una quantitat d'euros, amb cèntims exactes.
///
/// Als fitxers i a les peticions s'escriu sempre com a text («1234.56»). Un
/// nombre JSON no s'accepta, perquè podria haver passat per coma flotant.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Import(Decimal);

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ImportDolent(String);

impl fmt::Display for ImportDolent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "«{}» no és un import. Escriu-lo sense separar els milers i amb dos decimals com a màxim, com 1234,56",
            self.0
        )
    }
}

impl std::error::Error for ImportDolent {}

impl Import {
    /// Un límit de xifres folgat que evita qualsevol desbordament en sumar.
    const MAX_XIFRES: usize = 12;

    pub fn de_centims(centims: i64) -> Self {
        Self(Decimal::new(centims, 2))
    }

    pub fn es_negatiu(self) -> bool {
        self < Self::de_centims(0)
    }
}

impl FromStr for Import {
    type Err = ImportDolent;

    /// Accepta la coma o el punt com a separador dels decimals. Els milers no
    /// se separen: «1.234» es rebutja, perquè no se sap què vol dir.
    fn from_str(text: &str) -> Result<Self, Self::Err> {
        let dolent = || ImportDolent(text.to_owned());
        let net = text.trim();
        let (negatiu, xifres) = match net.strip_prefix('-') {
            Some(resta) => (true, resta),
            None => (false, net),
        };
        let (euros, decimals) = match xifres.split_once([',', '.']) {
            Some((euros, decimals)) if matches!(decimals.len(), 1 | 2) => (euros, decimals),
            Some(_) => return Err(dolent()),
            None => (xifres, ""),
        };
        let nomes_xifres = |s: &str| s.bytes().all(|b| b.is_ascii_digit());
        if euros.is_empty()
            || euros.len() > Self::MAX_XIFRES
            || !nomes_xifres(euros)
            || !nomes_xifres(decimals)
        {
            return Err(dolent());
        }
        let centims: i64 = format!("{euros}{decimals:0<2}")
            .parse()
            .map_err(|_| dolent())?;
        Ok(Self::de_centims(if negatiu { -centims } else { centims }))
    }
}

/// Com es llegeix a Mallorca: «1.234,56 €».
impl fmt::Display for Import {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let text = format!("{:.2}", self.0.abs());
        let (euros, decimals) = text.split_once('.').unwrap_or((&text, "00"));
        if self.es_negatiu() {
            f.write_str("-")?;
        }
        for (i, xifra) in euros.chars().enumerate() {
            if i > 0 && (euros.len() - i).is_multiple_of(3) {
                f.write_str(".")?;
            }
            write!(f, "{xifra}")?;
        }
        write!(f, ",{decimals} €")
    }
}

impl Serialize for Import {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        s.collect_str(&format_args!("{:.2}", self.0))
    }
}

impl<'de> Deserialize<'de> for Import {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        String::deserialize(d)?
            .parse()
            .map_err(serde::de::Error::custom)
    }
}

#[cfg(test)]
mod proves {
    use super::*;
    use proptest::prelude::*;

    #[test]
    fn es_llegeix_i_s_escriu() {
        for (text, esperat) in [
            ("1234,56", "1.234,56 €"),
            ("1234.5", "1.234,50 €"),
            ("0,10", "0,10 €"),
            ("-1000000", "-1.000.000,00 €"),
            ("999", "999,00 €"),
        ] {
            assert_eq!(text.parse::<Import>().unwrap().to_string(), esperat);
        }
    }

    #[test]
    fn rebutja_el_que_no_es_clar() {
        for text in [
            "",
            "-",
            "1.234",
            "1.234,56",
            "1,",
            ",5",
            "12,345",
            "1e3",
            "deu",
            "--1",
            "+1",
            "1234567890123",
        ] {
            assert!(text.parse::<Import>().is_err(), "«{text}» hauria de fallar");
        }
    }

    #[test]
    fn un_nombre_json_no_es_un_import() {
        assert!(serde_json::from_str::<Import>("0.1").is_err());
        assert!(serde_json::from_str::<Import>("10").is_err());
    }

    proptest! {
        #[test]
        fn desar_i_llegir_no_perd_cap_centim(centims in -99_999_999_999_999i64..=99_999_999_999_999) {
            let import = Import::de_centims(centims);
            let json = serde_json::to_string(&import).unwrap();
            prop_assert_eq!(serde_json::from_str::<Import>(&json).unwrap(), import);
        }
    }
}
