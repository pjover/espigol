//! Saber qui és algú. Es fa abans del catàleg i fora d'ell: el que hi ha al
//! catàleg també ho poden demanar els agents.

use std::sync::Arc;

use espigol_domini::{Rol, TipusSoci};

use crate::{Error, Magatzem, Qui};

pub struct Acces {
    magatzem: Arc<dyn Magatzem>,
}

impl Acces {
    pub fn nou(magatzem: Arc<dyn Magatzem>) -> Self {
        Self { magatzem }
    }

    /// Qui és la persona que s'ha escrit a la terminal: el número d'un soci, o
    /// el seu àlies. Qui té la terminal ja ho pot tocar tot, i per això sempre
    /// fa d'administrador.
    ///
    /// Si encara no hi ha cap soci, o si no s'ha dit ningú, torna
    /// `Qui::Terminal`, que només pot fer la primera fitxa.
    pub fn persona_de_terminal(&self, text: Option<&str>) -> Result<Qui, Error> {
        let mut socis = Vec::new();
        self.magatzem.transaccio(false, &mut |t| {
            socis = t.socis()?;
            Ok(())
        })?;
        let Some(text) = text.map(str::trim).filter(|t| !t.is_empty()) else {
            return Ok(Qui::Terminal);
        };
        if socis.is_empty() {
            return Ok(Qui::Terminal);
        }
        let es_numero = text.bytes().all(|b| b.is_ascii_digit());
        let soci = socis
            .into_iter()
            .find(|s| {
                if es_numero {
                    text.parse() == Ok(s.numero)
                } else {
                    s.alies.clau() == text.to_lowercase()
                }
            })
            .ok_or_else(|| {
                Error::NoTrobat(
                    "no hi ha cap soci amb el número o l'àlies que has posat a --persona".into(),
                )
            })?;
        let mut rols = soci.rols;
        rols.insert(Rol::Administrador);
        Ok(Qui::Persona {
            soci: soci.numero,
            alies: soci.alies.text().to_owned(),
            productor: soci.tipus == TipusSoci::Productor,
            rols: rols.into_iter().collect(),
        })
    }
}
