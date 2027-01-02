use std::path::{Path, PathBuf};
use std::time::Duration;

use espigol_domini::Any;
use espigol_operacions::{Anotacio, Error, Magatzem, Transaccio};
use rusqlite::{Connection, OptionalExtension, TransactionBehavior, params};

/// La versió de les taules. Puja cada cop que canvien.
const VERSIO_TAULES: i64 = 1;
/// La versió del document JSON d'un any.
const FORMAT_ANY: i64 = 1;

const TAULES: &str = "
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
PRAGMA user_version = 1;
";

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
        match versio {
            0 => t.execute_batch(TAULES).map_err(intern)?,
            VERSIO_TAULES => {}
            altra => {
                return Err(Error::Intern(format!(
                    "el fitxer de dades és de la versió {altra}, i aquest programa només entén la {VERSIO_TAULES}"
                )));
            }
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

    fn anota(&mut self, a: &Anotacio) -> Result<(), Error> {
        self.0
            .execute(
                "INSERT INTO registre (quan, qui, porta, operacio, entrada) VALUES (?1, ?2, ?3, ?4, ?5)",
                params![a.quan, a.qui, a.porta, a.operacio, a.entrada.to_string()],
            )
            .map_err(intern)?;
        Ok(())
    }
}

fn intern(e: impl std::fmt::Display) -> Error {
    Error::Intern(e.to_string())
}
