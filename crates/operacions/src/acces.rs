//! Saber qui és algú. Es fa abans del catàleg i fora d'ell: el que hi ha al
//! catàleg també ho poden demanar els agents.

use std::sync::Arc;

use espigol_domini::{Correu, IdentificadorWhatsApp, Rol, Soci, Telefon, TipusSoci};
use serde_json::json;
use sha2::{Digest, Sha256};

use crate::soci::{NomCamp, WHATSAPP, si_o_no};
use crate::{
    Anotacio, Atzar, Codi, Error, MagatzemAcces, Missatger, Passi, Porta, Qui, Rellotge,
    TransaccioAcces, Valor,
};

/// El nom i el títol amb què surten al registre: no són al catàleg.
pub(crate) const FES_ENLLAC: NomCamp = ("acces.enllac", "Fer un enllaç d'emergència");
pub(crate) const COMPROVA_WHATSAPP: NomCamp = ("acces.whatsapp", "Comprovar el WhatsApp");

const MINUT: i64 = 60;
const HORA: i64 = 60 * MINUT;
const DURA_CODI: i64 = 10 * MINUT;
const DURA_ENLLAC: i64 = 15 * MINUT;
/// 7 dies.
pub(crate) const DURA_SESSIO: i64 = 7 * 24 * HORA;
const INTENTS: u32 = 5;
const CODIS_PER_HORA: usize = 3;

const NO_L_ENTEN: &str =
    "Soc el programa de la cooperativa i no t'he entès. Per entrar a la web, escriu: entrar";
const NO_POT_ENTRAR: &str =
    "Amb aquest telèfon no es pot entrar. Si creus que és un error, parla amb la cooperativa.";
const SENSE_TELEFON: &str =
    "El teu número està amagat. Per al primer cop, mostra'l al WhatsApp i torna a escriure: entrar";
const CODI_ENVIAT: &str =
    "T'hem enviat un codi al correu. Escriu-lo aquí. Si no t'arriba, mira el correu brossa.";
const SENSE_CORREU: &str = "Ens falta el teu correu. Parla amb la cooperativa.";
const CORREU_FALLAT: &str =
    "Ara no podem enviar el correu. D'aquí a una estona, torna a escriure: entrar";
const CODI_EQUIVOCAT: &str = "Aquest codi no és correcte. Torna'l a escriure.";
const CODI_NO_VAL: &str = "Aquest codi ja no val. Per tenir-ne un de nou, escriu: entrar";
const MASSA_CODIS: &str = "Has demanat massa codis. D'aquí a una hora, torna a escriure: entrar";
const ENLLAC: &str = "Pitja aquí per entrar. Només serveix una vegada, i has d'entrar abans de 15 minuts. No l'enviïs a ningú.";

/// El que es diu a tothom mentre es repassa una còpia recuperada.
pub const TANCAT: &str = "Espígol està tancat mentre es repassen les dades";

pub struct Acces {
    magatzem: Arc<dyn MagatzemAcces>,
    rellotge: Arc<dyn Rellotge>,
    atzar: Arc<dyn Atzar>,
    /// On és la web, sense la barra del final.
    adreca: String,
}

/// Qui hi ha darrere una sessió.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Identitat {
    Ningu,
    /// Ha entrat, però primer ha de repassar les seves dades.
    FaltaConfirmar(Qui),
    Dins(Qui),
}

/// Un enllaç per entrar. Qui el té pot entrar: per això no es pot escriure amb
/// `{:?}`.
pub struct Enllac {
    pub adreca: String,
    /// De qui és.
    pub alies: String,
}

/// El que queda per fer quan ja s'ha desat el que ha escrit algú.
enum Resposta {
    Text(String),
    EnviaCodi {
        id: i64,
        codi: String,
        correu: Correu,
    },
}

impl From<&str> for Resposta {
    fn from(text: &str) -> Self {
        Self::Text(text.to_owned())
    }
}

/// El que es desa d'un secret. Permet comprovar-lo, però no tornar-lo a saber.
pub(crate) fn empremta(secret: &str) -> String {
    hexadecimal(&Sha256::digest(secret.as_bytes()))
}

fn hexadecimal(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// El que s'ha escrit, sense majúscules, espais, cometes ni punt final.
fn net(text: &str) -> String {
    text.chars()
        .filter(|c| !c.is_whitespace() && !"\"'`«»“”‘’*".contains(*c))
        .collect::<String>()
        .trim_end_matches('.')
        .to_lowercase()
}

fn cerca(t: &mut dyn TransaccioAcces, numero: u32) -> Result<Option<Soci>, Error> {
    Ok(t.socis()?.into_iter().find(|s| s.numero == numero))
}

/// Un soci, si ara mateix pot entrar.
fn pot_entrar(t: &mut dyn TransaccioAcces, numero: u32) -> Result<Option<Soci>, Error> {
    Ok(cerca(t, numero)?.filter(Soci::pot_entrar))
}

fn qui_es(soci: &Soci) -> Qui {
    Qui::Persona {
        soci: soci.numero,
        alies: soci.alies.text().to_owned(),
        productor: soci.tipus == TipusSoci::Productor,
        rols: soci.rols.iter().copied().collect(),
    }
}

impl Acces {
    pub fn nou(
        magatzem: Arc<dyn MagatzemAcces>,
        rellotge: Arc<dyn Rellotge>,
        atzar: Arc<dyn Atzar>,
        adreca: &str,
    ) -> Self {
        Self {
            magatzem,
            rellotge,
            atzar,
            adreca: adreca.trim_end_matches('/').to_owned(),
        }
    }

    /// On és la web, sense la barra final.
    pub fn adreca(&self) -> &str {
        &self.adreca
    }

    /// Si la web va per HTTPS.
    pub fn es_https(&self) -> bool {
        self.adreca.starts_with("https://")
    }

    /// Quants segons dura una sessió.
    pub fn dura_sessio(&self) -> i64 {
        DURA_SESSIO
    }

    fn secret(&self) -> Result<String, Error> {
        let mut bytes = [0; 32];
        self.atzar.omple(&mut bytes)?;
        Ok(hexadecimal(&bytes))
    }

    fn sis_xifres(&self) -> Result<String, Error> {
        let mut bytes = [0; 8];
        self.atzar.omple(&mut bytes)?;
        Ok(format!("{:06}", u64::from_le_bytes(bytes) % 1_000_000))
    }

    /// Si no hi pot entrar ningú: les dades surten d'una còpia recuperada, i
    /// encara s'han de repassar.
    pub fn tancat(&self) -> Result<bool, Error> {
        let mut tancat = false;
        self.magatzem.transaccio_acces(false, &mut |t| {
            tancat = t.recuperada()?.is_some();
            Ok(())
        })?;
        Ok(tancat)
    }

    /// Contesta un missatge de WhatsApp. El telèfon pot no venir, si qui
    /// escriu el té amagat.
    pub fn rep_missatge(
        &self,
        missatger: &dyn Missatger,
        de: &IdentificadorWhatsApp,
        telefon: Option<&Telefon>,
        text: &str,
    ) -> Result<Vec<String>, Error> {
        if self.tancat()? {
            return Ok(vec![format!("{TANCAT}.")]);
        }
        let text = net(text);
        let es_codi = text.len() == 6 && text.bytes().all(|b| b.is_ascii_digit());
        if text != "entrar" && !es_codi {
            return Ok(vec![NO_L_ENTEN.to_owned()]);
        }
        let mut resposta = None;
        self.magatzem.transaccio_acces(true, &mut |t| {
            resposta = Some(if es_codi {
                self.rep_codi(t, de, &text)?
            } else {
                self.demana_entrar(t, de, telefon)?
            });
            Ok(())
        })?;
        let text = match resposta {
            Some(Resposta::Text(text)) => text,
            Some(Resposta::EnviaCodi { id, codi, correu }) => {
                let cos = format!(
                    "El teu codi per entrar a Espígol és {codi}. Val 10 minuts.\n\nEscriu-lo només al WhatsApp d'Espígol. No el diguis a cap persona, ni que sigui de la cooperativa.\n"
                );
                match missatger.envia_correu(&correu, "El teu codi d'Espígol", &cos) {
                    Ok(()) => CODI_ENVIAT.to_owned(),
                    Err(_) => {
                        // Si no ha sortit, no ha de comptar per al límit.
                        self.magatzem
                            .transaccio_acces(true, &mut |t| t.esborra_codi(id))?;
                        CORREU_FALLAT.to_owned()
                    }
                }
            }
            None => return Err(Error::Intern("el xat no ha contestat res".into())),
        };
        Ok(vec![text])
    }

    fn demana_entrar(
        &self,
        t: &mut dyn TransaccioAcces,
        de: &IdentificadorWhatsApp,
        telefon: Option<&Telefon>,
    ) -> Result<Resposta, Error> {
        let socis = t.socis()?;
        if let Some(soci) = socis.iter().find(|s| s.whatsapp.as_ref() == Some(de)) {
            return if soci.pot_entrar() {
                self.contesta_enllac(t, soci)
            } else {
                Ok(NO_POT_ENTRAR.into())
            };
        }
        let Some(telefon) = telefon else {
            return Ok(SENSE_TELEFON.into());
        };
        let Some(soci) = socis
            .iter()
            .find(|s| s.mobil.as_ref() == Some(telefon) && s.pot_entrar())
        else {
            return Ok(NO_POT_ENTRAR.into());
        };
        let Some(correu) = soci.correu.clone() else {
            return Ok(SENSE_CORREU.into());
        };
        let ara = self.rellotge.ara();
        let codis = t.codis(de)?;
        if codis.iter().filter(|c| c.fet > ara - HORA).count() >= CODIS_PER_HORA {
            return Ok(MASSA_CODIS.into());
        }
        for mut vell in codis.into_iter().filter(|c| !c.anullat) {
            vell.anullat = true;
            t.desa_codi(&vell)?;
        }
        let codi = self.sis_xifres()?;
        let id = t.crea_codi(&Codi {
            id: 0,
            empremta: empremta(&codi),
            de: de.clone(),
            soci: soci.numero,
            fet: ara,
            caduca: ara + DURA_CODI,
            errors: 0,
            anullat: false,
        })?;
        Ok(Resposta::EnviaCodi { id, codi, correu })
    }

    /// Un codi equivocat és un resultat i no un error: si fos un error, es
    /// desfaria el compte d'intents.
    fn rep_codi(
        &self,
        t: &mut dyn TransaccioAcces,
        de: &IdentificadorWhatsApp,
        text: &str,
    ) -> Result<Resposta, Error> {
        let ara = self.rellotge.ara();
        let viu = |c: &Codi| !c.anullat && c.caduca > ara && c.errors < INTENTS;
        let Some(mut codi) = t.codis(de)?.into_iter().rfind(viu) else {
            return Ok(CODI_NO_VAL.into());
        };
        if codi.empremta != empremta(text) {
            codi.errors += 1;
            t.desa_codi(&codi)?;
            return Ok(if viu(&codi) {
                CODI_EQUIVOCAT.into()
            } else {
                CODI_NO_VAL.into()
            });
        }
        let Some(soci) = pot_entrar(t, codi.soci)? else {
            codi.anullat = true;
            t.desa_codi(&codi)?;
            return Ok(NO_POT_ENTRAR.into());
        };
        // També esborra aquest codi, i treu qui hi hagués entrat abans.
        t.desfes_whatsapp(soci.numero)?;
        t.enllaca_whatsapp(soci.numero, de)?;
        let valors = if soci.whatsapp.is_some() {
            Vec::new()
        } else {
            vec![Valor {
                camp: WHATSAPP.0.to_owned(),
                abans: Some(si_o_no(false).to_owned()),
                ara: Some(si_o_no(true).to_owned()),
                personal: false,
            }]
        };
        let qui = qui_es(&soci);
        self.anota(t, &qui, Porta::WhatsApp, COMPROVA_WHATSAPP.0, &soci, valors)?;
        self.contesta_enllac(t, &soci)
    }

    fn anota(
        &self,
        t: &mut dyn TransaccioAcces,
        qui: &Qui,
        porta: Porta,
        operacio: &'static str,
        soci: &Soci,
        valors: Vec<Valor>,
    ) -> Result<(), Error> {
        t.anota(&Anotacio {
            quan: self.rellotge.ara(),
            qui: qui.nom().to_owned(),
            qui_soci: qui.soci(),
            porta: porta.nom(),
            operacio,
            soci: Some((soci.numero, soci.alies.text().to_owned())),
            entrada: json!({}),
            valors,
        })
    }

    fn contesta_enllac(&self, t: &mut dyn TransaccioAcces, soci: &Soci) -> Result<Resposta, Error> {
        let enllac = self.fes_enllac(t, soci)?;
        Ok(Resposta::Text(format!("{ENLLAC}\n{}", enllac.adreca)))
    }

    /// Fa un enllaç nou, i gasta els que el soci ja tenia.
    fn fes_enllac(&self, t: &mut dyn TransaccioAcces, soci: &Soci) -> Result<Enllac, Error> {
        let secret = self.secret()?;
        t.gasta_enllacos(soci.numero)?;
        t.crea_enllac(&Passi {
            empremta: empremta(&secret),
            soci: soci.numero,
            caduca: self.rellotge.ara() + DURA_ENLLAC,
        })?;
        Ok(Enllac {
            adreca: format!("{}/entra/{secret}", self.adreca),
            alies: soci.alies.text().to_owned(),
        })
    }

    /// De qui és un enllaç que encara val. No el gasta.
    pub fn obre_enllac(&self, secret: &str) -> Result<Option<String>, Error> {
        let mut alies = None;
        self.magatzem.transaccio_acces(false, &mut |t| {
            alies = self
                .soci_de_l_enllac(t, secret)?
                .map(|s| s.alies.text().to_owned());
            Ok(())
        })?;
        Ok(alies)
    }

    fn soci_de_l_enllac(
        &self,
        t: &mut dyn TransaccioAcces,
        secret: &str,
    ) -> Result<Option<Soci>, Error> {
        let ara = self.rellotge.ara();
        match t.enllac(&empremta(secret))? {
            Some(enllac) if enllac.caduca > ara => pot_entrar(t, enllac.soci),
            _ => Ok(None),
        }
    }

    /// Gasta l'enllaç i torna el secret d'una sessió nova. Si l'enllaç no val,
    /// no torna res.
    pub fn entra(&self, secret: &str) -> Result<Option<String>, Error> {
        let mut sessio = None;
        self.magatzem.transaccio_acces(true, &mut |t| {
            let Some(soci) = self.soci_de_l_enllac(t, secret)? else {
                return Ok(());
            };
            let ara = self.rellotge.ara();
            t.gasta_enllacos(soci.numero)?;
            t.neteja(ara - HORA)?;
            let nova = self.secret()?;
            t.crea_sessio(&Passi {
                empremta: empremta(&nova),
                soci: soci.numero,
                caduca: ara + DURA_SESSIO,
            })?;
            sessio = Some(nova);
            Ok(())
        })?;
        Ok(sessio)
    }

    /// Gasta un enllaç sense entrar, perquè ha arribat a qui no tocava. Diu si
    /// encara valia.
    pub fn rebutja(&self, secret: &str) -> Result<bool, Error> {
        let mut valia = false;
        self.magatzem.transaccio_acces(true, &mut |t| {
            if let Some(soci) = self.soci_de_l_enllac(t, secret)? {
                t.gasta_enllacos(soci.numero)?;
                valia = true;
            }
            Ok(())
        })?;
        Ok(valia)
    }

    /// Qui hi ha darrere una sessió. Mira la fitxa cada vegada: una baixa o un
    /// rol que es lleva valen de seguida.
    pub fn qui_es(&self, sessio: &str) -> Result<Identitat, Error> {
        let mut identitat = Identitat::Ningu;
        self.magatzem.transaccio_acces(false, &mut |t| {
            let viva = t
                .sessio(&empremta(sessio))?
                .filter(|s| s.caduca > self.rellotge.ara());
            let Some(viva) = viva else {
                return Ok(());
            };
            if let Some(soci) = pot_entrar(t, viva.soci)? {
                identitat = if soci.confirmat.is_some() {
                    Identitat::Dins(qui_es(&soci))
                } else {
                    Identitat::FaltaConfirmar(qui_es(&soci))
                };
            }
            Ok(())
        })?;
        Ok(identitat)
    }

    pub fn surt(&self, sessio: &str) -> Result<(), Error> {
        self.magatzem
            .transaccio_acces(true, &mut |t| t.esborra_sessio(&empremta(sessio)))
    }

    /// La porta d'emergència: un enllaç per a un soci quan el WhatsApp no va.
    /// Només l'ha de cridar la terminal.
    pub fn enllac_emergencia(&self, qui: &Qui, soci: u32) -> Result<Enllac, Error> {
        qui.es_algu()?;
        let es_admin =
            matches!(qui, Qui::Persona { rols, .. } if rols.contains(&Rol::Administrador));
        if !es_admin {
            return Err(Error::SensePermis(
                "només l'administrador pot fer un enllaç d'emergència".into(),
            ));
        }
        let mut enllac = None;
        self.magatzem.transaccio_acces(true, &mut |t| {
            let soci = cerca(t, soci)?.ok_or_else(|| {
                Error::NoTrobat(format!("no hi ha cap soci amb el número {soci}"))
            })?;
            if !soci.pot_entrar() {
                return Err(Error::Regla(format!(
                    "el soci {} ({}) no pot entrar: o està de baixa, o no és productor ni té cap rol",
                    soci.numero,
                    soci.alies.text()
                )));
            }
            self.anota(t, qui, Porta::Cli, FES_ENLLAC.0, &soci, Vec::new())?;
            enllac = Some(self.fes_enllac(t, &soci)?);
            Ok(())
        })?;
        enllac.ok_or_else(|| Error::Intern("no s'ha fet cap enllaç".into()))
    }

    /// Qui és la persona que s'ha escrit a la terminal: el número d'un soci, o
    /// el seu àlies. Qui té la terminal ja ho pot tocar tot, i per això sempre
    /// fa d'administrador.
    ///
    /// Si encara no hi ha cap soci, o si no s'ha dit ningú, torna
    /// `Qui::Terminal`, que només pot fer la primera fitxa.
    pub fn persona_de_terminal(&self, text: Option<&str>) -> Result<Qui, Error> {
        let mut socis = Vec::new();
        self.magatzem.transaccio_acces(false, &mut |t| {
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
        let mut qui = qui_es(&soci);
        if let Qui::Persona { rols, .. } = &mut qui
            && !rols.contains(&Rol::Administrador)
        {
            rols.push(Rol::Administrador);
        }
        Ok(qui)
    }
}
