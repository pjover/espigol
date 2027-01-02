//! Adaptadors en memòria, per provar sense disc ni hora de veres.

use std::collections::BTreeMap;
use std::sync::atomic::{AtomicBool, AtomicI64, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};

use espigol_domini::{Any, Correu, IdentificadorWhatsApp, Rol, Soci, TipusSoci};

use crate::acces::empremta;
use crate::{
    Acces, Anotacio, Atzar, Cataleg, Codi, Copia, Error, Linia, Magatzem, MagatzemAcces, Missatger,
    Passi, Qui, Registre, Rellotge, Transaccio, TransaccioAcces,
};

#[derive(Clone, Default)]
struct Dades {
    anys: BTreeMap<u16, Any>,
    socis: BTreeMap<u32, Soci>,
    registre: Vec<Anotacio>,
    codis: Vec<Codi>,
    darrer_codi: i64,
    enllacos: Vec<Passi>,
    sessions: Vec<Passi>,
    copies: BTreeMap<i64, Copia>,
    recuperada: Option<i64>,
}

#[derive(Default)]
pub struct MagatzemEnMemoria(Mutex<Dades>);

impl MagatzemEnMemoria {
    pub fn registre(&self) -> Vec<Anotacio> {
        self.0.lock().unwrap().registre.clone()
    }

    /// Posa una fitxa i una sessió seva, sense que quedi apuntat. Torna el
    /// secret de la sessió.
    pub fn posa_sessio(&self, soci: Soci) -> String {
        let secret = format!("sessio-{}", soci.numero);
        let mut dades = self.0.lock().unwrap();
        dades.sessions.push(Passi {
            empremta: empremta(&secret),
            soci: soci.numero,
            caduca: i64::MAX,
        });
        dades.socis.insert(soci.numero, soci);
        secret
    }

    /// Com si les dades sortissin d'una còpia que encara no s'ha repassat.
    pub fn posa_recuperada(&self, copia_de: i64) {
        self.0.lock().unwrap().recuperada = Some(copia_de);
    }

    pub fn posa_copia(&self, copia: Copia) {
        self.0.lock().unwrap().copies.insert(copia.quan, copia);
    }

    /// Quants codis, enllaços i sessions hi ha.
    pub fn entrades(&self) -> [usize; 3] {
        let d = self.0.lock().unwrap();
        [d.codis.len(), d.enllacos.len(), d.sessions.len()]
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

impl MagatzemAcces for MagatzemEnMemoria {
    fn transaccio_acces(
        &self,
        desa: bool,
        feina: &mut dyn FnMut(&mut dyn TransaccioAcces) -> Result<(), Error>,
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

impl Registre for Dades {
    fn socis(&mut self) -> Result<Vec<Soci>, Error> {
        Ok(self.socis.values().cloned().collect())
    }

    fn desfes_whatsapp(&mut self, soci: u32) -> Result<(), Error> {
        if let Some(s) = self.socis.get_mut(&soci) {
            s.whatsapp = None;
            s.confirmat = None;
        }
        self.codis.retain(|c| c.soci != soci);
        self.enllacos.retain(|e| e.soci != soci);
        self.sessions.retain(|s| s.soci != soci);
        Ok(())
    }

    fn anota(&mut self, anotacio: &Anotacio) -> Result<(), Error> {
        self.registre.push(anotacio.clone());
        Ok(())
    }

    fn recuperada(&mut self) -> Result<Option<i64>, Error> {
        Ok(self.recuperada)
    }
}

impl TransaccioAcces for Dades {
    fn enllaca_whatsapp(&mut self, soci: u32, de: &IdentificadorWhatsApp) -> Result<(), Error> {
        self.socis.get_mut(&soci).unwrap().whatsapp = Some(de.clone());
        Ok(())
    }

    fn codis(&mut self, de: &IdentificadorWhatsApp) -> Result<Vec<Codi>, Error> {
        Ok(self.codis.iter().filter(|c| c.de == *de).cloned().collect())
    }

    fn crea_codi(&mut self, codi: &Codi) -> Result<i64, Error> {
        self.darrer_codi += 1;
        let id = self.darrer_codi;
        self.codis.push(Codi { id, ..codi.clone() });
        Ok(id)
    }

    fn desa_codi(&mut self, codi: &Codi) -> Result<(), Error> {
        *self.codis.iter_mut().find(|c| c.id == codi.id).unwrap() = codi.clone();
        Ok(())
    }

    fn esborra_codi(&mut self, id: i64) -> Result<(), Error> {
        self.codis.retain(|c| c.id != id);
        Ok(())
    }

    fn crea_enllac(&mut self, enllac: &Passi) -> Result<(), Error> {
        self.enllacos.push(enllac.clone());
        Ok(())
    }

    fn enllac(&mut self, empremta: &str) -> Result<Option<Passi>, Error> {
        Ok(self
            .enllacos
            .iter()
            .find(|e| e.empremta == empremta)
            .cloned())
    }

    fn gasta_enllacos(&mut self, soci: u32) -> Result<(), Error> {
        self.enllacos.retain(|e| e.soci != soci);
        Ok(())
    }

    fn crea_sessio(&mut self, sessio: &Passi) -> Result<(), Error> {
        self.sessions.push(sessio.clone());
        Ok(())
    }

    fn sessio(&mut self, empremta: &str) -> Result<Option<Passi>, Error> {
        Ok(self
            .sessions
            .iter()
            .find(|s| s.empremta == empremta)
            .cloned())
    }

    fn esborra_sessio(&mut self, empremta: &str) -> Result<(), Error> {
        self.sessions.retain(|s| s.empremta != empremta);
        Ok(())
    }

    fn neteja(&mut self, abans: i64) -> Result<(), Error> {
        self.codis.retain(|c| c.caduca >= abans);
        self.enllacos.retain(|e| e.caduca >= abans);
        self.sessions.retain(|s| s.caduca >= abans);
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

    fn crea_soci(&mut self, soci: &Soci) -> Result<(), Error> {
        self.desa_soci(soci)
    }

    fn desa_soci(&mut self, soci: &Soci) -> Result<(), Error> {
        let mut nou = soci.clone();
        if let Some(vell) = self.socis.get(&soci.numero) {
            nou.whatsapp = vell.whatsapp.clone();
            nou.confirmat = vell.confirmat;
        }
        self.socis.insert(nou.numero, nou);
        Ok(())
    }

    fn confirma_dades(&mut self, soci: u32, quan: i64) -> Result<(), Error> {
        self.socis.get_mut(&soci).unwrap().confirmat = Some(quan);
        Ok(())
    }

    fn darrers_canvis(
        &mut self,
        operacio: &str,
        camp: &str,
        des_de: i64,
    ) -> Result<BTreeMap<u32, i64>, Error> {
        Ok(self
            .registre
            .iter()
            .filter(|a| a.operacio == operacio && a.quan >= des_de)
            .filter(|a| {
                let camps = a.entrada["camps"].as_array();
                camps.into_iter().flatten().any(|c| c == camp)
            })
            .filter_map(|a| a.soci.as_ref().map(|(numero, _)| (*numero, a.quan)))
            .collect())
    }

    fn linies(
        &mut self,
        soci: Option<u32>,
        abans_de: Option<i64>,
        quantes: usize,
    ) -> Result<Vec<Linia>, Error> {
        let linies = self.registre.iter().enumerate().rev();
        Ok(linies
            .map(|(i, a)| Linia {
                id: i as i64 + 1,
                quan: a.quan,
                qui: a.qui.clone(),
                porta: a.porta.to_owned(),
                operacio: a.operacio.to_owned(),
                soci: a.soci.clone(),
                amb_valors: true,
                valors: a.valors.clone(),
            })
            .filter(|l| abans_de.is_none_or(|id| l.id < id))
            .filter(|l| soci.is_none_or(|n| l.soci.as_ref().is_some_and(|(s, _)| *s == n)))
            .take(quantes)
            .collect())
    }

    fn copies(&mut self) -> Result<Vec<Copia>, Error> {
        Ok(self.copies.values().cloned().collect())
    }

    fn desa_copia(&mut self, copia: &Copia) -> Result<(), Error> {
        self.copies.insert(copia.quan, copia.clone());
        Ok(())
    }

    fn treu_recuperada(&mut self) -> Result<(), Error> {
        self.recuperada = None;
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
        soci: 1,
        alies: nom.to_owned(),
        productor: false,
        rols: vec![rol],
    }
}

/// Un soci productor sense cap rol.
pub fn productor(nom: &str) -> Qui {
    Qui::Persona {
        soci: 2,
        alies: nom.to_owned(),
        productor: true,
        rols: Vec::new(),
    }
}

/// Un rellotge que només avança quan se li diu.
pub struct RellotgeDeProva(AtomicI64);

impl RellotgeDeProva {
    pub fn avanca(&self, segons: i64) {
        self.0.fetch_add(segons, Ordering::Relaxed);
    }
}

impl Rellotge for RellotgeDeProva {
    fn ara(&self) -> i64 {
        self.0.load(Ordering::Relaxed)
    }
}

/// Un atzar que no ho és: cada vegada dona el número següent.
#[derive(Default)]
pub struct AtzarDeProva(AtomicU64);

impl Atzar for AtzarDeProva {
    fn omple(&self, bytes: &mut [u8]) -> Result<(), Error> {
        let n = self.0.fetch_add(1, Ordering::Relaxed) + 1;
        bytes[..8].copy_from_slice(&n.to_le_bytes());
        Ok(())
    }
}

/// Un missatger que es queda els correus. Pot fallar si se li demana.
#[derive(Default)]
pub struct MissatgerDeProva {
    /// A qui s'ha enviat cada correu, i què hi deia.
    pub correus: Mutex<Vec<(String, String)>>,
    pub falla: AtomicBool,
}

impl Missatger for MissatgerDeProva {
    fn envia_correu(&self, a: &Correu, _: &str, text: &str) -> Result<(), Error> {
        if self.falla.load(Ordering::Relaxed) {
            return Err(Error::Intern("el correu no va".into()));
        }
        let mut correus = self.correus.lock().unwrap();
        correus.push((a.revela().to_owned(), text.to_owned()));
        Ok(())
    }
}

/// Tot el que fa falta per provar l'entrada, amb un sol magatzem i una sola
/// hora.
pub struct Entrada {
    pub cataleg: Arc<Cataleg>,
    pub acces: Arc<Acces>,
    pub magatzem: Arc<MagatzemEnMemoria>,
    pub rellotge: Arc<RellotgeDeProva>,
    pub missatger: MissatgerDeProva,
}

pub fn entrada() -> Entrada {
    let magatzem = Arc::new(MagatzemEnMemoria::default());
    let rellotge = Arc::new(RellotgeDeProva(AtomicI64::new(1_800_000_000)));
    Entrada {
        cataleg: Arc::new(Cataleg::nou(magatzem.clone(), rellotge.clone())),
        acces: Arc::new(Acces::nou(
            magatzem.clone(),
            rellotge.clone(),
            Arc::new(AtzarDeProva::default()),
            "http://127.0.0.1:8127/",
        )),
        magatzem,
        rellotge,
        missatger: MissatgerDeProva::default(),
    }
}

/// Un soci inventat que ja ha confirmat les seves dades.
pub fn soci(numero: u32, alies: &str, tipus: TipusSoci, rols: &[Rol]) -> Soci {
    Soci {
        numero,
        versio: 1,
        nom: alies.to_owned(),
        llinatges: "Inventat".to_owned(),
        alies: alies.parse().unwrap(),
        nif: None,
        mobil: None,
        correu: None,
        tipus,
        alta: "2020-01-31".parse().unwrap(),
        aportacio: None,
        baixa: None,
        rols: rols.iter().copied().collect(),
        whatsapp: None,
        confirmat: Some(0),
    }
}
