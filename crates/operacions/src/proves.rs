//! Adaptadors en memòria, per provar sense disc ni hora de veres.

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

use espigol_domini::Any;

use crate::{Anotacio, Cataleg, Error, Magatzem, Qui, Rellotge, Rol, Transaccio};

#[derive(Clone, Default)]
struct Dades {
    anys: BTreeMap<u16, Any>,
    registre: Vec<Anotacio>,
}

#[derive(Default)]
pub struct MagatzemEnMemoria(Mutex<Dades>);

impl MagatzemEnMemoria {
    pub fn registre(&self) -> Vec<Anotacio> {
        self.0.lock().unwrap().registre.clone()
    }
}

impl Magatzem for MagatzemEnMemoria {
    fn transaccio(
        &self,
        desa: bool,
        feina: &mut dyn FnMut(&mut dyn Transaccio) -> Result<(), Error>,
    ) -> Result<(), Error> {
        let mut dades = self.0.lock().unwrap();
        let mut copia = dades.clone();
        feina(&mut copia)?;
        if desa {
            *dades = copia;
        }
        Ok(())
    }
}

impl Transaccio for Dades {
    fn anys(&mut self) -> Result<Vec<u16>, Error> {
        Ok(self.anys.keys().rev().copied().collect())
    }

    fn carrega_any(&mut self, numero: u16) -> Result<Option<Any>, Error> {
        Ok(self.anys.get(&numero).cloned())
    }

    fn crea_any(&mut self, any: &Any) -> Result<(), Error> {
        self.anys.insert(any.numero(), any.clone());
        Ok(())
    }

    fn anota(&mut self, anotacio: &Anotacio) -> Result<(), Error> {
        self.registre.push(anotacio.clone());
        Ok(())
    }
}

pub struct RellotgeFix(pub i64);

impl Rellotge for RellotgeFix {
    fn ara(&self) -> i64 {
        self.0
    }
}

pub fn cataleg() -> (Cataleg, Arc<MagatzemEnMemoria>) {
    let magatzem = Arc::new(MagatzemEnMemoria::default());
    (
        Cataleg::nou(magatzem.clone(), Arc::new(RellotgeFix(1_000))),
        magatzem,
    )
}

pub fn persona(nom: &str, rol: Rol) -> Qui {
    Qui::Persona {
        nom: nom.to_owned(),
        rols: vec![rol],
    }
}
