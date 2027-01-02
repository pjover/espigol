//! Les còpies de seguretat, vistes des de dins: quines s'han fet, si s'han
//! assajat i què s'ha d'avisar. Fer-les i obrir-les és feina d'un adaptador.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::json;

use crate::acces::empremta;
use crate::cataleg::{Apunt, Apunta, Operacio};
use crate::registre::hora_de_les_illes;
use crate::soci::{ADMINISTRADOR, MOBIL, NomCamp, ROLS, titols_de_rols};
use crate::{
    Anotacio, Atzar, Cataleg, Context, Copia, Error, Informe, Mode, Permis, Porta, Qui, Resposta,
    Seccio, Transaccio,
};

const HORA: i64 = 60 * 60;
const DIA: i64 = 24 * HORA;
/// Amb una còpia cada dia, 36 hores vol dir que n'ha fallat una.
const MASSA_VELLA: i64 = 36 * HORA;
/// Si en tres dies no en surt cap, una màquina rompuda faria perdre massa feina.
const MASSA_A_DINS: i64 = 72 * HORA;
/// 6 mesos.
const DURA_ASSAIG: i64 = 183 * DIA;

/// Sense la I ni la O, que escrites es confonen amb un 1 i un 0.
const LLETRES: &[u8] = b"ABCDEFGHJKLMNPQRSTUVWXYZ";

/// No és al catàleg, però surt al registre.
pub(crate) const REPASSA: NomCamp = ("copia.repassa", "Repassar una còpia recuperada");

/// Un codi de sis lletres per a l'assaig. Només surt dins la còpia tancada: qui
/// el sap, és que l'ha oberta.
pub fn codi_d_assaig(atzar: &dyn Atzar) -> Result<String, Error> {
    let mut bytes = [0; 8];
    atzar.omple(&mut bytes)?;
    let mut n = u64::from_le_bytes(bytes);
    let quantes = LLETRES.len() as u64;
    Ok((0..6)
        .map(|_| {
            let lletra = LLETRES[(n % quantes) as usize];
            n /= quantes;
            char::from(lletra)
        })
        .collect())
}

/// El que se'n desa d'un codi o d'una clau que tanca.
pub fn empremta_de(text: &str) -> String {
    empremta(text)
}

/// Si hi ha menys socis o anys que en qualsevol còpia. No s'esborren mai: vol
/// dir que alguna cosa ha anat malament.
pub fn falten_dades(copies: &[Copia], socis: usize, anys: usize) -> bool {
    copies.iter().any(|c| c.socis > socis || c.anys > anys)
}

/// Quan es va assajar per darrer cop una còpia tancada amb aquesta clau.
pub fn darrer_assaig(copies: &[Copia], clau: &str) -> Option<i64> {
    let amb_la_clau = copies.iter().filter(|c| c.clau == clau);
    amb_la_clau.filter_map(|c| c.assajada).max()
}

/// De quan és la còpia més nova que és fora de la màquina.
fn darrera_que_ha_sortit(copies: &[Copia]) -> Option<i64> {
    let sortides = copies.iter().filter(|c| c.sortida.is_some());
    sortides.map(|c| c.quan).max()
}

fn en_dies(segons: i64) -> String {
    match segons / DIA {
        1 => "1 dia".to_owned(),
        n => format!("{n} dies"),
    }
}

fn avisos(copies: &[Copia], socis: usize, anys: usize, ara: i64) -> Vec<String> {
    let Some(darrera) = copies.iter().max_by_key(|c| c.quan) else {
        return vec!["Encara no s'ha fet cap còpia de seguretat.".into()];
    };
    let mut avisos = Vec::new();
    let fa = ara - darrera.quan;
    if fa > MASSA_VELLA {
        avisos.push(format!(
            "Fa {} que no es fa cap còpia de seguretat.",
            en_dies(fa)
        ));
    }
    // Si no n'ha sortit mai cap, es compta des de la primera.
    let des_de = darrera_que_ha_sortit(copies).or_else(|| copies.iter().map(|c| c.quan).min());
    if let Some(fa) = des_de
        .map(|quan| ara - quan)
        .filter(|fa| *fa > MASSA_A_DINS)
    {
        avisos.push(format!(
            "Fa {} que cap còpia surt de la màquina.",
            en_dies(fa)
        ));
    }
    if falten_dades(copies, socis, anys) {
        avisos.push("Falten dades. No s'esborra cap còpia vella.".into());
    }
    if darrer_assaig(copies, &darrera.clau).is_none_or(|quan| ara - quan > DURA_ASSAIG) {
        avisos.push("Toca assajar una còpia.".into());
    }
    avisos
}

#[derive(Deserialize, JsonSchema)]
pub(crate) struct EntradaMostra {}

#[derive(Serialize)]
pub(crate) struct Estat {
    /// El dia i l'hora de les Illes.
    darrera: Option<String>,
    socis: Option<usize>,
    anys: Option<usize>,
    /// De quan és la darrera còpia que és fora de la màquina.
    sortida: Option<String>,
    assajada: Option<String>,
    avisos: Vec<String>,
}

pub(crate) struct Mostra;

impl Operacio for Mostra {
    type Entrada = EntradaMostra;
    type Sortida = Estat;

    const NOM: &'static str = "copia.mostra";
    const TITOL: &'static str = "Còpies de seguretat";
    const DESCRIPCIO: &'static str = "Diu quan s'ha fet la darrera còpia i si s'ha assajat.";
    const PERMIS: Permis = ADMINISTRADOR;
    const ESCRIU: bool = false;
    const PER_A_AGENTS: bool = false;

    fn executa(c: &Context, t: &mut dyn Transaccio, _: EntradaMostra) -> Result<Estat, Error> {
        let copies = t.copies()?;
        let avisos = avisos(&copies, t.socis()?.len(), t.anys()?.len(), c.ara);
        // Per a la web, la clau d'ara és la de la darrera còpia.
        let darrera = copies.iter().max_by_key(|c| c.quan);
        let assajada = darrera.and_then(|d| darrer_assaig(&copies, &d.clau));
        Ok(Estat {
            darrera: darrera.map(|d| hora_de_les_illes(d.quan)).transpose()?,
            socis: darrera.map(|d| d.socis),
            anys: darrera.map(|d| d.anys),
            sortida: darrera_que_ha_sortit(&copies)
                .map(hora_de_les_illes)
                .transpose()?,
            assajada: assajada.map(hora_de_les_illes).transpose()?,
            avisos,
        })
    }

    fn informe(e: &Estat) -> Informe {
        let mut informe = Informe::nou(Self::TITOL);
        if let (Some(darrera), Some(socis), Some(anys)) = (&e.darrera, e.socis, e.anys) {
            informe = informe
                .fila("Darrera còpia feta en aquesta màquina", darrera)
                .fila("Socis que hi ha", socis)
                .fila("Anys que hi ha", anys)
                .fila(
                    "Darrera còpia que ha sortit",
                    e.sortida.as_deref().unwrap_or("cap"),
                )
                .fila("Darrer assaig", e.assajada.as_deref().unwrap_or("cap"));
        }
        e.avisos
            .iter()
            .fold(informe, |informe, avis| informe.fila("Avís", avis))
    }
}

#[derive(Deserialize, JsonSchema)]
pub(crate) struct EntradaProvada {
    /// Les sis lletres que surten en obrir una còpia amb la clau
    #[schemars(title = "Codi de l'assaig")]
    codi: String,
}

#[derive(Serialize)]
pub(crate) struct Assajada {
    copia: String,
}

pub(crate) struct Provada;

impl Operacio for Provada {
    type Entrada = EntradaProvada;
    type Sortida = Assajada;

    const NOM: &'static str = "copia.provada";
    const TITOL: &'static str = "Assajar una còpia";
    const DESCRIPCIO: &'static str = "Apunta que una còpia s'ha obert de veres amb la clau.";
    const PERMIS: Permis = ADMINISTRADOR;
    const ESCRIU: bool = true;
    const PER_A_AGENTS: bool = false;
    const APUNTA: Option<Apunta<Assajada>> = Some(|_, _| Apunt::default());

    fn executa(c: &Context, t: &mut dyn Transaccio, e: EntradaProvada) -> Result<Assajada, Error> {
        let net: String = e.codi.split_whitespace().collect();
        let codi = empremta(&net.to_uppercase());
        let copies = t.copies()?;
        let clau = copies.iter().max_by_key(|c| c.quan).map(|c| &c.clau);
        let copia = copies
            .iter()
            .find(|c| c.codi_empremta == codi && Some(&c.clau) == clau)
            .ok_or_else(|| {
                Error::Regla(
                    "aquest codi no és de cap còpia feta amb la clau d'ara. Repassa'l, o fes una còpia nova i torna-ho a provar".into(),
                )
            })?;
        t.desa_copia(&Copia {
            assajada: Some(c.ara),
            ..copia.clone()
        })?;
        Ok(Assajada {
            copia: hora_de_les_illes(copia.quan)?,
        })
    }

    fn informe(e: &Assajada) -> Informe {
        Informe::nou(Self::TITOL).fila("Còpia que s'ha obert", &e.copia)
    }
}

impl Cataleg {
    /// Si el programa pot llegir totes les dades. Torna si és tancat perquè
    /// s'està repassant una còpia. No demana qui ho vol saber: no en diu res més.
    pub fn salut(&self) -> Result<bool, Error> {
        let mut tancat = false;
        self.magatzem.transaccio(false, &mut |t| {
            t.socis()?;
            for any in t.anys()? {
                t.carrega_any(any)?;
            }
            tancat = t.recuperada()?.is_some();
            Ok(())
        })?;
        Ok(tancat)
    }

    /// Repassar una còpia recuperada abans d'obrir la web. Només l'ha de cridar
    /// la terminal. Desar vol dir que ja s'ha repassat.
    pub fn repassa_copia(&self, qui: &Qui, mode: Mode) -> Result<Resposta, Error> {
        qui.es_algu()?;
        if !qui.es_administrador() {
            return Err(Error::SensePermis(
                "només l'administrador pot repassar una còpia recuperada".into(),
            ));
        }
        let desa = mode == Mode::Desa;
        let mut informe = None;
        self.magatzem.transaccio(desa, &mut |t| {
            let Some(copia_de) = t.recuperada()? else {
                return Err(Error::Regla(
                    "no hi ha cap còpia recuperada per repassar. La web és oberta".into(),
                ));
            };
            informe = Some(informe_de_repassar(t, copia_de)?);
            if desa {
                t.treu_recuperada()?;
                t.anota(&Anotacio {
                    quan: self.rellotge.ara(),
                    qui: qui.nom().to_owned(),
                    qui_soci: qui.soci(),
                    porta: Porta::Cli.nom(),
                    operacio: REPASSA.0,
                    soci: None,
                    entrada: json!({}),
                    valors: Vec::new(),
                })?;
            }
            Ok(())
        })?;
        Ok(Resposta {
            dades: json!({}),
            informe: informe.ok_or_else(|| Error::Intern("no s'ha repassat res".into()))?,
            desat: desa,
        })
    }
}

fn informe_de_repassar(t: &mut dyn Transaccio, copia_de: i64) -> Result<Informe, Error> {
    let buit = || "buit".to_owned();
    let mut informe = Informe::nou(REPASSA.1);
    informe.seccions.push(Seccio {
        titol: format!("Còpia del {}", hora_de_les_illes(copia_de)?),
        text: Some(
            "Mira si des de llavors s'havia canviat cap mòbil, s'havia llevat cap rol o s'havia donat de baixa ningú.",
        ),
        columnes: &["Soci", MOBIL.1, ROLS.1, "De baixa"],
        files: t
            .socis()?
            .iter()
            .map(|s| {
                vec![
                    format!("#{} {}", s.numero, s.alies.text()),
                    s.mobil.as_ref().map_or_else(buit, |m| m.revela().to_owned()),
                    titols_de_rols(&s.rols),
                    s.baixa.map_or_else(|| "no".to_owned(), |d| d.to_string()),
                ]
            })
            .collect(),
    });
    Ok(informe)
}
