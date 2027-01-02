use std::sync::Arc;

use espigol_operacions::proves::{
    AtzarDeProva, MagatzemEnMemoria, RellotgeFix, cataleg, persona, productor,
};
use espigol_operacions::{Acces, Cataleg, Error, Mode, Porta, Qui, Resposta, Rol};
use serde_json::{Value, json};

const NIF: &str = "12345678Z";
const MOBIL: &str = "600111222";

fn correu(qui: &str) -> String {
    format!("{qui}{}prova.example", '@')
}

/// Les dades personals d'en Biel, com s'escriuen i com es desen.
fn personals() -> [String; 3] {
    [NIF.into(), MOBIL.into(), correu("biel")]
}

fn sense_dades_personals(text: &str) {
    for dada in personals() {
        assert!(!text.contains(&dada), "hi surt una dada personal: {text}");
    }
}

fn acces(magatzem: Arc<MagatzemEnMemoria>) -> Acces {
    let atzar = Arc::new(AtzarDeProva::default());
    Acces::nou(magatzem, Arc::new(RellotgeFix(1_000)), atzar, "")
}

fn admin() -> Qui {
    persona("Aina", Rol::Administrador)
}

fn fes(c: &Cataleg, nom: &str, entrada: Value) -> Result<Resposta, Error> {
    c.executa(&admin(), Porta::Web, nom, entrada, Mode::Desa)
}

fn aina() -> Value {
    json!({"nom": "Aina", "llinatges": "Inventada", "alies": "Aina", "tipus": "patrocinador", "alta": "2020-01-31"})
}

fn biel() -> Value {
    json!({
        "nom": "Biel", "llinatges": "De  Prova", "alies": "Biel", "tipus": "productor", "alta": "2021-05-01",
        "nif": NIF, "mobil": MOBIL, "correu": correu("biel"), "aportacio": "150,50",
    })
}

/// N'Aina és el soci 1 i administradora; en Biel, el 2.
fn amb_dos_socis() -> (Cataleg, Arc<MagatzemEnMemoria>) {
    let (c, magatzem) = cataleg();
    c.executa(&Qui::Terminal, Porta::Cli, "soci.crea", aina(), Mode::Desa)
        .unwrap();
    fes(&c, "soci.crea", biel()).unwrap();
    (c, magatzem)
}

fn mostra(c: &Cataleg, soci: u32) -> Value {
    fes(c, "soci.mostra", json!({ "soci": soci }))
        .unwrap()
        .dades
}

#[test]
fn la_primera_fitxa_es_fa_des_de_la_terminal_i_surt_d_administrador() {
    let (c, magatzem) = amb_dos_socis();
    assert_eq!(mostra(&c, 1)["rols"], json!(["administrador"]));
    assert_eq!(mostra(&c, 2)["rols"], json!([]));
    assert_eq!(magatzem.registre()[0].qui, "terminal");

    let error = c
        .executa(&Qui::Terminal, Porta::Cli, "soci.crea", biel(), Mode::Desa)
        .unwrap_err();
    assert!(error.to_string().contains("--persona"));
    for d in Cataleg::totes().iter().filter(|d| d.nom != "soci.crea") {
        assert!(matches!(
            c.executa(&Qui::Terminal, Porta::Cli, d.nom, json!({}), Mode::Desa),
            Err(Error::SensePermis(_))
        ));
    }
}

#[test]
fn a_la_terminal_un_soci_es_pot_dir_pel_numero_o_per_l_alies() {
    let (_, buit) = cataleg();
    let acces_buit = acces(buit);
    assert_eq!(
        acces_buit.persona_de_terminal(Some("Aina")),
        Ok(Qui::Terminal)
    );

    let (_, magatzem) = amb_dos_socis();
    let acces = acces(magatzem);
    let biel = acces.persona_de_terminal(Some("2")).unwrap();
    assert_eq!(
        biel,
        Qui::Persona {
            soci: 2,
            alies: "Biel".into(),
            productor: true,
            rols: vec![Rol::Administrador],
        }
    );
    assert_eq!(acces.persona_de_terminal(Some(" BIEL ")), Ok(biel));
    assert_eq!(acces.persona_de_terminal(None), Ok(Qui::Terminal));
    for text in ["ningu", "9"] {
        assert!(matches!(
            acces.persona_de_terminal(Some(text)),
            Err(Error::NoTrobat(_))
        ));
    }
}

#[test]
fn nomes_l_administrador_toca_les_fitxes_i_el_tresorer_les_mira() {
    let (c, magatzem) = amb_dos_socis();
    let abans = magatzem.registre().len();
    let tresorer = persona("Tomeu", Rol::Tresorer);
    let mirar = ["soci.llista", "soci.mostra", "registre.mostra"];
    for nom in mirar {
        let entrada = if nom == "soci.llista" {
            json!({})
        } else {
            json!({"soci": 2})
        };
        let r = c.executa(&tresorer, Porta::Web, nom, entrada, Mode::Simula);
        assert!(r.is_ok(), "el Tresorer no ha pogut fer {nom}");
    }
    for qui in [productor("Biel"), tresorer.clone(), Qui::Agent] {
        for d in Cataleg::totes()
            .iter()
            .filter(|d| d.nom.starts_with("soci.") || d.nom == "registre.mostra")
            .filter(|d| qui != tresorer || !mirar.contains(&d.nom))
        {
            for mode in [Mode::Simula, Mode::Desa] {
                let resultat = c.executa(&qui, Porta::Web, d.nom, json!({"soci": 2}), mode);
                assert!(
                    matches!(resultat, Err(Error::SensePermis(_))),
                    "{qui:?} ha pogut fer {}",
                    d.nom
                );
            }
        }
    }
    assert_eq!(magatzem.registre().len(), abans);
}

#[test]
fn nomes_mostrar_la_fitxa_ensenya_les_dades_personals() {
    let (c, _) = amb_dos_socis();
    let fitxa = mostra(&c, 2);
    assert_eq!(fitxa["nif"], NIF);
    assert_eq!(fitxa["mobil"], "+34600111222");
    assert_eq!(fitxa["correu"], correu("biel"));
    assert_eq!(fitxa["llinatges"], "De Prova");
    assert_eq!(fitxa["aportacio"], "150.50");

    for (nom, entrada) in [
        ("soci.canvia", json!({"soci": 2, "nom": "Gabriel"})),
        ("soci.rols", json!({"soci": 2, "rols": "comu"})),
        ("soci.baixa", json!({"soci": 2, "data": "2027-01-02"})),
        ("soci.reactiva", json!({"soci": 2})),
        ("soci.llista", json!({})),
    ] {
        let r = fes(&c, nom, entrada).unwrap();
        sense_dades_personals(&format!("{} {} {r:?}", r.dades, r.informe.markdown()));
    }
    let r = fes(&c, "soci.mostra", json!({"soci": 2})).unwrap();
    sense_dades_personals(&format!("{r:?}"));
}

#[test]
fn el_registre_diu_que_hi_havia_abans_i_que_hi_ha_ara() {
    let (c, magatzem) = amb_dos_socis();
    let canvis = json!({"soci": 2, "nif": "00000000T", "mobil": "", "nom": "Biel"});
    fes(&c, "soci.canvia", canvis).unwrap();
    fes(&c, "soci.rols", json!({"soci": 2, "rols": "comu,tresorer"})).unwrap();
    fes(&c, "soci.rols", json!({"soci": 2, "rols": "tresorer"})).unwrap();

    let registre = magatzem.registre();
    let apunts: Vec<_> = registre.iter().map(|a| a.entrada.clone()).collect();
    assert_eq!(
        apunts[1..],
        [
            json!({"camps": ["nom", "llinatges", "alies", "tipus", "alta", "nif", "mobil", "correu", "aportacio"]}),
            json!({"camps": ["nif", "mobil"]}),
            json!({"donats": ["comu", "tresorer"], "llevats": []}),
            json!({"donats": [], "llevats": ["comu"]}),
        ]
    );
    for a in &registre[1..] {
        assert_eq!(a.soci, Some((2, "Biel".into())));
        assert_eq!((a.qui.as_str(), a.qui_soci), ("Aina", Some(1)));
        // Els valors només són a `valors`, que és d'on es poden esborrar.
        sense_dades_personals(&format!("{a:?} {:?} {}", a.valors, a.entrada));
    }
    let valors = |i: usize| -> Vec<_> {
        let text = |t: &Option<String>| t.clone().unwrap_or_else(|| "buit".into());
        let valors = registre[i].valors.iter();
        valors
            .map(|v| (v.camp.clone(), text(&v.abans), text(&v.ara), v.personal))
            .collect()
    };
    let canvi = |camp: &str, abans: &str, ara: &str, personal| {
        (camp.to_owned(), abans.to_owned(), ara.to_owned(), personal)
    };
    assert_eq!(valors(1).len(), 9);
    assert!(valors(1).contains(&canvi("nif", "buit", NIF, true)));
    assert_eq!(
        valors(2),
        [
            canvi("nif", NIF, "00000000T", true),
            canvi("mobil", "+34600111222", "buit", true),
        ]
    );
    assert_eq!(valors(3), [canvi("rols", "buit", "Comú, Tresorer", false)]);
    assert_eq!(
        valors(4),
        [canvi("rols", "Comú, Tresorer", "Tresorer", false)]
    );
}

#[test]
fn els_errors_no_repeteixen_el_que_s_ha_escrit() {
    let (c, _) = amb_dos_socis();
    let secret = "S3CRET";
    for d in Cataleg::totes() {
        for camp in &d.camps {
            let mut entrada = json!({});
            for altre in d.camps.iter().filter(|c| c.obligatori) {
                entrada[&altre.nom] = json!(2);
            }
            for valor in [json!(secret), json!([secret])] {
                entrada[&camp.nom] = valor;
                // Sense desar: si no, l'àlies d'un soci passaria a ser el secret.
                let resultat =
                    c.executa(&admin(), Porta::Web, d.nom, entrada.clone(), Mode::Simula);
                if let Err(e) = resultat {
                    assert!(!e.to_string().contains(secret), "{}: {e}", d.nom);
                    assert!(!e.amb_titols().to_string().contains(secret));
                }
            }
        }
    }
    let error = fes(&c, "soci.canvia", json!({"soci": 2, "nif": "12345678A"})).unwrap_err();
    assert_eq!(
        error.amb_titols().to_string(),
        "«NIF» no està ben escrit: repassa les xifres i la lletra"
    );
}

#[test]
fn l_alies_el_nif_i_el_mobil_no_es_repeteixen() {
    let (c, _) = amb_dos_socis();
    for (camp, valor, quin) in [
        ("alies", "BIEL", "aquest àlies"),
        ("nif", "12.345.678-z", "aquest NIF"),
        ("mobil", "+34 600 11 12 22", "aquest mòbil"),
    ] {
        let error = fes(&c, "soci.canvia", json!({"soci": 1, camp: valor})).unwrap_err();
        assert_eq!(error.to_string(), format!("{quin} ja és del soci 2 (Biel)"));
    }
    // El correu sí que es pot repetir, i la llista ho marca.
    fes(
        &c,
        "soci.canvia",
        json!({"soci": 1, "correu": correu("BIEL")}),
    )
    .unwrap();
    let llista = fes(&c, "soci.llista", json!({})).unwrap();
    assert_eq!(llista.dades["socis"][0]["correu_repetit"], true);
    // I un soci pot tornar a desar les seves pròpies dades.
    fes(
        &c,
        "soci.canvia",
        json!({"soci": 2, "nif": NIF, "mobil": MOBIL}),
    )
    .unwrap();
}

#[test]
fn el_que_no_hi_es_no_es_toca_i_el_que_es_buit_s_esborra() {
    let (c, _) = amb_dos_socis();
    fes(
        &c,
        "soci.canvia",
        json!({"soci": 2, "mobil": "", "aportacio": ""}),
    )
    .unwrap();
    let fitxa = mostra(&c, 2);
    assert!(fitxa["mobil"].is_null() && fitxa["aportacio"].is_null());
    assert_eq!(fitxa["nif"], NIF);
    for camp in ["nom", "llinatges", "alies", "tipus", "alta"] {
        assert!(
            matches!(
                fes(&c, "soci.canvia", json!({"soci": 2, camp: ""})),
                Err(Error::MalEscrit { nom, .. }) if nom == camp
            ),
            "«{camp}» no pot quedar en blanc"
        );
    }
    assert!(fes(&c, "soci.canvia", json!({"soci": 2, "aportacio": "-1"})).is_err());
}

#[test]
fn el_segon_que_canvia_una_fitxa_no_trepitja_el_primer() {
    let (c, _) = amb_dos_socis();
    let versio = mostra(&c, 2)["versio"].clone();
    let canvi = |nom| json!({"soci": 2, "versio": versio, "nom": nom});
    fes(&c, "soci.canvia", canvi("Primer")).unwrap();
    assert!(matches!(
        fes(&c, "soci.canvia", canvi("Segon")),
        Err(Error::Regla(_))
    ));
    assert_eq!(mostra(&c, 2)["nom"], "Primer");
}

#[test]
fn una_baixa_conserva_la_fitxa_i_els_rols() {
    let (c, _) = amb_dos_socis();
    fes(&c, "soci.rols", json!({"soci": 2, "rols": "comu"})).unwrap();
    assert!(fes(&c, "soci.reactiva", json!({"soci": 2})).is_err());
    let baixa = json!({"soci": 2, "data": "2027-06-30"});
    fes(&c, "soci.baixa", baixa.clone()).unwrap();
    assert_eq!(mostra(&c, 2)["baixa"], "2027-06-30");
    assert!(fes(&c, "soci.baixa", baixa).is_err());
    fes(&c, "soci.reactiva", json!({"soci": 2})).unwrap();
    let fitxa = mostra(&c, 2);
    assert!(fitxa["baixa"].is_null());
    assert_eq!(
        (&fitxa["rols"], &fitxa["alta"]),
        (&json!(["comu"]), &json!("2021-05-01"))
    );
}
