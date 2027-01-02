//! Entrar: el xat, els codis, els enllaços i les sessions.

use std::sync::atomic::Ordering;

use espigol_domini::{IdentificadorWhatsApp, Telefon};
use espigol_operacions::proves::{Entrada, entrada, persona, soci};
use espigol_operacions::{Error, Identitat, Mode, Porta, Qui, Rol, TipusSoci};
use serde_json::{Value, json};

const MINUT: i64 = 60;
const DIA: i64 = 24 * 60 * MINUT;
const BIEL: &str = "600111222";
const TOMEU: &str = "600333444";

fn correu(qui: &str) -> String {
    format!("{qui}{}prova.example", '@')
}

/// N'Aina (1) és administradora, en Biel (2) i en Tomeu (3), productors, i na
/// Marga (4), patrocinadora sense cap rol.
fn amb_socis() -> Entrada {
    let e = entrada();
    e.magatzem.posa_sessio(soci(
        1,
        "Aina",
        TipusSoci::Patrocinador,
        &[Rol::Administrador],
    ));
    for (n, alies, tipus, mobil) in [
        (2, "Biel", TipusSoci::Productor, BIEL),
        (3, "Tomeu", TipusSoci::Productor, TOMEU),
        (4, "Marga", TipusSoci::Patrocinador, "600555666"),
    ] {
        let mut s = soci(n, alies, tipus, &[]);
        s.mobil = Some(mobil.parse().unwrap());
        s.correu = Some(correu(alies).parse().unwrap());
        s.confirmat = None;
        e.magatzem.posa_sessio(s);
        e.acces.surt(&format!("sessio-{n}")).unwrap();
    }
    e
}

fn admin(e: &Entrada, nom: &str, dades: Value) {
    let aina = persona("Aina", Rol::Administrador);
    e.cataleg
        .executa(&aina, Porta::Web, nom, dades, Mode::Desa)
        .unwrap();
}

fn diu(e: &Entrada, de: &str, telefon: Option<&str>, text: &str) -> String {
    let de: IdentificadorWhatsApp = de.parse().unwrap();
    let telefon: Option<Telefon> = telefon.map(|t| t.parse().unwrap());
    e.acces
        .rep_missatge(&e.missatger, &de, telefon.as_ref(), text)
        .unwrap()
        .join("\n")
}

/// El darrer correu: a qui va i quin codi duu.
fn darrer_codi(e: &Entrada) -> (String, String) {
    let correus = e.missatger.correus.lock().unwrap();
    let (a, text) = correus.last().unwrap();
    let codi = text
        .split(|c: char| !c.is_ascii_digit())
        .find(|t| t.len() == 6)
        .unwrap();
    (a.clone(), codi.to_owned())
}

fn quants_correus(e: &Entrada) -> usize {
    e.missatger.correus.lock().unwrap().len()
}

fn secret(resposta: &str) -> String {
    let (_, secret) = resposta
        .split_once("/entra/")
        .unwrap_or_else(|| panic!("no hi ha enllaç: {resposta}"));
    secret.to_owned()
}

/// Fa el primer cop sencer i torna la sessió.
fn primer_cop(e: &Entrada, de: &str, telefon: &str) -> String {
    assert!(diu(e, de, Some(telefon), "entrar").contains("T'hem enviat un codi"));
    let enllac = secret(&diu(e, de, None, &darrer_codi(e).1));
    e.acces.entra(&enllac).unwrap().unwrap()
}

fn qui_es(e: &Entrada, sessio: &str) -> Identitat {
    e.acces.qui_es(sessio).unwrap()
}

fn confirma(e: &Entrada, sessio: &str) {
    let Identitat::FaltaConfirmar(qui) = qui_es(e, sessio) else {
        panic!("havia de faltar confirmar")
    };
    e.cataleg
        .executa(&qui, Porta::Web, "dades.canvia", json!({}), Mode::Desa)
        .unwrap();
}

#[test]
fn el_primer_cop_demana_un_codi_i_despres_ja_no() {
    let e = amb_socis();
    let sessio = primer_cop(&e, "wa-biel", BIEL);
    assert_eq!(darrer_codi(&e).0, correu("biel"));
    assert!(matches!(
        qui_es(&e, &sessio),
        Identitat::FaltaConfirmar(Qui::Persona { soci: 2, .. })
    ));
    confirma(&e, &sessio);
    assert!(matches!(
        qui_es(&e, &sessio),
        Identitat::Dins(Qui::Persona { soci: 2, .. })
    ));

    // El segon cop ja se sap qui és, encara que amagui el número.
    for text in ["entrar", " «Entrar». ", "ENTRAR"] {
        assert!(diu(&e, "wa-biel", None, text).contains("/entra/"), "{text}");
    }
    assert_eq!(quants_correus(&e), 1);
    let registre = e.magatzem.registre();
    assert_eq!(registre[0].operacio, "acces.whatsapp");
    assert_eq!(
        (registre[0].porta, registre[0].qui_soci),
        ("whatsapp", Some(2))
    );
    assert!(
        registre
            .iter()
            .all(|a| !a.entrada.to_string().contains("wa-biel"))
    );
}

#[test]
fn amb_els_mobils_canviats_no_hi_entra_ningu() {
    let e = amb_socis();
    // En Tomeu té, per error, el mòbil d'en Biel a la seva fitxa.
    assert!(diu(&e, "wa-tomeu", Some(BIEL), "entrar").contains("T'hem enviat un codi"));
    let (a, codi) = darrer_codi(&e);
    assert_eq!(a, correu("biel"));
    // I en Biel no el pot fer servir des del seu WhatsApp.
    assert!(diu(&e, "wa-biel", Some(TOMEU), &codi).contains("ja no val"));
}

#[test]
fn un_numero_reaprofitat_torna_a_demanar_el_codi_i_treu_l_anterior() {
    let e = amb_socis();
    let sessio = primer_cop(&e, "wa-biel", BIEL);
    confirma(&e, &sessio);
    assert!(diu(&e, "wa-nou", Some(BIEL), "entrar").contains("T'hem enviat un codi"));
    // Mentre no escriu el codi, en Biel continua a dins.
    assert!(matches!(qui_es(&e, &sessio), Identitat::Dins(_)));
    diu(&e, "wa-nou", None, &darrer_codi(&e).1);
    assert_eq!(qui_es(&e, &sessio), Identitat::Ningu);
    assert!(diu(&e, "wa-biel", None, "entrar").contains("està amagat"));
}

#[test]
fn amb_el_numero_amagat_no_s_envia_cap_codi() {
    let e = amb_socis();
    assert!(diu(&e, "wa-biel", None, "entrar").contains("està amagat"));
    assert_eq!(quants_correus(&e), 0);
}

#[test]
fn un_desconegut_i_un_soci_que_no_pot_entrar_reben_el_mateix() {
    let e = amb_socis();
    admin(&e, "soci.baixa", json!({"soci": 3, "data": "2027-01-02"}));
    let desconegut = diu(&e, "wa-x", Some("699000000"), "entrar");
    assert!(desconegut.contains("no es pot entrar"));
    for (de, telefon) in [("wa-marga", "600555666"), ("wa-tomeu", TOMEU)] {
        assert_eq!(diu(&e, de, Some(telefon), "entrar"), desconegut);
        assert_eq!(
            diu(&e, de, Some(telefon), "123456"),
            diu(&e, "wa-x", None, "123456")
        );
    }
    assert_eq!(quants_correus(&e), 0);
    assert!(diu(&e, "wa-x", None, "bon dia").contains("no t'he entès"));
}

#[test]
fn un_codi_te_cinc_intents() {
    let e = amb_socis();
    diu(&e, "wa-biel", Some(BIEL), "entrar");
    let bo = darrer_codi(&e).1;
    for _ in 0..4 {
        assert!(diu(&e, "wa-biel", None, "999999").contains("no és correcte"));
    }
    assert!(diu(&e, "wa-biel", None, "999999").contains("ja no val"));
    assert!(diu(&e, "wa-biel", None, &bo).contains("ja no val"));

    // El cinquè, si és bo, encara val.
    diu(&e, "wa-biel", Some(BIEL), "entrar");
    for _ in 0..4 {
        diu(&e, "wa-biel", None, "999999");
    }
    assert!(diu(&e, "wa-biel", None, &darrer_codi(&e).1).contains("/entra/"));
}

#[test]
fn un_codi_vell_o_caducat_no_val() {
    let e = amb_socis();
    diu(&e, "wa-biel", Some(BIEL), "entrar");
    let vell = darrer_codi(&e).1;
    diu(&e, "wa-biel", Some(BIEL), "entrar");
    assert!(diu(&e, "wa-biel", None, &vell).contains("no és correcte"));
    e.rellotge.avanca(10 * MINUT);
    assert!(diu(&e, "wa-biel", None, &darrer_codi(&e).1).contains("ja no val"));
}

#[test]
fn nomes_es_poden_demanar_tres_codis_cada_hora() {
    let e = amb_socis();
    for _ in 0..3 {
        assert!(diu(&e, "wa-biel", Some(BIEL), "entrar").contains("T'hem enviat"));
    }
    assert!(diu(&e, "wa-biel", Some(BIEL), "entrar").contains("massa codis"));
    // El límit és de qui escriu: un altre WhatsApp en pot demanar.
    assert!(diu(&e, "wa-altre", Some(BIEL), "entrar").contains("T'hem enviat"));
    assert_eq!(quants_correus(&e), 4);
    e.rellotge.avanca(60 * MINUT);
    assert!(diu(&e, "wa-biel", Some(BIEL), "entrar").contains("T'hem enviat"));
}

#[test]
fn un_correu_que_no_surt_no_compta_per_al_limit() {
    let e = amb_socis();
    e.missatger.falla.store(true, Ordering::Relaxed);
    for _ in 0..5 {
        assert!(diu(&e, "wa-biel", Some(BIEL), "entrar").contains("no podem enviar"));
    }
    e.missatger.falla.store(false, Ordering::Relaxed);
    assert!(diu(&e, "wa-biel", Some(BIEL), "entrar").contains("T'hem enviat"));

    admin(&e, "soci.canvia", json!({"soci": 3, "correu": ""}));
    assert!(diu(&e, "wa-tomeu", Some(TOMEU), "entrar").contains("Ens falta el teu correu"));
}

#[test]
fn un_enllac_serveix_un_sol_cop_i_obrir_lo_no_el_gasta() {
    let e = amb_socis();
    primer_cop(&e, "wa-biel", BIEL);
    let vell = secret(&diu(&e, "wa-biel", None, "entrar"));
    let nou = secret(&diu(&e, "wa-biel", None, "entrar"));
    assert_eq!(e.acces.obre_enllac(&vell), Ok(None));
    assert_eq!(e.acces.entra(&vell), Ok(None));
    for _ in 0..3 {
        assert_eq!(e.acces.obre_enllac(&nou), Ok(Some("Biel".into())));
    }
    assert!(e.acces.entra(&nou).unwrap().is_some());
    assert_eq!(e.acces.entra(&nou), Ok(None));
    assert_eq!(e.acces.obre_enllac("inventat"), Ok(None));

    let tard = secret(&diu(&e, "wa-biel", None, "entrar"));
    e.rellotge.avanca(15 * MINUT);
    assert_eq!(e.acces.entra(&tard), Ok(None));
}

#[test]
fn una_sessio_dura_set_dies_o_fins_que_se_surt() {
    let e = amb_socis();
    let sessio = primer_cop(&e, "wa-biel", BIEL);
    e.rellotge.avanca(7 * DIA - 1);
    assert_ne!(qui_es(&e, &sessio), Identitat::Ningu);
    e.rellotge.avanca(1);
    assert_eq!(qui_es(&e, &sessio), Identitat::Ningu);

    let enllac = secret(&diu(&e, "wa-biel", None, "entrar"));
    let sessio = e.acces.entra(&enllac).unwrap().unwrap();
    e.acces.surt(&sessio).unwrap();
    assert_eq!(qui_es(&e, &sessio), Identitat::Ningu);
    assert_eq!(qui_es(&e, "inventada"), Identitat::Ningu);
}

#[test]
fn desfer_l_enllac_no_deixa_res() {
    for (nom, dades) in [
        ("soci.canvia", json!({"soci": 2, "mobil": "600999888"})),
        ("soci.baixa", json!({"soci": 2, "data": "2099-01-01"})),
    ] {
        let e = amb_socis();
        let sessio = primer_cop(&e, "wa-biel", BIEL);
        confirma(&e, &sessio);
        diu(&e, "wa-altre", Some(BIEL), "entrar");
        diu(&e, "wa-biel", None, "entrar");
        let simula = e.cataleg.executa(
            &persona("Aina", Rol::Administrador),
            Porta::Web,
            nom,
            dades.clone(),
            Mode::Simula,
        );
        assert!(simula.is_ok());
        assert!(
            matches!(qui_es(&e, &sessio), Identitat::Dins(_)),
            "simular no treu ningú"
        );
        assert_eq!(e.magatzem.entrades(), [1, 1, 2]);

        admin(&e, nom, dades);
        assert_eq!(qui_es(&e, &sessio), Identitat::Ningu);
        // Només hi queda la sessió de n'Aina.
        assert_eq!(e.magatzem.entrades(), [0, 0, 1], "{nom}");
        admin(&e, "soci.canvia", json!({"soci": 2, "mobil": BIEL}));
        if nom == "soci.baixa" {
            admin(&e, "soci.reactiva", json!({"soci": 2}));
        }
        // Ha de tornar a fer el primer cop, i a confirmar.
        let sessio = primer_cop(&e, "wa-biel", BIEL);
        assert!(matches!(qui_es(&e, &sessio), Identitat::FaltaConfirmar(_)));
    }
}

#[test]
fn escriure_el_mateix_mobil_d_una_altra_manera_no_treu_ningu() {
    let e = amb_socis();
    let sessio = primer_cop(&e, "wa-biel", BIEL);
    admin(
        &e,
        "soci.canvia",
        json!({"soci": 2, "mobil": "+34 600 11 12 22", "nom": "Gabriel"}),
    );
    assert_ne!(qui_es(&e, &sessio), Identitat::Ningu);
}

#[test]
fn si_deixa_de_poder_entrar_val_de_seguida() {
    let e = amb_socis();
    let sessio = primer_cop(&e, "wa-biel", BIEL);
    let enllac = secret(&diu(&e, "wa-biel", None, "entrar"));
    diu(&e, "wa-tomeu", Some(TOMEU), "entrar");
    let codi = darrer_codi(&e).1;
    for soci in [2, 3] {
        admin(
            &e,
            "soci.canvia",
            json!({"soci": soci, "tipus": "patrocinador"}),
        );
    }
    assert_eq!(qui_es(&e, &sessio), Identitat::Ningu);
    assert_eq!(e.acces.entra(&enllac), Ok(None));
    assert!(diu(&e, "wa-tomeu", None, &codi).contains("no es pot entrar"));
    assert!(diu(&e, "wa-biel", None, "entrar").contains("no es pot entrar"));
    let aina = persona("Aina", Rol::Administrador);
    assert!(matches!(
        e.acces.enllac_emergencia(&aina, 2),
        Err(Error::Regla(_))
    ));
}

#[test]
fn la_porta_d_emergencia_es_nomes_de_l_administrador_i_queda_apuntada() {
    let e = amb_socis();
    let biel = Qui::Persona {
        soci: 2,
        alies: "Biel".into(),
        productor: true,
        rols: vec![Rol::Tresorer],
    };
    for qui in [biel, Qui::Agent, Qui::Terminal] {
        assert!(matches!(
            e.acces.enllac_emergencia(&qui, 2),
            Err(Error::SensePermis(_))
        ));
    }
    assert!(e.magatzem.registre().is_empty());

    let aina = persona("Aina", Rol::Administrador);
    assert!(matches!(
        e.acces.enllac_emergencia(&aina, 9),
        Err(Error::NoTrobat(_))
    ));
    let enllac = e.acces.enllac_emergencia(&aina, 2).unwrap();
    assert_eq!(enllac.alies, "Biel");
    let sessio = e.acces.entra(&secret(&enllac.adreca)).unwrap().unwrap();
    assert!(matches!(qui_es(&e, &sessio), Identitat::FaltaConfirmar(_)));
    // No comprova el WhatsApp: el primer cop encara s'ha de fer.
    assert!(diu(&e, "wa-biel", Some(BIEL), "entrar").contains("T'hem enviat"));
    let apunt = &e.magatzem.registre()[0];
    assert_eq!(apunt.operacio, "acces.enllac");
    assert_eq!(
        (apunt.qui.as_str(), &apunt.soci),
        ("Aina", &Some((2, "Biel".into())))
    );
}

fn com_biel(e: &Entrada, porta: Porta, nom: &str, dades: Value) -> Result<Value, Error> {
    let biel = Qui::Persona {
        soci: 2,
        alies: "Biel".into(),
        productor: true,
        rols: vec![],
    };
    let resposta = e.cataleg.executa(&biel, porta, nom, dades, Mode::Desa)?;
    Ok(resposta.dades)
}

#[test]
fn cadascu_nomes_veu_i_canvia_les_seves_dades() {
    let e = amb_socis();
    let fitxa = com_biel(&e, Porta::Web, "dades.mostra", json!({})).unwrap();
    assert_eq!(
        (&fitxa["soci"], &fitxa["mobil"]),
        (&json!(2), &json!("+34600111222"))
    );
    // No pot dir que és un altre, ni tocar el que és de l'administrador.
    for camp in ["soci", "mobil", "tipus", "alta", "aportacio", "rols"] {
        let error = com_biel(&e, Porta::Web, "dades.canvia", json!({camp: 3})).unwrap_err();
        assert!(
            matches!(error, Error::DadesIncorrectes(_)),
            "{camp}: {error}"
        );
    }
    let error = com_biel(&e, Porta::Web, "dades.canvia", json!({"alies": "Tomeu"})).unwrap_err();
    assert!(error.to_string().contains("ja és d'un altre soci"));
    assert!(!error.to_string().contains('3') && !error.to_string().contains("Tomeu"));

    let canviada = com_biel(&e, Porta::Web, "dades.canvia", json!({"nif": "12345678Z"})).unwrap();
    assert!(!canviada.to_string().contains("12345678Z"));
    let vella = json!({"versio": 1, "nom": "X"});
    assert!(matches!(
        com_biel(&e, Porta::Web, "dades.canvia", vella),
        Err(Error::Regla(_))
    ));
}

#[test]
fn des_de_la_terminal_no_es_confirmen_les_dades() {
    let e = amb_socis();
    let sessio = primer_cop(&e, "wa-biel", BIEL);
    com_biel(&e, Porta::Cli, "dades.canvia", json!({"nom": "Gabriel"})).unwrap();
    assert!(matches!(qui_es(&e, &sessio), Identitat::FaltaConfirmar(_)));
}

#[test]
fn l_administrador_veu_qui_s_ha_canviat_el_nif_durant_30_dies() {
    let e = amb_socis();
    let avis = || {
        let aina = persona("Aina", Rol::Administrador);
        let llista = e
            .cataleg
            .executa(&aina, Porta::Web, "soci.llista", json!({}), Mode::Simula)
            .unwrap();
        llista.dades["socis"][1]["nif_canviat"].clone()
    };
    com_biel(&e, Porta::Web, "dades.canvia", json!({})).unwrap();
    com_biel(&e, Porta::Web, "dades.canvia", json!({"nom": "Gabriel"})).unwrap();
    admin(&e, "soci.canvia", json!({"soci": 2, "nif": "00000000T"}));
    assert_eq!(avis(), Value::Null);
    com_biel(&e, Porta::Web, "dades.canvia", json!({"nif": "12345678Z"})).unwrap();
    assert_eq!(avis(), "15/01/2027");
    e.rellotge.avanca(30 * DIA);
    assert_eq!(avis(), "15/01/2027");
    e.rellotge.avanca(1);
    assert_eq!(avis(), Value::Null);
}
