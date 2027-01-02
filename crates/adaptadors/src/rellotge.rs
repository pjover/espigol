use std::time::{SystemTime, UNIX_EPOCH};

use espigol_operacions::Rellotge;

pub struct RellotgeDelSistema;

impl Rellotge for RellotgeDelSistema {
    fn ara(&self) -> i64 {
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |d| d.as_secs().try_into().unwrap_or(i64::MAX))
    }
}
