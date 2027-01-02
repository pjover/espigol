use std::collections::{BTreeSet, HashMap};
use std::path::{Path, PathBuf};
use std::str::FromStr;
use std::time::Duration;

use espigol_domini::{Any, Rol, Soci};
use espigol_operacions::{Anotacio, Error, Magatzem, Transaccio};
use rusqlite::types::Value;
use rusqlite::{Connection, OptionalExtension, TransactionBehavior, params};

/// La versió de les taules. Puja cada cop que canvien.
const VERSIO_TAULES: i64 = 2;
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
    // `whatsapp` i `confirmat` són buits fins que els socis puguin entrar.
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
        let mut connexio = magatzem.connecta()?;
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

    fn connecta(&self) -> Result<Connection, Error> {
        let connexio = Connection::open(&self.fitxer)
            .map_err(|e| Error::Intern(format!("no puc obrir {}: {e}", self.fitxer.display())))?;
        connexio
            .busy_timeout(Duration::from_secs(5))
            .map_err(intern)?;
        Ok(connexio)
    }
}

impl Magatzem for MagatzemSqlite {
    fn transaccio(
        &self,
        desa: bool,
        feina: &mut dyn FnMut(&mut dyn Transaccio) -> Result<(), Error>,
    ) -> Result<(), Error> {
        let mut connexio = self.connecta()?;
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
                "SELECT numero, versio, nom, llinatges, alies, nif, mobil, correu, tipus, alta, aportacio, baixa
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

    fn anota(&mut self, a: &Anotacio) -> Result<(), Error> {
        self.0
            .execute(
                "INSERT INTO registre (quan, qui, qui_soci, porta, operacio, soci, soci_alies, entrada)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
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
        Ok(())
    }
}

impl EnCurs<'_> {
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
        })
    }
}

/// No diu per què: hi podria sortir una dada personal.
fn fitxa_rompuda(numero: u32) -> Error {
    Error::Intern(format!("la fitxa del soci {numero} no es pot llegir"))
}

fn intern(e: impl std::fmt::Display) -> Error {
    Error::Intern(e.to_string())
}
