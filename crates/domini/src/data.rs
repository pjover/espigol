use std::fmt;
use std::str::FromStr;

use time::{Date, Month, OffsetDateTime};

use crate::MalEscrita;

/// Un dia. S'escriu i es desa `AAAA-MM-DD`, i es llegeix `15/03/2027`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Data(Date);

impl Data {
    /// El dia, en hora universal, d'un moment comptat en segons des de l'1 de
    /// gener de 1970.
    pub fn de_segons(segons: i64) -> Self {
        let moment = OffsetDateTime::from_unix_timestamp(segons);
        Self(moment.unwrap_or(OffsetDateTime::UNIX_EPOCH).date())
    }

    pub fn iso(self) -> String {
        let (any, mes, dia) = self.0.to_calendar_date();
        format!("{any:04}-{:02}-{dia:02}", u8::from(mes))
    }
}

impl FromStr for Data {
    type Err = MalEscrita;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        let llegeix = || {
            let text = text.trim();
            let forma_bona = text.len() == 10
                && text.bytes().enumerate().all(|(i, b)| match i {
                    4 | 7 => b == b'-',
                    _ => b.is_ascii_digit(),
                });
            if !forma_bona {
                return None;
            }
            let any = text[..4].parse().ok().filter(|any| *any >= 1900)?;
            let mes = Month::try_from(text[5..7].parse::<u8>().ok()?).ok()?;
            Date::from_calendar_date(any, mes, text[8..].parse().ok()?).ok()
        };
        llegeix()
            .map(Self)
            .ok_or(MalEscrita("ha de ser una data com 2027-03-15"))
    }
}

impl fmt::Display for Data {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (any, mes, dia) = self.0.to_calendar_date();
        write!(f, "{dia:02}/{:02}/{any:04}", u8::from(mes))
    }
}

#[cfg(test)]
mod proves {
    use super::*;

    #[test]
    fn es_llegeix_i_s_escriu() {
        let data: Data = "2028-02-29".parse().unwrap();
        assert_eq!(
            (data.iso(), data.to_string()),
            ("2028-02-29".into(), "29/02/2028".into())
        );
        for text in [
            "",
            "2027-02-29",
            "2027-13-01",
            "15/03/2027",
            "2027-3-15",
            "0027-03-15",
            "2027-03-1é",
        ] {
            assert!(text.parse::<Data>().is_err(), "«{text}» hauria de fallar");
        }
    }
}
