use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::path::{Path, PathBuf};
use std::str::FromStr;
use std::time::Duration;

use espigol_domini::{Any, IdentificadorWhatsApp, Rol, Soci};
use espigol_operacions::{
    Anotacio, Codi, Copia, Error, Linia, Magatzem, MagatzemAcces, Passi, Registre, Transaccio,
    TransaccioAcces, Valor,
};
use rusqlite::types::Value;
use rusqlite::{Connection, OpenFlags, OptionalExtension, TransactionBehavior, params};

/// La versió de les taules. Puja cada cop que canvien.
pub(crate) const VERSIO_TAULES: i64 = 6;
/// La versió del document JSON d'un any.
const FORMAT_ANY: i64 = 1;

/// Un pas per versió: el primer fa les taules de la versió 1, i cada un dels
/// altres les posa al dia des de l'anterior.
const PASSOS: [&str; VERSIO_TAULES as usize] = [
    "
CREATE TABLE anys (
    numero   INTEGER PRIMARY KEY,
    format   INTEGER NOT NULL,
    document TEXT NOT NULL CHECK (json_valid(document))
) STRICT;
CREATE TABLE registre (
    id       INTEGER PRIMARY KEY,
    quan     INTEGER NOT NULL,
    qui      TEXT NOT NULL,
    porta    TEXT NOT NULL,
    operacio TEXT NOT NULL,
    entrada  TEXT NOT NULL CHECK (json_valid(entrada))
) STRICT;
",
    "
CREATE TABLE socis (
    numero     INTEGER PRIMARY KEY,
    versio     INTEGER NOT NULL,
    nom        TEXT NOT NULL,
    llinatges  TEXT NOT NULL,
    alies      TEXT NOT NULL,
    alies_clau TEXT NOT NULL UNIQUE,
    nif        TEXT UNIQUE,
    mobil      TEXT UNIQUE,
    correu     TEXT,
    tipus      TEXT NOT NULL,
    alta       TEXT NOT NULL,
    aportacio  TEXT,
    baixa      TEXT,
    whatsapp   TEXT UNIQUE,
    confirmat  INTEGER
) STRICT;
CREATE TABLE rols (
    soci INTEGER NOT NULL REFERENCES socis (numero),
    rol  TEXT NOT NULL,
    PRIMARY KEY (soci, rol)
) STRICT;
ALTER TABLE registre ADD COLUMN qui_soci INTEGER REFERENCES socis (numero);
ALTER TABLE registre ADD COLUMN soci INTEGER REFERENCES socis (numero);
ALTER TABLE registre ADD COLUMN soci_alies TEXT;
",
    "
CREATE TABLE codis (
    id       INTEGER PRIMARY KEY,
    empremta TEXT NOT NULL,
    whatsapp TEXT NOT NULL,
    soci     INTEGER NOT NULL REFERENCES socis (numero),
    fet      INTEGER NOT NULL,
    caduca   INTEGER NOT NULL,
    errors   INTEGER NOT NULL,
    anullat  INTEGER NOT NULL
) STRICT;
CREATE TABLE enllacos (
    empremta TEXT PRIMARY KEY,
    soci     INTEGER NOT NULL REFERENCES socis (numero),
    caduca   INTEGER NOT NULL,
    gastat   INTEGER NOT NULL DEFAULT 0
) STRICT;
CREATE TABLE sessions (
    empremta TEXT PRIMARY KEY,
    soci     INTEGER NOT NULL REFERENCES socis (numero),
    caduca   INTEGER NOT NULL
) STRICT;
",
    "
ALTER TABLE registre ADD COLUMN amb_valors INTEGER NOT NULL DEFAULT 0;
CREATE TABLE registre_valors (
    apunt    INTEGER NOT NULL REFERENCES registre (id),
    camp     TEXT NOT NULL,
    abans    TEXT,
    ara      TEXT,
    personal INTEGER NOT NULL,
    PRIMARY KEY (apunt, camp)
) STRICT;
",
    "
CREATE TABLE copies (
    quan          INTEGER PRIMARY KEY,
    socis         INTEGER NOT NULL,
    anys          INTEGER NOT NULL,
    clau          TEXT NOT NULL,
    codi_empremta TEXT NOT NULL,
    assajada      INTEGER
) STRICT;
CREATE TABLE recuperada (
    unica    INTEGER PRIMARY KEY CHECK (unica = 1),
    copia_de INTEGER NOT NULL
) STRICT;
",
    "ALTER TABLE copies ADD COLUMN sortida INTEGER;",
];

/// Les dades, en un fitxer SQLite. Obre una connexió per a cada transacció:
/// així es pot consultar mentre un altre programa desa.
pub struct MagatzemSqlite {
    fitxer: PathBuf,
}

impl MagatzemSqlite {
    /// Obre el fitxer, i el crea si no hi és.
    pub fn obre(fitxer: &Path) -> Result<Self, Error> {
        let magatzem = Self {
            fitxer: fitxer.to_owned(),
        };
        let mut connexio = magatzem.connecta(true)?;
        connexio
            .pragma_update(None, "journal_mode", "WAL")
            .map_err(intern)?;
        let t = connexio
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(intern)?;
        let versio: i64 = t
            .pragma_query_value(None, "user_version", |fila| fila.get(0))
            .map_err(intern)?;
        let pendents = usize::try_from(versio)
            .ok()
            .and_then(|fets| PASSOS.get(fets..))
            .ok_or_else(|| {
                Error::Intern(format!(
                    "el fitxer de dades és de la versió {versio}, i aquest programa només entén fins a la {VERSIO_TAULES}"
                ))
            })?;
        if !pendents.is_empty() {
            for pas in pendents {
                t.execute_batch(pas).map_err(intern)?;
            }
            t.pragma_update(None, "user_version", VERSIO_TAULES)
                .map_err(intern)?;
        }
        t.commit().map_err(intern)?;
        Ok(magatzem)
    }

    /// Obre un fitxer que ja hi ha de ser, sense crear-lo ni tocar-ne les
    /// taules.
    pub fn obre_existent(fitxer: &Path) -> Result<Self, Error> {
        if !fitxer.is_file() {
            return Err(Error::NoTrobat(format!(
                "no hi ha cap fitxer de dades a {}",
                fitxer.display()
            )));
        }
        let magatzem = Self {
            fitxer: fitxer.to_owned(),
        };
        let versio: i64 = magatzem
            .connecta(false)?
            .pragma_query_value(None, "user_version", |fila| fila.get(0))
            .map_err(intern)?;
        if versio != VERSIO_TAULES {
            return Err(Error::Regla(format!(
                "el fitxer de dades és de la versió {versio}, i aquest programa fa servir la {VERSIO_TAULES}"
            )));
        }
        Ok(magatzem)
    }

    /// Només crea el fitxer el primer cop. Després, si no hi és, ha de fallar:
    /// unes dades buides semblarien bones.
    pub(crate) fn connecta(&self, crea: bool) -> Result<Connection, Error> {
        let mut com = OpenFlags::default();
        com.set(OpenFlags::SQLITE_OPEN_CREATE, crea);
        let connexio = Connection::open_with_flags(&self.fitxer, com)
            .map_err(|e| Error::Intern(format!("no puc obrir {}: {e}", self.fitxer.display())))?;
        connexio
            .busy_timeout(Duration::from_secs(5))
            .map_err(intern)?;
        // El que s'esborra ha de desaparèixer també del fitxer.
        connexio
            .pragma_update(None, "secure_delete", true)
            .map_err(intern)?;
        Ok(connexio)
    }
}

impl MagatzemSqlite {
    fn en_una_transaccio(
        &self,
        desa: bool,
        feina: impl FnOnce(&mut EnCurs) -> Result<(), Error>,
    ) -> Result<(), Error> {
        let mut connexio = self.connecta(false)?;
        // Qui ha de desar fa cua des del principi: el que llegeix no pot
        // canviar abans que acabi.
        let comportament = if desa {
            TransactionBehavior::Immediate
        } else {
            TransactionBehavior::Deferred
        };
        let t = connexio
            .transaction_with_behavior(comportament)
            .map_err(intern)?;
        feina(&mut EnCurs(&t))?;
        // Sense `commit`, SQLite ho desfà tot.
        if desa {
            t.commit().map_err(intern)?;
        }
        Ok(())
    }
}

impl Magatzem for MagatzemSqlite {
    fn transaccio(
        &self,
        desa: bool,
        feina: &mut dyn FnMut(&mut dyn Transaccio) -> Result<(), Error>,
    ) -> Result<(), Error> {
        self.en_una_transaccio(desa, |t| feina(t))
    }
}

impl MagatzemAcces for MagatzemSqlite {
    fn transaccio_acces(
        &self,
        desa: bool,
        feina: &mut dyn FnMut(&mut dyn TransaccioAcces) -> Result<(), Error>,
    ) -> Result<(), Error> {
        self.en_una_transaccio(desa, |t| feina(t))
    }
}

struct EnCurs<'a>(&'a rusqlite::Transaction<'a>);

impl Transaccio for EnCurs<'_> {
    fn anys(&mut self) -> Result<Vec<u16>, Error> {
        self.0
            .prepare("SELECT numero FROM anys ORDER BY numero DESC")
            .and_then(|mut c| c.query_map([], |fila| fila.get(0))?.collect())
            .map_err(intern)
    }

    fn carrega_any(&mut self, numero: u16) -> Result<Option<Any>, Error> {
        let fila: Option<(i64, String)> = self
            .0
            .query_row(
                "SELECT format, document FROM anys WHERE numero = ?1",
                [numero],
                |fila| Ok((fila.get(0)?, fila.get(1)?)),
            )
            .optional()
            .map_err(intern)?;
        let Some((format, document)) = fila else {
            return Ok(None);
        };
        let romput = |motiu: String| {
            Error::Intern(format!(
                "les dades de l'any {numero} no es poden llegir: {motiu}"
            ))
        };
        if format != FORMAT_ANY {
            return Err(romput(format!("el format {format} no es coneix")));
        }
        let any: Any = serde_json::from_str(&document).map_err(|e| romput(e.to_string()))?;
        any.comprova().map_err(|e| romput(e.to_string()))?;
        if any.numero() != numero {
            return Err(romput(format!("el document és de l'any {}", any.numero())));
        }
        Ok(Some(any))
    }

    fn crea_any(&mut self, any: &Any) -> Result<(), Error> {
        let document = serde_json::to_string(any).map_err(intern)?;
        self.0
            .execute(
                "INSERT INTO anys (numero, format, document) VALUES (?1, ?2, ?3)",
                params![any.numero(), FORMAT_ANY, document],
            )
            .map_err(intern)?;
        Ok(())
    }

    fn crea_soci(&mut self, s: &Soci) -> Result<(), Error> {
        self.0
            .execute(
                "INSERT INTO socis (numero, versio, nom, llinatges, alies, alies_clau, nif, mobil, correu, tipus, alta, aportacio, baixa)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13)",
                rusqlite::params_from_iter(valors(s)?),
            )
            .map_err(intern)?;
        self.desa_rols(s)
    }

    fn desa_soci(&mut self, s: &Soci) -> Result<(), Error> {
        let canviades = self
            .0
            .execute(
                "UPDATE socis SET versio = ?2, nom = ?3, llinatges = ?4, alies = ?5, alies_clau = ?6, nif = ?7,
                 mobil = ?8, correu = ?9, tipus = ?10, alta = ?11, aportacio = ?12, baixa = ?13 WHERE numero = ?1",
                rusqlite::params_from_iter(valors(s)?),
            )
            .map_err(intern)?;
        if canviades != 1 {
            return Err(intern("la fitxa que s'ha de desar no hi és"));
        }
        self.desa_rols(s)
    }

    fn confirma_dades(&mut self, soci: u32, quan: i64) -> Result<(), Error> {
        self.fes(
            "UPDATE socis SET confirmat = ?2 WHERE numero = ?1",
            params![soci, quan],
        )
    }

    fn darrers_canvis(
        &mut self,
        operacio: &str,
        camp: &str,
        des_de: i64,
    ) -> Result<BTreeMap<u32, i64>, Error> {
        self.0
            .prepare(
                "SELECT r.soci, max(r.quan) FROM registre r, json_each(r.entrada, '$.camps') c
                 WHERE r.operacio = ?1 AND c.value = ?2 AND r.quan >= ?3 AND r.soci IS NOT NULL
                 GROUP BY r.soci",
            )
            .and_then(|mut c| {
                c.query_map(params![operacio, camp, des_de], |f| {
                    Ok((f.get(0)?, f.get(1)?))
                })?
                .collect()
            })
            .map_err(intern)
    }

    fn linies(
        &mut self,
        soci: Option<u32>,
        abans_de: Option<i64>,
        quantes: usize,
    ) -> Result<Vec<Linia>, Error> {
        let llegeix = || -> rusqlite::Result<Vec<Linia>> {
            let mut linies: Vec<Linia> = self
                .0
                .prepare(
                    "SELECT id, quan, qui, porta, operacio, soci, coalesce(soci_alies, ''), amb_valors FROM registre
                     WHERE (?1 IS NULL OR soci = ?1) AND (?2 IS NULL OR id < ?2) ORDER BY id DESC LIMIT ?3",
                )?
                .query_map(params![soci, abans_de, quantes as i64], |f| {
                    let soci: Option<u32> = f.get(5)?;
                    let alies = f.get(6)?;
                    Ok(Linia {
                        id: f.get(0)?,
                        quan: f.get(1)?,
                        qui: f.get(2)?,
                        porta: f.get(3)?,
                        operacio: f.get(4)?,
                        soci: soci.map(|numero| (numero, alies)),
                        amb_valors: f.get(7)?,
                        valors: Vec::new(),
                    })
                })?
                .collect::<Result<_, _>>()?;
            let mut valors = self.0.prepare(
                "SELECT camp, abans, ara, personal FROM registre_valors WHERE apunt = ?1 ORDER BY rowid",
            )?;
            for linia in &mut linies {
                linia.valors = valors
                    .query_map([linia.id], |f| {
                        Ok(Valor {
                            camp: f.get(0)?,
                            abans: f.get(1)?,
                            ara: f.get(2)?,
                            personal: f.get(3)?,
                        })
                    })?
                    .collect::<Result<_, _>>()?;
            }
            Ok(linies)
        };
        llegeix().map_err(intern)
    }

    fn copies(&mut self) -> Result<Vec<Copia>, Error> {
        self.0
            .prepare(
                "SELECT quan, socis, anys, clau, codi_empremta, assajada, sortida FROM copies ORDER BY quan",
            )
            .and_then(|mut c| {
                c.query_map([], |f| {
                    Ok(Copia {
                        quan: f.get(0)?,
                        socis: f.get::<_, u32>(1)? as usize,
                        anys: f.get::<_, u32>(2)? as usize,
                        clau: f.get(3)?,
                        codi_empremta: f.get(4)?,
                        assajada: f.get(5)?,
                        sortida: f.get(6)?,
                    })
                })?
                .collect()
            })
            .map_err(intern)
    }

    fn desa_copia(&mut self, c: &Copia) -> Result<(), Error> {
        self.fes(
            "INSERT OR REPLACE INTO copies (quan, socis, anys, clau, codi_empremta, assajada, sortida) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            params![c.quan, c.socis as i64, c.anys as i64, c.clau, c.codi_empremta, c.assajada, c.sortida],
        )
    }

    fn treu_recuperada(&mut self) -> Result<(), Error> {
        self.fes("DELETE FROM recuperada", [])
    }
}

impl Registre for EnCurs<'_> {
    fn socis(&mut self) -> Result<Vec<Soci>, Error> {
        let mut rols: HashMap<u32, BTreeSet<Rol>> = HashMap::new();
        let files: Vec<(u32, String)> = self
            .0
            .prepare("SELECT soci, rol FROM rols")
            .and_then(|mut c| c.query_map([], |f| Ok((f.get(0)?, f.get(1)?)))?.collect())
            .map_err(intern)?;
        for (soci, rol) in files {
            let rol = rol.parse().map_err(|_| fitxa_rompuda(soci))?;
            rols.entry(soci).or_default().insert(rol);
        }
        let files: Vec<FilaSoci> = self
            .0
            .prepare(
                "SELECT numero, versio, nom, llinatges, alies, nif, mobil, correu, tipus, alta, aportacio, baixa, whatsapp, confirmat
                 FROM socis ORDER BY numero",
            )
            .and_then(|mut c| c.query_map([], FilaSoci::llegeix)?.collect())
            .map_err(intern)?;
        files
            .into_iter()
            .map(|f| {
                let numero = f.numero;
                let rols = rols.remove(&numero).unwrap_or_default();
                f.soci(rols).ok_or_else(|| fitxa_rompuda(numero))
            })
            .collect()
    }

    fn desfes_whatsapp(&mut self, soci: u32) -> Result<(), Error> {
        for ordre in [
            "UPDATE socis SET whatsapp = NULL, confirmat = NULL WHERE numero = ?1",
            "DELETE FROM codis WHERE soci = ?1",
            "DELETE FROM enllacos WHERE soci = ?1",
            "DELETE FROM sessions WHERE soci = ?1",
        ] {
            self.fes(ordre, [soci])?;
        }
        Ok(())
    }

    fn recuperada(&mut self) -> Result<Option<i64>, Error> {
        self.0
            .query_row("SELECT copia_de FROM recuperada", [], |f| f.get(0))
            .optional()
            .map_err(intern)
    }

    fn anota(&mut self, a: &Anotacio) -> Result<(), Error> {
        self.0
            .execute(
                "INSERT INTO registre (quan, qui, qui_soci, porta, operacio, soci, soci_alies, entrada, amb_valors)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, 1)",
                params![
                    a.quan,
                    a.qui,
                    a.qui_soci,
                    a.porta,
                    a.operacio,
                    a.soci.as_ref().map(|(numero, _)| numero),
                    a.soci.as_ref().map(|(_, alies)| alies),
                    a.entrada.to_string()
                ],
            )
            .map_err(intern)?;
        let apunt = self.0.last_insert_rowid();
        for v in &a.valors {
            self.fes(
                "INSERT INTO registre_valors (apunt, camp, abans, ara, personal) VALUES (?1, ?2, ?3, ?4, ?5)",
                params![apunt, v.camp, v.abans, v.ara, v.personal],
            )?;
        }
        Ok(())
    }
}

impl TransaccioAcces for EnCurs<'_> {
    fn enllaca_whatsapp(&mut self, soci: u32, de: &IdentificadorWhatsApp) -> Result<(), Error> {
        self.fes(
            "UPDATE socis SET whatsapp = ?2 WHERE numero = ?1",
            params![soci, de.revela()],
        )
    }

    fn codis(&mut self, de: &IdentificadorWhatsApp) -> Result<Vec<Codi>, Error> {
        self.0
            .prepare(
                "SELECT id, empremta, soci, fet, caduca, errors, anullat
                 FROM codis WHERE whatsapp = ?1 ORDER BY id",
            )
            .and_then(|mut c| {
                c.query_map([de.revela()], |f| {
                    Ok(Codi {
                        id: f.get(0)?,
                        empremta: f.get(1)?,
                        de: de.clone(),
                        soci: f.get(2)?,
                        fet: f.get(3)?,
                        caduca: f.get(4)?,
                        errors: f.get(5)?,
                        anullat: f.get(6)?,
                    })
                })?
                .collect()
            })
            .map_err(intern)
    }

    fn crea_codi(&mut self, c: &Codi) -> Result<i64, Error> {
        self.fes(
            "INSERT INTO codis (empremta, whatsapp, soci, fet, caduca, errors, anullat)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            params![
                c.empremta,
                c.de.revela(),
                c.soci,
                c.fet,
                c.caduca,
                c.errors,
                c.anullat
            ],
        )?;
        Ok(self.0.last_insert_rowid())
    }

    fn desa_codi(&mut self, c: &Codi) -> Result<(), Error> {
        self.fes(
            "UPDATE codis SET errors = ?2, anullat = ?3 WHERE id = ?1",
            params![c.id, c.errors, c.anullat],
        )
    }

    fn esborra_codi(&mut self, id: i64) -> Result<(), Error> {
        self.fes("DELETE FROM codis WHERE id = ?1", [id])
    }

    fn crea_enllac(&mut self, e: &Passi) -> Result<(), Error> {
        self.fes(
            "INSERT INTO enllacos (empremta, soci, caduca) VALUES (?1, ?2, ?3)",
            params![e.empremta, e.soci, e.caduca],
        )
    }

    fn enllac(&mut self, empremta: &str) -> Result<Option<Passi>, Error> {
        self.passi(
            "SELECT empremta, soci, caduca FROM enllacos WHERE empremta = ?1 AND gastat = 0",
            empremta,
        )
    }

    fn gasta_enllacos(&mut self, soci: u32) -> Result<(), Error> {
        self.fes("UPDATE enllacos SET gastat = 1 WHERE soci = ?1", [soci])
    }

    fn crea_sessio(&mut self, s: &Passi) -> Result<(), Error> {
        self.fes(
            "INSERT INTO sessions (empremta, soci, caduca) VALUES (?1, ?2, ?3)",
            params![s.empremta, s.soci, s.caduca],
        )
    }

    fn sessio(&mut self, empremta: &str) -> Result<Option<Passi>, Error> {
        self.passi(
            "SELECT empremta, soci, caduca FROM sessions WHERE empremta = ?1",
            empremta,
        )
    }

    fn esborra_sessio(&mut self, empremta: &str) -> Result<(), Error> {
        self.fes("DELETE FROM sessions WHERE empremta = ?1", [empremta])
    }

    fn neteja(&mut self, abans: i64) -> Result<(), Error> {
        for ordre in [
            "DELETE FROM codis WHERE caduca < ?1",
            "DELETE FROM enllacos WHERE caduca < ?1",
            "DELETE FROM sessions WHERE caduca < ?1",
        ] {
            self.fes(ordre, [abans])?;
        }
        Ok(())
    }
}

impl EnCurs<'_> {
    fn fes(&self, ordre: &str, valors: impl rusqlite::Params) -> Result<(), Error> {
        self.0.execute(ordre, valors).map(drop).map_err(intern)
    }

    fn passi(&self, consulta: &str, empremta: &str) -> Result<Option<Passi>, Error> {
        self.0
            .query_row(consulta, [empremta], |f| {
                Ok(Passi {
                    empremta: f.get(0)?,
                    soci: f.get(1)?,
                    caduca: f.get(2)?,
                })
            })
            .optional()
            .map_err(intern)
    }

    fn desa_rols(&mut self, s: &Soci) -> Result<(), Error> {
        self.0
            .execute("DELETE FROM rols WHERE soci = ?1", [s.numero])
            .map_err(intern)?;
        for rol in &s.rols {
            self.0
                .execute(
                    "INSERT INTO rols (soci, rol) VALUES (?1, ?2)",
                    params![s.numero, rol.codi()],
                )
                .map_err(intern)?;
        }
        Ok(())
    }
}

/// Els valors d'una fitxa, en l'ordre en què els demanen les ordres de desar.
fn valors(s: &Soci) -> Result<Vec<Value>, Error> {
    let text = |t: &str| Value::Text(t.to_owned());
    let potser = |t: Option<&str>| t.map_or(Value::Null, text);
    // L'import es desa com en un document JSON, sense separar els milers.
    let aportacio = match s.aportacio.map(serde_json::to_value).transpose() {
        Ok(valor) => potser(valor.as_ref().and_then(|v| v.as_str())),
        Err(e) => return Err(intern(e)),
    };
    Ok(vec![
        Value::Integer(s.numero.into()),
        Value::Integer(s.versio.into()),
        text(&s.nom),
        text(&s.llinatges),
        text(s.alies.text()),
        text(&s.alies.clau()),
        potser(s.nif.as_ref().map(|d| d.revela())),
        potser(s.mobil.as_ref().map(|d| d.revela())),
        potser(s.correu.as_ref().map(|d| d.revela())),
        text(s.tipus.codi()),
        text(&s.alta.iso()),
        aportacio,
        potser(s.baixa.map(|d| d.iso()).as_deref()),
    ])
}

/// Una fila de la taula `socis`, encara sense comprovar.
struct FilaSoci {
    numero: u32,
    versio: u32,
    nom: String,
    llinatges: String,
    alies: String,
    nif: Option<String>,
    mobil: Option<String>,
    correu: Option<String>,
    tipus: String,
    alta: String,
    aportacio: Option<String>,
    baixa: Option<String>,
    whatsapp: Option<String>,
    confirmat: Option<i64>,
}

impl FilaSoci {
    fn llegeix(f: &rusqlite::Row) -> rusqlite::Result<Self> {
        Ok(Self {
            numero: f.get(0)?,
            versio: f.get(1)?,
            nom: f.get(2)?,
            llinatges: f.get(3)?,
            alies: f.get(4)?,
            nif: f.get(5)?,
            mobil: f.get(6)?,
            correu: f.get(7)?,
            tipus: f.get(8)?,
            alta: f.get(9)?,
            aportacio: f.get(10)?,
            baixa: f.get(11)?,
            whatsapp: f.get(12)?,
            confirmat: f.get(13)?,
        })
    }

    /// La fitxa, si tot el que hi ha està ben escrit.
    fn soci(self, rols: BTreeSet<Rol>) -> Option<Soci> {
        fn potser<T: FromStr>(text: Option<String>) -> Option<Option<T>> {
            text.map(|t| t.parse().ok())
                .map_or(Some(None), |v| v.map(Some))
        }
        Some(Soci {
            numero: self.numero,
            versio: self.versio,
            nom: self.nom,
            llinatges: self.llinatges,
            alies: self.alies.parse().ok()?,
            nif: potser(self.nif)?,
            mobil: potser(self.mobil)?,
            correu: potser(self.correu)?,
            tipus: self.tipus.parse().ok()?,
            alta: self.alta.parse().ok()?,
            aportacio: potser(self.aportacio)?,
            baixa: potser(self.baixa)?,
            rols,
            whatsapp: potser(self.whatsapp)?,
            confirmat: self.confirmat,
        })
    }
}

/// No diu per què: hi podria sortir una dada personal.
fn fitxa_rompuda(numero: u32) -> Error {
    Error::Intern(format!("la fitxa del soci {numero} no es pot llegir"))
}

pub(crate) fn intern(e: impl std::fmt::Display) -> Error {
    Error::Intern(e.to_string())
}
