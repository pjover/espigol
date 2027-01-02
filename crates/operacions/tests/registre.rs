use espigol_operacions::proves::{Entrada, entrada, persona, productor};
use espigol_operacions::{Mode, Porta, Qui, Resposta, Rol};
use serde_json::{Value, json};

const DIA: i64 = 24 * 60 * 60;
const ESBORRAT: &str = "esborrat: fa més de 12 mesos";

fn fes(e: &Entrada, qui: &Qui, nom: &str, entrada: Value) -> Resposta {
    let c = &e.cataleg;
    c.executa(qui, Porta::Web, nom, entrada, Mode::Desa)
        .unwrap()
}

fn admin() -> Qui {
    persona("Aina", Rol::Administrador)
}

/// N'Aina és el soci 1 i administradora; en Biel, el 2.
fn amb_dos_socis() -> Entrada {
    let e = entrada();
    let fitxa = |alies: &str| json!({"nom": alies, "llinatges": "Prova", "alies": alies, "tipus": "productor", "alta": "2020-01-31"});
    let c = &e.cataleg;
    c.executa(
        &Qui::Terminal,
        Porta::Cli,
        "soci.crea",
        fitxa("Aina"),
        Mode::Desa,
    )
    .unwrap();
    fes(&e, &admin(), "soci.crea", fitxa("Biel"));
    e
}

fn linies(e: &Entrada, filtre: Value) -> Vec<Value> {
    let vist = fes(e, &admin(), "registre.mostra", filtre);
    vist.dades["linies"].as_array().unwrap().clone()
}

#[test]
fn ensenya_l_abans_i_l_ara_i_el_mes_nou_primer() {
    let e = amb_dos_socis();
    fes(
        &e,
        &productor("Biel"),
        "dades.canvia",
        json!({"nom": "Gabriel", "nif": "12345678Z"}),
    );
    fes(
        &e,
        &productor("Biel"),
        "dades.canvia",
        json!({"nom": "Gabriel"}),
    );

    let vistes = linies(&e, json!({}));
    assert_eq!(vistes.len(), 4);
    assert_eq!(vistes[0]["text"], "No ha canviat cap dada.");
    assert_eq!(vistes[1]["que"], "Les meves dades");
    assert_eq!(vistes[1]["quan"], "15/01/2027 09:00");
    assert_eq!(
        vistes[1]["canvis"],
        json!([
            {"dada": "Nom", "abans": "Biel", "ara": "Gabriel"},
            {"dada": "NIF", "abans": "buit", "ara": "12345678Z"},
        ])
    );
    assert_eq!(vistes[3]["porta"], "terminal");

    let text = fes(&e, &admin(), "registre.mostra", json!({}))
        .informe
        .markdown();
    assert!(text.contains("| Dada | Abans | Ara |\n|---|---|---|\n| Nom | Biel | Gabriel |"));
    assert!(text.contains("· Biel · web · Les meves dades · soci #2 Biel"));
}

#[test]
fn els_valors_personals_es_veuen_365_dies_i_els_altres_sempre() {
    let e = amb_dos_socis();
    fes(
        &e,
        &admin(),
        "soci.canvia",
        json!({"soci": 2, "nom": "Gabriel", "nif": "12345678Z"}),
    );
    e.rellotge.avanca(364 * DIA);
    assert_eq!(linies(&e, json!({}))[0]["canvis"][1]["ara"], "12345678Z");

    e.rellotge.avanca(2 * DIA);
    let canvis = &linies(&e, json!({}))[0]["canvis"];
    assert_eq!(canvis[0]["ara"], "Gabriel");
    assert_eq!(
        canvis[1],
        json!({"dada": "NIF", "abans": ESBORRAT, "ara": ESBORRAT})
    );
}

#[test]
fn es_pot_triar_un_soci_i_passar_a_les_mes_antigues() {
    let e = amb_dos_socis();
    for i in 0..60 {
        fes(
            &e,
            &admin(),
            "soci.canvia",
            json!({"soci": 2, "nom": format!("Biel {i}")}),
        );
    }
    assert_eq!(linies(&e, json!({"soci": 1})).len(), 1);

    let primera = fes(&e, &admin(), "registre.mostra", json!({"soci": 2})).dades;
    assert_eq!(primera["linies"].as_array().unwrap().len(), 50);
    let segona = json!({"soci": 2, "abans_de": primera["abans_de"]});
    let segona = fes(&e, &admin(), "registre.mostra", segona).dades;
    assert_eq!(segona["linies"].as_array().unwrap().len(), 11);
    assert!(segona["abans_de"].is_null());
}

#[test]
fn l_avis_del_nif_nomes_el_veu_l_administrador() {
    let e = amb_dos_socis();
    fes(
        &e,
        &productor("Biel"),
        "dades.canvia",
        json!({"nif": "12345678Z"}),
    );
    for (rol, el_veu) in [(Rol::Administrador, true), (Rol::Tresorer, false)] {
        let llista = fes(&e, &persona("Aina", rol), "soci.llista", json!({})).dades;
        assert_eq!(llista["socis"][1]["nif_canviat"].is_string(), el_veu);
    }
}

#[test]
fn tot_el_que_es_desa_te_un_nom_que_es_pot_llegir() {
    let e = amb_dos_socis();
    fes(
        &e,
        &admin(),
        "any.obre",
        json!({"any": 2027, "corrent": "1", "inversio": "2"}),
    );
    fes(
        &e,
        &admin(),
        "soci.rols",
        json!({"soci": 2, "rols": "comu"}),
    );
    fes(
        &e,
        &admin(),
        "soci.baixa",
        json!({"soci": 2, "data": "2027-01-02"}),
    );
    fes(&e, &admin(), "soci.reactiva", json!({"soci": 2}));
    e.acces.enllac_emergencia(&admin(), 2).unwrap();

    let vistes = linies(&e, json!({}));
    assert_eq!(vistes[0]["que"], "Fer un enllaç d'emergència");
    assert!(vistes[0]["text"].is_null());
    assert_eq!(vistes[1]["canvis"][0]["dada"], "De baixa");
    for (linia, apunt) in vistes.iter().rev().zip(e.magatzem.registre()) {
        assert_ne!(linia["que"], apunt.operacio);
        for (canvi, valor) in linia["canvis"].as_array().unwrap().iter().zip(apunt.valors) {
            assert_ne!(canvi["dada"], json!(valor.camp));
        }
    }
}
