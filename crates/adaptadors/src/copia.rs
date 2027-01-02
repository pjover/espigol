//! Fer i obrir còpies de seguretat. Una còpia és un paquet `tar` tancat amb
//! `age`: així també es pot obrir sense Espígol.

use std::collections::BTreeMap;
use std::ffi::OsString;
use std::fs::{self, DirBuilder, File, OpenOptions};
use std::io::{self, BufReader, BufWriter, Read, Write};
use std::os::unix::fs::{DirBuilderExt, OpenOptionsExt};
use std::path::{Path, PathBuf};
use std::{iter, thread, time::Duration};

use age::secrecy::ExposeSecret;
use age::{Decryptor, Encryptor, Identity, Recipient, pq};
use espigol_domini::copies_que_sobren;
use espigol_operacions::{
    Atzar, Copia, DUREN_ELS_PERSONALS, Error, Magatzem, Rellotge, codi_d_assaig, darrer_assaig,
    empremta_de, falten_dades,
};
use jiff::Timestamp;
use jiff::civil::DateTime;
use rusqlite::params;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use tar::{Archive, Builder, EntryType, Header};

use crate::MagatzemSqlite;
use crate::sqlite::{VERSIO_TAULES, intern};

/// La versió del paquet.
const FORMAT: u32 = 1;
const INDEX: &str = "copia.json";
const DADES: &str = "dades.db";
const ADJUNTS: &str = "adjunts";
/// Com es diu el fitxer d'una còpia, amb l'hora universal.
const NOM: &str = "espigol-%Y-%m-%d-%H%M%S.age";
const PROVISIONAL: &str = ".provisional";

/// El que hi ha escrit dins cada paquet, a part de les dades.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
struct Index {
    format: u32,
    /// Segons des de l'1 de gener de 1970, en hora universal.
    quan: i64,
    programa: String,
    taules: i64,
    socis: usize,
    anys: usize,
    /// El codi de l'assaig. Només es pot llegir si s'obre la còpia.
    codi: String,
    /// L'empremta SHA-256 de cada fitxer.
    empremtes: BTreeMap<String, String>,
}

/// Una còpia que s'acaba de fer.
pub struct Feta {
    pub fitxer: PathBuf,
    pub socis: usize,
    pub anys: usize,
    pub esborrades: usize,
    /// El que no ha anat bé, però no fa dolenta la còpia.
    pub avisos: Vec<String>,
}

/// Una còpia que s'acaba d'obrir.
pub struct Recuperada {
    pub quan: i64,
    pub socis: usize,
    pub anys: usize,
    pub adjunts: usize,
    pub codi: String,
    pub avisos: Vec<String>,
}

/// Fa dues claus noves. Desa la que tanca a `fitxer`, que no hi ha de ser, i
/// torna la que obre, que no es desa enlloc.
pub fn claus_noves(fitxer: &Path) -> Result<String, Error> {
    if fitxer.symlink_metadata().is_ok() {
        return Err(Error::Regla(format!(
            "el fitxer {} ja existeix, i podria ser la clau d'ara. Tria'n un altre",
            fitxer.display()
        )));
    }
    let obre = pq::Identity::generate();
    let no_desa = |e| Error::Intern(format!("no puc desar la clau: {e}"));
    let mut sortida = File::create_new(fitxer).map_err(no_desa)?;
    writeln!(sortida, "{}", obre.to_public())
        .and_then(|()| sortida.sync_all())
        .map_err(no_desa)?;
    Ok(obre.to_string().expose_secret().to_owned())
}

/// Un fitxer o una carpeta a mitges, que s'esborra si no s'arriba al final.
struct Provisional {
    ruta: PathBuf,
    acabat: bool,
}

impl Provisional {
    fn nou(ruta: PathBuf) -> Self {
        Self {
            ruta,
            acabat: false,
        }
    }

    /// Li posa el nom definitiu, i força que quedi escrit al disc.
    fn acaba(mut self, desti: &Path) -> Result<(), Error> {
        fs::rename(&self.ruta, desti).map_err(no_escriu)?;
        self.acabat = true;
        let carpeta = match desti.parent() {
            Some(pare) if !pare.as_os_str().is_empty() => pare,
            _ => Path::new("."),
        };
        File::open(carpeta)
            .and_then(|c| c.sync_all())
            .map_err(no_escriu)
    }
}

impl Drop for Provisional {
    fn drop(&mut self) {
        if self.acabat {
            return;
        }
        let _ = if self.ruta.is_dir() {
            fs::remove_dir_all(&self.ruta)
        } else {
            fs::remove_file(&self.ruta)
        };
    }
}

/// Fa una còpia de les dades dins `carpeta`, tancada amb la clau que hi ha al
/// fitxer `clau`, i esborra les que sobren.
pub fn fes(
    dades: &Path,
    carpeta: &Path,
    clau: &Path,
    programa: &str,
    rellotge: &dyn Rellotge,
    atzar: &dyn Atzar,
) -> Result<Feta, Error> {
    let magatzem = MagatzemSqlite::obre_existent(dades)?;
    if !carpeta.is_dir() {
        return Err(Error::NoTrobat(format!(
            "no hi ha cap carpeta a {}",
            carpeta.display()
        )));
    }
    let clau = llegeix_clau_que_tanca(clau)?;
    if compta(&magatzem)?.0 == 0 {
        return Err(Error::Regla(
            "aquest fitxer de dades no té cap soci. No se'n fa cap còpia".into(),
        ));
    }

    let bloqueig = OpenOptions::new()
        .create(true)
        .truncate(false)
        .write(true)
        .mode(0o600)
        .open(amb_final(dades, ".bloqueig"))
        .map_err(no_escriu)?;
    bloqueig
        .try_lock()
        .map_err(|_| Error::Regla("ja s'està fent una altra còpia d'aquestes dades".into()))?;

    let ara = rellotge.ara();
    let nom = nom_de(ara)?;
    let desti = carpeta.join(&nom);
    if desti.exists() {
        return Err(Error::Regla(format!("la còpia {nom} ja hi és")));
    }
    let neta = Provisional::nou(amb_final(dades, ".copia.provisional"));
    treu_restes(&neta.ruta, carpeta)?;

    let mut avisos = Vec::new();
    if let Err(e) = magatzem.caduca_valors(ara - DUREN_ELS_PERSONALS) {
        avisos.push(format!(
            "No s'han pogut esborrar del tot els valors que han caducat: {e}"
        ));
    }

    copia_neta(&magatzem, &neta.ruta, ara)?;
    let (socis, anys) = compta(&MagatzemSqlite::obre_existent(&neta.ruta)?)?;
    let index = Index {
        format: FORMAT,
        quan: ara,
        programa: programa.to_owned(),
        taules: VERSIO_TAULES,
        socis,
        anys,
        codi: codi_d_assaig(atzar)?,
        empremtes: BTreeMap::from([(DADES.to_owned(), empremta_del_fitxer(&neta.ruta)?)]),
    };

    // La segona clau només existeix mentre dura l'ordre. Serveix per tornar a
    // obrir el paquet, perquè la que l'obre de veres no és en aquesta màquina.
    let de_prova = pq::Identity::generate();
    let paquet = Provisional::nou(carpeta.join(format!("{nom}{PROVISIONAL}")));
    tanca(
        &paquet.ruta,
        &[clau.clone(), de_prova.to_public()],
        &index,
        &neta.ruta,
    )?;
    if obre(&paquet.ruta, &de_prova, None)? != index {
        return Err(intern("el paquet no és igual que el que s'hi ha posat"));
    }
    paquet.acaba(&desti)?;
    drop(neta);

    let clau = empremta_de(&clau.to_string());
    let mut copies = Vec::new();
    magatzem.transaccio(true, &mut |t| {
        t.desa_copia(&Copia {
            quan: ara,
            socis,
            anys,
            clau: clau.clone(),
            codi_empremta: empremta_de(&index.codi),
            assajada: None,
            sortida: None,
        })?;
        copies = t.copies()?;
        Ok(())
    })?;

    let mut esborrades = 0;
    if falten_dades(&copies, socis, anys) {
        avisos.push(
            "Hi ha menys socis o anys que en una còpia anterior. No s'esborra cap còpia vella."
                .into(),
        );
    } else if darrer_assaig(&copies, &clau).is_none() {
        avisos.push(
            "Encara no s'ha assajat cap còpia amb aquesta clau. No s'esborra cap còpia vella."
                .into(),
        );
    } else {
        match esborra_les_que_sobren(carpeta) {
            Ok(n) => esborrades = n,
            Err(e) => avisos.push(format!("No s'han pogut esborrar les còpies velles: {e}")),
        }
    }
    Ok(Feta {
        fitxer: desti,
        socis,
        anys,
        esborrades,
        avisos,
    })
}

/// Apunta que una còpia ja és fora de la màquina. Ho diu qui se l'ha enduta.
pub fn surt(dades: &Path, nom: &str, rellotge: &dyn Rellotge) -> Result<(), Error> {
    let quan = quan_de(nom).ok_or_else(|| {
        Error::DadesIncorrectes(
            "això no és el nom d'una còpia, com espigol-ANY-MES-DIA-HORA.age".into(),
        )
    })?;
    MagatzemSqlite::obre_existent(dades)?.transaccio(true, &mut |t| {
        let copies = t.copies()?;
        let Some(copia) = copies.into_iter().find(|c| c.quan == quan) else {
            return Err(Error::NoTrobat(format!(
                "aquestes dades no saben res de la còpia {nom}"
            )));
        };
        if copia.sortida.is_none() {
            t.desa_copia(&Copia {
                sortida: Some(rellotge.ara()),
                ..copia
            })?;
        }
        Ok(())
    })
}

/// Obre una còpia dins una carpeta nova. `demana_clau` només es crida si la
/// resta està bé.
pub fn recupera(
    fitxer: &Path,
    carpeta: &Path,
    demana_clau: impl FnOnce() -> Result<String, Error>,
) -> Result<Recuperada, Error> {
    if !fitxer.is_file() {
        return Err(Error::NoTrobat(format!(
            "no hi ha cap còpia a {}",
            fitxer.display()
        )));
    }
    let a_mitges = amb_final(carpeta, PROVISIONAL);
    for ruta in [carpeta, &a_mitges] {
        if ruta.symlink_metadata().is_ok() {
            return Err(Error::Regla(format!(
                "la carpeta {} ja existeix. Tria'n una altra, o esborra-la si ja no la necessites",
                ruta.display()
            )));
        }
    }
    let clau = llegeix_clau_que_obre(&demana_clau()?)?;
    DirBuilder::new()
        .mode(0o700)
        .create(&a_mitges)
        .map_err(no_escriu)?;
    let a_mitges = Provisional::nou(a_mitges);
    let index = obre(fitxer, &clau, Some(&a_mitges.ruta))?;

    // Si és d'una versió més vella, aquí es posa al dia.
    let magatzem = MagatzemSqlite::obre(&a_mitges.ruta.join(DADES))?;
    let (socis, anys) = compta(&magatzem)?;
    if (socis, anys) != (index.socis, index.anys) {
        return Err(espanyada());
    }
    let mut avisos = Vec::new();
    magatzem.transaccio(false, &mut |t| {
        if falten_dades(&t.copies()?, socis, anys) {
            avisos.push(
                "Una còpia anterior tenia més socis o més anys. Prova'n una de més vella.".into(),
            );
        }
        Ok(())
    })?;
    a_mitges.acaba(carpeta)?;
    Ok(Recuperada {
        quan: index.quan,
        socis,
        anys,
        // Encara no n'hi ha cap enlloc.
        adjunts: 0,
        codi: index.codi,
        avisos,
    })
}

/// Si sembla que la carpeta es copia tota sola a un altre lloc. Allà, el que
/// s'esborra encara es pot recuperar.
pub fn sembla_sincronitzada(carpeta: &Path) -> bool {
    let sencera = std::path::absolute(carpeta).unwrap_or_else(|_| carpeta.to_owned());
    // La carpeta encara no hi és: es mira on és de veres la que la conté.
    let pare = sencera.parent().and_then(|p| p.canonicalize().ok());
    [Some(sencera), pare].into_iter().flatten().any(|ruta| {
        let ruta = ruta.to_string_lossy().to_lowercase();
        [
            "dropbox",
            "cloudstorage",
            "mobile documents",
            "onedrive",
            "google drive",
            "nextcloud",
            "syncthing",
        ]
        .iter()
        .any(|nom| ruta.contains(nom))
    })
}

/// Quants socis i anys hi ha. Ho llegeix tot sencer: si hi ha res romput, falla.
fn compta(magatzem: &MagatzemSqlite) -> Result<(usize, usize), Error> {
    let mut quants = (0, 0);
    magatzem.transaccio(false, &mut |t| {
        let anys = t.anys()?;
        for any in &anys {
            t.carrega_any(*any)?;
        }
        quants = (t.socis()?.len(), anys.len());
        Ok(())
    })?;
    Ok(quants)
}

/// Una còpia de la base de dades sense res que serveixi per entrar, i que diu
/// que s'ha de repassar.
fn copia_neta(magatzem: &MagatzemSqlite, desti: &Path, ara: i64) -> Result<(), Error> {
    // SQLite accepta un fitxer buit, i així ningú més no el pot llegir.
    fitxer_nou(desti)?;
    let text = desti
        .to_str()
        .ok_or_else(|| Error::DadesIncorrectes("la ruta de les dades té lletres rares".into()))?;
    magatzem
        .connecta(false)?
        .execute("VACUUM INTO ?1", [text])
        .map_err(intern)?;

    let connexio = MagatzemSqlite::obre_existent(desti)?.connecta(false)?;
    connexio
        .execute_batch("DELETE FROM sessions; DELETE FROM enllacos; DELETE FROM codis;")
        .map_err(intern)?;
    connexio
        .execute(
            "INSERT OR REPLACE INTO recuperada (unica, copia_de) VALUES (1, ?1)",
            params![ara],
        )
        .map_err(intern)?;
    let integritat: String = connexio
        .query_row("PRAGMA integrity_check", [], |f| f.get(0))
        .map_err(intern)?;
    let mal_enllacades: i64 = connexio
        .query_row("SELECT count(*) FROM pragma_foreign_key_check", [], |f| {
            f.get(0)
        })
        .map_err(intern)?;
    if integritat != "ok" || mal_enllacades != 0 {
        return Err(Error::Intern(
            "la base de dades està espanyada, i no se'n pot fer cap còpia bona".into(),
        ));
    }
    Ok(())
}

fn tanca(desti: &Path, claus: &[pq::Recipient], index: &Index, dades: &Path) -> Result<(), Error> {
    let claus = claus.iter().map(|c| c as &dyn Recipient);
    let sobre = Encryptor::with_recipients(claus).map_err(intern)?;
    let sortida = BufWriter::new(fitxer_nou(desti)?);
    let mut paquet = Builder::new(sobre.wrap_output(sortida).map_err(no_escriu)?);

    let text = serde_json::to_vec_pretty(index).map_err(intern)?;
    let capcalera = |tipus, mida, mode| {
        let mut h = Header::new_ustar();
        h.set_entry_type(tipus);
        h.set_size(mida);
        h.set_mode(mode);
        h.set_mtime(index.quan.unsigned_abs());
        h
    };
    let mut posa = |nom: &str, mut h: Header, contingut: &mut dyn Read| {
        paquet
            .append_data(&mut h, nom, contingut)
            .map_err(no_escriu)
    };
    let fitxer = |mida| capcalera(EntryType::Regular, mida, 0o600);
    posa(INDEX, fitxer(text.len() as u64), &mut text.as_slice())?;
    let mut entrada = File::open(dades).map_err(no_escriu)?;
    let mida = entrada.metadata().map_err(no_escriu)?.len();
    posa(DADES, fitxer(mida), &mut entrada)?;
    let carpeta = capcalera(EntryType::Directory, 0, 0o700);
    posa(&format!("{ADJUNTS}/"), carpeta, &mut io::empty())?;

    paquet
        .into_inner()
        .and_then(|sobre| sobre.finish())
        .and_then(|sortida| sortida.into_inner().map_err(|e| e.into_error()))
        .and_then(|fitxer| fitxer.sync_all())
        .map_err(no_escriu)
}

/// Llegeix un paquet fins al final, i mira que tot el que hi ha sigui el que ha
/// de ser. Si es diu una carpeta, hi desa els fitxers.
fn obre(fitxer: &Path, clau: &dyn Identity, carpeta: Option<&Path>) -> Result<Index, Error> {
    let entrada = BufReader::new(File::open(fitxer).map_err(no_es_llegeix)?);
    let contingut = Decryptor::new(entrada)
        .and_then(|sobre| sobre.decrypt(iter::once(clau)))
        .map_err(|e| match e {
            age::DecryptError::NoMatchingKeys => {
                Error::Regla("aquesta clau no obre aquesta còpia".into())
            }
            _ => espanyada(),
        })?;
    let mut paquet = Archive::new(contingut);
    let mut index: Option<Index> = None;
    let mut empremtes = BTreeMap::new();
    let mut vistos = Vec::new();
    for entrada in paquet.entries().map_err(no_es_llegeix)? {
        let mut entrada = entrada.map_err(no_es_llegeix)?;
        let nom = String::from_utf8(entrada.path_bytes().into_owned()).unwrap_or_default();
        let nom = nom.trim_end_matches('/').to_owned();
        let tipus = entrada.header().entry_type();
        if vistos.contains(&nom) {
            return Err(no_es_d_espigol());
        }
        match (nom.as_str(), tipus) {
            (INDEX, EntryType::Regular) => {
                let mut text = Vec::new();
                // L'índex és petit: més que això no pot ser bo.
                (&mut entrada)
                    .take(1 << 20)
                    .read_to_end(&mut text)
                    .map_err(no_es_llegeix)?;
                index = Some(serde_json::from_slice(&text).map_err(|_| no_es_d_espigol())?);
            }
            (DADES, EntryType::Regular) => {
                let empremta = match carpeta {
                    Some(c) => {
                        let mut sortida = fitxer_nou(&c.join(DADES))?;
                        let empremta = copia_i_empremta(&mut entrada, &mut sortida)?;
                        sortida.sync_all().map_err(no_escriu)?;
                        empremta
                    }
                    None => copia_i_empremta(&mut entrada, &mut io::sink())?,
                };
                empremtes.insert(nom.clone(), empremta);
            }
            (ADJUNTS, EntryType::Directory) => {
                if let Some(c) = carpeta {
                    DirBuilder::new()
                        .mode(0o700)
                        .create(c.join(ADJUNTS))
                        .map_err(no_escriu)?;
                }
            }
            _ => return Err(no_es_d_espigol()),
        }
        vistos.push(nom);
    }
    // `age` no diu si el fitxer està tallat fins que s'ha llegit tot.
    io::copy(&mut paquet.into_inner(), &mut io::sink()).map_err(no_es_llegeix)?;

    let index = index.ok_or_else(no_es_d_espigol)?;
    if index.format != FORMAT {
        return Err(Error::Regla(format!(
            "aquesta còpia és del format {}, i aquest programa només entén el {FORMAT}",
            index.format
        )));
    }
    if vistos.len() != 3 || index.empremtes != empremtes {
        return Err(espanyada());
    }
    Ok(index)
}

fn copia_i_empremta(entrada: &mut dyn Read, sortida: &mut dyn Write) -> Result<String, Error> {
    let mut resum = Sha256::new();
    let mut tros = vec![0; 64 * 1024];
    loop {
        let n = entrada.read(&mut tros).map_err(no_es_llegeix)?;
        if n == 0 {
            break;
        }
        resum.update(&tros[..n]);
        sortida.write_all(&tros[..n]).map_err(no_escriu)?;
    }
    Ok(resum
        .finalize()
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect())
}

fn empremta_del_fitxer(fitxer: &Path) -> Result<String, Error> {
    let mut entrada = File::open(fitxer).map_err(no_es_llegeix)?;
    copia_i_empremta(&mut entrada, &mut io::sink())
}

fn llegeix_clau_que_tanca(fitxer: &Path) -> Result<pq::Recipient, Error> {
    let text = fs::read_to_string(fitxer)
        .map_err(|e| Error::NoTrobat(format!("no puc llegir la clau {}: {e}", fitxer.display())))?;
    if text.to_uppercase().contains("AGE-SECRET-KEY") {
        return Err(Error::Regla(
            "aquest fitxer té la clau que obre, i no ha de ser mai en aquesta màquina. Aquí hi va la que tanca".into(),
        ));
    }
    let linies = text.lines().map(str::trim);
    linies
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
        .map(|l| l.parse().ok())
        .next()
        .flatten()
        .ok_or_else(|| {
            Error::DadesIncorrectes(
                "el fitxer de la clau no té cap clau postquàntica d'age que serveixi per tancar"
                    .into(),
            )
        })
}

/// La clau que s'ha escrit o enganxat. `age` només l'entén en majúscules.
fn llegeix_clau_que_obre(text: &str) -> Result<pq::Identity, Error> {
    let net: String = text.split_whitespace().collect();
    net.to_uppercase().parse().map_err(|_| {
        Error::DadesIncorrectes(
            "aquesta clau no està ben escrita. Comença per AGE-SECRET-KEY-PQ-1".into(),
        )
    })
}

fn nom_de(quan: i64) -> Result<String, Error> {
    // Un `Timestamp` s'escriu en hora universal.
    let moment = Timestamp::from_second(quan).map_err(intern)?;
    Ok(moment.strftime(NOM).to_string())
}

/// De quan és una còpia, si el nom és exactament el d'una còpia.
fn quan_de(nom: &str) -> Option<i64> {
    let moment = DateTime::strptime(NOM, nom).ok()?;
    let quan = moment.in_tz("UTC").ok()?.timestamp().as_second();
    (nom_de(quan).ok()? == nom).then_some(quan)
}

fn fitxers(carpeta: &Path) -> Result<Vec<String>, Error> {
    let mut noms = Vec::new();
    for entrada in fs::read_dir(carpeta).map_err(no_es_llegeix)? {
        let entrada = entrada.map_err(no_es_llegeix)?;
        if let Ok(nom) = entrada.file_name().into_string() {
            noms.push(nom);
        }
    }
    Ok(noms)
}

fn esborra_les_que_sobren(carpeta: &Path) -> Result<usize, Error> {
    let moments: Vec<i64> = fitxers(carpeta)?
        .iter()
        .filter_map(|n| quan_de(n))
        .collect();
    let sobren = copies_que_sobren(&moments);
    for moment in &sobren {
        fs::remove_file(carpeta.join(nom_de(*moment)?)).map_err(no_escriu)?;
    }
    Ok(sobren.len())
}

/// Lleva el que hagi quedat a mitges d'un tall de llum.
fn treu_restes(neta: &Path, carpeta: &Path) -> Result<(), Error> {
    for ruta in [neta.to_owned(), amb_final(neta, "-journal")] {
        if ruta.exists() {
            fs::remove_file(ruta).map_err(no_escriu)?;
        }
    }
    for nom in fitxers(carpeta)? {
        let es_nostra = nom
            .strip_suffix(PROVISIONAL)
            .is_some_and(|n| quan_de(n).is_some());
        if es_nostra {
            fs::remove_file(carpeta.join(nom)).map_err(no_escriu)?;
        }
    }
    Ok(())
}

fn amb_final(ruta: &Path, text: &str) -> PathBuf {
    let mut nova = OsString::from(ruta);
    nova.push(text);
    nova.into()
}

/// Un fitxer que no hi era, i que només pot llegir qui executa el programa.
fn fitxer_nou(ruta: &Path) -> Result<File, Error> {
    OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .open(ruta)
        .map_err(no_escriu)
}

fn espanyada() -> Error {
    Error::Regla("aquesta còpia està tallada o espanyada. Prova'n una altra".into())
}

fn no_es_d_espigol() -> Error {
    Error::Regla("dins aquest paquet hi ha coses que no són d'una còpia d'Espígol".into())
}

fn no_es_llegeix(e: io::Error) -> Error {
    // Són els errors que dona `age` o `tar` quan el contingut no és bo.
    if matches!(
        e.kind(),
        io::ErrorKind::InvalidData | io::ErrorKind::UnexpectedEof | io::ErrorKind::Other
    ) {
        return espanyada();
    }
    Error::Intern(format!("no puc llegir la còpia: {e}"))
}

fn no_escriu(e: io::Error) -> Error {
    Error::Intern(format!("no puc escriure la còpia: {e}"))
}

impl MagatzemSqlite {
    /// Esborra de veres els valors personals del registre d'abans d'un moment.
    fn caduca_valors(&self, abans_de: i64) -> Result<(), Error> {
        let connexio = self.connecta(false)?;
        connexio
            .execute(
                "UPDATE registre_valors SET abans = NULL, ara = NULL
                 WHERE personal = 1 AND (abans IS NOT NULL OR ara IS NOT NULL)
                 AND apunt IN (SELECT id FROM registre WHERE quan < ?1)",
                params![abans_de],
            )
            .map_err(intern)?;
        // Mentre no es buidi, al fitxer `-wal` encara hi serien.
        for _ in 0..5 {
            let ocupat: i64 = connexio
                .query_row("PRAGMA wal_checkpoint(TRUNCATE)", [], |f| f.get(0))
                .map_err(intern)?;
            if ocupat == 0 {
                return Ok(());
            }
            thread::sleep(Duration::from_millis(200));
        }
        Err(Error::Intern("les dades estan ocupades".into()))
    }
}

#[cfg(test)]
mod proves {
    use super::*;

    #[test]
    fn nomes_son_copies_els_fitxers_amb_el_nom_exacte() {
        assert_eq!(nom_de(0).unwrap(), "espigol-1970-01-01-000000.age");
        assert_eq!(quan_de("espigol-1970-01-02-000001.age"), Some(86_401));
        for nom in [
            "espigol-1970-01-02-000001.age.provisional",
            "espigol-1970-1-2-000001.age",
            "altre-1970-01-02-000001.age",
            "espigol-1970-13-02-000001.age",
            "notes.txt",
        ] {
            assert_eq!(quan_de(nom), None, "{nom}");
        }
    }
}
