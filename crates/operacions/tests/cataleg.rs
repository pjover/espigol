use espigol_operacions::proves::{cataleg, persona};
use espigol_operacions::{Error, Mode, Porta, Qui, Rol};
use serde_json::{Value, json};

fn entrada() -> Value {
    json!({"any": 2027, "corrent": "1000.10", "inversio": "2000"})
}

#[test]
fn obrir_desa_l_any_i_apunta_qui_ho_ha_fet() {
    let (c, magatzem) = cataleg();
    let admin = persona("Aina", Rol::Administrador);
    let obert = c
        .executa(&admin, Porta::Cli, "any.obre", entrada(), Mode::Desa)
        .unwrap();
    assert!(obert.desat);

    let vist = c
        .executa(
            &admin,
            Porta::Web,
            "any.mostra",
            json!({"any": 2027}),
            Mode::Desa,
        )
        .unwrap();
    assert_eq!(vist.dades, obert.dades);
    assert_eq!(vist.dades["limits"]["corrent"], "1000.10");
    assert!(!vist.desat);

    let registre = magatzem.registre();
    assert_eq!(registre.len(), 1, "consultar no s'apunta");
    assert_eq!(
        (registre[0].qui.as_str(), registre[0].porta),
        ("Aina", "cli")
    );
    assert_eq!(
        (registre[0].operacio, registre[0].quan),
        ("any.obre", 1_000)
    );
}

#[test]
fn simular_dona_el_mateix_resultat_i_no_desa_res() {
    let (c, magatzem) = cataleg();
    let admin = persona("Aina", Rol::Administrador);
    let simulat = c
        .executa(&admin, Porta::Cli, "any.obre", entrada(), Mode::Simula)
        .unwrap();
    assert!(!simulat.desat);
    assert!(magatzem.registre().is_empty());
    assert!(matches!(
        c.executa(
            &admin,
            Porta::Cli,
            "any.mostra",
            json!({"any": 2027}),
            Mode::Simula
        ),
        Err(Error::NoTrobat(_))
    ));
    let desat = c
        .executa(&admin, Porta::Cli, "any.obre", entrada(), Mode::Desa)
        .unwrap();
    assert_eq!(desat.dades, simulat.dades);
}

#[test]
fn un_any_no_s_obre_dos_cops() {
    let (c, magatzem) = cataleg();
    let admin = persona("Aina", Rol::Administrador);
    c.executa(&admin, Porta::Cli, "any.obre", entrada(), Mode::Desa)
        .unwrap();
    for mode in [Mode::Simula, Mode::Desa] {
        assert!(matches!(
            c.executa(&admin, Porta::Cli, "any.obre", entrada(), mode),
            Err(Error::Regla(_))
        ));
    }
    assert_eq!(magatzem.registre().len(), 1);
}

#[test]
fn un_soci_no_pot_obrir_cap_any() {
    let (c, _) = cataleg();
    let soci = persona("Biel", Rol::SociProductor);
    for mode in [Mode::Simula, Mode::Desa] {
        assert!(matches!(
            c.executa(&soci, Porta::Web, "any.obre", entrada(), mode),
            Err(Error::SensePermis(_))
        ));
    }
}

#[test]
fn un_agent_simula_canvis_de_doblers_pero_no_els_desa() {
    let (c, magatzem) = cataleg();
    assert!(
        c.executa(&Qui::Agent, Porta::Mcp, "any.obre", entrada(), Mode::Simula)
            .is_ok()
    );
    assert!(matches!(
        c.executa(&Qui::Agent, Porta::Mcp, "any.obre", entrada(), Mode::Desa),
        Err(Error::SensePermis(_))
    ));
    assert!(magatzem.registre().is_empty());
}

#[test]
fn diu_que_hi_falta_i_que_hi_sobra() {
    let (c, _) = cataleg();
    let admin = persona("Aina", Rol::Administrador);
    for (entrada, esperat) in [
        (json!({"any": 2027, "corrent": "1"}), "falta «inversio»"),
        (json!({"any": 2027, "extra": 1}), "falta «corrent»"),
        (
            json!({"any": 2027, "corrent": "1", "inversio": "1", "extra": 1}),
            "no hi ha cap dada que es digui «extra»",
        ),
    ] {
        let error = c
            .executa(&admin, Porta::Cli, "any.obre", entrada, Mode::Desa)
            .unwrap_err();
        assert_eq!(error.to_string(), esperat);
    }
    // Un import com a nombre JSON podria haver perdut cèntims.
    let amb_nombre = json!({"any": 2027, "corrent": 0.1, "inversio": "1"});
    assert!(matches!(
        c.executa(&admin, Porta::Cli, "any.obre", amb_nombre, Mode::Desa),
        Err(Error::DadesIncorrectes(_))
    ));
}
