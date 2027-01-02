//! Fer i obrir còpies de seguretat, amb fitxers de veres i dades inventades.

use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use age::secrecy::ExposeSecret;
use age::{Encryptor, Recipient, pq};
use espigol_adaptadors::copia::{Feta, Recuperada, claus_noves, fes, recupera, surt};
use espigol_adaptadors::{AtzarDelSistema, MagatzemSqlite};
use espigol_operacions::proves::{RellotgeFix, persona};
use espigol_operacions::{Cataleg, Error, Magatzem, MagatzemAcces, Mode, Passi, Porta, Qui, Rol};
use rusqlite::Connection;
use serde_json::{Value, json};

const DIA: i64 = 24 * 60 * 60;
/// El 15 de gener de 2027.
const ARA: i64 = 1_800_000_000;

/// Una màquina inventada: dades, una carpeta per a les còpies i dues claus.
struct Maquina {
    carpeta: PathBuf,
    clau: pq::Identity,
}

impl Maquina {
    fn nova(nom: &str) -> Self {
        let carpeta = PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
            .join(format!("copia-{nom}-{}", std::process::id()));
        fs::create_dir_all(carpeta.join("copies")).unwrap();
        let clau = pq::Identity::generate();
        let publica = format!("{}\n", clau.to_public());
        fs::write(carpeta.join("tanca.txt"), publica).unwrap();
        Self { carpeta, clau }
    }

    /// Amb n'Aina i en Biel, un any i una sessió oberta.
    fn plena(nom: &str) -> Self {
        let m = Self::nova(nom);
        let c = m.cataleg(ARA - 400 * DIA);
        let fitxa = |alies: &str, nif: &str| json!({"nom": alies, "llinatges": "Prova", "alies": alies, "tipus": "productor", "alta": "2020-01-31", "nif": nif});
        let desa = |qui: &Qui, nom: &str, entrada: Value| {
            c.executa(qui, Porta::Cli, nom, entrada, Mode::Desa)
                .unwrap()
        };
        desa(&Qui::Terminal, "soci.crea", fitxa("Aina", "12345678Z"));
        desa(&aina(), "soci.crea", fitxa("Biel", "00000000T"));
        desa(
            &aina(),
            "any.obre",
            json!({"any": 2027, "corrent": "1", "inversio": "2"}),
        );
        desa(&aina(), "soci.rols", json!({"soci": 2, "rols": "comu"}));
        let passi = Passi {
            empremta: "empremta-de-sessio".into(),
            soci: 1,
            caduca: i64::MAX,
        };
        m.magatzem()
            .transaccio_acces(true, &mut |t| t.crea_sessio(&passi))
            .unwrap();
        m
    }

    fn dades(&self) -> PathBuf {
        self.carpeta.join("prova.db")
    }

    fn copies(&self) -> PathBuf {
        self.carpeta.join("copies")
    }

    fn magatzem(&self) -> MagatzemSqlite {
        MagatzemSqlite::obre(&self.dades()).unwrap()
    }

    fn cataleg(&self, ara: i64) -> Cataleg {
        Cataleg::nou(Arc::new(self.magatzem()), Arc::new(RellotgeFix(ara)))
    }

    fn fes(&self, ara: i64) -> Result<Feta, Error> {
        fes(
            &self.dades(),
            &self.copies(),
            &self.carpeta.join("tanca.txt"),
            "prova",
            &RellotgeFix(ara),
            &AtzarDelSistema,
        )
    }

    fn recupera_amb(&self, fitxer: &Path, clau: &pq::Identity) -> Result<Recuperada, Error> {
        let text = clau.to_string().expose_secret().to_owned();
        recupera(fitxer, &self.recuperada(), || Ok(text))
    }

    fn recuperada(&self) -> PathBuf {
        self.carpeta.join("recuperada")
    }

    fn noms(&self) -> Vec<String> {
        let entrades = fs::read_dir(self.copies()).unwrap();
        let mut noms: Vec<_> = entrades
            .map(|e| e.unwrap().file_name().into_string().unwrap())
            .collect();
        noms.sort();
        noms
    }

    /// Que no hagi quedat res a mitges enlloc.
    fn sense_restes(&self) {
        for carpeta in [&self.carpeta, &self.copies()] {
            for e in fs::read_dir(carpeta).unwrap() {
                let nom = e.unwrap().file_name().into_string().unwrap();
                assert!(!nom.contains("provisional"), "ha quedat {nom}");
            }
        }
    }
}

impl Drop for Maquina {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.carpeta);
    }
}

fn aina() -> Qui {
    persona("Aina", Rol::Administrador)
}

/// Tot el que hi ha a una taula, com a text.
fn bolca(fitxer: &Path, taula: &str) -> Vec<String> {
    let c = Connection::open(fitxer).unwrap();
    let mut consulta = c.prepare(&format!("SELECT * FROM {taula}")).unwrap();
    let columnes = consulta.column_count();
    consulta
        .query_map([], |f| {
            (0..columnes)
                .map(|i| Ok(format!("{:?}", f.get_ref(i)?)))
                .collect::<Result<Vec<_>, _>>()
                .map(|fila| fila.join("|"))
        })
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap()
}

fn hi_surt(fitxer: &Path, text: &str) -> bool {
    let bytes = fs::read(fitxer).unwrap_or_default();
    bytes.windows(text.len()).any(|t| t == text.as_bytes())
}

#[test]
fn una_copia_torna_igual_menys_el_que_serveix_per_entrar() {
    let m = Maquina::plena("igual");
    let feta = m.fes(ARA).unwrap();
    assert_eq!((feta.socis, feta.anys), (2, 1));
    assert_eq!(m.noms(), ["espigol-2027-01-15-080000.age"]);
    m.sense_restes();
    assert!(!hi_surt(&feta.fitxer, "SQLite format"));

    let r = m.recupera_amb(&feta.fitxer, &m.clau).unwrap();
    assert_eq!((r.quan, r.socis, r.anys), (ARA, 2, 1));
    assert!(r.avisos.is_empty());
    m.sense_restes();
    let recuperat = m.recuperada().join("dades.db");
    for taula in ["socis", "rols", "anys", "registre", "registre_valors"] {
        let vell = bolca(&m.dades(), taula);
        assert!(!vell.is_empty(), "{taula} és buida i no prova res");
        assert_eq!(bolca(&recuperat, taula), vell, "{taula}");
    }
    for taula in ["sessions", "enllacos", "codis"] {
        assert!(bolca(&recuperat, taula).is_empty(), "{taula}");
    }
    assert!(
        hi_surt(&m.dades(), "empremta-de-sessio")
            || hi_surt(&m.carpeta.join("prova.db-wal"), "empremta-de-sessio")
    );
    assert!(!hi_surt(&recuperat, "empremta-de-sessio"));
    // De moment no n'hi ha cap, però la carpeta hi ha de ser.
    assert_eq!(
        fs::read_dir(m.recuperada().join("adjunts"))
            .unwrap()
            .count(),
        0
    );

    // El codi que surt en obrir-la és el que fa bo l'assaig.
    let c = m.cataleg(ARA);
    let codi = json!({"codi": r.codi.to_lowercase()});
    c.executa(&aina(), Porta::Web, "copia.provada", codi, Mode::Desa)
        .unwrap();
}

#[test]
fn una_copia_recuperada_arriba_tancada_i_es_pot_tornar_a_copiar() {
    let m = Maquina::plena("tancada");
    let feta = m.fes(ARA).unwrap();
    m.recupera_amb(&feta.fitxer, &m.clau).unwrap();
    let recuperat = m.recuperada().join("dades.db");
    let copia_de = |fitxer: &Path| {
        let mut quan = None;
        MagatzemSqlite::obre(fitxer)
            .unwrap()
            .transaccio(false, &mut |t| {
                quan = t.recuperada()?;
                Ok(())
            })
            .unwrap();
        quan
    };
    assert_eq!(copia_de(&recuperat), Some(ARA));
    assert_eq!(copia_de(&m.dades()), None);

    // Es posen al lloc de les velles, i se'n fa una altra còpia abans de repassar.
    for acabament in ["", "-wal", "-shm"] {
        let _ = fs::remove_file(m.carpeta.join(format!("prova.db{acabament}")));
    }
    fs::rename(&recuperat, m.dades()).unwrap();
    fs::remove_dir_all(m.recuperada()).unwrap();
    let segona = m.fes(ARA + DIA).unwrap();
    m.recupera_amb(&segona.fitxer, &m.clau).unwrap();
    assert_eq!(copia_de(&recuperat), Some(ARA + DIA));

    let c = m.cataleg(ARA + DIA);
    c.repassa_copia(&aina(), Mode::Simula).unwrap();
    assert!(copia_de(&m.dades()).is_some(), "simular no obre la web");
    c.repassa_copia(&aina(), Mode::Desa).unwrap();
    assert_eq!(copia_de(&m.dades()), None);
    assert!(c.repassa_copia(&aina(), Mode::Desa).is_err());
}

#[test]
fn si_les_dades_no_son_bones_no_es_fa_cap_copia_ni_es_crea_res() {
    let m = Maquina::nova("dolentes");
    assert!(m.fes(ARA).is_err());
    assert!(!m.dades().exists(), "no ha de crear les dades");

    drop(m.magatzem());
    assert!(m.fes(ARA).err().unwrap().to_string().contains("cap soci"));

    let m = Maquina::plena("versio");
    Connection::open(m.dades())
        .unwrap()
        .pragma_update(None, "user_version", 4)
        .unwrap();
    assert!(m.fes(ARA).err().unwrap().to_string().contains("versió 4"));
    assert!(m.noms().is_empty());

    let m = Maquina::plena("rompudes");
    Connection::open(m.dades())
        .unwrap()
        .execute("UPDATE socis SET nif = 'dolent' WHERE numero = 2", [])
        .unwrap();
    assert!(m.fes(ARA).is_err());
    assert!(m.noms().is_empty());
    m.sense_restes();
}

#[test]
fn una_copia_que_surt_queda_apuntada_una_sola_vegada() {
    let m = Maquina::plena("surt");
    let feta = m.fes(ARA).unwrap();
    let nom = feta.fitxer.file_name().unwrap().to_str().unwrap();
    let sortida = || {
        let mut quan = None;
        m.magatzem()
            .transaccio(false, &mut |t| {
                quan = t.copies()?[0].sortida;
                Ok(())
            })
            .unwrap();
        quan
    };
    for dolent in ["espigol-2020-01-01-000000.age", "../prova.db", "x.age", ""] {
        assert!(surt(&m.dades(), dolent, &RellotgeFix(ARA)).is_err());
    }
    assert_eq!(sortida(), None);
    surt(&m.dades(), nom, &RellotgeFix(ARA + 5)).unwrap();
    surt(&m.dades(), nom, &RellotgeFix(ARA + 9)).unwrap();
    assert_eq!(sortida(), Some(ARA + 5));
}

#[test]
fn la_clau_que_obre_no_pot_ser_a_la_maquina_i_una_de_vella_no_serveix() {
    let m = Maquina::plena("claus");
    let secreta = m.clau.to_string().expose_secret().to_owned();
    for text in [
        secreta.as_str(),
        "age1ql3z7hjy54pw3hyww5ayyfg7zqgvc7w3j2elw8zmrj2kdrxgq2qsxfxfuk",
        "",
    ] {
        fs::write(m.carpeta.join("tanca.txt"), text).unwrap();
        let error = m.fes(ARA).err().unwrap().to_string();
        assert!(text.is_empty() || !error.contains(text));
    }
    assert!(m.noms().is_empty());
}

#[test]
fn el_que_ha_caducat_desapareix_del_fitxer() {
    let m = Maquina::plena("caduca");
    // El NIF d'en Biel, abans de canviar-lo, només és al registre.
    let c = m.cataleg(ARA - 400 * DIA);
    let canvi = json!({"soci": 2, "nif": ""});
    c.executa(&aina(), Porta::Web, "soci.canvia", canvi, Mode::Desa)
        .unwrap();
    let hi_es = || {
        ["prova.db", "prova.db-wal"]
            .iter()
            .any(|f| hi_surt(&m.carpeta.join(f), "00000000T"))
    };
    m.fes(ARA - 36 * DIA).unwrap();
    assert!(hi_es(), "als 364 dies encara hi ha de ser");
    let feta = m.fes(ARA - 34 * DIA).unwrap();
    assert!(!hi_es(), "als 366 dies ja no hi ha de ser");
    m.recupera_amb(&feta.fitxer, &m.clau).unwrap();
    assert!(!hi_surt(&m.recuperada().join("dades.db"), "00000000T"));
}

#[test]
fn nomes_s_esborren_copies_si_se_n_ha_assajat_una_i_no_hi_falta_ningu() {
    let m = Maquina::plena("esborra");
    fs::write(m.copies().join("notes.txt"), "no em toquis").unwrap();
    for i in 0..30 {
        let feta = m.fes(ARA + i * DIA).unwrap();
        assert_eq!(feta.esborrades, 0, "encara no s'ha assajat");
    }
    assert_eq!(m.noms().len(), 31);

    let darrera = m.copies().join(&m.noms()[29]);
    let r = m.recupera_amb(&darrera, &m.clau).unwrap();
    let codi = json!({"codi": r.codi});
    m.cataleg(ARA)
        .executa(&aina(), Porta::Web, "copia.provada", codi, Mode::Desa)
        .unwrap();

    // Hi falta un soci: no se n'esborra cap, ni el primer dia ni el segon.
    let db = Connection::open(m.dades()).unwrap();
    db.execute_batch("PRAGMA foreign_keys = OFF; CREATE TABLE guardat AS SELECT * FROM rols; DELETE FROM rols; UPDATE registre SET soci = 1; CREATE TABLE socis_guardats AS SELECT * FROM socis WHERE numero = 2; DELETE FROM socis WHERE numero = 2;")
        .unwrap();
    for i in 30..32 {
        let feta = m.fes(ARA + i * DIA).unwrap();
        assert_eq!((feta.socis, feta.esborrades), (1, 0));
        assert!(!feta.avisos.is_empty());
    }
    db.execute_batch("INSERT INTO socis SELECT * FROM socis_guardats;")
        .unwrap();

    let feta = m.fes(ARA + 32 * DIA).unwrap();
    assert!(feta.esborrades > 0 && feta.avisos.is_empty());
    let noms = m.noms();
    assert!(noms.contains(&"notes.txt".to_owned()));
    assert!(noms.len() <= 24 && feta.fitxer.exists());
}

#[test]
fn una_copia_dolenta_no_deixa_res_a_mitges() {
    let m = Maquina::plena("espanyada");
    let feta = m.fes(ARA).unwrap();
    let bona = fs::read(&feta.fitxer).unwrap();
    let altra = m.carpeta.join("altra.age");
    let mut girada = bona.clone();
    let mig = girada.len() / 2;
    girada[mig] ^= 1;
    for contingut in [
        &bona[..bona.len() - 1],
        &bona[..bona.len() / 2],
        &girada,
        b"no",
    ] {
        fs::write(&altra, contingut).unwrap();
        let error = m.recupera_amb(&altra, &m.clau).err().unwrap();
        assert!(error.to_string().contains("espanyada"), "{error}");
        assert!(!m.recuperada().exists());
        m.sense_restes();
    }
    let error = m.recupera_amb(&feta.fitxer, &pq::Identity::generate());
    assert!(error.err().unwrap().to_string().contains("no obre"));

    fs::create_dir(m.recuperada()).unwrap();
    let resultat = recupera(&feta.fitxer, &m.recuperada(), || {
        panic!("no ha de demanar la clau si la carpeta ja hi és")
    });
    assert!(resultat.is_err());
}

#[test]
fn un_paquet_amb_coses_estranyes_no_s_obre() {
    let m = Maquina::plena("estrany");
    let paquet = |nom: &str, tipus| {
        let sobre =
            Encryptor::with_recipients([m.clau.to_public()].iter().map(|c| c as &dyn Recipient))
                .unwrap();
        let fitxer = m.carpeta.join("estrany.age");
        let sortida = fs::File::create(&fitxer).unwrap();
        let mut tar = tar::Builder::new(sobre.wrap_output(sortida).unwrap());
        let mut h = tar::Header::new_ustar();
        h.set_entry_type(tipus);
        h.set_size(0);
        h.set_mode(0o600);
        // Posat a mà: la llibreria no deixa escriure «..».
        h.as_mut_bytes()[..nom.len()].copy_from_slice(nom.as_bytes());
        if tipus == tar::EntryType::Symlink {
            h.set_link_name("/etc/hosts").unwrap();
        }
        h.set_cksum();
        tar.append(&h, std::io::empty()).unwrap();
        let mut sobre = tar.into_inner().unwrap();
        sobre.flush().unwrap();
        sobre.finish().unwrap();
        fitxer
    };
    for (nom, tipus) in [
        ("../fora.txt", tar::EntryType::Regular),
        ("/tmp/fora.txt", tar::EntryType::Regular),
        ("dades.db", tar::EntryType::Symlink),
        ("adjunts/../../fora.txt", tar::EntryType::Regular),
    ] {
        let fitxer = paquet(nom, tipus);
        assert!(m.recupera_amb(&fitxer, &m.clau).is_err(), "{nom}");
        assert!(!m.carpeta.join("fora.txt").exists());
        m.sense_restes();
    }
}

#[test]
fn les_claus_noves_serveixen_per_tancar_i_per_obrir() {
    let m = Maquina::plena("claus-noves");
    let tanca = m.carpeta.join("tanca.txt");
    let vella = fs::read(&tanca).unwrap();
    assert!(claus_noves(&tanca).is_err());
    assert_eq!(fs::read(&tanca).unwrap(), vella, "no n'ha de trepitjar cap");

    fs::remove_file(&tanca).unwrap();
    let obre = claus_noves(&tanca).unwrap();
    let feta = m.fes(ARA).unwrap();
    recupera(&feta.fitxer, &m.recuperada(), || Ok(obre.clone())).unwrap();
    assert_ne!(claus_noves(&m.carpeta.join("altra.txt")).unwrap(), obre);
}

/// El paquet i la clau de `tests/eina-oficial` són inventats, i s'han fet amb
/// `tar` i amb `age` 1.4.0, no amb aquest programa.
#[test]
fn s_obre_el_que_ha_tancat_l_eina_oficial() {
    let m = Maquina::nova("oficial");
    let mostres = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/eina-oficial");
    let clau = fs::read_to_string(mostres.join("clau-de-mentida.txt")).unwrap();
    let r = recupera(&mostres.join("copia.age"), &m.recuperada(), || Ok(clau)).unwrap();
    assert_eq!((r.socis, r.anys), (1, 0));
}
