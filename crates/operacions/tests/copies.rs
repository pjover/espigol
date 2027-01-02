use espigol_operacions::proves::{Entrada, MissatgerDeProva, entrada, persona, soci};
use espigol_operacions::{Copia, Error, Mode, Porta, Qui, Resposta, Rol, TipusSoci, empremta_de};
use serde_json::{Value, json};

const HORA: i64 = 60 * 60;
const DIA: i64 = 24 * HORA;
/// L'hora del rellotge de prova.
const ARA: i64 = 1_800_000_000;

fn admin() -> Qui {
    persona("Aina", Rol::Administrador)
}

fn amb_aina() -> Entrada {
    let e = entrada();
    e.magatzem
        .posa_sessio(soci(1, "Aina", TipusSoci::Productor, &[Rol::Administrador]));
    e
}

fn copia(quan: i64, clau: &str, codi: &str) -> Copia {
    Copia {
        quan,
        socis: 1,
        anys: 0,
        clau: clau.into(),
        codi_empremta: empremta_de(codi),
        assajada: None,
        sortida: Some(quan),
    }
}

fn demana(e: &Entrada, qui: &Qui, nom: &str, entrada: Value) -> Result<Resposta, Error> {
    e.cataleg.executa(qui, Porta::Web, nom, entrada, Mode::Desa)
}

fn avisos(e: &Entrada) -> Vec<String> {
    let dades = demana(e, &admin(), "copia.mostra", json!({}))
        .unwrap()
        .dades;
    serde_json::from_value(dades["avisos"].clone()).unwrap()
}

const TOCA: &str = "Toca assajar una còpia.";

#[test]
fn avisa_del_que_s_ha_de_saber() {
    let e = amb_aina();
    assert_eq!(avisos(&e), ["Encara no s'ha fet cap còpia de seguretat."]);

    e.magatzem
        .posa_copia(copia(ARA - 36 * HORA, "clau", "AAAAAA"));
    assert_eq!(avisos(&e), [TOCA]);
    demana(&e, &admin(), "copia.provada", json!({"codi": " aaa aaa "})).unwrap();
    assert!(avisos(&e).is_empty());

    e.rellotge.avanca(1);
    assert_eq!(
        avisos(&e),
        ["Fa 1 dia que no es fa cap còpia de seguretat."]
    );

    e.rellotge.avanca(184 * DIA);
    let ara = ARA + 184 * DIA;
    e.magatzem.posa_copia(copia(ara, "clau", "BBBBBB"));
    assert_eq!(avisos(&e), [TOCA], "han passat més de 6 mesos");

    let mut plena = copia(ara - DIA, "clau", "CCCCCC");
    plena.socis = 2;
    e.magatzem.posa_copia(plena);
    assert_eq!(avisos(&e)[0], "Falten dades. No s'esborra cap còpia vella.");
}

#[test]
fn avisa_si_cap_copia_surt_de_la_maquina() {
    let surt = |avisos: Vec<String>| avisos.iter().any(|a| a.contains("surt de la màquina"));
    let e = amb_aina();
    let a_dins = |quan| Copia {
        sortida: None,
        ..copia(quan, "clau", "AAAAAA")
    };
    // Si no n'ha sortit cap, compta la primera.
    e.magatzem.posa_copia(a_dins(ARA - 72 * HORA));
    e.magatzem.posa_copia(a_dins(ARA));
    assert!(!surt(avisos(&e)));
    e.rellotge.avanca(1);
    assert!(avisos(&e).contains(&"Fa 3 dies que cap còpia surt de la màquina.".to_owned()));

    // Apuntar l'assaig no ha de fer oblidar que ha sortit.
    e.magatzem.posa_copia(copia(ARA, "clau", "BBBBBB"));
    demana(&e, &admin(), "copia.provada", json!({"codi": "BBBBBB"})).unwrap();
    assert!(!surt(avisos(&e)));
    e.rellotge.avanca(72 * HORA);
    assert!(surt(avisos(&e)));
}

#[test]
fn nomes_val_el_codi_d_una_copia_feta_amb_la_clau_d_ara() {
    let e = amb_aina();
    e.magatzem.posa_copia(copia(ARA - 2, "vella", "AAAAAA"));
    e.magatzem.posa_copia(copia(ARA - 1, "nova", "BBBBBB"));
    for codi in ["AAAAAA", "CCCCCC"] {
        let error = demana(&e, &admin(), "copia.provada", json!({"codi": codi})).unwrap_err();
        assert!(!error.to_string().contains(codi));
    }
    assert!(e.magatzem.registre().is_empty());
    demana(&e, &admin(), "copia.provada", json!({"codi": "BBBBBB"})).unwrap();

    let vist = demana(&e, &admin(), "registre.mostra", json!({})).unwrap();
    assert_eq!(vist.dades["linies"][0]["que"], "Assajar una còpia");
    assert!(vist.dades["linies"][0]["text"].is_null());
}

#[test]
fn nomes_l_administrador_sap_res_de_les_copies() {
    let e = amb_aina();
    for qui in [persona("Tomeu", Rol::Tresorer), Qui::Agent] {
        for (nom, entrada) in [
            ("copia.mostra", json!({})),
            ("copia.provada", json!({"codi": "AAAAAA"})),
        ] {
            let resultat = demana(&e, &qui, nom, entrada);
            assert!(matches!(resultat, Err(Error::SensePermis(_))), "{nom}");
        }
        e.magatzem.posa_recuperada(1);
        assert!(e.cataleg.repassa_copia(&qui, Mode::Desa).is_err());
    }
}

#[test]
fn mentre_es_repassa_el_whatsapp_no_deixa_entrar() {
    let e = amb_aina();
    e.magatzem.posa_recuperada(ARA);
    let de = "algu".parse().unwrap();
    for text in ["entrar", "123456", "hola"] {
        let missatger = MissatgerDeProva::default();
        let resposta = e.acces.rep_missatge(&missatger, &de, None, text).unwrap();
        assert!(resposta[0].contains("tancat"), "{text}: {resposta:?}");
    }

    let r = e.cataleg.repassa_copia(&admin(), Mode::Desa).unwrap();
    assert!(
        r.informe
            .markdown()
            .contains("| #1 Aina | buit | Administrador | no |")
    );
    assert!(!e.acces.tancat().unwrap());
    assert_eq!(e.magatzem.registre()[0].operacio, "copia.repassa");
}
