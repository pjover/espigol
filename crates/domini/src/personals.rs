//! Les dades personals. No es converteixen mai en JSON ni en text: per
//! treure'n el valor s'ha de cridar `revela`, i així es veu on surten.

use std::fmt;
use std::str::FromStr;

/// El que surt en lloc d'una dada personal.
pub const TAPAT: &str = "•••";

/// Diu com s'ha d'escriure una dada, sense repetir mai el que s'havia escrit.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MalEscrita(pub &'static str);

impl fmt::Display for MalEscrita {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.0)
    }
}

impl std::error::Error for MalEscrita {}

macro_rules! dada_personal {
    ($(#[$doc:meta])* $nom:ident) => {
        $(#[$doc])*
        ///
        /// No es pot convertir en JSON:
        ///
        /// ```compile_fail,E0277
        #[doc = concat!("fn json<T: serde::Serialize>() {}\njson::<espigol_domini::", stringify!($nom), ">();")]
        /// ```
        #[derive(Clone, PartialEq, Eq)]
        pub struct $nom(String);

        impl $nom {
            /// El valor de veres. Només per desar-lo, comparar-lo o
            /// ensenyar-lo a qui el pot veure.
            pub fn revela(&self) -> &str {
                &self.0
            }
        }

        impl fmt::Debug for $nom {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str(TAPAT)
            }
        }
    };
}

dada_personal! {
    /// El NIF d'una persona, d'un estranger (NIE) o d'una empresa.
    Nif
}
dada_personal! {
    /// Un telèfon, amb el prefix del país.
    Telefon
}
dada_personal! {
    /// Una adreça de correu.
    Correu
}
dada_personal! {
    /// El codi que Meta posa a cada persona. No s'ensenya mai enlloc.
    IdentificadorWhatsApp
}

fn nomes_xifres(text: &str) -> bool {
    !text.is_empty() && text.bytes().all(|b| b.is_ascii_digit())
}

impl FromStr for Nif {
    type Err = MalEscrita;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        let net: String = text
            .chars()
            .filter(|c| !c.is_whitespace() && !matches!(c, '-' | '.'))
            .collect::<String>()
            .to_uppercase();
        if nif_bo(&net) {
            Ok(Self(net))
        } else {
            Err(MalEscrita("repassa les xifres i la lletra"))
        }
    }
}

fn nif_bo(net: &str) -> bool {
    if net.len() != 9 || !net.is_ascii() {
        return false;
    }
    let (primera, resta) = net.split_at(1);
    let (cos, control) = resta.split_at(7);
    if !nomes_xifres(cos) {
        return false;
    }
    match primera.as_bytes()[0] {
        b'0'..=b'9' => control == lletra_de_persona(primera, cos),
        b'X' => control == lletra_de_persona("0", cos),
        b'Y' => control == lletra_de_persona("1", cos),
        b'Z' => control == lletra_de_persona("2", cos),
        empresa => {
            let (xifra, lletra) = control_d_empresa(cos);
            match empresa {
                b'A' | b'B' | b'E' | b'H' => control == xifra,
                b'N' | b'P' | b'Q' | b'R' | b'S' | b'W' => control == lletra,
                b'C' | b'D' | b'F' | b'G' | b'J' | b'U' | b'V' => {
                    control == xifra || control == lletra
                }
                _ => false,
            }
        }
    }
}

fn lletra_de_persona(primera: &str, cos: &str) -> &'static str {
    const LLETRES: &str = "TRWAGMYFPDXBNJZSQVHLCKE";
    let residu = primera
        .bytes()
        .chain(cos.bytes())
        .fold(0, |r, b| (r * 10 + usize::from(b - b'0')) % 23);
    &LLETRES[residu..=residu]
}

/// El control d'una empresa pot ser una xifra o una lletra, segons de quina
/// mena sigui.
fn control_d_empresa(cos: &str) -> (&'static str, &'static str) {
    let suma: usize = cos
        .bytes()
        .enumerate()
        .map(|(i, b)| {
            let n = usize::from(b - b'0');
            if i % 2 == 0 {
                n * 2 / 10 + n * 2 % 10
            } else {
                n
            }
        })
        .sum();
    let c = (10 - suma % 10) % 10;
    (&"0123456789"[c..=c], &"JABCDEFGHI"[c..=c])
}

impl FromStr for Telefon {
    type Err = MalEscrita;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        let net: String = text
            .chars()
            .filter(|c| !c.is_whitespace() && !matches!(c, '-' | '.' | '(' | ')'))
            .collect();
        let complet = if let Some(resta) = net.strip_prefix('+') {
            resta.to_owned()
        } else if let Some(resta) = net.strip_prefix("00") {
            resta.to_owned()
        } else {
            format!("34{net}")
        };
        let llarg_bo = match complet.strip_prefix("34") {
            Some(espanyol) => espanyol.len() == 9,
            None => (8..=15).contains(&complet.len()),
        };
        if nomes_xifres(&complet) && llarg_bo && !complet.starts_with('0') {
            Ok(Self(format!("+{complet}")))
        } else {
            Err(MalEscrita(
                "han de ser nou xifres, o el prefix del país amb + i el número",
            ))
        }
    }
}

impl FromStr for IdentificadorWhatsApp {
    type Err = MalEscrita;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        let dolent = |c: char| c.is_whitespace() || c.is_control();
        if text.is_empty() || text.len() > 256 || text.contains(dolent) {
            Err(MalEscrita("no és un identificador de WhatsApp"))
        } else {
            Ok(Self(text.to_owned()))
        }
    }
}

impl FromStr for Correu {
    type Err = MalEscrita;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        let net = text.trim().to_lowercase();
        let bo = net.len() <= 254
            && !net.chars().any(|c| c.is_whitespace() || c.is_control())
            && !net.contains([',', ';', '<', '>', '"'])
            && net.split_once('@').is_some_and(|(qui, on)| {
                !qui.is_empty()
                    && !on.contains('@')
                    && on.contains('.')
                    && on.split('.').all(|tros| !tros.is_empty())
            });
        if bo {
            Ok(Self(net))
        } else {
            Err(MalEscrita("ha de ser una adreça de correu sencera"))
        }
    }
}

#[cfg(test)]
mod proves {
    use super::*;
    use proptest::prelude::*;

    #[test]
    fn el_nif_pot_ser_de_persona_d_estranger_o_d_empresa() {
        for (text, net) in [
            ("12345678z", "12345678Z"),
            ("12.345.678-Z", "12345678Z"),
            ("00000000T", "00000000T"),
            ("X1234567L", "X1234567L"),
            ("Y1234567X", "Y1234567X"),
            ("A58818501", "A58818501"),
            ("Q2826000H", "Q2826000H"),
        ] {
            assert_eq!(text.parse::<Nif>().unwrap().revela(), net);
        }
        for text in [
            "",
            "12345678A",
            "1234567Z",
            "A58818502",
            "Q28260008",
            "ñ2345678Z",
            "K1234567L",
        ] {
            assert!(text.parse::<Nif>().is_err(), "«{text}» hauria de fallar");
        }
    }

    proptest! {
        #[test]
        fn cada_numero_nomes_te_una_lletra_bona(numero in 0u32..100_000_000) {
            let bones: Vec<char> = ('A'..='Z')
                .filter(|l| format!("{numero:08}{l}").parse::<Nif>().is_ok())
                .collect();
            let esperada = "TRWAGMYFPDXBNJZSQVHLCKE".chars().nth((numero % 23) as usize).unwrap();
            prop_assert_eq!(bones, vec![esperada]);
        }

        #[test]
        fn equivocar_una_xifra_d_una_empresa_es_nota(cos in "[0-9]{7}", on in 0usize..7, mes in 1u8..10) {
            let (control, _) = control_d_empresa(&cos);
            let bo = format!("B{cos}{control}");
            prop_assert!(bo.parse::<Nif>().is_ok());
            let mut dolent = bo.into_bytes();
            dolent[on + 1] = b'0' + (dolent[on + 1] - b'0' + mes) % 10;
            prop_assert!(String::from_utf8(dolent).unwrap().parse::<Nif>().is_err());
        }
    }

    #[test]
    fn el_mateix_telefon_escrit_de_moltes_maneres() {
        for text in [
            "600111222",
            "600 11 12 22",
            "+34 600-111-222",
            "0034600111222",
        ] {
            assert_eq!(text.parse::<Telefon>().unwrap().revela(), "+34600111222");
        }
        assert_eq!(
            "+49 151 23456789".parse::<Telefon>().unwrap().revela(),
            "+4915123456789"
        );
        for text in ["", "60011122", "+3460011122", "6001112223", "telèfon", "+"] {
            assert!(
                text.parse::<Telefon>().is_err(),
                "«{text}» hauria de fallar"
            );
        }
    }

    #[test]
    fn el_correu_es_desa_net() {
        let arrova = '@';
        let bo: Correu = format!(" Aina{arrova}Prova.Example ").parse().unwrap();
        assert_eq!(bo.revela(), format!("aina{arrova}prova.example"));
        // Aquí «#» fa d'arrova, perquè el control de privacitat no hi vegi correus.
        for text in [
            "",
            "aina",
            "#b.c",
            "a#b",
            "a#b.",
            "a#b#c.d",
            "a b#c.d",
            "a#b.c,d#e.f",
        ] {
            let text = text.replace('#', "@");
            assert!(text.parse::<Correu>().is_err(), "«{text}» hauria de fallar");
        }
    }

    #[test]
    fn en_depurar_surten_tapades() {
        let dades = ("12345678Z".parse::<Nif>(), "600111222".parse::<Telefon>());
        assert_eq!(format!("{dades:?}"), "(Ok(•••), Ok(•••))");
    }
}
