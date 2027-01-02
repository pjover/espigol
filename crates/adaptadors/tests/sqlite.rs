use std::path::PathBuf;

use espigol_adaptadors::{AtzarDelSistema, MagatzemSqlite};
use espigol_domini::{Rol, Soci};
use espigol_operacions::{Anotacio, Atzar, Codi, Error, Magatzem, MagatzemAcces, Passi, Valor};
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
        whatsapp: None,
        confirmat: None,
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
    let nou = Fitxer::nou("versio-nova");
    nou.obre().unwrap();
    let versio = "PRAGMA user_version";
    assert_eq!(fitxer.sql::<i64>(versio), nou.sql::<i64>(versio));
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

#[test]
fn les_entrades_es_desen_es_gasten_i_s_esborren() {
    let fitxer = Fitxer::nou("entrades");
    let m = fitxer.obre().unwrap();
    let mut s = soci();
    m.transaccio(true, &mut |t| t.crea_soci(&s)).unwrap();
    let de = "wa-1".parse().unwrap();
    let passi = |nom: &str, caduca| Passi {
        empremta: nom.into(),
        soci: 7,
        caduca,
    };
    m.transaccio_acces(true, &mut |t| {
        t.enllaca_whatsapp(7, &de)?;
        let mut codi = Codi {
            id: 0,
            empremta: "c".into(),
            de: de.clone(),
            soci: 7,
            fet: 10,
            caduca: 20,
            errors: 0,
            anullat: false,
        };
        codi.id = t.crea_codi(&codi)?;
        codi.errors = 3;
        codi.anullat = true;
        t.desa_codi(&codi)?;
        t.crea_enllac(&passi("vell", 5))?;
        t.gasta_enllacos(7)?;
        t.crea_enllac(&passi("nou", 50))?;
        t.crea_sessio(&passi("sessio", 50))
    })
    .unwrap();
    m.transaccio(true, &mut |t| {
        t.confirma_dades(7, 99)?;
        // Desar la fitxa no pot tocar ni el WhatsApp ni la confirmació.
        t.desa_soci(&s)
    })
    .unwrap();
    s.whatsapp = Some(de.clone());
    s.confirmat = Some(99);
    assert_eq!(socis(&m).unwrap(), [s]);
    m.transaccio_acces(true, &mut |t| {
        let codis = t.codis(&de)?;
        assert_eq!(
            (codis.len(), codis[0].errors, codis[0].anullat),
            (1, 3, true)
        );
        assert!(t.codis(&"wa-2".parse().unwrap())?.is_empty());
        assert!(t.enllac("vell")?.is_none() && t.enllac("nou")?.is_some());
        t.neteja(21)?;
        assert!(t.codis(&de)?.is_empty() && t.sessio("sessio")?.is_some());
        t.crea_codi(&codis[0])?;
        Ok(())
    })
    .unwrap();

    m.transaccio(true, &mut |t| t.desfes_whatsapp(7)).unwrap();
    for taula in ["codis", "enllacos", "sessions"] {
        assert_eq!(
            fitxer.sql::<i64>(&format!("SELECT count(*) FROM {taula}")),
            0
        );
    }
    assert_eq!(socis(&m).unwrap(), [soci()]);
}

#[test]
fn el_registre_sap_qui_ha_canviat_un_camp() {
    let fitxer = Fitxer::nou("canvis");
    let m = fitxer.obre().unwrap();
    m.transaccio(true, &mut |t| t.crea_soci(&soci())).unwrap();
    let c = Connection::open(fitxer.ruta()).unwrap();
    for (quan, operacio, entrada) in [
        (100, "dades.canvia", r#"{"camps":["nom","nif"]}"#),
        (200, "dades.canvia", r#"{"camps":[]}"#),
        (300, "soci.canvia", r#"{"camps":["nif"]}"#),
        (400, "any.obre", r#"{"any":2027}"#),
    ] {
        c.execute(
            "INSERT INTO registre (quan, qui, porta, operacio, soci, entrada) VALUES (?1, 'x', 'web', ?2, 7, ?3)",
            rusqlite::params![quan, operacio, entrada],
        )
        .unwrap();
    }
    m.transaccio(false, &mut |t| {
        let canvis = t.darrers_canvis("dades.canvia", "nif", 100)?;
        assert_eq!(canvis.into_iter().collect::<Vec<_>>(), [(7, 100)]);
        assert!(t.darrers_canvis("dades.canvia", "nif", 101)?.is_empty());
        Ok(())
    })
    .unwrap();
}

#[test]
fn l_atzar_no_es_repeteix() {
    let (mut a, mut b) = ([0; 32], [0; 32]);
    AtzarDelSistema.omple(&mut a).unwrap();
    AtzarDelSistema.omple(&mut b).unwrap();
    assert_ne!(a, b);
}

#[test]
fn el_registre_torna_els_valors_i_sap_quines_linies_son_velles() {
    let fitxer = Fitxer::nou("registre");
    Connection::open(fitxer.ruta())
        .unwrap()
        .execute_batch(VERSIO_1)
        .unwrap();
    let m = fitxer.obre().unwrap();
    let valor = |camp: &str, abans: Option<&str>, personal| Valor {
        camp: camp.into(),
        abans: abans.map(Into::into),
        ara: Some("nou".into()),
        personal,
    };
    let valors = vec![
        valor("nom", Some("vell"), false),
        valor("alies", None, true),
    ];
    m.transaccio(true, &mut |t| {
        t.crea_soci(&soci())?;
        t.anota(&Anotacio {
            quan: 9,
            qui: "Aina".into(),
            qui_soci: Some(7),
            porta: "web",
            operacio: "soci.canvia",
            soci: Some((7, "Àngela".into())),
            entrada: serde_json::json!({}),
            valors: valors.clone(),
        })
    })
    .unwrap();
    m.transaccio(false, &mut |t| {
        let linies = t.linies(None, None, 10)?;
        assert_eq!(linies.iter().map(|l| l.id).collect::<Vec<_>>(), [2, 1]);
        assert!(linies[0].amb_valors && linies[0].valors == valors);
        assert!(!linies[1].amb_valors && linies[1].valors.is_empty());
        assert_eq!(t.linies(Some(7), None, 10)?.len(), 1);
        assert_eq!(t.linies(None, Some(2), 10)?[0].id, 1);
        assert_eq!(t.linies(None, None, 1)?.len(), 1);
        Ok(())
    })
    .unwrap();
}
