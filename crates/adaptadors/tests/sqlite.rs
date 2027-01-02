use std::path::PathBuf;

use espigol_adaptadors::MagatzemSqlite;
use espigol_domini::{Rol, Soci};
use espigol_operacions::{Error, Magatzem};
use rusqlite::Connection;

/// Un fitxer de dades que s'esborra quan acaba la prova.
struct Fitxer(PathBuf);

impl Fitxer {
    fn nou(nom: &str) -> Self {
        let carpeta = PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
            .join(format!("sqlite-{nom}-{}", std::process::id()));
        std::fs::create_dir_all(&carpeta).unwrap();
        Self(carpeta)
    }

    fn ruta(&self) -> PathBuf {
        self.0.join("prova.db")
    }

    fn obre(&self) -> Result<MagatzemSqlite, Error> {
        MagatzemSqlite::obre(&self.ruta())
    }

    fn sql<T: rusqlite::types::FromSql>(&self, consulta: &str) -> T {
        let c = Connection::open(self.ruta()).unwrap();
        c.query_row(consulta, [], |f| f.get(0)).unwrap()
    }
}

impl Drop for Fitxer {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn soci() -> Soci {
    Soci {
        numero: 7,
        versio: 1,
        nom: "Aina".into(),
        llinatges: "Inventada".into(),
        alies: "Àngela".parse().unwrap(),
        nif: Some("12345678Z".parse().unwrap()),
        mobil: Some("600111222".parse().unwrap()),
        correu: None,
        tipus: "productor".parse().unwrap(),
        alta: "2020-02-29".parse().unwrap(),
        aportacio: Some("1234,50".parse().unwrap()),
        baixa: None,
        rols: [Rol::Comu, Rol::Administrador].into(),
    }
}

fn socis(m: &MagatzemSqlite) -> Result<Vec<Soci>, Error> {
    let mut socis = Vec::new();
    m.transaccio(false, &mut |t| {
        socis = t.socis()?;
        Ok(())
    })?;
    Ok(socis)
}

#[test]
fn una_fitxa_es_llegeix_igual_que_s_ha_desat() {
    let fitxer = Fitxer::nou("fitxa");
    let m = fitxer.obre().unwrap();
    let mut s = soci();
    m.transaccio(true, &mut |t| t.crea_soci(&s)).unwrap();
    assert_eq!(socis(&m).unwrap(), std::slice::from_ref(&s));

    s.versio = 2;
    s.mobil = None;
    s.baixa = Some("2027-01-02".parse().unwrap());
    s.rols = [Rol::Tresorer].into();
    m.transaccio(true, &mut |t| t.desa_soci(&s)).unwrap();
    assert_eq!(socis(&m).unwrap(), [s]);
}

#[test]
fn la_base_de_dades_tampoc_no_deixa_repetir_ni_ensenya_cap_dada() {
    let fitxer = Fitxer::nou("repetit");
    let m = fitxer.obre().unwrap();
    m.transaccio(true, &mut |t| t.crea_soci(&soci())).unwrap();
    let mut altre = soci();
    altre.numero = 8;
    let repetit = m
        .transaccio(true, &mut |t| t.crea_soci(&altre))
        .unwrap_err();

    Connection::open(fitxer.ruta())
        .unwrap()
        .execute("UPDATE socis SET nif = '12345678A'", [])
        .unwrap();
    let romput = socis(&m).unwrap_err();
    assert!(romput.to_string().contains("soci 7"));
    for e in [repetit, romput] {
        let text = e.to_string();
        assert!(
            !text.contains("12345678") && !text.contains("600111222"),
            "{text}"
        );
    }
}

/// Les taules tal com eren a la versió 1.
const VERSIO_1: &str = r#"
CREATE TABLE anys (numero INTEGER PRIMARY KEY, format INTEGER NOT NULL, document TEXT NOT NULL CHECK (json_valid(document))) STRICT;
CREATE TABLE registre (id INTEGER PRIMARY KEY, quan INTEGER NOT NULL, qui TEXT NOT NULL, porta TEXT NOT NULL, operacio TEXT NOT NULL, entrada TEXT NOT NULL CHECK (json_valid(entrada))) STRICT;
INSERT INTO anys VALUES (2027, 1, '{"numero":2027,"limits":{"corrent":"1.00","inversio":"2.00"}}');
INSERT INTO registre (quan, qui, porta, operacio, entrada) VALUES (5, 'Aina', 'cli', 'any.obre', '{"any":2027}');
PRAGMA user_version = 1;
"#;

#[test]
fn un_fitxer_de_la_versio_1_es_posa_al_dia_sense_perdre_res() {
    let fitxer = Fitxer::nou("versio1");
    Connection::open(fitxer.ruta())
        .unwrap()
        .execute_batch(VERSIO_1)
        .unwrap();
    for _ in 0..2 {
        let m = fitxer.obre().unwrap();
        m.transaccio(false, &mut |t| {
            assert_eq!(t.anys()?, [2027]);
            assert!(t.carrega_any(2027)?.is_some());
            assert!(t.socis()?.is_empty());
            Ok(())
        })
        .unwrap();
    }
    assert_eq!(fitxer.sql::<i64>("PRAGMA user_version"), 2);
    assert_eq!(
        fitxer.sql::<String>("SELECT quan || qui || porta || operacio || entrada FROM registre"),
        r#"5Ainacliany.obre{"any":2027}"#
    );
}

#[test]
fn si_no_es_pot_posar_al_dia_queda_com_estava() {
    let fitxer = Fitxer::nou("a-mitges");
    // Una taula que ja hi és fa fallar el pas a la versió 2.
    Connection::open(fitxer.ruta())
        .unwrap()
        .execute_batch(&format!("{VERSIO_1} CREATE TABLE rols (x INTEGER) STRICT;"))
        .unwrap();
    assert!(fitxer.obre().is_err());
    assert_eq!(fitxer.sql::<i64>("PRAGMA user_version"), 1);
    assert_eq!(
        fitxer.sql::<i64>("SELECT count(*) FROM sqlite_schema WHERE name = 'socis'"),
        0
    );
}

#[test]
fn un_fitxer_mes_nou_que_el_programa_no_s_obre() {
    let fitxer = Fitxer::nou("futur");
    Connection::open(fitxer.ruta())
        .unwrap()
        .execute_batch("PRAGMA user_version = 99")
        .unwrap();
    assert!(fitxer.obre().is_err());
}
